# Записи 164001–165000

[По модулям](README.md) · [Предыдущий том](symbols-0164.md) · [Следующий том](symbols-0166.md)

<a id="sym-164001"></a>

## FCurveTableIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/CurveTableIndexer.h, строка 12 · function

```
FString FCurveTableIndexer::GetName() const
```

Возвращает результат TEXT с аргументами "CurveTable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает TEXT("CurveTable")
```

<a id="sym-164002"></a>

## FCurveTableIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/CurveTableIndexer.h, строка 13 · prototype

```
int32 FCurveTableIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0164.md#sym-163999)

<a id="sym-164003"></a>

## FCurveTableIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/CurveTableIndexer.h, строка 14 · prototype

```
void FCurveTableIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0164.md#sym-164000)

<a id="sym-164004"></a>

## FDataTableIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/DataTableIndexer.cpp, строка 19 · function

```
int32 FDataTableIndexer::GetVersion() const
```

AST · строки 19–22

```
21 Возвращает (int32)EDataTableIndexerVersion::LatestVersion
```

<a id="sym-164005"></a>

## FDataTableIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/DataTableIndexer.cpp, строка 24 · function

```
void FDataTableIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 24–44

```
26 Объявляет — const UDataTable* DataTable = CastChecked<UDataTable>(InAssetObject);
28 Объявляет — const TMap<FName, uint8*>& Rows = DataTable->GetRowMap();
30 Вызывает Serializer.BeginIndexingObject(DataTable, TEXT("$self"))
32 Перебор — for (const auto& Entry : Rows)
34   Объявляет — const FName& RowName = Entry.Key;
35   Объявляет — uint8* Row = Entry.Value;
37   Вызывает Serializer.IndexProperty(TEXT("Row"), RowName)
39   Вызывает FIndexerUtilities::IterateIndexableProperties(DataTable->GetRowStruct(), Row, [&Serializer](const FProperty* Property, const FString& Value) { Serializer.IndexProperty(Property, Value); })
43 Вызывает Serializer.EndIndexingObject()
```

<a id="sym-164006"></a>

## FDataTableIndexer::IndexAsset::__anonbc70fc8e0102

Plugins/Editor/AssetSearch/Source/Private/Indexers/DataTableIndexer.cpp, строка 39 · function

```
FDataTableIndexer::IndexAsset::__anonbc70fc8e0102(const FProperty* Property, const FString& Value)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — [&Serializer]
40 Вызывает Serializer.IndexProperty(Property, Value)
```

<a id="sym-164007"></a>

## FDataTableIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/DataTableIndexer.h, строка 12 · function

```
FString FDataTableIndexer::GetName() const
```

Возвращает результат TEXT с аргументами "DataTable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает TEXT("DataTable")
```

<a id="sym-164008"></a>

## FDataTableIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/DataTableIndexer.h, строка 13 · prototype

```
int32 FDataTableIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164004)

<a id="sym-164009"></a>

## FDataTableIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/DataTableIndexer.h, строка 14 · prototype

```
void FDataTableIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164005)

<a id="sym-164010"></a>

## FDialogueWaveIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/DialogueWaveIndexer.cpp, строка 17 · function

```
int32 FDialogueWaveIndexer::GetVersion() const
```

AST · строки 17–20

```
19 Возвращает (int32)EDialogueWaveIndexerVersion::LatestVersion
```

<a id="sym-164011"></a>

## FDialogueWaveIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/DialogueWaveIndexer.cpp, строка 22 · function

```
void FDialogueWaveIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 22–31

```
24 Объявляет — const UDialogueWave* DialogueWave = CastChecked<UDialogueWave>(InAssetObject);
26 Вызывает Serializer.BeginIndexingObject(DialogueWave, TEXT("$self"))
28 Вызывает Serializer.IndexProperty(TEXT("SpokenText"), DialogueWave->SpokenText)
30 Вызывает Serializer.EndIndexingObject()
```

<a id="sym-164012"></a>

## FDialogueWaveIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/DialogueWaveIndexer.h, строка 12 · function

```
FString FDialogueWaveIndexer::GetName() const
```

Возвращает результат TEXT с аргументами "DialogueWave". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает TEXT("DialogueWave")
```

<a id="sym-164013"></a>

## FDialogueWaveIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/DialogueWaveIndexer.h, строка 13 · prototype

```
int32 FDialogueWaveIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164010)

<a id="sym-164014"></a>

## FDialogueWaveIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/DialogueWaveIndexer.h, строка 14 · prototype

```
void FDialogueWaveIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164011)

<a id="sym-164015"></a>

## FGenericObjectIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/GenericObjectIndexer.cpp, строка 17 · function

```
int32 FGenericObjectIndexer::GetVersion() const
```

AST · строки 17–20

```
19 Возвращает (int32)EGenericObjectIndexerVersion::LatestVersion
```

<a id="sym-164016"></a>

## FGenericObjectIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/GenericObjectIndexer.cpp, строка 22 · function

```
void FGenericObjectIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 22–31

```
24 Вызывает Serializer.BeginIndexingObject(InAssetObject, TEXT("$self"))
26 Вызывает FIndexerUtilities::IterateIndexableProperties(InAssetObject, [&Serializer](const FProperty* Property, const FString& Value) { Serializer.IndexProperty(Property, Value); })
30 Вызывает Serializer.EndIndexingObject()
```

<a id="sym-164017"></a>

## FGenericObjectIndexer::IndexAsset::__anond32ca0800102

Plugins/Editor/AssetSearch/Source/Private/Indexers/GenericObjectIndexer.cpp, строка 26 · function

```
FGenericObjectIndexer::IndexAsset::__anond32ca0800102(const FProperty* Property, const FString& Value)
```

Лямбда AST · строки 26–28

```
26 Захват лямбды — [&Serializer]
27 Вызывает Serializer.IndexProperty(Property, Value)
```

<a id="sym-164018"></a>

## FGenericObjectIndexer::FGenericObjectIndexer

Plugins/Editor/AssetSearch/Source/Private/Indexers/GenericObjectIndexer.h, строка 13 · function

```
FGenericObjectIndexer::FGenericObjectIndexer(const FString & InName)
```

AST · строки 13–16

```
14 Инициализирует — : Name(InName)
15 Пустое тело функции.
```

<a id="sym-164019"></a>

## FGenericObjectIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/GenericObjectIndexer.h, строка 18 · function

```
FString FGenericObjectIndexer::GetName() const
```

AST · строки 18–18

```
18 Возвращает Name
```

<a id="sym-164020"></a>

## FGenericObjectIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/GenericObjectIndexer.h, строка 19 · prototype

```
int32 FGenericObjectIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164015)

<a id="sym-164021"></a>

## FGenericObjectIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/GenericObjectIndexer.h, строка 20 · prototype

```
void FGenericObjectIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164016)

<a id="sym-164022"></a>

## FLevelIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.cpp, строка 19 · function

```
int32 FLevelIndexer::GetVersion() const
```

AST · строки 19–22

```
21 Возвращает (int32)ELevelIndexerVersion::LatestVersion
```

<a id="sym-164023"></a>

## FLevelIndexer::GetNestedAssetTypes

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.cpp, строка 24 · function

```
void FLevelIndexer::GetNestedAssetTypes(TArray<UClass * > & OutTypes) const
```

AST · строки 24–27

```
26 Вызывает OutTypes.Add(UBlueprint::StaticClass())
```

<a id="sym-164024"></a>

## FLevelIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.cpp, строка 29 · function

```
void FLevelIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 29–50

```
31 Объявляет — const UWorld* World = CastChecked<UWorld>(InAssetObject);
33 Если (const ULevel* Level = World->PersistentLevel)
35   Вызывает Serializer.IndexNestedAsset(const_cast<ULevel*>(Level)->GetLevelScriptBlueprint(true))
37   Перебор — for (AActor* Actor : Level->Actors)
40     Если (Actor && !Actor->IsPackageExternal())
42       Вызывает Serializer.BeginIndexingObject(Actor, Actor->GetActorLabel())
43       Вызывает FIndexerUtilities::IterateIndexableProperties(Actor, [&Serializer](const FProperty* Property, const FString& Value) { Serializer.IndexProperty(Property, Value); })
46       Вызывает Serializer.EndIndexingObject()
```

<a id="sym-164025"></a>

## FLevelIndexer::IndexAsset::__anon1f4920840102

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.cpp, строка 43 · function

```
FLevelIndexer::IndexAsset::__anon1f4920840102(const FProperty* Property, const FString& Value)
```

Лямбда AST · строки 43–45

```
43 Захват лямбды — [&Serializer]
44 Вызывает Serializer.IndexProperty(Property, Value)
```

<a id="sym-164026"></a>

## FLevelIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.h, строка 12 · function

```
FString FLevelIndexer::GetName() const
```

Возвращает результат TEXT с аргументами "Level". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает TEXT("Level")
```

<a id="sym-164027"></a>

## FLevelIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.h, строка 13 · prototype

```
int32 FLevelIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164022)

<a id="sym-164028"></a>

## FLevelIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.h, строка 14 · prototype

```
void FLevelIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164024)

<a id="sym-164029"></a>

## FLevelIndexer::GetNestedAssetTypes

Plugins/Editor/AssetSearch/Source/Private/Indexers/LevelIndexer.h, строка 15 · prototype

```
void FLevelIndexer::GetNestedAssetTypes(TArray<UClass * > & OutTypes) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164023)

<a id="sym-164030"></a>

## FMaterialExpressionIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.cpp, строка 23 · function

```
int32 FMaterialExpressionIndexer::GetVersion() const
```

AST · строки 23–26

```
25 Возвращает (int32)EMaterialExpressionIndexerVersion::LatestVersion
```

<a id="sym-164031"></a>

## FMaterialExpressionIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.cpp, строка 28 · function

```
void FMaterialExpressionIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 28–37

```
30 Вызывает Serializer.BeginIndexingObject(InAssetObject, TEXT("$self"))
31 Вызывает FIndexerUtilities::IterateIndexableProperties(InAssetObject, [&Serializer](const FProperty* Property, const FString& Value) { Serializer.IndexProperty(Property, Value); })
34 Вызывает Serializer.EndIndexingObject()
36 Вызывает IndexParameters(InAssetObject, Serializer)
```

<a id="sym-164032"></a>

## FMaterialExpressionIndexer::IndexAsset::__anon80be250b0102

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.cpp, строка 31 · function

```
FMaterialExpressionIndexer::IndexAsset::__anon80be250b0102(const FProperty* Property, const FString& Value)
```

Лямбда AST · строки 31–33

```
31 Захват лямбды — [&Serializer]
32 Вызывает Serializer.IndexProperty(Property, Value)
```

<a id="sym-164033"></a>

## FMaterialExpressionIndexer::IndexParameters

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.cpp, строка 39 · function

```
void FMaterialExpressionIndexer::IndexParameters(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 39–61

```
41 Объявляет — const UMaterialFunction* MaterialFunction = Cast<UMaterialFunction>(InAssetObject);
42 Объявляет — const UMaterial* Material = Cast<UMaterial>(InAssetObject);
44 Объявляет — TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions;
45 Записывает в Expressions значение MaterialFunction ? MaterialFunction->GetExpressions() : Expressions
46 Записывает в Expressions значение Material ? Material->GetExpressions() : Expressions
48 Перебор — for (const UMaterialExpression* Expression : Expressions)
50   Объявляет — const UMaterialExpressionFunctionOutput* ExpressionFunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression);
53   Если (Expression->bIsParameterExpression || ExpressionFunctionOutput)
55     Объявляет — const FText ExpressionText = FText::FromName(ExpressionFunctionOutput ? ExpressionFunctionOutput->OutputName : Expression->GetParameterName());
56     Вызывает Serializer.BeginIndexingObject(Expression, ExpressionText)
57     Вызывает Serializer.IndexProperty(Expression->GetClass()->GetFName().ToString(), ExpressionText)
58     Вызывает Serializer.EndIndexingObject()
```

<a id="sym-164034"></a>

## FMaterialExpressionIndexer::FMaterialExpressionIndexer

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.h, строка 15 · function

```
FMaterialExpressionIndexer::FMaterialExpressionIndexer(const FString & InName)
```

AST · строки 15–18

```
16 Инициализирует — : Name(InName)
17 Пустое тело функции.
```

<a id="sym-164035"></a>

## FMaterialExpressionIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.h, строка 20 · function

```
FString FMaterialExpressionIndexer::GetName() const
```

AST · строки 20–20

```
20 Возвращает Name
```

<a id="sym-164036"></a>

## FMaterialExpressionIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.h, строка 21 · prototype

```
int32 FMaterialExpressionIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164030)

<a id="sym-164037"></a>

## FMaterialExpressionIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.h, строка 22 · prototype

```
void FMaterialExpressionIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164031)

<a id="sym-164038"></a>

## FMaterialExpressionIndexer::IndexParameters

Plugins/Editor/AssetSearch/Source/Private/Indexers/MaterialExpressionIndexer.h, строка 25 · prototype

```
void FMaterialExpressionIndexer::IndexParameters(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164033)

<a id="sym-164039"></a>

## FSoundCueIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/SoundCueIndexer.cpp, строка 19 · function

```
int32 FSoundCueIndexer::GetVersion() const
```

AST · строки 19–22

```
21 Возвращает (int32)ESoundCueIndexerVersion::LatestVersion
```

<a id="sym-164040"></a>

## FSoundCueIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/SoundCueIndexer.cpp, строка 24 · function

```
void FSoundCueIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 24–45

```
26 Объявляет — const USoundCue* SoundCue = CastChecked<USoundCue>(InAssetObject);
28 Перебор — for (USoundNode* SoundNode : SoundCue->AllNodes)
31   Если (SoundNode)
33     Если (UEdGraphNode* GraphNode = SoundNode->GetGraphNode())
35       Объявляет — const FText NodeText = GraphNode->GetNodeTitle(ENodeTitleType::MenuTitle);
36       Вызывает Serializer.BeginIndexingObject(SoundNode, NodeText)
37       Вызывает Serializer.IndexProperty(TEXT("Name"), NodeText)
38       Вызывает FIndexerUtilities::IterateIndexableProperties(SoundNode, [&Serializer](const FProperty* Property, const FString& Value) { Serializer.IndexProperty(Property, Value); })
41       Вызывает Serializer.EndIndexingObject()
```

<a id="sym-164041"></a>

## FSoundCueIndexer::IndexAsset::__anonc7c7c4520102

Plugins/Editor/AssetSearch/Source/Private/Indexers/SoundCueIndexer.cpp, строка 38 · function

```
FSoundCueIndexer::IndexAsset::__anonc7c7c4520102(const FProperty* Property, const FString& Value)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [&Serializer]
39 Вызывает Serializer.IndexProperty(Property, Value)
```

<a id="sym-164042"></a>

## FSoundCueIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/SoundCueIndexer.h, строка 12 · function

```
FString FSoundCueIndexer::GetName() const
```

Возвращает результат TEXT с аргументами "SoundCue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает TEXT("SoundCue")
```

<a id="sym-164043"></a>

## FSoundCueIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/SoundCueIndexer.h, строка 13 · prototype

```
int32 FSoundCueIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164039)

<a id="sym-164044"></a>

## FSoundCueIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/SoundCueIndexer.h, строка 14 · prototype

```
void FSoundCueIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164040)

<a id="sym-164045"></a>

## FWidgetBlueprintIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/WidgetBlueprintIndexer.cpp, строка 23 · function

```
int32 FWidgetBlueprintIndexer::GetVersion() const
```

AST · строки 23–26

```
25 Возвращает (int32)EWidgetBlueprintIndexerVersion::LatestVersion
```

<a id="sym-164046"></a>

## FWidgetBlueprintIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/WidgetBlueprintIndexer.cpp, строка 28 · function

```
void FWidgetBlueprintIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 28–81

```
30 Объявляет — const UWidgetBlueprint* BP = CastChecked<UWidgetBlueprint>(InAssetObject);
32 Объявляет — TArray<const UWidget*> AllWidgets = BP->GetAllSourceWidgets();
34 Перебор — for (const UWidget* Widget : AllWidgets)
36   Объявляет — FString Label = Widget->GetDisplayLabel();
37   Если (Label.IsEmpty())
39     Записывает в Label значение Widget->GetName()
42   Вызывает Serializer.BeginIndexingObject(Widget, Label)
43   Вызывает Serializer.IndexProperty(TEXT("Name"), Label)
44   Вызывает Serializer.IndexProperty(Widget->GetName() + TEXT("_Class"), Widget->GetClass()->GetName())
46   Вызывает FIndexerUtilities::IterateIndexableProperties(Widget, [&Serializer](const FProperty* Property, const FString& Value) { Serializer.IndexProperty(Property, Value); })
50   Вызывает Serializer.EndIndexingObject()
53 Если (const UWidgetBlueprintGeneratedClass* BPClass = Cast<UWidgetBlueprintGeneratedClass>(BP->GeneratedClass))
55   Вызывает Serializer.BeginIndexingObject(BP, TEXT("$self"))
57   Перебор — for (const FDelegateRuntimeBinding& Binding : BPClass->Bindings)
59     Если (!Binding.ObjectName.IsEmpty() && !Binding.PropertyName.IsNone())
61       Объявляет — TStringBuilder<128> PropertyName;
62       Вызывает PropertyName.Append(TEXT("[Binding] "))
63       Вызывает PropertyName.Append(Binding.ObjectName)
64       Вызывает PropertyName.Append(TEXT("."))
65       Вызывает PropertyName.Append(Binding.PropertyName.ToString())
67       Если (Binding.SourcePath.IsValid())
69         Вызывает Serializer.IndexProperty(PropertyName.ToString(), Binding.SourcePath.ToString())
71       Иначе
71         Если (!Binding.FunctionName.IsNone())
73           Вызывает Serializer.IndexProperty(PropertyName.ToString(), Binding.FunctionName.ToString())
79   Вызывает Serializer.EndIndexingObject()
```

<a id="sym-164047"></a>

## FWidgetBlueprintIndexer::IndexAsset::__anon0fac14650102

Plugins/Editor/AssetSearch/Source/Private/Indexers/WidgetBlueprintIndexer.cpp, строка 46 · function

```
FWidgetBlueprintIndexer::IndexAsset::__anon0fac14650102(const FProperty* Property, const FString& Value)
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — [&Serializer]
47 Вызывает Serializer.IndexProperty(Property, Value)
```

<a id="sym-164048"></a>

## FWidgetBlueprintIndexer::GetName

Plugins/Editor/AssetSearch/Source/Private/Indexers/WidgetBlueprintIndexer.h, строка 12 · function

```
FString FWidgetBlueprintIndexer::GetName() const
```

Возвращает результат TEXT с аргументами "WidgetBlueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает TEXT("WidgetBlueprint")
```

<a id="sym-164049"></a>

## FWidgetBlueprintIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/Indexers/WidgetBlueprintIndexer.h, строка 13 · prototype

```
int32 FWidgetBlueprintIndexer::GetVersion() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164045)

<a id="sym-164050"></a>

## FWidgetBlueprintIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/Indexers/WidgetBlueprintIndexer.h, строка 14 · prototype

```
void FWidgetBlueprintIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164046)

<a id="sym-164051"></a>

## FFrontendFilter_AssetPropertyTagAliases_HackCopy::Get

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 14 · function

```
FFrontendFilter_AssetPropertyTagAliases_HackCopy & FFrontendFilter_AssetPropertyTagAliases_HackCopy::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FFrontendFilter_AssetPropertyTagAliases_HackCopy Singleton;
17 Возвращает Singleton
```

<a id="sym-164052"></a>

## FFrontendFilter_AssetPropertyTagAliases_HackCopy::GetSourceTagFromAlias

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 21 · function

```
FName FFrontendFilter_AssetPropertyTagAliases_HackCopy::GetSourceTagFromAlias(const FAssetData & InAssetData,const FName InAlias)
```

AST · строки 21–61

```
23 Объявляет — TSharedPtr<TMap<FName, FName>>& AliasToSourceTagMapping = ClassToAliasTagsMapping.FindOrAdd(InAssetData.AssetClassPath);
25 Если (!AliasToSourceTagMapping.IsValid())
27   Объявляет — static const FName NAME_DisplayName(TEXT("DisplayName"));
29   Записывает в AliasToSourceTagMapping значение MakeShared<TMap<FName, FName>>()
31   Объявляет — UClass* AssetClass = InAssetData.GetClass();
32   Если (AssetClass)
34     Объявляет — TMap<FName, UObject::FAssetRegistryTagMetadata> AssetTagMetaData;
35     Вызывает AssetClass->GetDefaultObject()->GetAssetRegistryTagMetadata(AssetTagMetaData)
37     Перебор — for (const auto& AssetTagMetaDataPair : AssetTagMetaData)
39       Если (!AssetTagMetaDataPair.Value.DisplayName.IsEmpty())
41         Объявляет — const FName DisplayName = MakeObjectNameFromDisplayLabel(AssetTagMetaDataPair.Value.DisplayName.ToString(), NAME_None);
42         Вызывает AliasToSourceTagMapping->Add(DisplayName, AssetTagMetaDataPair.Key)
46     Перебор — for (const auto& KeyValuePair : InAssetData.TagsAndValues)
48       Если (FProperty* Field = FindFProperty<FProperty>(AssetClass, KeyValuePair.Key))
50         Если (Field->HasMetaData(NAME_DisplayName))
52           Объявляет — const FName DisplayName = MakeObjectNameFromDisplayLabel(Field->GetMetaData(NAME_DisplayName), NAME_None);
53           Вызывает AliasToSourceTagMapping->Add(DisplayName, KeyValuePair.Key)
60 Возвращает AliasToSourceTagMapping.IsValid() ? AliasToSourceTagMapping->FindRef(InAlias) : NAME_None
```

<a id="sym-164053"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::FFrontendFilter_TextFilterExpressionContext_HackCopy

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 74 · function

```
FFrontendFilter_TextFilterExpressionContext_HackCopy::FFrontendFilter_TextFilterExpressionContext_HackCopy()
```

AST · строки 74–86

```
75 Инициализирует — : AssetPtr(nullptr) , bIncludeClassName(true) , bIncludeAssetPath(false) , bIncludeCollectionNames(true) , NameKeyName("Name") , PathKeyName("Path") , ClassKeyName("Class") , TypeKeyName("Type") , CollectionKeyName("Collection") , TagKeyName("Tag")
85 Пустое тело функции.
```

<a id="sym-164054"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::SetAsset

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 88 · function

```
void FFrontendFilter_TextFilterExpressionContext_HackCopy::SetAsset(FAssetFilterTypePtr InAsset)
```

AST · строки 88–106

```
90 Записывает в AssetPtr значение InAsset
92 Если (bIncludeAssetPath)
95   Вызывает AssetPtr->PackageName.AppendString(AssetFullPath)
96   Вызывает AssetFullPath.ParseIntoArray(AssetSplitPath, TEXT("/"))
97   Вызывает AssetFullPath.ToUpperInline()
99   Если (bIncludeClassName)
102     Вызывает AssetPtr->GetExportTextName(AssetExportTextName)
103     Вызывает AssetExportTextName.ToUpperInline()
```

<a id="sym-164055"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::ClearAsset

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 108 · function

```
void FFrontendFilter_TextFilterExpressionContext_HackCopy::ClearAsset()
```

AST · строки 108–115

```
110 Записывает в AssetPtr значение nullptr
111 Вызывает AssetFullPath.Reset()
112 Вызывает AssetExportTextName.Reset()
113 Вызывает AssetSplitPath.Reset()
114 Вызывает AssetCollectionNames.Reset()
```

<a id="sym-164056"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::SetIncludeClassName

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 117 · function

```
void FFrontendFilter_TextFilterExpressionContext_HackCopy::SetIncludeClassName(const bool InIncludeClassName)
```

Выполняет присваивание bIncludeClassName из InIncludeClassName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в bIncludeClassName значение InIncludeClassName
```

<a id="sym-164057"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::GetIncludeClassName

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 122 · function

```
bool FFrontendFilter_TextFilterExpressionContext_HackCopy::GetIncludeClassName() const
```

AST · строки 122–125

```
124 Возвращает bIncludeClassName
```

<a id="sym-164058"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::SetIncludeAssetPath

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 127 · function

```
void FFrontendFilter_TextFilterExpressionContext_HackCopy::SetIncludeAssetPath(const bool InIncludeAssetPath)
```

Выполняет присваивание bIncludeAssetPath из InIncludeAssetPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в bIncludeAssetPath значение InIncludeAssetPath
```

<a id="sym-164059"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::GetIncludeAssetPath

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 132 · function

```
bool FFrontendFilter_TextFilterExpressionContext_HackCopy::GetIncludeAssetPath() const
```

AST · строки 132–135

```
134 Возвращает bIncludeAssetPath
```

<a id="sym-164060"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::SetIncludeCollectionNames

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 137 · function

```
void FFrontendFilter_TextFilterExpressionContext_HackCopy::SetIncludeCollectionNames(const bool InIncludeCollectionNames)
```

Выполняет присваивание bIncludeCollectionNames из InIncludeCollectionNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в bIncludeCollectionNames значение InIncludeCollectionNames
```

<a id="sym-164061"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::GetIncludeCollectionNames

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 142 · function

```
bool FFrontendFilter_TextFilterExpressionContext_HackCopy::GetIncludeCollectionNames() const
```

AST · строки 142–145

```
144 Возвращает bIncludeCollectionNames
```

<a id="sym-164062"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::TestBasicStringExpression

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 147 · function

```
bool FFrontendFilter_TextFilterExpressionContext_HackCopy::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 147–199

```
149 Если (InValue.CompareName(AssetPtr->AssetName, InTextComparisonMode))
151   Возвращает true
154 Если (bIncludeAssetPath)
156   Если (InValue.CompareFString(AssetFullPath, InTextComparisonMode))
158     Возвращает true
161   Перебор — for (const FString& AssetPathPart : AssetSplitPath)
163     Если (InValue.CompareFString(AssetPathPart, InTextComparisonMode))
165       Возвращает true
170 Если (bIncludeClassName)
172   Если (InValue.CompareFString(AssetPtr->AssetClassPath.ToString(), InTextComparisonMode))
174     Возвращает true
178 Если (bIncludeClassName && bIncludeAssetPath)
181   Если (InValue.CompareFString(AssetExportTextName, InTextComparisonMode))
183     Возвращает true
187 Если (bIncludeCollectionNames)
189   Перебор — for (const FName& AssetCollectionName : AssetCollectionNames)
191     Если (InValue.CompareName(AssetCollectionName, InTextComparisonMode))
193       Возвращает true
198 Возвращает false
```

<a id="sym-164063"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::TestComplexExpression

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 201 · function

```
bool FFrontendFilter_TextFilterExpressionContext_HackCopy::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 201–303

```
204 Если (InKey == NameKeyName)
207   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
209     Возвращает false
212   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(AssetPtr->AssetName, InValue, InTextComparisonMode);
213   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
217 Если (InKey == PathKeyName)
220   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
222     Возвращает false
226   Объявляет — bool bIsMatch = false;
227   Если (InTextComparisonMode == ETextFilterTextComparisonMode::Partial)
229     Записывает в bIsMatch значение TextFilterUtils::TestBasicStringExpression(AssetPtr->GetObjectPathString(), InValue, InTextComparisonMode)
231   Иначе
233     Записывает в bIsMatch значение TextFilterUtils::TestBasicStringExpression(AssetPtr->GetObjectPathString(), InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(AssetPtr->PackageName, InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(AssetPtr->PackagePath, InValue, InTextComparisonMode)
237   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
241 Если (InKey == ClassKeyName || InKey == TypeKeyName)
244   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
246     Возвращает false
249   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(AssetPtr->AssetClassPath.ToString(), InValue, InTextComparisonMode);
250   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
254 Если (InKey == CollectionKeyName || InKey == TagKeyName)
257   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
259     Возвращает false
262   Объявляет — bool bFoundMatch = false;
263   Перебор — for (const FName& AssetCollectionName : AssetCollectionNames)
265     Если (TextFilterUtils::TestBasicStringExpression(AssetCollectionName, InValue, InTextComparisonMode))
267       Записывает в bFoundMatch значение true
268       Выходит из ближайшего цикла или switch — break;
272   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bFoundMatch : !bFoundMatch
277 Объявляет — auto GetMetaDataValue = [this, &InKey](FString& OutMetaDataValue) -> bool { // Check for a literal key if (AssetPtr->GetTagValue(InKey, OutMetaDataValue)) { return true; } // Check for an alias key const FName LiteralKey = FFrontendFilter_AssetPropertyTagAliases_HackCopy::Get().GetSourceTagFromAlias(*AssetPtr, InKey); if (!LiteralKey.IsNone() && AssetPtr->GetTagValue(LiteralKey, OutMetaDataValue)) { return true; } return false; };
295 Объявляет — FString MetaDataValue;
296 Если (GetMetaDataValue(MetaDataValue))
298   Возвращает TextFilterUtils::TestComplexExpression(MetaDataValue, InValue, InComparisonOperation, InTextComparisonMode)
302 Возвращает false
```

<a id="sym-164064"></a>

## FFrontendFilter_TextFilterExpressionContext_HackCopy::TestComplexExpression::__anon4d60a1f30102

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 278 · function

```
bool FFrontendFilter_TextFilterExpressionContext_HackCopy::TestComplexExpression::__anon4d60a1f30102(FString& OutMetaDataValue)
```

Лямбда AST · строки 278–293

```
277 Захват лямбды — [this, &InKey]
280 Если (AssetPtr->GetTagValue(InKey, OutMetaDataValue))
282   Возвращает true
286 Объявляет — const FName LiteralKey = FFrontendFilter_AssetPropertyTagAliases_HackCopy::Get().GetSourceTagFromAlias(*AssetPtr, InKey);
287 Если (!LiteralKey.IsNone() && AssetPtr->GetTagValue(LiteralKey, OutMetaDataValue))
289   Возвращает true
292 Возвращает false
```

<a id="sym-164065"></a>

## FAssetRegistrySearchProvider::Search

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 339 · function

```
void FAssetRegistrySearchProvider::Search(FSearchQueryPtr SearchQuery)
```

AST · строки 339–381

```
341 Вызывает Async(EAsyncExecution::LargeThreadPool, [SearchQuery]() mutable { TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAssetRegistrySearchProvider Async Search"); const IAssetRegistry& Registry = FAssetRegistryModule::GetRegistry(); // Start by gathering all assets. TArray<FAssetData> Assets; Registry.GetAllAssets(Assets, true /* bIncludeOnlyOnDiskAssets */ ); FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex); TextFilterExpressionEvaluator.SetFilterText(FText::FromString(SearchQuery->QueryText)); FFrontendFilter_TextFilterExpressionContext_HackCopy TextFilterExpressionContext; TArray<FSearchRecord> SearchResults; for (auto AssetIter = Assets.CreateIterator(); AssetIter; ++AssetIter) { const FAssetData& Asset = *AssetIter; TextFilterExpressionContext.SetAsset(&Asset); if (TextFilterExpressionEvaluator.TestTextFilter(TextFilterExpressionContext)) { FSearchRecord Record; Record.AssetPath = Asset.GetObjectPathString(); Record.AssetName = Asset.AssetName.ToString(); Record.AssetClass = Asset.AssetClassPath; const float WorstCase = Record.AssetName.Len() + SearchQuery->QueryText.Len(); Record.Score = -50.0f * (1.0f - (Algo::LevenshteinDistance(Record.AssetName.ToLower(), SearchQuery->QueryText.ToLower()) / WorstCase)); SearchResults.Add(Record); } TextFilterExpressionContext.ClearAsset(); } Async(EAsyncExecution::TaskGraphMainThread, [SearchQuery, SearchResults = MoveTemp(SearchResults)]() mutable { if (FSearchQuery::ResultsCallbackFunction ResultsCallback = SearchQuery->GetResultsCallback()) { ResultsCallback(MoveTemp(SearchResults)); } }); })
```

<a id="sym-164066"></a>

## FAssetRegistrySearchProvider::Search::__anon4d60a1f30202

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 341 · function

```
FAssetRegistrySearchProvider::Search::__anon4d60a1f30202()
```

Лямбда AST · строки 341–380

```
341 Захват лямбды — [SearchQuery]
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAssetRegistrySearchProvider Async Search")
344 Объявляет — const IAssetRegistry& Registry = FAssetRegistryModule::GetRegistry();
347 Объявляет — TArray<FAssetData> Assets;
348 Вызывает Registry.GetAllAssets(Assets, true /* bIncludeOnlyOnDiskAssets */ )
350 Объявляет — FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex);
351 Вызывает TextFilterExpressionEvaluator.SetFilterText(FText::FromString(SearchQuery->QueryText))
352 Объявляет — FFrontendFilter_TextFilterExpressionContext_HackCopy TextFilterExpressionContext;
354 Объявляет — TArray<FSearchRecord> SearchResults;
355 Цикл — for (auto AssetIter = Assets.CreateIterator(); AssetIter; ++AssetIter)
357   Объявляет — const FAssetData& Asset = *AssetIter;
358   Вызывает TextFilterExpressionContext.SetAsset(&Asset)
359   Если (TextFilterExpressionEvaluator.TestTextFilter(TextFilterExpressionContext))
361     Объявляет — FSearchRecord Record;
362     Записывает в Record.AssetPath значение Asset.GetObjectPathString()
363     Записывает в Record.AssetName значение Asset.AssetName.ToString()
364     Записывает в Record.AssetClass значение Asset.AssetClassPath
366     Объявляет — const float WorstCase = Record.AssetName.Len() + SearchQuery->QueryText.Len();
367     Записывает в Record.Score значение -50.0f * (1.0f - (Algo::LevenshteinDistance(Record.AssetName.ToLower(), SearchQuery->QueryText.ToLower()) / WorstCase))
369     Вызывает SearchResults.Add(Record)
371   Вызывает TextFilterExpressionContext.ClearAsset()
374 Вызывает Async(EAsyncExecution::TaskGraphMainThread, [SearchQuery, SearchResults = MoveTemp(SearchResults)]() mutable { if (FSearchQuery::ResultsCallbackFunction ResultsCallback = SearchQuery->GetResultsCallback()) { ResultsCallback(MoveTemp(SearchResults)); } })
```

<a id="sym-164067"></a>

## FAssetRegistrySearchProvider::Search::__anon4d60a1f30202::__anon4d60a1f30302

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.cpp, строка 374 · function

```
FAssetRegistrySearchProvider::Search::__anon4d60a1f30202::__anon4d60a1f30302()
```

Лямбда AST · строки 374–379

```
374 Захват лямбды — [SearchQuery, SearchResults = MoveTemp(SearchResults)]
375 Если (FSearchQuery::ResultsCallbackFunction ResultsCallback = SearchQuery->GetResultsCallback())
377   Вызывает ResultsCallback(MoveTemp(SearchResults))
```

<a id="sym-164068"></a>

## FAssetRegistrySearchProvider::~FAssetRegistrySearchProvider

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.h, строка 10 · function

```
FAssetRegistrySearchProvider::~FAssetRegistrySearchProvider()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-164069"></a>

## FAssetRegistrySearchProvider::Search

Plugins/Editor/AssetSearch/Source/Private/Providers/AssetRegistrySearchProvider.h, строка 11 · prototype

```
void FAssetRegistrySearchProvider::Search(FSearchQueryPtr SearchQuery)
```

[Разбор связанной реализации](symbols-0165.md#sym-164065)

<a id="sym-164070"></a>

## StaticGetNativeClassName

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 21 · function

```
FName StaticGetNativeClassName(const UClass * InClass)
```

AST · строки 21–29

```
23 Цикл с условием — while (InClass && !InClass->HasAnyClassFlags(CLASS_Native))
25   Записывает в InClass значение InClass->GetSuperClass()
28 Возвращает InClass ? InClass->GetFName() : NAME_None
```

<a id="sym-164071"></a>

## FSearchSerializer::FSearchSerializer

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 31 · function

```
FSearchSerializer::FSearchSerializer(const FAssetData & InAsset,FArchive & InAr)
```

AST · строки 31–35

```
32 Инициализирует — : JsonWriter(TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&InAr))
34 Вызывает Initialize(InAsset)
```

<a id="sym-164072"></a>

## FSearchSerializer::FSearchSerializer

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 37 · function

```
FSearchSerializer::FSearchSerializer(const FAssetData & InAsset,FString * const Stream)
```

AST · строки 37–41

```
38 Инициализирует — : JsonWriter(TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(Stream))
40 Вызывает Initialize(InAsset)
```

<a id="sym-164073"></a>

## FSearchSerializer::Initialize

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 43 · function

```
void FSearchSerializer::Initialize(const FAssetData & InAsset)
```

AST · строки 43–56

```
45 Записывает в AssetData значение InAsset
47 Вызывает JsonWriter->WriteObjectStart()
49 Вызывает JsonWriter->WriteValue(TEXT("version"), GetVersion())
55 Вызывает JsonWriter->WriteObjectStart(TEXT("indexers"))
```

<a id="sym-164074"></a>

## FSearchSerializer::~FSearchSerializer

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 58 · function

```
FSearchSerializer::~FSearchSerializer()
```

AST · строки 58–63

```
60 Вызывает JsonWriter->WriteObjectEnd()
61 Вызывает JsonWriter->WriteObjectEnd()
62 Вызывает JsonWriter->Close()
```

<a id="sym-164075"></a>

## FSearchSerializer::GetVersion

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 65 · function

```
int32 FSearchSerializer::GetVersion()
```

AST · строки 65–68

```
67 Возвращает (int32)ESearchIndexVersion::LatestVersion
```

<a id="sym-164076"></a>

## FSearchSerializer::IndexAsset

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 70 · function

```
bool FSearchSerializer::IndexAsset(const UObject * InAsset,const TMap<FName,TUniquePtr<IAssetIndexer>> & Indexers)
```

AST · строки 70–104

```
72 Если (InAsset == nullptr)
74   Возвращает false
77 Объявляет — bool bWasIndexed = false;
79 Объявляет — UClass* IndexableClass = InAsset->GetClass();
80 Цикл с условием — while (IndexableClass)
82   Если (const TUniquePtr<IAssetIndexer>* IndexerPtr = Indexers.Find(IndexableClass->GetFName()))
84     Объявляет — IAssetIndexer* Indexer = IndexerPtr->Get();
86     Записывает в bWasIndexed значение true
87     Вызывает BeginIndexer(Indexer)
88     Вызывает Indexer->IndexAsset(InAsset, *this)
89     Вызывает EndIndexer()
92   Записывает в IndexableClass значение IndexableClass->GetSuperClass()
96 Объявляет — TArray<UObject*> TempNestedAssets = NestedAssets;
97 Вызывает NestedAssets.Reset()
98 Перебор — for (UObject* NestedAsset : TempNestedAssets)
100   Вызывает IndexAsset(NestedAsset, Indexers)
103 Возвращает true
```

<a id="sym-164077"></a>

## FSearchSerializer::BeginIndexer

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 106 · function

```
void FSearchSerializer::BeginIndexer(const IAssetIndexer * InIndexer)
```

AST · строки 106–115

```
108 Вызывает check(CurrentIndexer == nullptr)
109 Записывает в CurrentIndexer значение InIndexer
111 Вызывает JsonWriter->WriteObjectStart(InIndexer->GetName())
112 Вызывает JsonWriter->WriteValue(TEXT("version"), InIndexer->GetVersion())
114 Вызывает JsonWriter->WriteArrayStart(TEXT("objects"))
```

<a id="sym-164078"></a>

## FSearchSerializer::EndIndexer

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 117 · function

```
void FSearchSerializer::EndIndexer()
```

AST · строки 117–123

```
119 Вызывает JsonWriter->WriteArrayEnd()
120 Вызывает JsonWriter->WriteObjectEnd()
122 Записывает в CurrentIndexer значение nullptr
```

<a id="sym-164079"></a>

## FSearchSerializer::BeginIndexingObject

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 125 · function

```
void FSearchSerializer::BeginIndexingObject(const UObject * InObject,const FText & InFriendlyName)
```

AST · строки 125–128

```
127 Вызывает BeginIndexingObject(InObject, *FTextInspector::GetSourceString(InFriendlyName))
```

<a id="sym-164080"></a>

## FSearchSerializer::BeginIndexingObject

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 130 · function

```
void FSearchSerializer::BeginIndexingObject(const UObject * InObject,const FString & InFriendlyName)
```

AST · строки 130–139

```
132 Вызывает ensure(CurrentObject == nullptr)
133 Вызывает ensure(InObject->GetOutermost()->GetFName() == AssetData.PackageName)
135 Записывает в CurrentObject значение InObject
136 Записывает в CurrentObjectName значение InFriendlyName
137 Записывает в CurrentObjectClass значение StaticGetNativeClassName(InObject->GetClass()).ToString()
138 Записывает в CurrentObjectPath значение InObject->GetPathName()
```

<a id="sym-164081"></a>

## FSearchSerializer::IndexNestedAsset

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 141 · function

```
void FSearchSerializer::IndexNestedAsset(UObject * InNestedAsset)
```

Передаёт управление NestedAssets.Add с аргументами InNestedAsset. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает NestedAssets.Add(InNestedAsset)
```

<a id="sym-164082"></a>

## FSearchSerializer::EndIndexingObject

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 146 · function

```
void FSearchSerializer::EndIndexingObject()
```

AST · строки 146–192

```
148 Если (Values.Num() > 0)
150   Вызывает JsonWriter->WriteObjectStart()
151   Вызывает JsonWriter->WriteValue(TEXT("name"), CurrentObjectName)
152   Вызывает JsonWriter->WriteValue(TEXT("path"), CurrentObjectPath)
153   Вызывает JsonWriter->WriteValue(TEXT("native_class"), CurrentObjectClass)
155   Вызывает JsonWriter->WriteArrayStart(TEXT("properties"))
157   Перебор — for (const FIndexedValue& IndexedValue : Values)
159     Вызывает JsonWriter->WriteObjectStart()
161     Вызывает JsonWriter->WriteValue(TEXT("name"), IndexedValue.PropertyName)
162     Вызывает JsonWriter->WriteValue(TEXT("field"), IndexedValue.PropertyFieldClass)
164     Если (IndexedValue.PropertyClass != NAME_None)
166       Вызывает JsonWriter->WriteValue(TEXT("class"), IndexedValue.PropertyClass.ToString())
169     Если (!IndexedValue.Text.IsEmpty())
171       Вызывает JsonWriter->WriteValue(TEXT("value_text"), IndexedValue.Text)
174     Если (!IndexedValue.HiddenText.IsEmpty())
176       Вызывает JsonWriter->WriteValue(TEXT("value_hidden"), IndexedValue.HiddenText)
179     Вызывает JsonWriter->WriteObjectEnd()
182   Вызывает JsonWriter->WriteArrayEnd()
184   Вызывает JsonWriter->WriteObjectEnd()
187 Вызывает Values.Reset()
189 Записывает в CurrentObject значение nullptr
190 Вызывает CurrentObjectClass.Reset()
191 Вызывает CurrentObjectPath.Reset()
```

<a id="sym-164083"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 194 · function

```
void FSearchSerializer::IndexProperty(const FString & InName,const FText & InValue)
```

AST · строки 194–197

```
196 Вызывает IndexProperty(*FTextProperty::StaticClass(), nullptr, InName, *FTextInspector::GetSourceString(InValue))
```

<a id="sym-164084"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 199 · function

```
void FSearchSerializer::IndexProperty(const FString & InName,const FName & InValue)
```

AST · строки 199–202

```
201 Вызывает IndexProperty(*FNameProperty::StaticClass(), nullptr, InName, InValue.ToString())
```

<a id="sym-164085"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 204 · function

```
void FSearchSerializer::IndexProperty(const FString & InName,const FString & InValue)
```

AST · строки 204–207

```
206 Вызывает IndexProperty(*FStrProperty::StaticClass(), nullptr, InName, InValue)
```

<a id="sym-164086"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 209 · function

```
void FSearchSerializer::IndexProperty(const UClass * InPropertyClass,const FString & InName,const FString & InValue)
```

AST · строки 209–212

```
211 Вызывает IndexProperty(*FObjectProperty::StaticClass(), InPropertyClass, InName, InValue)
```

<a id="sym-164087"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 214 · function

```
void FSearchSerializer::IndexProperty(const UClass * InPropertyClass,const FString & InName,const FText & InValue)
```

AST · строки 214–217

```
216 Вызывает IndexProperty(*FObjectProperty::StaticClass(), InPropertyClass, InName, *FTextInspector::GetSourceString(InValue))
```

<a id="sym-164088"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 219 · function

```
void FSearchSerializer::IndexProperty(const FProperty * InProperty,const FString & InValue)
```

AST · строки 219–223

```
221 Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty);
222 Вызывает IndexProperty(*InProperty->GetClass(), ObjectProperty ? ObjectProperty->PropertyClass : nullptr, InProperty->GetDisplayNameText().ToString(), InValue)
```

<a id="sym-164089"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Private/SearchSerializer.cpp, строка 225 · function

```
void FSearchSerializer::IndexProperty(const FFieldClass & InPropertyFieldClass,const UClass * InPropertyClass,const FString & InName,const FString & InValue)
```

AST · строки 225–246

```
227 Если (ensure(CurrentObject))
230   Если (InValue.IsEmpty())
232     Завершает вызов без значения
235   Объявляет — FIndexedValue& IndexedValue = Values.Emplace_GetRef();
236   Записывает в IndexedValue.PropertyName значение InName
237   Записывает в IndexedValue.PropertyFieldClass значение InPropertyFieldClass.GetName()
238   Записывает в IndexedValue.PropertyClass значение StaticGetNativeClassName(InPropertyClass)
239   Записывает в IndexedValue.Text значение InValue
```

<a id="sym-164090"></a>

## USearchProjectSettings::USearchProjectSettings

Plugins/Editor/AssetSearch/Source/Private/Settings/SearchProjectSettings.cpp, строка 7 · function

```
USearchProjectSettings::USearchProjectSettings()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-164091"></a>

## USearchProjectSettings::USearchProjectSettings

Plugins/Editor/AssetSearch/Source/Private/Settings/SearchProjectSettings.h, строка 26 · prototype

```
USearchProjectSettings::USearchProjectSettings()
```

[Разбор связанной реализации](symbols-0165.md#sym-164090)

<a id="sym-164092"></a>

## USearchUserSettings::USearchUserSettings

Plugins/Editor/AssetSearch/Source/Private/Settings/SearchUserSettings.cpp, строка 7 · function

```
USearchUserSettings::USearchUserSettings()
```

AST · строки 7–16

```
9 Записывает в DefaultOptions.ParallelDownloads значение 100
10 Записывает в DefaultOptions.DownloadProcessRate значение 30
11 Записывает в DefaultOptions.AssetScanRate значение 1000
13 Записывает в BackgroundtOptions.ParallelDownloads значение 1
14 Записывает в BackgroundtOptions.DownloadProcessRate значение 30
15 Записывает в BackgroundtOptions.AssetScanRate значение 200
```

<a id="sym-164093"></a>

## USearchUserSettings::GetPerformanceOptions

Plugins/Editor/AssetSearch/Source/Private/Settings/SearchUserSettings.cpp, строка 18 · function

```
const FSearchPerformance & USearchUserSettings::GetPerformanceOptions() const
```

Границы Ctags · строки 18–21

```
20 Возвращает (SearchInForeground > 0) ? DefaultOptions : BackgroundtOptions
```

<a id="sym-164094"></a>

## USearchUserSettings::USearchUserSettings

Plugins/Editor/AssetSearch/Source/Private/Settings/SearchUserSettings.h, строка 32 · prototype

```
USearchUserSettings::USearchUserSettings()
```

[Разбор связанной реализации](symbols-0165.md#sym-164092)

<a id="sym-164095"></a>

## USearchUserSettings::GetPerformanceOptions

Plugins/Editor/AssetSearch/Source/Private/Settings/SearchUserSettings.h, строка 60 · prototype

```
const FSearchPerformance & USearchUserSettings::GetPerformanceOptions() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164093)

<a id="sym-164096"></a>

## IsPropertyIndexable

Plugins/Editor/AssetSearch/Source/Private/Utility/IndexerUtilities.cpp, строка 8 · function

```
bool IsPropertyIndexable(const TPropertyValueIterator<FProperty> & It,const FProperty * Property)
```

AST · строки 8–35

```
11 Если (Property->HasAnyPropertyFlags(CPF_Transient))
13   Возвращает false
17 Если (!Property->HasAnyPropertyFlags(CPF_Edit | CPF_BlueprintVisible | CPF_AssetRegistrySearchable))
19   Объявляет — TArray<const FProperty*> PropertyChain;
20   Вызывает It.GetPropertyChain(PropertyChain)
22   Если (PropertyChain.Num() > 0)
25     Если (CastField<FArrayProperty>(PropertyChain.Last()) || CastField<FSetProperty>(PropertyChain.Last()) || CastField<FMapProperty>(PropertyChain.Last()))
27       Возвращает true
31   Возвращает false
34 Возвращает true
```

<a id="sym-164097"></a>

## FIndexerUtilities::IterateIndexableProperties

Plugins/Editor/AssetSearch/Source/Private/Utility/IndexerUtilities.cpp, строка 37 · function

```
void FIndexerUtilities::IterateIndexableProperties(const UObject * InObject,TFunctionRef<void (const FProperty *,const FString &)> Callback)
```

AST · строки 37–40

```
39 Вызывает IterateIndexableProperties(InObject->GetClass(), InObject, Callback)
```

<a id="sym-164098"></a>

## FIndexerUtilities::IterateIndexableProperties

Plugins/Editor/AssetSearch/Source/Private/Utility/IndexerUtilities.cpp, строка 42 · function

```
void FIndexerUtilities::IterateIndexableProperties(const UStruct * InStruct,const void * InStructValue,TFunctionRef<void (const FProperty *,const FString &)> Callback)
```

AST · строки 42–176

```
44 Цикл — for (TPropertyValueIterator<FProperty> It(InStruct, InStructValue, EPropertyValueIteratorFlags::FullRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
46   Объявляет — const FProperty* Property = It.Key();
49   Если (!IsPropertyIndexable(It, Property))
51     Вызывает It.SkipRecursiveProperty()
52     Переходит к следующей итерации — continue;
55   Объявляет — void const* ValuePtr = It.Value();
57   Объявляет — FString Text;
58   Если (const FNameProperty* NameProperty = CastField<FNameProperty>(Property))
60     Объявляет — const FName Value = NameProperty->GetPropertyValue(ValuePtr);
61     Если (!Value.IsNone())
63       Записывает в Text значение Value.ToString()
66   Иначе
66     Если (const FStrProperty* StringProperty = CastField<FStrProperty>(Property))
68       Записывает в Text значение StringProperty->GetPropertyValue(ValuePtr)
70     Иначе
70       Если (const FTextProperty* TextProperty = CastField<FTextProperty>(Property))
72         Объявляет — const FText Value = TextProperty->GetPropertyValue(ValuePtr);
73         Записывает в Text значение *FTextInspector::GetSourceString(Value)
75       Иначе
75         Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
77           Если (const UEnum* Enum = ByteProperty->Enum)
79             Объявляет — const int64 Value = ByteProperty->GetSignedIntPropertyValue(ValuePtr);
80             Объявляет — FText DisplayName = Enum->GetDisplayNameTextByValue(Value);
81             Записывает в Text значение *FTextInspector::GetSourceString(DisplayName)
84         Иначе
84           Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
86             Объявляет — const int64 Value = EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(ValuePtr);
87             Объявляет — FText DisplayName = EnumProperty->GetEnum()->GetDisplayNameTextByValue(Value);
88             Записывает в Text значение *FTextInspector::GetSourceString(DisplayName)
90           Иначе
90             Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
92               Если (const UObject* Object = ObjectProperty->GetPropertyValue(ValuePtr))
94                 Если (Object->HasAnyFlags(RF_Public) && Object->IsAsset())
96                   Записывает в Text значение Object->GetName()
98                 Иначе
98                   Если (Object->HasAnyFlags(RF_Transient))
101                     Переходит к следующей итерации — continue;
107                   Иначе
107                     Если (Property->HasAllPropertyFlags(CPF_ExportObject) && Object->GetClass()->HasAllClassFlags(CLASS_EditInlineNew))
110                       Вызывает IterateIndexableProperties(Object, Callback)
111                       Переходит к следующей итерации — continue;
115             Иначе
115               Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
117                 Объявляет — FSoftObjectPtr SoftObject = SoftObjectProperty->GetPropertyValue(ValuePtr);
118                 Если (!SoftObject.IsNull())
120                   Объявляет — const FSoftObjectPath& SoftObjectPath = SoftObject.ToSoftObjectPath();
121                   Записывает в Text значение SoftObject.GetAssetName()
125                   Если (!SoftObjectPath.GetSubPathString().IsEmpty())
127                     Вызывает Text.Append(TEXT(".")).Append(SoftObjectPath.GetSubPathString())
131               Иначе
131                 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
133                   Если (StructProperty->Struct == FGameplayTag::StaticStruct())
135                     Объявляет — const FGameplayTag* GameplayTag = static_cast<const FGameplayTag*>(ValuePtr);
136                     Записывает в Text значение GameplayTag->GetTagName().ToString()
138                     Вызывает It.SkipRecursiveProperty()
140                   Иначе
140                     Если (StructProperty->Struct == FGameplayTagContainer::StaticStruct())
142                       Объявляет — const FGameplayTagContainer* GameplayTagContainer = static_cast<const FGameplayTagContainer*>(ValuePtr);
143                       Цикл — for (auto TagIter = GameplayTagContainer->CreateConstIterator(); TagIter; ++TagIter)
145                         Записывает в Text значение TagIter->GetTagName().ToString()
146                         Вызывает Callback(Property, Text)
149                       Вызывает It.SkipRecursiveProperty()
150                       Переходит к следующей итерации — continue;
152                     Иначе
152                       Если (UScriptStruct* ScriptStruct = StructProperty->Struct.Get())
155                         Объявляет — TArray<const FProperty*> PropertyChain;
156                         Вызывает It.GetPropertyChain(PropertyChain)
157                         Объявляет — const bool bIsSearchable = PropertyChain.ContainsByPredicate([](const FProperty* Property) { return Property->HasAnyPropertyFlags(CPF_AssetRegistrySearchable); });
158                         Если (bIsSearchable)
160                           Вызывает ScriptStruct->ExportText(Text, ValuePtr, nullptr, nullptr, PPF_None, nullptr)
171   Если (!Text.IsEmpty())
173     Вызывает Callback(Property, Text)
```

<a id="sym-164099"></a>

## FIndexerUtilities::IterateIndexableProperties::__anon5d2c4d7a0102

Plugins/Editor/AssetSearch/Source/Private/Utility/IndexerUtilities.cpp, строка 157 · function

```
FIndexerUtilities::IterateIndexableProperties::__anon5d2c4d7a0102(const FProperty* Property)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Возвращает Property->HasAnyPropertyFlags(CPF_AssetRegistrySearchable)
```

<a id="sym-164100"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 24 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogObjectBrowser,Log,All)
```

Границы Ctags · строки 24–34

```
30 Если (UObjectInitialized())
32   Операция — GetMutableDefault<USearchUserSettings>()->SearchInForeground--
```

<a id="sym-164101"></a>

## SSearchBrowser::Construct

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 36 · function

```
void SSearchBrowser::Construct(const FArguments & InArgs)
```

AST · строки 36–193

```
38 Объявляет — USearchUserSettings* UserSettings = GetMutableDefault<USearchUserSettings>();
40 Если (!UserSettings->bEnableSearch)
42   Записывает в UserSettings->bEnableSearch значение true
43   Вызывает UserSettings->SaveConfig()
46 Операция — UserSettings->SearchInForeground++
48 Записывает в SortByColumn значение SSearchTreeRow::NAME_ColumnName
49 Записывает в SortMode значение EColumnSortMode::Ascending
52 Записывает в AssetRegistry значение &FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get()
54 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .HintText(LOCTEXT("SearchHint", "Search")) .OnTextCommitted(this, &SSearchBrowser::OnSearchTextCommited) .OnTextChanged(this, &SSearchBrowser::OnSearchTextChanged) .IsSearching(this, &SSearchBrowser::IsSearching) .DelayChangeNotificationsWhileTyping(true) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(SearchTreeView, STreeView< TSharedPtr<FSearchNode> >) .TreeItemsSource(&SearchResults) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SSearchBrowser::HandleListGenerateRow) .OnGetChildren(this, &SSearchBrowser::GetChildrenForInfo) .OnSelectionChanged(this, &SSearchBrowser::HandleListSelectionChanged) .HeaderRow ( SAssignNew(HeaderColumns, SHeaderRow) + SHeaderRow::Column(SSearchTreeRow::NAME_ColumnName) .DefaultLabel(LOCTEXT("ColumnName", "Name")) .FillWidth(70) ) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .Clipping(EWidgetClipping::Inherit) .Text(this, &SSearchBrowser::GetSearchBackgroundText) .Justification(ETextJustify::Center) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 30)) .ColorAndOpacity(FLinearColor(1,1,1,0.05f)) .RenderTransformPivot(FVector2D(0.5, 0.5)) .RenderTransform(FSlateRenderTransform(FQuat2D(FMath::DegreesToRadians(-30.0f)))) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0) [ SNew(SImage) .Image(FSearchStyle::Get().GetBrush("Stats")) .ToolTip( SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SSearchBrowser::GetAdvancedStatus) ] ] ) ] // Asset Stats + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(this, &SSearchBrowser::GetStatusText) ] // Index unindexed items + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(this, &SSearchBrowser::GetUnindexedAssetsText) .ToolTipText(LOCTEXT("AssetsNeedIndexingTooltip", "Click this to open and index the assets that are don't have any index data or their index data was found to be out of date.")) .Visibility_Lambda([] { return GetDefault<USearchUserSettings>()->bShowAssetsNeedingIndexing ? EVisibility::Visible : EVisibility::Collapsed; }) .OnNavigate(this, &SSearchBrowser::HandleForceIndexOfAssetsMissingIndex) ] // View Options Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew( SComboButton ) .ContentPadding(0) .ForegroundColor( FSlateColor::UseForeground() ) .ButtonStyle( FAppStyle::Get(), "ToggleButton" ) .OnGetMenuContent(this, &SSearchBrowser::GetViewMenuWidget) .ButtonContent() [ SNew(SImage) .Image( FAppStyle::GetBrush("GenericViewButton") ) ] ] ] ] ]
192 Вызывает RefreshList()
```

<a id="sym-164102"></a>

## SSearchBrowser::Construct::__anon28487fbf0102

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 168 · function

```
SSearchBrowser::Construct::__anon28487fbf0102
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — []
168 Возвращает GetDefault<USearchUserSettings>()->bShowAssetsNeedingIndexing ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-164103"></a>

## SSearchBrowser::Tick

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 195 · function

```
void SSearchBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 195–212

```
197 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
199 Объявляет — const int32 MinSizeForTypeColumn = 400;
200 Если (HeaderColumns->GetColumns().Num() == 1 && AllottedGeometry.GetLocalSize().X > MinSizeForTypeColumn)
202   Вызывает HeaderColumns->AddColumn( SHeaderRow::Column(SSearchTreeRow::NAME_ColumnType) .DefaultLabel(LOCTEXT("ColumnType", "Type")) .FillWidth(30) )
208 Иначе
208   Если (HeaderColumns->GetColumns().Num() > 1 && AllottedGeometry.GetLocalSize().X < MinSizeForTypeColumn)
210     Вызывает HeaderColumns->RemoveColumn(SSearchTreeRow::NAME_ColumnType)
```

<a id="sym-164104"></a>

## SSearchBrowser::GetViewMenuWidget

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 214 · function

```
TSharedRef<SWidget> SSearchBrowser::GetViewMenuWidget()
```

AST · строки 214–236

```
216 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
218 Вызывает MenuBuilder.BeginSection("Results", LOCTEXT("ShowHeading", "Show"))
220 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleAutoExpandAssets", "Auto Expand Assets"), LOCTEXT("ToggleAutoExpandAssetsToolTip", "When enabled, we automatically expand the assets in the results."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([] { GetMutableDefault<USearchUserSettings>()->bAutoExpandAssets = !GetDefault<USearchUserSettings>()->bAutoExpandAssets; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([] { return GetDefault<USearchUserSettings>()->bAutoExpandAssets; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
233 Вызывает MenuBuilder.EndSection()
235 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-164105"></a>

## SSearchBrowser::GetViewMenuWidget::__anon28487fbf0202

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 225 · function

```
SSearchBrowser::GetViewMenuWidget::__anon28487fbf0202
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Записывает в GetMutableDefault<USearchUserSettings>()->bAutoExpandAssets значение !GetDefault<USearchUserSettings>()->bAutoExpandAssets
```

<a id="sym-164106"></a>

## SSearchBrowser::GetViewMenuWidget::__anon28487fbf0302

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 227 · function

```
SSearchBrowser::GetViewMenuWidget::__anon28487fbf0302
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает GetDefault<USearchUserSettings>()->bAutoExpandAssets
```

<a id="sym-164107"></a>

## SSearchBrowser::GetSearchBackgroundText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 238 · function

```
FText SSearchBrowser::GetSearchBackgroundText() const
```

AST · строки 238–262

```
240 Если (FilterString.Len() > 0 && !IsSearching() && SearchResults.Num() == 0)
242   Возвращает LOCTEXT("FoundNoResults", "¯\\_(ツ)_/¯")
244 Иначе
244   Если (FilterString.Len() == 0)
246     Объявляет — const IAssetSearchModule& SearchModule = IAssetSearchModule::Get();
247     Объявляет — const FSearchStats SearchStats = SearchModule.GetStats();
249     Если (SearchStats.IsUpdating() && SearchStats.TotalRecords > 0)
251       Возвращает FText::Format(LOCTEXT("SearchNumberOfThings", "Search\n{0} Things!"), SearchStats.TotalRecords)
253     Иначе
255       Возвращает LOCTEXT("SearchAllTheThings", "Search\nAll The Things!")
258   Иначе
260     Возвращает FText::GetEmpty()
```

<a id="sym-164108"></a>

## SSearchBrowser::GetStatusText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 264 · function

```
FText SSearchBrowser::GetStatusText() const
```

AST · строки 264–277

```
266 Объявляет — const IAssetSearchModule& SearchModule = IAssetSearchModule::Get();
267 Объявляет — const FSearchStats SearchStats = SearchModule.GetStats();
269 Если (SearchStats.IsUpdating())
271   Возвращает LOCTEXT("Updating", "Updating...  (You can search any time)")
273 Иначе
275   Возвращает LOCTEXT("Ready", "Ready")
```

<a id="sym-164109"></a>

## SSearchBrowser::GetAdvancedStatus

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 279 · function

```
FText SSearchBrowser::GetAdvancedStatus() const
```

AST · строки 279–284

```
281 Объявляет — const IAssetSearchModule& SearchModule = IAssetSearchModule::Get();
282 Объявляет — const FSearchStats SearchStats = SearchModule.GetStats();
283 Возвращает FText::Format(LOCTEXT("AdvancedSearchStatusTextFmt", "Scanning {0}\nProcessing {1}\nUpdating {2}\n\nTotal Records {3}"), SearchStats.Scanning, SearchStats.Processing, SearchStats.Updating, SearchStats.TotalRecords)
```

<a id="sym-164110"></a>

## SSearchBrowser::GetUnindexedAssetsText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 286 · function

```
FText SSearchBrowser::GetUnindexedAssetsText() const
```

AST · строки 286–297

```
288 Объявляет — const IAssetSearchModule& SearchModule = IAssetSearchModule::Get();
289 Объявляет — const FSearchStats SearchStats = SearchModule.GetStats();
291 Если (SearchStats.AssetsMissingIndex > 0)
293   Возвращает FText::Format(LOCTEXT("UnindexedAssetsLinkFormat", "{0} Need Indexing"), SearchStats.AssetsMissingIndex)
296 Возвращает FText::GetEmpty()
```

<a id="sym-164111"></a>

## SSearchBrowser::HandleForceIndexOfAssetsMissingIndex

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 299 · function

```
void SSearchBrowser::HandleForceIndexOfAssetsMissingIndex()
```

AST · строки 299–303

```
301 Объявляет — IAssetSearchModule& SearchModule = IAssetSearchModule::Get();
302 Вызывает SearchModule.ForceIndexOnAssetsMissingIndex()
```

<a id="sym-164112"></a>

## SSearchBrowser::OnRefresh

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 305 · function

```
FReply SSearchBrowser::OnRefresh()
```

AST · строки 305–310

```
307 Вызывает RefreshList()
309 Возвращает FReply::Handled()
```

<a id="sym-164113"></a>

## SSearchBrowser::GetColumnSortMode

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 312 · function

```
EColumnSortMode::Type SSearchBrowser::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 312–320

```
314 Если (SortByColumn == ColumnId)
316   Возвращает SortMode
319 Возвращает EColumnSortMode::None
```

<a id="sym-164114"></a>

## SSearchBrowser::OnColumnSortModeChanged

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 322 · function

```
void SSearchBrowser::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 322–328

```
324 Записывает в SortByColumn значение ColumnId
325 Записывает в SortMode значение InSortMode
327 Вызывает RefreshList()
```

<a id="sym-164115"></a>

## SSearchBrowser::RefreshList

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 330 · function

```
void SSearchBrowser::RefreshList()
```

AST · строки 330–387

```
332 Вызывает SearchResults.Reset()
333 Вызывает SearchResultHierarchy.Reset()
335 Вызывает SearchTreeView->RequestListRefresh()
337 Если (!FilterText.IsEmpty())
340   Объявляет — FSearchQueryPtr ActiveSearch = ActiveSearchPtr.Pin();
341   Если (ActiveSearch)
343     Вызывает ActiveSearch->ClearResultsCallback()
344     Вызывает ActiveSearchPtr.Reset()
348   Объявляет — const bool bAutoExpandAssets = GetDefault<USearchUserSettings>()->bAutoExpandAssets;
350   Объявляет — TWeakPtr<SSearchBrowser> WeakSelf = SharedThis(this);
352   Объявляет — FSearchQueryPtr NewQuery = MakeShared<FSearchQuery, ESPMode::ThreadSafe>(FilterText.ToString());
353   Вызывает NewQuery->SetResultsCallback([this, WeakSelf, bAutoExpandAssets](TArray<FSearchRecord>&& InResults) { check(IsInGameThread()); if (WeakSelf.IsValid()) { for (int32 ResultIndex = 0; ResultIndex < InResults.Num(); ResultIndex++) { AppendResult(MoveTemp(InResults[ResultIndex])); } SearchResults.Reset(); for (auto& Entry : SearchResultHierarchy) { SearchResults.Add(Entry.Value); if (bAutoExpandAssets) { SearchTreeView->SetItemExpansion(Entry.Value, true); } } SearchResults.Sort([](const TSharedPtr<FSearchNode>& A, const TSharedPtr<FSearchNode>& B) { return A->GetMaxScore() < B->GetMaxScore(); }); SearchTreeView->RequestListRefresh(); } })
382   Объявляет — IAssetSearchModule& SearchModule = IAssetSearchModule::Get();
383   Вызывает SearchModule.Search(NewQuery)
385   Записывает в ActiveSearchPtr значение NewQuery
```

<a id="sym-164116"></a>

## SSearchBrowser::RefreshList::__anon28487fbf0402

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 353 · function

```
SSearchBrowser::RefreshList::__anon28487fbf0402(TArray<FSearchRecord>&& InResults)
```

Лямбда AST · строки 353–380

```
353 Захват лямбды — [this, WeakSelf, bAutoExpandAssets]
354 Вызывает check(IsInGameThread())
356 Если (WeakSelf.IsValid())
358   Цикл — for (int32 ResultIndex = 0; ResultIndex < InResults.Num(); ResultIndex++)
360     Вызывает AppendResult(MoveTemp(InResults[ResultIndex]))
363   Вызывает SearchResults.Reset()
364   Перебор — for (auto& Entry : SearchResultHierarchy)
366     Вызывает SearchResults.Add(Entry.Value)
368     Если (bAutoExpandAssets)
370       Вызывает SearchTreeView->SetItemExpansion(Entry.Value, true)
374   Вызывает SearchResults.Sort([](const TSharedPtr<FSearchNode>& A, const TSharedPtr<FSearchNode>& B) { return A->GetMaxScore() < B->GetMaxScore(); })
378   Вызывает SearchTreeView->RequestListRefresh()
```

<a id="sym-164117"></a>

## SSearchBrowser::RefreshList::__anon28487fbf0402::__anon28487fbf0502

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 374 · function

```
SSearchBrowser::RefreshList::__anon28487fbf0402::__anon28487fbf0502(const TSharedPtr<FSearchNode>& A, const TSharedPtr<FSearchNode>& B)
```

Лямбда AST · строки 374–376

```
374 Захват лямбды — []
375 Возвращает A->GetMaxScore() < B->GetMaxScore()
```

<a id="sym-164118"></a>

## SSearchBrowser::AppendResult

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 389 · function

```
void SSearchBrowser::AppendResult(FSearchRecord && InResult)
```

AST · строки 389–401

```
391 Объявляет — TSharedPtr<FAssetNode> ExistingAssetNode = SearchResultHierarchy.FindRef(InResult.AssetPath);
392 Если (!ExistingAssetNode.IsValid())
394   Записывает в ExistingAssetNode значение MakeShared<FAssetNode>(InResult)
395   Вызывает SearchResultHierarchy.Add(InResult.AssetPath, ExistingAssetNode)
397 Иначе
399   Вызывает ExistingAssetNode->Append(InResult)
```

<a id="sym-164119"></a>

## SSearchBrowser::OnSearchTextCommited

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 403 · function

```
void SSearchBrowser::OnSearchTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Передаёт управление TryRefreshingSearch с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает TryRefreshingSearch(InText)
```

<a id="sym-164120"></a>

## SSearchBrowser::OnSearchTextChanged

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 408 · function

```
void SSearchBrowser::OnSearchTextChanged(const FText & InText)
```

AST · строки 408–420

```
410 Объявляет — const int32 Length = InText.ToString().Len();
412 Если (Length > 3)
414   Вызывает TryRefreshingSearch(InText)
416 Иначе
416   Если (Length == 0)
418     Вызывает TryRefreshingSearch(InText)
```

<a id="sym-164121"></a>

## SSearchBrowser::TryRefreshingSearch

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 422 · function

```
void SSearchBrowser::TryRefreshingSearch(const FText & InText)
```

AST · строки 422–431

```
424 Если (FilterText.ToString() != InText.ToString())
426   Записывает в FilterText значение InText
427   Записывает в FilterString значение FilterText.ToString()
429   Вызывает RefreshList()
```

<a id="sym-164122"></a>

## SSearchBrowser::HandleListGenerateRow

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 433 · function

```
TSharedRef<ITableRow> SSearchBrowser::HandleListGenerateRow(TSharedPtr<FSearchNode> ObjectPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 433–438

```
435 Возвращает SNew(SSearchTreeRow, OwnerTable, AssetRegistry, UThumbnailManager::Get().GetSharedThumbnailPool()) .Object(ObjectPtr) .HighlightText(FilterText)
```

<a id="sym-164123"></a>

## SSearchBrowser::GetChildrenForInfo

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 440 · function

```
void SSearchBrowser::GetChildrenForInfo(TSharedPtr<FSearchNode> InNode,TArray<TSharedPtr<FSearchNode>> & OutChildren)
```

Передаёт управление InNode->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает InNode->GetChildren(OutChildren)
```

<a id="sym-164124"></a>

## SSearchBrowser::HandleListSelectionChanged

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 445 · function

```
void SSearchBrowser::HandleListSelectionChanged(TSharedPtr<FSearchNode> InNode,ESelectInfo::Type SelectInfo)
```

AST · строки 445–447

```
446 Пустое тело функции.
```

<a id="sym-164125"></a>

## SSearchBrowser::IsSearching

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.cpp, строка 449 · function

```
bool SSearchBrowser::IsSearching() const
```

Возвращает результат ActiveSearchPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает ActiveSearchPtr.IsValid()
```

<a id="sym-164126"></a>

## SSearchBrowser::SLATE_BEGIN_ARGS

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 26 · function

```
SSearchBrowser::SLATE_BEGIN_ARGS(SSearchBrowser)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-164127"></a>

## SSearchBrowser::~SSearchBrowser

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 31 · prototype

```
SSearchBrowser::~SSearchBrowser()
```

Реализация для этой записи пока не установлена.

<a id="sym-164128"></a>

## SSearchBrowser::Construct

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 38 · prototype

```
void SSearchBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0165.md#sym-164101)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-164129"></a>

## SSearchBrowser::Tick

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 41 · prototype

```
void SSearchBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0165.md#sym-164103)

<a id="sym-164130"></a>

## SSearchBrowser::GetViewMenuWidget

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 45 · prototype

```
TSharedRef<SWidget> SSearchBrowser::GetViewMenuWidget()
```

[Разбор связанной реализации](symbols-0165.md#sym-164104)

<a id="sym-164131"></a>

## SSearchBrowser::GetSearchBackgroundText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 47 · prototype

```
FText SSearchBrowser::GetSearchBackgroundText() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164107)

<a id="sym-164132"></a>

## SSearchBrowser::GetStatusText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 48 · prototype

```
FText SSearchBrowser::GetStatusText() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164108)

<a id="sym-164133"></a>

## SSearchBrowser::GetAdvancedStatus

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 49 · prototype

```
FText SSearchBrowser::GetAdvancedStatus() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164109)

<a id="sym-164134"></a>

## SSearchBrowser::GetUnindexedAssetsText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 50 · prototype

```
FText SSearchBrowser::GetUnindexedAssetsText() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164110)

<a id="sym-164135"></a>

## SSearchBrowser::HandleForceIndexOfAssetsMissingIndex

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 52 · prototype

```
void SSearchBrowser::HandleForceIndexOfAssetsMissingIndex()
```

[Разбор связанной реализации](symbols-0165.md#sym-164111)

<a id="sym-164136"></a>

## SSearchBrowser::OnRefresh

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 54 · prototype

```
FReply SSearchBrowser::OnRefresh()
```

[Разбор связанной реализации](symbols-0165.md#sym-164112)

<a id="sym-164137"></a>

## SSearchBrowser::GetColumnSortMode

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 56 · prototype

```
EColumnSortMode::Type SSearchBrowser::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164113)

<a id="sym-164138"></a>

## SSearchBrowser::OnColumnSortModeChanged

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 57 · prototype

```
void SSearchBrowser::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0165.md#sym-164114)

<a id="sym-164139"></a>

## SSearchBrowser::RefreshList

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 59 · prototype

```
void SSearchBrowser::RefreshList()
```

[Разбор связанной реализации](symbols-0165.md#sym-164115)

<a id="sym-164140"></a>

## SSearchBrowser::AppendResult

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 60 · prototype

```
void SSearchBrowser::AppendResult(FSearchRecord && InResult)
```

[Разбор связанной реализации](symbols-0165.md#sym-164118)

<a id="sym-164141"></a>

## SSearchBrowser::OnSearchTextCommited

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 62 · prototype

```
void SSearchBrowser::OnSearchTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0165.md#sym-164119)

<a id="sym-164142"></a>

## SSearchBrowser::OnSearchTextChanged

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 63 · prototype

```
void SSearchBrowser::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0165.md#sym-164120)

<a id="sym-164143"></a>

## SSearchBrowser::TryRefreshingSearch

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 64 · prototype

```
void SSearchBrowser::TryRefreshingSearch(const FText & InText)
```

[Разбор связанной реализации](symbols-0165.md#sym-164121)

<a id="sym-164144"></a>

## SSearchBrowser::HandleListGenerateRow

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 66 · prototype

```
TSharedRef<ITableRow> SSearchBrowser::HandleListGenerateRow(TSharedPtr<FSearchNode> TransactionInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0165.md#sym-164122)

<a id="sym-164145"></a>

## SSearchBrowser::GetChildrenForInfo

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 67 · prototype

```
void SSearchBrowser::GetChildrenForInfo(TSharedPtr<FSearchNode> InInfo,TArray<TSharedPtr<FSearchNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0165.md#sym-164123)

<a id="sym-164146"></a>

## SSearchBrowser::HandleListSelectionChanged

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 69 · prototype

```
void SSearchBrowser::HandleListSelectionChanged(TSharedPtr<FSearchNode> TransactionInfo,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0165.md#sym-164124)

<a id="sym-164147"></a>

## SSearchBrowser::IsSearching

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchBrowser.h, строка 71 · prototype

```
bool SSearchBrowser::IsSearching() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164125)

<a id="sym-164148"></a>

## SSearchTreeRow::Construct

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.cpp, строка 24 · function

```
void SSearchTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,IAssetRegistry * InAssetRegistry,TSharedPtr<FAssetThumbnailPool> InThumbnailPool)
```

AST · строки 24–34

```
26 Записывает в BrowserObject значение InArgs._Object
27 Записывает в AssetRegistry значение InAssetRegistry
28 Записывает в ThumbnailPool значение InThumbnailPool
30 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-164149"></a>

## SSearchTreeRow::GenerateWidget

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.cpp, строка 36 · function

```
TSharedRef<SWidget> SSearchTreeRow::GenerateWidget()
```

AST · строки 36–40

```
38 Возвращает SNew(STextBlock) .Text(FText::FromString(BrowserObject->GetText()))
```

<a id="sym-164150"></a>

## SSearchTreeRow::GenerateWidgetForColumn

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.cpp, строка 42 · function

```
TSharedRef<SWidget> SSearchTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 42–155

```
44 Объявляет — TSharedRef<SHorizontalBox> HorizBox = SNew(SHorizontalBox);
46 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
48 Если (ColumnName == NAME_ColumnName)
50   Объявляет — TSharedPtr<SWidget> IconWidget;
51   Если (BrowserObject->GetType() == ESearchNodeType::Object)
53     Объявляет — TSharedPtr<FAssetObjectNode> ObjectNode = StaticCastSharedPtr<FAssetObjectNode>(BrowserObject);
55     Если (UClass* ObjectClass = UClass::TryFindTypeSlow<UClass>(*ObjectNode->object_native_class, EFindFirstObjectOptions::ExactClass))
57       Объявляет — FSlateIcon ClassIcon = FSlateIconFinder::FindIconForClass(ObjectClass);
58       Если (ClassIcon.IsSet())
60         Записывает в IconWidget значение SNew(SImage) .Image(ClassIcon.GetIcon())
65   Иначе
65     Если (BrowserObject->GetType() == ESearchNodeType::Asset)
67       Объявляет — TSharedPtr<FAssetNode> ObjectNode = StaticCastSharedPtr<FAssetNode>(BrowserObject);
69       Если (UClass* ObjectClass = UClass::TryFindTypeSlow<UClass>(ObjectNode->AssetClass, EFindFirstObjectOptions::ExactClass))
71         Объявляет — TSharedPtr<IAssetTypeActions> AssetActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(ObjectClass).Pin();
73         Объявляет — FSlateIcon ClassIcon = FSlateIconFinder::FindIconForClass(ObjectClass);
74         Если (ClassIcon.IsSet())
76           Записывает в IconWidget значение SNew(SImage) .Image(ClassIcon.GetIcon()) .ColorAndOpacity(AssetActions.IsValid() ? AssetActions->GetTypeColor() : FColor::White)
83   Операция — HorizBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ]
90   Если (IconWidget.IsValid())
92     Операция — HorizBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 4, 0) [ IconWidget.ToSharedRef() ]
101   Операция — HorizBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ GenerateWidget() ]
108 Иначе
108   Если (ColumnName == NAME_ColumnType)
110     Если (BrowserObject->GetType() == ESearchNodeType::Asset)
112       Объявляет — TSharedPtr<FAssetNode> AssetNode = StaticCastSharedPtr<FAssetNode>(BrowserObject);
114       Операция — HorizBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(AssetNode->AssetClass)) ]
154 Возвращает HorizBox
```

<a id="sym-164151"></a>

## SSearchTreeRow::OnMouseButtonDoubleClick

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.cpp, строка 157 · function

```
FReply SSearchTreeRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 157–206

```
159 Если (BrowserObject->GetType() == ESearchNodeType::Asset)
161   Объявляет — TSharedPtr<FAssetNode> ObjectNode = StaticCastSharedPtr<FAssetNode>(BrowserObject);
163   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ObjectNode->AssetPath)
165 Иначе
165   Если (BrowserObject->GetType() == ESearchNodeType::Object || BrowserObject->GetType() == ESearchNodeType::Property)
167     Объявляет — FSoftObjectPath ReferencePath(BrowserObject->GetObjectPath());
168     Объявляет — UObject* Object = ReferencePath.TryLoad();
170     Если (Object && Object->GetTypedOuter<UBlueprint>())
172       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Object, false)
175     Если (Object && (Object->GetTypedOuter<UMaterial>() || Object->GetTypedOuter<UMaterialFunction>()))
177       Объявляет — const FString& AssetPathName = ReferencePath.GetAssetPathString();
178       Объявляет — UPackage* Package = LoadPackage(NULL, *AssetPathName, LOAD_NoRedirects);
180       Если (Package)
182         Вызывает Package->FullyLoad()
184         Объявляет — FString AssetName = FPaths::GetBaseFilename(AssetPathName);
185         Объявляет — UObject* MaterialObject = FindObject<UObject>(Package, *AssetName);
187         Если (MaterialObject != NULL)
189           Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
190           Вызывает AssetEditorSubsystem->OpenEditorForAsset(MaterialObject)
192           Если (IMaterialEditor* MaterialEditor = (IMaterialEditor*)(AssetEditorSubsystem->FindEditorForAsset(MaterialObject, true)))
194             Вызывает MaterialEditor->JumpToExpression(Cast<UMaterialExpression>(Object))
199     Иначе
201       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ReferencePath.GetAssetPathString())
205 Возвращает FReply::Handled()
```

<a id="sym-164152"></a>

## SSearchTreeRow::SLATE_BEGIN_ARGS

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.h, строка 21 · function

```
SSearchTreeRow::SLATE_BEGIN_ARGS(SSearchTreeRow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-164153"></a>

## SSearchTreeRow::SSearchTreeRow

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.h, строка 34 · function

```
SSearchTreeRow::SSearchTreeRow()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-164154"></a>

## SSearchTreeRow::Construct

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.h, строка 38 · prototype

```
void SSearchTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,IAssetRegistry * InAssetRegistry,TSharedPtr<FAssetThumbnailPool> InThumbnailPool)
```

[Разбор связанной реализации](symbols-0165.md#sym-164148)

<a id="sym-164155"></a>

## SSearchTreeRow::GenerateWidget

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.h, строка 42 · prototype

```
TSharedRef<SWidget> SSearchTreeRow::GenerateWidget()
```

[Разбор связанной реализации](symbols-0165.md#sym-164149)

<a id="sym-164156"></a>

## SSearchTreeRow::GenerateWidgetForColumn

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.h, строка 44 · prototype

```
TSharedRef<SWidget> SSearchTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164150)

<a id="sym-164157"></a>

## SSearchTreeRow::OnMouseButtonDoubleClick

Plugins/Editor/AssetSearch/Source/Private/Widgets/SSearchTreeRow.h, строка 46 · prototype

```
FReply SSearchTreeRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164151)

<a id="sym-164158"></a>

## FSearchNode::~FSearchNode

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 17 · function

```
FSearchNode::~FSearchNode()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-164159"></a>

## FSearchNode::GetChildren

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 18 · function

```
void FSearchNode::GetChildren(TArray<TSharedPtr<FSearchNode>> & OutChildren)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-164160"></a>

## FSearchNode::GetType

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 19 · prototype

```
ESearchNodeType FSearchNode::GetType() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164161"></a>

## FSearchNode::GetText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 20 · prototype

```
FString FSearchNode::GetText() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164162"></a>

## FSearchNode::GetObjectPath

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 21 · prototype

```
FString FSearchNode::GetObjectPath() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164163"></a>

## FSearchNode::GetTotalScore

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 23 · function

```
float FSearchNode::GetTotalScore() const
```

AST · строки 23–23

```
23 Возвращает TotalScore
```

<a id="sym-164164"></a>

## FSearchNode::GetMaxScore

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 24 · function

```
float FSearchNode::GetMaxScore() const
```

AST · строки 24–24

```
24 Возвращает MaxScore
```

<a id="sym-164165"></a>

## FAssetObjectPropertyNode::FAssetObjectPropertyNode

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 34 · function

```
FAssetObjectPropertyNode::FAssetObjectPropertyNode(const FSearchRecord & InResult)
```

AST · строки 34–37

```
35 Инициализирует — : Record(InResult)
36 Пустое тело функции.
```

<a id="sym-164166"></a>

## FAssetObjectPropertyNode::GetType

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 39 · function

```
ESearchNodeType FAssetObjectPropertyNode::GetType() const
```

AST · строки 39–39

```
39 Возвращает ESearchNodeType::Property
```

<a id="sym-164167"></a>

## FAssetObjectPropertyNode::GetText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 40 · function

```
FString FAssetObjectPropertyNode::GetText() const
```

AST · строки 40–43

```
42 Возвращает Record.property_name + TEXT(" = ") + Record.value_text.Replace(TEXT("\n"), TEXT(" "))
```

<a id="sym-164168"></a>

## FAssetObjectPropertyNode::GetObjectPath

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 45 · function

```
FString FAssetObjectPropertyNode::GetObjectPath() const
```

AST · строки 45–48

```
47 Возвращает Record.object_path
```

<a id="sym-164169"></a>

## FAssetObjectNode::FAssetObjectNode

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 56 · function

```
FAssetObjectNode::FAssetObjectNode(const FSearchRecord & InResult)
```

AST · строки 56–62

```
57 Инициализирует — : object_name(InResult.object_name) , object_path(InResult.object_path) , object_native_class(InResult.object_native_class)
61 Вызывает Append(InResult)
```

<a id="sym-164170"></a>

## FAssetObjectNode::Append

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 64 · function

```
void FAssetObjectNode::Append(const FSearchRecord & InResult)
```

AST · строки 64–69

```
66 Вызывает Properties.Add(MakeShared<FAssetObjectPropertyNode>(InResult))
67 Обновляет TotalScore операцией += с InResult.Score
68 Записывает в MaxScore значение FMath::Min(MaxScore, InResult.Score)
```

<a id="sym-164171"></a>

## FAssetObjectNode::GetType

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 71 · function

```
ESearchNodeType FAssetObjectNode::GetType() const
```

AST · строки 71–71

```
71 Возвращает ESearchNodeType::Object
```

<a id="sym-164172"></a>

## FAssetObjectNode::GetChildren

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 73 · function

```
void FAssetObjectNode::GetChildren(TArray<TSharedPtr<FSearchNode>> & OutChildren)
```

AST · строки 73–79

```
75 Перебор — for (TSharedPtr<FAssetObjectPropertyNode>& Property : Properties)
77   Вызывает OutChildren.Add(Property)
```

<a id="sym-164173"></a>

## FAssetObjectNode::GetText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 81 · function

```
FString FAssetObjectNode::GetText() const
```

AST · строки 81–84

```
83 Возвращает object_name
```

<a id="sym-164174"></a>

## FAssetObjectNode::GetObjectPath

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 86 · function

```
FString FAssetObjectNode::GetObjectPath() const
```

AST · строки 86–89

```
88 Возвращает object_path
```

<a id="sym-164175"></a>

## FAssetNode::FAssetNode

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 101 · function

```
FAssetNode::FAssetNode(const FSearchRecord & InResult)
```

AST · строки 101–107

```
102 Инициализирует — : AssetName(InResult.AssetName) , AssetPath(InResult.AssetPath) , AssetClass(InResult.AssetClass.ToString())
106 Вызывает Append(InResult)
```

<a id="sym-164176"></a>

## FAssetNode::Append

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 109 · function

```
void FAssetNode::Append(const FSearchRecord & InResult)
```

AST · строки 109–138

```
111 Если (InResult.object_path == AssetPath)
113   Вызывает Properties.Add(MakeShared<FAssetObjectPropertyNode>(InResult))
114   Обновляет TotalScore операцией += с InResult.Score
115   Записывает в MaxScore значение FMath::Min(MaxScore, InResult.Score)
116   Завершает вызов без значения
119 Если (!InResult.object_path.IsEmpty())
121   Объявляет — TSharedPtr<FAssetObjectNode> ExistingObject = Objects.FindRef(InResult.object_path);
122   Если (!ExistingObject.IsValid())
124     Записывает в ExistingObject значение MakeShared<FAssetObjectNode>(InResult)
125     Вызывает Objects.Add(InResult.object_path, ExistingObject)
127   Иначе
129     Вызывает ExistingObject->Append(InResult)
132   Вызывает SortedObjectArray.Reset()
133   Вызывает Objects.GenerateValueArray(SortedObjectArray)
136 Обновляет TotalScore операцией += с InResult.Score
137 Записывает в MaxScore значение FMath::Min(MaxScore, InResult.Score)
```

<a id="sym-164177"></a>

## FAssetNode::GetType

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 140 · function

```
ESearchNodeType FAssetNode::GetType() const
```

AST · строки 140–140

```
140 Возвращает ESearchNodeType::Asset
```

<a id="sym-164178"></a>

## FAssetNode::GetChildren

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 142 · function

```
void FAssetNode::GetChildren(TArray<TSharedPtr<FSearchNode>> & OutChildren)
```

AST · строки 142–153

```
144 Перебор — for (TSharedPtr<FAssetObjectPropertyNode>& Property : Properties)
146   Вызывает OutChildren.Add(Property)
149 Перебор — for (TSharedPtr<FAssetObjectNode>& Object : SortedObjectArray)
151   Вызывает OutChildren.Add(Object)
```

<a id="sym-164179"></a>

## FAssetNode::GetText

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 155 · function

```
FString FAssetNode::GetText() const
```

AST · строки 155–158

```
157 Возвращает AssetName
```

<a id="sym-164180"></a>

## FAssetNode::GetObjectPath

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchModel.h, строка 160 · function

```
FString FAssetNode::GetObjectPath() const
```

AST · строки 160–163

```
162 Возвращает AssetPath
```

<a id="sym-164181"></a>

## FPluginStyleSet::FPluginStyleSet

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.cpp, строка 10 · function

```
FPluginStyleSet::FPluginStyleSet(const FName & InPluginName,const FName & InStyleSetName)
```

AST · строки 10–18

```
11 Инициализирует — : FSlateStyleSet(InStyleSetName == NAME_None ? InPluginName : FName(*(InPluginName.ToString() + TEXT(".") + InStyleSetName.ToString())))
13 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(InPluginName.ToString());
14 Вызывает check(Plugin.IsValid())
16 Вызывает SetContentRoot(Plugin->GetContentDir())
17 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
```

<a id="sym-164182"></a>

## FSearchStyle::FSearchStyle

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.cpp, строка 24 · function

```
FSearchStyle::FSearchStyle()
```

AST · строки 24–34

```
25 Инициализирует — : FPluginStyleSet(TEXT("AssetSearch"))
27 Объявляет — const FVector2D IconSize(20.0f, 20.0f);
28 Объявляет — const FVector2D SmallIconSize(20.0f, 20.0f);
29 Объявляет — const FVector2D LabelIconSize(16.0f, 16.0f);
31 Вызывает Set("Stats", new FSlateImageBrush(RootToContentDir(TEXT("icon_tab_Stats_16x.png")), Icon16x16))
33 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-164183"></a>

## FSearchStyle::~FSearchStyle

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.cpp, строка 36 · function

```
FSearchStyle::~FSearchStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-164184"></a>

## FSearchStyle::Get

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.cpp, строка 41 · function

```
FSearchStyle & FSearchStyle::Get()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FSearchStyle Inst;
44 Возвращает Inst
```

<a id="sym-164185"></a>

## FPluginStyleSet::FPluginStyleSet

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.h, строка 13 · prototype

```
FPluginStyleSet::FPluginStyleSet(const FName & InPluginName,const FName & InStyleSetName=NAME_None)
```

[Разбор связанной реализации](symbols-0165.md#sym-164181)

<a id="sym-164186"></a>

## FSearchStyle::Get

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.h, строка 24 · prototype

```
FSearchStyle & FSearchStyle::Get()
```

[Разбор связанной реализации](symbols-0165.md#sym-164184)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-164187"></a>

## FSearchStyle::FSearchStyle

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.h, строка 28 · prototype

```
FSearchStyle::FSearchStyle()
```

[Разбор связанной реализации](symbols-0165.md#sym-164182)

<a id="sym-164188"></a>

## FSearchStyle::~FSearchStyle

Plugins/Editor/AssetSearch/Source/Private/Widgets/SearchStyle.h, строка 29 · prototype

```
FSearchStyle::~FSearchStyle()
```

[Разбор связанной реализации](symbols-0165.md#sym-164183)

<a id="sym-164189"></a>

## FAssetSearchCommands::FAssetSearchCommands

Plugins/Editor/AssetSearch/Source/Public/AssetSearchCommands.h, строка 11 · prototype

```
FAssetSearchCommands::FAssetSearchCommands()
```

[Разбор связанной реализации](symbols-0164.md#sym-163745)

<a id="sym-164190"></a>

## FAssetSearchCommands::RegisterCommands

Plugins/Editor/AssetSearch/Source/Public/AssetSearchCommands.h, строка 14 · prototype

```
void FAssetSearchCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0164.md#sym-163746)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-164191"></a>

## IAssetIndexer::~IAssetIndexer

Plugins/Editor/AssetSearch/Source/Public/IAssetIndexer.h, строка 14 · prototype

```
IAssetIndexer::~IAssetIndexer()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164192"></a>

## IAssetIndexer::GetName

Plugins/Editor/AssetSearch/Source/Public/IAssetIndexer.h, строка 15 · prototype

```
FString IAssetIndexer::GetName() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164193"></a>

## IAssetIndexer::GetVersion

Plugins/Editor/AssetSearch/Source/Public/IAssetIndexer.h, строка 16 · prototype

```
int32 IAssetIndexer::GetVersion() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164194"></a>

## IAssetIndexer::IndexAsset

Plugins/Editor/AssetSearch/Source/Public/IAssetIndexer.h, строка 17 · prototype

```
void IAssetIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164195"></a>

## IAssetIndexer::GetNestedAssetTypes

Plugins/Editor/AssetSearch/Source/Public/IAssetIndexer.h, строка 23 · function

```
void IAssetIndexer::GetNestedAssetTypes(TArray<UClass * > & OutTypes) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-164196"></a>

## IAssetIndexer::~IAssetIndexer

Plugins/Editor/AssetSearch/Source/Public/IAssetIndexer.h, строка 26 · prototype

```
IAssetIndexer::~IAssetIndexer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-164197"></a>

## FSearchStats::IsUpdating

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 22 · function

```
bool FSearchStats::IsUpdating() const
```

AST · строки 22–25

```
24 Возвращает (Scanning + Processing + Updating) > 0
```

<a id="sym-164198"></a>

## IAssetSearchModule::Get

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 34 · function

```
IAssetSearchModule & IAssetSearchModule::Get()
```

Границы Ctags · строки 34–38

```
36 Объявляет — static const FName ModuleName = "AssetSearch";
37 Возвращает FModuleManager::LoadModuleChecked<IAssetSearchModule>(ModuleName)
```

<a id="sym-164199"></a>

## IAssetSearchModule::IsAvailable

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 40 · function

```
bool IAssetSearchModule::IsAvailable()
```

AST · строки 40–44

```
42 Объявляет — static const FName ModuleName = "AssetSearch";
43 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-164200"></a>

## IAssetSearchModule::GetStats

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 46 · prototype

```
FSearchStats IAssetSearchModule::GetStats() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164201"></a>

## IAssetSearchModule::Search

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 48 · prototype

```
void IAssetSearchModule::Search(FSearchQueryPtr SearchQuery)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164202"></a>

## IAssetSearchModule::ForceIndexOnAssetsMissingIndex

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 50 · prototype

```
void IAssetSearchModule::ForceIndexOnAssetsMissingIndex()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164203"></a>

## IAssetSearchModule::RegisterAssetIndexer

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 52 · prototype

```
void IAssetSearchModule::RegisterAssetIndexer(const UClass * AssetClass,TUniquePtr<IAssetIndexer> && Indexer)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164204"></a>

## IAssetSearchModule::RegisterSearchProvider

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 53 · prototype

```
void IAssetSearchModule::RegisterSearchProvider(FName SearchProviderName,TUniquePtr<ISearchProvider> && InSearchProvider)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164205"></a>

## IAssetSearchModule::~IAssetSearchModule

Plugins/Editor/AssetSearch/Source/Public/IAssetSearchModule.h, строка 58 · function

```
IAssetSearchModule::~IAssetSearchModule()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-164206"></a>

## ISearchProvider::~ISearchProvider

Plugins/Editor/AssetSearch/Source/Public/ISearchProvider.h, строка 10 · function

```
ISearchProvider::~ISearchProvider()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-164207"></a>

## ISearchProvider::Search

Plugins/Editor/AssetSearch/Source/Public/ISearchProvider.h, строка 11 · prototype

```
void ISearchProvider::Search(FSearchQueryPtr SearchQuery)
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-164208"></a>

## FSearchQuery::FSearchQuery

Plugins/Editor/AssetSearch/Source/Public/SearchQuery.h, строка 34 · function

```
FSearchQuery::FSearchQuery(FString InQueryText)
```

AST · строки 34–37

```
35 Инициализирует — : QueryText(InQueryText)
36 Пустое тело функции.
```

<a id="sym-164209"></a>

## FSearchQuery::SetResultsCallback

Plugins/Editor/AssetSearch/Source/Public/SearchQuery.h, строка 41 · function

```
void FSearchQuery::SetResultsCallback(ResultsCallbackFunction InCallback)
```

AST · строки 41–45

```
43 Объявляет — FScopeLock ScopeLock(&CallbackCS);
44 Записывает в Callback значение InCallback
```

<a id="sym-164210"></a>

## FSearchQuery::ClearResultsCallback

Plugins/Editor/AssetSearch/Source/Public/SearchQuery.h, строка 47 · function

```
void FSearchQuery::ClearResultsCallback()
```

AST · строки 47–51

```
49 Объявляет — FScopeLock ScopeLock(&CallbackCS);
50 Записывает в Callback значение ResultsCallbackFunction()
```

<a id="sym-164211"></a>

## FSearchQuery::IsQueryStillImportant

Plugins/Editor/AssetSearch/Source/Public/SearchQuery.h, строка 53 · function

```
bool FSearchQuery::IsQueryStillImportant() const
```

AST · строки 53–56

```
55 Возвращает GetResultsCallback() ? true : false
```

<a id="sym-164212"></a>

## FSearchQuery::GetResultsCallback

Plugins/Editor/AssetSearch/Source/Public/SearchQuery.h, строка 58 · function

```
ResultsCallbackFunction FSearchQuery::GetResultsCallback() const
```

AST · строки 58–66

```
60 Объявляет — ResultsCallbackFunction LocalCallback;
62 Объявляет — FScopeLock ScopeLock(&CallbackCS);
63 Записывает в LocalCallback значение Callback
65 Возвращает LocalCallback
```

<a id="sym-164213"></a>

## FSearchSerializer::FSearchSerializer

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 15 · prototype

```
FSearchSerializer::FSearchSerializer(const FAssetData & InAsset,FArchive & InAr)
```

[Разбор связанной реализации](symbols-0165.md#sym-164071)

<a id="sym-164214"></a>

## FSearchSerializer::FSearchSerializer

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 16 · prototype

```
FSearchSerializer::FSearchSerializer(const FAssetData & InAsset,FString * const Stream)
```

[Разбор связанной реализации](symbols-0165.md#sym-164072)

<a id="sym-164215"></a>

## FSearchSerializer::~FSearchSerializer

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 17 · prototype

```
FSearchSerializer::~FSearchSerializer()
```

[Разбор связанной реализации](symbols-0165.md#sym-164074)

<a id="sym-164216"></a>

## FSearchSerializer::GetVersion

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 19 · prototype

```
int32 FSearchSerializer::GetVersion()
```

[Разбор связанной реализации](symbols-0165.md#sym-164075)

<a id="sym-164217"></a>

## FSearchSerializer::IndexAsset

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 21 · prototype

```
bool FSearchSerializer::IndexAsset(const UObject * InAsset,const TMap<FName,TUniquePtr<IAssetIndexer>> & Indexers)
```

[Разбор связанной реализации](symbols-0165.md#sym-164076)

<a id="sym-164218"></a>

## FSearchSerializer::BeginIndexer

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 23 · prototype

```
void FSearchSerializer::BeginIndexer(const IAssetIndexer * InIndexer)
```

[Разбор связанной реализации](symbols-0165.md#sym-164077)

<a id="sym-164219"></a>

## FSearchSerializer::BeginIndexingObject

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 27 · prototype

```
void FSearchSerializer::BeginIndexingObject(const UObject * InObject,const FString & InFriendlyName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164080)

<a id="sym-164220"></a>

## FSearchSerializer::BeginIndexingObject

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 28 · prototype

```
void FSearchSerializer::BeginIndexingObject(const UObject * InObject,const FText & InFriendlyName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164079)

<a id="sym-164221"></a>

## FSearchSerializer::EndIndexingObject

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 29 · prototype

```
void FSearchSerializer::EndIndexingObject()
```

[Разбор связанной реализации](symbols-0165.md#sym-164082)

<a id="sym-164222"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 33 · prototype

```
void FSearchSerializer::IndexProperty(const FString & InName,const FName & InValue)
```

[Разбор связанной реализации](symbols-0165.md#sym-164084)

<a id="sym-164223"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 34 · prototype

```
void FSearchSerializer::IndexProperty(const FString & InName,const FText & InValue)
```

[Разбор связанной реализации](symbols-0165.md#sym-164083)

<a id="sym-164224"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 35 · prototype

```
void FSearchSerializer::IndexProperty(const FString & InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0165.md#sym-164085)

<a id="sym-164225"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 36 · prototype

```
void FSearchSerializer::IndexProperty(const UClass * InPropertyClass,const FString & InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0165.md#sym-164086)

<a id="sym-164226"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 37 · prototype

```
void FSearchSerializer::IndexProperty(const UClass * InPropertyClass,const FString & InName,const FText & InValue)
```

[Разбор связанной реализации](symbols-0165.md#sym-164087)

<a id="sym-164227"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 38 · prototype

```
void FSearchSerializer::IndexProperty(const FProperty * InProperty,const FString & InValue)
```

[Разбор связанной реализации](symbols-0165.md#sym-164088)

<a id="sym-164228"></a>

## FSearchSerializer::IndexNestedAsset

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 42 · prototype

```
void FSearchSerializer::IndexNestedAsset(UObject * InNestedAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164081)

<a id="sym-164229"></a>

## FSearchSerializer::EndIndexer

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 46 · prototype

```
void FSearchSerializer::EndIndexer()
```

[Разбор связанной реализации](symbols-0165.md#sym-164078)

<a id="sym-164230"></a>

## FSearchSerializer::IndexProperty

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 49 · prototype

```
void FSearchSerializer::IndexProperty(const FFieldClass & InPropertyFieldClass,const UClass * PropertyClass,const FString & InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0165.md#sym-164089)

<a id="sym-164231"></a>

## FSearchSerializer::Initialize

Plugins/Editor/AssetSearch/Source/Public/SearchSerializer.h, строка 52 · prototype

```
void FSearchSerializer::Initialize(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164073)

<a id="sym-164232"></a>

## FIndexerUtilities::IterateIndexableProperties

Plugins/Editor/AssetSearch/Source/Public/Utility/IndexerUtilities.h, строка 18 · prototype

```
UE_API void FIndexerUtilities::IterateIndexableProperties(const UObject * InObject,TFunctionRef<void (const FProperty *,const FString &)> Callback)
```

[Разбор связанной реализации](symbols-0165.md#sym-164097)

<a id="sym-164233"></a>

## FIndexerUtilities::IterateIndexableProperties

Plugins/Editor/AssetSearch/Source/Public/Utility/IndexerUtilities.h, строка 19 · prototype

```
UE_API void FIndexerUtilities::IterateIndexableProperties(const UStruct * InStruct,const void * InStructValue,TFunctionRef<void (const FProperty *,const FString &)> Callback)
```

[Разбор связанной реализации](symbols-0165.md#sym-164098)

<a id="sym-164234"></a>

## BlueprintHeaderViewModule::CreateHeaderViewTab

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 28 · function

```
TSharedRef<SDockTab> BlueprintHeaderViewModule::CreateHeaderViewTab(const FSpawnTabArgs & Args)
```

AST · строки 28–35

```
30 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SBlueprintHeaderView) ]
```

<a id="sym-164235"></a>

## FBlueprintHeaderViewModule::StartupModule

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 42 · function

```
void FBlueprintHeaderViewModule::StartupModule()
```

AST · строки 42–67

```
44 Объявляет — const FVector2D Icon16x16 = FVector2D(16.0);
45 Объявляет — const FString PluginContentDir = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Editor/BlueprintHeaderView/Content")));
46 Записывает в HeaderViewStyleSet значение MakeShared<FSlateStyleSet>("HeaderViewStyle")
47 Вызывает HeaderViewStyleSet->SetContentRoot(PluginContentDir)
48 Вызывает HeaderViewStyleSet->Set("Icons.HeaderView", new FSlateVectorImageBrush(HeaderViewStyleSet->RootToContentDir("BlueprintHeader_16", TEXT(".svg")), Icon16x16))
49 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*HeaderViewStyleSet)
51 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(BlueprintHeaderViewModule::HeaderViewTabName, FOnSpawnTab::CreateStatic(&BlueprintHeaderViewModule::CreateHeaderViewTab)) .SetDisplayName(LOCTEXT("TabTitle", "C++ Header Preview")) .SetTooltipText(LOCTEXT("TooltipText", "Displays a Blueprint Class in C++ Header format.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(HeaderViewStyleSet->GetStyleSetName(), "Icons.HeaderView"))
57 Записывает в HeaderViewTextStyle значение FTextBlockStyle() .SetFont(FCoreStyle::GetDefaultFontStyle("Mono", GetDefault<UBlueprintHeaderViewSettings>()->FontSize)) .SetColorAndOpacity(FSlateColor::UseForeground())
61 Записывает в HeaderViewTableRowStyle значение FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")
62 Записывает в HeaderViewTableRowStyle.ActiveBrush.TintColor значение GetDefault<UBlueprintHeaderViewSettings>()->SelectionColor
63 Записывает в HeaderViewTableRowStyle.ActiveHoveredBrush.TintColor значение GetDefault<UBlueprintHeaderViewSettings>()->SelectionColor
65 Вызывает SetupAssetEditorMenuExtender()
66 Вызывает SetupContentBrowserContextMenuExtender()
```

<a id="sym-164236"></a>

## FBlueprintHeaderViewModule::ShutdownModule

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 69 · function

```
void FBlueprintHeaderViewModule::ShutdownModule()
```

AST · строки 69–83

```
71 Если (ContentBrowserExtenderDelegateHandle.IsValid())
73   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
74   Объявляет — TArray< FContentBrowserMenuExtender_SelectedAssets >& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
75   Вызывает CBMenuExtenderDelegates.RemoveAll([ContentBrowserExtenderDelegateHandle=ContentBrowserExtenderDelegateHandle](const FContentBrowserMenuExtender_SelectedAssets& Delegate) { return Delegate.GetHandle() == ContentBrowserExtenderDelegateHandle; })
81 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*HeaderViewStyleSet)
82 Вызывает HeaderViewStyleSet.Reset()
```

<a id="sym-164237"></a>

## FBlueprintHeaderViewModule::ShutdownModule::__anon79c8e8b00102

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 76 · function

```
FBlueprintHeaderViewModule::ShutdownModule::__anon79c8e8b00102(const FContentBrowserMenuExtender_SelectedAssets& Delegate)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [ContentBrowserExtenderDelegateHandle=ContentBrowserExtenderDelegateHandle]
77 Возвращает Delegate.GetHandle() == ContentBrowserExtenderDelegateHandle
```

<a id="sym-164238"></a>

## FBlueprintHeaderViewModule::IsClassHeaderViewSupported

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 85 · function

```
bool FBlueprintHeaderViewModule::IsClassHeaderViewSupported(const UClass * InClass)
```

AST · строки 85–88

```
87 Возвращает InClass == UBlueprint::StaticClass() || InClass == UUserDefinedStruct::StaticClass()
```

<a id="sym-164239"></a>

## FBlueprintHeaderViewModule::OpenHeaderViewForAsset

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 90 · function

```
void FBlueprintHeaderViewModule::OpenHeaderViewForAsset(FAssetData InAssetData)
```

AST · строки 90–99

```
92 Объявляет — TSharedPtr<SDockTab> HeaderViewTab = FGlobalTabmanager::Get()->TryInvokeTab(BlueprintHeaderViewModule::HeaderViewTabName);
94 Если (HeaderViewTab.IsValid())
96   Объявляет — TSharedRef<SWidget> HeaderViewContentWidget = HeaderViewTab->GetContent();
97   Вызывает StaticCastSharedRef<SBlueprintHeaderView>(HeaderViewContentWidget)->OnAssetSelected(InAssetData)
```

<a id="sym-164240"></a>

## FBlueprintHeaderViewModule::SetupAssetEditorMenuExtender

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 101 · function

```
void FBlueprintHeaderViewModule::SetupAssetEditorMenuExtender()
```

AST · строки 101–131

```
103 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Asset");
104 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("HeaderViewActions");
105 Объявляет — FToolMenuEntry& Entry = Section.AddDynamicEntry("BlueprintHeaderViewCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UAssetEditorToolkitMenuContext* MenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>(); if (MenuContext && MenuContext->Toolkit.IsValid()) { TSharedPtr<FAssetEditorToolkit> Toolkit = MenuContext->Toolkit.Pin(); if (Toolkit->IsActuallyAnAsset() && Toolkit->GetObjectsCurrentlyBeingEdited()->Num() == 1) { for (const UObject* EditedObject : *Toolkit->GetObjectsCurrentlyBeingEdited()) { if (IsClassHeaderViewSupported(EditedObject->GetClass())) { FAssetData BlueprintAssetData(EditedObject); InSection.AddMenuEntry( FName("OpenHeaderView"), LOCTEXT("OpenAssetHeaderView", "Preview Equivalent C++ Header"), LOCTEXT("OpenAssetHeaderViewTooltip", "Provides a preview of what this class could look like in C++"), FSlateIcon(HeaderViewStyleSet->GetStyleSetName(), "Icons.HeaderView"), FUIAction(FExecuteAction::CreateStatic(&FBlueprintHeaderViewModule::OpenHeaderViewForAsset, BlueprintAssetData)) ); } } } } }));
```

<a id="sym-164241"></a>

## FBlueprintHeaderViewModule::SetupAssetEditorMenuExtender::__anon79c8e8b00202

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 106 · function

```
FBlueprintHeaderViewModule::SetupAssetEditorMenuExtender::__anon79c8e8b00202(FToolMenuSection& InSection)
```

Лямбда AST · строки 106–130

```
105 Захват лямбды — []
107 Объявляет — UAssetEditorToolkitMenuContext* MenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>();
108 Если (MenuContext && MenuContext->Toolkit.IsValid())
110   Объявляет — TSharedPtr<FAssetEditorToolkit> Toolkit = MenuContext->Toolkit.Pin();
111   Если (Toolkit->IsActuallyAnAsset() && Toolkit->GetObjectsCurrentlyBeingEdited()->Num() == 1)
113     Перебор — for (const UObject* EditedObject : *Toolkit->GetObjectsCurrentlyBeingEdited())
115       Если (IsClassHeaderViewSupported(EditedObject->GetClass()))
117         Объявляет — FAssetData BlueprintAssetData(EditedObject);
119         Вызывает InSection.AddMenuEntry( FName("OpenHeaderView"), LOCTEXT("OpenAssetHeaderView", "Preview Equivalent C++ Header"), LOCTEXT("OpenAssetHeaderViewTooltip", "Provides a preview of what this class could look like in C++"), FSlateIcon(HeaderViewStyleSet->GetStyleSetName(), "Icons.HeaderView"), FUIAction(FExecuteAction::CreateStatic(&FBlueprintHeaderViewModule::OpenHeaderViewForAsset, BlueprintAssetData)) )
```

<a id="sym-164242"></a>

## FBlueprintHeaderViewModule::SetupContentBrowserContextMenuExtender

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 133 · function

```
void FBlueprintHeaderViewModule::SetupContentBrowserContextMenuExtender()
```

AST · строки 133–139

```
135 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
136 Объявляет — TArray< FContentBrowserMenuExtender_SelectedAssets >& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
137 Вызывает CBMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&FBlueprintHeaderViewModule::OnExtendContentBrowserAssetSelectionMenu))
138 Записывает в ContentBrowserExtenderDelegateHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-164243"></a>

## FBlueprintHeaderViewModule::OnExtendContentBrowserAssetSelectionMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 141 · function

```
TSharedRef<FExtender> FBlueprintHeaderViewModule::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 141–163

```
143 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
145 Если (SelectedAssets.Num() == 1)
147   Если (IsClassHeaderViewSupported(SelectedAssets[0].GetClass()))
149     Вызывает Extender->AddMenuExtension("GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [SelectedAssets](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( LOCTEXT("OpenHeaderView", "Preview Equivalent C++ Header"), LOCTEXT("OpenHeaderViewTooltip", "Provides a preview of what this class could look like in C++"), FSlateIcon(HeaderViewStyleSet->GetStyleSetName(), "Icons.HeaderView"), FUIAction(FExecuteAction::CreateStatic(&FBlueprintHeaderViewModule::OpenHeaderViewForAsset, SelectedAssets[0])) ); }) )
162 Возвращает Extender
```

<a id="sym-164244"></a>

## FBlueprintHeaderViewModule::OnExtendContentBrowserAssetSelectionMenu::__anon79c8e8b00302

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderView.cpp, строка 150 · function

```
FBlueprintHeaderViewModule::OnExtendContentBrowserAssetSelectionMenu::__anon79c8e8b00302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 150–157

```
150 Захват лямбды — [SelectedAssets]
151 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenHeaderView", "Preview Equivalent C++ Header"), LOCTEXT("OpenHeaderViewTooltip", "Provides a preview of what this class could look like in C++"), FSlateIcon(HeaderViewStyleSet->GetStyleSetName(), "Icons.HeaderView"), FUIAction(FExecuteAction::CreateStatic(&FBlueprintHeaderViewModule::OpenHeaderViewForAsset, SelectedAssets[0])) )
```

<a id="sym-164245"></a>

## FHeaderViewSyntaxColors::FHeaderViewSyntaxColors

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderViewSettings.cpp, строка 10 · function

```
FHeaderViewSyntaxColors::FHeaderViewSyntaxColors()
```

AST · строки 10–19

```
11 Инициализирует — : Comment(FStyleColors::AccentGreen.GetSpecifiedColor()) , Error(FStyleColors::Error.GetSpecifiedColor()) , Macro(FStyleColors::AccentPurple.GetSpecifiedColor()) , Typename(0.0f, 0.3f, 0.3f) , Identifier(FStyleColors::White.GetSpecifiedColor()) , Keyword(FStyleColors::AccentBlue.GetSpecifiedColor())
17 Пустое тело функции.
```

<a id="sym-164246"></a>

## UBlueprintHeaderViewSettings::UBlueprintHeaderViewSettings

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderViewSettings.cpp, строка 21 · function

```
UBlueprintHeaderViewSettings::UBlueprintHeaderViewSettings()
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-164247"></a>

## UBlueprintHeaderViewSettings::GetCategoryName

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderViewSettings.cpp, строка 26 · function

```
FName UBlueprintHeaderViewSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TEXT("Plugins")
```

<a id="sym-164248"></a>

## UBlueprintHeaderViewSettings::GetSectionText

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderViewSettings.cpp, строка 31 · function

```
FText UBlueprintHeaderViewSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "BlueprintHeaderViewSettings", "HeaderViewSectionText", "Blueprint Header View". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает NSLOCTEXT("BlueprintHeaderViewSettings", "HeaderViewSectionText", "Blueprint Header View")
```

<a id="sym-164249"></a>

## UBlueprintHeaderViewSettings::GetSectionName

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderViewSettings.cpp, строка 36 · function

```
FName UBlueprintHeaderViewSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Blueprint Header View". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("Blueprint Header View")
```

<a id="sym-164250"></a>

## UBlueprintHeaderViewSettings::PostEditChangeProperty

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/BlueprintHeaderViewSettings.cpp, строка 41 · function

```
void UBlueprintHeaderViewSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 41–62

```
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
45 Если (!PropertyChangedEvent.MemberProperty)
47   Завершает вызов без значения
50 Объявляет — const FName PropertyChangedName = PropertyChangedEvent.MemberProperty->GetFName();
52 Если (PropertyChangedName == GET_MEMBER_NAME_CHECKED(UBlueprintHeaderViewSettings, FontSize))
54   Вызывает FBlueprintHeaderViewModule::HeaderViewTextStyle.SetFontSize(FontSize)
57 Если (PropertyChangedName == GET_MEMBER_NAME_CHECKED(UBlueprintHeaderViewSettings, SelectionColor))
59   Записывает в FBlueprintHeaderViewModule::HeaderViewTableRowStyle.ActiveBrush.TintColor значение SelectionColor
60   Записывает в FBlueprintHeaderViewModule::HeaderViewTableRowStyle.ActiveHoveredBrush.TintColor значение SelectionColor
```

<a id="sym-164251"></a>

## FHeaderViewClassListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.cpp, строка 13 · function

```
FHeaderViewListItemPtr FHeaderViewClassListItem::Create(TWeakObjectPtr<UBlueprint> InBlueprint)
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FHeaderViewClassListItem(InBlueprint))
```

<a id="sym-164252"></a>

## FHeaderViewClassListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.cpp, строка 18 · function

```
void FHeaderViewClassListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

AST · строки 18–34

```
20 Если (!bIsValidName)
22   Если (UBlueprint* Blueprint = Cast<UBlueprint>(InAsset.Get()))
24     Объявляет — TWeakObjectPtr<UBlueprint> WeakBlueprint = Blueprint;
25     Вызывает InMenuBuilder.AddVerifiedEditableText(LOCTEXT("RenameBlueprint", "Rename Blueprint"), LOCTEXT("RenameItemTooltip", "Renames this Blueprint\nThis Blueprint name is not a legal C++ identifier."), FSlateIcon(), FText::FromString(Blueprint->GetName()), FOnVerifyTextChanged::CreateSP(this, &FHeaderViewClassListItem::OnVerifyRenameTextChanged, WeakBlueprint), FOnTextCommitted::CreateSP(this, &FHeaderViewClassListItem::OnRenameTextComitted, WeakBlueprint) )
```

<a id="sym-164253"></a>

## FHeaderViewClassListItem::GetConditionalUClassSpecifiers

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.cpp, строка 36 · function

```
FString FHeaderViewClassListItem::GetConditionalUClassSpecifiers(const UBlueprint * Blueprint) const
```

AST · строки 36–102

```
38 Объявляет — TStringBuilder<256> AdditionalSpecifiers;
40 Если (Blueprint->bGenerateConstClass)
42   Вызывает AdditionalSpecifiers.Append(TEXT(", Const"))
45 Если (Blueprint->bGenerateAbstractClass)
47   Вызывает AdditionalSpecifiers.Append(TEXT(", Abstract"))
50 Если (!Blueprint->BlueprintCategory.IsEmpty())
52   Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT(", Category=\"%s\""), *Blueprint->BlueprintCategory))
55 Если (!Blueprint->HideCategories.IsEmpty())
57   Вызывает AdditionalSpecifiers.Append(TEXT(", HideCategories=("))
59   Цикл — for (int32 HideCategoryIdx = 0; HideCategoryIdx < Blueprint->HideCategories.Num(); ++HideCategoryIdx)
61     Если (HideCategoryIdx == 0)
63       Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT("\"%s\""), *Blueprint->HideCategories[HideCategoryIdx]))
65     Иначе
67       Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT(", \"%s\""), *Blueprint->HideCategories[HideCategoryIdx]))
71   Вызывает AdditionalSpecifiers.Append(TEXT(")"))
74 Если (!Blueprint->BlueprintDisplayName.IsEmpty() || !Blueprint->BlueprintNamespace.IsEmpty())
76   Вызывает AdditionalSpecifiers.Append(TEXT(", meta=("))
78   Объявляет — int32 SpecifierCount = 0;
80   Если (!Blueprint->BlueprintDisplayName.IsEmpty())
82     Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT("DisplayName=\"%s\""), *Blueprint->BlueprintDisplayName))
83     Операция — ++SpecifierCount
86   Если (!Blueprint->BlueprintNamespace.IsEmpty())
88     Если (SpecifierCount > 0)
90       Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT(", Namespace=\"%s\""), *Blueprint->BlueprintNamespace))
92     Иначе
94       Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT("Namespace=\"%s\""), *Blueprint->BlueprintNamespace))
98   Вызывает AdditionalSpecifiers.Append(TEXT(")"))
101 Возвращает AdditionalSpecifiers.ToString()
```

<a id="sym-164254"></a>

## FHeaderViewClassListItem::FHeaderViewClassListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.cpp, строка 104 · function

```
FHeaderViewClassListItem::FHeaderViewClassListItem(TWeakObjectPtr<UBlueprint> InBlueprint)
```

AST · строки 104–157

```
106 Если (UBlueprint* Blueprint = InBlueprint.Get())
109   Вызывает RawItemString.Reserve(512)
110   Вызывает RichTextString.Reserve(512)
114   Объявляет — FString Comment = Blueprint->BlueprintDescription.IsEmpty() ? TEXT("Please add a class description") : Blueprint->BlueprintDescription;
115   Вызывает FormatCommentString(Comment, RawItemString, RichTextString)
121   Объявляет — FString AdditionalSpecifiers = GetConditionalUClassSpecifiers(Blueprint);
124   Обновляет RawItemString операцией += с FString::Printf(TEXT("\nUCLASS(Blueprintable, BlueprintType%s)"), *AdditionalSpecifiers)
125   Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>UCLASS</>(Blueprintable, BlueprintType%s)"), *HeaderViewSyntaxDecorators::MacroDecorator, *AdditionalSpecifiers)
131   Объявляет — const FString BlueprintName = Blueprint->SkeletonGeneratedClass->GetPrefixCPP() + Blueprint->GetName();
133   Объявляет — const UObject* ParentBlueprint = Blueprint->ParentClass->ClassGeneratedBy;
134   Объявляет — FString ParentClassName = FString::Printf(TEXT("%s%s"), ParentBlueprint ? TEXT("") : Blueprint->ParentClass->GetPrefixCPP(), ParentBlueprint ? *ParentBlueprint->GetName() : *Blueprint->ParentClass->GetAuthoredName());
138   Записывает в bIsValidName значение IsValidCPPIdentifier(BlueprintName)
139   Объявляет — const FString& NameDecorator = bIsValidName ? HeaderViewSyntaxDecorators::TypenameDecorator : HeaderViewSyntaxDecorators::ErrorDecorator;
141   Обновляет RawItemString операцией += с FString::Printf(TEXT("\nclass %s : public %s\n{\n\tGENERATED_BODY()"), *BlueprintName, *ParentClassName)
142   Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>class</> <%s>%s</> : <%s>public</> <%s>%s</>\n{\n\t<%s>GENERATED_BODY</>()"), *HeaderViewSyntaxDecorators::KeywordDecorator, *NameDecorator, *BlueprintName, *HeaderViewSyntaxDecorators::KeywordDecorator, *HeaderViewSyntaxDecorators::TypenameDecorator, *ParentClassName, *HeaderViewSyntaxDecorators::MacroDecorator )
154   Вызывает UE::String::ToHostLineEndingsInline(RawItemString)
155   Вызывает UE::String::ToHostLineEndingsInline(RichTextString)
```

<a id="sym-164255"></a>

## FHeaderViewClassListItem::GetRenamedBlueprintPath

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.cpp, строка 159 · function

```
FString FHeaderViewClassListItem::GetRenamedBlueprintPath(const UBlueprint * Blueprint,const FString & NewName) const
```

AST · строки 159–172

```
161 Вызывает check(Blueprint)
162 Объявляет — FString NewPath = Blueprint->GetPathName();
163 Объявляет — int32 Index = 0;
164 Если (!ensure(NewPath.FindLastChar(TEXT('/'), Index)))
167   Возвращает TEXT("")
169 Вызывает NewPath.LeftInline(Index)
170 Обновляет NewPath операцией /= с FString::Printf(TEXT("%s.%s"), *NewName, *NewName)
171 Возвращает NewPath
```

<a id="sym-164256"></a>

## FHeaderViewClassListItem::OnVerifyRenameTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.cpp, строка 174 · function

```
bool FHeaderViewClassListItem::OnVerifyRenameTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UBlueprint> InBlueprint)
```

AST · строки 174–194

```
176 Если (const UBlueprint* Blueprint = InBlueprint.Get())
178   Объявляет — const FString NewPath = GetRenamedBlueprintPath(Blueprint, InNewName.ToString());
179   Если (!AssetViewUtils::IsValidObjectPathForCreate(NewPath, Blueprint->GetClass(), OutErrorText))
181     Возвращает false
184   Если (!IsValidCPPIdentifier(InNewName.ToString()))
186     Записывает в OutErrorText значение InvalidCPPIdentifierErrorText
187     Возвращает false
190   Возвращает true
193 Возвращает false
```

<a id="sym-164257"></a>

## FHeaderViewClassListItem::OnRenameTextComitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.cpp, строка 196 · function

```
void FHeaderViewClassListItem::OnRenameTextComitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UBlueprint> InBlueprint)
```

AST · строки 196–213

```
198 Если (TextCommitType == ETextCommit::OnEnter)
200   Объявляет — FText ErrorText;
201   Если (OnVerifyRenameTextChanged(CommittedText, ErrorText, InBlueprint))
203     Если (UBlueprint* Blueprint = InBlueprint.Get())
205       Объявляет — const FString NewPath = GetRenamedBlueprintPath(Blueprint, CommittedText.ToString());
206       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
207       Объявляет — TArray<FAssetRenameData> AssetToRename = { FAssetRenameData(Blueprint, NewPath) };
208       Вызывает AssetToolsModule.Get().RenameAssets(AssetToRename)
209       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-164258"></a>

## FHeaderViewClassListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.h, строка 16 · prototype

```
FHeaderViewListItemPtr FHeaderViewClassListItem::Create(TWeakObjectPtr<UBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-0165.md#sym-164251)

Комментарий исходника

```
Creates a list item for the Header view representing a class declaration for the given blueprint
```

<a id="sym-164259"></a>

## FHeaderViewClassListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.h, строка 19 · prototype

```
void FHeaderViewClassListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164252)

Комментарий исходника

```
~ FHeaderViewListItem Interface
```

<a id="sym-164260"></a>

## FHeaderViewClassListItem::GetConditionalUClassSpecifiers

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.h, строка 22 · prototype

```
FString FHeaderViewClassListItem::GetConditionalUClassSpecifiers(const UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164253)

<a id="sym-164261"></a>

## FHeaderViewClassListItem::FHeaderViewClassListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.h, строка 24 · prototype

```
FHeaderViewClassListItem::FHeaderViewClassListItem(TWeakObjectPtr<UBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-0165.md#sym-164254)

<a id="sym-164262"></a>

## FHeaderViewClassListItem::GetRenamedBlueprintPath

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.h, строка 26 · prototype

```
FString FHeaderViewClassListItem::GetRenamedBlueprintPath(const UBlueprint * Blueprint,const FString & NewName) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164255)

<a id="sym-164263"></a>

## FHeaderViewClassListItem::OnVerifyRenameTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.h, строка 28 · prototype

```
bool FHeaderViewClassListItem::OnVerifyRenameTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-0165.md#sym-164256)

<a id="sym-164264"></a>

## FHeaderViewClassListItem::OnRenameTextComitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewClassListItem.h, строка 30 · prototype

```
void FHeaderViewClassListItem::OnRenameTextComitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-0165.md#sym-164257)

<a id="sym-164265"></a>

## FHeaderViewFunctionListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 13 · function

```
FHeaderViewListItemPtr FHeaderViewFunctionListItem::Create(const UK2Node_FunctionEntry * FunctionEntry)
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FHeaderViewFunctionListItem(FunctionEntry))
```

<a id="sym-164266"></a>

## FHeaderViewFunctionListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 18 · function

```
void FHeaderViewFunctionListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

AST · строки 18–51

```
20 Если (UBlueprint* Blueprint = Cast<UBlueprint>(InAsset.Get()))
22   Объявляет — TWeakObjectPtr<UBlueprint> WeakBlueprint = Blueprint;
23   Вызывает InMenuBuilder.AddMenuEntry(LOCTEXT("JumpToDefinition", "Jump to Definition"), LOCTEXT("JumpToDefinitionTooltip", "Opens this function in the Blueprint Editor"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FHeaderViewFunctionListItem::JumpToDefinition, WeakBlueprint)) )
29   Если (!IllegalName.IsNone())
31     Вызывает InMenuBuilder.AddVerifiedEditableText(LOCTEXT("RenameItem", "Rename Function"), LOCTEXT("RenameItemTooltip", "Renames this function in the Blueprint\nThis function name is not a legal C++ identifier."), FSlateIcon(), FText::FromName(IllegalName), FOnVerifyTextChanged::CreateSP(this, &FHeaderViewFunctionListItem::OnVerifyRenameFunctionTextChanged, WeakBlueprint), FOnTextCommitted::CreateSP(this, &FHeaderViewFunctionListItem::OnRenameFunctionTextCommitted, WeakBlueprint, GraphName) )
40   Перебор — for (FName IllegalParam : IllegalParameters)
42     Вызывает InMenuBuilder.AddVerifiedEditableText(LOCTEXT("RenameParm", "Rename Parameter"), LOCTEXT("RenameParmTooltip", "Renames this function parameter in the Blueprint\nThis parameter name is not a legal C++ identifier."), FSlateIcon(), FText::FromName(IllegalParam), FOnVerifyTextChanged::CreateSP(this, &FHeaderViewFunctionListItem::OnVerifyRenameParameterTextChanged, WeakBlueprint, GraphName), FOnTextCommitted::CreateSP(this, &FHeaderViewFunctionListItem::OnRenameParameterTextCommitted, WeakBlueprint, GraphName, IllegalParam) )
```

<a id="sym-164267"></a>

## FHeaderViewFunctionListItem::OnMouseButtonDoubleClick

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 53 · function

```
void FHeaderViewFunctionListItem::OnMouseButtonDoubleClick(TWeakObjectPtr<UObject> InAsset)
```

AST · строки 53–57

```
55 Объявляет — TWeakObjectPtr<UBlueprint> WeakBlueprint = Cast<UBlueprint>(InAsset.Get());
56 Вызывает JumpToDefinition(WeakBlueprint)
```

<a id="sym-164268"></a>

## FHeaderViewFunctionListItem::GetConditionalUFunctionSpecifiers

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 59 · function

```
FString FHeaderViewFunctionListItem::GetConditionalUFunctionSpecifiers(const UFunction * SigFunction) const
```

AST · строки 59–124

```
61 Вызывает check(SigFunction)
63 Объявляет — TStringBuilder<256> AdditionalSpecifiers;
65 Если (SigFunction->FunctionFlags & FUNC_BlueprintPure)
67   Вызывает AdditionalSpecifiers.Append(TEXT("BlueprintPure"))
69 Иначе
71   Вызывает AdditionalSpecifiers.Append(TEXT("BlueprintCallable"))
74 Если (SigFunction->GetBoolMetaData(FBlueprintMetadata::MD_CallInEditor))
76   Вызывает AdditionalSpecifiers.Append(TEXT(", CallInEditor"))
79 Если (SigFunction->FunctionFlags & FUNC_Exec)
81   Вызывает AdditionalSpecifiers.Append(TEXT(", Exec"))
84 Объявляет — const FString& Category = SigFunction->GetMetaData(FBlueprintMetadata::MD_FunctionCategory);
85 Если (!Category.IsEmpty())
87   Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT(", Category=\"%s\""), *Category))
92 Объявляет — TArray<FString> MetaSpecifiers;
94 Если (SigFunction->GetBoolMetaData(FBlueprintMetadata::MD_ThreadSafe))
96   Вызывает MetaSpecifiers.Emplace(TEXT("BlueprintThreadSafe"))
99 Объявляет — const FString& CompactNodeTitle = SigFunction->GetMetaData(FBlueprintMetadata::MD_CompactNodeTitle);
100 Если (!CompactNodeTitle.IsEmpty())
102   Вызывает MetaSpecifiers.Emplace(FString::Printf(TEXT("CompactNodeTitle=\"%s\""), *CompactNodeTitle))
105 Объявляет — const FString& DisplayName = SigFunction->GetMetaData(FBlueprintMetadata::MD_DisplayName);
106 Если (!DisplayName.IsEmpty())
108   Вызывает MetaSpecifiers.Emplace(FString::Printf(TEXT("DisplayName=\"%s\""), *DisplayName))
111 Объявляет — const FString& Keywords = SigFunction->GetMetaData(FBlueprintMetadata::MD_FunctionKeywords);
112 Если (!Keywords.IsEmpty())
114   Вызывает MetaSpecifiers.Emplace(FString::Printf(TEXT("Keywords=\"%s\""), *Keywords))
117 Если (!MetaSpecifiers.IsEmpty())
119   Вызывает AdditionalSpecifiers.Append(FString::Printf(TEXT(", meta=(%s)"), *FString::Join(MetaSpecifiers, TEXT(", "))))
123 Возвращает AdditionalSpecifiers.ToString()
```

<a id="sym-164269"></a>

## FHeaderViewFunctionListItem::AppendFunctionParameters

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 126 · function

```
void FHeaderViewFunctionListItem::AppendFunctionParameters(const UFunction * SignatureFunction)
```

AST · строки 126–186

```
128 Вызывает check(SignatureFunction)
130 Объявляет — TArray<FString> Parameters;
133 Объявляет — const FProperty* ReturnProperty = SignatureFunction->GetReturnProperty();
135 Объявляет — int32 ParamIdx = 0;
136 Цикл — for (TFieldIterator<const FProperty> ParmIt(SignatureFunction); ParmIt; ++ParmIt)
139   Если (*ParmIt == ReturnProperty)
141     Переходит к следующей итерации — continue;
144   Если (ParamIdx > 0)
146     Вызывает RawItemString.Append(TEXT(", "))
147     Вызывает RichTextString.Append(TEXT(", "))
150   Если (ParmIt->HasAnyPropertyFlags(CPF_ConstParm))
152     Вызывает RawItemString.Append(TEXT("const "))
153     Вызывает RichTextString.Append(FString::Printf(TEXT("<%s>const</> "), *HeaderViewSyntaxDecorators::KeywordDecorator))
156   Иначе
156     Если (ParmIt->HasAnyPropertyFlags(CPF_ReferenceParm))
158       Вызывает RawItemString.Append(TEXT("UPARAM(ref) "))
159       Вызывает RichTextString.Append(FString::Printf(TEXT("<%s>UPARAM</>(ref) "), *HeaderViewSyntaxDecorators::MacroDecorator))
162   Объявляет — const FString Typename = GetCPPTypenameForProperty(*ParmIt);
163   Объявляет — const FString ParmName = ParmIt->GetAuthoredName();
165   Объявляет — const bool bIsValidName = IsValidCPPIdentifier(ParmName);
166   Объявляет — const FString* IdentifierDecorator = &HeaderViewSyntaxDecorators::IdentifierDecorator;
167   Если (!bIsValidName)
169     Вызывает IllegalParameters.Emplace(ParmName)
170     Записывает в IdentifierDecorator значение &HeaderViewSyntaxDecorators::ErrorDecorator
173   Если (ParmIt->HasAnyPropertyFlags(CPF_OutParm | CPF_ReferenceParm))
175     Вызывает RawItemString.Append(FString::Printf(TEXT("%s& %s"), *Typename, *ParmName))
176     Вызывает RichTextString.Append(FString::Printf(TEXT("<%s>%s</>& <%s>%s</>"), *HeaderViewSyntaxDecorators::TypenameDecorator, *Typename, **IdentifierDecorator, *ParmName))
178   Иначе
180     Вызывает RawItemString.Append(FString::Printf(TEXT("%s %s"), *Typename, *ParmName))
181     Вызывает RichTextString.Append(FString::Printf(TEXT("<%s>%s</> <%s>%s</>"), *HeaderViewSyntaxDecorators::TypenameDecorator, *Typename, **IdentifierDecorator, *ParmName))
184   Операция — ++ParamIdx
```

<a id="sym-164270"></a>

## FHeaderViewFunctionListItem::FHeaderViewFunctionListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 188 · function

```
FHeaderViewFunctionListItem::FHeaderViewFunctionListItem(const UK2Node_FunctionEntry * FunctionEntry)
```

AST · строки 188–299

```
190 Вызывает check(FunctionEntry)
192 Записывает в GraphName значение FunctionEntry->GetGraph()->GetFName()
193 Вызывает RawItemString.Reserve(512)
194 Вызывает RichTextString.Reserve(512)
196 Если (const UFunction* ResolvedFunc = FunctionEntry->FindSignatureFunction())
200   Объявляет — FString Comment = ResolvedFunc->GetMetaData(FBlueprintMetadata::MD_Tooltip);
201   Если (Comment.IsEmpty())
203     Записывает в Comment значение TEXT("Please add a function description")
206   Если (ResolvedFunc->HasAnyFunctionFlags(FUNC_Event))
208     Объявляет — const UClass* OriginClass = ResolvedFunc->GetOwnerClass();
209     Объявляет — const FString OriginClassName = OriginClass->GetPrefixCPP() + OriginClass->GetName();
210     Объявляет — const FString EventType = ResolvedFunc->HasAnyFunctionFlags(FUNC_Native) ? TEXT("BlueprintNativeEvent") : TEXT("BlueprintImplementableEvent");
211     Вызывает Comment.Append(FString::Printf(TEXT("\n\nNOTE: This function is linked to %s: %s::%s"), *EventType, *OriginClassName, *ResolvedFunc->GetName()))
214   Вызывает FormatCommentString(Comment, RawItemString, RichTextString)
218   Если (ResolvedFunc->GetBoolMetaData(FBlueprintMetadata::MD_DeprecatedFunction))
220     Объявляет — FString DeprecationMessage = ResolvedFunc->GetMetaData(FBlueprintMetadata::MD_DeprecationMessage);
221     Если (DeprecationMessage.IsEmpty())
223       Записывает в DeprecationMessage значение TEXT("Please add a deprecation message.")
226     Объявляет — const FString EngineVersionString = FEngineVersion::Current().ToString(EVersionComponent::Patch);
228     Обновляет RawItemString операцией += с FString::Printf(TEXT("\nUE_DEPRECATED(%s, \"%s\")"), *EngineVersionString, *DeprecationMessage)
229     Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>UE_DEPRECATED</>(%s, \"%s\")"), *HeaderViewSyntaxDecorators::MacroDecorator, *EngineVersionString, *DeprecationMessage)
235   Объявляет — const FString AdditionalSpecifiers = GetConditionalUFunctionSpecifiers(ResolvedFunc);
238   Обновляет RawItemString операцией += с FString::Printf(TEXT("\nUFUNCTION(%s)"), *AdditionalSpecifiers)
239   Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>UFUNCTION</>(%s)"), *HeaderViewSyntaxDecorators::MacroDecorator, *AdditionalSpecifiers)
245   Объявляет — FString FunctionName;
246   Если (FunctionEntry->CustomGeneratedFunctionName.IsNone())
248     Записывает в FunctionName значение ResolvedFunc->GetName()
250   Иначе
252     Записывает в FunctionName значение FunctionEntry->CustomGeneratedFunctionName.ToString()
255   Объявляет — const bool bValidName = IsValidCPPIdentifier(FunctionName);
256   Объявляет — const FString* IdentifierDecorator = &HeaderViewSyntaxDecorators::IdentifierDecorator;
257   Если (!bValidName)
259     Записывает в IllegalName значение ResolvedFunc->GetFName()
260     Записывает в IdentifierDecorator значение &HeaderViewSyntaxDecorators::ErrorDecorator
263   Если (FProperty* ReturnProperty = ResolvedFunc->GetReturnProperty())
265     Объявляет — const FString Typename = ReturnProperty->GetCPPType();
266     Обновляет RawItemString операцией += с FString::Printf(TEXT("\n%s %s("), *Typename, *FunctionName)
267     Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>%s</> <%s>%s</>("), *HeaderViewSyntaxDecorators::TypenameDecorator, *Typename, **IdentifierDecorator, *FunctionName)
269   Иначе
271     Обновляет RawItemString операцией += с FString::Printf(TEXT("\nvoid %s("), *FunctionName)
272     Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>void</> <%s>%s</>("), *HeaderViewSyntaxDecorators::KeywordDecorator, **IdentifierDecorator, *FunctionName)
275   Вызывает AppendFunctionParameters(ResolvedFunc)
277   Если (FunctionEntry->GetFunctionFlags() & FUNC_Const)
279     Обновляет RawItemString операцией += с TEXT(") const;")
280     Обновляет RichTextString операцией += с FString::Printf(TEXT(") <%s>const</>;"), *HeaderViewSyntaxDecorators::KeywordDecorator)
282   Иначе
284     Обновляет RawItemString операцией += с TEXT(");")
285     Обновляет RichTextString операцией += с TEXT(");")
290   Вызывает RawItemString.InsertAt(0, TEXT("\t"))
291   Вызывает RichTextString.InsertAt(0, TEXT("\t"))
292   Вызывает RawItemString.ReplaceInline(TEXT("\n"), TEXT("\n\t"))
293   Вызывает RichTextString.ReplaceInline(TEXT("\n"), TEXT("\n\t"))
296   Вызывает UE::String::ToHostLineEndingsInline(RawItemString)
297   Вызывает UE::String::ToHostLineEndingsInline(RichTextString)
```

<a id="sym-164271"></a>

## FHeaderViewFunctionListItem::OnRenameFunctionTextCommitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 301 · function

```
void FHeaderViewFunctionListItem::OnRenameFunctionTextCommitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UBlueprint> WeakBlueprint,FName OldGraphName)
```

AST · строки 301–326

```
303 Если (TextCommitType == ETextCommit::OnEnter)
305   Если (UBlueprint* Blueprint = WeakBlueprint.Get())
307     Объявляет — const FString& CommittedString = CommittedText.ToString();
308     Если (IsValidCPPIdentifier(CommittedString))
310       Объявляет — const TObjectPtr<UEdGraph>* FunctionGraph = Blueprint->FunctionGraphs.FindByPredicate([OldGraphName](const TObjectPtr<UEdGraph>& Graph) { return Graph->GetFName() == OldGraphName; });
315       Если (FunctionGraph)
317         Вызывает FBlueprintEditorUtils::RenameGraph(FunctionGraph->Get(), CommittedString)
319       Иначе
321         Вызывает UE_LOGF(LogBlueprintHeaderView, Warning, "Could not find Function Graph named \"%ls\" in Blueprint \"%ls\"", *OldGraphName.ToString(), *Blueprint->GetName())
```

<a id="sym-164272"></a>

## FHeaderViewFunctionListItem::OnRenameFunctionTextCommitted::__anon2575674c0102

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 311 · function

```
FHeaderViewFunctionListItem::OnRenameFunctionTextCommitted::__anon2575674c0102(const TObjectPtr<UEdGraph>& Graph)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [OldGraphName]
312 Возвращает Graph->GetFName() == OldGraphName
```

<a id="sym-164273"></a>

## FHeaderViewFunctionListItem::OnVerifyRenameFunctionTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 328 · function

```
bool FHeaderViewFunctionListItem::OnVerifyRenameFunctionTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UBlueprint> WeakBlueprint)
```

AST · строки 328–350

```
330 Если (const UBlueprint* Blueprint = WeakBlueprint.Get())
332   Если (!IsValidCPPIdentifier(InNewName.ToString()))
334     Записывает в OutErrorText значение InvalidCPPIdentifierErrorText
335     Возвращает false
338   Объявляет — FKismetNameValidator NameValidator(Blueprint, NAME_None, nullptr);
339   Объявляет — const EValidatorResult Result = NameValidator.IsValid(InNewName.ToString());
340   Если (Result != EValidatorResult::Ok)
342     Записывает в OutErrorText значение GetErrorTextFromValidatorResult(Result)
343     Возвращает false
346   Возвращает true
349 Возвращает false
```

<a id="sym-164274"></a>

## FHeaderViewFunctionListItem::OnVerifyRenameParameterTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 352 · function

```
bool FHeaderViewFunctionListItem::OnVerifyRenameParameterTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UBlueprint> WeakBlueprint,FName OldGraphName)
```

AST · строки 352–387

```
354 Если (const UBlueprint* Blueprint = WeakBlueprint.Get())
356   Если (!IsValidCPPIdentifier(InNewName.ToString()))
358     Записывает в OutErrorText значение InvalidCPPIdentifierErrorText
359     Возвращает false
362   Объявляет — const TObjectPtr<UEdGraph>* FunctionGraph = Blueprint->FunctionGraphs.FindByPredicate([OldGraphName](const TObjectPtr<UEdGraph>& Graph) { return Graph->GetFName() == OldGraphName; });
367   Если (FunctionGraph)
369     Объявляет — TArray<UK2Node_FunctionEntry*> Entry;
370     Вызывает FunctionGraph->Get()->GetNodesOfClass<UK2Node_FunctionEntry>(Entry)
371     Если (ensureMsgf(Entry.Num() == 1 && Entry[0], TEXT("Function Graph \"%s\" in Blueprint \"%s\" does not have exactly one Entry Node"), *FunctionGraph->Get()->GetName(), *Blueprint->GetName()))
373       Объявляет — FKismetNameValidator NameValidator(Blueprint, NAME_None, Entry[0]->FindSignatureFunction());
374       Объявляет — const EValidatorResult Result = NameValidator.IsValid(InNewName.ToString());
375       Если (Result != EValidatorResult::Ok)
377         Записывает в OutErrorText значение GetErrorTextFromValidatorResult(Result)
378         Возвращает false
383   Возвращает true
386 Возвращает false
```

<a id="sym-164275"></a>

## FHeaderViewFunctionListItem::OnVerifyRenameParameterTextChanged::__anon2575674c0202

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 363 · function

```
FHeaderViewFunctionListItem::OnVerifyRenameParameterTextChanged::__anon2575674c0202(const TObjectPtr<UEdGraph>& Graph)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [OldGraphName]
364 Возвращает Graph->GetFName() == OldGraphName
```

<a id="sym-164276"></a>

## FHeaderViewFunctionListItem::OnRenameParameterTextCommitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 389 · function

```
void FHeaderViewFunctionListItem::OnRenameParameterTextCommitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UBlueprint> WeakBlueprint,FName OldGraphName,FName OldParamName)
```

AST · строки 389–422

```
391 Если (TextCommitType == ETextCommit::OnEnter)
393   Если (UBlueprint* Blueprint = WeakBlueprint.Get())
395     Объявляет — const FString& CommittedString = CommittedText.ToString();
396     Если (IsValidCPPIdentifier(CommittedString))
398       Объявляет — const TObjectPtr<UEdGraph>* FunctionGraph = Blueprint->FunctionGraphs.FindByPredicate([OldGraphName](const TObjectPtr<UEdGraph>& Graph) { return Graph->GetFName() == OldGraphName; });
403       Если (FunctionGraph)
405         Объявляет — TArray<UK2Node_FunctionEntry*> Entry;
406         Вызывает FunctionGraph->Get()->GetNodesOfClass<UK2Node_FunctionEntry>(Entry)
407         Если (ensureMsgf(Entry.Num() == 1 && Entry[0], TEXT("Function Graph \"%s\" in Blueprint \"%s\" does not have exactly one Entry Node"), *FunctionGraph->Get()->GetName(), *Blueprint->GetName()))
409           Если (Entry[0]->RenameUserDefinedPin(OldParamName, FName(CommittedString)) == ERenamePinResult_Success)
411             Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
415       Иначе
417         Вызывает UE_LOGF(LogBlueprintHeaderView, Warning, "Could not find Function Graph named \"%ls\" in Blueprint \"%ls\"", *OldGraphName.ToString(), *Blueprint->GetName())
```

<a id="sym-164277"></a>

## FHeaderViewFunctionListItem::OnRenameParameterTextCommitted::__anon2575674c0302

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 399 · function

```
FHeaderViewFunctionListItem::OnRenameParameterTextCommitted::__anon2575674c0302(const TObjectPtr<UEdGraph>& Graph)
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [OldGraphName]
400 Возвращает Graph->GetFName() == OldGraphName
```

<a id="sym-164278"></a>

## FHeaderViewFunctionListItem::JumpToDefinition

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 424 · function

```
void FHeaderViewFunctionListItem::JumpToDefinition(TWeakObjectPtr<UBlueprint> WeakBlueprint) const
```

AST · строки 424–443

```
426 Если (const UBlueprint* Blueprint = WeakBlueprint.Get())
428   Объявляет — const TObjectPtr<UEdGraph>* FunctionGraph = Blueprint->FunctionGraphs.FindByPredicate([GraphName=GraphName](const TObjectPtr<UEdGraph>& Graph) { return Graph->GetFName() == GraphName; });
433   Если (FunctionGraph)
435     Объявляет — TArray<UK2Node_FunctionEntry*> Entry;
436     Вызывает FunctionGraph->Get()->GetNodesOfClass<UK2Node_FunctionEntry>(Entry)
437     Если (ensureMsgf(Entry.Num() == 1 && Entry[0], TEXT("Function Graph \"%s\" in Blueprint \"%s\" does not have exactly one Entry Node"), *FunctionGraph->Get()->GetName(), *Blueprint->GetName()))
439       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Entry[0])
```

<a id="sym-164279"></a>

## FHeaderViewFunctionListItem::JumpToDefinition::__anon2575674c0402

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.cpp, строка 429 · function

```
FHeaderViewFunctionListItem::JumpToDefinition::__anon2575674c0402(const TObjectPtr<UEdGraph>& Graph)
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [GraphName=GraphName]
430 Возвращает Graph->GetFName() == GraphName
```

<a id="sym-164280"></a>

## FHeaderViewFunctionListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 15 · prototype

```
FHeaderViewListItemPtr FHeaderViewFunctionListItem::Create(const UK2Node_FunctionEntry * FunctionEntry)
```

[Разбор связанной реализации](symbols-0165.md#sym-164265)

Комментарий исходника

```
Creates a list item for the Header view representing a function declaration for the given blueprint function
```

<a id="sym-164281"></a>

## FHeaderViewFunctionListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 18 · prototype

```
void FHeaderViewFunctionListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164266)

Комментарий исходника

```
~ FHeaderViewListItem Interface
```

<a id="sym-164282"></a>

## FHeaderViewFunctionListItem::OnMouseButtonDoubleClick

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 19 · prototype

```
void FHeaderViewFunctionListItem::OnMouseButtonDoubleClick(TWeakObjectPtr<UObject> InAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164267)

<a id="sym-164283"></a>

## FHeaderViewFunctionListItem::FHeaderViewFunctionListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 23 · prototype

```
FHeaderViewFunctionListItem::FHeaderViewFunctionListItem(const UK2Node_FunctionEntry * FunctionEntry)
```

[Разбор связанной реализации](symbols-0165.md#sym-164270)

<a id="sym-164284"></a>

## FHeaderViewFunctionListItem::GetConditionalUFunctionSpecifiers

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 26 · prototype

```
FString FHeaderViewFunctionListItem::GetConditionalUFunctionSpecifiers(const UFunction * SigFunction) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164268)

Комментарий исходника

```
Returns a string containing the specifiers for the UFUNCTION line
```

<a id="sym-164285"></a>

## FHeaderViewFunctionListItem::AppendFunctionParameters

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 29 · prototype

```
void FHeaderViewFunctionListItem::AppendFunctionParameters(const UFunction * SignatureFunction)
```

[Разбор связанной реализации](symbols-0165.md#sym-164269)

Комментарий исходника

```
Adds Function parameters to the RichText and PlainText strings
```

<a id="sym-164286"></a>

## FHeaderViewFunctionListItem::OnVerifyRenameFunctionTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 32 · prototype

```
bool FHeaderViewFunctionListItem::OnVerifyRenameFunctionTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UBlueprint> WeakBlueprint)
```

[Разбор связанной реализации](symbols-0165.md#sym-164273)

Комментарий исходника

```
UI Callback Functions
```

<a id="sym-164287"></a>

## FHeaderViewFunctionListItem::OnVerifyRenameParameterTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 33 · prototype

```
bool FHeaderViewFunctionListItem::OnVerifyRenameParameterTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UBlueprint> WeakBlueprint,FName OldGraphName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164274)

<a id="sym-164288"></a>

## FHeaderViewFunctionListItem::OnRenameFunctionTextCommitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 34 · prototype

```
void FHeaderViewFunctionListItem::OnRenameFunctionTextCommitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UBlueprint> WeakBlueprint,FName OldGraphName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164271)

<a id="sym-164289"></a>

## FHeaderViewFunctionListItem::OnRenameParameterTextCommitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 35 · prototype

```
void FHeaderViewFunctionListItem::OnRenameParameterTextCommitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UBlueprint> WeakBlueprint,FName OldGraphName,FName OldParamName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164276)

<a id="sym-164290"></a>

## FHeaderViewFunctionListItem::JumpToDefinition

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewFunctionListItem.h, строка 36 · prototype

```
void FHeaderViewFunctionListItem::JumpToDefinition(TWeakObjectPtr<UBlueprint> WeakBlueprint) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164278)

<a id="sym-164291"></a>

## FHeaderViewStructListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.cpp, строка 14 · function

```
FHeaderViewListItemPtr FHeaderViewStructListItem::Create(TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FHeaderViewStructListItem(InStruct))
```

<a id="sym-164292"></a>

## FHeaderViewStructListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.cpp, строка 19 · function

```
void FHeaderViewStructListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

AST · строки 19–35

```
21 Если (!bIsValidName)
23   Если (UUserDefinedStruct* Struct = Cast<UUserDefinedStruct>(InAsset.Get()))
25     Объявляет — TWeakObjectPtr<UUserDefinedStruct> WeakStruct = Struct;
26     Вызывает InMenuBuilder.AddVerifiedEditableText(LOCTEXT("RenameStruct", "Rename Struct"), LOCTEXT("RenameItemTooltip", "Renames this Struct\nThis Struct name is not a legal C++ identifier."), FSlateIcon(), FText::FromString(Struct->GetName()), FOnVerifyTextChanged::CreateSP(this, &FHeaderViewStructListItem::OnVerifyRenameTextChanged, WeakStruct), FOnTextCommitted::CreateSP(this, &FHeaderViewStructListItem::OnRenameTextComitted, WeakStruct) )
```

<a id="sym-164293"></a>

## FHeaderViewStructListItem::FHeaderViewStructListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.cpp, строка 37 · function

```
FHeaderViewStructListItem::FHeaderViewStructListItem(TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

AST · строки 37–84

```
39 Если (UUserDefinedStruct* Struct = InStruct.Get())
42   Вызывает RawItemString.Reserve(512)
43   Вызывает RichTextString.Reserve(512)
47   Объявляет — FString Comment = FStructureEditorUtils::GetTooltip(Struct);
48   Если (Comment.IsEmpty())
50     Записывает в Comment значение TEXT("Please add a struct description")
52   Вызывает FormatCommentString(Comment, RawItemString, RichTextString)
59   Обновляет RawItemString операцией += с TEXT("\nUSTRUCT(BlueprintType)")
60   Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>USTRUCT</>(BlueprintType)"), *HeaderViewSyntaxDecorators::MacroDecorator)
66   Объявляет — const FString StructName = Struct->GetPrefixCPP() + Struct->GetName();
68   Записывает в bIsValidName значение IsValidCPPIdentifier(StructName)
69   Объявляет — const FString& NameDecorator = bIsValidName ? HeaderViewSyntaxDecorators::TypenameDecorator : HeaderViewSyntaxDecorators::ErrorDecorator;
71   Обновляет RawItemString операцией += с FString::Printf(TEXT("\nstruct %s\n{\n\tGENERATED_BODY()"), *StructName)
72   Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>struct</> <%s>%s</>\n{\n\t<%s>GENERATED_BODY</>()"), *HeaderViewSyntaxDecorators::KeywordDecorator, *NameDecorator, *StructName, *HeaderViewSyntaxDecorators::MacroDecorator )
81   Вызывает UE::String::ToHostLineEndingsInline(RawItemString)
82   Вызывает UE::String::ToHostLineEndingsInline(RichTextString)
```

<a id="sym-164294"></a>

## FHeaderViewStructListItem::GetRenamedStructPath

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.cpp, строка 86 · function

```
FString FHeaderViewStructListItem::GetRenamedStructPath(const UUserDefinedStruct * Struct,const FString & NewName) const
```

AST · строки 86–99

```
88 Вызывает check(Struct)
89 Объявляет — FString NewPath = Struct->GetPathName();
90 Объявляет — int32 Index = 0;
91 Если (!ensure(NewPath.FindLastChar(TEXT('/'), Index)))
94   Возвращает TEXT("")
96 Вызывает NewPath.LeftInline(Index)
97 Обновляет NewPath операцией /= с FString::Printf(TEXT("%s.%s"), *NewName, *NewName)
98 Возвращает NewPath
```

<a id="sym-164295"></a>

## FHeaderViewStructListItem::OnVerifyRenameTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.cpp, строка 101 · function

```
bool FHeaderViewStructListItem::OnVerifyRenameTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

AST · строки 101–121

```
103 Если (const UUserDefinedStruct* Struct = InStruct.Get())
105   Объявляет — const FString NewPath = GetRenamedStructPath(Struct, InNewName.ToString());
106   Если (!AssetViewUtils::IsValidObjectPathForCreate(NewPath, Struct->GetClass(), OutErrorText))
108     Возвращает false
111   Если (!IsValidCPPIdentifier(InNewName.ToString()))
113     Записывает в OutErrorText значение InvalidCPPIdentifierErrorText
114     Возвращает false
117   Возвращает true
120 Возвращает false
```

<a id="sym-164296"></a>

## FHeaderViewStructListItem::OnRenameTextComitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.cpp, строка 123 · function

```
void FHeaderViewStructListItem::OnRenameTextComitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

AST · строки 123–140

```
125 Если (TextCommitType == ETextCommit::OnEnter)
127   Объявляет — FText ErrorText;
128   Если (OnVerifyRenameTextChanged(CommittedText, ErrorText, InStruct))
130     Если (UUserDefinedStruct* Struct = InStruct.Get())
132       Объявляет — const FString NewPath = GetRenamedStructPath(Struct, CommittedText.ToString());
133       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
134       Объявляет — TArray<FAssetRenameData> AssetToRename = { FAssetRenameData(Struct, NewPath) };
135       Вызывает AssetToolsModule.Get().RenameAssets(AssetToRename)
136       Вызывает FStructureEditorUtils::OnStructureChanged(Struct, FStructureEditorUtils::Unknown)
```

<a id="sym-164297"></a>

## FHeaderViewStructListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.h, строка 16 · prototype

```
FHeaderViewListItemPtr FHeaderViewStructListItem::Create(TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

[Разбор связанной реализации](symbols-0165.md#sym-164291)

Комментарий исходника

```
Creates a list item for the Header view representing a class declaration for the given blueprint
```

<a id="sym-164298"></a>

## FHeaderViewStructListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.h, строка 19 · prototype

```
void FHeaderViewStructListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164292)

Комментарий исходника

```
~ FHeaderViewListItem Interface
```

<a id="sym-164299"></a>

## FHeaderViewStructListItem::FHeaderViewStructListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.h, строка 22 · prototype

```
FHeaderViewStructListItem::FHeaderViewStructListItem(TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

[Разбор связанной реализации](symbols-0165.md#sym-164293)

<a id="sym-164300"></a>

## FHeaderViewStructListItem::GetRenamedStructPath

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.h, строка 24 · prototype

```
FString FHeaderViewStructListItem::GetRenamedStructPath(const UUserDefinedStruct * Struct,const FString & NewName) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164294)

<a id="sym-164301"></a>

## FHeaderViewStructListItem::OnVerifyRenameTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.h, строка 26 · prototype

```
bool FHeaderViewStructListItem::OnVerifyRenameTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

[Разбор связанной реализации](symbols-0165.md#sym-164295)

<a id="sym-164302"></a>

## FHeaderViewStructListItem::OnRenameTextComitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewStructListItem.h, строка 28 · prototype

```
void FHeaderViewStructListItem::OnRenameTextComitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UUserDefinedStruct> InStruct)
```

[Разбор связанной реализации](symbols-0165.md#sym-164296)

<a id="sym-164303"></a>

## FHeaderViewVariableListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 14 · function

```
FHeaderViewListItemPtr FHeaderViewVariableListItem::Create(const FBPVariableDescription * VariableDesc,const FProperty & VarProperty)
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FHeaderViewVariableListItem(VariableDesc, VarProperty))
```

<a id="sym-164304"></a>

## FHeaderViewVariableListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 19 · function

```
void FHeaderViewVariableListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

AST · строки 19–31

```
21 Если (!IllegalName.IsNone())
23   Вызывает InMenuBuilder.AddVerifiedEditableText(LOCTEXT("RenameItem", "Rename Variable"), LOCTEXT("RenameItemTooltip", "Renames this variable in the Blueprint\nThis variable name is not a legal C++ identifier."), FSlateIcon(), FText::FromName(IllegalName), FOnVerifyTextChanged::CreateSP(this, &FHeaderViewVariableListItem::OnVerifyRenameTextChanged, InAsset), FOnTextCommitted::CreateSP(this, &FHeaderViewVariableListItem::OnRenameTextCommitted, InAsset) )
```

<a id="sym-164305"></a>

## FHeaderViewVariableListItem::FHeaderViewVariableListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 33 · function

```
FHeaderViewVariableListItem::FHeaderViewVariableListItem(const FBPVariableDescription * VariableDesc,const FProperty & VarProperty)
```

AST · строки 33–137

```
37 Объявляет — FString Comment = VarProperty.GetMetaData(FBlueprintMetadata::MD_Tooltip);
38 Если (Comment.IsEmpty())
40   Записывает в Comment значение TEXT("Please add a variable description")
43 Вызывает FormatCommentString(Comment, RawItemString, RichTextString)
48 Если (VarProperty.HasAnyPropertyFlags(CPF_Net))
50   Объявляет — FString ClassName = GetOwningClassName(VarProperty);
51   Если (!VariableDesc || VariableDesc->ReplicationCondition == COND_None)
53     Обновляет RawItemString операцией += с FString::Printf(TEXT("\nstatic_assert(false, \"You will need to add DOREPLIFETIME(%s, %s) to GetLifetimeReplicatedProps\");"), *ClassName, *VarProperty.GetAuthoredName())
54     Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>static_assert</>(<%s>false</>, \"You will need to add DOREPLIFETIME(%s, %s) to GetLifetimeReplicatedProps\");"), *HeaderViewSyntaxDecorators::KeywordDecorator, *HeaderViewSyntaxDecorators::KeywordDecorator, *ClassName, *VarProperty.GetAuthoredName())
60   Иначе
62     Объявляет — FString ConditionString = StaticEnum<ELifetimeCondition>()->GetAuthoredNameStringByValue(VariableDesc->ReplicationCondition);
63     Обновляет RawItemString операцией += с FString::Printf(TEXT("\nstatic_assert(false, \"You will need to add DOREPLIFETIME_WITH_PARAMS(%s, %s, %s) to GetLifetimeReplicatedProps\");"), *ClassName, *VarProperty.GetAuthoredName(), *ConditionString)
64     Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>static_assert</>(<%s>false</>, \"You will need to add DOREPLIFETIME_WITH_PARAMS(%s, %s, %s) to GetLifetimeReplicatedProps\");"), *HeaderViewSyntaxDecorators::KeywordDecorator, *HeaderViewSyntaxDecorators::KeywordDecorator, *ClassName, *VarProperty.GetAuthoredName(), *ConditionString)
75 Если (const FMulticastDelegateProperty* AsDelegate = CastField<FMulticastDelegateProperty>(&VarProperty))
77   Вызывает FormatDelegateDeclaration(*AsDelegate)
81 Если (VarProperty.HasAnyPropertyFlags(CPF_Deprecated))
83   Объявляет — FString DeprecationMessage = VarProperty.GetMetaData(FBlueprintMetadata::MD_DeprecationMessage);
84   Если (DeprecationMessage.IsEmpty())
86     Записывает в DeprecationMessage значение TEXT("Please add a deprecation message.")
89   Объявляет — const FString EngineVersionString = FEngineVersion::Current().ToString(EVersionComponent::Patch);
91   Обновляет RawItemString операцией += с FString::Printf(TEXT("\nUE_DEPRECATED(%s, \"%s\")"), *EngineVersionString, *DeprecationMessage)
92   Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>UE_DEPRECATED</>(%s, \"%s\")"), *HeaderViewSyntaxDecorators::MacroDecorator, *EngineVersionString, *DeprecationMessage)
98 Объявляет — const FString AdditionalSpecifiers = GetConditionalUPropertySpecifiers(VarProperty);
101 Обновляет RawItemString операцией += с FString::Printf(TEXT("\nUPROPERTY(%s)"), *AdditionalSpecifiers)
102 Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>UPROPERTY</>(%s)"), *HeaderViewSyntaxDecorators::MacroDecorator, *AdditionalSpecifiers)
108 Объявляет — const FString Typename = GetCPPTypenameForProperty(&VarProperty, /*bIsMemberProperty=*/true);
109 Объявляет — const FString VarName = VarProperty.GetAuthoredName();
110 Объявляет — const bool bLegalName = IsValidCPPIdentifier(VarName);
112 Объявляет — const FString* IdentifierDecorator = &HeaderViewSyntaxDecorators::IdentifierDecorator;
113 Если (!bLegalName)
115   Записывает в IllegalName значение FName(VarName)
116   Записывает в IdentifierDecorator значение &HeaderViewSyntaxDecorators::ErrorDecorator
120 Обновляет RawItemString операцией += с FString::Printf(TEXT("\n%s %s;"), *Typename, *VarName)
121 Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>%s</> <%s>%s</>;"), *HeaderViewSyntaxDecorators::TypenameDecorator, *Typename.Replace(TEXT("<"), TEXT("&lt;")).Replace(TEXT(">"), TEXT("&gt;")), **IdentifierDecorator, *VarName)
129 Вызывает RawItemString.InsertAt(0, TEXT("\t"))
130 Вызывает RichTextString.InsertAt(0, TEXT("\t"))
131 Вызывает RawItemString.ReplaceInline(TEXT("\n"), TEXT("\n\t"))
132 Вызывает RichTextString.ReplaceInline(TEXT("\n"), TEXT("\n\t"))
135 Вызывает UE::String::ToHostLineEndingsInline(RawItemString)
136 Вызывает UE::String::ToHostLineEndingsInline(RichTextString)
```

<a id="sym-164306"></a>

## FHeaderViewVariableListItem::FormatDelegateDeclaration

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 139 · function

```
void FHeaderViewVariableListItem::FormatDelegateDeclaration(const FMulticastDelegateProperty & DelegateProp)
```

AST · строки 139–190

```
141 Если (const UFunction* SigFunction = DelegateProp.SignatureFunction)
143   Объявляет — static const TMap<int32, FString> ParamStringsMap = { {-1, TEXT("_TooManyParams")}, {0, TEXT("")}, {1, TEXT("_OneParam")}, {2, TEXT("_TwoParams")}, {3, TEXT("_ThreeParams")}, {4, TEXT("_FourParams")}, {5, TEXT("_FiveParams")}, {6, TEXT("_SixParams")}, {7, TEXT("_SevenParams")}, {8, TEXT("_EightParams")}, {9, TEXT("_NineParams")} };
158   Объявляет — const FString* NumParamsString = ParamStringsMap.Find(SigFunction->NumParms);
159   Если (!NumParamsString)
161     Записывает в NumParamsString значение &ParamStringsMap[-1]
164   Объявляет — TArray<FString> MacroParams;
165   Вызывает MacroParams.Emplace(GetCPPTypenameForProperty(&DelegateProp))
167   Цикл — for (TFieldIterator<FProperty> ParamIt(SigFunction); ParamIt; ++ParamIt)
169     Вызывает MacroParams.Emplace(GetCPPTypenameForProperty(*ParamIt))
170     Если (ParamIt->HasAnyPropertyFlags(CPF_ReferenceParm))
172       Вызывает MacroParams.Last().Append(TEXT("&"))
175     Вызывает MacroParams.Emplace(ParamIt->GetAuthoredName())
178   Обновляет RawItemString операцией += с FString::Printf(TEXT("\nDECLARE_DYNAMIC_MULTICAST_DELEGATE%s(%s);"), **NumParamsString, *FString::Join(MacroParams, TEXT(", ")))
181   Цикл — for (int32 ParmIdx = 0; ParmIdx < MacroParams.Num(); ++ParmIdx)
184     Объявляет — const bool bIsTypename = (ParmIdx == 0 || ParmIdx % 2 != 0);
185     Записывает в MacroParams[ParmIdx] значение FString::Printf(TEXT("<%s>%s</>"), bIsTypename ? *HeaderViewSyntaxDecorators::TypenameDecorator : *HeaderViewSyntaxDecorators::IdentifierDecorator, *MacroParams[ParmIdx])
188   Обновляет RichTextString операцией += с FString::Printf(TEXT("\n<%s>DECLARE_DYNAMIC_MULTICAST_DELEGATE%s</>(%s);"), *HeaderViewSyntaxDecorators::MacroDecorator, **NumParamsString, *FString::Join(MacroParams, TEXT(", ")))
```

<a id="sym-164307"></a>

## FHeaderViewVariableListItem::GetConditionalUPropertySpecifiers

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 192 · function

```
FString FHeaderViewVariableListItem::GetConditionalUPropertySpecifiers(const FProperty & VarProperty) const
```

AST · строки 192–320

```
194 Объявляет — TArray<FString> PropertySpecifiers;
196 Если (!VarProperty.HasMetaData(FBlueprintMetadata::MD_Private) || !VarProperty.GetBoolMetaData(FBlueprintMetadata::MD_Private))
198   Если (VarProperty.HasAnyPropertyFlags(CPF_BlueprintAssignable))
200     Вызывает PropertySpecifiers.Emplace(TEXT("BlueprintAssignable"))
202   Иначе
202     Если (VarProperty.HasAnyPropertyFlags(CPF_Edit))
204       Вызывает PropertySpecifiers.Emplace(TEXT("BlueprintReadWrite"))
206     Иначе
208       Вызывает PropertySpecifiers.Emplace(TEXT("BlueprintReadOnly"))
212 Если (!VarProperty.HasAnyPropertyFlags(CPF_Edit))
214   Вызывает PropertySpecifiers.Emplace(TEXT("VisibleAnywhere"))
216 Иначе
216   Если (!VarProperty.HasAnyPropertyFlags(CPF_DisableEditOnInstance | CPF_DisableEditOnTemplate))
218     Вызывает PropertySpecifiers.Emplace(TEXT("EditAnywhere"))
220   Иначе
220     Если (VarProperty.HasAnyPropertyFlags(CPF_DisableEditOnInstance))
222       Вызывает PropertySpecifiers.Emplace(TEXT("EditDefaultsOnly"))
224     Иначе
226       Вызывает PropertySpecifiers.Emplace(TEXT("EditInstanceOnly"))
229 Если (VarProperty.HasMetaData(FBlueprintMetadata::MD_FunctionCategory))
231   Вызывает PropertySpecifiers.Emplace(FString::Printf(TEXT("Category=\"%s\""), *VarProperty.GetMetaData(FBlueprintMetadata::MD_FunctionCategory)))
234 Если (VarProperty.HasAnyPropertyFlags(CPF_Net))
236   Если (VarProperty.HasAnyPropertyFlags(CPF_RepNotify))
238     Вызывает PropertySpecifiers.Emplace(FString::Printf(TEXT("ReplicatedUsing=\"OnRep_%s\""), *VarProperty.GetAuthoredName()))
240   Иначе
242     Вызывает PropertySpecifiers.Emplace(TEXT("Replicated"))
246 Если (VarProperty.HasAnyPropertyFlags(CPF_Interp))
248   Вызывает PropertySpecifiers.Emplace(TEXT("Interp"))
251 Если (VarProperty.HasAnyPropertyFlags(CPF_Config))
253   Вызывает PropertySpecifiers.Emplace(TEXT("Config"))
256 Если (VarProperty.HasAnyPropertyFlags(CPF_Transient))
258   Вызывает PropertySpecifiers.Emplace(TEXT("Transient"))
261 Если (VarProperty.HasAnyPropertyFlags(CPF_SaveGame))
263   Вызывает PropertySpecifiers.Emplace(TEXT("SaveGame"))
266 Если (VarProperty.HasAnyPropertyFlags(CPF_AdvancedDisplay))
268   Вызывает PropertySpecifiers.Emplace(TEXT("AdvancedDisplay"))
271 Если (VarProperty.HasMetaData(FEdMode::MD_MakeEditWidget) && VarProperty.GetBoolMetaData(FEdMode::MD_MakeEditWidget))
273   Вызывает PropertySpecifiers.Emplace(TEXT("MakeEditWidget"))
278 Если (const TMap<FName, FString>* MetaDataMap = VarProperty.GetMetaDataMap())
281   Объявляет — static const TArray<FName> IgnoreMetaData = { FBlueprintMetadata::MD_DeprecationMessage, FBlueprintMetadata::MD_FunctionCategory, FBlueprintMetadata::MD_Tooltip, FBlueprintMetadata::MD_Private, FEdMode::MD_MakeEditWidget };
290   Объявляет — TArray<FString> MetaSpecifiers;
292   Перебор — for (const TPair<FName, FString>& MetaPair : *MetaDataMap)
295     Если (IgnoreMetaData.Contains(MetaPair.Key))
297       Переходит к следующей итерации — continue;
301     Если (MetaPair.Key == FBlueprintMetadata::MD_DisplayName)
303       Если (MetaPair.Value == FName::NameToDisplayString(VarProperty.GetName(), !!CastField<FBoolProperty>(&VarProperty)))
305         Переходит к следующей итерации — continue;
309     Вызывает MetaSpecifiers.Emplace(FString::Printf(TEXT("%s=\"%s\""), *MetaPair.Key.ToString(), *MetaPair.Value))
312   Если (!MetaSpecifiers.IsEmpty())
314     Вызывает PropertySpecifiers.Emplace(FString::Printf(TEXT("meta=(%s)"), *FString::Join(MetaSpecifiers, TEXT(", "))))
319 Возвращает FString::Join(PropertySpecifiers, TEXT(", "))
```

<a id="sym-164308"></a>

## FHeaderViewVariableListItem::GetOwningClassName

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 322 · function

```
FString FHeaderViewVariableListItem::GetOwningClassName(const FProperty & VarProperty) const
```

AST · строки 322–331

```
324 Объявляет — UClass* OwningClass = VarProperty.GetOwnerClass();
325 Если (OwningClass && OwningClass->ClassGeneratedBy)
327   Возвращает OwningClass->GetPrefixCPP() + OwningClass->ClassGeneratedBy->GetName()
330 Возвращает TEXT("")
```

<a id="sym-164309"></a>

## FHeaderViewVariableListItem::OnVerifyRenameTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 333 · function

```
bool FHeaderViewVariableListItem::OnVerifyRenameTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UObject> WeakAsset)
```

AST · строки 333–362

```
335 Если (!IsValidCPPIdentifier(InNewName.ToString()))
337   Записывает в OutErrorText значение InvalidCPPIdentifierErrorText
338   Возвращает false
341 Объявляет — UObject* Asset = WeakAsset.Get();
343 Если (const UBlueprint* Blueprint = Cast<UBlueprint>(Asset))
345   Объявляет — FKismetNameValidator NameValidator(Blueprint, NAME_None, nullptr);
346   Объявляет — const EValidatorResult Result = NameValidator.IsValid(InNewName.ToString());
347   Если (Result != EValidatorResult::Ok)
349     Записывает в OutErrorText значение GetErrorTextFromValidatorResult(Result)
350     Возвращает false
353   Возвращает true
356 Если (const UUserDefinedStruct* Struct = Cast<UUserDefinedStruct>(Asset))
358   Возвращает FStructureEditorUtils::IsUniqueVariableFriendlyName(Struct, InNewName.ToString())
361 Возвращает false
```

<a id="sym-164310"></a>

## FHeaderViewVariableListItem::OnRenameTextCommitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.cpp, строка 364 · function

```
void FHeaderViewVariableListItem::OnRenameTextCommitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UObject> WeakAsset)
```

AST · строки 364–384

```
366 Если (TextCommitType == ETextCommit::OnEnter)
368   Если (UObject* Asset = WeakAsset.Get())
370     Объявляет — const FString& CommittedString = CommittedText.ToString();
371     Если (IsValidCPPIdentifier(CommittedString))
373       Если (UBlueprint* Blueprint = Cast<UBlueprint>(Asset))
375         Вызывает FBlueprintEditorUtils::RenameMemberVariable(Blueprint, IllegalName, FName(CommittedString))
377       Иначе
377         Если (UUserDefinedStruct* Struct = Cast<UUserDefinedStruct>(Asset))
379           Вызывает FStructureEditorUtils::RenameVariable(Struct, IllegalName.ToString(), CommittedString)
```

<a id="sym-164311"></a>

## FHeaderViewVariableListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 15 · prototype

```
FHeaderViewListItemPtr FHeaderViewVariableListItem::Create(const FBPVariableDescription * VariableDesc,const FProperty & VarProperty)
```

[Разбор связанной реализации](symbols-0165.md#sym-164303)

Комментарий исходника

```
Creates a list item for the Header view representing a variable declaration for the given blueprint variable
```

<a id="sym-164312"></a>

## FHeaderViewVariableListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 18 · prototype

```
void FHeaderViewVariableListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164304)

Комментарий исходника

```
~ FHeaderViewListItem Interface
```

<a id="sym-164313"></a>

## FHeaderViewVariableListItem::FHeaderViewVariableListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 22 · prototype

```
FHeaderViewVariableListItem::FHeaderViewVariableListItem(const FBPVariableDescription * VariableDesc,const FProperty & VarProperty)
```

[Разбор связанной реализации](symbols-0165.md#sym-164305)

<a id="sym-164314"></a>

## FHeaderViewVariableListItem::FormatDelegateDeclaration

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 25 · prototype

```
void FHeaderViewVariableListItem::FormatDelegateDeclaration(const FMulticastDelegateProperty & DelegateProp)
```

[Разбор связанной реализации](symbols-0165.md#sym-164306)

Комментарий исходника

```
Formats a line declaring a delegate type and appends it to the item strings
```

<a id="sym-164315"></a>

## FHeaderViewVariableListItem::GetConditionalUPropertySpecifiers

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 28 · prototype

```
FString FHeaderViewVariableListItem::GetConditionalUPropertySpecifiers(const FProperty & VarProperty) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164307)

Комментарий исходника

```
Returns a string containing the specifiers for the UPROPERTY line
```

<a id="sym-164316"></a>

## FHeaderViewVariableListItem::GetOwningClassName

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 31 · prototype

```
FString FHeaderViewVariableListItem::GetOwningClassName(const FProperty & VarProperty) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164308)

Комментарий исходника

```
Returns the name of the owning class
```

<a id="sym-164317"></a>

## FHeaderViewVariableListItem::OnVerifyRenameTextChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 33 · prototype

```
bool FHeaderViewVariableListItem::OnVerifyRenameTextChanged(const FText & InNewName,FText & OutErrorText,TWeakObjectPtr<UObject> WeakAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164309)

<a id="sym-164318"></a>

## FHeaderViewVariableListItem::OnRenameTextCommitted

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/HeaderViewVariableListItem.h, строка 34 · prototype

```
void FHeaderViewVariableListItem::OnRenameTextCommitted(const FText & CommittedText,ETextCommit::Type TextCommitType,TWeakObjectPtr<UObject> WeakAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164310)

<a id="sym-164319"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(LogBlueprintHeaderView)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-164320"></a>

## __anon3eaca8630111::FHeaderViewSyntaxDecorator::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 63 · function

```
TSharedRef<FHeaderViewSyntaxDecorator> __anon3eaca8630111::FHeaderViewSyntaxDecorator::Create(FString InName,const FSlateColor & InColor)
```

AST · строки 63–66

```
65 Возвращает MakeShareable(new FHeaderViewSyntaxDecorator(MoveTemp(InName), InColor))
```

<a id="sym-164321"></a>

## __anon3eaca8630111::FHeaderViewSyntaxDecorator::Supports

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 68 · function

```
bool __anon3eaca8630111::FHeaderViewSyntaxDecorator::Supports(const FTextRunParseResults & RunInfo,const FString & Text) const
```

Результат определяет оператор == для левого операнда RunInfo.Name и правого операнда DecoratorName.

AST · строки 68–71

```
70 Возвращает RunInfo.Name == DecoratorName
```

<a id="sym-164322"></a>

## __anon3eaca8630111::FHeaderViewSyntaxDecorator::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 73 · function

```
TSharedRef<ISlateRun> __anon3eaca8630111::FHeaderViewSyntaxDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & ModelText,const ISlateStyle * Style)
```

AST · строки 73–87

```
75 Объявляет — FRunInfo RunInfo(RunParseResult.Name);
76 Перебор — for (const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
78   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid(Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
81 Вызывает ModelText->Append(OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.Len()))
83 Объявляет — FTextBlockStyle TextStyle = FBlueprintHeaderViewModule::HeaderViewTextStyle;
84 Вызывает TextStyle.SetColorAndOpacity(TextColor)
86 Возвращает FSlateTextRun::Create(RunInfo, ModelText, TextStyle)
```

<a id="sym-164323"></a>

## __anon3eaca8630111::FHeaderViewSyntaxDecorator::FHeaderViewSyntaxDecorator

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 91 · function

```
__anon3eaca8630111::FHeaderViewSyntaxDecorator::FHeaderViewSyntaxDecorator(FString && InName,const FSlateColor & InColor)
```

AST · строки 91–95

```
92 Инициализирует — : DecoratorName(MoveTemp(InName)) , TextColor(InColor)
94 Пустое тело функции.
```

<a id="sym-164324"></a>

## FHeaderViewListItem::GenerateWidgetForItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 113 · function

```
TSharedRef<SWidget> FHeaderViewListItem::GenerateWidgetForItem()
```

AST · строки 113–132

```
115 Объявляет — const UBlueprintHeaderViewSettings* HeaderViewSettings = GetDefault<UBlueprintHeaderViewSettings>();
116 Объявляет — const FHeaderViewSyntaxColors& SyntaxColors = HeaderViewSettings->SyntaxColors;
118 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .Padding(FMargin(4.0f)) [ SNew(SRichTextBlock) .Text(FText::FromString(RichTextString)) .TextStyle(&FBlueprintHeaderViewModule::HeaderViewTextStyle) +SRichTextBlock::Decorator(FHeaderViewSyntaxDecorator::Create(HeaderViewSyntaxDecorators::CommentDecorator, SyntaxColors.Comment)) +SRichTextBlock::Decorator(FHeaderViewSyntaxDecorator::Create(HeaderViewSyntaxDecorators::ErrorDecorator, SyntaxColors.Error)) +SRichTextBlock::Decorator(FHeaderViewSyntaxDecorator::Create(HeaderViewSyntaxDecorators::IdentifierDecorator, SyntaxColors.Identifier)) +SRichTextBlock::Decorator(FHeaderViewSyntaxDecorator::Create(HeaderViewSyntaxDecorators::KeywordDecorator, SyntaxColors.Keyword)) +SRichTextBlock::Decorator(FHeaderViewSyntaxDecorator::Create(HeaderViewSyntaxDecorators::MacroDecorator, SyntaxColors.Macro)) +SRichTextBlock::Decorator(FHeaderViewSyntaxDecorator::Create(HeaderViewSyntaxDecorators::TypenameDecorator, SyntaxColors.Typename)) ]
```

<a id="sym-164325"></a>

## FHeaderViewListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 134 · function

```
TSharedPtr<FHeaderViewListItem> FHeaderViewListItem::Create(FString InRawString,FString InRichText)
```

AST · строки 134–137

```
136 Возвращает MakeShareable(new FHeaderViewListItem(MoveTemp(InRawString), MoveTemp(InRichText)))
```

<a id="sym-164326"></a>

## FHeaderViewListItem::FHeaderViewListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 139 · function

```
FHeaderViewListItem::FHeaderViewListItem(FString && InRawString,FString && InRichText)
```

AST · строки 139–143

```
140 Инициализирует — : RichTextString(MoveTemp(InRichText)) , RawItemString(MoveTemp(InRawString))
142 Пустое тело функции.
```

<a id="sym-164327"></a>

## FHeaderViewListItem::FormatCommentString

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 145 · function

```
void FHeaderViewListItem::FormatCommentString(FString InComment,FString & OutRawString,FString & OutRichString)
```

AST · строки 145–171

```
148 Вызывает UE::String::FromHostLineEndingsInline(InComment)
150 Если (InComment.Contains("\n"))
155   Записывает в InComment значение TEXT("/**\n") + InComment
156   Вызывает InComment.ReplaceInline(TEXT("\n"), TEXT("\n * "))
157   Вызывает InComment.Append(TEXT("\n */"))
159 Иначе
162   Записывает в InComment значение FString::Printf(TEXT("/** %s */"), *InComment)
166 Записывает в OutRawString значение InComment
169 Вызывает InComment.ReplaceInline(TEXT("\n"), *FString::Printf(TEXT("</>\n<%s>"), *HeaderViewSyntaxDecorators::CommentDecorator))
170 Записывает в OutRichString значение FString::Printf(TEXT("<%s>%s</>"), *HeaderViewSyntaxDecorators::CommentDecorator, *InComment)
```

<a id="sym-164328"></a>

## FHeaderViewListItem::GetCPPTypenameForProperty

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 173 · function

```
FString FHeaderViewListItem::GetCPPTypenameForProperty(const FProperty * InProperty,bool bIsMemberProperty)
```

AST · строки 173–196

```
175 Если (InProperty)
177   Объявляет — FString ExtendedTypeText;
178   Объявляет — FString Typename = InProperty->GetCPPType(&ExtendedTypeText) + ExtendedTypeText;
180   Если (bIsMemberProperty)
182     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
185       Вызывает Typename.LeftChopInline(1)
186       Записывает в Typename значение FString::Printf(TEXT("TObjectPtr<%s>"), *Typename)
190   Возвращает Typename
192 Иначе
194   Возвращает TEXT("")
```

<a id="sym-164329"></a>

## FHeaderViewListItem::IsValidCPPIdentifier

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 198 · function

```
bool FHeaderViewListItem::IsValidCPPIdentifier(const FString & InIdentifier)
```

AST · строки 198–205

```
203 Объявляет — static const FRegexPattern RegexPattern = FRegexPattern(TEXT("^[A-Za-z_]\\w*$"));
204 Возвращает FRegexMatcher(RegexPattern, InIdentifier).FindNext()
```

<a id="sym-164330"></a>

## FHeaderViewListItem::GetErrorTextFromValidatorResult

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 207 · function

```
const FText & FHeaderViewListItem::GetErrorTextFromValidatorResult(EValidatorResult Result)
```

Границы Ctags · строки 207–223

```
209 Объявляет — static const TMap<EValidatorResult, FText> ErrorTextMap = { {EValidatorResult::AlreadyInUse, LOCTEXT("AlreadyInUse", "The name is already in use.")}, {EValidatorResult::EmptyName, LOCTEXT("EmptyName", "The name is empty.")}, {EValidatorResult::TooLong, LOCTEXT("TooLong", "The name is too long.")}, {EValidatorResult::LocallyInUse, LOCTEXT("LocallyInUse", "The name is already in use locally.")} };
217 Если (const FText* ErrorText = ErrorTextMap.Find(Result))
219   Возвращает *ErrorText
222 Возвращает FText::GetEmpty()
```

<a id="sym-164331"></a>

## SBlueprintHeaderView::Construct

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 227 · function

```
void SBlueprintHeaderView::Construct(const FArguments & InArgs)
```

AST · строки 227–358

```
229 Объявляет — const float PaddingAmount = 8.0f;
230 Записывает в SelectedBlueprint значение nullptr
232 Записывает в CommandList значение MakeShared<FUICommandList>()
234 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &SBlueprintHeaderView::OnCopy), FCanExecuteAction::CreateRaw(this, &SBlueprintHeaderView::CanCopy))
238 Вызывает CommandList->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateRaw(this, &SBlueprintHeaderView::OnSelectAll))
241 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(PaddingAmount)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ClassPickerLabel", "Displaying Blueprint:")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SSpacer) .Size(FVector2D(PaddingAmount)) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(400.0f) [ SAssignNew(ClassPickerComboButton, SComboButton) .OnGetMenuContent(this, &SBlueprintHeaderView::GetClassPickerMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &SBlueprintHeaderView::GetClassPickerText) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("BrowseToBlueprintTooltip", "Browse to Selected Blueprint in Content Browser")) .OnClicked(this, &SBlueprintHeaderView::BrowseToAssetClicked) .ContentPadding(4.0f) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("EditBlueprintTooltip", "Open Selected Blueprint in Blueprint Editor")) .OnClicked(this, &SBlueprintHeaderView::OpenAssetEditorClicked) .ContentPadding(4.0f) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SComboButton) .HasDownArrow(false) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent(this, &SBlueprintHeaderView::GetSettingsMenuContent) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Toolbar.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .Padding(FMargin(5, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("SettingsLabel", "Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] +SVerticalBox::Slot() .Padding(FMargin(PaddingAmount)) [ //TODO: Add a scroll bar when this overflows from the available space // SNew(SScrollBox) // .Orientation(Orient_Horizontal) // +SScrollBox::Slot() // [ SAssignNew(ListView, SListView<FHeaderViewListItemPtr>) .ListItemsSource(&ListItems) .OnGenerateRow(this, &SBlueprintHeaderView::GenerateRowForItem) .OnContextMenuOpening(this, &SBlueprintHeaderView::OnContextMenuOpening) .OnMouseButtonDoubleClick(this, &SBlueprintHeaderView::OnItemDoubleClicked) // ] ] ]
```

<a id="sym-164332"></a>

## SBlueprintHeaderView::~SBlueprintHeaderView

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 360 · function

```
SBlueprintHeaderView::~SBlueprintHeaderView()
```

AST · строки 360–370

```
362 Если (UBlueprint* Blueprint = SelectedBlueprint.Get())
364   Вызывает Blueprint->OnChanged().RemoveAll(this)
366 Иначе
366   Если (UUserDefinedStruct* Struct = SelectedStruct.Get())
368     Вызывает Struct->OnStructChanged().RemoveAll(this)
```

<a id="sym-164333"></a>

## SBlueprintHeaderView::OnKeyDown

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 372 · function

```
FReply SBlueprintHeaderView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 372–380

```
374 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
376   Возвращает FReply::Handled()
379 Возвращает FReply::Unhandled()
```

<a id="sym-164334"></a>

## SBlueprintHeaderView::NotifyPostChange

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 382 · function

```
void SBlueprintHeaderView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 382–390

```
384 Объявляет — UBlueprintHeaderViewSettings* BlueprintHeaderViewSettings = GetMutableDefault<UBlueprintHeaderViewSettings>();
385 Вызывает check(BlueprintHeaderViewSettings)
386 Вызывает BlueprintHeaderViewSettings->SaveConfig()
389 Вызывает RepopulateListView()
```

<a id="sym-164335"></a>

## SBlueprintHeaderView::GetClassPickerText

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 392 · function

```
FText SBlueprintHeaderView::GetClassPickerText() const
```

AST · строки 392–404

```
394 Если (const UBlueprint* Blueprint = SelectedBlueprint.Get())
396   Возвращает FText::FromName(Blueprint->GetFName())
398 Иначе
398   Если (const UUserDefinedStruct* Struct = SelectedStruct.Get())
400     Возвращает FText::FromName(Struct->GetFName())
403 Возвращает LOCTEXT("ClassPickerPickClass", "Select Blueprint Class")
```

<a id="sym-164336"></a>

## SBlueprintHeaderView::GetClassPickerMenuContent

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 406 · function

```
TSharedRef<SWidget> SBlueprintHeaderView::GetClassPickerMenuContent()
```

AST · строки 406–424

```
408 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
410 Объявляет — FAssetPickerConfig AssetPickerConfig;
411 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
412 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SBlueprintHeaderView::OnAssetSelected)
413 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
414 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UUserDefinedStruct::StaticClass()->GetClassPathName())
415 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
416 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("HeaderPreviewClassPickerSettings")
417 Объявляет — TSharedRef<SWidget> AssetPickerWidget = ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig);
419 Возвращает SNew(SBox) .HeightOverride(500.f) [ AssetPickerWidget ]
```

<a id="sym-164337"></a>

## SBlueprintHeaderView::GetSettingsMenuContent

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 426 · function

```
TSharedRef<SWidget> SBlueprintHeaderView::GetSettingsMenuContent()
```

AST · строки 426–438

```
428 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
429 Объявляет — FDetailsViewArgs DetailsViewArgs;
431 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
432 Записывает в DetailsViewArgs.bShowOptions значение false
433 Записывает в DetailsViewArgs.NotifyHook значение this
435 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
436 Вызывает DetailsView->SetObject(GetMutableDefault<UBlueprintHeaderViewSettings>())
437 Возвращает DetailsView
```

<a id="sym-164338"></a>

## SBlueprintHeaderView::OnAssetSelected

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 440 · function

```
void SBlueprintHeaderView::OnAssetSelected(const FAssetData & SelectedAsset)
```

AST · строки 440–468

```
442 Вызывает ClassPickerComboButton->SetIsOpen(false)
444 Если (UBlueprint* OldBlueprint = SelectedBlueprint.Get())
446   Вызывает OldBlueprint->OnChanged().RemoveAll(this)
448 Иначе
448   Если (UUserDefinedStruct* OldStruct = SelectedStruct.Get())
450     Вызывает OldStruct->OnStructChanged().RemoveAll(this)
453 Записывает в SelectedBlueprint значение nullptr
454 Записывает в SelectedStruct значение nullptr
456 Если (UBlueprint* Blueprint = Cast<UBlueprint>(SelectedAsset.GetAsset()))
458   Вызывает Blueprint->OnChanged().AddRaw(this, &SBlueprintHeaderView::OnBlueprintChanged)
459   Записывает в SelectedBlueprint значение Blueprint
461 Иначе
461   Если (UUserDefinedStruct* UDS = Cast<UUserDefinedStruct>(SelectedAsset.GetAsset()))
463     Вызывает UDS->OnStructChanged().AddRaw(this, &SBlueprintHeaderView::OnStructChanged)
464     Записывает в SelectedStruct значение UDS
467 Вызывает RepopulateListView()
```

<a id="sym-164339"></a>

## SBlueprintHeaderView::GenerateRowForItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 470 · function

```
TSharedRef<ITableRow> SBlueprintHeaderView::GenerateRowForItem(FHeaderViewListItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 470–478

```
472 Возвращает SNew(STableRow<FHeaderViewListItemPtr>, OwnerTable) .Style(&FBlueprintHeaderViewModule::HeaderViewTableRowStyle) .Content() [ Item->GenerateWidgetForItem() ]
```

<a id="sym-164340"></a>

## SBlueprintHeaderView::RepopulateListView

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 480 · function

```
void SBlueprintHeaderView::RepopulateListView()
```

AST · строки 480–508

```
482 Вызывает ListItems.Empty()
484 Если (UBlueprint* Blueprint = SelectedBlueprint.Get())
487   Вызывает ListItems.Add(FHeaderViewClassListItem::Create(SelectedBlueprint))
489   Вызывает PopulateFunctionItems(Blueprint)
491   Вызывает PopulateVariableItems(Blueprint->SkeletonGeneratedClass)
494   Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT("};"), TEXT("};")))
496 Иначе
496   Если (UUserDefinedStruct* Struct = SelectedStruct.Get())
499     Вызывает ListItems.Add(FHeaderViewStructListItem::Create(Struct))
501     Вызывает PopulateVariableItems(Struct)
504     Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT("};"), TEXT("};")))
507 Вызывает ListView->RequestListRefresh()
```

<a id="sym-164341"></a>

## SBlueprintHeaderView::PopulateFunctionItems

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 510 · function

```
void SBlueprintHeaderView::PopulateFunctionItems(const UBlueprint * Blueprint)
```

AST · строки 510–560

```
512 Если (Blueprint)
514   Объявляет — TArray<const UEdGraph*> FunctionGraphs;
515   Вызывает GatherFunctionGraphs(Blueprint, FunctionGraphs)
518   Объявляет — int32 PrevAccessSpecifier = 0;
519   Перебор — for (const UEdGraph* FunctionGraph : FunctionGraphs)
521     Если (FunctionGraph && !UEdGraphSchema_K2::IsConstructionScript(FunctionGraph))
523       Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
524       Вызывает FunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes)
526       Если (ensure(EntryNodes.Num() == 1 && EntryNodes[0]))
528         Объявляет — int32 AccessSpecifier = EntryNodes[0]->GetFunctionFlags() & FUNC_AccessSpecifiers;
529         Записывает в AccessSpecifier значение AccessSpecifier ? AccessSpecifier : FUNC_Public
531         Если (AccessSpecifier != PrevAccessSpecifier)
533           Выбор ветви — switch (AccessSpecifier)
535             Ветка default
536             Ветка FUNC_Public
537               Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT("public:"), FString::Printf(TEXT("<%s>public</>:"), *HeaderViewSyntaxDecorators::KeywordDecorator)))
538               Выходит из ближайшего цикла или switch — break;
539             Ветка FUNC_Protected
540               Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT("protected:"), FString::Printf(TEXT("<%s>protected</>:"), *HeaderViewSyntaxDecorators::KeywordDecorator)))
541               Выходит из ближайшего цикла или switch — break;
542             Ветка FUNC_Private
543               Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT("private:"), FString::Printf(TEXT("<%s>private</>:"), *HeaderViewSyntaxDecorators::KeywordDecorator)))
544               Выходит из ближайшего цикла или switch — break;
547         Иначе
550           Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT(""), TEXT("")))
553         Записывает в PrevAccessSpecifier значение AccessSpecifier
555         Вызывает ListItems.Add(FHeaderViewFunctionListItem::Create(EntryNodes[0]))
```

<a id="sym-164342"></a>

## SBlueprintHeaderView::GatherFunctionGraphs

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 562 · function

```
void SBlueprintHeaderView::GatherFunctionGraphs(const UBlueprint * Blueprint,TArray<const UEdGraph * > & OutFunctionGraphs)
```

AST · строки 562–589

```
564 Перебор — for (const UEdGraph* FunctionGraph : Blueprint->FunctionGraphs)
566   Вызывает OutFunctionGraphs.Add(FunctionGraph)
569 Объявляет — const UBlueprintHeaderViewSettings* BlueprintHeaderViewSettings = GetDefault<UBlueprintHeaderViewSettings>();
570 Если (BlueprintHeaderViewSettings->SortMethod == EHeaderViewSortMethod::SortByAccessSpecifier)
572   Вызывает OutFunctionGraphs.Sort([](const UEdGraph& LeftGraph, const UEdGraph& RightGraph) { TArray<UK2Node_FunctionEntry*> LeftEntryNodes; LeftGraph.GetNodesOfClass<UK2Node_FunctionEntry>(LeftEntryNodes); TArray<UK2Node_FunctionEntry*> RightEntryNodes; RightGraph.GetNodesOfClass<UK2Node_FunctionEntry>(RightEntryNodes); if (ensure(LeftEntryNodes.Num() == 1 && LeftEntryNodes[0] && RightEntryNodes.Num() == 1 && RightEntryNodes[0])) { const int32 LeftAccessSpecifier = LeftEntryNodes[0]->GetFunctionFlags() & FUNC_AccessSpecifiers; const int32 RightAccessSpecifier = RightEntryNodes[0]->GetFunctionFlags() & FUNC_AccessSpecifiers; return (LeftAccessSpecifier == FUNC_Public && RightAccessSpecifier != FUNC_Public) || (LeftAccessSpecifier == FUNC_Protected && RightAccessSpecifier == FUNC_Private); } return false; })
```

<a id="sym-164343"></a>

## SBlueprintHeaderView::GatherFunctionGraphs::__anon3eaca8630202

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 573 · function

```
SBlueprintHeaderView::GatherFunctionGraphs::__anon3eaca8630202(const UEdGraph& LeftGraph, const UEdGraph& RightGraph)
```

Лямбда AST · строки 573–587

```
572 Захват лямбды — []
574 Объявляет — TArray<UK2Node_FunctionEntry*> LeftEntryNodes;
575 Вызывает LeftGraph.GetNodesOfClass<UK2Node_FunctionEntry>(LeftEntryNodes)
576 Объявляет — TArray<UK2Node_FunctionEntry*> RightEntryNodes;
577 Вызывает RightGraph.GetNodesOfClass<UK2Node_FunctionEntry>(RightEntryNodes)
578 Если (ensure(LeftEntryNodes.Num() == 1 && LeftEntryNodes[0] && RightEntryNodes.Num() == 1 && RightEntryNodes[0]))
580   Объявляет — const int32 LeftAccessSpecifier = LeftEntryNodes[0]->GetFunctionFlags() & FUNC_AccessSpecifiers;
581   Объявляет — const int32 RightAccessSpecifier = RightEntryNodes[0]->GetFunctionFlags() & FUNC_AccessSpecifiers;
583   Возвращает (LeftAccessSpecifier == FUNC_Public && RightAccessSpecifier != FUNC_Public) || (LeftAccessSpecifier == FUNC_Protected && RightAccessSpecifier == FUNC_Private)
586 Возвращает false
```

<a id="sym-164344"></a>

## SBlueprintHeaderView::AddVariableItems

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 591 · function

```
void SBlueprintHeaderView::AddVariableItems(TArray<const FProperty * > VarProperties)
```

AST · строки 591–645

```
593 Объявляет — const int32 Private = 2;
594 Объявляет — const int32 Public = 1;
596 Объявляет — const UBlueprintHeaderViewSettings* BlueprintHeaderViewSettings = GetDefault<UBlueprintHeaderViewSettings>();
597 Если (BlueprintHeaderViewSettings->SortMethod == EHeaderViewSortMethod::SortByAccessSpecifier)
599   Вызывает VarProperties.Sort([](const FProperty& LeftProp, const FProperty& RightProp) { return !LeftProp.GetBoolMetaData(FBlueprintMetadata::MD_Private) && RightProp.GetBoolMetaData(FBlueprintMetadata::MD_Private); })
604 Иначе
604   Если (BlueprintHeaderViewSettings->SortMethod == EHeaderViewSortMethod::SortForOptimalPadding)
606     Вызывает SortPropertiesForPadding(VarProperties)
610 Объявляет — int32 PrevAccessSpecifier = 0;
611 Перебор — for (const FProperty* VarProperty : VarProperties)
613   Объявляет — const int32 AccessSpecifier = VarProperty->GetBoolMetaData(FBlueprintMetadata::MD_Private) ? Private : Public;
614   Если (AccessSpecifier != PrevAccessSpecifier)
616     Выбор ветви — switch (AccessSpecifier)
618       Ветка Public
619         Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT("public:"), FString::Printf(TEXT("<%s>public</>:"), *HeaderViewSyntaxDecorators::KeywordDecorator)))
620         Выходит из ближайшего цикла или switch — break;
621       Ветка Private
622         Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT("private:"), FString::Printf(TEXT("<%s>private</>:"), *HeaderViewSyntaxDecorators::KeywordDecorator)))
623         Выходит из ближайшего цикла или switch — break;
626     Записывает в PrevAccessSpecifier значение AccessSpecifier
628   Иначе
631     Вызывает ListItems.Add(FHeaderViewListItem::Create(TEXT(""), TEXT("")))
634   Объявляет — FBPVariableDescription* VariableDesc = nullptr;
635   Если (UBlueprint* Blueprint = SelectedBlueprint.Get())
637     Записывает в VariableDesc значение Blueprint->NewVariables.FindByPredicate([&VarProperty](const FBPVariableDescription& Desc) { return Desc.VarName == VarProperty->GetFName(); })
643   Вызывает ListItems.Add(FHeaderViewVariableListItem::Create(VariableDesc, *VarProperty))
```

<a id="sym-164345"></a>

## SBlueprintHeaderView::AddVariableItems::__anon3eaca8630302

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 600 · function

```
SBlueprintHeaderView::AddVariableItems::__anon3eaca8630302(const FProperty& LeftProp, const FProperty& RightProp)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — []
601 Возвращает !LeftProp.GetBoolMetaData(FBlueprintMetadata::MD_Private) && RightProp.GetBoolMetaData(FBlueprintMetadata::MD_Private)
```

<a id="sym-164346"></a>

## SBlueprintHeaderView::AddVariableItems::__anon3eaca8630402

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 638 · function

```
SBlueprintHeaderView::AddVariableItems::__anon3eaca8630402(const FBPVariableDescription& Desc)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [&VarProperty]
639 Возвращает Desc.VarName == VarProperty->GetFName()
```

<a id="sym-164347"></a>

## SBlueprintHeaderView::PopulateVariableItems

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 647 · function

```
void SBlueprintHeaderView::PopulateVariableItems(const UStruct * Struct)
```

AST · строки 647–661

```
649 Объявляет — TArray<const FProperty*> VarProperties;
650 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
652   Если (const FProperty* VarProperty = *PropertyIt)
654     Если (VarProperty->HasAnyPropertyFlags(CPF_BlueprintVisible))
656       Вызывает VarProperties.Add(VarProperty)
660 Вызывает AddVariableItems(VarProperties)
```

<a id="sym-164348"></a>

## SBlueprintHeaderView::SortPropertiesForPadding

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 663 · function

```
void SBlueprintHeaderView::SortPropertiesForPadding(TArray<const FProperty * > & InOutProperties)
```

AST · строки 663–718

```
665 Объявляет — TArray<const FProperty*> SortedProperties;
666 Вызывает SortedProperties.Reserve(InOutProperties.Num())
668 Объявляет — auto GetNeededPadding = [] (int32 Offset, int32 Alignment) { if (Offset % Alignment == 0) { return 0; } return Alignment - (Offset % Alignment); };
690 Объявляет — int32 CurrentOffset = 0;
691 Цикл с условием — while (!InOutProperties.IsEmpty())
693   Объявляет — int32 BestIndex = INDEX_NONE;
694   Объявляет — int32 BestAlignment = 0;
695   Объявляет — int32 BestPadding = 0;
696   Цикл — for (int32 PropIndex = 0; PropIndex < InOutProperties.Num(); ++PropIndex)
698     Объявляет — const FProperty* Property = InOutProperties[PropIndex];
699     Объявляет — const int32 PropAlignment = Property->GetMinAlignment();
700     Объявляет — const int32 PropPadding = GetNeededPadding(CurrentOffset, PropAlignment);
702     Если (BestIndex == INDEX_NONE || PropPadding < BestPadding || (PropPadding == BestPadding && PropAlignment > BestAlignment))
706       Записывает в BestIndex значение PropIndex
707       Записывает в BestAlignment значение PropAlignment
708       Записывает в BestPadding значение PropPadding
712   Вызывает SortedProperties.Add(InOutProperties[BestIndex])
713   Вызывает InOutProperties.RemoveAt(BestIndex, EAllowShrinking::No)
714   Обновляет CurrentOffset операцией += с BestPadding + SortedProperties.Last()->GetSize()
717 Записывает в InOutProperties значение MoveTemp(SortedProperties)
```

<a id="sym-164349"></a>

## SBlueprintHeaderView::SortPropertiesForPadding::__anon3eaca8630502

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 669 · function

```
SBlueprintHeaderView::SortPropertiesForPadding::__anon3eaca8630502(int32 Offset, int32 Alignment)
```

Лямбда AST · строки 669–676

```
668 Захват лямбды — []
670 Если (Offset % Alignment == 0)
672   Возвращает 0
675 Возвращает Alignment - (Offset % Alignment)
```

<a id="sym-164350"></a>

## SBlueprintHeaderView::OnContextMenuOpening

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 720 · function

```
TSharedPtr<SWidget> SBlueprintHeaderView::OnContextMenuOpening()
```

AST · строки 720–736

```
722 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
724 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().SelectAll)
725 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
727 Объявляет — TArray<FHeaderViewListItemPtr> SelectedListItems;
728 Вызывает ListView->GetSelectedItems(SelectedListItems)
729 Если (SelectedListItems.Num() == 1)
731   Объявляет — TWeakObjectPtr<UObject> SelectedAsset = SelectedBlueprint.IsValid() ? (UObject*)SelectedBlueprint.Get() : (UObject*)SelectedStruct.Get();
732   Вызывает SelectedListItems[0]->ExtendContextMenu(MenuBuilder, SelectedAsset)
735 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-164351"></a>

## SBlueprintHeaderView::OnItemDoubleClicked

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 738 · function

```
void SBlueprintHeaderView::OnItemDoubleClicked(FHeaderViewListItemPtr Item)
```

AST · строки 738–742

```
740 Объявляет — TWeakObjectPtr<UObject> SelectedAsset = SelectedBlueprint.IsValid() ? (UObject*)SelectedBlueprint.Get() : (UObject*)SelectedStruct.Get();
741 Вызывает Item->OnMouseButtonDoubleClick(SelectedAsset)
```

<a id="sym-164352"></a>

## SBlueprintHeaderView::OnBlueprintChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 744 · function

```
void SBlueprintHeaderView::OnBlueprintChanged(UBlueprint * InBlueprint)
```

Передаёт управление RepopulateListView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 744–747

```
746 Вызывает RepopulateListView()
```

<a id="sym-164353"></a>

## SBlueprintHeaderView::OnStructChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 749 · function

```
void SBlueprintHeaderView::OnStructChanged(UUserDefinedStruct * InStruct)
```

Передаёт управление RepopulateListView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает RepopulateListView()
```

<a id="sym-164354"></a>

## SBlueprintHeaderView::OnCopy

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 754 · function

```
void SBlueprintHeaderView::OnCopy() const
```

AST · строки 754–768

```
756 Объявляет — const int32 StringReserveSize = 2048;
757 Объявляет — FString CopyText;
758 Вызывает CopyText.Reserve(StringReserveSize)
759 Перебор — for (const FHeaderViewListItemPtr& Item : ListItems)
761   Если (ListView->IsItemSelected(Item))
763     Обновляет CopyText операцией += с Item->GetRawItemString() + LINE_TERMINATOR
767 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyText)
```

<a id="sym-164355"></a>

## SBlueprintHeaderView::CanCopy

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 770 · function

```
bool SBlueprintHeaderView::CanCopy() const
```

AST · строки 770–773

```
772 Возвращает ListView->GetNumItemsSelected() > 0
```

<a id="sym-164356"></a>

## SBlueprintHeaderView::OnSelectAll

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 775 · function

```
void SBlueprintHeaderView::OnSelectAll()
```

Передаёт управление ListView->SetItemSelection с аргументами ListItems, true. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает ListView->SetItemSelection(ListItems, true)
```

<a id="sym-164357"></a>

## SBlueprintHeaderView::BrowseToAssetClicked

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 780 · function

```
FReply SBlueprintHeaderView::BrowseToAssetClicked() const
```

AST · строки 780–798

```
782 Объявляет — TArray<FAssetData> AssetsToSync;
783 Если (UBlueprint* Blueprint = SelectedBlueprint.Get())
785   Вызывает AssetsToSync.Emplace(Blueprint)
787 Иначе
787   Если (UUserDefinedStruct* Struct = SelectedStruct.Get())
789     Вызывает AssetsToSync.Emplace(Struct)
792 Если (!AssetsToSync.IsEmpty())
794   Вызывает GEditor->SyncBrowserToObjects(AssetsToSync)
797 Возвращает FReply::Handled()
```

<a id="sym-164358"></a>

## SBlueprintHeaderView::OpenAssetEditorClicked

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.cpp, строка 800 · function

```
FReply SBlueprintHeaderView::OpenAssetEditorClicked() const
```

AST · строки 800–812

```
802 Если (UBlueprint* Blueprint = SelectedBlueprint.Get())
804   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
806 Иначе
806   Если (UUserDefinedStruct* Struct = SelectedStruct.Get())
808     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Struct)
811 Возвращает FReply::Handled()
```

<a id="sym-164359"></a>

## FHeaderViewListItem::~FHeaderViewListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 37 · prototype

```
FHeaderViewListItem::~FHeaderViewListItem()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-164360"></a>

## FHeaderViewListItem::GenerateWidgetForItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 40 · prototype

```
TSharedRef<SWidget> FHeaderViewListItem::GenerateWidgetForItem()
```

[Разбор связанной реализации](symbols-0165.md#sym-164324)

Комментарий исходника

```
Creates the widget for this list item
```

<a id="sym-164361"></a>

## FHeaderViewListItem::Create

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 43 · prototype

```
TSharedPtr<FHeaderViewListItem> FHeaderViewListItem::Create(FString InRawString,FString InRichText)
```

[Разбор связанной реализации](symbols-0165.md#sym-164325)

Комментарий исходника

```
Creates a basic list item containing some text
```

<a id="sym-164362"></a>

## FHeaderViewListItem::GetRawItemString

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 46 · function

```
const FString & FHeaderViewListItem::GetRawItemString() const
```

Границы Ctags · строки 46–46

```
46 Возвращает RawItemString
```

<a id="sym-164363"></a>

## FHeaderViewListItem::ExtendContextMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 49 · function

```
void FHeaderViewListItem::ExtendContextMenu(FMenuBuilder & InMenuBuilder,TWeakObjectPtr<UObject> InAsset)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-164364"></a>

## FHeaderViewListItem::OnMouseButtonDoubleClick

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 52 · function

```
void FHeaderViewListItem::OnMouseButtonDoubleClick(TWeakObjectPtr<UObject> InAsset)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-164365"></a>

## FHeaderViewListItem::FHeaderViewListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 56 · function

```
FHeaderViewListItem::FHeaderViewListItem()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-164366"></a>

## FHeaderViewListItem::FHeaderViewListItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 58 · prototype

```
FHeaderViewListItem::FHeaderViewListItem(FString && InRawString,FString && InRichText)
```

[Разбор связанной реализации](symbols-0165.md#sym-164326)

<a id="sym-164367"></a>

## FHeaderViewListItem::FormatCommentString

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 66 · prototype

```
void FHeaderViewListItem::FormatCommentString(FString InComment,FString & OutRawString,FString & OutRichString)
```

[Разбор связанной реализации](symbols-0165.md#sym-164327)

Комментарий исходника

```
Formats a string into a C++ comment
@param InComment The string to format as a C++ comment
@param OutRawString The string formatted as a C++ comment
@param OutRichString The string formatted as a C++ comment with rich text decorators for syntax highlighting
```

<a id="sym-164368"></a>

## FHeaderViewListItem::GetCPPTypenameForProperty

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 72 · prototype

```
FString FHeaderViewListItem::GetCPPTypenameForProperty(const FProperty * InProperty,bool bIsMemberProperty=false)
```

[Разбор связанной реализации](symbols-0165.md#sym-164328)

Комментарий исходника

```
returns a string representing the full C++ typename for the given property, 
including template params for container types
```

<a id="sym-164369"></a>

## FHeaderViewListItem::IsValidCPPIdentifier

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 75 · prototype

```
bool FHeaderViewListItem::IsValidCPPIdentifier(const FString & InIdentifier)
```

[Разбор связанной реализации](symbols-0165.md#sym-164329)

Комментарий исходника

```
Checks whether a string is a valid C++ identifier
```

<a id="sym-164370"></a>

## FHeaderViewListItem::GetErrorTextFromValidatorResult

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 78 · prototype

```
const FText & FHeaderViewListItem::GetErrorTextFromValidatorResult(EValidatorResult Result)
```

[Разбор связанной реализации](symbols-0165.md#sym-164330)

Комментарий исходника

```
Returns the correct Error text for a Validator Result
```

<a id="sym-164371"></a>

## SBlueprintHeaderView::SLATE_BEGIN_ARGS

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 96 · function

```
SBlueprintHeaderView::SLATE_BEGIN_ARGS(SBlueprintHeaderView)
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-164372"></a>

## SBlueprintHeaderView::SLATE_END_ARGS

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 100 · prototype

```
SBlueprintHeaderView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-164373"></a>

## SBlueprintHeaderView::~SBlueprintHeaderView

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 104 · prototype

```
SBlueprintHeaderView::~SBlueprintHeaderView()
```

[Разбор связанной реализации](symbols-0165.md#sym-164332)

<a id="sym-164374"></a>

## SBlueprintHeaderView::OnKeyDown

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 107 · prototype

```
FReply SBlueprintHeaderView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164333)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-164375"></a>

## SBlueprintHeaderView::NotifyPostChange

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 112 · prototype

```
void SBlueprintHeaderView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0165.md#sym-164334)

Комментарий исходника

```
Handles when the settings have changed, saves to config
```

<a id="sym-164376"></a>

## SBlueprintHeaderView::OnAssetSelected

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 116 · prototype

```
void SBlueprintHeaderView::OnAssetSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-0165.md#sym-164338)

Комментарий исходника

```
Callback for class picker menu selecting a blueprint asset
```

<a id="sym-164377"></a>

## SBlueprintHeaderView::GetClassPickerText

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 119 · prototype

```
FText SBlueprintHeaderView::GetClassPickerText() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164335)

Комментарий исходника

```
Gets the text for the class picker combo button
```

<a id="sym-164378"></a>

## SBlueprintHeaderView::GetClassPickerMenuContent

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 122 · prototype

```
TSharedRef<SWidget> SBlueprintHeaderView::GetClassPickerMenuContent()
```

[Разбор связанной реализации](symbols-0165.md#sym-164336)

Комментарий исходника

```
Constructs a Blueprint Class picker menu widget
```

<a id="sym-164379"></a>

## SBlueprintHeaderView::GetSettingsMenuContent

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 125 · prototype

```
TSharedRef<SWidget> SBlueprintHeaderView::GetSettingsMenuContent()
```

[Разбор связанной реализации](symbols-0165.md#sym-164337)

Комментарий исходника

```
Constructs a DetailsView widget for the settings menu
```

<a id="sym-164380"></a>

## SBlueprintHeaderView::GenerateRowForItem

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 128 · prototype

```
TSharedRef<ITableRow> SBlueprintHeaderView::GenerateRowForItem(FHeaderViewListItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164339)

Комментарий исходника

```
Generates a row for a given List Item
```

<a id="sym-164381"></a>

## SBlueprintHeaderView::RepopulateListView

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 131 · prototype

```
void SBlueprintHeaderView::RepopulateListView()
```

[Разбор связанной реализации](symbols-0165.md#sym-164340)

Комментарий исходника

```
Clears the list and repopulates it with info for the selected Blueprint
```

<a id="sym-164382"></a>

## SBlueprintHeaderView::PopulateFunctionItems

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 134 · prototype

```
void SBlueprintHeaderView::PopulateFunctionItems(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0165.md#sym-164341)

Комментарий исходника

```
Adds items to the list view representing all functions present in the given blueprint
```

<a id="sym-164383"></a>

## SBlueprintHeaderView::GatherFunctionGraphs

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 137 · prototype

```
void SBlueprintHeaderView::GatherFunctionGraphs(const UBlueprint * Blueprint,TArray<const UEdGraph * > & OutFunctionGraphs)
```

[Разбор связанной реализации](symbols-0165.md#sym-164342)

Комментарий исходника

```
Gathers all function graphs from the blueprint and sorts them according to the selected method from config
```

<a id="sym-164384"></a>

## SBlueprintHeaderView::PopulateVariableItems

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 140 · prototype

```
void SBlueprintHeaderView::PopulateVariableItems(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0165.md#sym-164347)

Комментарий исходника

```
Adds items to the list view representing all variables present in the given asset
```

<a id="sym-164385"></a>

## SBlueprintHeaderView::AddVariableItems

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 141 · prototype

```
void SBlueprintHeaderView::AddVariableItems(TArray<const FProperty * > VarProperties)
```

[Разбор связанной реализации](symbols-0165.md#sym-164344)

<a id="sym-164386"></a>

## SBlueprintHeaderView::SortPropertiesForPadding

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 144 · prototype

```
void SBlueprintHeaderView::SortPropertiesForPadding(TArray<const FProperty * > & InOutProperties)
```

[Разбор связанной реализации](symbols-0165.md#sym-164348)

Комментарий исходника

```
Sorts an array of properties to optimize for minimal C++ struct padding
```

<a id="sym-164387"></a>

## SBlueprintHeaderView::OnContextMenuOpening

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 147 · prototype

```
TSharedPtr<SWidget> SBlueprintHeaderView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0165.md#sym-164350)

Комментарий исходника

```
Creates a context menu for the list view
```

<a id="sym-164388"></a>

## SBlueprintHeaderView::OnItemDoubleClicked

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 150 · prototype

```
void SBlueprintHeaderView::OnItemDoubleClicked(FHeaderViewListItemPtr Item)
```

[Разбор связанной реализации](symbols-0165.md#sym-164351)

Комментарий исходника

```
Called when a List Item is double clicked
```

<a id="sym-164389"></a>

## SBlueprintHeaderView::OnBlueprintChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 153 · prototype

```
void SBlueprintHeaderView::OnBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0165.md#sym-164352)

Комментарий исходника

```
Callback for when the selected asset is modified
```

<a id="sym-164390"></a>

## SBlueprintHeaderView::OnStructChanged

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 154 · prototype

```
void SBlueprintHeaderView::OnStructChanged(UUserDefinedStruct * InStruct)
```

[Разбор связанной реализации](symbols-0165.md#sym-164353)

<a id="sym-164391"></a>

## SBlueprintHeaderView::OnCopy

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 157 · prototype

```
void SBlueprintHeaderView::OnCopy() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164354)

Комментарий исходника

```
UI Command Functions
```

<a id="sym-164392"></a>

## SBlueprintHeaderView::CanCopy

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 158 · prototype

```
bool SBlueprintHeaderView::CanCopy() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164355)

<a id="sym-164393"></a>

## SBlueprintHeaderView::OnSelectAll

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 159 · prototype

```
void SBlueprintHeaderView::OnSelectAll()
```

[Разбор связанной реализации](symbols-0165.md#sym-164356)

<a id="sym-164394"></a>

## SBlueprintHeaderView::BrowseToAssetClicked

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 160 · prototype

```
FReply SBlueprintHeaderView::BrowseToAssetClicked() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164357)

<a id="sym-164395"></a>

## SBlueprintHeaderView::OpenAssetEditorClicked

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Private/SBlueprintHeaderView.h, строка 161 · prototype

```
FReply SBlueprintHeaderView::OpenAssetEditorClicked() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164358)

<a id="sym-164396"></a>

## FBlueprintHeaderViewModule::StartupModule

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderView.h, строка 21 · prototype

```
void FBlueprintHeaderViewModule::StartupModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164235)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-164397"></a>

## FBlueprintHeaderViewModule::ShutdownModule

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderView.h, строка 22 · prototype

```
void FBlueprintHeaderViewModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164236)

<a id="sym-164398"></a>

## FBlueprintHeaderViewModule::IsClassHeaderViewSupported

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderView.h, строка 25 · prototype

```
bool FBlueprintHeaderViewModule::IsClassHeaderViewSupported(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0165.md#sym-164238)

Комментарий исходника

```
Returns whether the Header View supports the given class
```

<a id="sym-164399"></a>

## FBlueprintHeaderViewModule::OpenHeaderViewForAsset

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderView.h, строка 27 · prototype

```
void FBlueprintHeaderViewModule::OpenHeaderViewForAsset(FAssetData InAssetData)
```

[Разбор связанной реализации](symbols-0165.md#sym-164239)

<a id="sym-164400"></a>

## FBlueprintHeaderViewModule::SetupAssetEditorMenuExtender

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderView.h, строка 29 · prototype

```
void FBlueprintHeaderViewModule::SetupAssetEditorMenuExtender()
```

[Разбор связанной реализации](symbols-0165.md#sym-164240)

<a id="sym-164401"></a>

## FBlueprintHeaderViewModule::SetupContentBrowserContextMenuExtender

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderView.h, строка 31 · prototype

```
void FBlueprintHeaderViewModule::SetupContentBrowserContextMenuExtender()
```

[Разбор связанной реализации](symbols-0165.md#sym-164242)

<a id="sym-164402"></a>

## FBlueprintHeaderViewModule::OnExtendContentBrowserAssetSelectionMenu

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderView.h, строка 33 · prototype

```
TSharedRef<FExtender> FBlueprintHeaderViewModule::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0165.md#sym-164243)

<a id="sym-164403"></a>

## FHeaderViewSyntaxColors::FHeaderViewSyntaxColors

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderViewSettings.h, строка 28 · prototype

```
FHeaderViewSyntaxColors::FHeaderViewSyntaxColors()
```

[Разбор связанной реализации](symbols-0165.md#sym-164245)

<a id="sym-164404"></a>

## UBlueprintHeaderViewSettings::UBlueprintHeaderViewSettings

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderViewSettings.h, строка 58 · prototype

```
UE_API UBlueprintHeaderViewSettings::UBlueprintHeaderViewSettings()
```

[Разбор связанной реализации](symbols-0165.md#sym-164246)

<a id="sym-164405"></a>

## UBlueprintHeaderViewSettings::GetCategoryName

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderViewSettings.h, строка 61 · prototype

```
UE_API FName UBlueprintHeaderViewSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164247)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-164406"></a>

## UBlueprintHeaderViewSettings::GetSectionText

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderViewSettings.h, строка 62 · prototype

```
UE_API FText UBlueprintHeaderViewSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164248)

<a id="sym-164407"></a>

## UBlueprintHeaderViewSettings::GetSectionName

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderViewSettings.h, строка 63 · prototype

```
UE_API FName UBlueprintHeaderViewSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164249)

<a id="sym-164408"></a>

## UBlueprintHeaderViewSettings::PostEditChangeProperty

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/Public/BlueprintHeaderViewSettings.h, строка 68 · prototype

```
UE_API void UBlueprintHeaderViewSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164250)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-164409"></a>

## FBlueprintMaterialTextureNodesModule::StartupModule

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodes.cpp, строка 8 · function

```
void FBlueprintMaterialTextureNodesModule::StartupModule()
```

AST · строки 8–12

```
9 Пустое тело функции.
```

<a id="sym-164410"></a>

## FBlueprintMaterialTextureNodesModule::ShutdownModule

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodes.cpp, строка 14 · function

```
void FBlueprintMaterialTextureNodesModule::ShutdownModule()
```

AST · строки 14–19

```
15 Пустое тело функции.
```

<a id="sym-164411"></a>

## UBlueprintMaterialTextureNodesBPLibrary::UBlueprintMaterialTextureNodesBPLibrary

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 30 · function

```
UBlueprintMaterialTextureNodesBPLibrary::UBlueprintMaterialTextureNodesBPLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–34

```
31 Инициализирует — : Super(ObjectInitializer)
32 Пустое тело функции.
```

<a id="sym-164412"></a>

## UBlueprintMaterialTextureNodesBPLibrary::Texture2D_SampleUV_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 36 · function

```
FLinearColor UBlueprintMaterialTextureNodesBPLibrary::Texture2D_SampleUV_EditorOnly(UTexture2D * Texture,FVector2D UV)
```

AST · строки 36–103

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (Texture != nullptr)
41     Объявляет — int NumMips = Texture->GetNumMips();
42     Объявляет — int Mip = 0;
43     Объявляет — FTexture2DMipMap* CurMip = &Texture->GetPlatformData()->Mips[Mip];
44     Объявляет — FByteBulkData* ImageData = &CurMip->BulkData;
46     Объявляет — int32 MipWidth = CurMip->SizeX;
47     Объявляет — int32 MipHeight = CurMip->SizeY;
48     Объявляет — int32 X = FMath::Clamp(int(UV.X * MipWidth), 0, MipWidth - 1);
49     Объявляет — int32 Y = FMath::Clamp(int(UV.Y * MipHeight), 0, MipHeight - 1);
52     Если ( (ImageData->IsBulkDataLoaded() && ImageData->GetBulkDataSize() > 0) && (Texture->GetPixelFormat() == PF_B8G8R8A8 || Texture->GetPixelFormat() == PF_FloatRGBA) )
54       Объявляет — int32 texelindex = FMath::Min(MipWidth * MipHeight, Y * MipWidth + X);
56       Если (Texture->GetPixelFormat() == PF_B8G8R8A8)
58         Объявляет — FColor* MipData = static_cast<FColor*>(ImageData->Lock(LOCK_READ_ONLY));
59         Объявляет — FColor Texel = MipData[texelindex];
60         Вызывает ImageData->Unlock()
62         Если (Texture->SRGB)
63           Возвращает Texel
64         Иначе
66           Возвращает FLinearColor(float(Texel.R), float(Texel.G), float(Texel.B), float(Texel.A)) / 255.0f
69       Иначе
69         Если (Texture->GetPixelFormat() == PF_FloatRGBA)
71           Объявляет — FFloat16Color* MipData = static_cast<FFloat16Color*>(ImageData->Lock(LOCK_READ_ONLY));
72           Объявляет — FFloat16Color Texel = MipData[texelindex];
74           Вызывает ImageData->Unlock()
75           Возвращает FLinearColor(float(Texel.R), float(Texel.G), float(Texel.B), float(Texel.A))
79     Иначе
79       Если ( Texture->Source.IsValid() )
81         Объявляет — FTextureSource& TextureSource = Texture->Source;
84         Объявляет — TArray64<uint8> SourceData;
85         Вызывает verify( Texture->Source.GetMipData(SourceData, Mip) )
86         Объявляет — ETextureSourceFormat SourceFormat = TextureSource.GetFormat();
87         Объявляет — int32 Index = ((Y * MipWidth) + X) * TextureSource.GetBytesPerPixel();
88         Объявляет — const uint8* PixelPtr = SourceData.GetData() + Index;
90         Объявляет — ERawImageFormat::Type RawFormat = FImageCoreUtils::ConvertToRawImageFormat(SourceFormat);
91         Объявляет — FLinearColor Color = ERawImageFormat::GetOnePixelLinear(PixelPtr,RawFormat,Texture->SRGB);
92         Возвращает Color
96   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("Texture2D_SampleUV_InvalidTexture", "Texture2D_SampleUV_EditorOnly: Texture2D must be non-null."))
98   Ветка препроцессора — #else
99     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("Texture2D_SampleUV_CannotBeSampledAtRuntime", "Texture2D_SampleUV: Can't sample Texture2D at run time."))
102 Возвращает FLinearColor(0, 0, 0, 0)
```

<a id="sym-164413"></a>

## UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleRectangle_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 107 · function

```
TArray<FLinearColor> UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleRectangle_EditorOnly(UTextureRenderTarget2D * InRenderTarget,FLinearColor InRect)
```

AST · строки 107–167

```
109 Ветка препроцессора — #if WITH_EDITOR
111   Если (!InRenderTarget)
113     Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTargetSampleUV_InvalidRenderTarget", "RenderTargetSampleUVEditoOnly: Render Target must be non-null."))
114     Возвращает { FLinearColor(0,0,0,0) }
116   Иначе
116     Если (!InRenderTarget->GetResource())
118       Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTargetSampleUV_ReleasedRenderTarget", "RenderTargetSampleUVEditoOnly: Render Target has been released."))
119       Возвращает { FLinearColor(0,0,0,0) }
121     Иначе
123       Объявляет — ETextureRenderTargetFormat format = (InRenderTarget->RenderTargetFormat);
125       Если ((format == (RTF_RGBA16f)) || (format == (RTF_RGBA32f)) || (format == (RTF_RGBA8)))
128         Объявляет — FTextureRenderTargetResource* RTResource = InRenderTarget->GameThread_GetRenderTargetResource();
130         Записывает в InRect.R значение FMath::Clamp(int(InRect.R), 0, InRenderTarget->SizeX - 1)
131         Записывает в InRect.G значение FMath::Clamp(int(InRect.G), 0, InRenderTarget->SizeY - 1)
132         Записывает в InRect.B значение FMath::Clamp(int(InRect.B), int(InRect.R + 1), InRenderTarget->SizeX)
133         Записывает в InRect.A значение FMath::Clamp(int(InRect.A), int(InRect.G + 1), InRenderTarget->SizeY)
134         Объявляет — FIntRect Rect = FIntRect(InRect.R, InRect.G, InRect.B, InRect.A);
136         Объявляет — FReadSurfaceDataFlags ReadPixelFlags(RCM_MinMax);
138         Объявляет — TArray<FColor> OutLDR;
139         Объявляет — TArray<FLinearColor> OutHDR;
141         Объявляет — TArray<FLinearColor> OutVals;
143         Объявляет — bool ishdr = ((format == (RTF_R16f)) || (format == (RTF_RG16f)) || (format == (RTF_RGBA16f)) || (format == (RTF_R32f)) || (format == (RTF_RG32f)) || (format == (RTF_RGBA32f)));
145         Если (!ishdr)
147           Вызывает RTResource->ReadPixels(OutLDR, ReadPixelFlags, Rect)
148           Перебор — for (auto i : OutLDR)
150             Вызывает OutVals.Add(FLinearColor(float(i.R), float(i.G), float(i.B), float(i.A)) / 255.0f)
153         Иначе
155           Вызывает RTResource->ReadLinearColorPixels(OutHDR, ReadPixelFlags, Rect)
156           Возвращает OutHDR
159         Возвращает OutVals
162   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTarget_SampleRectangle_InvalidTexture", "RenderTarget_SampleRectangle_EditorOnly: Currently only 4 channel formats are supported: RTF_RGBA8, RTF_RGBA16f, and RTF_RGBA32f."))
163   Ветка препроцессора — #else
164     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("RenderTarget_SampleRectangle_CannotBeSampledAtRuntime", "RenderTarget_SampleRectangle: Can't sample Render Target at run time."))
166 Возвращает { FLinearColor(0,0,0,0) }
```

<a id="sym-164414"></a>

## UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleUV_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 169 · function

```
FLinearColor UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleUV_EditorOnly(UTextureRenderTarget2D * InRenderTarget,FVector2D UV)
```

AST · строки 169–227

```
171 Ветка препроцессора — #if WITH_EDITOR
173   Если (!InRenderTarget)
175     Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTargetSampleUV_InvalidRenderTarget", "RenderTargetSampleUVEditoOnly: Render Target must be non-null."))
176     Возвращает FLinearColor(0, 0, 0, 0)
178   Иначе
178     Если (!InRenderTarget->GetResource())
180       Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTargetSampleUV_ReleasedRenderTarget", "RenderTargetSampleUVEditoOnly: Render Target has been released."))
181       Возвращает FLinearColor(0, 0, 0, 0)
183     Иначе
185       Объявляет — ETextureRenderTargetFormat format = (InRenderTarget->RenderTargetFormat);
187       Если ((format == (RTF_RGBA16f)) || (format == (RTF_RGBA32f)) || (format == (RTF_RGBA8)))
189         Объявляет — FTextureRenderTargetResource* RTResource = InRenderTarget->GameThread_GetRenderTargetResource();
191         Обновляет UV.X операцией *= с InRenderTarget->SizeX
192         Обновляет UV.Y операцией *= с InRenderTarget->SizeY
193         Записывает в UV.X значение FMath::Clamp(UV.X, 0.0f, float(InRenderTarget->SizeX) - 1)
194         Записывает в UV.Y значение FMath::Clamp(UV.Y, 0.0f, float(InRenderTarget->SizeY) - 1)
196         Объявляет — FIntRect Rect = FIntRect(UV.X, UV.Y, UV.X + 1, UV.Y + 1);
197         Объявляет — FReadSurfaceDataFlags ReadPixelFlags(RCM_MinMax);
199         Объявляет — TArray<FColor> OutLDR;
200         Объявляет — TArray<FLinearColor> OutHDR;
201         Объявляет — TArray<FLinearColor> OutVals;
203         Объявляет — bool ishdr = ((format == (RTF_R16f)) || (format == (RTF_RG16f)) || (format == (RTF_RGBA16f)) || (format == (RTF_R32f)) || (format == (RTF_RG32f)) || (format == (RTF_RGBA32f)));
205         Если (!ishdr)
207           Вызывает RTResource->ReadPixels(OutLDR, ReadPixelFlags, Rect)
208           Перебор — for (auto i : OutLDR)
210             Вызывает OutVals.Add(FLinearColor(float(i.R), float(i.G), float(i.B), float(i.A)) / 255.0f)
213         Иначе
215           Вызывает RTResource->ReadLinearColorPixels(OutHDR, ReadPixelFlags, Rect)
216           Возвращает OutHDR[0]
219         Возвращает OutVals[0]
221       Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTarget_SampleUV_InvalidTexture", "RenderTarget_SampleUV_EditorOnly: Currently only 4 channel formats are supported: RTF_RGBA8, RTF_RGBA16f, and RTF_RGBA32f."))
223   Ветка препроцессора — #else
224     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("RenderTarget_SampleUV_CannotBeSampledAtRuntime", "RenderTarget_SampleUV: Can't sample Render Target at run time."))
226 Возвращает FLinearColor(0, 0, 0, 0)
```

<a id="sym-164415"></a>

## UBlueprintMaterialTextureNodesBPLibrary::CreateMIC_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 229 · function

```
UMaterialInstanceConstant * UBlueprintMaterialTextureNodesBPLibrary::CreateMIC_EditorOnly(UMaterialInterface * Material,FString InName)
```

AST · строки 229–271

```
231 Ветка препроцессора — #if WITH_EDITOR
232   Объявляет — TArray<UObject*> ObjectsToSync;
234   Если (Material != nullptr)
237     Объявляет — FString Name;
238     Объявляет — FString PackageName;
239     Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
242     Если (!InName.StartsWith(TEXT("/")))
244       Объявляет — FString AssetName = Material->GetOutermost()->GetName();
245       Объявляет — const FString SanitizedBasePackageName = UPackageTools::SanitizePackageName(AssetName);
246       Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(SanitizedBasePackageName) + TEXT("/");
247       Вызывает AssetTools.CreateUniqueAssetName(PackagePath, InName, PackageName, Name)
249     Иначе
251       Вызывает AssetTools.CreateUniqueAssetName(InName, TEXT(""), PackageName, Name)
254     Объявляет — UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
255     Записывает в Factory->InitialParent значение Material
257     Объявляет — UObject* NewAsset = AssetTools.CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialInstanceConstant::StaticClass(), Factory);
259     Вызывает ObjectsToSync.Add(NewAsset)
260     Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
262     Объявляет — UMaterialInstanceConstant* MIC = Cast<UMaterialInstanceConstant>(NewAsset);
264     Возвращает MIC
266   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("CreateMIC_InvalidMaterial", "CreateMIC_EditorOnly: Material must be non-null."))
267   Ветка препроцессора — #else
268     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("CreateMIC_CannotBeCreatedAtRuntime", "CreateMIC: Can't create MIC at run time."))
270 Возвращает nullptr
```

<a id="sym-164416"></a>

## UBlueprintMaterialTextureNodesBPLibrary::UpdateMIC

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 274 · function

```
void UBlueprintMaterialTextureNodesBPLibrary::UpdateMIC(UMaterialInstanceConstant * MIC)
```

AST · строки 274–281

```
276 Ветка препроцессора — #if WITH_EDITOR
277   Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::Default, GMaxRHIShaderPlatform);
278   Вызывает UpdateContext.AddMaterialInstance(MIC)
279   Вызывает MIC->MarkPackageDirty()
```

<a id="sym-164417"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICScalarParam_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 284 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICScalarParam_EditorOnly(UMaterialInstanceConstant * Material,FString ParamName,float Value)
```

AST · строки 284–301

```
286 Ветка препроцессора — #if WITH_EDITOR
287   Объявляет — FName Name = FName(*ParamName);
289   Если (Material != nullptr)
291     Вызывает Material->SetScalarParameterValueEditorOnly(Name, Value)
292     Вызывает UpdateMIC(Material)
294     Возвращает 1
296   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICScalarParam_InvalidMIC", "SetMICScalarParam_EditorOnly: MIC must be non-null."))
297   Ветка препроцессора — #else
298     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICScalarParam_CannotBeModifiedAtRuntime", "SetMICScalarParam: Can't modify MIC at run time."))
300 Возвращает 0
```

<a id="sym-164418"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICVectorParam_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 303 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICVectorParam_EditorOnly(UMaterialInstanceConstant * Material,FString ParamName,FLinearColor Value)
```

AST · строки 303–320

```
305 Ветка препроцессора — #if WITH_EDITOR
306   Объявляет — FName Name = FName(*ParamName);
308   Если (Material != nullptr)
310     Вызывает Material->SetVectorParameterValueEditorOnly(Name, Value)
311     Вызывает UpdateMIC(Material)
313     Возвращает 1
315   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICVectorParam_InvalidMIC", "SetMICVectorParam_EditorOnly: MIC must be non-null."))
316   Ветка препроцессора — #else
317     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICVectorParam_CannotBeModifiedAtRuntime", "SetMICVectorParam: Can't modify MIC at run time."))
319 Возвращает 0
```

<a id="sym-164419"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICTextureParam_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 322 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICTextureParam_EditorOnly(UMaterialInstanceConstant * Material,FString ParamName,UTexture2D * Texture)
```

AST · строки 322–339

```
324 Ветка препроцессора — #if WITH_EDITOR
325   Объявляет — FName Name = FName(*ParamName);
327   Если (Material != nullptr)
329     Вызывает Material->SetTextureParameterValueEditorOnly(Name, Texture)
330     Вызывает UpdateMIC(Material)
332     Возвращает 1
334   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICTextureParam_InvalidMIC", "SetMICTextureParam_EditorOnly: MIC must be non-null."))
335   Ветка препроцессора — #else
336     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICTextureParam_CannotBeModifiedAtRuntime", "SetMICTextureParam: Can't modify MIC at run time."))
338 Возвращает 0
```

<a id="sym-164420"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICShadingModel_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 341 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICShadingModel_EditorOnly(UMaterialInstanceConstant * Material,TEnumAsByte<enum EMaterialShadingModel> ShadingModel)
```

AST · строки 341–358

```
343 Ветка препроцессора — #if WITH_EDITOR
344   Если (Material != nullptr)
346     Записывает в Material->BasePropertyOverrides.bOverride_ShadingModel значение true
347     Записывает в Material->BasePropertyOverrides.ShadingModel значение ShadingModel
349     Вызывает UpdateMIC(Material)
351     Возвращает 1
353   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICShadingModel_InvalidMIC", "SetMICShadingModel_EditorOnly: MIC must be non-null."))
354   Ветка препроцессора — #else
355     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICShadingModel_CannotBeModifiedAtRuntime", "SetMICShadingModel: Can't modify MIC at run time."))
357 Возвращает 0
```

<a id="sym-164421"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICBlendMode_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 360 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICBlendMode_EditorOnly(UMaterialInstanceConstant * Material,TEnumAsByte<enum EBlendMode> BlendMode)
```

AST · строки 360–376

```
362 Ветка препроцессора — #if WITH_EDITOR
363   Если (Material != nullptr)
365     Записывает в Material->BasePropertyOverrides.bOverride_BlendMode значение true
366     Записывает в Material->BasePropertyOverrides.BlendMode значение BlendMode
367     Вызывает UpdateMIC(Material)
369     Возвращает 1
371   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICBlendMode_InvalidMIC", "SetMICBlendMode_EditorOnly: MIC must be non-null."))
372   Ветка препроцессора — #else
373     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICBlendMode_CannotBeModifiedAtRuntime", "SetMICBlendMode: Can't modify MIC at run time."))
375 Возвращает 0
```

<a id="sym-164422"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICTwoSided_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 378 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICTwoSided_EditorOnly(UMaterialInstanceConstant * Material,bool TwoSided)
```

AST · строки 378–394

```
380 Ветка препроцессора — #if WITH_EDITOR
381   Если (Material != nullptr)
383     Записывает в Material->BasePropertyOverrides.bOverride_TwoSided значение true
384     Записывает в Material->BasePropertyOverrides.TwoSided значение TwoSided
385     Вызывает UpdateMIC(Material)
387     Возвращает 1
389   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICTwoSided_InvalidMIC", "SetMICTwoSided_EditorOnly: MIC must be non-null."))
390   Ветка препроцессора — #else
391     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICTwoSided_CannotBeModifiedAtRuntime", "SetMICTwoSided: Can't modify MIC at run time."))
393 Возвращает 0
```

<a id="sym-164423"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICIsThinSurface_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 396 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICIsThinSurface_EditorOnly(UMaterialInstanceConstant * Material,bool bIsThinSurface)
```

AST · строки 396–412

```
398 Ветка препроцессора — #if WITH_EDITOR
399   Если (Material != nullptr)
401     Записывает в Material->BasePropertyOverrides.bOverride_bIsThinSurface значение true
402     Записывает в Material->BasePropertyOverrides.bIsThinSurface значение bIsThinSurface
403     Вызывает UpdateMIC(Material)
405     Возвращает 1
407   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICIsThinSurface_InvalidMIC", "SetMICIsThinSurface_EditorOnly: MIC must be non-null."))
408   Ветка препроцессора — #else
409     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICIsThinSurface_CannotBeModifiedAtRuntime", "SetMICIsThinSurface: Can't modify MIC at run time."))
411 Возвращает 0
```

<a id="sym-164424"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICDitheredLODTransition_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Private/BlueprintMaterialTextureNodesBPLibrary.cpp, строка 414 · function

```
bool UBlueprintMaterialTextureNodesBPLibrary::SetMICDitheredLODTransition_EditorOnly(UMaterialInstanceConstant * Material,bool DitheredLODTransition)
```

AST · строки 414–430

```
416 Ветка препроцессора — #if WITH_EDITOR
417   Если (Material != nullptr)
419     Записывает в Material->BasePropertyOverrides.bOverride_DitheredLODTransition значение true
420     Записывает в Material->BasePropertyOverrides.DitheredLODTransition значение DitheredLODTransition
421     Вызывает UpdateMIC(Material)
423     Возвращает 1
425   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetMICDitheredLODTransition_InvalidMIC", "SetMICDitheredLODTransition_EditorOnly: MIC must be non-null."))
426   Ветка препроцессора — #else
427     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("SetMICDitheredLODTransition_CannotBeModifiedAtRuntime", "SetMICDitherTransition: Can't modify MIC at run time."))
429 Возвращает 0
```

<a id="sym-164425"></a>

## FBlueprintMaterialTextureNodesModule::StartupModule

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodes.h, строка 12 · prototype

```
void FBlueprintMaterialTextureNodesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164409)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-164426"></a>

## FBlueprintMaterialTextureNodesModule::ShutdownModule

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodes.h, строка 13 · prototype

```
void FBlueprintMaterialTextureNodesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164410)

<a id="sym-164427"></a>

## UBlueprintMaterialTextureNodesBPLibrary::Texture2D_SampleUV_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 43 · prototype

```
UE_API FLinearColor UBlueprintMaterialTextureNodesBPLibrary::Texture2D_SampleUV_EditorOnly(UTexture2D * Texture,FVector2D UV)
```

[Разбор связанной реализации](symbols-0165.md#sym-164412)

Комментарий исходника

```
Samples a texel from a Texture 2D with VectorDisplacement Compression
```

<a id="sym-164428"></a>

## UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleRectangle_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 50 · prototype

```
UE_API TArray<FLinearColor> UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleRectangle_EditorOnly(UTextureRenderTarget2D * InRenderTarget,FLinearColor InRect)
```

[Разбор связанной реализации](symbols-0165.md#sym-164413)

Комментарий исходника

```
Samples an array of values from a Texture Render Target 2D. Currently only 4 channel formats are supported.
Only works in the editor
```

<a id="sym-164429"></a>

## UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleUV_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 57 · prototype

```
UE_API FLinearColor UBlueprintMaterialTextureNodesBPLibrary::RenderTarget_SampleUV_EditorOnly(UTextureRenderTarget2D * InRenderTarget,FVector2D UV)
```

[Разбор связанной реализации](symbols-0165.md#sym-164414)

Комментарий исходника

```
Samples a value from a Texture Render Target 2D. Currently only 4 channel formats are supported.
Only works in the editor
```

<a id="sym-164430"></a>

## UBlueprintMaterialTextureNodesBPLibrary::CreateMIC_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 65 · prototype

```
UE_API UMaterialInstanceConstant * UBlueprintMaterialTextureNodesBPLibrary::CreateMIC_EditorOnly(UMaterialInterface * Material,FString Name="MIC_")
```

[Разбор связанной реализации](symbols-0165.md#sym-164415)

Комментарий исходника

```
Creates a new Material Instance Constant asset
Only works in the editor
```

<a id="sym-164431"></a>

## UBlueprintMaterialTextureNodesBPLibrary::UpdateMIC

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 68 · prototype

```
UE_API void UBlueprintMaterialTextureNodesBPLibrary::UpdateMIC(UMaterialInstanceConstant * MIC)
```

[Разбор связанной реализации](symbols-0165.md#sym-164416)

<a id="sym-164432"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICScalarParam_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 75 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICScalarParam_EditorOnly(UMaterialInstanceConstant * Material,FString ParamName="test",float Value=0.0f)
```

[Разбор связанной реализации](symbols-0165.md#sym-164417)

Комментарий исходника

```
Sets a Scalar Parameter value in a Material Instance Constant
Only works in the editor
```

<a id="sym-164433"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICVectorParam_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 82 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICVectorParam_EditorOnly(UMaterialInstanceConstant * Material,FString ParamName,FLinearColor Value=FLinearColor (0,0,0,0))
```

[Разбор связанной реализации](symbols-0165.md#sym-164418)

Комментарий исходника

```
Sets a Vector Parameter value in a Material Instance Constant
Only works in the editor
```

<a id="sym-164434"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICTextureParam_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 89 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICTextureParam_EditorOnly(UMaterialInstanceConstant * Material,FString ParamName,UTexture2D * Texture=nullptr)
```

[Разбор связанной реализации](symbols-0165.md#sym-164419)

Комментарий исходника

```
Sets a Texture Parameter value in a Material Instance Constant
Only works in the editor
```

<a id="sym-164435"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICShadingModel_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 96 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICShadingModel_EditorOnly(UMaterialInstanceConstant * Material,TEnumAsByte<EMaterialShadingModel> ShadingModel=MSM_DefaultLit)
```

[Разбор связанной реализации](symbols-0165.md#sym-164420)

Комментарий исходника

```
Overrides the Shading Model of a Material Instance Constant
Only works in the editor
```

<a id="sym-164436"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICBlendMode_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 103 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICBlendMode_EditorOnly(UMaterialInstanceConstant * Material,TEnumAsByte<EBlendMode> BlendMode=BLEND_Opaque)
```

[Разбор связанной реализации](symbols-0165.md#sym-164421)

Комментарий исходника

```
Overrides the Blend Mode of a Material Instance Constant
Only works in the editor
```

<a id="sym-164437"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICTwoSided_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 110 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICTwoSided_EditorOnly(UMaterialInstanceConstant * Material,bool TwoSided=false)
```

[Разбор связанной реализации](symbols-0165.md#sym-164422)

Комментарий исходника

```
Overrides the Two Sided setting of a Material Instance Constant
Only works in the editor
```

<a id="sym-164438"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICIsThinSurface_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 117 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICIsThinSurface_EditorOnly(UMaterialInstanceConstant * Material,bool bIsThinSurface=false)
```

[Разбор связанной реализации](symbols-0165.md#sym-164423)

Комментарий исходника

```
Overrides the IsThinSurface setting of a Material Instance Constant
Only works in the editor
```

<a id="sym-164439"></a>

## UBlueprintMaterialTextureNodesBPLibrary::SetMICDitheredLODTransition_EditorOnly

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/Public/BlueprintMaterialTextureNodesBPLibrary.h, строка 124 · prototype

```
UE_API bool UBlueprintMaterialTextureNodesBPLibrary::SetMICDitheredLODTransition_EditorOnly(UMaterialInstanceConstant * Material,bool DitheredLODTransition=false)
```

[Разбор связанной реализации](symbols-0165.md#sym-164424)

Комментарий исходника

```
Overrides the Blend Mode of a Material Instance Constant
Only works in the editor
```

<a id="sym-164440"></a>

## GetReviewCommentsForFile

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 24 · function

```
const TArray<FReviewComment> * GetReviewCommentsForFile(const FString & FilePath)
```

AST · строки 24–32

```
26 Объявляет — const TWeakPtr<SSourceControlReview> ReviewWeak = FChangelistReviewModule::Get().GetActiveReview();
27 Если (const TSharedPtr<SSourceControlReview> Review = ReviewWeak.Pin())
29   Возвращает Review->GetReviewCommentsForFile(FilePath)
31 Возвращает nullptr
```

<a id="sym-164441"></a>

## PostReviewComment

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 34 · function

```
void PostReviewComment(FReviewComment & Comment)
```

AST · строки 34–41

```
36 Объявляет — const TWeakPtr<SSourceControlReview> ReviewWeak = FChangelistReviewModule::Get().GetActiveReview();
37 Если (const TSharedPtr<SSourceControlReview> Review = ReviewWeak.Pin())
39   Вызывает Review->PostComment(Comment)
```

<a id="sym-164442"></a>

## EditReviewComment

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 43 · function

```
void EditReviewComment(FReviewComment & Comment)
```

AST · строки 43–50

```
45 Объявляет — const TWeakPtr<SSourceControlReview> ReviewWeak = FChangelistReviewModule::Get().GetActiveReview();
46 Если (const TSharedPtr<SSourceControlReview> Review = ReviewWeak.Pin())
48   Вызывает Review->EditComment(Comment)
```

<a id="sym-164443"></a>

## GetReviewerUsername

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 52 · function

```
FString GetReviewerUsername()
```

AST · строки 52–60

```
54 Объявляет — const TWeakPtr<SSourceControlReview> ReviewWeak = FChangelistReviewModule::Get().GetActiveReview();
55 Если (const TSharedPtr<SSourceControlReview> Review = ReviewWeak.Pin())
57   Возвращает Review->GetReviewerUsername()
59 Возвращает {}
```

<a id="sym-164444"></a>

## IsFileInReview

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 62 · function

```
bool IsFileInReview(const FString & File)
```

AST · строки 62–70

```
64 Объявляет — const TWeakPtr<SSourceControlReview> ReviewWeak = FChangelistReviewModule::Get().GetActiveReview();
65 Если (const TSharedPtr<SSourceControlReview> Review = ReviewWeak.Pin())
67   Возвращает Review->IsFileInReview(File)
69 Возвращает false
```

<a id="sym-164445"></a>

## FChangelistReviewModule::StartupModule

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 72 · function

```
void FChangelistReviewModule::StartupModule()
```

AST · строки 72–103

```
74 Объявляет — UToolMenu* SourceControlMenu = UToolMenus::Get()->ExtendMenu("StatusBar.ToolBar.SourceControl");
75 Объявляет — FToolMenuSection& Section = SourceControlMenu->AddSection("SourceControlActions", LOCTEXT("SourceControlMenuHeadingActions", "Actions"));
77 Объявляет — const FSlateIcon SourceControlIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.ChangelistsTab");
78 Вызывает Section.AddMenuEntry( FName(TEXT("Review Changelists")), LOCTEXT("ReviewChangelist_Label", "Review Changelists"), LOCTEXT("ReviewChangelist_Tooltip", "Opens a dialog to review shelved and submitted changelists"), SourceControlIcon, FUIAction( FExecuteAction::CreateRaw(this, &FChangelistReviewModule::ShowReviewTab), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateRaw(this, &FChangelistReviewModule::CanShowReviewTab) ) )
92 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(SourceControlReviewTabName, FOnSpawnTab::CreateRaw(this, &FChangelistReviewModule::CreateReviewTab)) .SetDisplayName(LOCTEXT("ChangelistsTabTitle", "Review Changelist")) .SetTooltipText(LOCTEXT("ChangelistsTabTooltip", "Opens a dialog to review shelved and submitted changelists.")) .SetIcon(SourceControlIcon) .SetMenuType(ETabSpawnerMenuType::Hidden)
98 Записывает в UE::DiffControl::GGetReviewCommentsForFile значение GetReviewCommentsForFile
99 Записывает в UE::DiffControl::GPostReviewComment значение PostReviewComment
100 Записывает в UE::DiffControl::GEditReviewComment значение EditReviewComment
101 Записывает в UE::DiffControl::GGetReviewerUsername значение GetReviewerUsername
102 Записывает в UE::DiffControl::GIsFileInReview значение IsFileInReview
```

<a id="sym-164446"></a>

## FChangelistReviewModule::ShutdownModule

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 105 · function

```
void FChangelistReviewModule::ShutdownModule()
```

AST · строки 105–112

```
107 Записывает в UE::DiffControl::GGetReviewCommentsForFile значение nullptr
108 Записывает в UE::DiffControl::GPostReviewComment значение nullptr
109 Записывает в UE::DiffControl::GEditReviewComment значение nullptr
110 Записывает в UE::DiffControl::GGetReviewerUsername значение nullptr
111 Записывает в UE::DiffControl::GIsFileInReview значение nullptr
```

<a id="sym-164447"></a>

## FChangelistReviewModule::CreateReviewTab

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 114 · function

```
TSharedRef<SDockTab> FChangelistReviewModule::CreateReviewTab(const FSpawnTabArgs & Args)
```

AST · строки 114–121

```
116 Возвращает SAssignNew(ReviewTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateReviewUI().ToSharedRef() ]
```

<a id="sym-164448"></a>

## FChangelistReviewModule::CreateReviewUI

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 123 · function

```
TSharedPtr<SWidget> FChangelistReviewModule::CreateReviewUI()
```

AST · строки 123–132

```
125 Объявляет — TSharedPtr<SSourceControlReview> ReturnWidget;
126 Если (IsInGameThread())
128   Записывает в ReturnWidget значение SNew(SSourceControlReview)
129   Записывает в ReviewWidget значение ReturnWidget
131 Возвращает ReturnWidget
```

<a id="sym-164449"></a>

## FChangelistReviewModule::ShowReviewTab

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 134 · function

```
void FChangelistReviewModule::ShowReviewTab()
```

AST · строки 134–137

```
136 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(SourceControlReviewTabName))
```

<a id="sym-164450"></a>

## FChangelistReviewModule::CanShowReviewTab

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 139 · function

```
bool FChangelistReviewModule::CanShowReviewTab() const
```

AST · строки 139–150

```
141 Объявляет — const ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
142 Если (SourceControlModule.IsEnabled())
144   Объявляет — const ISourceControlProvider& Provider = SourceControlModule.GetProvider();
147   Возвращает Provider.IsAvailable() && Provider.GetName().ToString() == TEXT("Perforce")
149 Возвращает false
```

<a id="sym-164451"></a>

## FChangelistReviewModule::GetActiveReview

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 152 · function

```
TWeakPtr<SSourceControlReview> FChangelistReviewModule::GetActiveReview()
```

AST · строки 152–155

```
154 Возвращает ReviewWidget
```

<a id="sym-164452"></a>

## FChangelistReviewModule::OpenChangelistReview

Plugins/Editor/ChangelistReview/Source/Private/ChangelistReviewModule.cpp, строка 157 · function

```
bool FChangelistReviewModule::OpenChangelistReview(const FString & Changelist)
```

AST · строки 157–183

```
159 Объявляет — TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(FTabId(SourceControlReviewTabName));
160 Если (!DockTab)
162   Возвращает false
165 Объявляет — TSharedPtr<SWidget> ReviewWidgetFromTab = DockTab->GetContent();
166 Если (!ReviewWidgetFromTab)
168   Возвращает false
171 Объявляет — TSharedPtr<SSourceControlReview> ReviewTool = StaticCastSharedPtr<SSourceControlReview>(ReviewWidgetFromTab);
172 Если (!ReviewTool)
174   Возвращает false
177 Если (ReviewTool->OpenChangelist(Changelist))
179   Вызывает DockTab->DrawAttention()
180   Возвращает true
182 Возвращает false
```

<a id="sym-164453"></a>

## ParseReviewCommentMetadata

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 45 · function

```
TMap<FString,FString> ParseReviewCommentMetadata(const FString & Comment,const FString & MetadataKey=Keywords::MetadataTag)
```

AST · строки 45–73

```
47 Объявляет — TMap<FString, FString> Result;
48 Объявляет — FString Body, Metadata;
49 Если (!Comment.Split(MetadataKey, &Body, &Metadata))
51   Возвращает {{Keywords::MetadataBody, Comment.TrimEnd()}}
54 Вызывает Result.Add(Keywords::MetadataBody, Body.TrimEnd())
56 Объявляет — TArray<FString> MetaDataLines;
57 Вызывает Metadata.ParseIntoArrayLines(MetaDataLines)
58 Перебор — for (const FString& Line : MetaDataLines)
60   Объявляет — const int32 KeyEnd = Line.Find(TEXT("="), ESearchCase::CaseSensitive, ESearchDir::FromStart);
61   Если (KeyEnd == INDEX_NONE)
63     Переходит к следующей итерации — continue;
65   Объявляет — FString Key = Line.Left(KeyEnd);
67   Объявляет — const int32 ValBegin = KeyEnd + 1;
68   Объявляет — const int32 ValLen = Line.Len() - ValBegin;
69   Объявляет — const FString Val = Line.Mid(ValBegin, ValLen);
70   Вызывает Result.Add(Key, Val)
72 Возвращает Result
```

<a id="sym-164454"></a>

## ParseReviewCommentMetadata

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 75 · function

```
TMap<FString,FString> ParseReviewCommentMetadata(const FReviewComment & Comment,const FString & MetadataKey=Keywords::MetadataTag)
```

AST · строки 75–78

```
77 Возвращает ParseReviewCommentMetadata(Comment.Body.Get({}), MetadataKey)
```

<a id="sym-164455"></a>

## SetReviewCommentMetadata

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 80 · function

```
void SetReviewCommentMetadata(FReviewComment & Comment,TMap<FString,FString> Metadata,const FString & MetadataKey=Keywords::MetadataTag)
```

AST · строки 80–104

```
82 Объявляет — FString CommentText;
83 Если (FString* Body = Metadata.Find(Keywords::MetadataBody))
85   Записывает в CommentText значение *Body
86   Вызывает Metadata.Remove(Keywords::MetadataBody)
89 Если (Metadata.IsEmpty())
91   Записывает в Comment.Body значение CommentText
92   Завершает вызов без значения
95 Обновляет CommentText операцией += с TEXT("\n\n")+MetadataKey+TEXT("\n")
96 Перебор — for (auto&[Key,Value] : Metadata)
98   Если (Key != Keywords::MetadataBody)
100     Обновляет CommentText операцией += с FString::Format(TEXT("{0}={1}\n"), {Key, Value})
103 Записывает в Comment.Body значение CommentText
```

<a id="sym-164456"></a>

## DeserializeSetString

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 107 · function

```
TSet<FString> DeserializeSetString(const FString & SetString)
```

AST · строки 107–117

```
109 Объявляет — TSet<FString> Result;
110 Объявляет — TArray<FString> LikesArray;
111 Вызывает SetString.ParseIntoArray(LikesArray, TEXT(","))
112 Перебор — for (const FString& Like : LikesArray)
114   Вызывает Result.Add(Like)
116 Возвращает Result
```

<a id="sym-164457"></a>

## SerializeSetString

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 120 · function

```
FString SerializeSetString(const TSet<FString> & Set)
```

AST · строки 120–134

```
122 Объявляет — FString Result;
123 Объявляет — int32 Index = 0;
124 Перебор — for (const FString& Item : Set)
126   Обновляет Result операцией += с Item
127   Если (Index != Set.Num() - 1)
129     Обновляет Result операцией += с TEXT(",")
131   Операция — ++Index
133 Возвращает Result
```

<a id="sym-164458"></a>

## FSwarmCommentsAPI::FSwarmCommentsAPI

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 136 · function

```
FSwarmCommentsAPI::FSwarmCommentsAPI(const FString & AuthTicket,const FString & SwarmURL)
```

AST · строки 136–140

```
137 Инициализирует — : AuthTicket(AuthTicket) , SwarmURL(SwarmURL)
139 Пустое тело функции.
```

<a id="sym-164459"></a>

## FSwarmCommentsAPI::FSwarmCommentsAPI

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 142 · function

```
FSwarmCommentsAPI::FSwarmCommentsAPI(const FAuthTicket & AuthTicket,const FString & SwarmURL)
```

AST · строки 142–145

```
143 Инициализирует — : AuthTicket(AuthTicket) , SwarmURL(SwarmURL)
145 Пустое тело функции.
```

<a id="sym-164460"></a>

## FSwarmCommentsAPI::TryConnect

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 147 · function

```
TSharedPtr<FSwarmCommentsAPI> FSwarmCommentsAPI::TryConnect()
```

AST · строки 147–160

```
149 Объявляет — FAuthTicket AuthTicket = RetrieveAuthorizationTicket();
150 Если (!AuthTicket.IsValid())
152   Возвращает nullptr
154 Объявляет — FString SwarmURL = RetrieveSwarmURL(AuthTicket.Username);
155 Если (SwarmURL.IsEmpty())
157   Возвращает nullptr
159 Возвращает MakeShared<FSwarmCommentsAPI>(AuthTicket, SwarmURL)
```

<a id="sym-164461"></a>

## FSwarmCommentsAPI::GetUsername

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 162 · function

```
FString FSwarmCommentsAPI::GetUsername() const
```

AST · строки 162–165

```
164 Возвращает AuthTicket.Username
```

<a id="sym-164462"></a>

## FSwarmCommentsAPI::GetComments

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 167 · function

```
void FSwarmCommentsAPI::GetComments(const FReviewTopic & Topic,const OnGetCommentsComplete & OnComplete) const
```

AST · строки 167–288

```
169 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
170 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
171 Вызывает HttpRequest->SetHeader(TEXT("Authorization"), AuthTicket)
173 Вызывает HttpRequest->SetURL(FString::Format(TEXT("{0}?topic={1}&max={2}"), { CommentsURL(), Topic.ToString(), // filter to comments in a specific review 5000 // limit to 5k comments. This should obviously be more than enough and loads at a reasonable rate }))
179 Вызывает HttpRequest->SetVerb(Keywords::HttpGet)
181 Объявляет — TWeakPtr<const FSwarmCommentsAPI> WeakSelf = AsWeak();
183 Объявляет — auto BuildCommentArray = [WeakSelf, Topic](const TArray<TSharedPtr<FJsonValue>>& CommentsJson)->TArray<FReviewComment> { bool bUserDataCacheFound = false; TArray<FReviewComment> Comments; TMap<uint32, TSet<FString>> CommentLikes; TMap<uint32, TSet<FString>> CommentReadBy; const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin(); if (!Self) { return {}; } for (const TSharedPtr<FJsonValue>& CommentJson : CommentsJson) { FReviewComment Comment = FReviewComment::FromJson(CommentJson->AsObject()); if (FSwarmUserdataComment::IsUserdataComment(Comment)) { FSwarmUserdataComment AsUserData = Comment; if (Comment.User == Self->GetUsername()) { bUserDataCacheFound = true; Self->UserdataCache.Add(Topic, AsUserData); } for (const FString& LikedCommentID : AsUserData.GetLikedComments()) { CommentLikes.FindOrAdd(FCString::Atoi(*LikedCommentID)).Add(*Comment.User); } for (const FString& ReadCommentID : AsUserData.GetReadComments()) { CommentReadBy.FindOrAdd(FCString::Atoi(*ReadCommentID)).Add(*Comment.User); } continue; // don't include userdata comments in the comment list } TakeMetadataFromBody(Comment); Comments.Add(Comment); } if (!bUserDataCacheFound) { // every user should have a comment that stores their userdata Self->PostNewUserdataComment(Topic); } // parse Userdata for Likes and ReadBy state and update the associated comments for (FReviewComment& Comment : Comments) { if (const TSet<FString>* Likes = CommentLikes.Find(*Comment.CommentID)) { if (!Comment.Likes.IsSet() && !Likes->IsEmpty()) { Comment.Likes = TSet<FString>{}; } for (const FString& Like : *Likes) { Comment.Likes->Add(Like); } } if (const TSet<FString>* Reads = CommentReadBy.Find(*Comment.CommentID)) { if (!Comment.ReadBy.IsSet() && !Reads->IsEmpty()) { Comment.ReadBy = TSet<FString>{}; } for (const FString& ReadBy : *Reads) { Comment.ReadBy->Add(ReadBy); } } } return Comments; };
261 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([BuildCommentArray, OnComplete](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully) { if (!bConnectedSuccessfully) { OnComplete.ExecuteIfBound({}, TEXT("Connection Failed")); return; } const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> JsonObject; if (FJsonSerializer::Deserialize(JsonReader, JsonObject)) { if (JsonObject->HasField(TEXT("error"))) { OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error"))); return; } if (JsonObject->HasField(TEXT("comments"))) { OnComplete.ExecuteIfBound(BuildCommentArray(JsonObject->GetArrayField(TEXT("comments"))), {}); return; } } OnComplete.ExecuteIfBound({}, TEXT("Malformed Response")); })
287 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-164463"></a>

## FSwarmCommentsAPI::GetComments::__anon5a1ad6ba0102

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 184 · function

```
TArray<FReviewComment> FSwarmCommentsAPI::GetComments::__anon5a1ad6ba0102(const TArray<TSharedPtr<FJsonValue>>& CommentsJson)
```

Лямбда AST · строки 184–259

```
183 Захват лямбды — [WeakSelf, Topic]
185 Объявляет — bool bUserDataCacheFound = false;
186 Объявляет — TArray<FReviewComment> Comments;
188 Объявляет — TMap<uint32, TSet<FString>> CommentLikes;
189 Объявляет — TMap<uint32, TSet<FString>> CommentReadBy;
191 Объявляет — const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin();
192 Если (!Self)
194   Возвращает {}
197 Перебор — for (const TSharedPtr<FJsonValue>& CommentJson : CommentsJson)
199   Объявляет — FReviewComment Comment = FReviewComment::FromJson(CommentJson->AsObject());
200   Если (FSwarmUserdataComment::IsUserdataComment(Comment))
202     Объявляет — FSwarmUserdataComment AsUserData = Comment;
203     Если (Comment.User == Self->GetUsername())
205       Записывает в bUserDataCacheFound значение true
206       Вызывает Self->UserdataCache.Add(Topic, AsUserData)
209     Перебор — for (const FString& LikedCommentID : AsUserData.GetLikedComments())
211       Вызывает CommentLikes.FindOrAdd(FCString::Atoi(*LikedCommentID)).Add(*Comment.User)
213     Перебор — for (const FString& ReadCommentID : AsUserData.GetReadComments())
215       Вызывает CommentReadBy.FindOrAdd(FCString::Atoi(*ReadCommentID)).Add(*Comment.User)
218     Переходит к следующей итерации — continue;
221   Вызывает TakeMetadataFromBody(Comment)
222   Вызывает Comments.Add(Comment)
225 Если (!bUserDataCacheFound)
228   Вызывает Self->PostNewUserdataComment(Topic)
232 Перебор — for (FReviewComment& Comment : Comments)
234   Если (const TSet<FString>* Likes = CommentLikes.Find(*Comment.CommentID))
236     Если (!Comment.Likes.IsSet() && !Likes->IsEmpty())
238       Записывает в Comment.Likes значение TSet<FString>{}
240     Перебор — for (const FString& Like : *Likes)
242       Вызывает Comment.Likes->Add(Like)
245   Если (const TSet<FString>* Reads = CommentReadBy.Find(*Comment.CommentID))
247     Если (!Comment.ReadBy.IsSet() && !Reads->IsEmpty())
249       Записывает в Comment.ReadBy значение TSet<FString>{}
251     Перебор — for (const FString& ReadBy : *Reads)
253       Вызывает Comment.ReadBy->Add(ReadBy)
258 Возвращает Comments
```

<a id="sym-164464"></a>

## FSwarmCommentsAPI::GetComments::__anon5a1ad6ba0202

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 262 · function

```
FSwarmCommentsAPI::GetComments::__anon5a1ad6ba0202(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully)
```

Лямбда AST · строки 262–284

```
261 Захват лямбды — [BuildCommentArray, OnComplete]
263 Если (!bConnectedSuccessfully)
265   Вызывает OnComplete.ExecuteIfBound({}, TEXT("Connection Failed"))
266   Завершает вызов без значения
268 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
269 Объявляет — TSharedPtr<FJsonObject> JsonObject;
270 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
272   Если (JsonObject->HasField(TEXT("error")))
274     Вызывает OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error")))
275     Завершает вызов без значения
277   Если (JsonObject->HasField(TEXT("comments")))
279     Вызывает OnComplete.ExecuteIfBound(BuildCommentArray(JsonObject->GetArrayField(TEXT("comments"))), {})
280     Завершает вызов без значения
283 Вызывает OnComplete.ExecuteIfBound({}, TEXT("Malformed Response"))
```

<a id="sym-164465"></a>

## FSwarmCommentsAPI::PostComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 290 · function

```
void FSwarmCommentsAPI::PostComment(FReviewComment & Comment,const OnPostCommentComplete & OnComplete,bool bSilenceNotification) const
```

AST · строки 290–346

```
292 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
293 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
294 Вызывает HttpRequest->SetHeader(TEXT("Authorization"), AuthTicket)
295 Вызывает HttpRequest->SetURL(CommentsURL())
296 Вызывает HttpRequest->SetVerb(Keywords::HttpPost)
298 Записывает в Comment.User значение AuthTicket.Username
299 Объявляет — FReviewComment CleanedComment = Comment;
300 Вызывает PutMetadataInBody(CleanedComment)
301 Объявляет — const TSharedPtr<FJsonObject> JsonObject = CleanedComment.ToJsonObject();
302 Если (bSilenceNotification)
304   Вызывает JsonObject->SetStringField(Keywords::SilenceNotification, Keywords::True)
307 Объявляет — FString JsonString;
308 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonString);
309 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
311 Вызывает HttpRequest->SetContentAsString(JsonString)
313 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([OnComplete, WeakSelf = AsWeak()](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully) { if (!bConnectedSuccessfully) { OnComplete.ExecuteIfBound({}, TEXT("Connection Failed")); return; } const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> JsonObject; if (FJsonSerializer::Deserialize(JsonReader, JsonObject)) { if (JsonObject->HasField(TEXT("error"))) { OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error"))); return; } if (JsonObject->HasField(TEXT("comment"))) { FReviewComment Comment = FReviewComment::FromJson(JsonObject->GetObjectField(TEXT("comment"))); if (TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin()) { // This comment may effect the userdata. update it if necessary WeakSelf.Pin()->UpdateUserdata(Comment); } TakeMetadataFromBody(Comment); OnComplete.ExecuteIfBound(Comment, {}); return; } } OnComplete.ExecuteIfBound({}, TEXT("Malformed Response")); })
345 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-164466"></a>

## FSwarmCommentsAPI::PostComment::__anon5a1ad6ba0302

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 314 · function

```
FSwarmCommentsAPI::PostComment::__anon5a1ad6ba0302(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully)
```

Лямбда AST · строки 314–343

```
313 Захват лямбды — [OnComplete, WeakSelf = AsWeak()]
315 Если (!bConnectedSuccessfully)
317   Вызывает OnComplete.ExecuteIfBound({}, TEXT("Connection Failed"))
318   Завершает вызов без значения
320 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
321 Объявляет — TSharedPtr<FJsonObject> JsonObject;
322 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
324   Если (JsonObject->HasField(TEXT("error")))
326     Вызывает OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error")))
327     Завершает вызов без значения
329   Если (JsonObject->HasField(TEXT("comment")))
331     Объявляет — FReviewComment Comment = FReviewComment::FromJson(JsonObject->GetObjectField(TEXT("comment")));
332     Если (TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin())
335       Вызывает WeakSelf.Pin()->UpdateUserdata(Comment)
337     Вызывает TakeMetadataFromBody(Comment)
338     Вызывает OnComplete.ExecuteIfBound(Comment, {})
339     Завершает вызов без значения
342 Вызывает OnComplete.ExecuteIfBound({}, TEXT("Malformed Response"))
```

<a id="sym-164467"></a>

## FSwarmCommentsAPI::EditComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 348 · function

```
void FSwarmCommentsAPI::EditComment(const FReviewComment & Comment,const OnEditCommentComplete & OnComplete,bool bSilenceNotification) const
```

AST · строки 348–414

```
351 Вызывает UpdateUserdata(Comment)
354 Если (Comment.User != GetUsername())
356   Завершает вызов без значения
360 Если (!Comment.Body.IsSet())
362   Завершает вызов без значения
365 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
366 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
367 Вызывает HttpRequest->SetHeader(TEXT("Authorization"), AuthTicket)
368 Объявляет — const FString CommentID = FString::FromInt(*Comment.CommentID);
369 Вызывает HttpRequest->SetURL(CommentsURL() / CommentID)
370 Вызывает HttpRequest->SetVerb(Keywords::HttpPatch)
372 Объявляет — FReviewComment CleanedComment = Comment;
373 Вызывает PutMetadataInBody(CleanedComment)
375 Объявляет — const TSharedPtr<FJsonObject> JsonObject = CleanedComment.ToJsonObject();
376 Если (bSilenceNotification)
378   Вызывает JsonObject->SetStringField(Keywords::SilenceNotification, Keywords::True)
381 Объявляет — FString JsonString;
382 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonString);
383 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
385 Вызывает HttpRequest->SetContentAsString(JsonString)
386 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([OnComplete](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully) { if (!bConnectedSuccessfully) { OnComplete.ExecuteIfBound({}, TEXT("Connection Failed")); return; } const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> JsonObject; if (FJsonSerializer::Deserialize(JsonReader, JsonObject)) { if (JsonObject->HasField(TEXT("error"))) { OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error"))); return; } if (JsonObject->HasField(TEXT("comment"))) { FReviewComment Comment = FReviewComment::FromJson(JsonObject->GetObjectField(TEXT("comment"))); TakeMetadataFromBody(Comment); OnComplete.ExecuteIfBound(Comment, {}); return; } } OnComplete.ExecuteIfBound({}, TEXT("Malformed Response")); })
413 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-164468"></a>

## FSwarmCommentsAPI::EditComment::__anon5a1ad6ba0402

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 387 · function

```
FSwarmCommentsAPI::EditComment::__anon5a1ad6ba0402(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully)
```

Лямбда AST · строки 387–411

```
386 Захват лямбды — [OnComplete]
388 Если (!bConnectedSuccessfully)
390   Вызывает OnComplete.ExecuteIfBound({}, TEXT("Connection Failed"))
391   Завершает вызов без значения
393 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
394 Объявляет — TSharedPtr<FJsonObject> JsonObject;
395 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
397   Если (JsonObject->HasField(TEXT("error")))
399     Вызывает OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error")))
400     Завершает вызов без значения
402   Если (JsonObject->HasField(TEXT("comment")))
404     Объявляет — FReviewComment Comment = FReviewComment::FromJson(JsonObject->GetObjectField(TEXT("comment")));
405     Вызывает TakeMetadataFromBody(Comment)
406     Вызывает OnComplete.ExecuteIfBound(Comment, {})
407     Завершает вызов без значения
410 Вызывает OnComplete.ExecuteIfBound({}, TEXT("Malformed Response"))
```

<a id="sym-164469"></a>

## FSwarmCommentsAPI::GetReviewTopicForCL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 416 · function

```
void FSwarmCommentsAPI::GetReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

AST · строки 416–477

```
419 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
420 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
421 Вызывает HttpRequest->SetHeader(TEXT("Authorization"), AuthTicket)
423 Вызывает HttpRequest->SetURL(FString::Format(TEXT("{0}?change={1}&max={2}"), { ReviewsURL(), ChangelistNum, // get the review for a specific CL 1 // we only want a single review. }))
429 Вызывает HttpRequest->SetVerb(Keywords::HttpGet)
431 Объявляет — TWeakPtr<const FSwarmCommentsAPI> WeakSelf = AsWeak();
433 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([OnComplete, WeakSelf](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully) { const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin(); if (!Self) { return; } if (!bConnectedSuccessfully) { OnComplete.ExecuteIfBound({}, TEXT("Connection Failed")); return; } const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> JsonObject; if (FJsonSerializer::Deserialize(JsonReader, JsonObject)) { if (JsonObject->HasField(TEXT("error"))) { OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error"))); return; } if (JsonObject->HasField(TEXT("reviews"))) { const TArray<TSharedPtr<FJsonValue>> ReviewsJson = JsonObject->GetArrayField(TEXT("reviews")); if (ReviewsJson.IsEmpty()) { OnComplete.ExecuteIfBound({}, TEXT("Review Not Found")); return; } const TSharedPtr<FJsonObject> Review = ReviewsJson[0]->AsObject(); OnComplete.ExecuteIfBound(FReviewTopic{ FString::FromInt(Review->GetIntegerField(TEXT("id"))), EReviewTopicType::Review }, {}); return; } } OnComplete.ExecuteIfBound({}, TEXT("Malformed Response")); })
476 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-164470"></a>

## FSwarmCommentsAPI::GetReviewTopicForCL::__anon5a1ad6ba0502

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 434 · function

```
FSwarmCommentsAPI::GetReviewTopicForCL::__anon5a1ad6ba0502(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully)
```

Лямбда AST · строки 434–474

```
433 Захват лямбды — [OnComplete, WeakSelf]
435 Объявляет — const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin();
436 Если (!Self)
438   Завершает вызов без значения
441 Если (!bConnectedSuccessfully)
443   Вызывает OnComplete.ExecuteIfBound({}, TEXT("Connection Failed"))
444   Завершает вызов без значения
446 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
447 Объявляет — TSharedPtr<FJsonObject> JsonObject;
448 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
450   Если (JsonObject->HasField(TEXT("error")))
452     Вызывает OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error")))
453     Завершает вызов без значения
455   Если (JsonObject->HasField(TEXT("reviews")))
457     Объявляет — const TArray<TSharedPtr<FJsonValue>> ReviewsJson = JsonObject->GetArrayField(TEXT("reviews"));
458     Если (ReviewsJson.IsEmpty())
460       Вызывает OnComplete.ExecuteIfBound({}, TEXT("Review Not Found"))
461       Завершает вызов без значения
464     Объявляет — const TSharedPtr<FJsonObject> Review = ReviewsJson[0]->AsObject();
465     Вызывает OnComplete.ExecuteIfBound(FReviewTopic{ FString::FromInt(Review->GetIntegerField(TEXT("id"))), EReviewTopicType::Review }, {})
469     Завершает вызов без значения
473 Вызывает OnComplete.ExecuteIfBound({}, TEXT("Malformed Response"))
```

<a id="sym-164471"></a>

## FSwarmCommentsAPI::GetOrCreateReviewTopicForCL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 479 · function

```
void FSwarmCommentsAPI::GetOrCreateReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

AST · строки 479–502

```
482 Объявляет — TWeakPtr<const FSwarmCommentsAPI> WeakSelf = AsWeak();
483 Вызывает GetReviewTopicForCL(ChangelistNum, OnGetReviewTopicForCLComplete::CreateLambda([OnComplete, ChangelistNum, WeakSelf](const FReviewTopic& Topic, const FString& ErrorMessage) { const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin(); if (!Self) { return; } if (ErrorMessage == TEXT("Review Not Found")) { Self->CreateReviewTopicForCL(ChangelistNum, OnComplete); } else { OnComplete.Execute(Topic, ErrorMessage); } }) )
```

<a id="sym-164472"></a>

## FSwarmCommentsAPI::GetOrCreateReviewTopicForCL::__anon5a1ad6ba0602

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 485 · function

```
FSwarmCommentsAPI::GetOrCreateReviewTopicForCL::__anon5a1ad6ba0602(const FReviewTopic& Topic, const FString& ErrorMessage)
```

Лямбда AST · строки 485–500

```
484 Захват лямбды — [OnComplete, ChangelistNum, WeakSelf]
486 Объявляет — const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin();
487 Если (!Self)
489   Завершает вызов без значения
492 Если (ErrorMessage == TEXT("Review Not Found"))
494   Вызывает Self->CreateReviewTopicForCL(ChangelistNum, OnComplete)
496 Иначе
498   Вызывает OnComplete.Execute(Topic, ErrorMessage)
```

<a id="sym-164473"></a>

## FSwarmCommentsAPI::CreateReviewTopicForCL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 504 · function

```
void FSwarmCommentsAPI::CreateReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

AST · строки 504–547

```
507 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
508 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
509 Вызывает HttpRequest->SetHeader(TEXT("Authorization"), AuthTicket)
511 Вызывает HttpRequest->SetURL(ReviewsURL())
512 Вызывает HttpRequest->SetContentAsString(FString::Format(TEXT("{\"change\":{0}}"), {ChangelistNum}))
513 Вызывает HttpRequest->SetVerb(Keywords::HttpPost)
515 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([OnComplete](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully) { if (!bConnectedSuccessfully) { OnComplete.ExecuteIfBound({}, TEXT("Connection Failed")); return; } const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> JsonObject; if (FJsonSerializer::Deserialize(JsonReader, JsonObject)) { if (JsonObject->HasField(TEXT("error"))) { OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error"))); return; } if (JsonObject->HasField(TEXT("review"))) { const TSharedPtr<FJsonObject> ReviewJson = JsonObject->GetObjectField(TEXT("review")); OnComplete.ExecuteIfBound(FReviewTopic{ FString::FromInt(ReviewJson->GetIntegerField(TEXT("id"))), EReviewTopicType::Review }, {}); return; } } OnComplete.ExecuteIfBound({}, TEXT("Malformed Response")); })
546 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-164474"></a>

## FSwarmCommentsAPI::CreateReviewTopicForCL::__anon5a1ad6ba0702

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 516 · function

```
FSwarmCommentsAPI::CreateReviewTopicForCL::__anon5a1ad6ba0702(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully)
```

Лямбда AST · строки 516–544

```
515 Захват лямбды — [OnComplete]
517 Если (!bConnectedSuccessfully)
519   Вызывает OnComplete.ExecuteIfBound({}, TEXT("Connection Failed"))
520   Завершает вызов без значения
522 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
523 Объявляет — TSharedPtr<FJsonObject> JsonObject;
524 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
526   Если (JsonObject->HasField(TEXT("error")))
528     Вызывает OnComplete.ExecuteIfBound({}, JsonObject->GetStringField(TEXT("error")))
529     Завершает вызов без значения
531   Если (JsonObject->HasField(TEXT("review")))
533     Объявляет — const TSharedPtr<FJsonObject> ReviewJson = JsonObject->GetObjectField(TEXT("review"));
535     Вызывает OnComplete.ExecuteIfBound(FReviewTopic{ FString::FromInt(ReviewJson->GetIntegerField(TEXT("id"))), EReviewTopicType::Review }, {})
539     Завершает вызов без значения
543 Вызывает OnComplete.ExecuteIfBound({}, TEXT("Malformed Response"))
```

<a id="sym-164475"></a>

## FSwarmCommentsAPI::CommentsURL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 549 · function

```
FString FSwarmCommentsAPI::CommentsURL() const
```

AST · строки 549–552

```
551 Возвращает SwarmURL.IsEmpty() ? FString{} : SwarmURL / TEXT("api/v9/comments")
```

<a id="sym-164476"></a>

## FSwarmCommentsAPI::ReviewsURL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 554 · function

```
FString FSwarmCommentsAPI::ReviewsURL() const
```

AST · строки 554–557

```
556 Возвращает SwarmURL.IsEmpty() ? FString{} : SwarmURL / TEXT("api/v9/reviews")
```

<a id="sym-164477"></a>

## FSwarmCommentsAPI::GetUserdata

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 559 · function

```
void FSwarmCommentsAPI::GetUserdata(const FReviewTopic & Topic,const OnGetUserData & OnComplete) const
```

AST · строки 559–589

```
561 Если (FSwarmUserdataComment* Found = UserdataCache.Find(Topic))
563   Вызывает OnComplete.ExecuteIfBound(Found, {})
564   Завершает вызов без значения
567 Вызывает GetComments(Topic, OnGetCommentsComplete::CreateLambda( [OnComplete, Topic, WeakSelf = AsWeak()](const TArray<FReviewComment>& Comments, const FString& ErrorMessage) { if (!ErrorMessage.IsEmpty()) { OnComplete.ExecuteIfBound(nullptr, ErrorMessage); return; } const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin(); if (!Self) { return; } // GetComments should've set the UserdataCommentCache if (FSwarmUserdataComment* Found = Self->UserdataCache.Find(Topic)) { OnComplete.ExecuteIfBound(Found, {}); return; } } ))
```

<a id="sym-164478"></a>

## FSwarmCommentsAPI::GetUserdata::__anon5a1ad6ba0802

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 569 · function

```
FSwarmCommentsAPI::GetUserdata::__anon5a1ad6ba0802(const TArray<FReviewComment>& Comments, const FString& ErrorMessage)
```

Лямбда AST · строки 569–587

```
568 Захват лямбды — [OnComplete, Topic, WeakSelf = AsWeak()]
570 Если (!ErrorMessage.IsEmpty())
572   Вызывает OnComplete.ExecuteIfBound(nullptr, ErrorMessage)
573   Завершает вызов без значения
575 Объявляет — const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin();
576 Если (!Self)
578   Завершает вызов без значения
582 Если (FSwarmUserdataComment* Found = Self->UserdataCache.Find(Topic))
584   Вызывает OnComplete.ExecuteIfBound(Found, {})
585   Завершает вызов без значения
```

<a id="sym-164479"></a>

## FSwarmCommentsAPI::PostNewUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 591 · function

```
void FSwarmCommentsAPI::PostNewUserdataComment(const FReviewTopic & Topic) const
```

AST с фрагментами · строки 591–624

```
593 Объявляет — FSwarmUserdataComment UserDataComment(GetUsername(), Topic);
595 Вызывает PostComment(UserDataComment, OnPostCommentComplete::CreateLambda( [WeakSelf = AsWeak()](const FReviewComment& Comment, const FString& ErrorMessage) { if (!ErrorMessage.IsEmpty()) { UE_LOGF(LogSourceControl, Error, "FSwarmCommentsAPI::PostComment Error: %ls", *ErrorMessage) return; } if (const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin()) { // archive the comment so it's hidden in swarm FReviewComment Edit = Comment; Edit.bIsClosed = true; Edit.TaskState.Reset(); Self->EditComment(Edit, OnEditCommentComplete::CreateLambda( [WeakSelf](const FReviewComment& Comment, const FString& ErrorMessage) { if (!ErrorMessage.IsEmpty()) { UE_LOGF(LogSourceControl, Error, "FSwarmCommentsAPI::EditComment Error: %ls", *ErrorMessage) return; } if (const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin()) { Self->UserdataCache.Add(*Comment.Topic, Comment); } }), true); } }), true)
```

<a id="sym-164480"></a>

## FSwarmCommentsAPI::PostNewUserdataComment::__anon5a1ad6ba0902

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 597 · function

```
FSwarmCommentsAPI::PostNewUserdataComment::__anon5a1ad6ba0902(const FReviewComment& Comment, const FString& ErrorMessage)
```

Лямбда AST с фрагментами · строки 597–623

```
596 Захват лямбды — [WeakSelf = AsWeak()]
598 Если (!ErrorMessage.IsEmpty())
600   Вызывает UE_LOGF(LogSourceControl, Error, "FSwarmCommentsAPI::PostComment Error: %ls", *ErrorMessage)
603 Если (const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin())
606   Объявляет — FReviewComment Edit = Comment;
607   Записывает в Edit.bIsClosed значение true
608   Вызывает Edit.TaskState.Reset()
609   Вызывает Self->EditComment(Edit, OnEditCommentComplete::CreateLambda( [WeakSelf](const FReviewComment& Comment, const FString& ErrorMessage) { if (!ErrorMessage.IsEmpty()) { UE_LOGF(LogSourceControl, Error, "FSwarmCommentsAPI::EditComment Error: %ls", *ErrorMessage) return; } if (const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin()) { Self->UserdataCache.Add(*Comment.Topic, Comment); } }), true)
```

<a id="sym-164481"></a>

## FSwarmCommentsAPI::PostNewUserdataComment::__anon5a1ad6ba0902::__anon5a1ad6ba0a02

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 611 · function

```
FSwarmCommentsAPI::PostNewUserdataComment::__anon5a1ad6ba0902::__anon5a1ad6ba0a02(const FReviewComment& Comment, const FString& ErrorMessage)
```

Лямбда AST с фрагментами · строки 611–621

```
610 Захват лямбды — [WeakSelf]
612 Если (!ErrorMessage.IsEmpty())
614   Вызывает UE_LOGF(LogSourceControl, Error, "FSwarmCommentsAPI::EditComment Error: %ls", *ErrorMessage)
617 Если (const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin())
619   Вызывает Self->UserdataCache.Add(*Comment.Topic, Comment)
```

<a id="sym-164482"></a>

## FSwarmCommentsAPI::UpdateUserdata

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 626 · function

```
void FSwarmCommentsAPI::UpdateUserdata(const FReviewComment & ReviewComment) const
```

AST с фрагментами · строки 626–663

```
629 Если (!ReviewComment.Likes.IsSet() && !ReviewComment.ReadBy.IsSet())
631   Завершает вызов без значения
634 Вызывает GetUserdata(*ReviewComment.Topic, OnGetUserData::CreateLambda( [ReviewComment, WeakSelf = AsWeak()](FSwarmUserdataComment* UserDataComment, const FString& ErrorMessage) { if (!ErrorMessage.IsEmpty()) { UE_LOGF(LogSourceControl, Error, "FSwarmCommentsAPI::UpdateUserdata Error: %ls", *ErrorMessage) return; } const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin(); if (!Self) { return; } bool bUserDataChanged = false; if (ReviewComment.Likes.IsSet()) { bUserDataChanged |= UserDataComment->ReflectCommentLikes(ReviewComment); } if (ReviewComment.ReadBy.IsSet()) { bUserDataChanged |= UserDataComment->ReflectCommentReads(ReviewComment); } if (bUserDataChanged) { Self->EditComment(*UserDataComment, nullptr, true); } }))
```

<a id="sym-164483"></a>

## FSwarmCommentsAPI::UpdateUserdata::__anon5a1ad6ba0b02

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 636 · function

```
FSwarmCommentsAPI::UpdateUserdata::__anon5a1ad6ba0b02(FSwarmUserdataComment* UserDataComment, const FString& ErrorMessage)
```

Лямбда AST с фрагментами · строки 636–662

```
635 Захват лямбды — [ReviewComment, WeakSelf = AsWeak()]
637 Если (!ErrorMessage.IsEmpty())
639   Вызывает UE_LOGF(LogSourceControl, Error, "FSwarmCommentsAPI::UpdateUserdata Error: %ls", *ErrorMessage)
642 Объявляет — const TSharedPtr<const FSwarmCommentsAPI> Self = WeakSelf.Pin();
643 Если (!Self)
645   Завершает вызов без значения
648 Объявляет — bool bUserDataChanged = false;
650 Если (ReviewComment.Likes.IsSet())
652   Обновляет bUserDataChanged операцией |= с UserDataComment->ReflectCommentLikes(ReviewComment)
654 Если (ReviewComment.ReadBy.IsSet())
656   Обновляет bUserDataChanged операцией |= с UserDataComment->ReflectCommentReads(ReviewComment)
658 Если (bUserDataChanged)
660   Вызывает Self->EditComment(*UserDataComment, nullptr, true)
```

<a id="sym-164484"></a>

## FSwarmCommentsAPI::AsWeak

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 665 · function

```
TWeakPtr<const FSwarmCommentsAPI> FSwarmCommentsAPI::AsWeak() const
```

AST · строки 665–668

```
667 Возвращает StaticCastSharedRef<const FSwarmCommentsAPI>(AsShared()).ToWeakPtr()
```

<a id="sym-164485"></a>

## FSwarmCommentsAPI::AsWeak

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 670 · function

```
TWeakPtr<FSwarmCommentsAPI> FSwarmCommentsAPI::AsWeak()
```

AST · строки 670–673

```
672 Возвращает StaticCastSharedRef<FSwarmCommentsAPI>(AsShared()).ToWeakPtr()
```

<a id="sym-164486"></a>

## FSwarmCommentsAPI::PutMetadataInBody

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 675 · function

```
void FSwarmCommentsAPI::PutMetadataInBody(FReviewComment & Comment)
```

AST · строки 675–694

```
677 Объявляет — TMap<FString, FString> Metadata = ParseReviewCommentMetadata(Comment);
678 Если (Comment.Context.File.IsSet())
680   Вызывает Metadata.FindOrAdd(Keywords::MetadataFile, *Comment.Context.File)
681   Вызывает Comment.Context.File.Reset()
683 Если (Comment.Context.ReplyTo.IsSet())
685   Вызывает Metadata.FindOrAdd(Keywords::MetadataReplyTo, FString::FromInt(*Comment.Context.ReplyTo))
686   Вызывает Comment.Context.ReplyTo.Reset()
688 Если (Comment.Context.Category.IsSet())
690   Вызывает Metadata.FindOrAdd(Keywords::MetadataCategory, *Comment.Context.Category)
691   Вызывает Comment.Context.Category.Reset()
693 Вызывает SetReviewCommentMetadata(Comment, Metadata)
```

<a id="sym-164487"></a>

## FSwarmCommentsAPI::TakeMetadataFromBody

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 696 · function

```
void FSwarmCommentsAPI::TakeMetadataFromBody(FReviewComment & Comment)
```

AST · строки 696–714

```
700 Объявляет — TMap<FString, FString> Metadata = ParseReviewCommentMetadata(Comment);
701 Если (const FString* File = Metadata.Find(Keywords::MetadataFile))
703   Записывает в Comment.Context.File значение *File
705 Если (const FString* ReplyTo = Metadata.Find(Keywords::MetadataReplyTo))
707   Записывает в Comment.Context.ReplyTo значение FCString::Atoi(**ReplyTo)
709 Если (const FString* Category = Metadata.Find(Keywords::MetadataCategory))
711   Записывает в Comment.Context.Category значение *Category
713 Записывает в Comment.Body значение Metadata[Keywords::MetadataBody]
```

<a id="sym-164488"></a>

## GetEnvironmentVariable

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 717 · function

```
FString GetEnvironmentVariable(const char * Key)
```

AST · строки 717–727

```
719 Операция — #pragma warning(suppress : 4996) // because I'm immediately copying the result of getenv() into managed memory, it's safe.
720 Если (const char* PathCStr = std::getenv(Key))
722   Объявляет — FString Result = FString(PathCStr);
723   Вызывает FPaths::NormalizeFilename(Result)
724   Возвращает MoveTemp(Result)
726 Возвращает {}
```

<a id="sym-164489"></a>

## GetP4TicketsPath

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 730 · function

```
FString GetP4TicketsPath()
```

AST · строки 730–745

```
733 Объявляет — const FString P4TicketsVar = GetEnvironmentVariable("P4TICKETS");
734 Если (!P4TicketsVar.IsEmpty())
736   Возвращает P4TicketsVar
740 Ветка препроцессора — #if PLATFORM_WINDOWS
741   Возвращает GetEnvironmentVariable("USERPROFILE") / TEXT("p4tickets.txt")
742   Ветка препроцессора — #else
743     Возвращает GetEnvironmentVariable("HOME") / TEXT(".p4tickets")
```

<a id="sym-164490"></a>

## FSwarmCommentsAPI::RetrieveAuthorizationTicket

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 747 · function

```
FSwarmCommentsAPI::FAuthTicket FSwarmCommentsAPI::RetrieveAuthorizationTicket()
```

AST · строки 747–797

```
749 Объявляет — const ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
750 Объявляет — TMap<ISourceControlProvider::EStatus, FString> SCCStatus = SCCProvider.GetStatus();
751 Объявляет — const FString* Username = SCCStatus.Find(ISourceControlProvider::EStatus::User);
752 Если (!Username)
754   Возвращает {}
757 Объявляет — TArray<FString> TicketStrings;
758 Вызывает FFileHelper::LoadFileToStringArray(TicketStrings, *GetP4TicketsPath())
759 Если (TicketStrings.IsEmpty())
761   Возвращает {}
764 Объявляет — TArray<FStringView> Options;
765 Перебор — for (FStringView TicketString : TicketStrings)
768   Объявляет — int32 ChopIndex;
769   Если (!TicketString.FindChar('=', ChopIndex))
771     Переходит к следующей итерации — continue;
775   Обновляет ChopIndex операцией += с 1
777   Объявляет — const FStringView Ticket = TicketString.RightChop(ChopIndex);
778   Если (Ticket.StartsWith(*Username + TEXT(":"), ESearchCase::IgnoreCase))
780     Если (TicketString.StartsWith(TEXT("localhost")))
782       Возвращает {Ticket}
784     Вызывает Options.Add(Ticket)
787 Если (!Options.IsEmpty())
789   Если (Options.Num() > 1)
791     Вызывает UE_LOGF(LogSourceControl, Warning, "Multiple viable tickets found for p4 user. Selecting one arbitrarily")
793   Возвращает {Options.Last()}
796 Возвращает {}
```

<a id="sym-164491"></a>

## FSwarmCommentsAPI::RetrieveSwarmURL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 800 · function

```
FString FSwarmCommentsAPI::RetrieveSwarmURL(const FString & Username)
```

AST · строки 800–856

```
803 Объявляет — Error P4Error;
804 Объявляет — ClientApi P4Client;
805 Вызывает P4Client.Init(&P4Error)
806 Если (P4Error.Test())
808   Объявляет — StrBuf ErrorMsg;
809   Вызывает P4Error.Fmt(&ErrorMsg)
810   Вызывает UE_LOGF(LogSourceControl, Error, "P4ERROR: Invalid connection to server.")
811   Вызывает UE_LOGF(LogSourceControl, Error, "%ls", ANSI_TO_TCHAR(ErrorMsg.Text()))
812   Возвращает {}
816 Объявляет — struct MyClientUser : ClientUser { virtual void OutputInfo(char level, const char* data) override { const FString Info(data); const int32 Found = Info.Find(TEXT(" = ")); if (Found != INDEX_NONE) { Result = Info.RightChop(Found + 3); } } virtual void HandleError(Error* P4Error) override { StrBuf ErrorMsg; P4Error->Fmt(&ErrorMsg); UE_LOGF(LogSourceControl, Error, "P4ERROR: %ls", (ANSI_TO_TCHAR(ErrorMsg.Text()))); } FString Result; } P4User;
839 Объявляет — const char* ArgV[] = { "-l", "-n", "P4.Swarm.URL" };
840 Вызывает P4Client.SetArgv(3, const_cast<char* const*>(ArgV))
841 Вызывает P4Client.SetUser(TCHAR_TO_ANSI(*Username))
842 Вызывает P4Client.Run("property", &P4User)
845 Вызывает P4Client.Final(&P4Error)
846 Если (P4Error.Test())
848   Объявляет — StrBuf ErrorMsg;
849   Вызывает P4Error.Fmt(&ErrorMsg)
850   Вызывает UE_LOGF(LogSourceControl, Error, "P4ERROR: Failed to disconnect from Server.")
851   Вызывает UE_LOGF(LogSourceControl, Error, "%ls", (ANSI_TO_TCHAR(ErrorMsg.Text())))
852   Возвращает {}
855 Возвращает P4User.Result
```

<a id="sym-164492"></a>

## FSwarmCommentsAPI::RetrieveSwarmURL::MyClientUser::OutputInfo

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 818 · function

```
void FSwarmCommentsAPI::RetrieveSwarmURL::MyClientUser::OutputInfo(char level,const char * data)
```

AST · строки 818–826

```
820 Объявляет — const FString Info(data);
821 Объявляет — const int32 Found = Info.Find(TEXT(" = "));
822 Если (Found != INDEX_NONE)
824   Записывает в Result значение Info.RightChop(Found + 3)
```

<a id="sym-164493"></a>

## FSwarmCommentsAPI::RetrieveSwarmURL::MyClientUser::HandleError

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 828 · function

```
void FSwarmCommentsAPI::RetrieveSwarmURL::MyClientUser::HandleError(Error * P4Error)
```

AST · строки 828–833

```
830 Объявляет — StrBuf ErrorMsg;
831 Вызывает P4Error->Fmt(&ErrorMsg)
832 Вызывает UE_LOGF(LogSourceControl, Error, "P4ERROR: %ls", (ANSI_TO_TCHAR(ErrorMsg.Text())))
```

<a id="sym-164494"></a>

## FSwarmCommentsAPI::FAuthTicket::FAuthTicket

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 858 · function

```
FSwarmCommentsAPI::FAuthTicket::FAuthTicket(const FString & InUsername,const FString & InPassword)
```

Границы Ctags · строки 858–860

```
860 Пустое тело функции.
```

<a id="sym-164495"></a>

## FSwarmCommentsAPI::FAuthTicket::FAuthTicket

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 862 · function

```
FSwarmCommentsAPI::FAuthTicket::FAuthTicket(FStringView TicketString)
```

Границы Ctags · строки 862–870

```
864 Объявляет — int32 ChopIndex;
865 Если (TicketString.FindChar(':', ChopIndex))
867   Записывает в Username значение TicketString.Left(ChopIndex)
868   Записывает в Password значение TicketString.RightChop(ChopIndex + 1)
```

<a id="sym-164496"></a>

## FSwarmCommentsAPI::FAuthTicket::operator FString

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 872 · function

```
FSwarmCommentsAPI::FAuthTicket::operator FString() const
```

Границы Ctags · строки 872–875

```
874 Возвращает TEXT("Basic ") + FBase64::Encode(Username + TEXT(":") + Password)
```

<a id="sym-164497"></a>

## FSwarmCommentsAPI::FAuthTicket::IsValid

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 877 · function

```
bool FSwarmCommentsAPI::FAuthTicket::IsValid() const
```

Границы Ctags · строки 877–880

```
879 Возвращает !Username.IsEmpty() && !Password.IsEmpty()
```

<a id="sym-164498"></a>

## FSwarmUserdataComment::FSwarmUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 882 · function

```
FSwarmUserdataComment::FSwarmUserdataComment(FString User,FReviewTopic Topic)
```

AST · строки 882–888

```
884 Записывает в UserDataComment.User значение User
885 Записывает в UserDataComment.Topic значение Topic
886 Вызывает DataMap.Add(Keywords::UserdataLikedComments, {})
887 Вызывает DataMap.Add(Keywords::UserdataReadComments, {})
```

<a id="sym-164499"></a>

## FSwarmUserdataComment::FSwarmUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 890 · function

```
FSwarmUserdataComment::FSwarmUserdataComment(const FReviewComment & InUserDataComment)
```

AST · строки 890–898

```
891 Инициализирует — : UserDataComment(InUserDataComment) , DataMap(ParseReviewCommentMetadata(UserDataComment, Keywords::UserdataTag))
895 Вызывает UserDataComment.Likes.Reset()
896 Вызывает UserDataComment.ReadBy.Reset()
897 Вызывает UserDataComment.TaskState.Reset()
```

<a id="sym-164500"></a>

## FSwarmUserdataComment::operator FReviewComment&

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 900 · function

```
FSwarmUserdataComment::operator FReviewComment&()
```

Границы Ctags · строки 900–904

```
902 Вызывает SetReviewCommentMetadata(UserDataComment, DataMap, Keywords::UserdataTag)
903 Возвращает UserDataComment
```

<a id="sym-164501"></a>

## FSwarmUserdataComment::ReflectCommentLikes

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 906 · function

```
bool FSwarmUserdataComment::ReflectCommentLikes(const FReviewComment & ReviewComment)
```

AST · строки 906–912

```
908 Объявляет — const FString& Username = *UserDataComment.User;
909 Объявляет — const FString CommentID = FString::FromInt(*ReviewComment.CommentID);
910 Объявляет — const EUserdataSetToggleVal ToggleVal = ReviewComment.Likes->Find(Username)? EUserdataSetToggleVal::ToggleSet : EUserdataSetToggleVal::ToggleUnset;
911 Возвращает ToggleSetItem(Keywords::UserdataLikedComments, CommentID, ToggleVal)
```

<a id="sym-164502"></a>

## FSwarmUserdataComment::ReflectCommentReads

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 914 · function

```
bool FSwarmUserdataComment::ReflectCommentReads(const FReviewComment & ReviewComment)
```

AST · строки 914–920

```
916 Объявляет — const FString& Username = *UserDataComment.User;
917 Объявляет — const FString CommentID = FString::FromInt(*ReviewComment.CommentID);
918 Объявляет — const EUserdataSetToggleVal ToggleVal = ReviewComment.ReadBy->Find(Username)? EUserdataSetToggleVal::ToggleSet : EUserdataSetToggleVal::ToggleUnset;
919 Возвращает ToggleSetItem(Keywords::UserdataReadComments, CommentID, ToggleVal)
```

<a id="sym-164503"></a>

## FSwarmUserdataComment::GetLikedComments

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 922 · function

```
TSet<FString> FSwarmUserdataComment::GetLikedComments() const
```

Возвращает результат DeserializeSetString с аргументами DataMap[Keywords::UserdataLikedComments]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–925

```
924 Возвращает DeserializeSetString(DataMap[Keywords::UserdataLikedComments])
```

<a id="sym-164504"></a>

## FSwarmUserdataComment::GetReadComments

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 927 · function

```
TSet<FString> FSwarmUserdataComment::GetReadComments() const
```

Возвращает результат DeserializeSetString с аргументами DataMap[Keywords::UserdataReadComments]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает DeserializeSetString(DataMap[Keywords::UserdataReadComments])
```

<a id="sym-164505"></a>

## FSwarmUserdataComment::IsUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 932 · function

```
bool FSwarmUserdataComment::IsUserdataComment(const FReviewComment & Comment)
```

AST · строки 932–939

```
934 Если (!Comment.Body.IsSet())
936   Возвращает false
938 Возвращает Comment.Body->Find(Keywords::UserdataTag) != INDEX_NONE
```

<a id="sym-164506"></a>

## FSwarmUserdataComment::ToggleSetItem

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.cpp, строка 941 · function

```
bool FSwarmUserdataComment::ToggleSetItem(const FString & SetName,const FString & SetKey,EUserdataSetToggleVal ToggleVal)
```

AST · строки 941–962

```
943 Объявляет — TSet<FString> Set = DeserializeSetString(DataMap[SetName]);
944 Выбор ветви — switch(ToggleVal)
946   Ветка EUserdataSetToggleVal::ToggleSet
947     Вызывает Set.FindOrAdd(SetKey)
948     Выходит из ближайшего цикла или switch — break;
949   Ветка EUserdataSetToggleVal::ToggleUnset
950     Вызывает Set.Remove(SetKey)
951     Выходит из ближайшего цикла или switch — break;
954 Объявляет — const FString NewSetString = SerializeSetString(Set);
955 Если (DataMap[SetName] != NewSetString)
957   Записывает в DataMap[SetName] значение NewSetString
958   Вызывает SetReviewCommentMetadata(UserDataComment, DataMap, Keywords::UserdataTag)
959   Возвращает true
961 Возвращает false
```

<a id="sym-164507"></a>

## FSwarmUserdataComment::FSwarmUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 10 · prototype

```
FSwarmUserdataComment::FSwarmUserdataComment(FString User,FReviewTopic Topic)
```

[Разбор связанной реализации](symbols-0165.md#sym-164498)

<a id="sym-164508"></a>

## FSwarmUserdataComment::FSwarmUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 11 · prototype

```
FSwarmUserdataComment::FSwarmUserdataComment(const FReviewComment & InUserDataComment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164499)

<a id="sym-164509"></a>

## FSwarmUserdataComment::operator FReviewComment&

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 12 · prototype

```
FSwarmUserdataComment::operator FReviewComment&()
```

[Разбор связанной реализации](symbols-0165.md#sym-164500)

<a id="sym-164510"></a>

## FSwarmUserdataComment::ReflectCommentLikes

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 13 · prototype

```
bool FSwarmUserdataComment::ReflectCommentLikes(const FReviewComment & ReviewComment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164501)

<a id="sym-164511"></a>

## FSwarmUserdataComment::ReflectCommentReads

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 14 · prototype

```
bool FSwarmUserdataComment::ReflectCommentReads(const FReviewComment & ReviewComment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164502)

<a id="sym-164512"></a>

## FSwarmUserdataComment::GetLikedComments

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 15 · prototype

```
TSet<FString> FSwarmUserdataComment::GetLikedComments() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164503)

<a id="sym-164513"></a>

## FSwarmUserdataComment::GetReadComments

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 16 · prototype

```
TSet<FString> FSwarmUserdataComment::GetReadComments() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164504)

<a id="sym-164514"></a>

## FSwarmUserdataComment::IsUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 18 · prototype

```
bool FSwarmUserdataComment::IsUserdataComment(const FReviewComment & Comment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164505)

<a id="sym-164515"></a>

## FSwarmUserdataComment::ToggleSetItem

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 21 · prototype

```
bool FSwarmUserdataComment::ToggleSetItem(const FString & SetName,const FString & SetKey,EUserdataSetToggleVal ToggleVal)
```

[Разбор связанной реализации](symbols-0165.md#sym-164506)

<a id="sym-164516"></a>

## FSwarmCommentsAPI::FSwarmCommentsAPI

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 31 · prototype

```
FSwarmCommentsAPI::FSwarmCommentsAPI(const FString & AuthTicket,const FString & SwarmURL)
```

[Разбор связанной реализации](symbols-0165.md#sym-164458)

Комментарий исходника

```
prefer TryConnect over calling constructor directly
```

<a id="sym-164517"></a>

## FSwarmCommentsAPI::FSwarmCommentsAPI

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 32 · prototype

```
FSwarmCommentsAPI::FSwarmCommentsAPI(const FAuthTicket & AuthTicket,const FString & SwarmURL)
```

[Разбор связанной реализации](symbols-0165.md#sym-164459)

<a id="sym-164518"></a>

## FSwarmCommentsAPI::TryConnect

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 33 · prototype

```
TSharedPtr<FSwarmCommentsAPI> FSwarmCommentsAPI::TryConnect()
```

[Разбор связанной реализации](symbols-0165.md#sym-164460)

<a id="sym-164519"></a>

## FSwarmCommentsAPI::GetUsername

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 35 · prototype

```
FString FSwarmCommentsAPI::GetUsername() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164461)

<a id="sym-164520"></a>

## FSwarmCommentsAPI::GetComments

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 37 · prototype

```
void FSwarmCommentsAPI::GetComments(const FReviewTopic & Topic,const OnGetCommentsComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164462)

<a id="sym-164521"></a>

## FSwarmCommentsAPI::PostComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 39 · prototype

```
void FSwarmCommentsAPI::PostComment(FReviewComment & Comment,const OnPostCommentComplete & OnComplete,bool bSilenceNotification=false) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164465)

Комментарий исходника

```
Body must be set
```

<a id="sym-164522"></a>

## FSwarmCommentsAPI::EditComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 41 · prototype

```
void FSwarmCommentsAPI::EditComment(const FReviewComment & Comment,const OnEditCommentComplete & OnComplete,bool bSilenceNotification=false) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164467)

Комментарий исходника

```
all unset members will be left unchanged.
```

<a id="sym-164523"></a>

## FSwarmCommentsAPI::GetReviewTopicForCL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 44 · prototype

```
void FSwarmCommentsAPI::GetReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164469)

Комментарий исходника

```
retrieves the review associated with a CL.
```

<a id="sym-164524"></a>

## FSwarmCommentsAPI::GetOrCreateReviewTopicForCL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 47 · prototype

```
void FSwarmCommentsAPI::GetOrCreateReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164471)

Комментарий исходника

```
retrieves the review associated with a CL. If there is none, it creates a new review and returns that.
```

<a id="sym-164525"></a>

## FSwarmCommentsAPI::CreateReviewTopicForCL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 51 · prototype

```
void FSwarmCommentsAPI::CreateReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164473)

<a id="sym-164526"></a>

## FSwarmCommentsAPI::CommentsURL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 53 · prototype

```
FString FSwarmCommentsAPI::CommentsURL() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164475)

<a id="sym-164527"></a>

## FSwarmCommentsAPI::ReviewsURL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 54 · prototype

```
FString FSwarmCommentsAPI::ReviewsURL() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164476)

<a id="sym-164528"></a>

## FSwarmCommentsAPI::DECLARE_DELEGATE_TwoParams

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 56 · prototype

```
FSwarmCommentsAPI::DECLARE_DELEGATE_TwoParams(OnGetUserData,FSwarmUserdataComment *,const FString &)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (OnGetUserData,FSwarmUserdataComment *,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-164529"></a>

## FSwarmCommentsAPI::PostNewUserdataComment

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 58 · prototype

```
void FSwarmCommentsAPI::PostNewUserdataComment(const FReviewTopic & Topic) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164479)

<a id="sym-164530"></a>

## FSwarmCommentsAPI::UpdateUserdata

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 59 · prototype

```
void FSwarmCommentsAPI::UpdateUserdata(const FReviewComment & ReviewComment) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164482)

<a id="sym-164531"></a>

## FSwarmCommentsAPI::AsWeak

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 61 · prototype

```
TWeakPtr<const FSwarmCommentsAPI> FSwarmCommentsAPI::AsWeak() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164484)

<a id="sym-164532"></a>

## FSwarmCommentsAPI::AsWeak

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 62 · prototype

```
TWeakPtr<FSwarmCommentsAPI> FSwarmCommentsAPI::AsWeak()
```

[Разбор связанной реализации](symbols-0165.md#sym-164485)

<a id="sym-164533"></a>

## FSwarmCommentsAPI::PutMetadataInBody

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 64 · prototype

```
void FSwarmCommentsAPI::PutMetadataInBody(FReviewComment & Comment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164486)

<a id="sym-164534"></a>

## FSwarmCommentsAPI::TakeMetadataFromBody

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 65 · prototype

```
void FSwarmCommentsAPI::TakeMetadataFromBody(FReviewComment & Comment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164487)

<a id="sym-164535"></a>

## FSwarmCommentsAPI::RetrieveAuthorizationTicket

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 67 · prototype

```
FAuthTicket FSwarmCommentsAPI::RetrieveAuthorizationTicket()
```

[Разбор связанной реализации](symbols-0165.md#sym-164490)

<a id="sym-164536"></a>

## FSwarmCommentsAPI::RetrieveSwarmURL

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 68 · prototype

```
FString FSwarmCommentsAPI::RetrieveSwarmURL(const FString & Username)
```

[Разбор связанной реализации](symbols-0165.md#sym-164491)

<a id="sym-164537"></a>

## FSwarmCommentsAPI::FAuthTicket::FAuthTicket

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 73 · prototype

```
FSwarmCommentsAPI::FAuthTicket::FAuthTicket()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-164538"></a>

## FSwarmCommentsAPI::FAuthTicket::FAuthTicket

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 74 · prototype

```
FSwarmCommentsAPI::FAuthTicket::FAuthTicket(const FString & Username,const FString & Password)
```

[Разбор связанной реализации](symbols-0165.md#sym-164494)

<a id="sym-164539"></a>

## FSwarmCommentsAPI::FAuthTicket::FAuthTicket

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 75 · prototype

```
FSwarmCommentsAPI::FAuthTicket::FAuthTicket(FStringView TicketString)
```

[Разбор связанной реализации](symbols-0165.md#sym-164495)

<a id="sym-164540"></a>

## FSwarmCommentsAPI::FAuthTicket::operator FString

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 76 · prototype

```
FSwarmCommentsAPI::FAuthTicket::operator FString() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164496)

<a id="sym-164541"></a>

## FSwarmCommentsAPI::FAuthTicket::IsValid

Plugins/Editor/ChangelistReview/Source/Private/FSwarmCommentsAPI.h, строка 77 · prototype

```
bool FSwarmCommentsAPI::FAuthTicket::IsValid() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164497)

<a id="sym-164542"></a>

## UE::DiffControl::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 35 · prototype

```
UE::DiffControl::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCommentPosted,const FReviewComment &)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCommentPosted,const FReviewComment &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-164543"></a>

## FChangelistFileData::GetIconClass

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 53 · function

```
const UClass * FChangelistFileData::GetIconClass()
```

AST · строки 53–74

```
56 Если (!CachedIconClass.IsSet())
58   Записывает в CachedIconClass значение nullptr
59   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
60   Объявляет — const FString TempPackageName = FPackagePath::FromLocalPath(ReviewFileTempPath).GetPackageName();
61   Если (!TempPackageName.IsEmpty())
63     Объявляет — TArray<FAssetData> OutAssetData;
64     Вызывает AssetRegistryModule.Get().GetAssetsByPackageName(*TempPackageName, OutAssetData)
66     Если (OutAssetData.Num() > 0)
68       Записывает в CachedIconClass значение FClassIconFinder::GetIconClassForAssetData(OutAssetData[0])
73 Возвращает CachedIconClass.GetValue()
```

<a id="sym-164544"></a>

## SSourceControlReview::Construct

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 76 · function

```
void SSourceControlReview::Construct(const FArguments & InArgs)
```

AST · строки 76–309

```
78 Объявляет — const FString ProjectName = FApp::GetProjectName();
79 Вызывает ensureAlwaysMsgf((!ProjectName.IsEmpty()), TEXT("BlueprintReviewTool - Unable to get ProjectName"))
81 Объявляет — const static FSlateRoundedBoxBrush RecessedBrush(FStyleColors::Recessed, CoreStyleConstants::InputFocusRadius);
82 Объявляет — const static FEditableTextBoxStyle InfoWidgetStyle = FEditableTextBoxStyle(FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .SetBackgroundImageNormal(RecessedBrush) .SetBackgroundImageHovered(RecessedBrush) .SetBackgroundImageFocused(RecessedBrush) .SetBackgroundImageReadOnly(RecessedBrush);
89 Объявляет — const static FMargin InfoWidgetMargin(4.f, 2.f, 4.f, 8.f);
91 Записывает в CommentsAPI значение FSwarmCommentsAPI::TryConnect()
93 Вызывает LoadCLHistory()
95 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) .Padding(10.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ChangelistInfoWidget, SGridPanel) .FillColumn(1, 1.f) // Changelist +SGridPanel::Slot(0,0) .Padding(InfoWidgetMargin) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ChangelistNumber", "Changelist")) .Font(FStyleFonts::Get().Normal) ] +SGridPanel::Slot(1,0) .Padding(4.f, 0.f, 4.f, 8.f) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) .AutoWidth() [ SAssignNew(ChangelistNumComboBox, SComboBox<TSharedPtr<FChangelistLightInfo>>) .OptionsSource(&CLHistory) .IsEnabled(this, &SSourceControlReview::IsSourceControlActive) .OnGenerateWidget(this, &SSourceControlReview::MakeCLComboOption) .OnSelectionChanged(this, &SSourceControlReview::OnCLComboSelection) .ContentPadding(0.f) .Content() [ SAssignNew(ChangelistNumText, SEditableText) .Font(FStyleFonts::Get().Normal) .MinDesiredWidth(55.f) .Justification(ETextJustify::Center) .IsEnabled(this, &SSourceControlReview::IsSourceControlActive) .OnTextCommitted(this, &SSourceControlReview::OnChangelistNumCommitted) .OnTextChanged(this, &SSourceControlReview::OnChangelistNumChanged) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .HAlign(HAlign_Center) .IsEnabled(this, &SSourceControlReview::IsSourceControlActive) .OnClicked(this, &SSourceControlReview::OnLoadChangelistClicked) .ToolTipText(this, &SSourceControlReview::LoadChangelistTooltip) [ SNew(STextBlock) .Text(LOCTEXT("LoadChangelistText", "Load")) .Font(FStyleFonts::Get().Normal) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .Visibility(this, &SSourceControlReview::EnableCommentsButtonVisibility) .OnClicked(this, &SSourceControlReview::OnEnableCommentsButtonClicked) .ToolTipText(LOCTEXT("EnableCommentsTooltip", "Create a swarm review to store comments")) [ SNew(STextBlock) .Text(LOCTEXT("EnableComments", "Enable Comments")) .Font(FStyleFonts::Get().Normal) ] ] ] // Author +SGridPanel::Slot(0,1) .Padding(InfoWidgetMargin) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ChangelistAuthor", "Author")) .Font(FStyleFonts::Get().Normal) ] +SGridPanel::Slot(1,1) .Padding(4.f, 0.f, 4.f, 8.f) .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .Text_Lambda([this]{return CurrentChangelistInfo.Author;}) .IsReadOnly(true) .Style(&InfoWidgetStyle) ] // Path +SGridPanel::Slot(0,2) .Padding(InfoWidgetMargin) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ChangelistPath", "Path")) .Font(FStyleFonts::Get().Normal) ] +SGridPanel::Slot(1,2) .Padding(4.f, 0.f, 4.f, 8.f) .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .Text_Lambda([this] { return CurrentChangelistInfo.SharedPath.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("CLPath", "{0}/..."), CurrentChangelistInfo.SharedPath); }) .IsReadOnly(true) .Style(&InfoWidgetStyle) ] // Status +SGridPanel::Slot(0,3) .Padding(InfoWidgetMargin) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ChangelistStatus", "Status")) .Font(FStyleFonts::Get().Normal) ] +SGridPanel::Slot(1,3) .Padding(4.f, 0.f, 4.f, 8.f) .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .Text_Lambda([this]{return CurrentChangelistInfo.Status;}) .IsReadOnly(true) .Style(&InfoWidgetStyle) ] // Description +SGridPanel::Slot(0,4) .Padding(InfoWidgetMargin) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ChangelistDescription", "Description")) .Font(FStyleFonts::Get().Normal) ] +SGridPanel::Slot(1,4) .Padding(InfoWidgetMargin) .HAlign(HAlign_Fill) [ SNew(SBox) .MaxDesiredHeight(147.f) .MinDesiredHeight(147.f) [ SNew(SMultiLineEditableTextBox) .Text_Lambda([this]{return CurrentChangelistInfo.Description;}) .AutoWrapText(true) .IsReadOnly(true) .Style(&InfoWidgetStyle) ] ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) [ SAssignNew(ChangelistEntriesWidget, SListView<TSharedPtr<FChangelistFileData>>) .ListItemsSource(&ChangelistFiles) .OnGenerateRow(this, &SSourceControlReview::OnGenerateFileRow) .HeaderRow( SNew(SHeaderRow) +HeaderColumn(ColumnIds::Status) +HeaderColumn(ColumnIds::File) +HeaderColumn(ColumnIds::Tools) ) ] +SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 98.f) .HAlign(HAlign_Center) .AutoHeight() [ SAssignNew(EnterChangelistTextBlock, STextBlock) .Visibility(EVisibility::Visible) .ColorAndOpacity(FStyleColors::AccentGray) .Text(LOCTEXT("EnterChangelistText", "Enter a Changelist number above to search")) ] +SVerticalBox::Slot() .Padding(0.f, 10.f) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .AutoHeight() [ SAssignNew(LoadingTextBlock, STextBlock) .Visibility(EVisibility::Collapsed) .Text(LOCTEXT("LoadingText", "Loading...")) .Font(FStyleFonts::Get().Large) ] +SVerticalBox::Slot() .Padding(0.f, 15.f) .AutoHeight() [ SAssignNew(LoadingProgressBar, SProgressBar) .Visibility(EVisibility::Collapsed) .Percent(1.f) ] ] ]
```

<a id="sym-164545"></a>

## SSourceControlReview::Construct::__anon80e059010102

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 190 · function

```
SSourceControlReview::Construct::__anon80e059010102
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает CurrentChangelistInfo.Author
```

<a id="sym-164546"></a>

## SSourceControlReview::Construct::__anon80e059010202

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 210 · function

```
SSourceControlReview::Construct::__anon80e059010202
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Возвращает CurrentChangelistInfo.SharedPath.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("CLPath", "{0}/..."), CurrentChangelistInfo.SharedPath)
```

<a id="sym-164547"></a>

## SSourceControlReview::Construct::__anon80e059010302

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 231 · function

```
SSourceControlReview::Construct::__anon80e059010302
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this]
231 Возвращает CurrentChangelistInfo.Status
```

<a id="sym-164548"></a>

## SSourceControlReview::Construct::__anon80e059010402

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 254 · function

```
SSourceControlReview::Construct::__anon80e059010402
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [this]
254 Возвращает CurrentChangelistInfo.Description
```

<a id="sym-164549"></a>

## SSourceControlReview::~SSourceControlReview

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 311 · function

```
SSourceControlReview::~SSourceControlReview()
```

AST · строки 311–318

```
313 Если (GetChangelistDetailsCommand)
315   Вызывает ISourceControlModule::Get().GetProvider().CancelOperation(GetChangelistDetailsCommand.ToSharedRef())
316   Вызывает GetChangelistDetailsCommand.Reset()
```

<a id="sym-164550"></a>

## SSourceControlReview::LoadChangelist

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 320 · function

```
void SSourceControlReview::LoadChangelist(const FString & Changelist)
```

AST · строки 320–346

```
322 Если (!IsLoading())
324   Вызывает SetLoading(true)
326 Иначе
328   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("ReviewChangelistTool", "ChangelistError", "Changelist is already loading"))
329   Завершает вызов без значения
332 Вызывает ChangelistFiles.Empty()
333 Вызывает GlobalReviewComments.Empty()
334 Вызывает FileReviewComments.Empty()
335 Вызывает TempLocalPathToDepotPath.Empty()
336 Вызывает ReviewTopic.Reset()
339 Записывает в GetChangelistDetailsCommand значение ISourceControlOperation::Create<FGetChangelistDetails>()
340 Вызывает GetChangelistDetailsCommand->SetChangelistNumber(Changelist)
342 Вызывает ISourceControlModule::Get().GetProvider().Execute( GetChangelistDetailsCommand.ToSharedRef(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &SSourceControlReview::OnGetChangelistDetails, Changelist))
```

<a id="sym-164551"></a>

## SSourceControlReview::OpenChangelist

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 348 · function

```
bool SSourceControlReview::OpenChangelist(const FString & Changelist)
```

AST · строки 348–356

```
350 Если (ChangelistNumText)
352   Вызывает ChangelistNumText->SetText(FText::FromString(Changelist))
354 Вызывает LoadChangelist(Changelist)
355 Возвращает IsLoading()
```

<a id="sym-164552"></a>

## SSourceControlReview::GetReviewCommentsForFile

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 358 · function

```
const TArray<FReviewComment> * SSourceControlReview::GetReviewCommentsForFile(const FString & FilePath)
```

AST · строки 358–361

```
360 Возвращает FileReviewComments.Find(AsDepotPath(FilePath))
```

<a id="sym-164553"></a>

## SSourceControlReview::UpdateReviewComments

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 363 · function

```
void SSourceControlReview::UpdateReviewComments()
```

AST · строки 363–370

```
365 Если (bReviewCommentsDirty && CommentsAPI && ReviewTopic)
367   Вызывает CommentsAPI->GetComments(ReviewTopic.GetValue(), FSwarmCommentsAPI::OnGetCommentsComplete::CreateRaw(this, &SSourceControlReview::OnGetReviewComments))
368   Записывает в bReviewCommentsDirty значение false
```

<a id="sym-164554"></a>

## SSourceControlReview::PostComment

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 372 · function

```
void SSourceControlReview::PostComment(FReviewComment & Comment)
```

AST с фрагментами · строки 372–403

```
374 Если (!CommentsAPI)
376   Завершает вызов без значения
379 Записывает в bReviewCommentsDirty значение true
382 Если (Comment.Context.File.IsSet())
384   Объявляет — FString& Path = Comment.Context.File.GetValue();
385   Записывает в Path значение AsDepotPath(Path)
388 Записывает в Comment.Topic значение ReviewTopic
389 Вызывает CommentsAPI->PostComment(Comment, IReviewCommentAPI::OnPostCommentComplete::CreateLambda( [](const FReviewComment& Comment, const FString& ErrorMessage) { if (!ErrorMessage.IsEmpty()) { UE_LOGF(LogSourceControl, Error, "IReviewCommentsAPI::PostComment Error: %ls", *ErrorMessage) return; } // notify listeners that the comment successfully posted if (UE::DiffControl::GOnCommentPosted.IsBound()) { UE::DiffControl::GOnCommentPosted.Broadcast(Comment); } }))
```

<a id="sym-164555"></a>

## SSourceControlReview::PostComment::__anon80e059010502

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 391 · function

```
SSourceControlReview::PostComment::__anon80e059010502(const FReviewComment& Comment, const FString& ErrorMessage)
```

Лямбда AST с фрагментами · строки 391–402

```
390 Захват лямбды — []
392 Если (!ErrorMessage.IsEmpty())
394   Вызывает UE_LOGF(LogSourceControl, Error, "IReviewCommentsAPI::PostComment Error: %ls", *ErrorMessage)
398 Если (UE::DiffControl::GOnCommentPosted.IsBound())
400   Вызывает UE::DiffControl::GOnCommentPosted.Broadcast(Comment)
```

<a id="sym-164556"></a>

## SSourceControlReview::EditComment

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 405 · function

```
void SSourceControlReview::EditComment(FReviewComment & Comment)
```

AST с фрагментами · строки 405–430

```
407 Если (!CommentsAPI)
409   Завершает вызов без значения
412 Записывает в bReviewCommentsDirty значение true
415 Если (Comment.Context.File.IsSet())
417   Объявляет — FString& Path = Comment.Context.File.GetValue();
418   Записывает в Path значение AsDepotPath(Path)
421 Записывает в Comment.Topic значение ReviewTopic
422 Вызывает CommentsAPI->EditComment(Comment, IReviewCommentAPI::OnEditCommentComplete::CreateLambda( [](const FReviewComment& Comment, const FString& ErrorMessage) { if (!ErrorMessage.IsEmpty()) { UE_LOGF(LogSourceControl, Error, "IReviewCommentsAPI::EditComment Error: %ls", *ErrorMessage) } }))
```

<a id="sym-164557"></a>

## SSourceControlReview::EditComment::__anon80e059010602

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 424 · function

```
SSourceControlReview::EditComment::__anon80e059010602(const FReviewComment& Comment, const FString& ErrorMessage)
```

Лямбда AST с фрагментами · строки 424–429

```
423 Захват лямбды — []
425 Если (!ErrorMessage.IsEmpty())
427   Вызывает UE_LOGF(LogSourceControl, Error, "IReviewCommentsAPI::EditComment Error: %ls", *ErrorMessage)
```

<a id="sym-164558"></a>

## SSourceControlReview::GetReviewerUsername

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 432 · function

```
FString SSourceControlReview::GetReviewerUsername() const
```

AST · строки 432–435

```
434 Возвращает CommentsAPI? CommentsAPI->GetUsername() : FString{}
```

<a id="sym-164559"></a>

## SSourceControlReview::IsFileInReview

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 437 · function

```
bool SSourceControlReview::IsFileInReview(const FString & File) const
```

AST · строки 437–469

```
440 Если (!CommentsAPI || !ReviewTopic.IsSet() || IsLoading())
442   Возвращает false
445 Объявляет — FString Path = File;
446 Если (!Path.StartsWith(TEXT("//")))
449   Записывает в Path значение FPaths::ConvertRelativePathToFull(Path)
450   Вызывает FPaths::NormalizeFilename(Path)
451   Возвращает TempLocalPathToDepotPath.Find(Path) != nullptr
455 Если (FileReviewComments.Find(Path))
457   Возвращает true
461 Перебор — for (const TSharedPtr<FChangelistFileData>& FileData : ChangelistFiles)
463   Если (FileData->AssetDepotPath == Path)
465     Возвращает true
468 Возвращает false
```

<a id="sym-164560"></a>

## SSourceControlReview::AsDepotPath

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 471 · function

```
FString SSourceControlReview::AsDepotPath(const FString & FilePath)
```

AST · строки 471–484

```
473 Если (!FilePath.StartsWith(TEXT("//")))
475   Объявляет — FString LocalPath = FPaths::ConvertRelativePathToFull(FilePath);
476   Вызывает FPaths::NormalizeFilename(LocalPath)
477   Если (const FString* DepotPath = TempLocalPathToDepotPath.Find(LocalPath))
479     Возвращает *DepotPath
481   Возвращает {}
483 Возвращает FilePath
```

<a id="sym-164561"></a>

## SSourceControlReview::CommitTempChangelistNumToHistory

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 486 · function

```
void SSourceControlReview::CommitTempChangelistNumToHistory()
```

AST с фрагментами · строки 486–509

```
488 Если (bUncommittedChangelistNum)
491   Записывает в check(!CLHistory.IsEmpty()) // temp cl nums are missing an author and description. we have that now so let's provide it.
		// annoyingly the SComboBox doesn't visually update unless the shared pointer is different so we have to reallocate it :( CLHistory[0] значение MakeShared<FChangelistLightInfo>(CLHistory[0]->Number, CurrentChangelistInfo.Author, CurrentChangelistInfo.Description)
498   Цикл — for(int32 I = 1; I < CLHistory.Num(); ++I)
500     Если (CLHistory[I]->Number.EqualTo(CLHistory[0]->Number))
502       Вызывает CLHistory.RemoveAt(I)
503       Выходит из ближайшего цикла или switch — break;
506   Вызывает ChangelistNumComboBox->RefreshOptions()
507   Записывает в bUncommittedChangelistNum значение false
```

<a id="sym-164562"></a>

## SSourceControlReview::RemoveUncommittedChangelistNumFromHistory

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 511 · function

```
void SSourceControlReview::RemoveUncommittedChangelistNumFromHistory()
```

AST с фрагментами · строки 511–521

```
513 Если (bUncommittedChangelistNum)
516   Вызывает check(!CLHistory.IsEmpty()) CLHistory.RemoveAt(0)
519   Записывает в bUncommittedChangelistNum значение false
```

<a id="sym-164563"></a>

## SSourceControlReview::IncrementItemsLoaded

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 523 · function

```
void SSourceControlReview::IncrementItemsLoaded()
```

AST · строки 523–531

```
525 Операция — NumItemsLoaded++
526 Вызывает LoadingProgressBar->SetPercent(NumItemsToLoad ? static_cast<float>(NumItemsLoaded) / static_cast<float>(NumItemsToLoad) : 1.f)
527 Если (NumItemsToLoad == NumItemsLoaded)
529   Вызывает OnLoadComplete()
```

<a id="sym-164564"></a>

## SSourceControlReview::OnGetChangelistDetails

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 533 · function

```
void SSourceControlReview::OnGetChangelistDetails(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult,FString Changelist)
```

AST · строки 533–677

```
536 Если (InResult == ECommandResult::Cancelled)
538   Завершает вызов без значения
541 Объявляет — const TSharedRef<FGetChangelistDetails, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetChangelistDetails>(InOperation);
542 Объявляет — const TArray<TMap<FString, FString>>& Record = Operation->GetChangelistDetails();
544 Если (!IsChangelistRecordValid(Record))
546   Вызывает RemoveUncommittedChangelistNumFromHistory()
547   Вызывает SetLoading(false)
548   Завершает вызов без значения
551 Объявляет — const TMap<FString, FString>& ChangelistRecord = Record[ReviewHelpers::RecordIndex];
554 Записывает в NumItemsToLoad значение 0
556 Записывает в NumItemsLoaded значение 0
560 Объявляет — uint32 RecordFileIndex = 0;
562 Объявляет — FString RecordFileIndexStr = LexToString(RecordFileIndex);
564 Объявляет — FString RecordFileMapKey = ReviewHelpers::FileDepotKey + RecordFileIndexStr;
566 Объявляет — FString RecordRevisionMapKey = ReviewHelpers::FileRevisionKey + RecordFileIndexStr;
568 Объявляет — FString RecordActionMapKey = ReviewHelpers::FileActionKey + RecordFileIndexStr;
569 Объявляет — const bool bIsShelved = ChangelistRecord[ReviewHelpers::ChangelistStatusKey] == ReviewHelpers::ChangelistPendingStatusKey;
571 Вызывает SetChangelistInfo(ChangelistRecord, Changelist)
572 Вызывает CommitTempChangelistNumToHistory()
573 Вызывает SaveCLHistory()
575 Если (CommentsAPI)
577   Обновляет NumItemsToLoad операцией += с 2
578   Если (ChangelistRecord[ReviewHelpers::AuthorKey] == TEXT("swarm"))
581     Вызывает OnGetReviewTopic(FReviewTopic{Changelist, EReviewTopicType::Review}, {})
583   Иначе
586     Вызывает CommentsAPI->GetReviewTopicForCL(Changelist, FSwarmCommentsAPI::OnGetReviewTopicForCLComplete::CreateRaw(this, &SSourceControlReview::OnGetReviewTopic))
591 Цикл с условием — while (ChangelistRecord.Contains(RecordFileMapKey) && ChangelistRecord.Contains(RecordRevisionMapKey))
593   Объявляет — const FString &FileDepotPath = ChangelistRecord[RecordFileMapKey];
595   Объявляет — const int32 AssetRevision = FCString::Atoi(*ChangelistRecord[RecordRevisionMapKey]);
597   Объявляет — TSharedPtr<FChangelistFileData> ChangelistFileData = MakeShared<FChangelistFileData>();
599   Записывает в ChangelistFileData->AssetName значение FPaths::GetBaseFilename(FileDepotPath, true)
600   Записывает в ChangelistFileData->ReviewFileRevisionNum значение ChangelistRecord[RecordRevisionMapKey]
602   Записывает в ChangelistFileData->ReviewFileDateTime значение FDateTime(1970, 1, 1, 0, 0, 0, 0) + FTimespan::FromSeconds(FCString::Atoi(*ChangelistRecord[ReviewHelpers::TimeKey]))
603   Записывает в ChangelistFileData->ChangelistNum значение FCString::Atoi(*Changelist)
606   Записывает в ChangelistFileData->ChangelistState значение bIsShelved ? EChangelistState::Pending : EChangelistState::Submitted
609   Записывает в ChangelistFileData->AssetDepotPath значение FileDepotPath
610   Записывает в ChangelistFileData->AssetFilePath значение AsAssetPath(ChangelistFileData->AssetDepotPath)
611   Записывает в ChangelistFileData->RelativeFilePath значение TrimSharedPath(ChangelistRecord[RecordFileMapKey])
613   Вызывает SetFileSourceControlAction(ChangelistFileData, ChangelistRecord[RecordActionMapKey])
615   Объявляет — const int32 PreviousAssetRevision = bIsShelved && (ChangelistFileData->FileSourceControlAction == ESourceControlAction::Delete || ChangelistFileData->FileSourceControlAction == ESourceControlAction::Edit) ? AssetRevision : AssetRevision - 1;
616   Записывает в ChangelistFileData->PreviousFileRevisionNum значение FString::FromInt(PreviousAssetRevision)
618   Объявляет — TWeakPtr<SSourceControlReview> WeakReviewWidget = SharedThis(this);
619   Объявляет — const auto GetFileCommandResponse = [WeakReviewWidget, ChangelistFileData](const FSourceControlOperationRef& InOperation, ECommandResult::Type InResult, FString* OutFilePath) { if (WeakReviewWidget.IsValid()) { const TSharedRef<FGetFile, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetFile>(InOperation); *OutFilePath = Operation->GetOutPackageFilename(); WeakReviewWidget.Pin()->OnGetFileFromSourceControl(ChangelistFileData); } };
628   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
631   Если (ChangelistFileData->FileSourceControlAction != ESourceControlAction::Delete)
633     Операция — NumItemsToLoad++
635     Объявляет — TSharedRef<FGetFile> GetFileToReviewCommand = ISourceControlOperation::Create<FGetFile>(Changelist, ChangelistFileData->ReviewFileRevisionNum, ChangelistRecord[RecordFileMapKey], bIsShelved);
637     Вызывает SourceControlProvider.Execute(GetFileToReviewCommand, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda(GetFileCommandResponse, &ChangelistFileData->ReviewFileTempPath))
640   Если (ChangelistFileData->FileSourceControlAction != ESourceControlAction::Add && ChangelistFileData->FileSourceControlAction != ESourceControlAction::Branch)
642     Операция — NumItemsToLoad++
647     Объявляет — FString PrevRevisionDepotPath = FString::Format(TEXT("{0}#{1}"), {ChangelistFileData->AssetDepotPath, ChangelistFileData->PreviousFileRevisionNum});
648     Объявляет — TSharedRef<FGetSourceControlRevisionInfo> GetSourceControlRevisionInfo = ISourceControlOperation::Create<FGetSourceControlRevisionInfo>();
649     Вызывает SourceControlProvider.Execute(GetSourceControlRevisionInfo, PrevRevisionDepotPath, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [ChangelistFileData](const FSourceControlOperationRef& InOperation, ECommandResult::Type InResult) { const TSharedRef<FGetSourceControlRevisionInfo> Operation = StaticCastSharedRef<FGetSourceControlRevisionInfo>(InOperation); ChangelistFileData->PreviousFileDateTime = Operation->GetDateTime(); ChangelistFileData->PreviousChangelistNum = FCString::Atoi(*Operation->GetChangelist()); }))
658     Объявляет — TSharedRef<FGetFile> GetPreviousFileCommand = ISourceControlOperation::Create<FGetFile>(Changelist, ChangelistFileData->PreviousFileRevisionNum, ChangelistRecord[RecordFileMapKey], false);
660     Вызывает SourceControlProvider.Execute(GetPreviousFileCommand, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda(GetFileCommandResponse, &ChangelistFileData->PreviousFileTempPath))
665   Операция — RecordFileIndex++
666   Записывает в RecordFileIndexStr значение LexToString(RecordFileIndex)
667   Записывает в RecordFileMapKey значение ReviewHelpers::FileDepotKey + RecordFileIndexStr
668   Записывает в RecordRevisionMapKey значение ReviewHelpers::FileRevisionKey + RecordFileIndexStr
669   Записывает в RecordActionMapKey значение ReviewHelpers::FileActionKey + RecordFileIndexStr
673 Если (NumItemsToLoad == 0)
675   Вызывает SetLoading(false)
```

<a id="sym-164565"></a>

## SSourceControlReview::OnGetChangelistDetails::__anon80e059010702

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 620 · function

```
SSourceControlReview::OnGetChangelistDetails::__anon80e059010702(const FSourceControlOperationRef& InOperation, ECommandResult::Type InResult, FString* OutFilePath)
```

Лямбда AST · строки 620–627

```
619 Захват лямбды — [WeakReviewWidget, ChangelistFileData]
621 Если (WeakReviewWidget.IsValid())
623   Объявляет — const TSharedRef<FGetFile, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetFile>(InOperation);
624   Записывает в *OutFilePath значение Operation->GetOutPackageFilename()
625   Вызывает WeakReviewWidget.Pin()->OnGetFileFromSourceControl(ChangelistFileData)
```

<a id="sym-164566"></a>

## SSourceControlReview::OnGetChangelistDetails::__anon80e059010802

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 651 · function

```
SSourceControlReview::OnGetChangelistDetails::__anon80e059010802(const FSourceControlOperationRef& InOperation, ECommandResult::Type InResult)
```

Лямбда AST · строки 651–655

```
650 Захват лямбды — [ChangelistFileData]
652 Объявляет — const TSharedRef<FGetSourceControlRevisionInfo> Operation = StaticCastSharedRef<FGetSourceControlRevisionInfo>(InOperation);
653 Записывает в ChangelistFileData->PreviousFileDateTime значение Operation->GetDateTime()
654 Записывает в ChangelistFileData->PreviousChangelistNum значение FCString::Atoi(*Operation->GetChangelist())
```

<a id="sym-164567"></a>

## SSourceControlReview::OnGetReviewTopic

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 680 · function

```
void SSourceControlReview::OnGetReviewTopic(const FReviewTopic & Topic,const FString & ErrorMessage)
```

AST · строки 680–712

```
682 Если (!ErrorMessage.IsEmpty())
685   Если (ErrorMessage != TEXT("Review Not Found"))
687     Вызывает UE_LOGF(LogSourceControl, Error, "IReviewCommentsAPI::GetReviewTopicForCL Error: %ls", *ErrorMessage)
691   Вызывает IncrementItemsLoaded()
692   Вызывает IncrementItemsLoaded()
693   Завершает вызов без значения
695 Иначе
697   Записывает в ReviewTopic значение Topic
699 Вызывает IncrementItemsLoaded()
701 Если (CommentsAPI)
703   Вызывает CommentsAPI->GetComments(ReviewTopic.GetValue(), FSwarmCommentsAPI::OnGetCommentsComplete::CreateRaw(this, &SSourceControlReview::OnInitReviewComments))
707 Вызывает ChangelistInfoWidget.Get()->RegisterActiveTimer(3.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { UpdateReviewComments(); return EActiveTimerReturnType::Continue; }))
```

<a id="sym-164568"></a>

## SSourceControlReview::OnGetReviewTopic::__anon80e059010902

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 708 · function

```
SSourceControlReview::OnGetReviewTopic::__anon80e059010902(double, float)
```

Лямбда AST · строки 708–711

```
707 Захват лямбды — [this]
709 Вызывает UpdateReviewComments()
710 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-164569"></a>

## SSourceControlReview::OnGetReviewComments

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 714 · function

```
void SSourceControlReview::OnGetReviewComments(const TArray<FReviewComment> & Comments,const FString & ErrorMessage)
```

AST с фрагментами · строки 714–736

```
716 Записывает в bReviewCommentsDirty значение false
717 Если (!ErrorMessage.IsEmpty())
719   Вызывает UE_LOGF(LogSourceControl, Error, "IReviewCommentsAPI::GetComments Error: %ls", *ErrorMessage)
723 Вызывает FileReviewComments.Empty()
724 Вызывает GlobalReviewComments.Empty()
725 Перебор — for (const FReviewComment& Comment : Comments)
727   Если (Comment.Context.File.IsSet())
729     Объявляет — const FString& File = Comment.Context.File.GetValue();
730     Объявляет — TArray<FReviewComment>& FileComments = FileReviewComments.FindOrAdd(File);
731     Вызывает FileComments.Add(Comment)
732     Переходит к следующей итерации — continue;
734   Вызывает GlobalReviewComments.Add(Comment)
```

<a id="sym-164570"></a>

## SSourceControlReview::OnInitReviewComments

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 738 · function

```
void SSourceControlReview::OnInitReviewComments(const TArray<FReviewComment> & Comments,const FString & ErrorMessage)
```

AST · строки 738–742

```
740 Вызывает OnGetReviewComments(Comments, ErrorMessage)
741 Вызывает IncrementItemsLoaded()
```

<a id="sym-164571"></a>

## SSourceControlReview::OnGetFileFromSourceControl

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 744 · function

```
void SSourceControlReview::OnGetFileFromSourceControl(TSharedPtr<FChangelistFileData> ChangelistFileData)
```

AST · строки 744–760

```
746 Если (ChangelistFileData && ChangelistFileData->IsDataValidForEntry())
748   Вызывает ChangelistFiles.Add(ChangelistFileData)
749   Если (!ChangelistFileData->ReviewFileTempPath.IsEmpty())
751     Вызывает TempLocalPathToDepotPath.Add(ChangelistFileData->ReviewFileTempPath, ChangelistFileData->AssetDepotPath)
753   Если (!ChangelistFileData->PreviousFileTempPath.IsEmpty())
755     Вызывает TempLocalPathToDepotPath.Add(ChangelistFileData->PreviousFileTempPath, ChangelistFileData->AssetDepotPath)
759 Вызывает IncrementItemsLoaded()
```

<a id="sym-164572"></a>

## SSourceControlReview::OnLoadComplete

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 762 · function

```
void SSourceControlReview::OnLoadComplete()
```

AST · строки 762–796

```
764 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>( TEXT( "AssetRegistry" ) );
767 Вызывает FixupRedirectors()
769 Вызывает Algo::Sort(ChangelistFiles, [](const TSharedPtr<FChangelistFileData> &A, const TSharedPtr<FChangelistFileData> &B) { return A->RelativeFilePath < B->RelativeFilePath; })
774 Объявляет — TArray<FString> ChangelistFilePaths;
775 Перебор — for (const TSharedPtr<FChangelistFileData>& FileData : ChangelistFiles)
777   Если (FileData)
779     Вызывает ChangelistFilePaths.Add(FileData->ReviewFileTempPath)
783 Вызывает AssetRegistryModule.Get().ScanFilesSynchronous(ChangelistFilePaths)
786 Перебор — for (const TSharedPtr<FChangelistFileData>& FileData : ChangelistFiles)
788   Если (FileData)
790     Вызывает FileData->GetIconClass()
794 Вызывает ChangelistEntriesWidget->RebuildList()
795 Вызывает SetLoading(false)
```

<a id="sym-164573"></a>

## SSourceControlReview::OnLoadComplete::__anon80e059010a02

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 770 · function

```
SSourceControlReview::OnLoadComplete::__anon80e059010a02(const TSharedPtr<FChangelistFileData> &A, const TSharedPtr<FChangelistFileData> &B)
```

Лямбда AST · строки 770–772

```
769 Захват лямбды — []
771 Возвращает A->RelativeFilePath < B->RelativeFilePath
```

<a id="sym-164574"></a>

## SSourceControlReview::OnLoadChangelistClicked

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 798 · function

```
FReply SSourceControlReview::OnLoadChangelistClicked()
```

AST · строки 798–802

```
800 Вызывает LoadChangelist(ChangelistNumText->GetText().ToString())
801 Возвращает FReply::Handled()
```

<a id="sym-164575"></a>

## SSourceControlReview::IsSourceControlActive

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 804 · function

```
bool SSourceControlReview::IsSourceControlActive() const
```

AST · строки 804–807

```
806 Возвращает FModuleManager::LoadModuleChecked<ISourceControlModule>("SourceControl").IsEnabled()
```

<a id="sym-164576"></a>

## SSourceControlReview::LoadChangelistTooltip

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 809 · function

```
FText SSourceControlReview::LoadChangelistTooltip() const
```

AST · строки 809–816

```
811 Если (IsSourceControlActive())
813   Возвращает LOCTEXT("LoadChangelistTooltip", "Load Changelist")
815 Возвращает LOCTEXT("LoadChangelistInactive", "Enable Revision Control to load changelist")
```

<a id="sym-164577"></a>

## SSourceControlReview::OnChangelistNumChanged

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 818 · function

```
void SSourceControlReview::OnChangelistNumChanged(const FText & Text)
```

AST · строки 818–863

```
820 Объявляет — const FString& Data = Text.ToString();
825 Объявляет — int32 BestMatchBegin = 0;
826 Объявляет — int32 BestMatchLen = 0;
828 Объявляет — FRegexMatcher RegexMatcher(FRegexPattern(TEXT("\\d+")), Data);
829 Цикл с условием — while(RegexMatcher.FindNext())
831   Объявляет — const int32 MatchBegin = RegexMatcher.GetMatchBeginning();
832   Объявляет — const int32 MatchLen = RegexMatcher.GetMatchEnding() - MatchBegin;
834   Если (MatchLen > BestMatchLen)
836     Записывает в BestMatchBegin значение MatchBegin
837     Записывает в BestMatchLen значение MatchLen
841 Объявляет — const FText ValidText = FText::FromString(Data.Mid(BestMatchBegin, BestMatchLen));
842 Вызывает ChangelistNumText->SetText(ValidText)
844 Объявляет — const TSharedPtr<FChangelistLightInfo> ChangelistLightInfo = MakeShared<FChangelistLightInfo>(ValidText);
845 Если (!bUncommittedChangelistNum || CLHistory.IsEmpty())
847   Записывает в bUncommittedChangelistNum значение true
848   Если (CLHistory.Num() > 5)
850     Вызывает CLHistory.Pop()
852   Вызывает CLHistory.Insert(ChangelistLightInfo, 0)
854 Иначе
856   Записывает в CLHistory[0] значение ChangelistLightInfo
858 Вызывает ChangelistNumComboBox->RefreshOptions()
859 Если (ChangelistNumComboBox->GetSelectedItem() != CLHistory[0])
861   Вызывает ChangelistNumComboBox->SetSelectedItem(CLHistory[0])
```

<a id="sym-164578"></a>

## SSourceControlReview::OnChangelistNumCommitted

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 865 · function

```
void SSourceControlReview::OnChangelistNumCommitted(const FText & Text,ETextCommit::Type CommitMethod)
```

AST · строки 865–871

```
867 Если (CommitMethod == ETextCommit::OnEnter)
869   Вызывает LoadChangelist(Text.ToString())
```

<a id="sym-164579"></a>

## SSourceControlReview::OnEnableCommentsButtonClicked

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 873 · function

```
FReply SSourceControlReview::OnEnableCommentsButtonClicked()
```

AST · строки 873–881

```
875 Если (CommentsAPI)
877   Обновляет NumItemsToLoad операцией += с 2
878   Вызывает CommentsAPI->GetOrCreateReviewTopicForCL(CurrentChangelistInfo.ChangelistNum, FSwarmCommentsAPI::OnGetReviewTopicForCLComplete::CreateRaw(this, &SSourceControlReview::OnGetReviewTopic))
880 Возвращает FReply::Handled()
```

<a id="sym-164580"></a>

## SSourceControlReview::EnableCommentsButtonVisibility

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 883 · function

```
EVisibility SSourceControlReview::EnableCommentsButtonVisibility() const
```

AST · строки 883–890

```
885 Если (!CurrentChangelistInfo.ChangelistNum.IsEmpty() && CommentsAPI && !ReviewTopic.IsSet() && !IsLoading())
887   Возвращает EVisibility::Visible
889 Возвращает EVisibility::Collapsed
```

<a id="sym-164581"></a>

## SSourceControlReview::MakeCLComboOption

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 892 · function

```
TSharedRef<SWidget> SSourceControlReview::MakeCLComboOption(TSharedPtr<FChangelistLightInfo> Item) const
```

AST · строки 892–908

```
894 Объявляет — FText Text;
895 Если (!Item->Author.IsEmpty())
897   Записывает в Text значение FText::Format(LOCTEXT("CLComboOption", "{0} - {1}"), Item->Number, Item->Author)
899 Иначе
901   Записывает в Text значение Item->Number
905 Возвращает SNew(STextBlock) .Text(Text) .ToolTipText(Item->Description)
```

<a id="sym-164582"></a>

## SSourceControlReview::OnCLComboSelection

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 910 · function

```
void SSourceControlReview::OnCLComboSelection(TSharedPtr<FChangelistLightInfo> Item,ESelectInfo::Type SelectInfo) const
```

AST · строки 910–916

```
912 Если (Item.IsValid() && SelectInfo != ESelectInfo::Direct)
914   Вызывает ChangelistNumText->SetText(Item->Number)
```

<a id="sym-164583"></a>

## SSourceControlReview::SaveCLHistory

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 918 · function

```
void SSourceControlReview::SaveCLHistory()
```

AST · строки 918–933

```
920 Объявляет — TArray<FString> Numbers;
921 Объявляет — TArray<FString> Authors;
922 Объявляет — TArray<FString> Descriptions;
923 Перебор — for(const TSharedPtr<FChangelistLightInfo>& Item : CLHistory)
925   Вызывает Numbers.Add(Item->Number.ToString())
926   Вызывает Authors.Add(Item->Author.ToString())
927   Вызывает Descriptions.Add(Item->Description.ToString())
929 Вызывает GConfig->SetArray(TEXT("SourceControlReview"), TEXT("CLHistory.Numbers"), Numbers, GEditorPerProjectIni)
930 Вызывает GConfig->SetArray(TEXT("SourceControlReview"), TEXT("CLHistory.Authors"), Authors, GEditorPerProjectIni)
931 Вызывает GConfig->SetArray(TEXT("SourceControlReview"), TEXT("CLHistory.Descriptions"), Descriptions, GEditorPerProjectIni)
932 Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-164584"></a>

## SSourceControlReview::LoadCLHistory

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 935 · function

```
void SSourceControlReview::LoadCLHistory()
```

AST · строки 935–956

```
937 Объявляет — TArray<FString> Numbers;
938 Объявляет — TArray<FString> Authors;
939 Объявляет — TArray<FString> Descriptions;
940 Вызывает GConfig->GetArray(TEXT("SourceControlReview"), TEXT("CLHistory.Numbers"), Numbers, GEditorPerProjectIni)
941 Вызывает GConfig->GetArray(TEXT("SourceControlReview"), TEXT("CLHistory.Authors"), Authors, GEditorPerProjectIni)
942 Вызывает GConfig->GetArray(TEXT("SourceControlReview"), TEXT("CLHistory.Descriptions"), Descriptions, GEditorPerProjectIni)
943 Вызывает CLHistory.Empty()
944 Если (Numbers.Num() == Authors.Num() && Numbers.Num() == Descriptions.Num())
946   Цикл — for(int32 I = 0; I < Numbers.Num(); ++I)
948     Вызывает CLHistory.Add(MakeShared<FChangelistLightInfo>( FText::FromString(Numbers[I]), FText::FromString(Authors[I]), FText::FromString(Descriptions[I]) ))
```

<a id="sym-164585"></a>

## SSourceControlReview::SetLoading

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 958 · function

```
void SSourceControlReview::SetLoading(bool bInLoading)
```

AST · строки 958–973

```
960 Записывает в bChangelistLoading значение bInLoading
963 Вызывает LoadingProgressBar->SetVisibility(bInLoading? EVisibility::Visible : EVisibility::Collapsed)
964 Вызывает LoadingTextBlock->SetVisibility(bInLoading? EVisibility::Visible : EVisibility::Collapsed)
965 Если (bInLoading)
967   Вызывает EnterChangelistTextBlock->SetVisibility(EVisibility::Collapsed)
969 Иначе
969   Если (ChangelistFiles.IsEmpty())
971     Вызывает EnterChangelistTextBlock->SetVisibility(EVisibility::Visible)
```

<a id="sym-164586"></a>

## SSourceControlReview::IsLoading

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 975 · function

```
bool SSourceControlReview::IsLoading() const
```

AST · строки 975–978

```
977 Возвращает bChangelistLoading
```

<a id="sym-164587"></a>

## SSourceControlReview::IsChangelistRecordValid

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 980 · function

```
bool SSourceControlReview::IsChangelistRecordValid(const TArray<TMap<FString,FString>> & InRecord) const
```

AST · строки 980–1016

```
982 Если (InRecord.IsEmpty())
984   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistNotFoundError", "No record found for this changelist"))
985   Возвращает false
987 Если (InRecord.Num() > 1)
989   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistInvalidResponseFormat", "Invalid API response from Revision Control"))
990   Возвращает false
993 Объявляет — const TMap<FString, FString>& RecordMap = InRecord[ReviewHelpers::RecordIndex];
994 Если (!RecordMap.Contains(ReviewHelpers::ChangelistStatusKey))
996   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistMissingStatus", "Changelist is missing status information"))
997   Возвращает false
999 Если (!RecordMap.Contains(ReviewHelpers::AuthorKey))
1001   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistMissingAuthor", "Changelist is missing author information"))
1002   Возвращает false
1004 Если (!RecordMap.Contains(ReviewHelpers::DescriptionKey))
1006   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistMissingDescription", "Changelist is missing description information"))
1007   Возвращает false
1009 Если (!RecordMap.Contains(ReviewHelpers::TimeKey))
1011   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistMissingDate", "Changelist is missing date information"))
1012   Возвращает false
1015 Возвращает true
```

<a id="sym-164588"></a>

## SSourceControlReview::SetFileSourceControlAction

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1018 · function

```
void SSourceControlReview::SetFileSourceControlAction(TSharedPtr<FChangelistFileData> ChangelistFileData,const FString & SourceControlAction)
```

AST · строки 1018–1059

```
1020 Если (!ChangelistFileData.IsValid())
1022   Вызывает UE_LOGF(LogSourceControl, Error, "Unable to set revision control action information. No changelist file data")
1023   Завершает вызов без значения
1026 Если (SourceControlAction == FString(TEXT("add")))
1028   Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Add
1030 Иначе
1030   Если (SourceControlAction == FString(TEXT("edit")))
1032     Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Edit
1034   Иначе
1034     Если (SourceControlAction == FString(TEXT("delete")))
1036       Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Delete
1038     Иначе
1038       Если (SourceControlAction == FString(TEXT("branch")))
1040         Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Branch
1042       Иначе
1042         Если (SourceControlAction == FString(TEXT("integrate")))
1044           Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Integrate
1046         Иначе
1046           Если (SourceControlAction == FString(TEXT("move/delete")))
1048             Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Delete
1050           Иначе
1050             Если (SourceControlAction == FString(TEXT("move/add")))
1052               Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Add
1054             Иначе
1056               Вызывает UE_LOGF(LogSourceControl, Error, "Unable to parse revision control action information. '%ls' diff will not be shown", *ChangelistFileData->AssetName)
1057               Записывает в ChangelistFileData->FileSourceControlAction значение ESourceControlAction::Unset
```

<a id="sym-164589"></a>

## GetSharedBranchPath

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1061 · function

```
FString GetSharedBranchPath(const TMap<FString,FString> & InChangelistRecord)
```

AST · строки 1061–1099

```
1063 Объявляет — FString SharedBranchPath;
1064 Если (const FString* Found = InChangelistRecord.Find(ReviewHelpers::FileDepotKey + "0"))
1066   Записывает в SharedBranchPath значение *Found
1068 Иначе
1070   Возвращает FString()
1075 Объявляет — uint32 RecordFileIndex = 1;
1077 Объявляет — FString RecordFileMapKey = ReviewHelpers::FileDepotKey + LexToString(RecordFileIndex);
1078 Объявляет — int32 TrimIndex = SharedBranchPath.Len();
1079 Цикл с условием — while (const FString* Found = InChangelistRecord.Find(RecordFileMapKey))
1082   Объявляет — int32 CurrentIndex = 0;
1083   Записывает в TrimIndex значение FMath::Min(Found->Len(), TrimIndex)
1084   Цикл — for(; CurrentIndex < TrimIndex; ++CurrentIndex)
1086     Если (SharedBranchPath[CurrentIndex] != (*Found)[CurrentIndex])
1088       Выходит из ближайшего цикла или switch — break;
1091   Записывает в TrimIndex значение CurrentIndex
1094   Записывает в RecordFileMapKey значение ReviewHelpers::FileDepotKey + LexToString(++RecordFileIndex)
1097 Записывает в TrimIndex значение SharedBranchPath.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd, TrimIndex)
1098 Возвращает TrimIndex == INDEX_NONE ? FString() : SharedBranchPath.Left(TrimIndex)
```

<a id="sym-164590"></a>

## SSourceControlReview::SetChangelistInfo

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1101 · function

```
void SSourceControlReview::SetChangelistInfo(const TMap<FString,FString> & InChangelistRecord,const FString & ChangelistNum)
```

AST · строки 1101–1108

```
1103 Записывает в CurrentChangelistInfo.Author значение FText::FromString(InChangelistRecord[ReviewHelpers::AuthorKey])
1104 Записывает в CurrentChangelistInfo.Description значение FText::FromString(InChangelistRecord[ReviewHelpers::DescriptionKey])
1105 Записывает в CurrentChangelistInfo.Status значение FText::FromString(InChangelistRecord[ReviewHelpers::ChangelistStatusKey])
1106 Записывает в CurrentChangelistInfo.SharedPath значение FText::FromString(GetSharedBranchPath(InChangelistRecord))
1107 Записывает в CurrentChangelistInfo.ChangelistNum значение ChangelistNum
```

<a id="sym-164591"></a>

## SSourceControlReview::OnGenerateFileRow

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1110 · function

```
TSharedRef<ITableRow> SSourceControlReview::OnGenerateFileRow(TSharedPtr<FChangelistFileData> FileData,const TSharedRef<STableViewBase> & Table) const
```

AST · строки 1110–1115

```
1112 Возвращает SNew(SSourceControlReviewEntry, Table) .FileData(*FileData) .CommentsAPI(CommentsAPI)
```

<a id="sym-164592"></a>

## SSourceControlReview::TrimSharedPath

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1117 · function

```
FString SSourceControlReview::TrimSharedPath(FString FullCLPath) const
```

AST · строки 1117–1121

```
1119 Вызывает FullCLPath.RemoveFromStart(*CurrentChangelistInfo.SharedPath.ToString())
1120 Возвращает FullCLPath
```

<a id="sym-164593"></a>

## IsObjectRedirector

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1123 · function

```
bool IsObjectRedirector(FLinkerLoad * LinkerLoad,FStringView AssetName)
```

AST · строки 1123–1140

```
1126 Перебор — for (const FObjectExport& Export : LinkerLoad->ExportMap)
1128   Если (Export.ObjectName.ToString() == AssetName)
1130     Если (!Export.ClassIndex.IsImport())
1132       Возвращает false
1134     Объявляет — const int32 ClassIndex = Export.ClassIndex.ToImport();
1135     Объявляет — const FObjectImport& AssetClass = LinkerLoad->ImportMap[ClassIndex];
1136     Возвращает AssetClass.ObjectName == NAME_ObjectRedirector
1139 Возвращает false
```

<a id="sym-164594"></a>

## GetContentRelativePath

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1143 · function

```
FString GetContentRelativePath(FLinkerLoad * LinkerLoad)
```

AST · строки 1143–1170

```
1145 Перебор — for (const FObjectImport& Import : LinkerLoad->ImportMap)
1147   Если (Import.ClassName != NAME_Package)
1149     Переходит к следующей итерации — continue;
1152   Объявляет — const FString PackageName = Import.ObjectName.ToString();
1155   Если (PackageName.StartsWith(TEXT("/Script/"), ESearchCase::CaseSensitive))
1157     Переходит к следующей итерации — continue;
1162   Объявляет — const FRegexPattern Pattern(TEXT(R"((?:(?:^.*/Content/)|(?:^/[^/]*/))(.*))"));
1163   Объявляет — FRegexMatcher Regex(Pattern, PackageName);
1164   Если (Regex.FindNext())
1166     Возвращает Regex.GetCaptureGroup(1)
1169 Возвращает FString()
```

<a id="sym-164595"></a>

## GetContentRelativePath

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1173 · function

```
FString GetContentRelativePath(const TSharedPtr<FChangelistFileData> & File)
```

AST · строки 1173–1180

```
1176 Объявляет — const FString BasePath = FPaths::GetBaseFilename(File->AssetDepotPath, /* bRemovePath */ false);
1177 Объявляет — const FRegexPattern Pattern(TEXT(R"((?:^.*/Content/)(.*))"));
1178 Объявляет — FRegexMatcher Regex(Pattern, BasePath);
1179 Возвращает Regex.FindNext()? Regex.GetCaptureGroup(1) : FString()
```

<a id="sym-164596"></a>

## SSourceControlReview::FixupRedirectors

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1183 · function

```
void SSourceControlReview::FixupRedirectors()
```

AST · строки 1183–1228

```
1186 Объявляет — TMap<FString, TWeakPtr<FChangelistFileData>> RedirectorsFound;
1187 Перебор — for (TSharedPtr<FChangelistFileData> ChangelistFile : ChangelistFiles)
1189   Если (ChangelistFile->ReviewFileTempPath.EndsWith(TEXT(".uasset")) || ChangelistFile->ReviewFileTempPath.EndsWith(TEXT(".umap")))
1191     Если (FLinkerLoad* ReviewFileLoad = GetPackageLinker(nullptr, FPackagePath::FromLocalPath(ChangelistFile->ReviewFileTempPath), LOAD_ForDiff | LOAD_DisableCompileOnLoad | LOAD_DisableEngineVersionChecks, nullptr))
1193       Если (IsObjectRedirector(ReviewFileLoad, ChangelistFile->AssetName))
1195         Объявляет — FString Path = GetContentRelativePath(ReviewFileLoad);
1196         Если (!Path.IsEmpty())
1198           Вызывает RedirectorsFound.Add(Path, ChangelistFile.ToWeakPtr())
1206 Вызывает ChangelistFiles.RemoveAllSwap([&RedirectorsFound](const TSharedPtr<FChangelistFileData> &ChangelistFile) { if (ChangelistFile->FileSourceControlAction == ESourceControlAction::Add) { const FString Path = GetContentRelativePath(ChangelistFile); if (const TWeakPtr<FChangelistFileData>* Found = RedirectorsFound.Find(Path)) { if (const TSharedPtr<FChangelistFileData>& MergedRenameEntry = Found->Pin()) { MergedRenameEntry->ReviewFileTempPath = ChangelistFile->ReviewFileTempPath; MergedRenameEntry->PreviousAssetName = MergedRenameEntry->AssetName; MergedRenameEntry->AssetName = ChangelistFile->AssetName; MergedRenameEntry->RelativeFilePath = ChangelistFile->RelativeFilePath; MergedRenameEntry->AssetFilePath = ChangelistFile->AssetFilePath; MergedRenameEntry->PreviousFileRevisionNum = MergedRenameEntry->ReviewFileRevisionNum; MergedRenameEntry->ReviewFileRevisionNum = ChangelistFile->ReviewFileRevisionNum; return true; } } } return false; })
```

<a id="sym-164597"></a>

## SSourceControlReview::FixupRedirectors::__anon80e059010b02

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1207 · function

```
SSourceControlReview::FixupRedirectors::__anon80e059010b02(const TSharedPtr<FChangelistFileData> &ChangelistFile)
```

Лямбда AST · строки 1207–1227

```
1206 Захват лямбды — [&RedirectorsFound]
1208 Если (ChangelistFile->FileSourceControlAction == ESourceControlAction::Add)
1210   Объявляет — const FString Path = GetContentRelativePath(ChangelistFile);
1211   Если (const TWeakPtr<FChangelistFileData>* Found = RedirectorsFound.Find(Path))
1213     Если (const TSharedPtr<FChangelistFileData>& MergedRenameEntry = Found->Pin())
1215       Записывает в MergedRenameEntry->ReviewFileTempPath значение ChangelistFile->ReviewFileTempPath
1216       Записывает в MergedRenameEntry->PreviousAssetName значение MergedRenameEntry->AssetName
1217       Записывает в MergedRenameEntry->AssetName значение ChangelistFile->AssetName
1218       Записывает в MergedRenameEntry->RelativeFilePath значение ChangelistFile->RelativeFilePath
1219       Записывает в MergedRenameEntry->AssetFilePath значение ChangelistFile->AssetFilePath
1220       Записывает в MergedRenameEntry->PreviousFileRevisionNum значение MergedRenameEntry->ReviewFileRevisionNum
1221       Записывает в MergedRenameEntry->ReviewFileRevisionNum значение ChangelistFile->ReviewFileRevisionNum
1222       Возвращает true
1226 Возвращает false
```

<a id="sym-164598"></a>

## SSourceControlReview::HeaderColumn

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1230 · function

```
SHeaderRow::FColumn::FArguments SSourceControlReview::HeaderColumn(FName HeaderName)
```

AST · строки 1230–1261

```
1232 Объявляет — FText ColumnLabel;
1233 Объявляет — TOptional<float> ColumnWidth;
1234 Если (HeaderName == ColumnIds::Status)
1236   Записывает в ColumnLabel значение LOCTEXT("StatusColumnHeader", "Status")
1237   Записывает в ColumnWidth значение 100
1239 Иначе
1239   Если (HeaderName == ColumnIds::File)
1241     Записывает в ColumnLabel значение LOCTEXT("FileColumnHeader", "File")
1243   Иначе
1243     Если (HeaderName == ColumnIds::Tools)
1245       Записывает в ColumnLabel значение LOCTEXT("ToolsColumnHeader", "Tools")
1246       Записывает в ColumnWidth значение 88
1249 Возвращает SHeaderRow::Column(HeaderName) .FixedWidth(ColumnWidth) .HAlignHeader(HeaderName == ColumnIds::File? HAlign_Fill : HAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .VAlignHeader(VAlign_Fill) .HeaderContentPadding(FMargin(10.f, 6.f)) [ SNew(STextBlock) .Text(ColumnLabel) .Font(FStyleFonts::Get().Normal) ]
```

<a id="sym-164599"></a>

## SSourceControlReview::AsAssetPath

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReview.cpp, строка 1263 · function

```
FString SSourceControlReview::AsAssetPath(const FString & FullCLPath)
```

AST · строки 1263–1272

```
1265 Объявляет — const FString ProjectName = FString::Format(TEXT("/{0}/"), {FApp::GetProjectName()});
1266 Объявляет — const int32 Found = FullCLPath.Find(ProjectName);
1267 Если (Found == INDEX_NONE)
1269   Возвращает FString()
1271 Возвращает UKismetSystemLibrary::GetProjectDirectory() / FullCLPath.RightChop(Found + ProjectName.Len())
```

<a id="sym-164600"></a>

## SSourceControlReviewEntry::Construct

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 31 · function

```
void SSourceControlReviewEntry::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 31–39

```
33 Записывает в ChangelistFileData значение InArgs._FileData
34 Записывает в CommentsAPI значение InArgs._CommentsAPI
35 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments(), InOwnerTableView)
38 Вызывает TryBindDiffMethod()
```

<a id="sym-164601"></a>

## SSourceControlReviewEntry::GenerateWidgetForColumn

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 41 · function

```
TSharedRef<SWidget> SSourceControlReviewEntry::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 41–169

```
43 Объявляет — TSharedPtr<SWidget> InnerContent;
45 Если (ColumnName == SourceControlReview::ColumnIds::Status)
47   Операция — SAssignNew(InnerContent, SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.f, 0.f, 5.f, 0.f) [ SNew(SImage) .DesiredSizeOverride(FVector2D(20.f, 20.f)) .ColorAndOpacity(this, &SSourceControlReviewEntry::GetSourceControlIconColor) .Image(this, &SSourceControlReviewEntry::GetSourceControlIcon) ] +SHorizontalBox::Slot() .Padding(5.f, 0.f, 0.f, 0.f) [ SNew(SImage) .Visibility(this, &SSourceControlReviewEntry::GetUnreadCommentsIconVisibility) .ToolTipText(this, &SSourceControlReviewEntry::GetUnreadCommentsTooltip) .DesiredSizeOverride(FVector2D(20.f, 20.f)) .ColorAndOpacity(FStyleColors::Foreground) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Comment"))) ]
67 Иначе
67   Если (ColumnName == SourceControlReview::ColumnIds::File)
69     Операция — SAssignNew(InnerContent, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 1.f, 0.f, 0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(0.f, 0.f, 8.f, 4.f) [ SNew(SBox) .MaxAspectRatio(1.f) .MinAspectRatio(1.f) .HAlign(HAlign_Left) [ SAssignNew(AssetTypeIcon, SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(GetAssetTypeIcon()) .ToolTipText(GetAssetType()) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(STextBlock) .Text(this, &SSourceControlReviewEntry::GetAssetNameText) .ColorAndOpacity(FStyleColors::AccentWhite) .Font(FStyleFonts::Get().Normal) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 0.f, 0.f, 5.f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) +SScrollBox::Slot() [ SNew(STextBlock) .Text(this, &SSourceControlReviewEntry::GetLocalAssetPathText) .Font(FStyleFonts::Get().Small) ] ]
115   Иначе
115     Если (ColumnName == SourceControlReview::ColumnIds::Tools)
117       Операция — SAssignNew(InnerContent, SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.f, 0.f, 7.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SSourceControlReviewEntry::OnDiffClicked) .ToolTipText(LOCTEXT("ViewDiffTooltip", "Diff Against Previous Revision")) .ContentPadding(FMargin(0.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(20.f, 20.f)) .Image(FAppStyle::Get().GetBrush("SourceControl.Actions.Diff")) ] ] +SHorizontalBox::Slot() .Padding(7.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SSourceControlReviewEntry::CanBrowseToAsset) .OnClicked(this, &SSourceControlReviewEntry::OnBrowseToAssetClicked) .ToolTipText(this, &SSourceControlReviewEntry::GetBrowseToAssetTooltip) .ContentPadding(FMargin(0.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(20.f, 20.f)) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) ] ]
152 Объявляет — static const FSlateBrush* const WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
154 Возвращает SNew(SBorder) .BorderImage(WhiteBrush) .BorderBackgroundColor(FStyleColors::AccentBlack) .Padding(1.f) [ SNew(SBorder) .BorderImage(WhiteBrush) .BorderBackgroundColor(FStyleColors::Recessed) .Padding(0.f) .VAlign(VAlign_Center) .HAlign(ColumnName == SourceControlReview::ColumnIds::File? HAlign_Fill : HAlign_Center) [ InnerContent.ToSharedRef() ] ]
```

<a id="sym-164602"></a>

## SSourceControlReviewEntry::SetEntryData

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 171 · function

```
void SSourceControlReviewEntry::SetEntryData(const FChangelistFileData & InChangelistFileData)
```

AST · строки 171–180

```
173 Записывает в ChangelistFileData значение InChangelistFileData
174 Вызывает AssetTypeIcon->SetImage(GetAssetTypeIcon())
175 Вызывает AssetTypeIcon->SetToolTipText(GetAssetType())
178 Вызывает DiffMethod.Unbind()
179 Вызывает TryBindDiffMethod()
```

<a id="sym-164603"></a>

## SSourceControlReviewEntry::OnDiffClicked

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 182 · function

```
FReply SSourceControlReviewEntry::OnDiffClicked() const
```

AST · строки 182–186

```
184 Вызывает DiffMethod.Execute()
185 Возвращает FReply::Handled()
```

<a id="sym-164604"></a>

## SSourceControlReviewEntry::OnBrowseToAssetClicked

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 188 · function

```
FReply SSourceControlReviewEntry::OnBrowseToAssetClicked() const
```

AST · строки 188–195

```
190 Объявляет — TArray<FAssetData> Assets;
191 Вызывает USourceControlHelpers::GetAssetData(ChangelistFileData.AssetFilePath, Assets)
192 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
193 Вызывает AssetToolsModule.Get().SyncBrowserToAssets(Assets)
194 Возвращает FReply::Handled()
```

<a id="sym-164605"></a>

## SSourceControlReviewEntry::GetBrowseToAssetTooltip

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 197 · function

```
FText SSourceControlReviewEntry::GetBrowseToAssetTooltip() const
```

AST · строки 197–204

```
199 Если (CanBrowseToAsset())
201   Возвращает LOCTEXT("BrowseToAssetTooltip", "Browse To Asset")
203 Возвращает LOCTEXT("CantBrowseToAssetTooltip", "This File is not an Asset")
```

<a id="sym-164606"></a>

## SSourceControlReviewEntry::CanBrowseToAsset

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 206 · function

```
bool SSourceControlReviewEntry::CanBrowseToAsset() const
```

AST · строки 206–210

```
208 Объявляет — TArray<FAssetData> Assets;
209 Возвращает USourceControlHelpers::GetAssetData(ChangelistFileData.AssetFilePath, Assets)
```

<a id="sym-164607"></a>

## SSourceControlReviewEntry::TryBindDiffMethod

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 212 · function

```
void SSourceControlReviewEntry::TryBindDiffMethod()
```

AST · строки 212–222

```
214 Если (!DiffMethod.IsBound())
216   Вызывает TryBindUAssetDiff()
218 Если (!DiffMethod.IsBound())
220   Вызывает TryBindTextDiff()
```

<a id="sym-164608"></a>

## SSourceControlReviewEntry::CanDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 224 · function

```
bool SSourceControlReviewEntry::CanDiff() const
```

Возвращает результат DiffMethod.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает DiffMethod.IsBound()
```

<a id="sym-164609"></a>

## IsAssetPath

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 229 · function

```
bool IsAssetPath(const FString & Path)
```

AST · строки 229–237

```
231 Если (Path.IsEmpty())
233   Возвращает false
235 Объявляет — const EPackageExtension Extension = FPackagePath::ParseExtension(Path);
236 Возвращает Extension != EPackageExtension::Unspecified && Extension != EPackageExtension::Custom && Extension != EPackageExtension::EmptyString
```

<a id="sym-164610"></a>

## SSourceControlReviewEntry::TryBindUAssetDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 239 · function

```
void SSourceControlReviewEntry::TryBindUAssetDiff()
```

AST · строки 239–295

```
241 Объявляет — UObject* ReviewAsset = nullptr;
242 Если (IsAssetPath(ChangelistFileData.ReviewFileTempPath))
244   Объявляет — const FPackagePath ReviewFileTempPath = FPackagePath::FromLocalPath(ChangelistFileData.ReviewFileTempPath);
245   Объявляет — const FPackagePath AssetPath = FPackagePath::FromLocalPath(ChangelistFileData.AssetFilePath);
246   Если (UPackage* ReviewFilePkg = DiffUtils::LoadPackageForDiff(ReviewFileTempPath, AssetPath))
248     Записывает в ReviewAsset значение FindObject<UObject>(ReviewFilePkg, *ChangelistFileData.AssetName)
249     Если (ReviewAsset && ReviewAsset->IsA<UObjectRedirector>())
251       Записывает в ReviewAsset значение Cast<UObjectRedirector>(ReviewAsset)->DestinationObject
256 Объявляет — UObject* PreviousAsset = nullptr;
257 Если (IsAssetPath(ChangelistFileData.PreviousFileTempPath))
259   Объявляет — const FPackagePath PreviousFileTempPath = FPackagePath::FromLocalPath(ChangelistFileData.PreviousFileTempPath);
260   Объявляет — const FPackagePath AssetPath = FPackagePath::FromLocalPath(ChangelistFileData.AssetFilePath);
261   Если (UPackage* PreviousFilePkg = DiffUtils::LoadPackageForDiff(PreviousFileTempPath, AssetPath))
263     Если (ChangelistFileData.PreviousAssetName.IsEmpty())
265       Записывает в PreviousAsset значение FindObject<UObject>(PreviousFilePkg, *ChangelistFileData.AssetName)
267     Иначе
269       Записывает в PreviousAsset значение FindObject<UObject>(PreviousFilePkg, *ChangelistFileData.PreviousAssetName)
274 Если (!ReviewAsset && !PreviousAsset)
276   Завершает вызов без значения
279 Вызывает DiffMethod.BindLambda([this, PreviousAsset, ReviewAsset] { const UBlueprint* ReviewBlueprint = Cast<UBlueprint>(ReviewAsset); const UBlueprint* PreviousBlueprint = Cast<UBlueprint>(PreviousAsset); if ((ReviewBlueprint && !ReviewBlueprint->ParentClass) || (PreviousBlueprint && !PreviousBlueprint->ParentClass)) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistNotFoundError", "This Blueprint is missing its parent class. Diff results may be incomplete.\n\nDo you need to load this file's plugin/module?\nFor more details, search 'Can't find file.' in the log")); } FAssetToolsModule::GetModule().Get().DiffAssets( PreviousAsset, ReviewAsset, GetPreviousFileRevisionInfo(), GetReviewFileRevisionInfo() ); })
```

<a id="sym-164611"></a>

## SSourceControlReviewEntry::TryBindUAssetDiff::__anon899335130102

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 280 · function

```
SSourceControlReviewEntry::TryBindUAssetDiff::__anon899335130102
```

Лямбда AST · строки 280–294

```
279 Захват лямбды — [this, PreviousAsset, ReviewAsset]
281 Объявляет — const UBlueprint* ReviewBlueprint = Cast<UBlueprint>(ReviewAsset);
282 Объявляет — const UBlueprint* PreviousBlueprint = Cast<UBlueprint>(PreviousAsset);
283 Если ((ReviewBlueprint && !ReviewBlueprint->ParentClass) || (PreviousBlueprint && !PreviousBlueprint->ParentClass))
285   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ChangelistNotFoundError", "This Blueprint is missing its parent class. Diff results may be incomplete.\n\nDo you need to load this file's plugin/module?\nFor more details, search 'Can't find file.' in the log"))
288 Вызывает FAssetToolsModule::GetModule().Get().DiffAssets( PreviousAsset, ReviewAsset, GetPreviousFileRevisionInfo(), GetReviewFileRevisionInfo() )
```

<a id="sym-164612"></a>

## MakeEmptyTempFile

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 297 · function

```
FString MakeEmptyTempFile(const FString & AssetName,const FString & Revision)
```

AST · строки 297–302

```
299 Объявляет — const FString Path = FString::Printf(TEXT("%sTemp%s-%s.empty"), *FPaths::DiffDir(), *AssetName, *Revision);
300 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *Path)
301 Возвращает Path
```

<a id="sym-164613"></a>

## SSourceControlReviewEntry::TryBindTextDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 304 · function

```
void SSourceControlReviewEntry::TryBindTextDiff()
```

AST · строки 304–327

```
306 Вызывает DiffMethod.BindLambda([this] { const FString& DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath; const FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule(); FString OldFilePath = ChangelistFileData.PreviousFileTempPath; FString NewFilePath = ChangelistFileData.ReviewFileTempPath; // if this is an add or delete change, diff against an empty file if (OldFilePath.IsEmpty()) { const FString& PreviousAssetName = ChangelistFileData.PreviousAssetName.IsEmpty() ? ChangelistFileData.AssetName : ChangelistFileData.PreviousAssetName; OldFilePath = MakeEmptyTempFile(PreviousAssetName, ChangelistFileData.PreviousFileRevisionNum); } if (NewFilePath.IsEmpty()) { NewFilePath = MakeEmptyTempFile(ChangelistFileData.AssetName, ChangelistFileData.PreviousFileRevisionNum); } AssetToolsModule.Get().CreateDiffProcess(DiffCommand, OldFilePath, NewFilePath); })
```

<a id="sym-164614"></a>

## SSourceControlReviewEntry::TryBindTextDiff::__anon899335130202

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 307 · function

```
SSourceControlReviewEntry::TryBindTextDiff::__anon899335130202
```

Лямбда AST · строки 307–326

```
306 Захват лямбды — [this]
308 Объявляет — const FString& DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
309 Объявляет — const FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
311 Объявляет — FString OldFilePath = ChangelistFileData.PreviousFileTempPath;
312 Объявляет — FString NewFilePath = ChangelistFileData.ReviewFileTempPath;
315 Если (OldFilePath.IsEmpty())
317   Объявляет — const FString& PreviousAssetName = ChangelistFileData.PreviousAssetName.IsEmpty() ? ChangelistFileData.AssetName : ChangelistFileData.PreviousAssetName;
318   Записывает в OldFilePath значение MakeEmptyTempFile(PreviousAssetName, ChangelistFileData.PreviousFileRevisionNum)
320 Если (NewFilePath.IsEmpty())
322   Записывает в NewFilePath значение MakeEmptyTempFile(ChangelistFileData.AssetName, ChangelistFileData.PreviousFileRevisionNum)
325 Вызывает AssetToolsModule.Get().CreateDiffProcess(DiffCommand, OldFilePath, NewFilePath)
```

<a id="sym-164615"></a>

## SSourceControlReviewEntry::GetReviewFileRevisionInfo

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 329 · function

```
FRevisionInfo SSourceControlReviewEntry::GetReviewFileRevisionInfo() const
```

AST · строки 329–350

```
331 Объявляет — FRevisionInfo ReviewFileRevisionInfo;
332 Записывает в ReviewFileRevisionInfo.Changelist значение ChangelistFileData.ChangelistNum
333 Записывает в ReviewFileRevisionInfo.Date значение ChangelistFileData.ReviewFileDateTime
335 Если (ChangelistFileData.FileSourceControlAction == ESourceControlAction::Delete)
338   Записывает в ReviewFileRevisionInfo.Revision значение TEXT("Does Not Exist")
340 Иначе
340   Если (ChangelistFileData.ChangelistState == EChangelistState::Pending)
342     Записывает в ReviewFileRevisionInfo.Revision значение TEXT("Pending")
344   Иначе
346     Записывает в ReviewFileRevisionInfo.Revision значение ChangelistFileData.ReviewFileRevisionNum
349 Возвращает ReviewFileRevisionInfo
```

<a id="sym-164616"></a>

## SSourceControlReviewEntry::GetPreviousFileRevisionInfo

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 352 · function

```
FRevisionInfo SSourceControlReviewEntry::GetPreviousFileRevisionInfo() const
```

AST · строки 352–373

```
355 Объявляет — FRevisionInfo PreviousFileRevisionInfo;
356 Записывает в PreviousFileRevisionInfo.Changelist значение ChangelistFileData.PreviousChangelistNum
357 Записывает в PreviousFileRevisionInfo.Date значение ChangelistFileData.PreviousFileDateTime
358 Если (ChangelistFileData.FileSourceControlAction == ESourceControlAction::Add)
361   Записывает в PreviousFileRevisionInfo.Revision значение TEXT("Does Not Exist")
363 Иначе
363   Если (ChangelistFileData.PreviousFileRevisionNum.IsEmpty())
365     Записывает в PreviousFileRevisionInfo.Revision значение TEXT("0")
367   Иначе
369     Записывает в PreviousFileRevisionInfo.Revision значение ChangelistFileData.PreviousFileRevisionNum
372 Возвращает PreviousFileRevisionInfo
```

<a id="sym-164617"></a>

## SSourceControlReviewEntry::GetSourceControlIcon

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 375 · function

```
const FSlateBrush * SSourceControlReviewEntry::GetSourceControlIcon() const
```

AST · строки 375–400

```
378 Объявляет — static TArray<const FSlateBrush*> Brushes = []() { TArray<const FSlateBrush*> Temp; Temp.AddZeroed(static_cast<uint8>(ESourceControlAction::ActionCount)); //Source control images can be found at Engine\Content\Slate\Starship\SourceControl Temp[static_cast<uint8>(ESourceControlAction::Add)] = FAppStyle::Get().GetBrush(TEXT("SourceControl.Add")); Temp[static_cast<uint8>(ESourceControlAction::Edit)] = FAppStyle::Get().GetBrush(TEXT("SourceControl.Edit")); Temp[static_cast<uint8>(ESourceControlAction::Delete)] = FAppStyle::Get().GetBrush(TEXT("SourceControl.Delete")); Temp[static_cast<uint8>(ESourceControlAction::Branch)] = FAppStyle::Get().GetBrush(TEXT("SourceControl.Branch")); Temp[static_cast<uint8>(ESourceControlAction::Integrate)] = FAppStyle::Get().GetBrush(TEXT("SourceControl.Integrate")); Temp[static_cast<uint8>(ESourceControlAction::Unset)] = FAppStyle::Get().GetBrush(TEXT("SourceControl.Edit")); return MoveTemp(Temp); }();
394 Объявляет — uint8 Index = static_cast<uint8>(ChangelistFileData.FileSourceControlAction);
395 Если (!Brushes.IsValidIndex(Index))
397   Записывает в Index значение static_cast<uint8>(ESourceControlAction::Unset)
399 Возвращает Brushes[Index]
```

<a id="sym-164618"></a>

## SSourceControlReviewEntry::GetSourceControlIcon::__anon899335130302

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 379 · function

```
SSourceControlReviewEntry::GetSourceControlIcon::__anon899335130302()
```

Лямбда AST · строки 379–392

```
378 Захват лямбды — []
380 Объявляет — TArray<const FSlateBrush*> Temp;
381 Вызывает Temp.AddZeroed(static_cast<uint8>(ESourceControlAction::ActionCount))
384 Записывает в Temp[static_cast<uint8>(ESourceControlAction::Add)] значение FAppStyle::Get().GetBrush(TEXT("SourceControl.Add"))
385 Записывает в Temp[static_cast<uint8>(ESourceControlAction::Edit)] значение FAppStyle::Get().GetBrush(TEXT("SourceControl.Edit"))
386 Записывает в Temp[static_cast<uint8>(ESourceControlAction::Delete)] значение FAppStyle::Get().GetBrush(TEXT("SourceControl.Delete"))
387 Записывает в Temp[static_cast<uint8>(ESourceControlAction::Branch)] значение FAppStyle::Get().GetBrush(TEXT("SourceControl.Branch"))
388 Записывает в Temp[static_cast<uint8>(ESourceControlAction::Integrate)] значение FAppStyle::Get().GetBrush(TEXT("SourceControl.Integrate"))
389 Записывает в Temp[static_cast<uint8>(ESourceControlAction::Unset)] значение FAppStyle::Get().GetBrush(TEXT("SourceControl.Edit"))
391 Возвращает MoveTemp(Temp)
```

<a id="sym-164619"></a>

## SSourceControlReviewEntry::GetSourceControlIconColor

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 402 · function

```
FSlateColor SSourceControlReviewEntry::GetSourceControlIconColor() const
```

AST · строки 402–419

```
404 Выбор ветви — switch(ChangelistFileData.FileSourceControlAction)
406   Ветка ESourceControlAction::Add
407     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.AdditionColor")
408   Ветка ESourceControlAction::Edit
409     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.MajorModificationColor")
410   Ветка ESourceControlAction::Delete
411     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.SubtractionColor")
413   Ветка ESourceControlAction::Branch
414   Ветка ESourceControlAction::Integrate
415     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.MinorModificationColor")
417   Ветка default
417     Возвращает FStyleColors::Foreground.GetSpecifiedColor()
```

<a id="sym-164620"></a>

## SSourceControlReviewEntry::GetAssetTypeIcon

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 421 · function

```
const FSlateBrush * SSourceControlReviewEntry::GetAssetTypeIcon()
```

AST · строки 421–431

```
423 Если (const UClass* IconClass = ChangelistFileData.GetIconClass())
425   Если (const FSlateBrush* FileTypeBrush = FClassIconFinder::FindThumbnailForClass(IconClass))
427     Возвращает FileTypeBrush
430 Возвращает FAppStyle::GetBrush("ContentBrowser.ColumnViewAssetIcon")
```

<a id="sym-164621"></a>

## SSourceControlReviewEntry::GetAssetType

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 433 · function

```
FText SSourceControlReviewEntry::GetAssetType()
```

AST · строки 433–443

```
435 Если (const UClass* IconClass = ChangelistFileData.GetIconClass())
437   Возвращает FText::FromString(IconClass->GetName())
440 Объявляет — int32 ChopIndex;
441 Вызывает ChangelistFileData.AssetFilePath.FindLastChar('.', ChopIndex)
442 Возвращает FText::Format(LOCTEXT("NonAssetFileType", "{0} File"), FText::FromString(ChangelistFileData.AssetFilePath.RightChop(ChopIndex)))
```

<a id="sym-164622"></a>

## SSourceControlReviewEntry::GetAssetNameText

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 445 · function

```
FText SSourceControlReviewEntry::GetAssetNameText() const
```

AST · строки 445–456

```
447 Если (!ChangelistFileData.PreviousAssetName.IsEmpty())
449   Возвращает FText::Format( LOCTEXT("RenamedAssetFormat", "{0} - (Renamed from: {1})"), FText::FromString(ChangelistFileData.AssetName), FText::FromString(ChangelistFileData.PreviousAssetName) )
455 Возвращает FText::FromString(ChangelistFileData.AssetName)
```

<a id="sym-164623"></a>

## SSourceControlReviewEntry::GetLocalAssetPathText

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 458 · function

```
FText SSourceControlReviewEntry::GetLocalAssetPathText() const
```

AST · строки 458–461

```
460 Возвращает FText::FromString(TEXT("...") + ChangelistFileData.RelativeFilePath)
```

<a id="sym-164624"></a>

## SSourceControlReviewEntry::GetReviewComments

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 463 · function

```
const TArray<FReviewComment> * SSourceControlReviewEntry::GetReviewComments() const
```

AST · строки 463–467

```
465 Объявляет — const TSharedPtr<SSourceControlReview> Review = FChangelistReviewModule::Get().GetActiveReview().Pin();
466 Возвращает Review? Review->GetReviewCommentsForFile(ChangelistFileData.AssetDepotPath) : nullptr
```

<a id="sym-164625"></a>

## SSourceControlReviewEntry::GetReviewerUsername

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 469 · function

```
FString SSourceControlReviewEntry::GetReviewerUsername() const
```

AST · строки 469–473

```
471 Объявляет — const TSharedPtr<IReviewCommentAPI> ReviewComments = CommentsAPI.Pin();
472 Возвращает ReviewComments? ReviewComments->GetUsername() : FString()
```

<a id="sym-164626"></a>

## IsCommentUnread

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 475 · function

```
bool IsCommentUnread(const FReviewComment & Comment,const FString & Username)
```

AST · строки 475–493

```
478 Если (Comment.bIsClosed)
480   Возвращает false
483 Если (!Comment.ReadBy.IsSet())
485   Возвращает true
488 Если (!Comment.ReadBy->Contains(Username))
490   Возвращает true
492 Возвращает false
```

<a id="sym-164627"></a>

## SSourceControlReviewEntry::GetUnreadCommentsIconVisibility

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 495 · function

```
EVisibility SSourceControlReviewEntry::GetUnreadCommentsIconVisibility() const
```

AST · строки 495–512

```
497 Объявляет — const TArray<FReviewComment>* Comments = GetReviewComments();
498 Объявляет — const FString Username = GetReviewerUsername();
499 Если (!Comments || Username.IsEmpty())
501   Возвращает EVisibility::Collapsed
504 Перебор — for (const FReviewComment& Comment : *Comments)
506   Если (IsCommentUnread(Comment, Username))
508     Возвращает EVisibility::Visible
511 Возвращает EVisibility::Collapsed
```

<a id="sym-164628"></a>

## SSourceControlReviewEntry::GetUnreadCommentsTooltip

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 514 · function

```
FText SSourceControlReviewEntry::GetUnreadCommentsTooltip() const
```

AST · строки 514–533

```
516 Объявляет — const TArray<FReviewComment>* Comments = GetReviewComments();
517 Объявляет — const FString Username = GetReviewerUsername();
518 Если (!Comments || Username.IsEmpty())
520   Возвращает {}
523 Объявляет — int32 NumUnreadComments = 0;
524 Перебор — for (const FReviewComment& Comment : *Comments)
526   Если (IsCommentUnread(Comment, Username))
528     Операция — ++NumUnreadComments
532 Возвращает FText::Format(LOCTEXT("UnreadCommentsTooltip", "{0} Unread {0}|plural(one=Comment,other=Comments)"), NumUnreadComments)
```

<a id="sym-164629"></a>

## SSourceControlReviewEntry::GetSearchableString

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 535 · function

```
const FString & SSourceControlReviewEntry::GetSearchableString() const
```

Границы Ctags · строки 535–538

```
537 Возвращает ChangelistFileData.AssetName
```

<a id="sym-164630"></a>

## SSourceControlReviewEntry::GetOrCreateBlueprintForDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.cpp, строка 540 · function

```
UBlueprint * SSourceControlReviewEntry::GetOrCreateBlueprintForDiff(UClass * InGeneratedClass,EBlueprintType InBlueprintType) const
```

AST · строки 540–569

```
542 Если (!InGeneratedClass || !InGeneratedClass->ClassGeneratedBy)
544   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ReviewChangelistEntry", "Unable to show the diff for added file because generated class is not valid"))
545   Возвращает nullptr
548 Объявляет — const FString PackageName = ReviewEntryConsts::TempFolder / InGeneratedClass->GetName();
549 Объявляет — const FName BPName = InGeneratedClass->GetFName();
551 Объявляет — UPackage* BlueprintPackage = CreatePackage(*PackageName);
552 Вызывает BlueprintPackage->SetPackageFlags(PKG_ForDiffing)
554 Если (UBlueprint* ExistingBlueprint = FindObject<UBlueprint>(BlueprintPackage, *InGeneratedClass->GetName()))
556   Возвращает ExistingBlueprint
559 Объявляет — UBlueprint* BlueprintObject = FKismetEditorUtilities::CreateBlueprint(InGeneratedClass, BlueprintPackage, BPName, InBlueprintType, InGeneratedClass->ClassGeneratedBy->GetClass(), InGeneratedClass->GetClass(), FName("DiffToolActions"));
563 Если (BlueprintObject)
565   Вызывает FAssetRegistryModule::AssetCreated(BlueprintObject)
568 Возвращает BlueprintObject
```

<a id="sym-164631"></a>

## SSourceControlReviewEntry::SLATE_BEGIN_ARGS

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 22 · function

```
SSourceControlReviewEntry::SLATE_BEGIN_ARGS(SSourceControlReviewEntry)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-164632"></a>

## SSourceControlReviewEntry::SLATE_ARGUMENT

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 23 · prototype

```
SSourceControlReviewEntry::SLATE_ARGUMENT(FChangelistFileData,FileData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-164633"></a>

## SSourceControlReviewEntry::SLATE_ARGUMENT

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 24 · prototype

```
SSourceControlReviewEntry::SLATE_ARGUMENT(TWeakPtr<IReviewCommentAPI>,CommentsAPI)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-164634"></a>

## SSourceControlReviewEntry::SLATE_END_ARGS

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 25 · prototype

```
SSourceControlReviewEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-164635"></a>

## SSourceControlReviewEntry::GenerateWidgetForColumn

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 30 · prototype

```
TSharedRef<SWidget> SSourceControlReviewEntry::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164601)

<a id="sym-164636"></a>

## SSourceControlReviewEntry::SetEntryData

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 36 · prototype

```
void SSourceControlReviewEntry::SetEntryData(const FChangelistFileData & InChangelistFileData)
```

[Разбор связанной реализации](symbols-0165.md#sym-164602)

Комментарий исходника

```
Sets needed data to show diff and browse to asset
@param InChangelistFileData changelist entry information
```

<a id="sym-164637"></a>

## SSourceControlReviewEntry::OnDiffClicked

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 42 · prototype

```
FReply SSourceControlReviewEntry::OnDiffClicked() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164603)

Комментарий исходника

```
Hooks into built in engine diff functionality to show differences between supplied file revisions
```

<a id="sym-164638"></a>

## SSourceControlReviewEntry::OnBrowseToAssetClicked

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 47 · prototype

```
FReply SSourceControlReviewEntry::OnBrowseToAssetClicked() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164604)

Комментарий исходника

```
Uses engine sync to browse to asset functionality to navigate the content window to file
```

<a id="sym-164639"></a>

## SSourceControlReviewEntry::GetBrowseToAssetTooltip

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 52 · prototype

```
FText SSourceControlReviewEntry::GetBrowseToAssetTooltip() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164605)

Комментарий исходника

```
Uses engine sync to browse to asset functionality to navigate the content window to file
```

<a id="sym-164640"></a>

## SSourceControlReviewEntry::CanBrowseToAsset

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 57 · prototype

```
bool SSourceControlReviewEntry::CanBrowseToAsset() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164606)

Комментарий исходника

```
Checks if we have a valid local file for this entry to sync content window to
```

<a id="sym-164641"></a>

## SSourceControlReviewEntry::TryBindDiffMethod

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 62 · prototype

```
void SSourceControlReviewEntry::TryBindDiffMethod()
```

[Разбор связанной реализации](symbols-0165.md#sym-164607)

Комментарий исходника

```
if this file is diffable, bind the diff method to this->DiffMethod
```

<a id="sym-164642"></a>

## SSourceControlReviewEntry::CanDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 67 · prototype

```
bool SSourceControlReviewEntry::CanDiff() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164608)

Комментарий исходника

```
Checks if this asset is diffable
```

<a id="sym-164643"></a>

## SSourceControlReviewEntry::TryBindUAssetDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 72 · prototype

```
void SSourceControlReviewEntry::TryBindUAssetDiff()
```

[Разбор связанной реализации](symbols-0165.md#sym-164610)

Комментарий исходника

```
Runs logic to do the diff for UAsset objects
```

<a id="sym-164644"></a>

## SSourceControlReviewEntry::TryBindTextDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 77 · prototype

```
void SSourceControlReviewEntry::TryBindTextDiff()
```

[Разбор связанной реализации](symbols-0165.md#sym-164613)

Комментарий исходника

```
Runs logic to do the diff for text based objects
```

<a id="sym-164645"></a>

## SSourceControlReviewEntry::GetReviewFileRevisionInfo

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 82 · prototype

```
FRevisionInfo SSourceControlReviewEntry::GetReviewFileRevisionInfo() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164615)

Комментарий исходника

```
Gets revision information for review file
```

<a id="sym-164646"></a>

## SSourceControlReviewEntry::GetPreviousFileRevisionInfo

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 87 · prototype

```
FRevisionInfo SSourceControlReviewEntry::GetPreviousFileRevisionInfo() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164616)

Комментарий исходника

```
Gets revision information for previous file (Currently Limited to only revision num)
```

<a id="sym-164647"></a>

## SSourceControlReviewEntry::GetSourceControlIcon

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 92 · prototype

```
const FSlateBrush * SSourceControlReviewEntry::GetSourceControlIcon() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164617)

Комментарий исходника

```
return an icon reflecting this entry's source control action (i.e. add, edit, delete, etc...)
```

<a id="sym-164648"></a>

## SSourceControlReviewEntry::GetSourceControlIconColor

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 97 · prototype

```
FSlateColor SSourceControlReviewEntry::GetSourceControlIconColor() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164619)

Комментарий исходника

```
return the color associated with this entry's source control action (i.e. add, edit, delete, etc...)
```

<a id="sym-164649"></a>

## SSourceControlReviewEntry::GetAssetTypeIcon

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 102 · prototype

```
const FSlateBrush * SSourceControlReviewEntry::GetAssetTypeIcon()
```

[Разбор связанной реализации](symbols-0165.md#sym-164620)

Комментарий исходника

```
return an icon that indicates the type of the asset being displayed
```

<a id="sym-164650"></a>

## SSourceControlReviewEntry::GetAssetType

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 107 · prototype

```
FText SSourceControlReviewEntry::GetAssetType()
```

[Разбор связанной реализации](symbols-0165.md#sym-164621)

Комментарий исходника

```
return an icon that indicates the type of the asset being displayed
```

<a id="sym-164651"></a>

## SSourceControlReviewEntry::GetAssetNameText

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 112 · prototype

```
FText SSourceControlReviewEntry::GetAssetNameText() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164622)

Комментарий исходника

```
Name of the asset being displayed
```

<a id="sym-164652"></a>

## SSourceControlReviewEntry::GetLocalAssetPathText

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 117 · prototype

```
FText SSourceControlReviewEntry::GetLocalAssetPathText() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164623)

Комментарий исходника

```
Path of the asset being displayed (relative to the changelist path)
```

<a id="sym-164653"></a>

## SSourceControlReviewEntry::GetReviewComments

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 119 · prototype

```
const TArray<FReviewComment> * SSourceControlReviewEntry::GetReviewComments() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164624)

<a id="sym-164654"></a>

## SSourceControlReviewEntry::GetReviewerUsername

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 121 · prototype

```
FString SSourceControlReviewEntry::GetReviewerUsername() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164625)

<a id="sym-164655"></a>

## SSourceControlReviewEntry::GetUnreadCommentsIconVisibility

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 123 · prototype

```
EVisibility SSourceControlReviewEntry::GetUnreadCommentsIconVisibility() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164627)

<a id="sym-164656"></a>

## SSourceControlReviewEntry::GetUnreadCommentsTooltip

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 125 · prototype

```
FText SSourceControlReviewEntry::GetUnreadCommentsTooltip() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164628)

<a id="sym-164657"></a>

## SSourceControlReviewEntry::GetSearchableString

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 130 · prototype

```
const FString & SSourceControlReviewEntry::GetSearchableString() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164629)

Комментарий исходника

```
Returns asset name to be used for search/filter
```

<a id="sym-164658"></a>

## SSourceControlReviewEntry::GetOrCreateBlueprintForDiff

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 135 · prototype

```
UBlueprint * SSourceControlReviewEntry::GetOrCreateBlueprintForDiff(UClass * InGeneratedClass,EBlueprintType InBlueprintType) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164630)

Комментарий исходника

```
Gets or creates a new blueprint of the same class as file about to be diffed to be used for diffing class defaults when there is no previous revision
```

<a id="sym-164659"></a>

## SSourceControlReviewEntry::DECLARE_DELEGATE

Plugins/Editor/ChangelistReview/Source/Private/SSourceControlReviewEntry.h, строка 143 · prototype

```
SSourceControlReviewEntry::DECLARE_DELEGATE(FDiffMethod)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (FDiffMethod). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-164660"></a>

## FChangelistReviewModule::StartupModule

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 20 · prototype

```
UE_API void FChangelistReviewModule::StartupModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164445)

<a id="sym-164661"></a>

## FChangelistReviewModule::ShutdownModule

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 21 · prototype

```
UE_API void FChangelistReviewModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164446)

<a id="sym-164662"></a>

## FChangelistReviewModule::ShowReviewTab

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 22 · prototype

```
UE_API void FChangelistReviewModule::ShowReviewTab()
```

[Разбор связанной реализации](symbols-0165.md#sym-164449)

<a id="sym-164663"></a>

## FChangelistReviewModule::CanShowReviewTab

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 23 · prototype

```
UE_API bool FChangelistReviewModule::CanShowReviewTab() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164450)

<a id="sym-164664"></a>

## FChangelistReviewModule::GetActiveReview

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 24 · prototype

```
UE_API TWeakPtr<SSourceControlReview> FChangelistReviewModule::GetActiveReview()
```

[Разбор связанной реализации](symbols-0165.md#sym-164451)

<a id="sym-164665"></a>

## FChangelistReviewModule::OpenChangelistReview

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 32 · prototype

```
UE_API bool FChangelistReviewModule::OpenChangelistReview(const FString & Changelist)
```

[Разбор связанной реализации](symbols-0165.md#sym-164452)

Комментарий исходника

```
Opens review tool and loads the provided change list.

@param[in] Changelist The change list to load.
@return @c true if changelist review tool was opened and change list is put to be loaded, @c false otherwise.
```

<a id="sym-164666"></a>

## FChangelistReviewModule::Get

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 34 · function

```
FChangelistReviewModule & FChangelistReviewModule::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked<FChangelistReviewModule>("ChangelistReview")
```

<a id="sym-164667"></a>

## FChangelistReviewModule::CreateReviewTab

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 39 · prototype

```
UE_API TSharedRef<SDockTab> FChangelistReviewModule::CreateReviewTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0165.md#sym-164447)

<a id="sym-164668"></a>

## FChangelistReviewModule::CreateReviewUI

Plugins/Editor/ChangelistReview/Source/Public/ChangelistReviewModule.h, строка 40 · prototype

```
UE_API TSharedPtr<SWidget> FChangelistReviewModule::CreateReviewUI()
```

[Разбор связанной реализации](symbols-0165.md#sym-164448)

<a id="sym-164669"></a>

## SourceControlReview::FChangelistFileData::FChangelistFileData

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 44 · prototype

```
SourceControlReview::FChangelistFileData::FChangelistFileData()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-164670"></a>

## SourceControlReview::FChangelistFileData::IsDataValidForEntry

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 46 · function

```
bool SourceControlReview::FChangelistFileData::IsDataValidForEntry() const
```

AST · строки 46–62

```
48 Если (FileSourceControlAction == ESourceControlAction::Unset)
50   Возвращает false
52 Если (ReviewFileTempPath.IsEmpty() && FileSourceControlAction != ESourceControlAction::Delete)
54   Возвращает false
56 Если (PreviousFileTempPath.IsEmpty() && FileSourceControlAction != ESourceControlAction::Add && FileSourceControlAction != ESourceControlAction::Branch)
58   Возвращает false
61 Возвращает true
```

<a id="sym-164671"></a>

## SourceControlReview::FChangelistFileData::GetIconClass

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 96 · prototype

```
const UClass * SourceControlReview::FChangelistFileData::GetIconClass()
```

[Разбор связанной реализации](symbols-0165.md#sym-164543)

<a id="sym-164672"></a>

## SourceControlReview::FChangelistLightInfo::FChangelistLightInfo

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 111 · function

```
SourceControlReview::FChangelistLightInfo::FChangelistLightInfo(const FText & Number)
```

AST · строки 111–113

```
112 Инициализирует — : Number(Number)
113 Пустое тело функции.
```

<a id="sym-164673"></a>

## SourceControlReview::FChangelistLightInfo::FChangelistLightInfo

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 114 · function

```
SourceControlReview::FChangelistLightInfo::FChangelistLightInfo(const FText & Number,const FText & Author,const FText & Description)
```

AST · строки 114–116

```
115 Инициализирует — : Number(Number), Author(Author), Description(Description)
116 Пустое тело функции.
```

<a id="sym-164674"></a>

## SSourceControlReview::SLATE_BEGIN_ARGS

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 135 · function

```
SSourceControlReview::SLATE_BEGIN_ARGS(SSourceControlReview)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-164675"></a>

## SSourceControlReview::SLATE_END_ARGS

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 136 · prototype

```
SSourceControlReview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-164676"></a>

## SSourceControlReview::LoadChangelist

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 147 · prototype

```
void SSourceControlReview::LoadChangelist(const FString & Changelist)
```

[Разбор связанной реализации](symbols-0165.md#sym-164550)

Комментарий исходника

```
Pulls up changelist record from source control
@param Changelist Changelist number to get
```

<a id="sym-164677"></a>

## SSourceControlReview::OpenChangelist

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 155 · prototype

```
bool SSourceControlReview::OpenChangelist(const FString & Changelist)
```

[Разбор связанной реализации](symbols-0165.md#sym-164551)

Комментарий исходника

```
Open changelist for review together with filling in the UI as if it was loaded for review by user.

@param Changelist CL number to review
@return @c true if changelist was open for review and is loaded, @c false otherwise.
```

<a id="sym-164678"></a>

## SSourceControlReview::GetReviewCommentsForFile

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 162 · prototype

```
const TArray<FReviewComment> * SSourceControlReview::GetReviewCommentsForFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0165.md#sym-164552)

Комментарий исходника

```
Returns an array of review comments that are 
@param FilePath the file to retrieve comments from. (supports AssetDepotPaths and temp local file paths)
```

<a id="sym-164679"></a>

## SSourceControlReview::UpdateReviewComments

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 165 · prototype

```
void SSourceControlReview::UpdateReviewComments()
```

[Разбор связанной реализации](symbols-0165.md#sym-164553)

<a id="sym-164680"></a>

## SSourceControlReview::PostComment

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 166 · prototype

```
void SSourceControlReview::PostComment(FReviewComment & Comment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164554)

<a id="sym-164681"></a>

## SSourceControlReview::EditComment

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 167 · prototype

```
void SSourceControlReview::EditComment(FReviewComment & Comment)
```

[Разбор связанной реализации](symbols-0165.md#sym-164556)

<a id="sym-164682"></a>

## SSourceControlReview::GetReviewerUsername

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 168 · prototype

```
FString SSourceControlReview::GetReviewerUsername() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164558)

<a id="sym-164683"></a>

## SSourceControlReview::IsFileInReview

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 169 · prototype

```
bool SSourceControlReview::IsFileInReview(const FString & File) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164559)

<a id="sym-164684"></a>

## SSourceControlReview::AsDepotPath

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 173 · prototype

```
FString SSourceControlReview::AsDepotPath(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0165.md#sym-164560)

<a id="sym-164685"></a>

## SSourceControlReview::OnGetChangelistDetails

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 178 · prototype

```
void SSourceControlReview::OnGetChangelistDetails(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult,FString Changelist)
```

[Разбор связанной реализации](symbols-0165.md#sym-164564)

Комментарий исходника

```
Called when FGetChangelistDetails completes
```

<a id="sym-164686"></a>

## SSourceControlReview::OnGetReviewTopic

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 183 · prototype

```
void SSourceControlReview::OnGetReviewTopic(const FReviewTopic & Topic,const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0165.md#sym-164567)

Комментарий исходника

```
Called when FSwarmCommentsAPI::GetReviewTopicForCL completes
```

<a id="sym-164687"></a>

## SSourceControlReview::OnGetReviewComments

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 188 · prototype

```
void SSourceControlReview::OnGetReviewComments(const TArray<FReviewComment> & Comments,const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0165.md#sym-164569)

Комментарий исходника

```
Called when FSwarmCommentsAPI::OnGetReviewComments completes
```

<a id="sym-164688"></a>

## SSourceControlReview::OnInitReviewComments

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 189 · prototype

```
void SSourceControlReview::OnInitReviewComments(const TArray<FReviewComment> & Comments,const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0165.md#sym-164570)

<a id="sym-164689"></a>

## SSourceControlReview::OnGetFileFromSourceControl

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 195 · prototype

```
void SSourceControlReview::OnGetFileFromSourceControl(TSharedPtr<FChangelistFileData> ChangelistFileData)
```

[Разбор связанной реализации](symbols-0165.md#sym-164571)

Комментарий исходника

```
Called when file is retrieved from source control
@param ChangelistFileData carried through worker to be filled with information about retrieved file from source control
```

<a id="sym-164690"></a>

## SSourceControlReview::OnLoadComplete

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 200 · prototype

```
void SSourceControlReview::OnLoadComplete()
```

[Разбор связанной реализации](symbols-0165.md#sym-164572)

Комментарий исходника

```
Called when changelist details, changelist files, and changelist review info has all been retrieved
```

<a id="sym-164691"></a>

## SSourceControlReview::OnLoadChangelistClicked

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 202 · prototype

```
FReply SSourceControlReview::OnLoadChangelistClicked()
```

[Разбор связанной реализации](symbols-0165.md#sym-164574)

<a id="sym-164692"></a>

## SSourceControlReview::IsSourceControlActive

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 203 · prototype

```
bool SSourceControlReview::IsSourceControlActive() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164575)

<a id="sym-164693"></a>

## SSourceControlReview::LoadChangelistTooltip

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 204 · prototype

```
FText SSourceControlReview::LoadChangelistTooltip() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164576)

<a id="sym-164694"></a>

## SSourceControlReview::OnChangelistNumChanged

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 205 · prototype

```
void SSourceControlReview::OnChangelistNumChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0165.md#sym-164577)

<a id="sym-164695"></a>

## SSourceControlReview::OnChangelistNumCommitted

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 206 · prototype

```
void SSourceControlReview::OnChangelistNumCommitted(const FText & Text,ETextCommit::Type CommitMethod)
```

[Разбор связанной реализации](symbols-0165.md#sym-164578)

<a id="sym-164696"></a>

## SSourceControlReview::OnEnableCommentsButtonClicked

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 208 · prototype

```
FReply SSourceControlReview::OnEnableCommentsButtonClicked()
```

[Разбор связанной реализации](symbols-0165.md#sym-164579)

<a id="sym-164697"></a>

## SSourceControlReview::EnableCommentsButtonVisibility

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 209 · prototype

```
EVisibility SSourceControlReview::EnableCommentsButtonVisibility() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164580)

<a id="sym-164698"></a>

## SSourceControlReview::MakeCLComboOption

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 211 · prototype

```
TSharedRef<SWidget> SSourceControlReview::MakeCLComboOption(TSharedPtr<SourceControlReview::FChangelistLightInfo> Item) const
```

Реализация для этой записи пока не установлена.

<a id="sym-164699"></a>

## SSourceControlReview::OnCLComboSelection

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 212 · prototype

```
void SSourceControlReview::OnCLComboSelection(TSharedPtr<SourceControlReview::FChangelistLightInfo> Item,ESelectInfo::Type SelectInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-164700"></a>

## SSourceControlReview::SaveCLHistory

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 213 · prototype

```
void SSourceControlReview::SaveCLHistory()
```

[Разбор связанной реализации](symbols-0165.md#sym-164583)

<a id="sym-164701"></a>

## SSourceControlReview::LoadCLHistory

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 214 · prototype

```
void SSourceControlReview::LoadCLHistory()
```

[Разбор связанной реализации](symbols-0165.md#sym-164584)

<a id="sym-164702"></a>

## SSourceControlReview::SetLoading

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 220 · prototype

```
void SSourceControlReview::SetLoading(bool bInLoading)
```

[Разбор связанной реализации](symbols-0165.md#sym-164585)

Комментарий исходника

```
Sets bChangelistLoading and then fires the BP_SetLoading event
@param bInLoading when true flips visibility on loading bar and is also blocking from loading multiple changelists at the same time until loading is finished
```

<a id="sym-164703"></a>

## SSourceControlReview::IsLoading

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 225 · prototype

```
bool SSourceControlReview::IsLoading() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164586)

Комментарий исходника

```
True if the tool is currently loading a changelist
```

<a id="sym-164704"></a>

## SSourceControlReview::IsChangelistRecordValid

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 231 · prototype

```
bool SSourceControlReview::IsChangelistRecordValid(const TArray<TMap<FString,FString>> & InRecord) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164587)

Комментарий исходника

```
Checks changelist information to make sure it's valid for the diff tool
@param InRecord changelist record
```

<a id="sym-164705"></a>

## SSourceControlReview::SetFileSourceControlAction

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 238 · prototype

```
void SSourceControlReview::SetFileSourceControlAction(TSharedPtr<FChangelistFileData> ChangelistFileData,const FString & SourceControlAction)
```

[Разбор связанной реализации](symbols-0165.md#sym-164588)

Комментарий исходника

```
Sets the source control action type for the loaded file
@param ChangelistFileData carried through worker to be filled with information about retrieved file from source control
@param SourceControlAction source action operation type retrieved from source control
```

<a id="sym-164706"></a>

## SSourceControlReview::SetChangelistInfo

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 244 · prototype

```
void SSourceControlReview::SetChangelistInfo(const TMap<FString,FString> & InChangelistRecord,const FString & ChangelistNum)
```

[Разбор связанной реализации](symbols-0165.md#sym-164590)

Комментарий исходника

```
Sets changelist information Author, Description, Status and Depot name that changelist is going to
```

<a id="sym-164707"></a>

## SSourceControlReview::OnGenerateFileRow

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 246 · prototype

```
TSharedRef<ITableRow> SSourceControlReview::OnGenerateFileRow(TSharedPtr<FChangelistFileData> FileData,const TSharedRef<STableViewBase> & Table) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164591)

<a id="sym-164708"></a>

## SSourceControlReview::TrimSharedPath

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 251 · prototype

```
FString SSourceControlReview::TrimSharedPath(FString FullCLPath) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164592)

Комментарий исходника

```
Removes CurrentChangelistInfo.SharedPath from the beginning of FullCLPath
```

<a id="sym-164709"></a>

## SSourceControlReview::FixupRedirectors

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 253 · prototype

```
void SSourceControlReview::FixupRedirectors()
```

[Разбор связанной реализации](symbols-0165.md#sym-164596)

<a id="sym-164710"></a>

## SSourceControlReview::HeaderColumn

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 255 · prototype

```
SHeaderRow::FColumn::FArguments SSourceControlReview::HeaderColumn(FName HeaderName)
```

[Разбор связанной реализации](symbols-0165.md#sym-164598)

<a id="sym-164711"></a>

## SSourceControlReview::AsAssetPath

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 260 · prototype

```
FString SSourceControlReview::AsAssetPath(const FString & FullCLPath)
```

[Разбор связанной реализации](symbols-0165.md#sym-164599)

Комментарий исходника

```
Removes the game directory from the beginning of the FullCLPath
```

<a id="sym-164712"></a>

## SSourceControlReview::CommitTempChangelistNumToHistory

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 263 · prototype

```
void SSourceControlReview::CommitTempChangelistNumToHistory()
```

[Разбор связанной реализации](symbols-0165.md#sym-164561)

Комментарий исходника

```
helper function that sets bUncommittedChangelistNum to false and upgrades CLHistory[0] from a entry to an official one
```

<a id="sym-164713"></a>

## SSourceControlReview::RemoveUncommittedChangelistNumFromHistory

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 266 · prototype

```
void SSourceControlReview::RemoveUncommittedChangelistNumFromHistory()
```

[Разбор связанной реализации](symbols-0165.md#sym-164562)

Комментарий исходника

```
helper function that sets bUncommittedChangelistNum to false and removes CLHistory[0] if it's uncommitted
```

<a id="sym-164714"></a>

## SSourceControlReview::IncrementItemsLoaded

Plugins/Editor/ChangelistReview/Source/Public/SSourceControlReview.h, строка 271 · prototype

```
void SSourceControlReview::IncrementItemsLoaded()
```

[Разбор связанной реализации](symbols-0165.md#sym-164563)

<a id="sym-164715"></a>

## FColorGradingCommands::RegisterCommands

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingCommands.cpp, строка 7 · function

```
void FColorGradingCommands::RegisterCommands()
```

AST · строки 7–13

```
9 Вызывает UI_COMMAND(SaturationColorWheelVisibility, "Saturation", "Show or hide the saturation color wheel", EUserInterfaceActionType::ToggleButton, FInputChord())
10 Вызывает UI_COMMAND(ContrastColorWheelVisibility, "Constrast", "Show or hide the constrast color wheel", EUserInterfaceActionType::ToggleButton, FInputChord())
11 Вызывает UI_COMMAND(ColorWheelSliderOrientationHorizontal, "Right", "Puts the color wheel sliders to the right of the color wheel", EUserInterfaceActionType::RadioButton, FInputChord())
12 Вызывает UI_COMMAND(ColorWheelSliderOrientationVertical, "Below", "Puts the color wheel sliders below the color wheel", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-164716"></a>

## FColorGradingCommands::FColorGradingCommands

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingCommands.h, строка 15 · function

```
FColorGradingCommands::FColorGradingCommands()
```

AST · строки 15–18

```
16 Инициализирует — : TCommands<FColorGradingCommands>(TEXT("ColorGrading"), NSLOCTEXT("Contexts", "ColorGrading", "Display Cluster Color Grading"), NAME_None, FColorGradingEditorStyle::Get().GetStyleSetName())
18 Пустое тело функции.
```

<a id="sym-164717"></a>

## FColorGradingCommands::RegisterCommands

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingCommands.h, строка 20 · prototype

```
void FColorGradingCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0165.md#sym-164715)

<a id="sym-164718"></a>

## FFastColorStructCustomization::MakeInstance

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FFastColorStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFastColorStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FFastColorStructCustomization)
```

<a id="sym-164719"></a>

## FFastColorStructCustomization::CustomizeHeader

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 27 · function

```
void FFastColorStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–33

```
29 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-164720"></a>

## FFastColorStructCustomization::CustomizeChildren

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 35 · function

```
void FFastColorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-164721"></a>

## FColorPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 42 · function

```
bool FColorPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

AST · строки 42–45

```
44 Возвращает PropertyHandle.HasMetaData(TEXT("ColorGradingMode"))
```

<a id="sym-164722"></a>

## FColorGradingEditorDataModel::FColorGradingEditorDataModel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 48 · function

```
FColorGradingEditorDataModel::FColorGradingEditorDataModel()
```

AST · строки 48–63

```
50 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
52 Объявляет — FPropertyRowGeneratorArgs Args;
53 Записывает в PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
54 Вызывает PropertyRowGenerator->OnRowsRefreshed().AddRaw(this, &FColorGradingEditorDataModel::OnPropertyRowGeneratorRefreshed)
56 Объявляет — TSharedRef<FColorPropertyTypeIdentifier> ColorPropertyTypeIdentifier = MakeShared<FColorPropertyTypeIdentifier>();
60 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(NAME_Vector4, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFastColorStructCustomization::MakeInstance), ColorPropertyTypeIdentifier)
61 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(NAME_Vector4f, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFastColorStructCustomization::MakeInstance), ColorPropertyTypeIdentifier)
62 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(NAME_Vector4d, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFastColorStructCustomization::MakeInstance), ColorPropertyTypeIdentifier)
```

<a id="sym-164723"></a>

## FColorGradingEditorDataModel::GetObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 65 · function

```
TArray<TWeakObjectPtr<UObject>> FColorGradingEditorDataModel::GetObjects() const
```

AST · строки 65–73

```
67 Если (PropertyRowGenerator.IsValid())
69   Возвращает PropertyRowGenerator->GetSelectedObjects()
72 Возвращает TArray<TWeakObjectPtr<UObject>>()
```

<a id="sym-164724"></a>

## FColorGradingEditorDataModel::SetObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 75 · function

```
void FColorGradingEditorDataModel::SetObjects(const TArray<UObject * > & InObjects)
```

AST · строки 75–122

```
77 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FColorGradingEditorDataModel::SetObjects)
80 Объявляет — bool bUpdateDataModel = false;
81 Если (PropertyRowGenerator.IsValid())
83   Объявляет — const TArray<TWeakObjectPtr<UObject>>& CurrentObjects = PropertyRowGenerator->GetSelectedObjects();
85   Если (CurrentObjects.Num() != InObjects.Num())
87     Записывает в bUpdateDataModel значение true
89   Иначе
91     Перебор — for (UObject* NewObject : InObjects)
93       Если (!CurrentObjects.Contains(NewObject))
95         Записывает в bUpdateDataModel значение true
96         Выходит из ближайшего цикла или switch — break;
102 Если (bUpdateDataModel)
104   Вызывает Reset()
106   Перебор — for (const UObject* Object : InObjects)
108     Если (Object)
110       Вызывает InitializeDataModelGenerator(Object->GetClass())
114   Если (PropertyRowGenerator.IsValid())
116     Вызывает PropertyRowGenerator->SetObjects(InObjects)
119   Записывает в SelectedColorGradingGroupIndex значение ColorGradingGroups.Num() ? 0 : INDEX_NONE
120   Записывает в SelectedColorGradingElementIndex значение 0
```

<a id="sym-164725"></a>

## FColorGradingEditorDataModel::HasObjectOfType

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 124 · function

```
bool FColorGradingEditorDataModel::HasObjectOfType(const UClass * InClass) const
```

AST · строки 124–140

```
126 Если (PropertyRowGenerator.IsValid())
128   Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedObjects = PropertyRowGenerator->GetSelectedObjects();
130   Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
132     Если (Object.IsValid() && Object->GetClass()->IsChildOf(InClass))
134       Возвращает true
139 Возвращает false
```

<a id="sym-164726"></a>

## FColorGradingEditorDataModel::Reset

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 142 · function

```
void FColorGradingEditorDataModel::Reset()
```

AST · строки 142–159

```
144 Перебор — for (const TPair<TWeakObjectPtr<UClass>, TSharedPtr<IColorGradingEditorDataModelGenerator>>& GeneratorInstance : DataModelGeneratorInstances)
146   Вызывает GeneratorInstance.Value->Destroy(SharedThis(this), PropertyRowGenerator.ToSharedRef())
147   Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(GeneratorInstance.Key.Get())
150 Вызывает OnColorGradingGroupDeletedDelegate.Clear()
151 Вызывает OnColorGradingGroupRenamedDelegate.Clear()
153 Вызывает DataModelGeneratorInstances.Empty()
154 Вызывает ColorGradingGroups.Empty()
155 Записывает в SelectedColorGradingGroupIndex значение INDEX_NONE
156 Записывает в SelectedColorGradingElementIndex значение INDEX_NONE
157 Записывает в ColorGradingGroupToolBarWidget значение nullptr
158 Записывает в bShowColorGradingGroupToolBar значение false
```

<a id="sym-164727"></a>

## FColorGradingEditorDataModel::GetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 161 · function

```
void FColorGradingEditorDataModel::GetPanelState(FColorGradingPanelState & OutPanelState)
```

AST · строки 161–165

```
163 Записывает в OutPanelState.SelectedColorGradingGroup значение SelectedColorGradingGroupIndex
164 Записывает в OutPanelState.SelectedColorGradingElement значение SelectedColorGradingElementIndex
```

<a id="sym-164728"></a>

## FColorGradingEditorDataModel::SetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 167 · function

```
void FColorGradingEditorDataModel::SetPanelState(const FColorGradingPanelState & InPanelState)
```

AST · строки 167–202

```
169 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FColorGradingEditorDataModel::SetPanelState)
171 Записывает в SelectedColorGradingGroupIndex значение InPanelState.SelectedColorGradingGroup
172 Записывает в SelectedColorGradingElementIndex значение InPanelState.SelectedColorGradingElement
174 Объявляет — TArray<UObject*> ObjectsToControl;
175 Перебор — for (const TWeakObjectPtr<UObject>& Object : InPanelState.ControlledObjects)
177   Если (Object.IsValid())
179     Вызывает ObjectsToControl.Add(Object.Get())
183 Перебор — for (const UObject* Object : ObjectsToControl)
185   Если (Object)
187     Вызывает InitializeDataModelGenerator(Object->GetClass())
191 Если (PropertyRowGenerator.IsValid())
193   Вызывает PropertyRowGenerator->SetObjects(ObjectsToControl)
198 Если (SelectedColorGradingGroupIndex >= ColorGradingGroups.Num())
200   Записывает в SelectedColorGradingGroupIndex значение 0
```

<a id="sym-164729"></a>

## FColorGradingEditorDataModel::GetSelectedColorGradingGroup

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 204 · function

```
FColorGradingEditorDataModel::FColorGradingGroup * FColorGradingEditorDataModel::GetSelectedColorGradingGroup()
```

AST · строки 204–212

```
206 Если (SelectedColorGradingGroupIndex > INDEX_NONE && SelectedColorGradingGroupIndex < ColorGradingGroups.Num())
208   Возвращает &ColorGradingGroups[SelectedColorGradingGroupIndex]
211 Возвращает nullptr
```

<a id="sym-164730"></a>

## FColorGradingEditorDataModel::SetSelectedColorGradingGroup

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 214 · function

```
void FColorGradingEditorDataModel::SetSelectedColorGradingGroup(int32 InColorGradingGroupIndex)
```

AST · строки 214–238

```
216 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FColorGradingEditorDataModel::SetSelectedColorGradingGroup)
218 Записывает в SelectedColorGradingGroupIndex значение ColorGradingGroups.IsValidIndex(InColorGradingGroupIndex) ? InColorGradingGroupIndex : INDEX_NONE
221 Объявляет — const bool bHasColorGradingElements = ColorGradingGroups.IsValidIndex(SelectedColorGradingGroupIndex) && ColorGradingGroups[SelectedColorGradingGroupIndex].ColorGradingElements.Num() > 0;
222 Записывает в SelectedColorGradingElementIndex значение bHasColorGradingElements ? 0 : INDEX_NONE
224 Вызывает OnColorGradingGroupSelectionChangedDelegate.Broadcast()
228 Объявляет — TArray<UObject*> Objects;
229 Перебор — for (const TWeakObjectPtr<UObject>& WeakObj : PropertyRowGenerator->GetSelectedObjects())
231   Если (WeakObj.IsValid())
233     Вызывает Objects.Add(WeakObj.Get())
237 Вызывает PropertyRowGenerator->SetObjects(Objects)
```

<a id="sym-164731"></a>

## FColorGradingEditorDataModel::GetSelectedColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 240 · function

```
FColorGradingEditorDataModel::FColorGradingElement * FColorGradingEditorDataModel::GetSelectedColorGradingElement()
```

AST · строки 240–252

```
242 Если (SelectedColorGradingGroupIndex > INDEX_NONE && SelectedColorGradingGroupIndex < ColorGradingGroups.Num())
244   Объявляет — FColorGradingEditorDataModel::FColorGradingGroup& SelectedGroup = ColorGradingGroups[SelectedColorGradingGroupIndex];
245   Если (SelectedColorGradingElementIndex > INDEX_NONE && SelectedColorGradingElementIndex < SelectedGroup.ColorGradingElements.Num())
247     Возвращает &SelectedGroup.ColorGradingElements[SelectedColorGradingElementIndex]
251 Возвращает nullptr
```

<a id="sym-164732"></a>

## FColorGradingEditorDataModel::SetSelectedColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 254 · function

```
void FColorGradingEditorDataModel::SetSelectedColorGradingElement(int32 InColorGradingElementIndex)
```

AST · строки 254–258

```
256 Записывает в SelectedColorGradingElementIndex значение InColorGradingElementIndex
257 Вызывает OnColorGradingElementSelectionChangedDelegate.Broadcast()
```

<a id="sym-164733"></a>

## FColorGradingEditorDataModel::InitializeDataModelGenerator

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 260 · function

```
void FColorGradingEditorDataModel::InitializeDataModelGenerator(UClass * InClass)
```

AST · строки 260–278

```
262 Объявляет — UClass* CurrentClass = InClass;
263 Цикл с условием — while (CurrentClass)
265   Если (RegisteredDataModelGenerators.Contains(CurrentClass) && !DataModelGeneratorInstances.Contains(CurrentClass))
267     Если (RegisteredDataModelGenerators[CurrentClass].IsBound())
269       Объявляет — TSharedRef<IColorGradingEditorDataModelGenerator> Generator = RegisteredDataModelGenerators[CurrentClass].Execute();
270       Вызывает Generator->Initialize(SharedThis(this), PropertyRowGenerator.ToSharedRef())
272       Вызывает DataModelGeneratorInstances.Add(CurrentClass, Generator)
276   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
```

<a id="sym-164734"></a>

## FColorGradingEditorDataModel::GetDataModelGenerator

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 280 · function

```
TSharedPtr<IColorGradingEditorDataModelGenerator> FColorGradingEditorDataModel::GetDataModelGenerator(UClass * InClass) const
```

AST · строки 280–294

```
282 Объявляет — UClass* CurrentClass = InClass;
283 Цикл с условием — while (CurrentClass)
285   Если (DataModelGeneratorInstances.Contains(CurrentClass))
287     Возвращает DataModelGeneratorInstances[CurrentClass]
290   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
293 Возвращает nullptr
```

<a id="sym-164735"></a>

## FColorGradingEditorDataModel::OnPropertyRowGeneratorRefreshed

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorDataModel.cpp, строка 296 · function

```
void FColorGradingEditorDataModel::OnPropertyRowGeneratorRefreshed()
```

AST · строки 296–320

```
298 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FColorGradingEditorDataModel::OnPropertyRowGeneratorRefreshed)
300 Вызывает ColorGradingGroups.Empty()
302 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator->GetSelectedObjects();
304 Если (SelectedObjects.Num() == 1)
306   Объявляет — TWeakObjectPtr<UObject> SelectedObject = SelectedObjects[0];
308   Если (SelectedObject.IsValid())
310     Если (TSharedPtr<IColorGradingEditorDataModelGenerator> Generator = GetDataModelGenerator(SelectedObject->GetClass()))
312       Вызывает Generator->GenerateDataModel(*PropertyRowGenerator, *this)
319 Вызывает OnDataModelGeneratedDelegate.Broadcast()
```

<a id="sym-164736"></a>

## FColorGradingEditorModule::StartupModule

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.cpp, строка 26 · function

```
void FColorGradingEditorModule::StartupModule()
```

AST · строки 26–44

```
28 Вызывает FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator<APostProcessVolume>( FGetDetailsDataModelGenerator::CreateStatic(&FColorGradingDataModelGenerator_PostProcessVolume::MakeInstance))
31 Вызывает FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator<ACameraActor>( FGetDetailsDataModelGenerator::CreateStatic(&FColorGradingDataModelGenerator_CameraActor::MakeInstance))
34 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(APostProcessVolume::StaticClass())
35 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(ACineCameraActor::StaticClass())
36 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(ACameraActor::StaticClass())
38 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter(APostProcessVolume::StaticClass())
39 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter(ACameraActor::StaticClass())
41 Вызывает FColorGradingCommands::Register()
43 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FColorGradingEditorModule::OnFEngineLoopInitComplete)
```

<a id="sym-164737"></a>

## FColorGradingEditorModule::ShutdownModule

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.cpp, строка 46 · function

```
void FColorGradingEditorModule::ShutdownModule()
```

Передаёт управление MainPanel.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает MainPanel.Reset()
```

<a id="sym-164738"></a>

## FColorGradingEditorModule::OnFEngineLoopInitComplete

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.cpp, строка 51 · function

```
void FColorGradingEditorModule::OnFEngineLoopInitComplete()
```

AST · строки 51–57

```
53 Вызывает RegisterMenuItem()
55 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
56 Вызывает LevelEditorModule.OnRegisterLayoutExtensions().AddRaw(this, &FColorGradingEditorModule::RegisterLevelEditorLayout)
```

<a id="sym-164739"></a>

## FColorGradingEditorModule::RegisterMenuItem

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.cpp, строка 59 · function

```
void FColorGradingEditorModule::RegisterMenuItem()
```

AST · строки 59–70

```
61 Объявляет — FTabSpawnerEntry& BrowserSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner( ColorGradingPanelTabId, FOnSpawnTab::CreateRaw(this, &FColorGradingEditorModule::SpawnMainPanelTab)) .SetIcon(FSlateIcon(FColorGradingEditorStyle::Get().GetStyleSetName(), "ColorGrading.ToolbarButton")) .SetDisplayName(LOCTEXT("OpenColorGradingPanelMenuItem", "Color Grading")) .SetTooltipText(LOCTEXT("OpenColorGradingPanelTooltip", "Open the Color Grading panel, which contains extended controls for color grading")) .SetMenuType(ETabSpawnerMenuType::Enabled);
69 Вызывает BrowserSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory())
```

<a id="sym-164740"></a>

## FColorGradingEditorModule::SpawnMainPanelTab

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.cpp, строка 72 · function

```
TSharedRef<SDockTab> FColorGradingEditorModule::SpawnMainPanelTab(const FSpawnTabArgs & Args)
```

AST · строки 72–84

```
74 Если (!MainPanel.IsValid())
76   Вызывает SAssignNew(MainPanel, SColorGradingPanel) .SelectionInterface(MakeShared<FColorGradingMixerSelectionInterface>())
80 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab).TabRole(ETabRole::NomadTab);
81 Вызывает DockTab->SetContent(MainPanel.ToSharedRef())
83 Возвращает DockTab
```

<a id="sym-164741"></a>

## FColorGradingEditorModule::RegisterLevelEditorLayout

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.cpp, строка 86 · function

```
void FColorGradingEditorModule::RegisterLevelEditorLayout(FLayoutExtender & Extender)
```

AST · строки 86–94

```
89 Вызывает Extender.ExtendLayout( FTabId("ContentBrowserTab1"), ELayoutExtensionPosition::Before, FTabManager::FTab(FTabId(ColorGradingPanelTabId), ETabState::ClosedTab) )
```

<a id="sym-164742"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.cpp, строка 96 · prototype

```
IMPLEMENT_MODULE(FColorGradingEditorModule,ColorGradingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-164743"></a>

## FColorGradingEditorModule::StartupModule

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.h, строка 20 · prototype

```
void FColorGradingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164736)

Комментарий исходника

```
~ IColorGradingEditor interface
```

<a id="sym-164744"></a>

## FColorGradingEditorModule::ShutdownModule

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.h, строка 21 · prototype

```
void FColorGradingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0165.md#sym-164737)

<a id="sym-164745"></a>

## FColorGradingEditorModule::GetColorGradingTabSpawnerId

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.h, строка 22 · function

```
FName FColorGradingEditorModule::GetColorGradingTabSpawnerId() const
```

AST · строки 22–22

```
22 Возвращает ColorGradingPanelTabId
```

<a id="sym-164746"></a>

## FColorGradingEditorModule::OnFEngineLoopInitComplete

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.h, строка 27 · prototype

```
void FColorGradingEditorModule::OnFEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0165.md#sym-164738)

Комментарий исходника

```
Called right before the engine starts ticking
```

<a id="sym-164747"></a>

## FColorGradingEditorModule::RegisterLevelEditorLayout

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.h, строка 30 · prototype

```
void FColorGradingEditorModule::RegisterLevelEditorLayout(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-0165.md#sym-164741)

Комментарий исходника

```
Register the level editor layout extension for the Color Grading panel
```

<a id="sym-164748"></a>

## FColorGradingEditorModule::RegisterMenuItem

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.h, строка 33 · prototype

```
void FColorGradingEditorModule::RegisterMenuItem()
```

[Разбор связанной реализации](symbols-0165.md#sym-164739)

Комментарий исходника

```
Register the menu item that opens the Color Grading panel
```

<a id="sym-164749"></a>

## FColorGradingEditorModule::SpawnMainPanelTab

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorModule.h, строка 36 · prototype

```
TSharedRef<SDockTab> FColorGradingEditorModule::SpawnMainPanelTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0165.md#sym-164740)

Комментарий исходника

```
Spawn the tab containing the Color Grading panel
```

<a id="sym-164750"></a>

## FColorGradingEditorStyle::FColorGradingEditorStyle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorStyle.h, строка 18 · function

```
FColorGradingEditorStyle::FColorGradingEditorStyle()
```

AST · строки 18–32

```
19 Инициализирует — : FSlateStyleSet("ColorGradingEditorStyle")
21 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
26 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/ColorGrading/Content/Icons/"))
27 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
29 Вызывает Set("ColorGrading.ToolbarButton", new IMAGE_BRUSH_SVG("ColorGrading", Icon16x16))
31 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-164751"></a>

## FColorGradingEditorStyle::~FColorGradingEditorStyle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorStyle.h, строка 34 · function

```
FColorGradingEditorStyle::~FColorGradingEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-164752"></a>

## FColorGradingEditorStyle::Get

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorStyle.h, строка 39 · function

```
FColorGradingEditorStyle & FColorGradingEditorStyle::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FColorGradingEditorStyle Inst;
42 Возвращает Inst
```

<a id="sym-164753"></a>

## ColorGradingEditorUtil::MakeColorGradingLaunchButton

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorUtil.cpp, строка 18 · function

```
TSharedRef<SWidget> ColorGradingEditorUtil::MakeColorGradingLaunchButton(bool bWrapInBox)
```

AST · строки 18–62

```
20 Объявляет — TSharedRef<SWidget> Result = SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked_Lambda([]() { FLevelEditorModule& LevelEditor = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor"); LevelEditor.GetLevelEditorTabManager()->TryInvokeTab(IColorGradingEditor::Get().GetColorGradingTabSpawnerId()); return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FColorGradingEditorStyle::Get().GetBrush("ColorGrading.ToolbarButton")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")) .Text(NSLOCTEXT("ColorCorrectWindowDetails", "OpenColorGrading", "Open Color Grading")) ] ];
51 Если (bWrapInBox)
53   Записывает в Result значение SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0, 2) [ Result ]
61 Возвращает Result
```

<a id="sym-164754"></a>

## ColorGradingEditorUtil::MakeColorGradingLaunchButton::__anon40aa4c820102

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingEditorUtil.cpp, строка 24 · function

```
ColorGradingEditorUtil::MakeColorGradingLaunchButton::__anon40aa4c820102()
```

Лямбда AST · строки 24–28

```
23 Захват лямбды — []
25 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
26 Вызывает LevelEditor.GetLevelEditorTabManager()->TryInvokeTab(IColorGradingEditor::Get().GetColorGradingTabSpawnerId())
27 Возвращает FReply::Handled()
```

<a id="sym-164755"></a>

## UColorGradingMixerObjectFilter::GetObjectClassesToFilter

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 14 · function

```
TSet<UClass * > UColorGradingMixerObjectFilter::GetObjectClassesToFilter() const
```

Возвращает результат FColorGradingMixerObjectFilterRegistry::GetObjectClassesToFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FColorGradingMixerObjectFilterRegistry::GetObjectClassesToFilter()
```

<a id="sym-164756"></a>

## UColorGradingMixerObjectFilter::GetObjectClassesToPlace

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 19 · function

```
TSet<TSubclassOf<AActor>> UColorGradingMixerObjectFilter::GetObjectClassesToPlace() const
```

Возвращает результат FColorGradingMixerObjectFilterRegistry::GetActorClassesToPlace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColorGradingMixerObjectFilterRegistry::GetActorClassesToPlace()
```

<a id="sym-164757"></a>

## UColorGradingMixerObjectFilter::FindAssociatedActors

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 24 · function

```
TArray<AActor * > UColorGradingMixerObjectFilter::FindAssociatedActors(AActor * InActor) const
```

AST · строки 24–35

```
26 Если (InActor)
28   Если (const IColorGradingMixerObjectHierarchyConfig* Config = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(InActor->GetClass()))
30     Возвращает Config->FindAssociatedActors(InActor)
34 Возвращает {}
```

<a id="sym-164758"></a>

## UColorGradingMixerObjectFilter::GetActorSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 37 · function

```
TArray<FObjectMixerEditorActorSubObject> UColorGradingMixerObjectFilter::GetActorSubObjects(AActor * InActor) const
```

AST · строки 37–48

```
39 Если (InActor)
41   Если (const IColorGradingMixerObjectHierarchyConfig* Config = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(InActor->GetClass()))
43     Возвращает Config->GetActorSubObjects(InActor)
47 Возвращает {}
```

<a id="sym-164759"></a>

## UColorGradingMixerObjectFilter::IsActorAssociated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 51 · function

```
bool UColorGradingMixerObjectFilter::IsActorAssociated(AActor * Actor,AActor * AssociatedActor) const
```

AST · строки 51–62

```
53 Если (Actor && AssociatedActor)
55   Если (const IColorGradingMixerObjectHierarchyConfig* Config = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(Actor->GetClass()))
57     Возвращает Config->IsActorAssociated(Actor, AssociatedActor)
61 Возвращает false
```

<a id="sym-164760"></a>

## UColorGradingMixerObjectFilter::HasCustomDropHandling

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 64 · function

```
bool UColorGradingMixerObjectFilter::HasCustomDropHandling(const ISceneOutlinerTreeItem & DropTarget) const
```

AST · строки 64–75

```
66 Если (const UObject* TargetObject = GetObjectForTreeItem(DropTarget))
68   Если (const IColorGradingMixerObjectHierarchyConfig* Config = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(TargetObject->GetClass()))
70     Возвращает Config->HasCustomDropHandling()
74 Возвращает false
```

<a id="sym-164761"></a>

## UColorGradingMixerObjectFilter::ValidateDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 77 · function

```
FSceneOutlinerDragValidationInfo UColorGradingMixerObjectFilter::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 77–88

```
79 Если (UObject* TargetObject = GetObjectForTreeItem(DropTarget))
81   Если (const IColorGradingMixerObjectHierarchyConfig* Config = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(TargetObject->GetClass()))
83     Возвращает Config->ValidateDrop(TargetObject, Payload)
87 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-164762"></a>

## UColorGradingMixerObjectFilter::OnDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 90 · function

```
void UColorGradingMixerObjectFilter::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 90–105

```
92 Если (UObject* TargetObject = GetObjectForTreeItem(DropTarget))
94   Если (const IColorGradingMixerObjectHierarchyConfig* Config = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(TargetObject->GetClass()))
96     Если (Config->OnDrop(TargetObject, Payload, ValidationInfo))
98       Если (ISceneOutliner* SceneOutliner = DropTarget.WeakSceneOutliner.Pin().Get())
100         Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-164763"></a>

## UColorGradingMixerObjectFilter::GetPropertiesThatRequireListRefresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 107 · function

```
TSet<FName> UColorGradingMixerObjectFilter::GetPropertiesThatRequireListRefresh() const
```

AST · строки 107–120

```
109 Объявляет — TSet<FName> PropertyNames;
111 Перебор — for (UClass* Class : FColorGradingMixerObjectFilterRegistry::GetObjectClassesToFilter())
113   Если (const IColorGradingMixerObjectHierarchyConfig* Config = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(Class))
115     Вызывает PropertyNames.Append(Config->GetPropertiesThatRequireListRefresh())
119 Возвращает MoveTemp(PropertyNames)
```

<a id="sym-164764"></a>

## UColorGradingMixerObjectFilter::OnContextMenuContextCreated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 122 · function

```
void UColorGradingMixerObjectFilter::OnContextMenuContextCreated(FToolMenuContext & Context) const
```

AST · строки 122–125

```
124 Вызывает Context.AddObject(NewObject<UColorGradingMixerContextObject>())
```

<a id="sym-164765"></a>

## UColorGradingMixerObjectFilter::GetObjectForTreeItem

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.cpp, строка 127 · function

```
UObject * UColorGradingMixerObjectFilter::GetObjectForTreeItem(const ISceneOutlinerTreeItem & TreeItem) const
```

AST · строки 127–140

```
129 Если (const FActorTreeItem* ActorTreeItem = TreeItem.CastTo<FActorTreeItem>())
131   Возвращает ActorTreeItem->Actor.Get()
134 Если (const FComponentTreeItem* ComponentTreeItem = TreeItem.CastTo<FComponentTreeItem>())
136   Возвращает ComponentTreeItem->Component.Get()
139 Возвращает nullptr
```

<a id="sym-164766"></a>

## UColorGradingMixerObjectFilter::GetObjectClassesToFilter

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 17 · prototype

```
UE_API TSet<UClass * > UColorGradingMixerObjectFilter::GetObjectClassesToFilter() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164755)

<a id="sym-164767"></a>

## UColorGradingMixerObjectFilter::GetObjectClassesToPlace

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 18 · prototype

```
UE_API TSet<TSubclassOf<AActor>> UColorGradingMixerObjectFilter::GetObjectClassesToPlace() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164756)

<a id="sym-164768"></a>

## UColorGradingMixerObjectFilter::FindAssociatedActors

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 19 · prototype

```
UE_API TArray<AActor * > UColorGradingMixerObjectFilter::FindAssociatedActors(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164757)

<a id="sym-164769"></a>

## UColorGradingMixerObjectFilter::GetActorSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 20 · prototype

```
UE_API TArray<FObjectMixerEditorActorSubObject> UColorGradingMixerObjectFilter::GetActorSubObjects(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164758)

<a id="sym-164770"></a>

## UColorGradingMixerObjectFilter::IsActorAssociated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 21 · prototype

```
UE_API bool UColorGradingMixerObjectFilter::IsActorAssociated(AActor * Actor,AActor * AssociatedActor) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164759)

<a id="sym-164771"></a>

## UColorGradingMixerObjectFilter::HasCustomDropHandling

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 22 · prototype

```
UE_API bool UColorGradingMixerObjectFilter::HasCustomDropHandling(const ISceneOutlinerTreeItem & DropTarget) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164760)

<a id="sym-164772"></a>

## UColorGradingMixerObjectFilter::ValidateDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 23 · prototype

```
UE_API FSceneOutlinerDragValidationInfo UColorGradingMixerObjectFilter::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164761)

<a id="sym-164773"></a>

## UColorGradingMixerObjectFilter::OnDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 24 · prototype

```
UE_API void UColorGradingMixerObjectFilter::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164762)

<a id="sym-164774"></a>

## UColorGradingMixerObjectFilter::GetPropertiesThatRequireListRefresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 25 · prototype

```
UE_API TSet<FName> UColorGradingMixerObjectFilter::GetPropertiesThatRequireListRefresh() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164763)

<a id="sym-164775"></a>

## UColorGradingMixerObjectFilter::OnContextMenuContextCreated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 26 · prototype

```
UE_API void UColorGradingMixerObjectFilter::OnContextMenuContextCreated(FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164764)

<a id="sym-164776"></a>

## UColorGradingMixerObjectFilter::GetShowTransientObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 28 · function

```
bool UColorGradingMixerObjectFilter::GetShowTransientObjects() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-164777"></a>

## UColorGradingMixerObjectFilter::GetColumnsToShowByDefault

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 33 · function

```
TSet<FName> UColorGradingMixerObjectFilter::GetColumnsToShowByDefault() const
```

AST · строки 33–36

```
35 Возвращает {}
```

<a id="sym-164778"></a>

## UColorGradingMixerObjectFilter::GetColumnsToExclude

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 38 · function

```
TSet<FName> UColorGradingMixerObjectFilter::GetColumnsToExclude() const
```

AST · строки 38–41

```
40 Возвращает {}
```

<a id="sym-164779"></a>

## UColorGradingMixerObjectFilter::GetForceAddedColumns

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 43 · function

```
TSet<FName> UColorGradingMixerObjectFilter::GetForceAddedColumns() const
```

AST · строки 43–46

```
45 Возвращает {}
```

<a id="sym-164780"></a>

## UColorGradingMixerObjectFilter::ShouldIncludeUnsupportedProperties

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 48 · function

```
bool UColorGradingMixerObjectFilter::ShouldIncludeUnsupportedProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-164781"></a>

## UColorGradingMixerObjectFilter::ShouldAllowHybridRows

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 53 · function

```
bool UColorGradingMixerObjectFilter::ShouldAllowHybridRows() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–59

```
58 Возвращает false
```

<a id="sym-164782"></a>

## UColorGradingMixerObjectFilter::ShouldAllowColumnCustomizationByUser

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 61 · function

```
bool UColorGradingMixerObjectFilter::ShouldAllowColumnCustomizationByUser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–64

```
63 Возвращает false
```

<a id="sym-164783"></a>

## UColorGradingMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 66 · function

```
EObjectMixerInheritanceInclusionOptions UColorGradingMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions() const
```

AST · строки 66–69

```
68 Возвращает EObjectMixerInheritanceInclusionOptions::IncludeAllParentsAndChildren
```

<a id="sym-164784"></a>

## UColorGradingMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 71 · function

```
EObjectMixerInheritanceInclusionOptions UColorGradingMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions() const
```

AST · строки 71–74

```
73 Возвращает EObjectMixerInheritanceInclusionOptions::None
```

<a id="sym-164785"></a>

## UColorGradingMixerObjectFilter::GetObjectForTreeItem

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilter.h, строка 78 · prototype

```
UE_API UObject * UColorGradingMixerObjectFilter::GetObjectForTreeItem(const ISceneOutlinerTreeItem & TreeItem) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164765)

Комментарий исходника

```
Given a tree item, get the object it represents
```

<a id="sym-164786"></a>

## FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilterRegistry.cpp, строка 5 · function

```
const IColorGradingMixerObjectHierarchyConfig * FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(TSubclassOf<AActor> Class)
```

AST · строки 5–29

```
7 Если (TSharedPtr<IColorGradingMixerObjectHierarchyConfig>* Config = HierarchyConfigInstances.Find(Class))
9   Возвращает Config->Get()
13 Цикл с условием — while (Class)
15   Если (FGetObjectHierarchyConfig* ConfigDelegate = HierarchyConfigs.Find(Class))
17     Объявляет — TSharedRef<IColorGradingMixerObjectHierarchyConfig> Config = ConfigDelegate->Execute();
18     Вызывает HierarchyConfigInstances.Emplace(Class, Config)
20     Возвращает Config.ToSharedPtr().Get()
23   Записывает в Class значение Class->GetSuperClass()
27 Вызывает HierarchyConfigInstances.Add(Class, nullptr)
28 Возвращает nullptr
```

<a id="sym-164787"></a>

## FColorGradingMixerObjectFilterRegistry::CreateSelectionHandlers

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerObjectFilterRegistry.cpp, строка 31 · function

```
TArray<TSharedPtr<IColorGradingMixerSelectionHandler>> FColorGradingMixerObjectFilterRegistry::CreateSelectionHandlers()
```

AST · строки 31–44

```
33 Объявляет — TArray<TSharedPtr<IColorGradingMixerSelectionHandler>> Handlers;
35 Перебор — for (const FGetSelectionHandler& CreateHandlerDelegate : SelectionHandlers)
37   Если (CreateHandlerDelegate.IsBound())
39     Вызывает Handlers.Add(CreateHandlerDelegate.Execute())
43 Возвращает Handlers
```

<a id="sym-164788"></a>

## FColorGradingMixerSelectionInterface::FColorGradingMixerSelectionInterface

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.cpp, строка 7 · function

```
FColorGradingMixerSelectionInterface::FColorGradingMixerSelectionInterface()
```

AST · строки 7–14

```
9 Записывает в SelectionHandlers значение FColorGradingMixerObjectFilterRegistry::CreateSelectionHandlers()
10 Перебор — for (const TSharedPtr<IColorGradingMixerSelectionHandler>& Handler : SelectionHandlers)
12   Вызывает Handler->OnSelectionChanged.BindRaw(this, &FColorGradingMixerSelectionInterface::OnEditorSelectionChanged)
```

<a id="sym-164789"></a>

## FColorGradingMixerSelectionInterface::SelectSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.cpp, строка 16 · function

```
void FColorGradingMixerSelectionInterface::SelectSubObjects(const TArray<UObject * > & InSelectedSubObjects,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 16–31

```
18 Перебор — for (const TSharedPtr<IColorGradingMixerSelectionHandler>& Handler : SelectionHandlers)
20   Объявляет — TArray<UObject*> Subselection;
21   Перебор — for (UObject* Object : InSelectedSubObjects)
23     Если (Handler->CanSelectSubObject(Object))
25       Вызывает Subselection.Add(Object)
29   Вызывает Handler->SelectSubObjects(Subselection, bShouldSelect, bSelectEvenIfHidden)
```

<a id="sym-164790"></a>

## FColorGradingMixerSelectionInterface::GetSelectedSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.cpp, строка 33 · function

```
TArray<UObject * > FColorGradingMixerSelectionInterface::GetSelectedSubObjects() const
```

AST · строки 33–43

```
35 Объявляет — TArray<UObject*> SelectedSubObjects;
37 Перебор — for (const TSharedPtr<IColorGradingMixerSelectionHandler>& Handler : SelectionHandlers)
39   Вызывает SelectedSubObjects.Append(Handler->GetSelectedSubObjectsInEditor())
42 Возвращает SelectedSubObjects
```

<a id="sym-164791"></a>

## FColorGradingMixerSelectionInterface::OnEditorSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.cpp, строка 45 · function

```
void FColorGradingMixerSelectionInterface::OnEditorSelectionChanged()
```

AST · строки 45–48

```
47 Вызывает OnSelectionChanged().Broadcast()
```

<a id="sym-164792"></a>

## FColorGradingMixerSelectionInterface::FColorGradingMixerSelectionInterface

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.h, строка 13 · prototype

```
FColorGradingMixerSelectionInterface::FColorGradingMixerSelectionInterface()
```

[Разбор связанной реализации](symbols-0165.md#sym-164788)

<a id="sym-164793"></a>

## FColorGradingMixerSelectionInterface::SelectSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.h, строка 16 · prototype

```
void FColorGradingMixerSelectionInterface::SelectSubObjects(const TArray<UObject * > & InSelectedSubObjects,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0165.md#sym-164789)

Комментарий исходника

```
~ Begin IObjectMixerSelectionInterface interface
```

<a id="sym-164794"></a>

## FColorGradingMixerSelectionInterface::GetSelectedSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.h, строка 17 · prototype

```
TArray<UObject * > FColorGradingMixerSelectionInterface::GetSelectedSubObjects() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164790)

<a id="sym-164795"></a>

## FColorGradingMixerSelectionInterface::OnEditorSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/ColorGradingMixerSelectionInterface.h, строка 21 · prototype

```
void FColorGradingMixerSelectionInterface::OnEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-0165.md#sym-164791)

<a id="sym-164796"></a>

## MakePropertyTransactional

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 24 · function

```
TSharedPtr<IPropertyHandle> MakePropertyTransactional(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 24–51

```
26 Если (PropertyHandle.IsValid())
28   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle] { TArray<UObject*> OuterObjects; PropertyHandle->GetOuterObjects(OuterObjects); for (UObject* Object : OuterObjects) { if (!Object) { continue; } if (!Object->HasAnyFlags(RF_Transactional)) { Object->SetFlags(RF_Transactional); } SaveToTransactionBuffer(Object, false); SnapshotTransactionBuffer(Object); } }))
50 Возвращает PropertyHandle
```

<a id="sym-164797"></a>

## MakePropertyTransactional::__anon8c1bbaa40102

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 29 · function

```
MakePropertyTransactional::__anon8c1bbaa40102
```

Лямбда AST · строки 29–47

```
28 Захват лямбды — [PropertyHandle]
30 Объявляет — TArray<UObject*> OuterObjects;
31 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
32 Перебор — for (UObject* Object : OuterObjects)
34   Если (!Object)
36     Переходит к следующей итерации — continue;
39   Если (!Object->HasAnyFlags(RF_Transactional))
41     Вызывает Object->SetFlags(RF_Transactional)
44   Вызывает SaveToTransactionBuffer(Object, false)
45   Вызывает SnapshotTransactionBuffer(Object)
```

<a id="sym-164798"></a>

## FColorGradingDataModelGenerator_CameraActor::MakeInstance

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 53 · function

```
TSharedRef<IColorGradingEditorDataModelGenerator> FColorGradingDataModelGenerator_CameraActor::MakeInstance()
```

AST · строки 53–56

```
55 Возвращает MakeShareable(new FColorGradingDataModelGenerator_CameraActor())
```

<a id="sym-164799"></a>

## FCameraComponentCustomization::CustomizeDetails

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 61 · function

```
void FCameraComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 61–132

```
63 Объявляет — TArray<FName> Categories;
64 Вызывает DetailBuilder.GetCategoryNames(Categories)
66 Перебор — for (const FName& Category : Categories)
68   Вызывает DetailBuilder.HideCategory(Category)
72 Вызывает DetailBuilder.HideCategory(TEXT("TransformCommon"))
74 Объявляет — IDetailCategoryBuilder& ElementsCategoryBuilder = DetailBuilder.EditCategory(TEXT("ColorGradingElements"));
76 Объявляет — TSharedRef<IPropertyHandle> PostProcessSettingsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, PostProcessSettings));
80 Объявляет — uint32 NumChildren;
81 Вызывает PostProcessSettingsHandle->GetNumChildren(NumChildren)
82 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
84   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PostProcessSettingsHandle->GetChildHandle(Index);
86   Если (ChildHandle && ChildHandle->HasMetaData(TEXT("ColorGradingMode")))
88     Вызывает ElementsCategoryBuilder.AddProperty(ChildHandle)
95 Объявляет — IDetailCategoryBuilder& DetailExposureCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Exposure"), LOCTEXT("DetailView_ExposureDisplayName", "Exposure"));
96 Вызывает DetailExposureCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, AutoExposureBias))))
98 Объявляет — IDetailCategoryBuilder& DetailColorGradingCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_ColorGrading"), LOCTEXT("DetailView_ColorGradingDisplayName", "Color Grading"));
99 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, ColorCorrectionShadowsMax))))
100 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, ColorCorrectionHighlightsMin))))
101 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, ColorCorrectionHighlightsMax))))
103 Объявляет — IDetailCategoryBuilder& DetailWhiteBalanceCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_WhiteBalance"), LOCTEXT("DetailView_WhiteBalanceDisplayName", "White Balance"));
104 Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, TemperatureType)))
105 Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, WhiteTemp))))
106 Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, WhiteTint))))
108 Объявляет — IDetailCategoryBuilder& DetailMiscCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Misc"), LOCTEXT("DetailView_MiscDisplayName", "Misc"));
109 Вызывает DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, BlueCorrection))))
110 Вызывает DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, ExpandGamut))))
111 Вызывает DetailMiscCategoryBuilder.AddProperty(PostProcessSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, SceneColorTint)))
114 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { const TMap<FName, int32> SortOrder = { { TEXT("DetailView_Exposure"), 0}, { TEXT("DetailView_ColorGrading"), 1}, { TEXT("DetailView_WhiteBalance"), 2}, { TEXT("DetailView_Misc"), 3} }; for (const TPair<FName, int32>& SortPair : SortOrder) { if (CategoryMap.Contains(SortPair.Key)) { CategoryMap[SortPair.Key]->SetSortOrder(SortPair.Value); } } })
```

<a id="sym-164800"></a>

## FCameraComponentCustomization::CustomizeDetails::__anon8c1bbaa40202

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 115 · function

```
FCameraComponentCustomization::CustomizeDetails::__anon8c1bbaa40202(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 115–131

```
114 Захват лямбды — []
116 Объявляет — const TMap<FName, int32> SortOrder = { { TEXT("DetailView_Exposure"), 0}, { TEXT("DetailView_ColorGrading"), 1}, { TEXT("DetailView_WhiteBalance"), 2}, { TEXT("DetailView_Misc"), 3} };
124 Перебор — for (const TPair<FName, int32>& SortPair : SortOrder)
126   Если (CategoryMap.Contains(SortPair.Key))
128     Вызывает CategoryMap[SortPair.Key]->SetSortOrder(SortPair.Value)
```

<a id="sym-164801"></a>

## FColorGradingDataModelGenerator_CameraActor::Initialize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 135 · function

```
void FColorGradingDataModelGenerator_CameraActor::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 135–141

```
137 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(UCameraComponent::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([] { return MakeShared<FCameraComponentCustomization>(); }))
```

<a id="sym-164802"></a>

## FColorGradingDataModelGenerator_CameraActor::Initialize::__anon8c1bbaa40302

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 138 · function

```
FColorGradingDataModelGenerator_CameraActor::Initialize::__anon8c1bbaa40302
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — []
139 Возвращает MakeShared<FCameraComponentCustomization>()
```

<a id="sym-164803"></a>

## FColorGradingDataModelGenerator_CameraActor::Destroy

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 143 · function

```
void FColorGradingDataModelGenerator_CameraActor::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 143–146

```
145 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(UCameraComponent::StaticClass())
```

<a id="sym-164804"></a>

## FColorGradingDataModelGenerator_CameraActor::GenerateDataModel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 148 · function

```
void FColorGradingDataModelGenerator_CameraActor::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

AST · строки 148–257

```
151 Объявляет — TArray<TWeakObjectPtr<UCameraComponent>> SelectedCameras;
152 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
154 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
156   Если (SelectedObject.IsValid() && SelectedObject->IsA<ACameraActor>())
158     Объявляет — TWeakObjectPtr<ACameraActor> SelectedActor = CastChecked<ACameraActor>(SelectedObject.Get());
159     Если (UCameraComponent* SelectedComponent = SelectedActor->GetComponentByClass<UCameraComponent>())
161       Вызывает SelectedCameras.Add(SelectedComponent)
166 Если (!SelectedCameras.Num())
168   Завершает вызов без значения
172 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootNodes = PropertyRowGenerator.GetRootTreeNodes();
173 Объявляет — const TSharedRef<IDetailTreeNode>* ColorGradingElementsPtr = RootNodes.FindByPredicate([](const TSharedRef<IDetailTreeNode>& Node) { return Node->GetNodeName() == TEXT("ColorGradingElements"); });
178 Если (!ColorGradingElementsPtr)
180   Завершает вызов без значения
184 Объявляет — FColorGradingEditorDataModel::FColorGradingGroup ColorGradingGroup;
185 Записывает в ColorGradingGroup.DetailsViewCategories значение { TEXT("DetailView_Exposure"), TEXT("DetailView_ColorGrading"), TEXT("DetailView_WhiteBalance"), TEXT("DetailView_Misc") }
194 Объявляет — const TSharedRef<IDetailTreeNode> ColorGradingElementsNode = *ColorGradingElementsPtr;
195 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ColorGradingPropertyNodes;
196 Вызывает ColorGradingElementsNode->GetChildren(ColorGradingPropertyNodes)
198 Объявляет — TMap<FString, FColorGradingEditorDataModel::FColorGradingElement> ColorGradingElements;
200 Перебор — for (const TSharedRef<IDetailTreeNode>& PropertyNode : ColorGradingPropertyNodes)
202   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyNode->CreatePropertyHandle();
204   Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
206     Объявляет — FString CategoryName = TEXT("");
207     Объявляет — FString GroupName = TEXT("");
208     Вызывает PropertyHandle->GetDefaultCategoryName().ToString().Split(TEXT("|"), &CategoryName, &GroupName)
210     Если (!ColorGradingElements.Contains(GroupName))
212       Объявляет — FColorGradingEditorDataModel::FColorGradingElement& ColorGradingElement = ColorGradingElements.Add(GroupName);
213       Записывает в ColorGradingElement.DisplayName значение FText::FromString(GroupName)
216     Вызывает AddPropertyToColorGradingElement(PropertyHandle, ColorGradingElements[GroupName])
220 Вызывает ColorGradingElements.GenerateValueArray(ColorGradingGroup.ColorGradingElements)
223 Объявляет — const TWeakObjectPtr<ACameraActor> FirstCameraActor = Cast<ACameraActor>(SelectedCameras[0]->GetAttachmentRootActor());
225 Записывает в ColorGradingGroup.GroupHeaderWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1, 6, 1)) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FClassIconFinder::FindIconForActor(FirstCameraActor)) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(MakeAttributeLambda([WeakActor = FirstCameraActor]() { return WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorLabel()) : FText::GetEmpty(); })) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ]
256 Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(ColorGradingGroup)
```

<a id="sym-164805"></a>

## FColorGradingDataModelGenerator_CameraActor::GenerateDataModel::__anon8c1bbaa40402

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 174 · function

```
FColorGradingDataModelGenerator_CameraActor::GenerateDataModel::__anon8c1bbaa40402(const TSharedRef<IDetailTreeNode>& Node)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — []
175 Возвращает Node->GetNodeName() == TEXT("ColorGradingElements")
```

<a id="sym-164806"></a>

## FColorGradingDataModelGenerator_CameraActor::GenerateDataModel::__anon8c1bbaa40502

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 248 · function

```
FColorGradingDataModelGenerator_CameraActor::GenerateDataModel::__anon8c1bbaa40502()
```

Лямбда AST · строки 248–252

```
247 Захват лямбды — [WeakActor = FirstCameraActor]
249 Возвращает WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorLabel()) : FText::GetEmpty()
```

<a id="sym-164807"></a>

## FColorGradingDataModelGenerator_CameraActor::AddPropertyToColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.cpp, строка 259 · function

```
void FColorGradingDataModelGenerator_CameraActor::AddPropertyToColorGradingElement(const TSharedPtr<IPropertyHandle> & PropertyHandle,FColorGradingEditorDataModel::FColorGradingElement & ColorGradingElement)
```

AST · строки 259–286

```
261 Объявляет — const FString ColorGradingModeString = PropertyHandle->GetProperty()->GetMetaData(TEXT("ColorGradingMode")).ToLower();
263 Если (!ColorGradingModeString.IsEmpty())
265   Если (ColorGradingModeString.Compare(TEXT("saturation")) == 0)
267     Записывает в ColorGradingElement.SaturationPropertyHandle значение PropertyHandle
269   Иначе
269     Если (ColorGradingModeString.Compare(TEXT("contrast")) == 0)
271       Записывает в ColorGradingElement.ContrastPropertyHandle значение PropertyHandle
273     Иначе
273       Если (ColorGradingModeString.Compare(TEXT("gamma")) == 0)
275         Записывает в ColorGradingElement.GammaPropertyHandle значение PropertyHandle
277       Иначе
277         Если (ColorGradingModeString.Compare(TEXT("gain")) == 0)
279           Записывает в ColorGradingElement.GainPropertyHandle значение PropertyHandle
281         Иначе
281           Если (ColorGradingModeString.Compare(TEXT("offset")) == 0)
283             Записывает в ColorGradingElement.OffsetPropertyHandle значение PropertyHandle
```

<a id="sym-164808"></a>

## FColorGradingDataModelGenerator_CameraActor::MakeInstance

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.h, строка 14 · prototype

```
TSharedRef<IColorGradingEditorDataModelGenerator> FColorGradingDataModelGenerator_CameraActor::MakeInstance()
```

[Разбор связанной реализации](symbols-0165.md#sym-164798)

<a id="sym-164809"></a>

## FColorGradingDataModelGenerator_CameraActor::Initialize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.h, строка 17 · prototype

```
void FColorGradingDataModelGenerator_CameraActor::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0165.md#sym-164801)

Комментарий исходника

```
~ IColorGradingDataModelGenerator interface
```

<a id="sym-164810"></a>

## FColorGradingDataModelGenerator_CameraActor::Destroy

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.h, строка 18 · prototype

```
void FColorGradingDataModelGenerator_CameraActor::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0165.md#sym-164803)

<a id="sym-164811"></a>

## FColorGradingDataModelGenerator_CameraActor::GenerateDataModel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.h, строка 19 · prototype

```
void FColorGradingDataModelGenerator_CameraActor::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

[Разбор связанной реализации](symbols-0165.md#sym-164804)

<a id="sym-164812"></a>

## FColorGradingDataModelGenerator_CameraActor::AddPropertyToColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_CameraActor.h, строка 24 · prototype

```
void FColorGradingDataModelGenerator_CameraActor::AddPropertyToColorGradingElement(const TSharedPtr<IPropertyHandle> & PropertyHandle,FColorGradingEditorDataModel::FColorGradingElement & ColorGradingElement)
```

[Разбор связанной реализации](symbols-0165.md#sym-164807)

Комментарий исходника

```
Add a color grading property to the a color grading element, assigning it to the appropriate variable based on its metadata
```

<a id="sym-164813"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::MakeInstance

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 21 · function

```
TSharedRef<IColorGradingEditorDataModelGenerator> FColorGradingDataModelGenerator_PostProcessVolume::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShareable(new FColorGradingDataModelGenerator_PostProcessVolume())
```

<a id="sym-164814"></a>

## FPostProcessVolumeCustomization::CustomizeDetails

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 29 · function

```
void FPostProcessVolumeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–74

```
31 Объявляет — TArray<FName> Categories;
32 Вызывает DetailBuilder.GetCategoryNames(Categories)
34 Перебор — for (const FName& Category : Categories)
36   Вызывает DetailBuilder.HideCategory(Category)
40 Вызывает DetailBuilder.HideCategory(TEXT("TransformCommon"))
42 Объявляет — TSharedRef<IPropertyHandle> SettingsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(APostProcessVolume, Settings));
44 Объявляет — uint32 NumChildren;
45 Вызывает SettingsHandle->GetNumChildren(NumChildren)
46 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
48   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = SettingsHandle->GetChildHandle(Index);
50   Объявляет — FString CategoryName = TEXT("");
51   Объявляет — FString GroupName = TEXT("");
52   Вызывает ChildHandle->GetDefaultCategoryName().ToString().Split(TEXT("|"), &CategoryName, &GroupName)
54   Если (CategoryName == "Color Grading")
56     Если (ChildHandle->HasMetaData(TEXT("ColorGradingMode")))
58       Объявляет — IDetailCategoryBuilder& ColorGradingCategory = DetailBuilder.EditCategory(FName("ColorGradingElements"));
59       Вызывает ColorGradingCategory.AddProperty(ChildHandle)
61     Иначе
63       Объявляет — IDetailCategoryBuilder& GroupCategory = DetailBuilder.EditCategory(FName("DetailView_" + GroupName), FText::FromString(GroupName));
64       Вызывает GroupCategory.AddProperty(ChildHandle)
67   Иначе
67     Если (ChildHandle->GetProperty()->GetNameCPP() == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, AutoExposureBias))
70       Объявляет — IDetailCategoryBuilder& GroupCategory = DetailBuilder.EditCategory(FName("DetailView_" + GroupName), FText::FromString(GroupName), ECategoryPriority::Important);
71       Вызывает GroupCategory.AddProperty(ChildHandle)
```

<a id="sym-164815"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::Initialize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 77 · function

```
void FColorGradingDataModelGenerator_PostProcessVolume::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 77–83

```
79 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(APostProcessVolume::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([] { return MakeShared<FPostProcessVolumeCustomization>(); }))
```

<a id="sym-164816"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::Initialize::__anona9e45bff0102

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 80 · function

```
FColorGradingDataModelGenerator_PostProcessVolume::Initialize::__anona9e45bff0102
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает MakeShared<FPostProcessVolumeCustomization>()
```

<a id="sym-164817"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::Destroy

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 85 · function

```
void FColorGradingDataModelGenerator_PostProcessVolume::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 85–88

```
87 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(APostProcessVolume::StaticClass())
```

<a id="sym-164818"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 90 · function

```
void FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

AST · строки 90–190

```
92 Объявляет — TArray<TWeakObjectPtr<APostProcessVolume>> SelectedPPVs;
93 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
94 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
96   Если (SelectedObject.IsValid() && SelectedObject->IsA<APostProcessVolume>())
98     Объявляет — TWeakObjectPtr<APostProcessVolume> SelectedRootActor = CastChecked<APostProcessVolume>(SelectedObject.Get());
99     Вызывает SelectedPPVs.Add(SelectedRootActor)
103 Если (!SelectedPPVs.Num())
105   Завершает вызов без значения
108 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootNodes = PropertyRowGenerator.GetRootTreeNodes();
110 Объявляет — const TSharedRef<IDetailTreeNode>* ColorGradingElementsNodePtr = RootNodes.FindByPredicate([](const TSharedRef<IDetailTreeNode>& Node) { return Node->GetNodeName() == TEXT("ColorGradingElements"); });
115 Если (ColorGradingElementsNodePtr)
117   Объявляет — const TSharedRef<IDetailTreeNode> ColorGradingElementsNode = *ColorGradingElementsNodePtr;
118   Объявляет — FColorGradingEditorDataModel::FColorGradingGroup ColorGradingGroup;
120   Объявляет — TArray<TSharedRef<IDetailTreeNode>> PropertyGroupNodes;
121   Вызывает ColorGradingElementsNode->GetChildren(PropertyGroupNodes)
123   Объявляет — TMap<FString, FColorGradingEditorDataModel::FColorGradingElement> ColorGradingElements;
125   Перебор — for (const TSharedRef<IDetailTreeNode>& PropertyGroupNode : PropertyGroupNodes)
127     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyGroupNode->CreatePropertyHandle();
129     Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
131       Объявляет — FString CategoryName = TEXT("");
132       Объявляет — FString GroupName = TEXT("");
133       Вызывает PropertyHandle->GetDefaultCategoryName().ToString().Split(TEXT("|"), &CategoryName, &GroupName)
135       Если (!ColorGradingElements.Contains(GroupName))
137         Объявляет — FColorGradingEditorDataModel::FColorGradingElement& ColorGradingElement = ColorGradingElements.Add(GroupName);
138         Записывает в ColorGradingElement.DisplayName значение FText::FromString(GroupName)
141       Вызывает AddPropertyToColorGradingElement(PropertyHandle, ColorGradingElements[GroupName])
145   Вызывает ColorGradingElements.GenerateValueArray(ColorGradingGroup.ColorGradingElements)
148   Перебор — for (const TSharedRef<IDetailTreeNode>& Node : RootNodes)
150     Объявляет — FName NodeName = Node->GetNodeName();
151     Если (NodeName != TEXT("ColorGradingElements"))
153       Вызывает ColorGradingGroup.DetailsViewCategories.Add(NodeName)
157   Записывает в ColorGradingGroup.GroupHeaderWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1, 6, 1)) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FClassIconFinder::FindIconForActor(SelectedPPVs[0])) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(MakeAttributeLambda([WeakActor = SelectedPPVs[0]]() { return WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorLabel()) : FText::GetEmpty(); })) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ]
188   Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(ColorGradingGroup)
```

<a id="sym-164819"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel::__anona9e45bff0202

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 111 · function

```
FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel::__anona9e45bff0202(const TSharedRef<IDetailTreeNode>& Node)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Возвращает Node->GetNodeName() == TEXT("ColorGradingElements")
```

<a id="sym-164820"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel::__anona9e45bff0302

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 180 · function

```
FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel::__anona9e45bff0302()
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [WeakActor = SelectedPPVs[0]]
181 Возвращает WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorLabel()) : FText::GetEmpty()
```

<a id="sym-164821"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::AddPropertyToColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.cpp, строка 192 · function

```
void FColorGradingDataModelGenerator_PostProcessVolume::AddPropertyToColorGradingElement(const TSharedPtr<IPropertyHandle> & PropertyHandle,FColorGradingEditorDataModel::FColorGradingElement & ColorGradingElement)
```

AST · строки 192–219

```
194 Объявляет — const FString ColorGradingModeString = PropertyHandle->GetProperty()->GetMetaData(TEXT("ColorGradingMode")).ToLower();
196 Если (!ColorGradingModeString.IsEmpty())
198   Если (ColorGradingModeString.Compare(TEXT("saturation")) == 0)
200     Записывает в ColorGradingElement.SaturationPropertyHandle значение PropertyHandle
202   Иначе
202     Если (ColorGradingModeString.Compare(TEXT("contrast")) == 0)
204       Записывает в ColorGradingElement.ContrastPropertyHandle значение PropertyHandle
206     Иначе
206       Если (ColorGradingModeString.Compare(TEXT("gamma")) == 0)
208         Записывает в ColorGradingElement.GammaPropertyHandle значение PropertyHandle
210       Иначе
210         Если (ColorGradingModeString.Compare(TEXT("gain")) == 0)
212           Записывает в ColorGradingElement.GainPropertyHandle значение PropertyHandle
214         Иначе
214           Если (ColorGradingModeString.Compare(TEXT("offset")) == 0)
216             Записывает в ColorGradingElement.OffsetPropertyHandle значение PropertyHandle
```

<a id="sym-164822"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::MakeInstance

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.h, строка 14 · prototype

```
TSharedRef<IColorGradingEditorDataModelGenerator> FColorGradingDataModelGenerator_PostProcessVolume::MakeInstance()
```

[Разбор связанной реализации](symbols-0165.md#sym-164813)

<a id="sym-164823"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::Initialize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.h, строка 17 · prototype

```
void FColorGradingDataModelGenerator_PostProcessVolume::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0165.md#sym-164815)

Комментарий исходника

```
~ IColorGradingDataModelGenerator interface
```

<a id="sym-164824"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::Destroy

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.h, строка 18 · prototype

```
void FColorGradingDataModelGenerator_PostProcessVolume::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0165.md#sym-164817)

<a id="sym-164825"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.h, строка 19 · prototype

```
void FColorGradingDataModelGenerator_PostProcessVolume::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

[Разбор связанной реализации](symbols-0165.md#sym-164818)

<a id="sym-164826"></a>

## FColorGradingDataModelGenerator_PostProcessVolume::AddPropertyToColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DataModelGenerators/ColorGradingDataModelGenerator_PostProcessVolume.h, строка 23 · prototype

```
void FColorGradingDataModelGenerator_PostProcessVolume::AddPropertyToColorGradingElement(const TSharedPtr<IPropertyHandle> & PropertyHandle,FColorGradingEditorDataModel::FColorGradingElement & ColorGradingElement)
```

[Разбор связанной реализации](symbols-0165.md#sym-164821)

<a id="sym-164827"></a>

## FColorGradingDetailTreeItem::Initialize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 8 · function

```
void FColorGradingDetailTreeItem::Initialize(const FOnFilterDetailTreeNode & NodeFilter)
```

AST · строки 8–36

```
10 Если (DetailTreeNode.IsValid())
12   Записывает в PropertyHandle значение DetailTreeNode.Pin()->CreatePropertyHandle()
14   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
15   Вызывает DetailTreeNode.Pin()->GetChildren(ChildNodes)
17   Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
19     Объявляет — bool bShouldDisplayNode = true;
20     Если (NodeFilter.IsBound())
22       Записывает в bShouldDisplayNode значение NodeFilter.Execute(ChildNode)
25     Если (bShouldDisplayNode)
27       Объявляет — TSharedPtr<FDetailTreeNode> CastChildNode = StaticCastSharedRef<FDetailTreeNode>(ChildNode);
28       Объявляет — TSharedRef<FColorGradingDetailTreeItem> ChildItem = MakeShared<FColorGradingDetailTreeItem>(CastChildNode);
29       Записывает в ChildItem->Parent значение SharedThis(this)
30       Вызывает ChildItem->Initialize(NodeFilter)
32       Вызывает Children.Add(ChildItem)
```

<a id="sym-164828"></a>

## FColorGradingDetailTreeItem::GetChildren

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 38 · function

```
void FColorGradingDetailTreeItem::GetChildren(TArray<TSharedRef<FColorGradingDetailTreeItem>> & OutChildren) const
```

AST · строки 38–42

```
40 Вызывает OutChildren.Reset(Children.Num())
41 Вызывает OutChildren.Append(Children)
```

<a id="sym-164829"></a>

## FColorGradingDetailTreeItem::GetDetailTreeNode

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 44 · function

```
TWeakPtr<IDetailTreeNode> FColorGradingDetailTreeItem::GetDetailTreeNode() const
```

AST · строки 44–47

```
46 Возвращает DetailTreeNode
```

<a id="sym-164830"></a>

## FColorGradingDetailTreeItem::GetNodeName

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 49 · function

```
FName FColorGradingDetailTreeItem::GetNodeName() const
```

AST · строки 49–57

```
51 Если (DetailTreeNode.IsValid())
53   Возвращает DetailTreeNode.Pin()->GetNodeName()
56 Возвращает NAME_None
```

<a id="sym-164831"></a>

## FColorGradingDetailTreeItem::ShouldBeExpanded

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 59 · function

```
bool FColorGradingDetailTreeItem::ShouldBeExpanded() const
```

AST · строки 59–67

```
61 Если (DetailTreeNode.IsValid())
63   Возвращает DetailTreeNode.Pin()->ShouldBeExpanded()
66 Возвращает false
```

<a id="sym-164832"></a>

## FColorGradingDetailTreeItem::OnItemExpansionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 69 · function

```
void FColorGradingDetailTreeItem::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

AST · строки 69–75

```
71 Если (DetailTreeNode.IsValid())
73   Вызывает DetailTreeNode.Pin()->OnItemExpansionChanged(bIsExpanded, bShouldSaveState)
```

<a id="sym-164833"></a>

## FColorGradingDetailTreeItem::IsResetToDefaultVisible

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 77 · function

```
bool FColorGradingDetailTreeItem::IsResetToDefaultVisible() const
```

AST · строки 77–90

```
79 Если (PropertyHandle.IsValid())
81   Если (PropertyHandle->HasMetaData("NoResetToDefault") || PropertyHandle->GetInstanceMetaData("NoResetToDefault"))
83     Возвращает false
86   Возвращает PropertyHandle->CanResetToDefault()
89 Возвращает false
```

<a id="sym-164834"></a>

## FColorGradingDetailTreeItem::ResetToDefault

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 92 · function

```
void FColorGradingDetailTreeItem::ResetToDefault()
```

AST · строки 92–98

```
94 Если (PropertyHandle.IsValid())
96   Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-164835"></a>

## FColorGradingDetailTreeItem::IsPropertyEditingEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 100 · function

```
TAttribute<bool> FColorGradingDetailTreeItem::IsPropertyEditingEnabled() const
```

AST · строки 100–108

```
102 Если (DetailTreeNode.IsValid())
104   Возвращает DetailTreeNode.Pin()->IsPropertyEditingEnabled()
107 Возвращает false
```

<a id="sym-164836"></a>

## FColorGradingDetailTreeItem::IsCategory

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 110 · function

```
bool FColorGradingDetailTreeItem::IsCategory() const
```

AST · строки 110–121

```
112 Если (DetailTreeNode.IsValid())
114   Если (DetailTreeNode.Pin()->GetNodeType() == EDetailNodeType::Category)
116     Возвращает true
120 Возвращает false
```

<a id="sym-164837"></a>

## FColorGradingDetailTreeItem::IsItem

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 123 · function

```
bool FColorGradingDetailTreeItem::IsItem() const
```

AST · строки 123–131

```
125 Если (DetailTreeNode.IsValid())
127   Возвращает DetailTreeNode.Pin()->GetNodeType() == EDetailNodeType::Item
130 Возвращает false
```

<a id="sym-164838"></a>

## FColorGradingDetailTreeItem::IsReorderable

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 133 · function

```
bool FColorGradingDetailTreeItem::IsReorderable() const
```

AST · строки 133–147

```
135 Если (PropertyHandle.IsValid())
137   Если (TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle())
139     Объявляет — const bool bIsParentAnArray = ParentHandle->AsArray().IsValid();
140     Объявляет — const bool bIsParentArrayReorderable = !ParentHandle->HasMetaData(TEXT("EditFixedOrder")) && !ParentHandle->HasMetaData(TEXT("ArraySizeEnum"));
142     Возвращает bIsParentAnArray && bIsParentArrayReorderable && !PropertyHandle->IsEditConst() && !FApp::IsGame()
146 Возвращает false
```

<a id="sym-164839"></a>

## FColorGradingDetailTreeItem::IsCopyable

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 149 · function

```
bool FColorGradingDetailTreeItem::IsCopyable() const
```

AST · строки 149–171

```
151 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
153   Объявляет — static const FName DisableCopyPasteMetaDataName("DisableCopyPaste");
156   Объявляет — TSharedPtr<IPropertyHandle> CurrentPropertyHandle = PropertyHandle;
157   Цикл с условием — while (CurrentPropertyHandle.IsValid())
159     Если (CurrentPropertyHandle->HasMetaData(DisableCopyPasteMetaDataName))
161       Возвращает false
164     Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
167   Возвращает true
170 Возвращает false
```

<a id="sym-164840"></a>

## FColorGradingDetailTreeItem::GenerateDetailWidgetRow

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.cpp, строка 173 · function

```
void FColorGradingDetailTreeItem::GenerateDetailWidgetRow(FDetailWidgetRow & OutDetailWidgetRow) const
```

AST · строки 173–179

```
175 Если (DetailTreeNode.IsValid())
177   Вызывает DetailTreeNode.Pin()->GenerateStandaloneWidget(OutDetailWidgetRow)
```

<a id="sym-164841"></a>

## FColorGradingDetailTreeItem::FColorGradingDetailTreeItem

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 17 · function

```
FColorGradingDetailTreeItem::FColorGradingDetailTreeItem(const TSharedPtr<FDetailTreeNode> & InDetailTreeNode)
```

AST · строки 17–19

```
18 Инициализирует — : DetailTreeNode(InDetailTreeNode)
19 Пустое тело функции.
```

<a id="sym-164842"></a>

## FColorGradingDetailTreeItem::Initialize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 22 · prototype

```
void FColorGradingDetailTreeItem::Initialize(const FOnFilterDetailTreeNode & NodeFilter)
```

[Разбор связанной реализации](symbols-0165.md#sym-164827)

Комментарий исходника

```
Initializes the detail tree item, creating any child tree items needed
```

<a id="sym-164843"></a>

## FColorGradingDetailTreeItem::GetParent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 25 · function

```
TWeakPtr<FColorGradingDetailTreeItem> FColorGradingDetailTreeItem::GetParent() const
```

AST · строки 25–25

```
25 Возвращает Parent
```

<a id="sym-164844"></a>

## FColorGradingDetailTreeItem::HasChildren

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 28 · function

```
bool FColorGradingDetailTreeItem::HasChildren() const
```

AST · строки 28–28

```
28 Возвращает Children.Num() > 0
```

<a id="sym-164845"></a>

## FColorGradingDetailTreeItem::GetChildren

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 31 · prototype

```
void FColorGradingDetailTreeItem::GetChildren(TArray<TSharedRef<FColorGradingDetailTreeItem>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164828)

Комментарий исходника

```
Gets the list of child tree items of this item
```

<a id="sym-164846"></a>

## FColorGradingDetailTreeItem::GetDetailTreeNode

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 34 · prototype

```
TWeakPtr<IDetailTreeNode> FColorGradingDetailTreeItem::GetDetailTreeNode() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164829)

Комментарий исходника

```
Gets the underlying IDetailTreeNode this detail tree item wraps
```

<a id="sym-164847"></a>

## FColorGradingDetailTreeItem::GetPropertyHandle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 37 · function

```
TSharedPtr<IPropertyHandle> FColorGradingDetailTreeItem::GetPropertyHandle() const
```

AST · строки 37–37

```
37 Возвращает PropertyHandle
```

<a id="sym-164848"></a>

## FColorGradingDetailTreeItem::GetNodeName

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 40 · prototype

```
FName FColorGradingDetailTreeItem::GetNodeName() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164830)

Комментарий исходника

```
Gets the name of this detail tree item
```

<a id="sym-164849"></a>

## FColorGradingDetailTreeItem::ShouldBeExpanded

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 43 · prototype

```
bool FColorGradingDetailTreeItem::ShouldBeExpanded() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164831)

Комментарий исходника

```
Gets whether this detail tree item should be expanded
```

<a id="sym-164850"></a>

## FColorGradingDetailTreeItem::OnItemExpansionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 46 · prototype

```
void FColorGradingDetailTreeItem::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

[Разбор связанной реализации](symbols-0165.md#sym-164832)

Комментарий исходника

```
Raised when this detail tree item's expansion state has been changed
```

<a id="sym-164851"></a>

## FColorGradingDetailTreeItem::IsResetToDefaultVisible

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 49 · prototype

```
bool FColorGradingDetailTreeItem::IsResetToDefaultVisible() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164833)

Комментарий исходника

```
Gets whether the "reset to default" button should be visible for this detail tree item
```

<a id="sym-164852"></a>

## FColorGradingDetailTreeItem::ResetToDefault

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 52 · prototype

```
void FColorGradingDetailTreeItem::ResetToDefault()
```

[Разбор связанной реализации](symbols-0165.md#sym-164834)

Комментарий исходника

```
Resets the property this detail tree item represents to its default value
```

<a id="sym-164853"></a>

## FColorGradingDetailTreeItem::IsPropertyEditingEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 55 · prototype

```
TAttribute<bool> FColorGradingDetailTreeItem::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164835)

Комментарий исходника

```
Gets an attribute that can be used to determine if property editing is enabled for this detail tree item
```

<a id="sym-164854"></a>

## FColorGradingDetailTreeItem::IsCategory

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 58 · prototype

```
bool FColorGradingDetailTreeItem::IsCategory() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164836)

Комментарий исходника

```
Gets whether this detail tree item is a category
```

<a id="sym-164855"></a>

## FColorGradingDetailTreeItem::IsItem

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 61 · prototype

```
bool FColorGradingDetailTreeItem::IsItem() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164837)

Комментарий исходника

```
Gets whether this detail tree item is an item
```

<a id="sym-164856"></a>

## FColorGradingDetailTreeItem::IsReorderable

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 64 · prototype

```
bool FColorGradingDetailTreeItem::IsReorderable() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164838)

Комментарий исходника

```
Gets whether this detail tree item can be reordered through a drag drop action
```

<a id="sym-164857"></a>

## FColorGradingDetailTreeItem::IsCopyable

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 67 · prototype

```
bool FColorGradingDetailTreeItem::IsCopyable() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164839)

Комментарий исходника

```
Gets whether this detail tree item can be copied
```

<a id="sym-164858"></a>

## FColorGradingDetailTreeItem::GenerateDetailWidgetRow

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/FColorGradingDetailTreeItem.h, строка 70 · prototype

```
void FColorGradingDetailTreeItem::GenerateDetailWidgetRow(FDetailWidgetRow & OutDetailWidgetRow) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164840)

Комментарий исходника

```
Generates the row widgets for this detail tree item
```

<a id="sym-164859"></a>

## UE::ColorGradingDetailTreeRow::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 26 · prototype

```
UE::ColorGradingDetailTreeRow::DECLARE_DELEGATE_RetVal_OneParam(FSlateColor,FOnGetIndentBackgroundColor,int32)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FSlateColor,FOnGetIndentBackgroundColor,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-164860"></a>

## UE::ColorGradingDetailTreeRow::SDetailRowIndent::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 32 · function

```
UE::ColorGradingDetailTreeRow::SDetailRowIndent::SLATE_BEGIN_ARGS(SDetailRowIndent)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-164861"></a>

## UE::ColorGradingDetailTreeRow::SDetailRowIndent::SLATE_ATTRIBUTE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 33 · function

```
UE::ColorGradingDetailTreeRow::SDetailRowIndent::SLATE_ATTRIBUTE(int32,Indent)
```

Границы Ctags · строки 33–47

```
39 Записывает в Indent значение InArgs._Indent
40 Записывает в OnGetIndentBackgroundColor значение InArgs._OnGetIndentBackgroundColor
42 Операция — ChildSlot [ SNew(SBox) .WidthOverride(this, &SDetailRowIndent::GetIndentWidth) ]
```

<a id="sym-164862"></a>

## UE::ColorGradingDetailTreeRow::SDetailRowIndent::OnPaint

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 51 · function

```
int32 UE::ColorGradingDetailTreeRow::SDetailRowIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 51–85

```
59 Объявляет — const FSlateBrush* BackgroundBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle");
60 Объявляет — const FSlateBrush* DropShadowBrush = FAppStyle::Get().GetBrush("DetailsView.ArrayDropShadow");
62 Объявляет — int32 IndentLevel = Indent.Get(0);
63 Цикл — for (int32 IndentIndex = 0; IndentIndex < IndentLevel; ++IndentIndex)
65   Объявляет — FSlateColor BackgroundColor = OnGetIndentBackgroundColor.IsBound() ? OnGetIndentBackgroundColor.Execute(IndentIndex) : FSlateColor(FLinearColor::White);
67   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(16, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2D(16 * IndentIndex, 0))), BackgroundBrush, ESlateDrawEffect::None, BackgroundColor.GetColor(InWidgetStyle) )
76   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(16, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2D(16 * IndentIndex, 0))), DropShadowBrush )
84 Возвращает LayerId + 1
```

<a id="sym-164863"></a>

## UE::ColorGradingDetailTreeRow::SDetailRowIndent::GetIndentWidth

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 87 · function

```
FOptionalSize UE::ColorGradingDetailTreeRow::SDetailRowIndent::GetIndentWidth() const
```

AST · строки 87–90

```
89 Возвращает Indent.Get(0) * 16.0f
```

<a id="sym-164864"></a>

## UE::ColorGradingDetailTreeRow::SEditConditionWidget::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 100 · function

```
UE::ColorGradingDetailTreeRow::SEditConditionWidget::SLATE_BEGIN_ARGS(SEditConditionWidget)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-164865"></a>

## UE::ColorGradingDetailTreeRow::SEditConditionWidget::SLATE_ATTRIBUTE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 101 · function

```
UE::ColorGradingDetailTreeRow::SEditConditionWidget::SLATE_ATTRIBUTE(bool,EditConditionValue)
```

Границы Ctags · строки 101–117

```
107 Записывает в EditConditionValue значение Args._EditConditionValue
108 Записывает в OnEditConditionValueChanged значение Args._OnEditConditionValueChanged
110 Операция — ChildSlot [ SNew(SCheckBox) .OnCheckStateChanged(this, &SEditConditionWidget::OnEditConditionCheckChanged) .IsChecked(this, &SEditConditionWidget::OnGetEditConditionCheckState) .Visibility(this, &SEditConditionWidget::GetCheckBoxVisibility) ]
```

<a id="sym-164866"></a>

## UE::ColorGradingDetailTreeRow::SEditConditionWidget::HasEditConditionToggle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 120 · function

```
bool UE::ColorGradingDetailTreeRow::SEditConditionWidget::HasEditConditionToggle() const
```

Возвращает результат OnEditConditionValueChanged.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает OnEditConditionValueChanged.IsBound()
```

<a id="sym-164867"></a>

## UE::ColorGradingDetailTreeRow::SEditConditionWidget::OnEditConditionCheckChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 125 · function

```
void UE::ColorGradingDetailTreeRow::SEditConditionWidget::OnEditConditionCheckChanged(ECheckBoxState CheckState)
```

AST · строки 125–130

```
127 Вызывает checkSlow(HasEditConditionToggle())
128 Объявляет — FScopedTransaction EditConditionChangedTransaction(NSLOCTEXT("PropertyEditor", "UpdatedEditConditionFmt", "Edit Condition Changed"));
129 Вызывает OnEditConditionValueChanged.ExecuteIfBound(CheckState == ECheckBoxState::Checked)
```

<a id="sym-164868"></a>

## UE::ColorGradingDetailTreeRow::SEditConditionWidget::OnGetEditConditionCheckState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 132 · function

```
ECheckBoxState UE::ColorGradingDetailTreeRow::SEditConditionWidget::OnGetEditConditionCheckState() const
```

AST · строки 132–135

```
134 Возвращает EditConditionValue.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-164869"></a>

## UE::ColorGradingDetailTreeRow::SEditConditionWidget::GetCheckBoxVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 137 · function

```
EVisibility UE::ColorGradingDetailTreeRow::SEditConditionWidget::GetCheckBoxVisibility() const
```

AST · строки 137–140

```
139 Возвращает HasEditConditionToggle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-164870"></a>

## UE::ColorGradingDetailTreeRow::SConstrainedBox::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 151 · function

```
UE::ColorGradingDetailTreeRow::SConstrainedBox::SLATE_BEGIN_ARGS(SConstrainedBox)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-164871"></a>

## UE::ColorGradingDetailTreeRow::SConstrainedBox::SLATE_DEFAULT_SLOT

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 152 · function

```
UE::ColorGradingDetailTreeRow::SConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 152–166

```
159 Записывает в MinWidth значение InArgs._MinWidth
160 Записывает в MaxWidth значение InArgs._MaxWidth
162 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-164872"></a>

## UE::ColorGradingDetailTreeRow::SConstrainedBox::ComputeDesiredSize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 168 · function

```
FVector2D UE::ColorGradingDetailTreeRow::SConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 168–189

```
170 Объявляет — const float MinWidthVal = MinWidth.Get().Get(0.0f);
171 Объявляет — const float MaxWidthVal = MaxWidth.Get().Get(0.0f);
173 Если (MinWidthVal == 0.0f && MaxWidthVal == 0.0f)
175   Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
177 Иначе
179   Объявляет — FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
181   Объявляет — float XVal = FMath::Max(MinWidthVal, ChildSize.X);
182   Если (MaxWidthVal > MinWidthVal)
184     Записывает в XVal значение FMath::Min(MaxWidthVal, XVal)
187   Возвращает FVector2D(XVal, ChildSize.Y)
```

<a id="sym-164873"></a>

## UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 200 · function

```
UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FArrayRowDragDropOp,FDecoratedDragDropOp)
```

Выполняет присваивание MouseCursor из EMouseCursor::GrabHandClosed. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 200–206

```
205 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-164874"></a>

## UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp::Init

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 208 · function

```
void UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp::Init()
```

AST · строки 208–213

```
210 Вызывает SetValidTarget(false)
211 Вызывает SetupDefaults()
212 Вызывает Construct()
```

<a id="sym-164875"></a>

## UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp::SetValidTarget

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 215 · function

```
void UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp::SetValidTarget(bool IsValidTarget)
```

AST · строки 215–227

```
217 Если (IsValidTarget)
219   Записывает в CurrentHoverText значение NSLOCTEXT("ArrayDragDrop", "PlaceRowHere", "Place Row Here")
220   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.OK")
222 Иначе
224   Записывает в CurrentHoverText значение NSLOCTEXT("ArrayDragDrop", "CannotPlaceRowHere", "Cannot Place Row Here")
225   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-164876"></a>

## UE::ColorGradingDetailTreeRow::SArrayRowHandle::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 236 · function

```
UE::ColorGradingDetailTreeRow::SArrayRowHandle::SLATE_BEGIN_ARGS(SArrayRowHandle)
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-164877"></a>

## UE::ColorGradingDetailTreeRow::SArrayRowHandle::SLATE_END_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 237 · function

```
UE::ColorGradingDetailTreeRow::SArrayRowHandle::SLATE_END_ARGS()
```

Границы Ctags · строки 237–256

```
241 Записывает в ParentRow значение InParentRow
242 Вызывает SetCursor(EMouseCursor::GrabHand)
244 Операция — ChildSlot [ SNew(SBox) .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ]
```

<a id="sym-164878"></a>

## UE::ColorGradingDetailTreeRow::SArrayRowHandle::OnMouseButtonDown

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 258 · function

```
FReply UE::ColorGradingDetailTreeRow::SArrayRowHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 258–261

```
260 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-164879"></a>

## UE::ColorGradingDetailTreeRow::SArrayRowHandle::OnDragDetected

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 263 · function

```
FReply UE::ColorGradingDetailTreeRow::SArrayRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 263–280

```
265 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
267   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = nullptr;
268   Если (ParentRow.IsValid())
270     Записывает в DragDropOp значение ParentRow.Pin()->CreateDragDropOperation()
273   Если (DragDropOp.IsValid())
275     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
279 Возвращает FReply::Unhandled()
```

<a id="sym-164880"></a>

## SColorGradingDetailTreeRow::Construct

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 288 · function

```
void SColorGradingDetailTreeRow::Construct(const FArguments & InArgs,const TSharedRef<FColorGradingDetailTreeItem> & InDetailTreeItem,const TSharedRef<STableViewBase> & InOwnerTableView,const FDetailColumnSizeData & InColumnSizeData)
```

AST · строки 288–347

```
293 Записывает в DetailTreeItem значение InDetailTreeItem
295 Объявляет — TWeakPtr<STableViewBase> OwnerTableViewWeak = InOwnerTableView;
297 Записывает в ExpanderArrowWidget значение SNew(SExpanderArrow, SharedThis(this)) .BaseIndentLevel(0) .IndentAmount(0.0f)
301 Записывает в IndentWidget значение SNew(UE::ColorGradingDetailTreeRow::SDetailRowIndent) .Indent(this, &SColorGradingDetailTreeRow::GetPropertyIndent) .OnGetIndentBackgroundColor(this, &SColorGradingDetailTreeRow::GetIndentBackgroundColor)
305 Объявляет — STableRow::FArguments TableRowArgs = STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false) .OnDragLeave(this, &SColorGradingDetailTreeRow::OnRowDragLeave) .OnAcceptDrop(this, &SColorGradingDetailTreeRow::OnRowAcceptDrop) .OnCanAcceptDrop(this, &SColorGradingDetailTreeRow::CanRowAcceptDrop) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SBox) .MinDesiredHeight(26.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBorder) .Padding(0) .BorderImage(this, &SColorGradingDetailTreeRow::GetRowBackgroundBrush) .BorderBackgroundColor(this, &SColorGradingDetailTreeRow::GetRowBackgroundColor) [ CreatePropertyWidget(InColumnSizeData) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBorder) .Padding(FMargin(0, 0, 16.0f, 0)) .BorderImage(this, &SColorGradingDetailTreeRow::GetScrollWellBackgroundBrush, OwnerTableViewWeak) .BorderBackgroundColor(this, &SColorGradingDetailTreeRow::GetScrollWellBackgroundColor, OwnerTableViewWeak) ] ] ] ];
346 Вызывает STableRow<TSharedRef<FColorGradingDetailTreeItem>>::Construct(TableRowArgs, InOwnerTableView)
```

<a id="sym-164881"></a>

## SColorGradingDetailTreeRow::ConstructChildren

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 349 · function

```
void SColorGradingDetailTreeRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 349–353

```
351 Записывает в InnerContentSlot значение nullptr
352 Вызывает SetContent(InContent)
```

<a id="sym-164882"></a>

## SColorGradingDetailTreeRow::OnMouseButtonUp

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 355 · function

```
FReply SColorGradingDetailTreeRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 355–447

```
357 Если (DetailTreeItem.IsValid() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !StaticCastSharedRef<STableViewBase>(OwnerTablePtr.Pin()->AsWidget())->IsRightClickScrolling())
359   Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
361   Объявляет — bool bShouldOpenMenu = false;
363   Если (DetailTreeItem.Pin()->HasChildren())
365     Записывает в bShouldOpenMenu значение true
367     Объявляет — FUIAction ExpandAllAction(FExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::SetExpansionStateForAll, true));
368     Объявляет — FUIAction CollapseAllAction(FExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::SetExpansionStateForAll, false));
370     Вызывает MenuBuilder.BeginSection(NAME_None, NSLOCTEXT("PropertyView", "ExpansionHeading", "Expansion"))
371     Вызывает MenuBuilder.AddMenuEntry(NSLOCTEXT("PropertyView", "CollapseAll", "Collapse All"), NSLOCTEXT("PropertyView", "CollapseAll_ToolTip", "Collapses this item and all children"), FSlateIcon(), CollapseAllAction)
372     Вызывает MenuBuilder.AddMenuEntry(NSLOCTEXT("PropertyView", "ExpandAll", "Expand All"), NSLOCTEXT("PropertyView", "ExpandAll_ToolTip", "Expands this item and all children"), FSlateIcon(), ExpandAllAction)
373     Вызывает MenuBuilder.EndSection()
376   Если (DetailTreeItem.Pin()->IsCopyable())
378     Записывает в bShouldOpenMenu значение true
381     Если (MenuBuilder.GetMultiBox()->GetBlocks().Num() > 1)
383       Вызывает MenuBuilder.AddMenuSeparator()
386     Объявляет — FUIAction CopyAction = WidgetRow.IsCopyPasteBound() ? WidgetRow.CopyMenuAction : FExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::CopyPropertyValue);
390     Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "CopyProperty", "Copy"), NSLOCTEXT("PropertyView", "CopyProperty_ToolTip", "Copy this property value"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyAction)
396     Объявляет — FUIAction PasteAction = WidgetRow.IsCopyPasteBound() ? WidgetRow.PasteMenuAction : FUIAction( FExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::PastePropertyValue), FCanExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::CanPastePropertyValue));
402     Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "PasteProperty", "Paste"), NSLOCTEXT("PropertyView", "PasteProperty_ToolTip", "Paste the copied value here"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Paste"), PasteAction)
408     Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "CopyPropertyDisplayName", "Copy Display Name"), NSLOCTEXT("PropertyView", "CopyPropertyDisplayName_ToolTip", "Copy the display name of this property to the system clipboard."), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::CopyPropertyName))
415   Если (WidgetRow.CustomMenuItems.Num() > 0)
417     Записывает в bShouldOpenMenu значение true
420     Если (MenuBuilder.GetMultiBox()->GetBlocks().Num() > 1)
422       Вызывает MenuBuilder.AddMenuSeparator()
425     Перебор — for (const FDetailWidgetRow::FCustomMenuData& CustomMenuData : WidgetRow.CustomMenuItems)
428       Вызывает MenuBuilder.AddMenuEntry( CustomMenuData.Name, CustomMenuData.Tooltip, CustomMenuData.SlateIcon, CustomMenuData.Action)
436   Если (bShouldOpenMenu)
438     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
440     Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu)
442     Возвращает FReply::Handled()
446 Возвращает STableRow<TSharedRef<FColorGradingDetailTreeItem, ESPMode::ThreadSafe>>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-164883"></a>

## SColorGradingDetailTreeRow::GetPropertyHandle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 449 · function

```
TSharedPtr<IPropertyHandle> SColorGradingDetailTreeRow::GetPropertyHandle() const
```

AST · строки 449–459

```
451 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = nullptr;
453 Если (DetailTreeItem.IsValid())
455   Записывает в PropertyHandle значение DetailTreeItem.Pin()->GetPropertyHandle()
458 Возвращает PropertyHandle
```

<a id="sym-164884"></a>

## SColorGradingDetailTreeRow::CreateDragDropOperation

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 461 · function

```
TSharedPtr<FDragDropOperation> SColorGradingDetailTreeRow::CreateDragDropOperation()
```

AST · строки 461–474

```
463 Если (WidgetRow.CustomDragDropHandler)
465   Объявляет — TSharedPtr<FDragDropOperation> DragOp = WidgetRow.CustomDragDropHandler->CreateDragDropOperation();
466   Возвращает DragOp
468 Иначе
470   Объявляет — TSharedPtr<UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp> ArrayDragOp = MakeShareable(new UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp(SharedThis(this)));
471   Вызывает ArrayDragOp->Init()
472   Возвращает ArrayDragOp
```

<a id="sym-164885"></a>

## SColorGradingDetailTreeRow::CreatePropertyWidget

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 476 · function

```
TSharedRef<SWidget> SColorGradingDetailTreeRow::CreatePropertyWidget(const FDetailColumnSizeData & InColumnSizeData)
```

AST · строки 476–686

```
478 Если (DetailTreeItem.IsValid())
480   Объявляет — TSharedPtr<FColorGradingDetailTreeItem> PinnedDetailTreeItem = DetailTreeItem.Pin();
481   Вызывает PinnedDetailTreeItem->GenerateDetailWidgetRow(WidgetRow)
483   Если (!WidgetRow.HasAnyContent())
485     Возвращает SNullWidget::NullWidget
488   Объявляет — TSharedRef<SSplitter> Splitter = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .Orientation(Orient_Horizontal);
494   Объявляет — const bool bHasMultipleColumns = WidgetRow.HasColumns();
496   Объявляет — TSharedRef<SHorizontalBox> NameColumnBox = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand);
499   Если (IndentWidget.IsValid())
501     Операция — NameColumnBox->AddSlot() .AutoWidth() .Padding(0) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ IndentWidget.ToSharedRef() ]
511   Объявляет — bool bNeedsReorderHandle = WidgetRow.CustomDragDropHandler.IsValid() || DetailTreeItem.Pin()->IsReorderable();
512   Если (bNeedsReorderHandle)
514     Операция — NameColumnBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(-4, 0, -10, 0) .AutoWidth() [ SNew(UE::ColorGradingDetailTreeRow::SArrayRowHandle, SharedThis(this)) .IsEnabled(this, &SColorGradingDetailTreeRow::IsRowEnabled) .Visibility_Lambda([this]() { return IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) ]
526   Если (ExpanderArrowWidget.IsValid())
528     Операция — NameColumnBox->AddSlot() .AutoWidth() .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ ExpanderArrowWidget.ToSharedRef() ]
538   Операция — NameColumnBox->AddSlot() .AutoWidth() .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(UE::ColorGradingDetailTreeRow::SEditConditionWidget) .EditConditionValue(WidgetRow.EditConditionValue) .OnEditConditionValueChanged(WidgetRow.OnEditConditionValueChanged) ]
549   Если (bHasMultipleColumns)
551     Вызывает WidgetRow.NameWidget.Widget->SetEnabled(TAttribute<bool>::CreateSP(this, &SColorGradingDetailTreeRow::IsRowEnabled))
553     Операция — NameColumnBox->AddSlot() .FillWidth(1.f) .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(WidgetRow.NameWidget.HorizontalAlignment) .VAlign(WidgetRow.NameWidget.VerticalAlignment) [ WidgetRow.NameWidget.Widget ]
562   Иначе
564     Вызывает NameColumnBox->SetEnabled(TAttribute<bool>::CreateSP(this, &SColorGradingDetailTreeRow::IsRowEnabled))
566     Операция — NameColumnBox->AddSlot() .FillWidth(1.f) .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(WidgetRow.WholeRowWidget.HorizontalAlignment) .VAlign(WidgetRow.WholeRowWidget.VerticalAlignment) [ WidgetRow.WholeRowWidget.Widget ]
576   Операция — Splitter->AddSlot() .Value(InColumnSizeData.GetNameColumnWidth()) .OnSlotResized(InColumnSizeData.GetOnNameColumnResized()) [ NameColumnBox ]
583   Если (bHasMultipleColumns && WidgetRow.HasValueContent())
585     Вызывает WidgetRow.ValueWidget.Widget->SetEnabled(TAttribute<bool>::CreateSP(this, &SColorGradingDetailTreeRow::IsRowValueEnabled))
586     Вызывает WidgetRow.ExtensionWidget.Widget->SetEnabled(TAttribute<bool>::CreateSP(this, &SColorGradingDetailTreeRow::IsRowEnabled))
588     Операция — Splitter->AddSlot() .Value(InColumnSizeData.GetValueColumnWidth()) .OnSlotResized(InColumnSizeData.GetOnValueColumnResized()) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(WidgetRow.ValueWidget.HorizontalAlignment) .VAlign(WidgetRow.ValueWidget.VerticalAlignment) .Padding(12.0f, 0.0f, 2.0f, 0.0f) [ SNew(UE::ColorGradingDetailTreeRow::SConstrainedBox) .MinWidth(WidgetRow.ValueWidget.MinWidth) .MaxWidth(WidgetRow.ValueWidget.MaxWidth) [ WidgetRow.ValueWidget.Widget ] ] + SHorizontalBox::Slot() .HAlign(WidgetRow.ExtensionWidget.HorizontalAlignment) .VAlign(WidgetRow.ExtensionWidget.VerticalAlignment) .Padding(5,0,0,0) .AutoWidth() [ WidgetRow.ExtensionWidget.Widget ] ]
619   Если (PinnedDetailTreeItem->IsItem())
621     Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
623     Объявляет — FPropertyRowExtensionButton& ResetToDefaultButton = ExtensionButtons.AddDefaulted_GetRef();
624     Записывает в ResetToDefaultButton.Label значение NSLOCTEXT("PropertyEditor", "ResetToDefault", "Reset to Default")
625     Записывает в ResetToDefaultButton.UIAction значение FUIAction( FExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::OnResetToDefaultClicked), FCanExecuteAction::CreateSP(this, &SColorGradingDetailTreeRow::CanResetToDefault) )
633     Объявляет — static FSlateIcon EnabledResetToDefaultIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault");
634     Объявляет — static FSlateIcon DisabledResetToDefaultIcon(FAppStyle::Get().GetStyleSetName(), "NoBrush");
635     Записывает в ResetToDefaultButton.Icon значение TAttribute<FSlateIcon>::Create([this]() { if (DetailTreeItem.IsValid() && DetailTreeItem.Pin()->IsResetToDefaultVisible()) { return EnabledResetToDefaultIcon; } return DisabledResetToDefaultIcon; })
645     Записывает в ResetToDefaultButton.ToolTip значение TAttribute<FText>::Create([this]() { if (DetailTreeItem.IsValid() && DetailTreeItem.Pin()->IsResetToDefaultVisible()) { return NSLOCTEXT("PropertyEditor", "ResetToDefaultPropertyValueToolTip", "Reset this property to its default value."); } return FText::GetEmpty(); })
655     Вызывает CreateGlobalExtensionWidgets(ExtensionButtons)
657     Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
658     Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
659     Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "DetailsView.ExtensionToolBar")
660     Вызывает ToolbarBuilder.SetIsFocusable(false)
662     Перебор — for (const FPropertyRowExtensionButton& Extension : ExtensionButtons)
664       Вызывает ToolbarBuilder.AddToolBarButton(Extension.UIAction, NAME_None, Extension.Label, Extension.ToolTip, Extension.Icon)
667     Операция — Splitter->AddSlot() .Value(InColumnSizeData.GetRightColumnWidth()) .OnSlotResized(InColumnSizeData.GetOnRightColumnResized()) .MinSize(InColumnSizeData.GetRightColumnMinWidth()) [ SNew(SBox) .Padding(0) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ ToolbarBuilder.MakeWidget() ] ]
682   Возвращает Splitter
685 Возвращает SNullWidget::NullWidget
```

<a id="sym-164886"></a>

## SColorGradingDetailTreeRow::CreatePropertyWidget::__anon65b5d3880102

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 522 · function

```
SColorGradingDetailTreeRow::CreatePropertyWidget::__anon65b5d3880102()
```

Лямбда AST · строки 522–522

```
522 Захват лямбды — [this]
522 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-164887"></a>

## SColorGradingDetailTreeRow::CreatePropertyWidget::__anon65b5d3880202

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 636 · function

```
SColorGradingDetailTreeRow::CreatePropertyWidget::__anon65b5d3880202()
```

Лямбда AST · строки 636–643

```
635 Захват лямбды — [this]
637 Если (DetailTreeItem.IsValid() && DetailTreeItem.Pin()->IsResetToDefaultVisible())
639   Возвращает EnabledResetToDefaultIcon
642 Возвращает DisabledResetToDefaultIcon
```

<a id="sym-164888"></a>

## SColorGradingDetailTreeRow::CreatePropertyWidget::__anon65b5d3880302

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 646 · function

```
SColorGradingDetailTreeRow::CreatePropertyWidget::__anon65b5d3880302()
```

Лямбда AST · строки 646–653

```
645 Захват лямбды — [this]
647 Если (DetailTreeItem.IsValid() && DetailTreeItem.Pin()->IsResetToDefaultVisible())
649   Возвращает NSLOCTEXT("PropertyEditor", "ResetToDefaultPropertyValueToolTip", "Reset this property to its default value.")
652 Возвращает FText::GetEmpty()
```

<a id="sym-164889"></a>

## SColorGradingDetailTreeRow::CreateGlobalExtensionWidgets

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 688 · function

```
void SColorGradingDetailTreeRow::CreateGlobalExtensionWidgets(TArray<FPropertyRowExtensionButton> & OutExtensions) const
```

AST · строки 688–698

```
691 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
693 Объявляет — FOnGenerateGlobalRowExtensionArgs Args;
694 Записывает в Args.OwnerTreeNode значение DetailTreeItem.Pin()->GetDetailTreeNode()
695 Записывает в Args.PropertyHandle значение DetailTreeItem.Pin()->GetPropertyHandle()
697 Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(Args, OutExtensions)
```

<a id="sym-164890"></a>

## SColorGradingDetailTreeRow::IsRowEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 700 · function

```
bool SColorGradingDetailTreeRow::IsRowEnabled() const
```

AST · строки 700–716

```
702 Если (DetailTreeItem.IsValid())
705   Если (DetailTreeItem.Pin()->IsCategory())
707     Возвращает true
710   Возвращает DetailTreeItem.Pin()->IsPropertyEditingEnabled().Get(true) && WidgetRow.IsEnabledAttr.Get(true) && WidgetRow.EditConditionValue.Get(true)
715 Возвращает false
```

<a id="sym-164891"></a>

## SColorGradingDetailTreeRow::IsRowValueEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 718 · function

```
bool SColorGradingDetailTreeRow::IsRowValueEnabled() const
```

AST · строки 718–721

```
720 Возвращает IsRowEnabled() && WidgetRow.IsValueEnabledAttr.Get(true)
```

<a id="sym-164892"></a>

## SColorGradingDetailTreeRow::GetPropertyIndent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 723 · function

```
int32 SColorGradingDetailTreeRow::GetPropertyIndent() const
```

AST · строки 723–727

```
725 Объявляет — const int32 PropertyIndentLevel = FMath::Max(GetIndentLevel() - 1, 0);
726 Возвращает PropertyIndentLevel
```

<a id="sym-164893"></a>

## SColorGradingDetailTreeRow::GetIndentBackgroundColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 729 · function

```
FSlateColor SColorGradingDetailTreeRow::GetIndentBackgroundColor(int32 Indent) const
```

AST · строки 729–761

```
731 Объявляет — int32 ColorIndex = 0;
732 Объявляет — int32 Increment = 1;
734 Цикл — for (int32 Index = 0; Index < Indent; ++Index)
736   Обновляет ColorIndex операцией += с Increment
738   Если (ColorIndex == 0 || ColorIndex == 3)
740     Записывает в Increment значение -Increment
744 Объявляет — static const uint8 ColorOffsets[] = { 0, 4, (4 + 2), (6 + 4), (10 + 6) };
749 Объявляет — const FSlateColor BaseSlateColor = IsHovered() ? FAppStyle::Get().GetSlateColor("Colors.Header") : FAppStyle::Get().GetSlateColor("Colors.Panel");
753 Объявляет — const FColor BaseColor = BaseSlateColor.GetSpecifiedColor().ToFColor(true);
755 Объявляет — const FColor ColorWithOffset( BaseColor.R + ColorOffsets[ColorIndex], BaseColor.G + ColorOffsets[ColorIndex], BaseColor.B + ColorOffsets[ColorIndex]);
760 Возвращает FSlateColor(FLinearColor::FromSRGBColor(ColorWithOffset))
```

<a id="sym-164894"></a>

## SColorGradingDetailTreeRow::GetRowBackgroundBrush

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 763 · function

```
const FSlateBrush * SColorGradingDetailTreeRow::GetRowBackgroundBrush() const
```

AST · строки 763–767

```
765 Объявляет — const bool bIsCategory = DetailTreeItem.IsValid() ? DetailTreeItem.Pin()->IsCategory() : false;
766 Возвращает bIsCategory ? FAppStyle::Get().GetBrush("DetailsView.CategoryTop") : FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-164895"></a>

## SColorGradingDetailTreeRow::GetRowBackgroundColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 769 · function

```
FSlateColor SColorGradingDetailTreeRow::GetRowBackgroundColor() const
```

AST · строки 769–773

```
771 Объявляет — bool bIsCategory = DetailTreeItem.IsValid() ? DetailTreeItem.Pin()->IsCategory() : false;
772 Возвращает bIsCategory ? FSlateColor(FLinearColor::White) : GetIndentBackgroundColor(GetPropertyIndent())
```

<a id="sym-164896"></a>

## SColorGradingDetailTreeRow::GetScrollWellBackgroundBrush

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 775 · function

```
const FSlateBrush * SColorGradingDetailTreeRow::GetScrollWellBackgroundBrush(TWeakPtr<STableViewBase> OwnerTableViewWeak) const
```

AST · строки 775–785

```
777 Объявляет — const bool bIsScrollBarVisible = OwnerTableViewWeak.Pin()->GetScrollbarVisibility() == EVisibility::Visible;
779 Если (bIsScrollBarVisible)
781   Возвращает FAppStyle::Get().GetBrush("DetailsView.GridLine")
784 Возвращает GetRowBackgroundBrush()
```

<a id="sym-164897"></a>

## SColorGradingDetailTreeRow::GetScrollWellBackgroundColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 787 · function

```
FSlateColor SColorGradingDetailTreeRow::GetScrollWellBackgroundColor(TWeakPtr<STableViewBase> OwnerTableViewWeak) const
```

AST · строки 787–797

```
789 Объявляет — const bool bIsScrollBarVisible = OwnerTableViewWeak.Pin()->GetScrollbarVisibility() == EVisibility::Visible;
791 Если (bIsScrollBarVisible)
793   Возвращает FSlateColor(EStyleColor::White)
796 Возвращает GetRowBackgroundColor()
```

<a id="sym-164898"></a>

## SColorGradingDetailTreeRow::OnResetToDefaultClicked

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 799 · function

```
void SColorGradingDetailTreeRow::OnResetToDefaultClicked()
```

AST · строки 799–812

```
801 Если (DetailTreeItem.IsValid())
803   Если (WidgetRow.CustomResetToDefault.IsSet())
805     Вызывает WidgetRow.CustomResetToDefault.GetValue().OnResetToDefaultClicked(DetailTreeItem.Pin()->GetPropertyHandle())
807   Иначе
809     Вызывает DetailTreeItem.Pin()->ResetToDefault()
```

<a id="sym-164899"></a>

## SColorGradingDetailTreeRow::CanResetToDefault

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 814 · function

```
bool SColorGradingDetailTreeRow::CanResetToDefault() const
```

AST · строки 814–827

```
816 Если (DetailTreeItem.IsValid())
818   Если (WidgetRow.CustomResetToDefault.IsSet())
820     Возвращает WidgetRow.CustomResetToDefault.GetValue().IsResetToDefaultVisible(DetailTreeItem.Pin()->GetPropertyHandle())
823   Возвращает DetailTreeItem.Pin()->IsResetToDefaultVisible() && IsRowValueEnabled()
826 Возвращает false
```

<a id="sym-164900"></a>

## SColorGradingDetailTreeRow::OnRowDragLeave

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 829 · function

```
void SColorGradingDetailTreeRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 829–835

```
831 Если (TSharedPtr<FDecoratedDragDropOp> DecoratedOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>())
833   Вызывает DecoratedOp->ResetToDefaultToolTip()
```

<a id="sym-164901"></a>

## SColorGradingDetailTreeRow::OnRowAcceptDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 837 · function

```
FReply SColorGradingDetailTreeRow::OnRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedRef<FColorGradingDetailTreeItem> TargetItem)
```

AST · строки 837–883

```
839 Если (WidgetRow.CustomDragDropHandler)
841   Если (WidgetRow.CustomDragDropHandler->AcceptDrop(DragDropEvent, DropZone))
843     Возвращает FReply::Handled()
846   Возвращает FReply::Unhandled()
849 Если (TSharedPtr<UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp> ArrayRowDropOp = DragDropEvent.GetOperationAs<UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp>())
851   Если (ArrayRowDropOp->RowBeingDragged.IsValid())
853     Объявляет — TSharedPtr<IPropertyHandle> SwappingPropertyHandle = ArrayRowDropOp->RowBeingDragged.Pin()->GetPropertyHandle();
854     Объявляет — TSharedPtr<IPropertyHandle> ThisPropertyHandle = GetPropertyHandle();
856     Если (SwappingPropertyHandle.IsValid() && ThisPropertyHandle.IsValid())
858       Объявляет — const int32 OriginalIndex = SwappingPropertyHandle->GetIndexInArray();
859       Объявляет — const int32 NewIndex = GetDropNewIndex(OriginalIndex, ThisPropertyHandle->GetIndexInArray(), DropZone);
862       Объявляет — const bool bSwappingRowExpansion = ArrayRowDropOp->RowBeingDragged.Pin()->IsItemExpanded();
863       Объявляет — const bool bThisRowExpansion = IsItemExpanded();
865       Если (bSwappingRowExpansion != bThisRowExpansion)
867         Вызывает ArrayRowDropOp->RowBeingDragged.Pin()->ToggleExpansion()
868         Вызывает ToggleExpansion()
871       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MoveRow", "Move Row"));
873       Вызывает SwappingPropertyHandle->GetParentHandle()->NotifyPreChange()
874       Вызывает SwappingPropertyHandle->GetParentHandle()->AsArray()->MoveElementTo(OriginalIndex, NewIndex)
875       Вызывает SwappingPropertyHandle->GetParentHandle()->NotifyPostChange(EPropertyChangeType::ArrayMove)
877       Возвращает FReply::Handled()
882 Возвращает FReply::Unhandled()
```

<a id="sym-164902"></a>

## SColorGradingDetailTreeRow::CanRowAcceptDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 885 · function

```
TOptional<EItemDropZone> SColorGradingDetailTreeRow::CanRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedRef<FColorGradingDetailTreeItem> Type)
```

AST · строки 885–918

```
887 Если (WidgetRow.CustomDragDropHandler)
890   Если (DropZone == EItemDropZone::BelowItem && IsItemExpanded())
892     Возвращает TOptional<EItemDropZone>()
895   Возвращает WidgetRow.CustomDragDropHandler->CanAcceptDrop(DragDropEvent, DropZone)
898 Если (TSharedPtr<UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp> ArrayRowDropOp = DragDropEvent.GetOperationAs<UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp>())
901   Объявляет — const FGeometry& Geometry = GetTickSpaceGeometry();
902   Объявляет — const float LocalPointerY = Geometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()).Y;
903   Объявляет — const EItemDropZone OverrideDropZone = LocalPointerY < Geometry.GetLocalSize().Y * 0.5f ? EItemDropZone::AboveItem : EItemDropZone::BelowItem;
905   Объявляет — const bool bIsValidDrop = IsValidDrop(DragDropEvent, OverrideDropZone);
907   Вызывает ArrayRowDropOp->SetValidTarget(bIsValidDrop)
909   Если (!bIsValidDrop)
911     Возвращает TOptional<EItemDropZone>()
914   Возвращает OverrideDropZone
917 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-164903"></a>

## SColorGradingDetailTreeRow::IsValidDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 920 · function

```
bool SColorGradingDetailTreeRow::IsValidDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 920–960

```
922 Если (DropZone == EItemDropZone::OntoItem)
924   Возвращает false
927 Если (DropZone == EItemDropZone::BelowItem && IsItemExpanded())
929   Возвращает false
932 Если (TSharedPtr<UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp> ArrayRowDropOp = DragDropEvent.GetOperationAs<UE::ColorGradingDetailTreeRow::FArrayRowDragDropOp>())
934   Если (DetailTreeItem.IsValid() && !DetailTreeItem.Pin()->IsReorderable())
936     Возвращает false
939   Если (ArrayRowDropOp->RowBeingDragged.IsValid())
941     Объявляет — TSharedPtr<IPropertyHandle> SwappingPropertyHandle = ArrayRowDropOp->RowBeingDragged.Pin()->GetPropertyHandle();
942     Объявляет — TSharedPtr<IPropertyHandle> ThisPropertyHandle = GetPropertyHandle();
943     Если (ThisPropertyHandle.IsValid() && SwappingPropertyHandle.IsValid() && !SwappingPropertyHandle->IsSamePropertyNode(ThisPropertyHandle))
945       Объявляет — const int32 OriginalIndex = SwappingPropertyHandle->GetIndexInArray();
946       Объявляет — const int32 NewIndex = GetDropNewIndex(OriginalIndex, ThisPropertyHandle->GetIndexInArray(), DropZone);
948       Если (OriginalIndex != NewIndex)
950         Если (SwappingPropertyHandle->GetParentHandle()->AsArray() && SwappingPropertyHandle->GetParentHandle()->IsSamePropertyNode(ThisPropertyHandle->GetParentHandle()))
952           Возвращает true
959 Возвращает false
```

<a id="sym-164904"></a>

## SColorGradingDetailTreeRow::GetDropNewIndex

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 962 · function

```
int32 SColorGradingDetailTreeRow::GetDropNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone) const
```

AST · строки 962–979

```
964 Вызывает check(DropZone != EItemDropZone::OntoItem)
966 Объявляет — int32 NewIndex = DropOntoIndex;
967 Если (DropZone == EItemDropZone::BelowItem)
970   Операция — NewIndex++
972 Если (OriginalIndex < NewIndex)
975   Операция — NewIndex--
978 Возвращает ensure(NewIndex >= 0) ? NewIndex : 0
```

<a id="sym-164905"></a>

## SColorGradingDetailTreeRow::CopyPropertyName

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 981 · function

```
void SColorGradingDetailTreeRow::CopyPropertyName()
```

AST · строки 981–991

```
983 Если (DetailTreeItem.IsValid())
985   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailTreeItem.Pin()->GetPropertyHandle();
986   Если (PropertyHandle.IsValid())
988     Вызывает FPlatformApplicationMisc::ClipboardCopy(*PropertyHandle->GetPropertyDisplayName().ToString())
```

<a id="sym-164906"></a>

## SColorGradingDetailTreeRow::CopyPropertyValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 993 · function

```
void SColorGradingDetailTreeRow::CopyPropertyValue()
```

AST · строки 993–1007

```
995 Если (DetailTreeItem.IsValid())
997   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailTreeItem.Pin()->GetPropertyHandle();
998   Если (PropertyHandle.IsValid())
1000     Объявляет — FString Value;
1001     Если (PropertyHandle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
1003       Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-164907"></a>

## SColorGradingDetailTreeRow::CanPastePropertyValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 1009 · function

```
bool SColorGradingDetailTreeRow::CanPastePropertyValue()
```

AST · строки 1009–1023

```
1011 Объявляет — FString ClipboardContent;
1012 Если (DetailTreeItem.IsValid())
1014   Если (DetailTreeItem.Pin()->GetPropertyHandle()->IsEditConst())
1016     Возвращает false
1019   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
1022 Возвращает !ClipboardContent.IsEmpty()
```

<a id="sym-164908"></a>

## SColorGradingDetailTreeRow::PastePropertyValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 1025 · function

```
void SColorGradingDetailTreeRow::PastePropertyValue()
```

AST · строки 1025–1038

```
1027 Объявляет — FString ClipboardContent;
1028 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
1030 Если (!ClipboardContent.IsEmpty() && DetailTreeItem.IsValid())
1032   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailTreeItem.Pin()->GetPropertyHandle();
1033   Если (PropertyHandle.IsValid())
1035     Вызывает PropertyHandle->SetValueFromFormattedString(ClipboardContent, EPropertyValueSetFlags::InstanceObjects)
```

<a id="sym-164909"></a>

## SColorGradingDetailTreeRow::SetExpansionStateForAll

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 1040 · function

```
void SColorGradingDetailTreeRow::SetExpansionStateForAll(bool bShouldBeExpanded)
```

AST · строки 1040–1046

```
1042 Если (DetailTreeItem.IsValid())
1044   Вызывает SetExpansionStateRecursive(DetailTreeItem.Pin().ToSharedRef(), bShouldBeExpanded)
```

<a id="sym-164910"></a>

## SColorGradingDetailTreeRow::SetExpansionStateRecursive

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.cpp, строка 1048 · function

```
void SColorGradingDetailTreeRow::SetExpansionStateRecursive(const TSharedRef<FColorGradingDetailTreeItem> & TreeItem,bool bShouldBeExpanded)
```

AST · строки 1048–1062

```
1050 Если (OwnerTablePtr.IsValid())
1052   Вызывает OwnerTablePtr.Pin()->Private_SetItemExpansion(TreeItem, bShouldBeExpanded)
1054   Объявляет — TArray<TSharedRef<FColorGradingDetailTreeItem>> Children;
1055   Вызывает TreeItem->GetChildren(Children)
1057   Перебор — for (const TSharedRef<FColorGradingDetailTreeItem>& Child : Children)
1059     Вызывает SetExpansionStateRecursive(Child, bShouldBeExpanded)
```

<a id="sym-164911"></a>

## SColorGradingDetailTreeRow::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 19 · function

```
SColorGradingDetailTreeRow::SLATE_BEGIN_ARGS(SColorGradingDetailTreeRow)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-164912"></a>

## SColorGradingDetailTreeRow::SLATE_END_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 20 · prototype

```
SColorGradingDetailTreeRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-164913"></a>

## SColorGradingDetailTreeRow::ConstructChildren

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 24 · prototype

```
void SColorGradingDetailTreeRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164881)

<a id="sym-164914"></a>

## SColorGradingDetailTreeRow::OnMouseButtonUp

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 25 · prototype

```
FReply SColorGradingDetailTreeRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164882)

<a id="sym-164915"></a>

## SColorGradingDetailTreeRow::GetPropertyHandle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 29 · prototype

```
TSharedPtr<IPropertyHandle> SColorGradingDetailTreeRow::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164883)

Комментарий исходника

```
Gets the property handle of the property this row represents, if applicable
```

<a id="sym-164916"></a>

## SColorGradingDetailTreeRow::CreateDragDropOperation

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 32 · prototype

```
TSharedPtr<FDragDropOperation> SColorGradingDetailTreeRow::CreateDragDropOperation()
```

[Разбор связанной реализации](symbols-0165.md#sym-164884)

Комментарий исходника

```
Creates a new drag drop operation for the property row
```

<a id="sym-164917"></a>

## SColorGradingDetailTreeRow::CreatePropertyWidget

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 36 · prototype

```
TSharedRef<SWidget> SColorGradingDetailTreeRow::CreatePropertyWidget(const FDetailColumnSizeData & InColumnSizeData)
```

[Разбор связанной реализации](symbols-0165.md#sym-164885)

Комментарий исходника

```
Creates the widgets necessary to display the property this row represents
```

<a id="sym-164918"></a>

## SColorGradingDetailTreeRow::CreateGlobalExtensionWidgets

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 39 · prototype

```
void SColorGradingDetailTreeRow::CreateGlobalExtensionWidgets(TArray<FPropertyRowExtensionButton> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164889)

Комментарий исходника

```
Broadcasts the property editor module's global row extension delegate
```

<a id="sym-164919"></a>

## SColorGradingDetailTreeRow::IsRowEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 42 · prototype

```
bool SColorGradingDetailTreeRow::IsRowEnabled() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164890)

Комментарий исходника

```
Gets whether the row is enabled
```

<a id="sym-164920"></a>

## SColorGradingDetailTreeRow::IsRowValueEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 45 · prototype

```
bool SColorGradingDetailTreeRow::IsRowValueEnabled() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164891)

Комментарий исходника

```
Gets whether the row's value is enabled
```

<a id="sym-164921"></a>

## SColorGradingDetailTreeRow::GetPropertyIndent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 48 · prototype

```
int32 SColorGradingDetailTreeRow::GetPropertyIndent() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164892)

Комментарий исходника

```
Gets the level of indent this row is at
```

<a id="sym-164922"></a>

## SColorGradingDetailTreeRow::GetIndentBackgroundColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 51 · prototype

```
FSlateColor SColorGradingDetailTreeRow::GetIndentBackgroundColor(int32 Indent) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164893)

Комментарий исходника

```
Gets the background color for the row depending on its level of indent
```

<a id="sym-164923"></a>

## SColorGradingDetailTreeRow::GetRowBackgroundBrush

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 54 · prototype

```
const FSlateBrush * SColorGradingDetailTreeRow::GetRowBackgroundBrush() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164894)

Комментарий исходника

```
Gets the brush for the row's background border
```

<a id="sym-164924"></a>

## SColorGradingDetailTreeRow::GetRowBackgroundColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 57 · prototype

```
FSlateColor SColorGradingDetailTreeRow::GetRowBackgroundColor() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164895)

Комментарий исходника

```
Gets the color for the row's background border
```

<a id="sym-164925"></a>

## SColorGradingDetailTreeRow::GetScrollWellBackgroundBrush

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 60 · prototype

```
const FSlateBrush * SColorGradingDetailTreeRow::GetScrollWellBackgroundBrush(TWeakPtr<STableViewBase> OwnerTableViewWeak) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164896)

Комментарий исходника

```
Gets the brush for the row's scroll well
```

<a id="sym-164926"></a>

## SColorGradingDetailTreeRow::GetScrollWellBackgroundColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 63 · prototype

```
FSlateColor SColorGradingDetailTreeRow::GetScrollWellBackgroundColor(TWeakPtr<STableViewBase> OwnerTableViewWeak) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164897)

Комментарий исходника

```
Gets the color for the row's scroll well
```

<a id="sym-164927"></a>

## SColorGradingDetailTreeRow::OnResetToDefaultClicked

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 66 · prototype

```
void SColorGradingDetailTreeRow::OnResetToDefaultClicked()
```

[Разбор связанной реализации](symbols-0165.md#sym-164898)

Комментарий исходника

```
Raised when the property's Reset to Default button is pressed
```

<a id="sym-164928"></a>

## SColorGradingDetailTreeRow::CanResetToDefault

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 69 · prototype

```
bool SColorGradingDetailTreeRow::CanResetToDefault() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164899)

Комментарий исходника

```
Gets whether the property's Reset to Default button can be pressed
```

<a id="sym-164929"></a>

## SColorGradingDetailTreeRow::OnRowDragLeave

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 72 · prototype

```
void SColorGradingDetailTreeRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164900)

Комментарий исходника

```
Raised when a drag drop event leaves this row
```

<a id="sym-164930"></a>

## SColorGradingDetailTreeRow::OnRowAcceptDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 75 · prototype

```
FReply SColorGradingDetailTreeRow::OnRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedRef<FColorGradingDetailTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0165.md#sym-164901)

Комментарий исходника

```
Raised when a drag drop event is released on this row
```

<a id="sym-164931"></a>

## SColorGradingDetailTreeRow::CanRowAcceptDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 78 · prototype

```
TOptional<EItemDropZone> SColorGradingDetailTreeRow::CanRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedRef<FColorGradingDetailTreeItem> Type)
```

[Разбор связанной реализации](symbols-0165.md#sym-164902)

Комментарий исходника

```
Indicates whether the drag drop event can be accepted by this row
```

<a id="sym-164932"></a>

## SColorGradingDetailTreeRow::IsValidDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 81 · prototype

```
bool SColorGradingDetailTreeRow::IsValidDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164903)

Комментарий исходника

```
Gets whether the specified drag drop event is allowed to be dropped onto this row
```

<a id="sym-164933"></a>

## SColorGradingDetailTreeRow::GetDropNewIndex

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 84 · prototype

```
int32 SColorGradingDetailTreeRow::GetDropNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164904)

Комментарий исходника

```
Gets the index to use when another row has been dragged onto this row, and an array element swap is taking place
```

<a id="sym-164934"></a>

## SColorGradingDetailTreeRow::CopyPropertyName

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 87 · prototype

```
void SColorGradingDetailTreeRow::CopyPropertyName()
```

[Разбор связанной реализации](symbols-0165.md#sym-164905)

Комментарий исходника

```
Copies the property name to the clipboard
```

<a id="sym-164935"></a>

## SColorGradingDetailTreeRow::CopyPropertyValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 90 · prototype

```
void SColorGradingDetailTreeRow::CopyPropertyValue()
```

[Разбор связанной реализации](symbols-0165.md#sym-164906)

Комментарий исходника

```
Copies the property value to the clipboard
```

<a id="sym-164936"></a>

## SColorGradingDetailTreeRow::CanPastePropertyValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 93 · prototype

```
bool SColorGradingDetailTreeRow::CanPastePropertyValue()
```

[Разбор связанной реализации](symbols-0165.md#sym-164907)

Комментарий исходника

```
Checks to see if this property can receive a pasted value from the clipboard
```

<a id="sym-164937"></a>

## SColorGradingDetailTreeRow::PastePropertyValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 96 · prototype

```
void SColorGradingDetailTreeRow::PastePropertyValue()
```

[Разбор связанной реализации](symbols-0165.md#sym-164908)

Комментарий исходника

```
Pastes the value in the clipboard into this property
```

<a id="sym-164938"></a>

## SColorGradingDetailTreeRow::SetExpansionStateForAll

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 99 · prototype

```
void SColorGradingDetailTreeRow::SetExpansionStateForAll(bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0165.md#sym-164909)

Комментарий исходника

```
Sets the expansion state for this row and all of its children
```

<a id="sym-164939"></a>

## SColorGradingDetailTreeRow::SetExpansionStateRecursive

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailTreeRow.h, строка 102 · prototype

```
void SColorGradingDetailTreeRow::SetExpansionStateRecursive(const TSharedRef<FColorGradingDetailTreeItem> & TreeItem,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0165.md#sym-164910)

Комментарий исходника

```
Recursively sets the expansion state for the specified tree item and its children
```

<a id="sym-164940"></a>

## SColorGradingDetailView::Construct

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 21 · function

```
void SColorGradingDetailView::Construct(const FArguments & InArgs)
```

AST · строки 21–71

```
23 Записывает в PropertyRowGeneratorSource значение InArgs._PropertyRowGeneratorSource
24 Записывает в OnFilterDetailTreeNode значение InArgs._OnFilterDetailTreeNode
26 Вызывает ColumnSizeData.SetValueColumnWidth(0.5f)
27 Вызывает ColumnSizeData.SetRightColumnMinWidth(22)
29 Вызывает UpdateTreeNodes()
31 Объявляет — TSharedRef<SScrollBar> ExternalScrollbar = SNew(SScrollBar);
32 Вызывает ExternalScrollbar->SetVisibility(TAttribute<EVisibility>(this, &SColorGradingDetailView::GetScrollBarVisibility))
34 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
36 Операция — VerticalBox->AddSlot() .FillHeight(1) .Padding(0) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(DetailTree, SDetailTree) .TreeItemsSource(&RootTreeNodes) .OnGenerateRow(this, &SColorGradingDetailView::GenerateNodeRow) .OnGetChildren(this, &SColorGradingDetailView::GetChildrenForNode) .OnSetExpansionRecursive(this, &SColorGradingDetailView::OnSetExpansionRecursive) .OnRowReleased(this, &SColorGradingDetailView::OnRowReleased) .OnExpansionChanged(this, &SColorGradingDetailView::OnExpansionChanged) .SelectionMode(ESelectionMode::None) .HandleDirectionalNavigation(false) .AllowOverscroll(EAllowOverscroll::Yes) .ExternalScrollbar(ExternalScrollbar) ] + SOverlay::Slot() .HAlign(HAlign_Right) [ SNew(SBox) .WidthOverride(16.0f) [ ExternalScrollbar ] ] ]
67 Операция — ChildSlot [ VerticalBox ]
```

<a id="sym-164941"></a>

## SColorGradingDetailView::Tick

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 73 · function

```
void SColorGradingDetailView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 73–87

```
75 Если (TreeItemsToSetExpansionState.Num() > 0)
77   Перебор — for (const TPair<TWeakPtr<FColorGradingDetailTreeItem>, bool>& Pair : TreeItemsToSetExpansionState)
79     Если (TSharedPtr<FColorGradingDetailTreeItem> DetailTreeItem = Pair.Key.Pin())
81       Вызывает DetailTree->SetItemExpansion(DetailTreeItem.ToSharedRef(), Pair.Value)
85   Вызывает TreeItemsToSetExpansionState.Empty()
```

<a id="sym-164942"></a>

## SColorGradingDetailView::Refresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 89 · function

```
void SColorGradingDetailView::Refresh()
```

AST · строки 89–93

```
91 Вызывает UpdateTreeNodes()
92 Вызывает DetailTree->RebuildList()
```

<a id="sym-164943"></a>

## SColorGradingDetailView::SaveExpandedItems

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 95 · function

```
void SColorGradingDetailView::SaveExpandedItems()
```

AST · строки 95–136

```
97 Объявляет — TSet<FString> ObjectTypes;
98 Если (PropertyRowGeneratorSource.IsValid())
100   Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGeneratorSource->GetSelectedObjects();
102   Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
104     Если (Object.IsValid())
106       Вызывает ObjectTypes.Add(Object->GetClass()->GetName())
111 Объявляет — FString ExpandedDetailNodesString;
112 Перебор — for (const FString& DetailNode : ExpandedDetailNodes)
114   Обновляет ExpandedDetailNodesString операцией += с DetailNode
115   Обновляет ExpandedDetailNodesString операцией += с TEXT(",")
118 Перебор — for (const FString& ObjectType : ObjectTypes)
120   Если (!ExpandedDetailNodesString.IsEmpty())
122     Вызывает GConfig->SetString(TEXT("ColorGradingDetailsExpansion"), *ObjectType, *ExpandedDetailNodesString, GEditorPerProjectIni)
124   Иначе
127     Объявляет — FString SavedExpandedDetailNodesString;
128     Вызывает GConfig->GetString(TEXT("ColorGradingDetailsExpansion"), *ObjectType, SavedExpandedDetailNodesString, GEditorPerProjectIni)
130     Если (!SavedExpandedDetailNodesString.IsEmpty())
132       Вызывает GConfig->SetString(TEXT("ColorGradingDetailsExpansion"), *ObjectType, *ExpandedDetailNodesString, GEditorPerProjectIni)
```

<a id="sym-164944"></a>

## SColorGradingDetailView::RestoreExpandedItems

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 138 · function

```
void SColorGradingDetailView::RestoreExpandedItems()
```

AST · строки 138–163

```
140 Объявляет — TSet<FString> ObjectTypes;
141 Если (PropertyRowGeneratorSource.IsValid())
143   Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGeneratorSource->GetSelectedObjects();
145   Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
147     Если (Object.IsValid())
149       Вызывает ObjectTypes.Add(Object->GetClass()->GetName())
154 Перебор — for (const FString& ObjectType : ObjectTypes)
156   Объявляет — FString SavedExpandedDetailNodesString;
157   Вызывает GConfig->GetString(TEXT("ColorGradingDetailsExpansion"), *ObjectType, SavedExpandedDetailNodesString, GEditorPerProjectIni)
158   Объявляет — TArray<FString> SavedExpandedDetailNodes;
159   Вызывает SavedExpandedDetailNodesString.ParseIntoArray(SavedExpandedDetailNodes, TEXT(","), true)
161   Вызывает ExpandedDetailNodes.Append(SavedExpandedDetailNodes)
```

<a id="sym-164945"></a>

## SColorGradingDetailView::UpdateTreeNodes

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 165 · function

```
void SColorGradingDetailView::UpdateTreeNodes()
```

AST · строки 165–195

```
167 Вызывает RootTreeNodes.Empty()
169 Вызывает RestoreExpandedItems()
171 Если (PropertyRowGeneratorSource.IsValid())
173   Объявляет — TArray<TSharedRef<IDetailTreeNode>> RawRootTreeNodes = PropertyRowGeneratorSource->GetRootTreeNodes();
175   Перебор — for (const TSharedRef<IDetailTreeNode>& RootTreeNode : RawRootTreeNodes)
177     Объявляет — bool bShouldDisplayNode = true;
178     Если (OnFilterDetailTreeNode.IsBound())
180       Записывает в bShouldDisplayNode значение OnFilterDetailTreeNode.Execute(RootTreeNode)
183     Если (bShouldDisplayNode)
185       Объявляет — TSharedRef<FDetailTreeNode> CastRootTreeNode = StaticCastSharedRef<FDetailTreeNode>(RootTreeNode);
186       Объявляет — TSharedRef<FColorGradingDetailTreeItem> RootTreeItem = MakeShared<FColorGradingDetailTreeItem>(CastRootTreeNode);
187       Вызывает RootTreeItem->Initialize(OnFilterDetailTreeNode)
189       Вызывает RootTreeNodes.Add(RootTreeItem)
191       Вызывает UpdateExpansionState(RootTreeItem)
```

<a id="sym-164946"></a>

## SColorGradingDetailView::UpdateExpansionState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 197 · function

```
void SColorGradingDetailView::UpdateExpansionState(const TSharedRef<FColorGradingDetailTreeItem> InTreeItem)
```

AST · строки 197–232

```
199 Если (InTreeItem->IsCategory())
201   Вызывает TreeItemsToSetExpansionState.Add(InTreeItem, InTreeItem->ShouldBeExpanded())
203 Иначе
203   Если (InTreeItem->IsItem())
205     Объявляет — TSharedPtr<FColorGradingDetailTreeItem> ParentCategory = InTreeItem->GetParent().Pin();
206     Цикл с условием — while (ParentCategory.IsValid() && !ParentCategory->IsCategory())
208       Записывает в ParentCategory значение ParentCategory->GetParent().Pin()
211     Объявляет — FString Key;
212     Если (ParentCategory.IsValid())
214       Записывает в Key значение ParentCategory->GetNodeName().ToString() + TEXT(".") + InTreeItem->GetNodeName().ToString()
216     Иначе
218       Записывает в Key значение InTreeItem->GetNodeName().ToString()
221     Объявляет — const bool bShouldItemBeExpanded = ExpandedDetailNodes.Contains(Key) && InTreeItem->HasChildren();
222     Вызывает TreeItemsToSetExpansionState.Add(InTreeItem, bShouldItemBeExpanded)
225 Объявляет — TArray<TSharedRef<FColorGradingDetailTreeItem>> Children;
226 Вызывает InTreeItem->GetChildren(Children)
228 Перебор — for (const TSharedRef<FColorGradingDetailTreeItem>& Child : Children)
230   Вызывает UpdateExpansionState(Child)
```

<a id="sym-164947"></a>

## SColorGradingDetailView::GenerateNodeRow

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 234 · function

```
TSharedRef<ITableRow> SColorGradingDetailView::GenerateNodeRow(TSharedRef<FColorGradingDetailTreeItem> InTreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SColorGradingDetailTreeRow, InTreeItem, OwnerTable, ColumnSizeData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает SNew(SColorGradingDetailTreeRow, InTreeItem, OwnerTable, ColumnSizeData)
```

<a id="sym-164948"></a>

## SColorGradingDetailView::GetChildrenForNode

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 239 · function

```
void SColorGradingDetailView::GetChildrenForNode(TSharedRef<FColorGradingDetailTreeItem> InTreeItem,TArray<TSharedRef<FColorGradingDetailTreeItem>> & OutChildren)
```

Передаёт управление InTreeItem->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает InTreeItem->GetChildren(OutChildren)
```

<a id="sym-164949"></a>

## SColorGradingDetailView::SetNodeExpansionState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 244 · function

```
void SColorGradingDetailView::SetNodeExpansionState(TSharedRef<FColorGradingDetailTreeItem> InTreeItem,bool bIsItemExpanded,bool bRecursive)
```

AST · строки 244–291

```
246 Объявляет — TArray<TSharedRef<FColorGradingDetailTreeItem>> Children;
247 Вызывает InTreeItem->GetChildren(Children)
249 Если (Children.Num())
251   Объявляет — const bool bShouldSaveState = true;
252   Вызывает InTreeItem->OnItemExpansionChanged(bIsItemExpanded, bShouldSaveState)
255   Если (InTreeItem->IsItem())
257     Объявляет — TSharedPtr<FColorGradingDetailTreeItem> ParentCategory = InTreeItem->GetParent().Pin();
258     Цикл с условием — while (ParentCategory.IsValid() && !ParentCategory->IsCategory())
260       Записывает в ParentCategory значение ParentCategory->GetParent().Pin()
263     Объявляет — FString Key;
264     Если (ParentCategory.IsValid())
266       Записывает в Key значение ParentCategory->GetNodeName().ToString() + TEXT(".") + InTreeItem->GetNodeName().ToString()
268     Иначе
270       Записывает в Key значение InTreeItem->GetNodeName().ToString()
273     Если (bIsItemExpanded)
275       Вызывает ExpandedDetailNodes.Add(Key)
277     Иначе
279       Вызывает ExpandedDetailNodes.Remove(Key)
283   Если (bRecursive)
285     Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
287       Вызывает SetNodeExpansionState(Children[ChildIndex], bIsItemExpanded, bRecursive)
```

<a id="sym-164950"></a>

## SColorGradingDetailView::OnSetExpansionRecursive

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 293 · function

```
void SColorGradingDetailView::OnSetExpansionRecursive(TSharedRef<FColorGradingDetailTreeItem> InTreeNode,bool bIsItemExpanded)
```

AST · строки 293–297

```
295 Вызывает SetNodeExpansionState(InTreeNode, bIsItemExpanded, true)
296 Вызывает SaveExpandedItems()
```

<a id="sym-164951"></a>

## SColorGradingDetailView::OnExpansionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 299 · function

```
void SColorGradingDetailView::OnExpansionChanged(TSharedRef<FColorGradingDetailTreeItem> InTreeNode,bool bIsItemExpanded)
```

AST · строки 299–303

```
301 Вызывает SetNodeExpansionState(InTreeNode, bIsItemExpanded, false)
302 Вызывает SaveExpandedItems()
```

<a id="sym-164952"></a>

## SColorGradingDetailView::OnRowReleased

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 305 · function

```
void SColorGradingDetailView::OnRowReleased(const TSharedRef<ITableRow> & TableRow)
```

AST · строки 305–320

```
308 Объявляет — TSharedPtr<SWidget> CurrentWidget = FSlateApplication::Get().GetKeyboardFocusedWidget();
309 Цикл с условием — while (CurrentWidget.IsValid())
311   Если (CurrentWidget == TableRow->AsWidget())
314     Вызывает FSlateApplication::Get().ClearKeyboardFocus()
315     Завершает вызов без значения
318   Записывает в CurrentWidget значение CurrentWidget->GetParentWidget()
```

<a id="sym-164953"></a>

## SColorGradingDetailView::GetScrollBarVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/DetailView/SColorGradingDetailView.cpp, строка 322 · function

```
EVisibility SColorGradingDetailView::GetScrollBarVisibility() const
```

AST · строки 322–326

```
324 Объявляет — const bool bShowScrollBar = RootTreeNodes.Num() > 0;
325 Возвращает bShowScrollBar ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-164954"></a>

## SColorGradingColorWheel::SColorGradingColorWheel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 18 · function

```
SColorGradingColorWheel::SColorGradingColorWheel()
```

AST · строки 18–26

```
20 Если (GEditor)
22   Вызывает GEditor->RegisterForUndo(this)
25 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SColorGradingColorWheel::OnPropertyValueChanged)
```

<a id="sym-164955"></a>

## SColorGradingColorWheel::~SColorGradingColorWheel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 28 · function

```
SColorGradingColorWheel::~SColorGradingColorWheel()
```

AST · строки 28–36

```
30 Если (GEditor)
32   Вызывает GEditor->UnregisterForUndo(this)
35 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-164956"></a>

## SColorGradingColorWheel::Construct

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 38 · function

```
void SColorGradingColorWheel::Construct(const FArguments & InArgs)
```

AST · строки 38–124

```
40 Записывает в ColorDisplayMode значение InArgs._ColorDisplayMode
42 Записывает в ColorPickerBox значение SNew(SBox)
44 Записывает в ColorSlidersBox значение SNew(SBox) .HAlign(HAlign_Fill) .MaxDesiredWidth(400.f) .MinDesiredWidth(400.f)
49 Записывает в HeaderBox значение SNew(SBox)
51 Операция — ChildSlot [ SNew(SBox) .Padding(ColumnPadding.X, ColumnPadding.Y) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ HeaderBox.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0) .HAlign(HAlign_Fill) [ SNew(SOverlay) // Standard/"short" layout + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) .Visibility(this, &SColorGradingColorWheel::GetShortLayoutVisibility) + SVerticalBox::Slot() .FillHeight(1.f) [ ColorPickerBox.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Visibility(this, &SColorGradingColorWheel::GetSlidersVisibility) [ ColorSlidersBox.ToSharedRef() ] ] ] // Tall layout + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) .Visibility(this, &SColorGradingColorWheel::GetTallLayoutVisibility) + SVerticalBox::Slot() .AutoHeight() [ ColorPickerBox.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ ColorSlidersBox.ToSharedRef() ] ] ] ] ]
120 Если (InArgs._HeaderContent.IsValid())
122   Вызывает HeaderBox->SetContent(InArgs._HeaderContent.ToSharedRef())
```

<a id="sym-164957"></a>

## SColorGradingColorWheel::SetColorPropertyHandle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 126 · function

```
void SColorGradingColorWheel::SetColorPropertyHandle(TSharedPtr<IPropertyHandle> InColorPropertyHandle)
```

AST · строки 126–155

```
128 Вызывает ColorGradingPicker.Reset()
129 Вызывает ColorPropertyMetadata.Reset()
130 Вызывает ComponentSliderDynamicMinValue.Reset()
131 Вызывает ComponentSliderDynamicMaxValue.Reset()
133 Записывает в ColorPropertyHandle значение FTrackedVector4PropertyHandle(InColorPropertyHandle)
135 Если (ColorPropertyHandle.IsValidHandle())
137   Записывает в ColorPropertyMetadata значение GetColorPropertyMetadata()
138   Записывает в ComponentSliderDynamicMinValue значение ColorPropertyMetadata->MinValue
139   Записывает в ComponentSliderDynamicMaxValue значение ColorPropertyMetadata->MaxValue
142 Вызывает RecalculateHSVColor()
146 Если (ColorPickerBox.IsValid())
148   Вызывает ColorPickerBox->SetContent(CreateColorGradingPicker())
151 Если (ColorSlidersBox.IsValid())
153   Вызывает ColorSlidersBox->SetContent(CreateColorComponentSliders())
```

<a id="sym-164958"></a>

## SColorGradingColorWheel::SetHeaderContent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 157 · function

```
void SColorGradingColorWheel::SetHeaderContent(const TSharedRef<SWidget> & HeaderContent)
```

AST · строки 157–163

```
159 Если (HeaderBox.IsValid())
161   Вызывает HeaderBox->SetContent(HeaderContent)
```

<a id="sym-164959"></a>

## SColorGradingColorWheel::PostUndo

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 165 · function

```
void SColorGradingColorWheel::PostUndo(bool bSuccess)
```

Передаёт управление RecalculateHSVColor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает RecalculateHSVColor()
```

<a id="sym-164960"></a>

## SColorGradingColorWheel::PostRedo

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 170 · function

```
void SColorGradingColorWheel::PostRedo(bool bSuccess)
```

Передаёт управление RecalculateHSVColor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает RecalculateHSVColor()
```

<a id="sym-164961"></a>

## SColorGradingColorWheel::OnPropertyValueChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 175 · function

```
void SColorGradingColorWheel::OnPropertyValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 175–198

```
177 Если (ColorPropertyHandle.IsSettingValue())
180   Завершает вызов без значения
183 Если (TSharedPtr<const IPropertyHandle> PinnedPropertyHandle = ColorPropertyHandle.GetHandle())
185   Объявляет — uint32 NumChildren;
186   Если (PinnedPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Result::Success)
188     Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
190       Если (PinnedPropertyHandle->GetChildHandle(ChildIndex)->GetProperty() == PropertyChangedEvent.Property)
192         Вызывает RecalculateHSVColor()
193         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-164962"></a>

## SColorGradingColorWheel::SColorGradingColorWheel::CreateColorGradingPicker

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 200 · function

```
TSharedRef<SWidget> SColorGradingColorWheel::SColorGradingColorWheel::CreateColorGradingPicker()
```

Границы Ctags · строки 200–227

```
202 Если (ColorPropertyHandle.IsValidHandle())
204   Возвращает SNew(UE::ColorGrading::SColorGradingPicker) .DesiredWheelSize(this, &SColorGradingColorWheel::GetMaxWheelWidth) .ValueMin(GetMetadataMinValue()) .ValueMax(GetMetadataMaxValue()) .SliderValueMin(GetMetadataSliderMinValue()) .SliderValueMax(GetMetadataSliderMaxValue()) .MainDelta(GetMetadataDelta()) .SupportDynamicSliderMinValue(GetMetadataSupportDynamicSliderMinValue()) .SupportDynamicSliderMaxValue(GetMetadataSupportDynamicSliderMaxValue()) .MainShiftMultiplier(GetMetadataShiftMultiplier()) .MainCtrlMultiplier(GetMetadataCtrlMultiplier()) .ColorGradingModes(ColorPropertyMetadata->ColorGradingMode) .OnColorCommitted(this, &SColorGradingColorWheel::CommitColor) .OnQueryCurrentColor(this, &SColorGradingColorWheel::GetColor) .AllowSpin(ColorPropertyHandle.GetHandle()->GetNumOuterObjects() == 1) // TODO: May want to find a way to support multiple objects .OnBeginSliderMovement(this, &SColorGradingColorWheel::BeginUsingColorPickerSlider) .OnEndSliderMovement(this, &SColorGradingColorWheel::EndUsingColorPickerSlider) .OnBeginMouseCapture(this, &SColorGradingColorWheel::BeginUsingColorPickerSlider) .OnEndMouseCapture(this, &SColorGradingColorWheel::EndUsingColorPickerSlider) .IsEnabled(this, &SColorGradingColorWheel::IsPropertyEnabled)
226 Возвращает SNullWidget::NullWidget
```

<a id="sym-164963"></a>

## SColorGradingColorWheel::CreateColorComponentSliders

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 229 · function

```
TSharedRef<SWidget> SColorGradingColorWheel::CreateColorComponentSliders()
```

AST · строки 229–277

```
231 Если (ColorPropertyHandle.IsValidHandle())
233   Объявляет — TSharedRef<SVerticalBox> ColorSlidersVerticalBox = SNew(SVerticalBox);
235   Объявляет — uint32 NumComponents = 4;
236   Цикл — for (uint32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
238     Объявляет — TAttribute<UE::ColorGrading::EColorGradingComponent> ComponentGetter = TAttribute<UE::ColorGrading::EColorGradingComponent>::Create( TAttribute<UE::ColorGrading::EColorGradingComponent>::FGetter::CreateSP(this, &SColorGradingColorWheel::GetComponent, ComponentIndex) );
242     Операция — ColorSlidersVerticalBox->AddSlot() .Padding(FMargin(0.0f, 4.0f, 0.0f, 0.0f)) .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(UE::ColorGrading::SColorGradingComponentViewer) .Component(ComponentGetter) .ColorGradingMode(ColorPropertyMetadata->ColorGradingMode) .Value(this, &SColorGradingColorWheel::GetComponentValue, ComponentIndex) .OnValueChanged(this, &SColorGradingColorWheel::SetComponentValue, ComponentIndex) .OnBeginSliderMovement(this, &SColorGradingColorWheel::BeginUsingComponentSlider, ComponentIndex) .OnEndSliderMovement(this, &SColorGradingColorWheel::EndUsingComponentSlider, ComponentIndex) .OnQueryCurrentColor(this, &SColorGradingColorWheel::GetColor) .ShiftMultiplier(ColorPropertyMetadata->ShiftMultiplier) .CtrlMultiplier(ColorPropertyMetadata->CtrlMultiplier) .SupportDynamicSliderMinValue(this, &SColorGradingColorWheel::ComponentSupportsDynamicSliderValue, ColorPropertyMetadata->bSupportDynamicSliderMinValue, ComponentIndex) .SupportDynamicSliderMaxValue(this, &SColorGradingColorWheel::ComponentSupportsDynamicSliderValue, ColorPropertyMetadata->bSupportDynamicSliderMaxValue, ComponentIndex) .OnDynamicSliderMinValueChanged(this, &SColorGradingColorWheel::UpdateComponentDynamicSliderMinValue) .OnDynamicSliderMaxValueChanged(this, &SColorGradingColorWheel::UpdateComponentDynamicSliderMaxValue) .MinValue(ColorPropertyMetadata->MinValue) .MaxValue(this, &SColorGradingColorWheel::GetComponentMaxValue, ColorPropertyMetadata->MaxValue, ComponentIndex) .MinSliderValue(this, &SColorGradingColorWheel::GetComponentMinSliderValue, ColorPropertyMetadata->SliderMinValue, ComponentIndex) .MaxSliderValue(this, &SColorGradingColorWheel::GetComponentMaxSliderValue, ColorPropertyMetadata->SliderMaxValue, ComponentIndex) .SliderExponent(ColorPropertyMetadata->SliderExponent) .SliderExponentNeutralValue(ColorPropertyMetadata->SliderMinValue.GetValue() + (ColorPropertyMetadata->SliderMaxValue.GetValue() - ColorPropertyMetadata->SliderMinValue.GetValue()) / 2.0f) .Delta(this, &SColorGradingColorWheel::GetComponentSliderDeltaValue, ColorPropertyMetadata->Delta, ComponentIndex) .IsEnabled(this, &SColorGradingColorWheel::IsPropertyEnabled) ]
273   Возвращает ColorSlidersVerticalBox
276 Возвращает SNullWidget::NullWidget
```

<a id="sym-164964"></a>

## SColorGradingColorWheel::GetColorPropertyMetadata

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 279 · function

```
SColorGradingColorWheel::FColorPropertyMetadata SColorGradingColorWheel::GetColorPropertyMetadata() const
```

AST · строки 279–386

```
281 Объявляет — FColorPropertyMetadata PropertyMetadata;
283 Если (ColorPropertyHandle.IsValidHandle())
285   Объявляет — FProperty* Property = ColorPropertyHandle.GetHandle()->GetProperty();
286   Объявляет — const FString ColorGradingModeString = Property->GetMetaData(TEXT("ColorGradingMode")).ToLower();
288   Если (!ColorGradingModeString.IsEmpty())
290     Если (ColorGradingModeString.Compare(TEXT("saturation")) == 0)
292       Записывает в PropertyMetadata.ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Saturation
294     Иначе
294       Если (ColorGradingModeString.Compare(TEXT("contrast")) == 0)
296         Записывает в PropertyMetadata.ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Contrast
298       Иначе
298         Если (ColorGradingModeString.Compare(TEXT("gamma")) == 0)
300           Записывает в PropertyMetadata.ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Gamma
302         Иначе
302           Если (ColorGradingModeString.Compare(TEXT("gain")) == 0)
304             Записывает в PropertyMetadata.ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Gain
306           Иначе
306             Если (ColorGradingModeString.Compare(TEXT("offset")) == 0)
308               Записывает в PropertyMetadata.ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Offset
312   Объявляет — const FString& MetaUIMinString = Property->GetMetaData(TEXT("UIMin"));
313   Объявляет — const FString& MetaUIMaxString = Property->GetMetaData(TEXT("UIMax"));
314   Объявляет — const FString& SliderExponentString = Property->GetMetaData(TEXT("SliderExponent"));
315   Объявляет — const FString& DeltaString = Property->GetMetaData(TEXT("Delta"));
316   Объявляет — const FString& LinearDeltaSensitivityString = Property->GetMetaData(TEXT("LinearDeltaSensitivity"));
317   Объявляет — const FString& ShiftMultiplierString = Property->GetMetaData(TEXT("ShiftMultiplier"));
318   Объявляет — const FString& CtrlMultiplierString = Property->GetMetaData(TEXT("CtrlMultiplier"));
319   Объявляет — const FString& SupportDynamicSliderMaxValueString = Property->GetMetaData(TEXT("SupportDynamicSliderMaxValue"));
320   Объявляет — const FString& SupportDynamicSliderMinValueString = Property->GetMetaData(TEXT("SupportDynamicSliderMinValue"));
321   Объявляет — const FString& ClampMinString = Property->GetMetaData(TEXT("ClampMin"));
322   Объявляет — const FString& ClampMaxString = Property->GetMetaData(TEXT("ClampMax"));
324   Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
325   Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
327   Объявляет — float ClampMin = TNumericLimits<float>::Lowest();
328   Объявляет — float ClampMax = TNumericLimits<float>::Max();
330   Если (!ClampMinString.IsEmpty())
332     Вызывает TTypeFromString<float>::FromString(ClampMin, *ClampMinString)
335   Если (!ClampMaxString.IsEmpty())
337     Вызывает TTypeFromString<float>::FromString(ClampMax, *ClampMaxString)
340   Объявляет — float UIMin = TNumericLimits<float>::Lowest();
341   Объявляет — float UIMax = TNumericLimits<float>::Max();
342   Вызывает TTypeFromString<float>::FromString(UIMin, *UIMinString)
343   Вызывает TTypeFromString<float>::FromString(UIMax, *UIMaxString)
345   Объявляет — const float ActualUIMin = FMath::Max(UIMin, ClampMin);
346   Объявляет — const float ActualUIMax = FMath::Min(UIMax, ClampMax);
348   Записывает в PropertyMetadata.MinValue значение ClampMinString.Len() ? ClampMin : TOptional<float>()
349   Записывает в PropertyMetadata.MaxValue значение ClampMaxString.Len() ? ClampMax : TOptional<float>()
350   Записывает в PropertyMetadata.SliderMinValue значение (UIMinString.Len()) ? ActualUIMin : TOptional<float>()
351   Записывает в PropertyMetadata.SliderMaxValue значение (UIMaxString.Len()) ? ActualUIMax : TOptional<float>()
353   Если (SliderExponentString.Len())
355     Вызывает TTypeFromString<float>::FromString(PropertyMetadata.SliderExponent, *SliderExponentString)
358   Если (DeltaString.Len())
360     Вызывает TTypeFromString<float>::FromString(PropertyMetadata.Delta, *DeltaString)
363   Если (LinearDeltaSensitivityString.Len())
365     Вызывает TTypeFromString<int32>::FromString(PropertyMetadata.LinearDeltaSensitivity, *LinearDeltaSensitivityString)
366     Записывает в PropertyMetadata.Delta значение (PropertyMetadata.Delta == 0.0f) ? 1.0f : PropertyMetadata.Delta
369   Записывает в PropertyMetadata.ShiftMultiplier значение 10.f
370   Если (ShiftMultiplierString.Len())
372     Вызывает TTypeFromString<float>::FromString(PropertyMetadata.ShiftMultiplier, *ShiftMultiplierString)
375   Записывает в PropertyMetadata.CtrlMultiplier значение 0.1f
376   Если (CtrlMultiplierString.Len())
378     Вызывает TTypeFromString<float>::FromString(PropertyMetadata.CtrlMultiplier, *CtrlMultiplierString)
381   Записывает в PropertyMetadata.bSupportDynamicSliderMaxValue значение SupportDynamicSliderMaxValueString.Len() > 0 && SupportDynamicSliderMaxValueString.ToBool()
382   Записывает в PropertyMetadata.bSupportDynamicSliderMinValue значение SupportDynamicSliderMinValueString.Len() > 0 && SupportDynamicSliderMinValueString.ToBool()
385 Возвращает PropertyMetadata
```

<a id="sym-164965"></a>

## SColorGradingColorWheel::IsPropertyEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 388 · function

```
bool SColorGradingColorWheel::IsPropertyEnabled() const
```

AST · строки 388–396

```
390 Если (ColorPropertyHandle.IsValidHandle())
392   Возвращает ColorPropertyHandle.GetHandle()->IsEditable()
395 Возвращает false
```

<a id="sym-164966"></a>

## SColorGradingColorWheel::GetSlidersVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 398 · function

```
EVisibility SColorGradingColorWheel::GetSlidersVisibility() const
```

AST · строки 398–403

```
400 Возвращает GetTickSpaceGeometry().GetLocalSize().Y >= 294 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-164967"></a>

## SColorGradingColorWheel::GetShortLayoutVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 405 · function

```
EVisibility SColorGradingColorWheel::GetShortLayoutVisibility() const
```

AST · строки 405–410

```
407 Возвращает ShouldUseTallLayout() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-164968"></a>

## SColorGradingColorWheel::GetTallLayoutVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 412 · function

```
EVisibility SColorGradingColorWheel::GetTallLayoutVisibility() const
```

AST · строки 412–417

```
414 Возвращает ShouldUseTallLayout() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-164969"></a>

## SColorGradingColorWheel::GetMaxWheelWidth

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 419 · function

```
int32 SColorGradingColorWheel::GetMaxWheelWidth() const
```

AST · строки 419–423

```
421 Объявляет — const float InnerWidth = GetTickSpaceGeometry().GetLocalSize().X - ColumnPadding.X * 2;
422 Возвращает FMath::FloorToInt32(FMath::Max(InnerWidth, 0.f))
```

<a id="sym-164970"></a>

## SColorGradingColorWheel::ShouldUseTallLayout

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 425 · function

```
bool SColorGradingColorWheel::ShouldUseTallLayout() const
```

AST · строки 425–430

```
428 Объявляет — const float RemainingSpaceThrehold = 450;
429 Возвращает GetTickSpaceGeometry().GetLocalSize().Y >= (RemainingSpaceThrehold + GetMaxWheelWidth())
```

<a id="sym-164971"></a>

## SColorGradingColorWheel::GetColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 432 · function

```
bool SColorGradingColorWheel::GetColor(FVector4 & OutCurrentColor)
```

AST · строки 432–435

```
434 Возвращает ColorPropertyHandle.GetValue(OutCurrentColor) == FPropertyAccess::Success
```

<a id="sym-164972"></a>

## SColorGradingColorWheel::CommitColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 437 · function

```
void SColorGradingColorWheel::CommitColor(FVector4 & NewValue,bool bShouldCommitValueChanges)
```

AST · строки 437–458

```
439 Объявляет — FScopedTransaction Transaction(LOCTEXT("ColorWheel_TransactionName", "Color Grading Main Value"), bShouldCommitValueChanges);
441 Если (ColorPropertyHandle.IsValidHandle())
446   Вызывает ColorPropertyHandle.SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable)
449   Если (bShouldCommitValueChanges || !bIsUsingColorPickerSlider)
451     Вызывает ColorPropertyHandle.SetValue(NewValue, EPropertyValueSetFlags::DefaultFlags)
454   Вызывает TransactColorValue()
457 Записывает в CurrentHSVColor значение FLinearColor(NewValue.X, NewValue.Y, NewValue.Z).LinearRGBToHSV()
```

<a id="sym-164973"></a>

## SColorGradingColorWheel::TransactColorValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 460 · function

```
void SColorGradingColorWheel::TransactColorValue()
```

AST · строки 460–482

```
462 Если (ColorPropertyHandle.IsValidHandle())
464   Объявляет — TArray<UObject*> OuterObjects;
465   Вызывает ColorPropertyHandle.GetHandle()->GetOuterObjects(OuterObjects)
466   Перебор — for (UObject* Object : OuterObjects)
468     Если (!Object)
470       Переходит к следующей итерации — continue;
473     Если (!Object->HasAnyFlags(RF_Transactional))
475       Вызывает Object->SetFlags(RF_Transactional)
478     Вызывает SaveToTransactionBuffer(Object, false)
479     Вызывает SnapshotTransactionBuffer(Object)
```

<a id="sym-164974"></a>

## SColorGradingColorWheel::RecalculateHSVColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 484 · function

```
void SColorGradingColorWheel::RecalculateHSVColor()
```

AST · строки 484–494

```
486 Если (ColorPropertyHandle.IsValidHandle())
488   Объявляет — FVector4 VectorValue;
489   Если (ColorPropertyHandle.GetValue(VectorValue) == FPropertyAccess::Success)
491     Записывает в CurrentHSVColor значение FLinearColor(VectorValue).LinearRGBToHSV()
```

<a id="sym-164975"></a>

## SColorGradingColorWheel::BeginUsingColorPickerSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 496 · function

```
void SColorGradingColorWheel::BeginUsingColorPickerSlider()
```

AST · строки 496–504

```
498 Записывает в bIsUsingColorPickerSlider значение true
500 Если (GEditor)
502   Вызывает GEditor->BeginTransaction(LOCTEXT("ColorWheel_TransactionName", "Color Grading Main Value"))
```

<a id="sym-164976"></a>

## SColorGradingColorWheel::EndUsingColorPickerSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 506 · function

```
void SColorGradingColorWheel::EndUsingColorPickerSlider()
```

AST · строки 506–514

```
508 Записывает в bIsUsingColorPickerSlider значение false
510 Если (GEditor)
512   Вызывает GEditor->EndTransaction()
```

<a id="sym-164977"></a>

## SColorGradingColorWheel::BeginUsingComponentSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 516 · function

```
void SColorGradingColorWheel::BeginUsingComponentSlider(uint32 ComponentIndex)
```

AST · строки 516–524

```
518 Записывает в bIsUsingComponentSlider значение true
520 Если (GEditor)
522   Вызывает GEditor->BeginTransaction(LOCTEXT("ColorWheel_TransactionName", "Color Grading Main Value"))
```

<a id="sym-164978"></a>

## SColorGradingColorWheel::EndUsingComponentSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 526 · function

```
void SColorGradingColorWheel::EndUsingComponentSlider(float NewValue,uint32 ComponentIndex)
```

AST · строки 526–535

```
528 Записывает в bIsUsingComponentSlider значение false
529 Вызывает SetComponentValue(NewValue, ComponentIndex)
531 Если (GEditor)
533   Вызывает GEditor->EndTransaction()
```

<a id="sym-164979"></a>

## SColorGradingColorWheel::GetComponent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 537 · function

```
UE::ColorGrading::EColorGradingComponent SColorGradingColorWheel::GetComponent(uint32 ComponentIndex) const
```

AST · строки 537–540

```
539 Возвращает UE::ColorGrading::GetColorGradingComponent(ColorDisplayMode.Get(), ComponentIndex)
```

<a id="sym-164980"></a>

## SColorGradingColorWheel::GetComponentValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 543 · function

```
TOptional<float> SColorGradingColorWheel::GetComponentValue(uint32 ComponentIndex) const
```

AST · строки 543–566

```
545 Если (ColorPropertyHandle.IsValidHandle())
547   Объявляет — FVector4 ColorValue;
548   Если (ColorPropertyHandle.GetValue(ColorValue) == FPropertyAccess::Success)
550     Объявляет — float Value = 0.0f;
552     Если (ColorDisplayMode.Get(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) == UE::ColorGrading::EColorGradingColorDisplayMode::RGB)
554       Записывает в Value значение ColorValue[ComponentIndex]
556     Иначе
558       Записывает в Value значение CurrentHSVColor.Component(ComponentIndex)
561     Возвращает Value
565 Возвращает TOptional<float>()
```

<a id="sym-164981"></a>

## SColorGradingColorWheel::SetComponentValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 568 · function

```
void SColorGradingColorWheel::SetComponentValue(float NewValue,uint32 ComponentIndex)
```

AST · строки 568–596

```
570 Если (ColorPropertyHandle.IsValidHandle())
572   Объявляет — FVector4 CurrentColorValue;
573   Если (ColorPropertyHandle.GetValue(CurrentColorValue) == FPropertyAccess::Success)
575     Объявляет — FVector4 NewColorValue = CurrentColorValue;
577     Если (ColorDisplayMode.Get(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) == UE::ColorGrading::EColorGradingColorDisplayMode::RGB)
579       Записывает в NewColorValue[ComponentIndex] значение NewValue
581       Если (ComponentIndex < 3)
583         Записывает в CurrentHSVColor значение FLinearColor(NewColorValue.X, NewColorValue.Y, NewColorValue.Z).LinearRGBToHSV()
586     Иначе
588       Записывает в CurrentHSVColor.Component(ComponentIndex) значение NewValue
589       Записывает в NewColorValue значение (FVector4)CurrentHSVColor.HSVToLinearRGB()
592     Вызывает ColorPropertyHandle.SetValue(NewColorValue, bIsUsingComponentSlider ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::DefaultFlags)
593     Вызывает TransactColorValue()
```

<a id="sym-164982"></a>

## SColorGradingColorWheel::ComponentSupportsDynamicSliderValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 598 · function

```
bool SColorGradingColorWheel::ComponentSupportsDynamicSliderValue(bool bDefaultValue,uint32 ComponentIndex) const
```

AST · строки 598–609

```
600 Если (bDefaultValue)
602   Если (ColorDisplayMode.Get(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) != UE::ColorGrading::EColorGradingColorDisplayMode::RGB)
604     Возвращает ComponentIndex >= 2
608 Возвращает bDefaultValue
```

<a id="sym-164983"></a>

## SColorGradingColorWheel::UpdateComponentDynamicSliderMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 611 · function

```
void SColorGradingColorWheel::UpdateComponentDynamicSliderMinValue(float NewValue,TWeakPtr<SWidget> SourceWidget,bool bIsOriginator,bool bUpdateOnlyIfLower)
```

AST · строки 611–617

```
613 Если (!ComponentSliderDynamicMinValue.IsSet() || (NewValue < ComponentSliderDynamicMinValue.GetValue() && bUpdateOnlyIfLower) || !bUpdateOnlyIfLower)
615   Записывает в ComponentSliderDynamicMinValue значение NewValue
```

<a id="sym-164984"></a>

## SColorGradingColorWheel::UpdateComponentDynamicSliderMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 619 · function

```
void SColorGradingColorWheel::UpdateComponentDynamicSliderMaxValue(float NewValue,TWeakPtr<SWidget> SourceWidget,bool bIsOriginator,bool bUpdateOnlyIfHigher)
```

AST · строки 619–625

```
621 Если (!ComponentSliderDynamicMaxValue.IsSet() || (NewValue > ComponentSliderDynamicMaxValue.GetValue() && bUpdateOnlyIfHigher) || !bUpdateOnlyIfHigher)
623   Записывает в ComponentSliderDynamicMaxValue значение NewValue
```

<a id="sym-164985"></a>

## SColorGradingColorWheel::GetComponentMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 627 · function

```
TOptional<float> SColorGradingColorWheel::GetComponentMaxValue(TOptional<float> DefaultValue,uint32 ComponentIndex) const
```

AST · строки 627–642

```
629 Если (ColorDisplayMode.Get(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) != UE::ColorGrading::EColorGradingColorDisplayMode::RGB)
631   Если (ComponentIndex == 0)
633     Возвращает 359.0f
635   Иначе
635     Если (ComponentIndex == 1)
637       Возвращает 1.0f
641 Возвращает DefaultValue
```

<a id="sym-164986"></a>

## SColorGradingColorWheel::GetComponentMinSliderValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 644 · function

```
TOptional<float> SColorGradingColorWheel::GetComponentMinSliderValue(TOptional<float> DefaultValue,uint32 ComponentIndex) const
```

AST · строки 644–652

```
646 Если (ColorDisplayMode.Get(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) != UE::ColorGrading::EColorGradingColorDisplayMode::RGB)
648   Возвращает 0.0f
651 Возвращает ComponentSliderDynamicMinValue.IsSet() ? ComponentSliderDynamicMinValue.GetValue() : DefaultValue
```

<a id="sym-164987"></a>

## SColorGradingColorWheel::GetComponentMaxSliderValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 654 · function

```
TOptional<float> SColorGradingColorWheel::GetComponentMaxSliderValue(TOptional<float> DefaultValue,uint32 ComponentIndex) const
```

AST · строки 654–669

```
656 Если (ColorDisplayMode.Get(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) != UE::ColorGrading::EColorGradingColorDisplayMode::RGB)
658   Если (ComponentIndex == 0)
660     Возвращает 359.0f
662   Иначе
662     Если (ComponentIndex == 1)
664       Возвращает 1.0f
668 Возвращает ComponentSliderDynamicMaxValue.IsSet() ? ComponentSliderDynamicMaxValue : DefaultValue
```

<a id="sym-164988"></a>

## SColorGradingColorWheel::GetComponentSliderDeltaValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 671 · function

```
float SColorGradingColorWheel::GetComponentSliderDeltaValue(float DefaultValue,uint32 ComponentIndex) const
```

AST · строки 671–679

```
673 Если (ComponentIndex == 0 && ColorDisplayMode.Get(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) != UE::ColorGrading::EColorGradingColorDisplayMode::RGB)
675   Возвращает 1.0f
678 Возвращает DefaultValue
```

<a id="sym-164989"></a>

## SColorGradingColorWheel::GetMetadataMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 681 · function

```
TOptional<float> SColorGradingColorWheel::GetMetadataMinValue() const
```

AST · строки 681–689

```
683 Если (ColorPropertyMetadata.IsSet())
685   Возвращает ColorPropertyMetadata->MinValue
688 Возвращает TOptional<float>()
```

<a id="sym-164990"></a>

## SColorGradingColorWheel::GetMetadataMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 691 · function

```
TOptional<float> SColorGradingColorWheel::GetMetadataMaxValue() const
```

AST · строки 691–699

```
693 Если (ColorPropertyMetadata.IsSet())
695   Возвращает ColorPropertyMetadata->MaxValue
698 Возвращает TOptional<float>()
```

<a id="sym-164991"></a>

## SColorGradingColorWheel::GetMetadataSliderMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 701 · function

```
TOptional<float> SColorGradingColorWheel::GetMetadataSliderMinValue() const
```

AST · строки 701–709

```
703 Если (ColorPropertyMetadata.IsSet())
705   Возвращает ColorPropertyMetadata->SliderMinValue
708 Возвращает TOptional<float>()
```

<a id="sym-164992"></a>

## SColorGradingColorWheel::GetMetadataSliderMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 711 · function

```
TOptional<float> SColorGradingColorWheel::GetMetadataSliderMaxValue() const
```

AST · строки 711–719

```
713 Если (ColorPropertyMetadata.IsSet())
715   Возвращает ColorPropertyMetadata->SliderMaxValue
718 Возвращает TOptional<float>()
```

<a id="sym-164993"></a>

## SColorGradingColorWheel::GetMetadataDelta

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 721 · function

```
float SColorGradingColorWheel::GetMetadataDelta() const
```

AST · строки 721–729

```
723 Если (ColorPropertyMetadata.IsSet())
725   Возвращает ColorPropertyMetadata->Delta
728 Возвращает 0.0f
```

<a id="sym-164994"></a>

## SColorGradingColorWheel::GetMetadataShiftMultiplier

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 731 · function

```
float SColorGradingColorWheel::GetMetadataShiftMultiplier() const
```

AST · строки 731–739

```
733 Если (ColorPropertyMetadata.IsSet())
735   Возвращает ColorPropertyMetadata->ShiftMultiplier
738 Возвращает 10.f
```

<a id="sym-164995"></a>

## SColorGradingColorWheel::GetMetadataCtrlMultiplier

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 741 · function

```
float SColorGradingColorWheel::GetMetadataCtrlMultiplier() const
```

AST · строки 741–749

```
743 Если (ColorPropertyMetadata.IsSet())
745   Возвращает ColorPropertyMetadata->CtrlMultiplier
748 Возвращает 0.1f
```

<a id="sym-164996"></a>

## SColorGradingColorWheel::GetMetadataSupportDynamicSliderMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 751 · function

```
bool SColorGradingColorWheel::GetMetadataSupportDynamicSliderMinValue() const
```

AST · строки 751–759

```
753 Если (ColorPropertyMetadata.IsSet())
755   Возвращает ColorPropertyMetadata->bSupportDynamicSliderMinValue
758 Возвращает false
```

<a id="sym-164997"></a>

## SColorGradingColorWheel::GetMetadataSupportDynamicSliderMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.cpp, строка 761 · function

```
bool SColorGradingColorWheel::GetMetadataSupportDynamicSliderMaxValue() const
```

AST · строки 761–769

```
763 Если (ColorPropertyMetadata.IsSet())
765   Возвращает ColorPropertyMetadata->bSupportDynamicSliderMaxValue
768 Возвращает false
```

<a id="sym-164998"></a>

## SColorGradingColorWheel::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 39 · function

```
SColorGradingColorWheel::SLATE_BEGIN_ARGS(SColorGradingColorWheel)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-164999"></a>

## SColorGradingColorWheel::SLATE_ATTRIBUTE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 41 · prototype

```
SColorGradingColorWheel::SLATE_ATTRIBUTE(UE::ColorGrading::EColorGradingColorDisplayMode,ColorDisplayMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-165000"></a>

## SColorGradingColorWheel::~SColorGradingColorWheel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 46 · prototype

```
SColorGradingColorWheel::~SColorGradingColorWheel()
```

[Разбор связанной реализации](symbols-0165.md#sym-164955)

