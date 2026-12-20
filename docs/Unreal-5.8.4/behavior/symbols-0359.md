# Записи 358001–359000

[По модулям](README.md) · [Предыдущий том](symbols-0358.md) · [Следующий том](symbols-0360.md)

<a id="sym-358001"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590c02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 198 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590c02
```

Лямбда AST · строки 198–266

```
197 Захват лямбды — [this]
199 Вызывает It(TEXT("loads 3 elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtr": [
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr text"         
					        },
					        null
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtr), TestObject.ArrayOfSharedPtr); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfSharedPtr.Num(), 3); TestEqual(TEXT("Array[0].testFloat"), TestObject.ArrayOfSharedPtr[0]->TestFloat, 5.5f); TestEqual(TEXT("Array[1].testText is SharedPtr text"), TestObject.ArrayOfSharedPtr[1]->TestText.ToString(), TEXT("SharedPtr text")); TestNull(TEXT("Array[2]"), TestObject.ArrayOfSharedPtr[2].Get()); } })
232 Вызывает It(TEXT("loads 4 Optional elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtrOptional": [
							null,
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr Optional text"         
					        },
					        null
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtrOptional), TestObject.ArrayOfSharedPtrOptional); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 4 elements"), TestObject.ArrayOfSharedPtrOptional.Num(), 4); TestNull(TEXT("Array[0]"), TestObject.ArrayOfSharedPtrOptional[0].Get()); TestEqual(TEXT("Array[1].testFloat"), TestObject.ArrayOfSharedPtrOptional[1]->GetValue().TestFloat, 5.5f); TestEqual(TEXT("Array[2].testText is SharedPtr Optional text"), TestObject.ArrayOfSharedPtrOptional[2]->GetValue().TestText.ToString(), TEXT("SharedPtr Optional text")); TestNull(TEXT("Array[3]"), TestObject.ArrayOfSharedPtrOptional[3].Get()); } })
```

<a id="sym-358002"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590c02::__anond4d02a590d02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 200 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590c02::__anond4d02a590d02
```

Лямбда AST · строки 200–230

```
199 Захват лямбды — [this]
201 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtr": [
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr text"         
					        },
					        null
					    ]
					})_JSON");
213 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
214 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
216 Если (bDeserialized)
218   Объявляет — Testing::FTestClass TestObject;
219   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtr), TestObject.ArrayOfSharedPtr);
224   Вызывает TestTrue(TEXT("TryGetField"), bGotField)
225   Вызывает TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfSharedPtr.Num(), 3)
226   Вызывает TestEqual(TEXT("Array[0].testFloat"), TestObject.ArrayOfSharedPtr[0]->TestFloat, 5.5f)
227   Вызывает TestEqual(TEXT("Array[1].testText is SharedPtr text"), TestObject.ArrayOfSharedPtr[1]->TestText.ToString(), TEXT("SharedPtr text"))
228   Вызывает TestNull(TEXT("Array[2]"), TestObject.ArrayOfSharedPtr[2].Get())
```

<a id="sym-358003"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590c02::__anond4d02a590e02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 233 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590c02::__anond4d02a590e02
```

Лямбда AST · строки 233–265

```
232 Захват лямбды — [this]
234 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtrOptional": [
							null,
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr Optional text"         
					        },
					        null
					    ]
					})_JSON");
247 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
248 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
250 Если (bDeserialized)
252   Объявляет — Testing::FTestClass TestObject;
253   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtrOptional), TestObject.ArrayOfSharedPtrOptional);
258   Вызывает TestTrue(TEXT("TryGetField"), bGotField)
259   Вызывает TestEqual(TEXT("Array has 4 elements"), TestObject.ArrayOfSharedPtrOptional.Num(), 4)
260   Вызывает TestNull(TEXT("Array[0]"), TestObject.ArrayOfSharedPtrOptional[0].Get())
261   Вызывает TestEqual(TEXT("Array[1].testFloat"), TestObject.ArrayOfSharedPtrOptional[1]->GetValue().TestFloat, 5.5f)
262   Вызывает TestEqual(TEXT("Array[2].testText is SharedPtr Optional text"), TestObject.ArrayOfSharedPtrOptional[2]->GetValue().TestText.ToString(), TEXT("SharedPtr Optional text"))
263   Вызывает TestNull(TEXT("Array[3]"), TestObject.ArrayOfSharedPtrOptional[3].Get())
```

<a id="sym-358004"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 270 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02
```

Лямбда AST · строки 270–350

```
269 Захват лямбды — [this]
271 Вызывает It(TEXT("loads enum"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": "enumValueC"
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant); if(TestTrue(TEXT("TryGetField"), bGotField)) { TestTrue(TEXT("Variant is an enum"), TestObject.Variant.IsType<EWAPITestUEnum>()); TestEqual(TEXT("Enum value is EnumValueC"), TestObject.Variant.Get<EWAPITestUEnum>(), EWAPITestUEnum::EnumValueC); } } })
296 Вызывает It(TEXT("loads struct"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": {
						"testFloat": 16.5,
						"testText": "Variant nested text"
					}
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant); if(TestTrue(TEXT("TryGetField"), bGotField)) { TestTrue(TEXT("Variant is a struct"), TestObject.Variant.IsType<Testing::FTestStruct>()); TestEqual(TEXT("Variant.testFloat is 16.5"), TestObject.Variant.Get<Testing::FTestStruct>().TestFloat, 16.5f); TestEqual(TEXT("Variant.testText is Variant nested text"), TestObject.Variant.Get<Testing::FTestStruct>().TestText.ToString(), TEXT("Variant nested text")); } } })
325 Вызывает It(TEXT("loads boolean"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": false
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant); if(TestTrue(TEXT("TryGetField"), bGotField)) { TestEqual(TEXT("Field is a boolean"), JsonObject->GetField<EJson::Boolean>(TEXT("Variant"))->Type, EJson::Boolean); TestTrue(TEXT("Variant is a boolean"), TestObject.Variant.IsType<bool>()); TestFalse(TEXT("Bool value is false"), TestObject.Variant.Get<bool>()); } } })
```

<a id="sym-358005"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02::__anond4d02a591002

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 272 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02::__anond4d02a591002
```

Лямбда AST · строки 272–294

```
271 Захват лямбды — [this]
273 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": "enumValueC"
				})_JSON");
277 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
278 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
280 Если (bDeserialized)
282   Объявляет — Testing::FTestClass TestObject;
283   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant);
288   Если (TestTrue(TEXT("TryGetField"), bGotField))
290     Вызывает TestTrue(TEXT("Variant is an enum"), TestObject.Variant.IsType<EWAPITestUEnum>())
291     Вызывает TestEqual(TEXT("Enum value is EnumValueC"), TestObject.Variant.Get<EWAPITestUEnum>(), EWAPITestUEnum::EnumValueC)
```

<a id="sym-358006"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02::__anond4d02a591102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 297 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02::__anond4d02a591102
```

Лямбда AST · строки 297–323

```
296 Захват лямбды — [this]
298 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": {
						"testFloat": 16.5,
						"testText": "Variant nested text"
					}
				})_JSON");
305 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
306 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
308 Если (bDeserialized)
310   Объявляет — Testing::FTestClass TestObject;
311   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant);
316   Если (TestTrue(TEXT("TryGetField"), bGotField))
318     Вызывает TestTrue(TEXT("Variant is a struct"), TestObject.Variant.IsType<Testing::FTestStruct>())
319     Вызывает TestEqual(TEXT("Variant.testFloat is 16.5"), TestObject.Variant.Get<Testing::FTestStruct>().TestFloat, 16.5f)
320     Вызывает TestEqual(TEXT("Variant.testText is Variant nested text"), TestObject.Variant.Get<Testing::FTestStruct>().TestText.ToString(), TEXT("Variant nested text"))
```

<a id="sym-358007"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02::__anond4d02a591202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 326 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590f02::__anond4d02a591202
```

Лямбда AST · строки 326–349

```
325 Захват лямбды — [this]
327 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": false
				})_JSON");
331 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
332 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
334 Если (bDeserialized)
336   Объявляет — Testing::FTestClass TestObject;
337   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant);
342   Если (TestTrue(TEXT("TryGetField"), bGotField))
344     Вызывает TestEqual(TEXT("Field is a boolean"), JsonObject->GetField<EJson::Boolean>(TEXT("Variant"))->Type, EJson::Boolean)
345     Вызывает TestTrue(TEXT("Variant is a boolean"), TestObject.Variant.IsType<bool>())
346     Вызывает TestFalse(TEXT("Bool value is false"), TestObject.Variant.Get<bool>())
```

<a id="sym-358008"></a>

## FWebAPIDefinitionTargetModule::GetPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 20 · function

```
FString FWebAPIDefinitionTargetModule::GetPath()
```

AST · строки 20–52

```
23 Если (!ResolvedPath.IsEmpty() && FPaths::DirectoryExists(ResolvedPath))
25   Возвращает ResolvedPath
28 Если (!AbsolutePath.IsEmpty() && FPaths::DirectoryExists(AbsolutePath))
31   Записывает в ResolvedPath значение AbsolutePath
32   Возвращает ResolvedPath
35 Объявляет — TArray<FModuleContextInfo> CurrentModules = GameProjectUtils::GetCurrentProjectModules();
36 Вызывает CurrentModules.Append(GameProjectUtils::GetCurrentProjectPluginModules())
37 Вызывает check(!CurrentModules.IsEmpty())
39 Объявляет — const FModuleContextInfo* FoundModule = CurrentModules.FindByPredicate([&](const FModuleContextInfo& InModuleInfo) { return InModuleInfo.ModuleName.Equals(Name, ESearchCase::IgnoreCase); });
44 Если (FoundModule)
46   Записывает в ResolvedPath значение FoundModule->ModuleSourcePath
47   Возвращает ResolvedPath
50 Вызывает UE_LOGF(LogWebAPIEditor, Error, "Module path for \"%ls\" could not be resolved.", *Name)
51 Возвращает TEXT("")
```

<a id="sym-358009"></a>

## FWebAPIDefinitionTargetModule::GetPath::__anon68ba09d10102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 40 · function

```
FWebAPIDefinitionTargetModule::GetPath::__anon68ba09d10102(const FModuleContextInfo& InModuleInfo)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [&]
41 Возвращает InModuleInfo.ModuleName.Equals(Name, ESearchCase::IgnoreCase)
```

<a id="sym-358010"></a>

## UWebAPIDefinition::UWebAPIDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 54 · function

```
UWebAPIDefinition::UWebAPIDefinition()
```

AST · строки 54–64

```
56 Ветка препроцессора — #if WITH_EDITORONLY_DATA
57   Записывает в AssetImportData значение CreateEditorOnlyDefaultSubobject<UAssetImportData>(TEXT("AssetImportData"))
60 Записывает в WebAPISchema значение CreateDefaultSubobject<UWebAPISchema>(TEXT("WebAPISchema"))
61 Записывает в MessageLog значение MakeShared<FWebAPIMessageLog>()
63 Вызывает GeneratorSettings.OnNamespaceChanged().AddUObject(this, &UWebAPIDefinition::OnNamespaceChanged)
```

<a id="sym-358011"></a>

## UWebAPIDefinition::~UWebAPIDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 66 · function

```
UWebAPIDefinition::~UWebAPIDefinition()
```

AST · строки 66–69

```
68 Вызывает GeneratorSettings.OnNamespaceChanged().RemoveAll(this)
```

<a id="sym-358012"></a>

## UWebAPIDefinition::AddOrGetImportedDataCache

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 71 · function

```
UObject * UWebAPIDefinition::AddOrGetImportedDataCache(FName InKey,const TSubclassOf<UObject> & InDataCacheClass)
```

AST · строки 71–82

```
73 Объявляет — TObjectPtr<UObject>* Result = ImportedDataCache.Find(InKey);
74 Если (Result && *Result)
76   Возвращает *Result
79 Объявляет — FScopedTransaction Transaction(LOCTEXT("WebAPIDefinition_AddImportedDataCache", "Add Imported Data Cache"));
80 Вызывает Modify()
81 Возвращает ImportedDataCache.Add(InKey, NewObject<UObject>(this, InDataCacheClass))
```

<a id="sym-358013"></a>

## UWebAPIDefinition::GetCopyrightNotice

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 84 · function

```
FString UWebAPIDefinition::GetCopyrightNotice() const
```

AST · строки 84–87

```
86 Возвращает GeneratorSettings.CopyrightNotice
```

<a id="sym-358014"></a>

## UWebAPIDefinition::GetProviderSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 89 · function

```
const FWebAPIProviderSettings & UWebAPIDefinition::GetProviderSettings() const
```

Границы Ctags · строки 89–92

```
91 Возвращает ProviderSettings
```

<a id="sym-358015"></a>

## UWebAPIDefinition::GetProviderSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 94 · function

```
FWebAPIProviderSettings & UWebAPIDefinition::GetProviderSettings()
```

Границы Ctags · строки 94–97

```
96 Возвращает ProviderSettings
```

<a id="sym-358016"></a>

## UWebAPIDefinition::GetGeneratorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 99 · function

```
const FWebAPICodeGeneratorSettings & UWebAPIDefinition::GetGeneratorSettings() const
```

Границы Ctags · строки 99–102

```
101 Возвращает GeneratorSettings
```

<a id="sym-358017"></a>

## UWebAPIDefinition::GetGeneratorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 104 · function

```
FWebAPICodeGeneratorSettings & UWebAPIDefinition::GetGeneratorSettings()
```

Границы Ctags · строки 104–107

```
106 Возвращает GeneratorSettings
```

<a id="sym-358018"></a>

## UWebAPIDefinition::GetWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 109 · function

```
UWebAPISchema * UWebAPIDefinition::GetWebAPISchema()
```

AST · строки 109–117

```
111 Если (ensure(WebAPISchema))
113   Возвращает WebAPISchema
116 Возвращает nullptr
```

<a id="sym-358019"></a>

## UWebAPIDefinition::GetWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 119 · function

```
const UWebAPISchema * UWebAPIDefinition::GetWebAPISchema() const
```

AST · строки 119–127

```
121 Если (ensure(WebAPISchema))
123   Возвращает WebAPISchema
126 Возвращает nullptr
```

<a id="sym-358020"></a>

## UWebAPIDefinition::GetMessageLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 129 · function

```
const TSharedPtr<FWebAPIMessageLog> & UWebAPIDefinition::GetMessageLog() const
```

Границы Ctags · строки 129–132

```
131 Возвращает MessageLog
```

<a id="sym-358021"></a>

## UWebAPIDefinition::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 134 · function

```
EDataValidationResult UWebAPIDefinition::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 134–139

```
136 Возвращает CombineDataValidationResults( GetWebAPISchema()->IsDataValid(Context), GetWebAPISchema()->TypeRegistry->IsDataValid(Context))
```

<a id="sym-358022"></a>

## UWebAPIDefinition::OnNamespaceChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIDefinition.cpp, строка 141 · function

```
void UWebAPIDefinition::OnNamespaceChanged(const FString & InNewNamespace)
```

AST · строки 141–144

```
143 Вызывает GetWebAPISchema()->SetNamespace(InNewNamespace)
```

<a id="sym-358023"></a>

## FWebAPIEditorCommands::RegisterCommands

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorCommands.cpp, строка 7 · function

```
void FWebAPIEditorCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(Generate, "Generate", "Generate files for the current Web API", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-358024"></a>

## FWebAPIEditorCommands::FWebAPIEditorCommands

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorCommands.h, строка 12 · function

```
FWebAPIEditorCommands::FWebAPIEditorCommands()
```

AST · строки 12–17

```
13 Инициализирует — : TCommands<FWebAPIEditorCommands>(TEXT("WebAPIEditor"), NSLOCTEXT("Contexts", "WebAPIEditor", "WebAPI Definition Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
17 Пустое тело функции.
```

<a id="sym-358025"></a>

## FWebAPIEditorCommands::RegisterCommands

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorCommands.h, строка 23 · prototype

```
void FWebAPIEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0359.md#sym-358023)

Комментарий исходника

```
Registers all associated commands.
```

<a id="sym-358026"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogWebAPIEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-358027"></a>

## FWebAPIEditorModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 27 · function

```
void FWebAPIEditorModule::StartupModule()
```

AST · строки 27–67

```
29 Записывает в MenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
30 Записывает в ToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
32 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
34 Вызывает Actions.Emplace(MakeShared<FWebAPIDefinitionAssetTypeActions>())
35 Вызывает AssetTools.RegisterAssetTypeActions(Actions.Last().ToSharedRef())
37 Записывает в AssetCategory значение AssetTools.RegisterAdvancedAssetCategory(FName(TEXT("WebAPI")), NSLOCTEXT("WebAPI", "WebAPI", "Web API"))
40 Если (UToolMenus::IsToolMenuUIEnabled())
42   Вызывает FWebAPIEditorStyle::Register()
43   Вызывает FWebAPIEditorCommands::Register()
45   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
46   Вызывает PropertyEditorModule.RegisterCustomClassLayout(UWebAPIDefinition::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FWebAPIDefinitionDetailsCustomization::MakeInstance))
48   Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FWebAPIDefinitionTargetModule::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWebAPIDefinitionTargetModuleCustomization::MakeInstance))
53   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( PluginCreatorTabName, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs& SpawnTabArgs) { const TSharedRef<FWebAPIPluginWizardDefinition> PluginWizardDefinition = MakeShared<FWebAPIPluginWizardDefinition>(); return IPluginBrowser::Get().SpawnPluginCreatorTab(SpawnTabArgs, PluginWizardDefinition); })) .SetDisplayName(LOCTEXT("NewPluginTabHeader", "New Plugin")) .SetMenuType(ETabSpawnerMenuType::Hidden)
63   Объявляет — const FVector2D DefaultSize(1000.0f, 750.0f);
64   Вызывает FTabManager::RegisterDefaultTabWindowSize(PluginCreatorTabName, DefaultSize)
```

<a id="sym-358028"></a>

## FWebAPIEditorModule::StartupModule::__anon864f08750102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 56 · function

```
FWebAPIEditorModule::StartupModule::__anon864f08750102(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — []
57 Объявляет — const TSharedRef<FWebAPIPluginWizardDefinition> PluginWizardDefinition = MakeShared<FWebAPIPluginWizardDefinition>();
58 Возвращает IPluginBrowser::Get().SpawnPluginCreatorTab(SpawnTabArgs, PluginWizardDefinition)
```

<a id="sym-358029"></a>

## FWebAPIEditorModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 69 · function

```
void FWebAPIEditorModule::ShutdownModule()
```

AST · строки 69–99

```
71 Вызывает MenuExtensibilityManager.Reset()
72 Вызывает ToolBarExtensibilityManager.Reset()
74 Если (const FAssetToolsModule* ModuleInterface = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools"))
76   Объявляет — IAssetTools& AssetTools = ModuleInterface->Get();
77   Перебор — for (TSharedPtr<IAssetTypeActions>& Action : Actions)
79     Если (Action.IsValid())
81       Вызывает AssetTools.UnregisterAssetTypeActions(Action.ToSharedRef())
87 Если (UToolMenus::IsToolMenuUIEnabled())
89   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner( PluginCreatorTabName )
91   Вызывает FWebAPIEditorCommands::Unregister()
92   Вызывает FWebAPIEditorStyle::Unregister()
95   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
96   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(TEXT("WebAPIDefinition"))
97   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(TEXT("WebAPIDefinitionTargetModule"))
```

<a id="sym-358030"></a>

## FWebAPIEditorModule::GetAssetCategory

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 101 · function

```
EAssetTypeCategories::Type FWebAPIEditorModule::GetAssetCategory() const
```

AST · строки 101–104

```
103 Возвращает AssetCategory
```

<a id="sym-358031"></a>

## FWebAPIEditorModule::AddProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 106 · function

```
bool FWebAPIEditorModule::AddProvider(FName InProviderName,TSharedRef<IWebAPIProviderInterface> InProvider)
```

AST · строки 106–118

```
108 Если (Providers.Contains(InProviderName))
110   Вызывает UE_LOGF(LogWebAPIEditor, Warning, "FWebAPIEditorModule::AddProvider(): Provider \"%ls\" is already registered, skipping.", *InProviderName.ToString())
111   Возвращает false
114 Вызывает Providers.Emplace(InProviderName, InProvider)
115 Вызывает ProvidersChangedDelegate.Broadcast()
117 Возвращает true
```

<a id="sym-358032"></a>

## FWebAPIEditorModule::RemoveProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 120 · function

```
void FWebAPIEditorModule::RemoveProvider(FName InProviderName)
```

AST · строки 120–130

```
122 Если (!Providers.Contains(InProviderName))
124   Вызывает UE_LOGF(LogWebAPIEditor, Warning, "FWebAPIEditorModule::RemoveProvider(): Provider \"%ls\" wasn't found for removal, skipping.", *InProviderName.ToString())
125   Завершает вызов без значения
128 Вызывает Providers.Remove(InProviderName)
129 Вызывает ProvidersChangedDelegate.Broadcast()
```

<a id="sym-358033"></a>

## FWebAPIEditorModule::GetProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 132 · function

```
TSharedPtr<IWebAPIProviderInterface> FWebAPIEditorModule::GetProvider(FName InProviderName)
```

AST · строки 132–141

```
134 Если (const TSharedRef<IWebAPIProviderInterface>* FoundProvider = Providers.Find(InProviderName))
136   Возвращает *FoundProvider
139 Вызывает UE_LOGF(LogWebAPIEditor, Error, "FWebAPIEditorModule::GetProvider(): Provider \"%ls\" wasn't found!", *InProviderName.ToString())
140 Возвращает nullptr
```

<a id="sym-358034"></a>

## FWebAPIEditorModule::GetProviders

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 143 · function

```
bool FWebAPIEditorModule::GetProviders(TArray<TSharedRef<IWebAPIProviderInterface>> & OutProviders)
```

AST · строки 143–147

```
145 Вызывает Providers.GenerateValueArray(OutProviders)
146 Возвращает !OutProviders.IsEmpty()
```

<a id="sym-358035"></a>

## FWebAPIEditorModule::AddCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 149 · function

```
bool FWebAPIEditorModule::AddCodeGenerator(FName InCodeGeneratorName,const TSubclassOf<UObject> & InCodeGenerator)
```

AST · строки 149–170

```
151 Если (CodeGenerators.Contains(InCodeGeneratorName))
153   Вызывает UE_LOGF(LogWebAPIEditor, Warning, "FWebAPIEditorModule::AddCodeGenerator(): CodeGenerator \"%ls\" is already registered, skipping.", *InCodeGeneratorName.ToString())
154   Возвращает false
157 Вызывает check(InCodeGenerator)
158 Вызывает check(InCodeGenerator->ImplementsInterface(UWebAPICodeGeneratorInterface::StaticClass()))
160 Вызывает CodeGenerators.Emplace(InCodeGeneratorName, InCodeGenerator.GetDefaultObject())
163 Объявляет — UWebAPIEditorSettings* ProjectSettings = GetMutableDefault<UWebAPIEditorSettings>();
164 Если (ProjectSettings->CodeGeneratorClass.IsNull())
166   Записывает в ProjectSettings->CodeGeneratorClass значение InCodeGenerator
169 Возвращает true
```

<a id="sym-358036"></a>

## FWebAPIEditorModule::RemoveCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 172 · function

```
void FWebAPIEditorModule::RemoveCodeGenerator(FName InCodeGeneratorName)
```

AST · строки 172–181

```
174 Если (!CodeGenerators.Contains(InCodeGeneratorName))
176   Вызывает UE_LOGF(LogWebAPIEditor, Warning, "FWebAPIEditorModule::RemoveCodeGenerator(): CodeGenerator \"%ls\" wasn't found for removal, skipping.", *InCodeGeneratorName.ToString())
177   Завершает вызов без значения
180 Вызывает CodeGenerators.Remove(InCodeGeneratorName)
```

<a id="sym-358037"></a>

## FWebAPIEditorModule::GetCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 183 · function

```
TScriptInterface<IWebAPICodeGeneratorInterface> FWebAPIEditorModule::GetCodeGenerator(FName InCodeGeneratorName)
```

AST · строки 183–192

```
185 Если (const TScriptInterface<IWebAPICodeGeneratorInterface>* FoundGenerator = CodeGenerators.Find(InCodeGeneratorName))
187   Возвращает *FoundGenerator
190 Вызывает UE_LOGF(LogWebAPIEditor, Error, "FWebAPIEditorModule::GetCodeGenerator(): CodeGenerator \"%ls\" wasn't found!", *InCodeGeneratorName.ToString())
191 Возвращает {}
```

<a id="sym-358038"></a>

## FWebAPIEditorModule::GetCodeGenerators

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 194 · function

```
bool FWebAPIEditorModule::GetCodeGenerators(TArray<TScriptInterface<IWebAPICodeGeneratorInterface>> & OutCodeGenerators)
```

AST · строки 194–198

```
196 Вызывает CodeGenerators.GenerateValueArray(OutCodeGenerators)
197 Возвращает !OutCodeGenerators.IsEmpty()
```

<a id="sym-358039"></a>

## FWebAPIEditorModule::GetStaticTypeRegistry

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.cpp, строка 200 · function

```
UWebAPIStaticTypeRegistry * FWebAPIEditorModule::GetStaticTypeRegistry() const
```

AST · строки 200–203

```
202 Возвращает GEngine ? GEngine->GetEngineSubsystem<UWebAPIStaticTypeRegistry>() : nullptr
```

<a id="sym-358040"></a>

## FWebAPIEditorModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 17 · prototype

```
void FWebAPIEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0359.md#sym-358027)

<a id="sym-358041"></a>

## FWebAPIEditorModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 18 · prototype

```
void FWebAPIEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0359.md#sym-358029)

<a id="sym-358042"></a>

## FWebAPIEditorModule::GetAssetCategory

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 20 · prototype

```
EAssetTypeCategories::Type FWebAPIEditorModule::GetAssetCategory() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358030)

<a id="sym-358043"></a>

## FWebAPIEditorModule::GetMenuExtensibilityManager

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 23 · function

```
TSharedPtr<FExtensibilityManager> FWebAPIEditorModule::GetMenuExtensibilityManager()
```

AST · строки 23–23

```
23 Возвращает MenuExtensibilityManager
```

<a id="sym-358044"></a>

## FWebAPIEditorModule::GetToolBarExtensibilityManager

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 27 · function

```
TSharedPtr<FExtensibilityManager> FWebAPIEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 27–27

```
27 Возвращает ToolBarExtensibilityManager
```

<a id="sym-358045"></a>

## FWebAPIEditorModule::AddProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 31 · prototype

```
bool FWebAPIEditorModule::AddProvider(FName InProviderName,TSharedRef<IWebAPIProviderInterface> InProvider)
```

[Разбор связанной реализации](symbols-0359.md#sym-358031)

Комментарий исходника

```
Adds and registers a WebAPI provider.
```

<a id="sym-358046"></a>

## FWebAPIEditorModule::RemoveProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 34 · prototype

```
void FWebAPIEditorModule::RemoveProvider(FName InProviderName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358032)

Комментарий исходника

```
Removes a WebAPI provider.
```

<a id="sym-358047"></a>

## FWebAPIEditorModule::GetProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 37 · prototype

```
TSharedPtr<IWebAPIProviderInterface> FWebAPIEditorModule::GetProvider(FName InProviderName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358033)

Комментарий исходника

```
Retrieve a registered provider by its name.
```

<a id="sym-358048"></a>

## FWebAPIEditorModule::GetProviders

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 40 · prototype

```
bool FWebAPIEditorModule::GetProviders(TArray<TSharedRef<IWebAPIProviderInterface>> & OutProviders)
```

[Разбор связанной реализации](symbols-0359.md#sym-358034)

Комментарий исходника

```
Retrieve all registered providers.
```

<a id="sym-358049"></a>

## FWebAPIEditorModule::OnProvidersChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 43 · function

```
FOnWebAPIProvidersChanged & FWebAPIEditorModule::OnProvidersChanged()
```

Границы Ctags · строки 43–43

```
43 Возвращает ProvidersChangedDelegate
```

<a id="sym-358050"></a>

## FWebAPIEditorModule::AddCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 46 · prototype

```
bool FWebAPIEditorModule::AddCodeGenerator(FName InCodeGeneratorName,const TSubclassOf<UObject> & InCodeGenerator)
```

[Разбор связанной реализации](symbols-0359.md#sym-358035)

Комментарий исходника

```
Adds and registers a WebAPI code generator.
```

<a id="sym-358051"></a>

## FWebAPIEditorModule::RemoveCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 49 · prototype

```
void FWebAPIEditorModule::RemoveCodeGenerator(FName InCodeGeneratorName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358036)

Комментарий исходника

```
Removes a WebAPI code generator.
```

<a id="sym-358052"></a>

## FWebAPIEditorModule::GetCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 52 · prototype

```
TScriptInterface<IWebAPICodeGeneratorInterface> FWebAPIEditorModule::GetCodeGenerator(FName InCodeGeneratorName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358037)

Комментарий исходника

```
Retrieve a registered code generator by its name.
```

<a id="sym-358053"></a>

## FWebAPIEditorModule::GetCodeGenerators

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 55 · prototype

```
bool FWebAPIEditorModule::GetCodeGenerators(TArray<TScriptInterface<IWebAPICodeGeneratorInterface>> & OutCodeGenerators)
```

[Разбор связанной реализации](symbols-0359.md#sym-358038)

Комментарий исходника

```
Retrieve all registered code generators.
```

<a id="sym-358054"></a>

## FWebAPIEditorModule::GetStaticTypeRegistry

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 58 · prototype

```
UWebAPIStaticTypeRegistry * FWebAPIEditorModule::GetStaticTypeRegistry() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358039)

Комментарий исходника

```
Returns the static type registry to retrieve metadata for built-in types.
```

<a id="sym-358055"></a>

## FWebAPIEditorModule::OnRegisterLayoutExtensions

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorModule.h, строка 60 · function

```
FOnRegisterLayoutExtensions & FWebAPIEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 60–60

```
60 Возвращает RegisterLayoutExtensions
```

<a id="sym-358056"></a>

## UWebAPIEditorSettings::GetGeneratorClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSettings.cpp, строка 7 · function

```
TScriptInterface<IWebAPICodeGeneratorInterface> UWebAPIEditorSettings::GetGeneratorClass() const
```

AST · строки 7–16

```
9 Если (!CodeGeneratorClass.IsNull())
11   Объявляет — const TScriptInterface<IWebAPICodeGeneratorInterface> CodeGeneratorInstance = CodeGeneratorClass->GetDefaultObject();
12   Возвращает CodeGeneratorInstance
15 Возвращает nullptr
```

<a id="sym-358057"></a>

## FWebAPIEditorStyle::Register

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.cpp, строка 37 · function

```
void FWebAPIEditorStyle::Register()
```

AST · строки 37–46

```
39 Записывает в UE::WebAPI::Private::StyleInstance значение MakeUnique<FSlateStyleSet>(UE::WebAPI::Private::NAME_StyleName)
40 Вызывает UE::WebAPI::Private::StyleInstance->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
41 Вызывает UE::WebAPI::Private::StyleInstance->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("WebAPI"))->GetContentDir() / TEXT("Editor/Slate"))
43 Вызывает UE::WebAPI::Private::StyleInstance->Set("WebAPI.TreeView.LabelBackground", new CORE_BOX_BRUSH("Common/GroupBorderLight", 6.f/18.f, FStyleColors::Dropdown))
45 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*UE::WebAPI::Private::StyleInstance.Get())
```

<a id="sym-358058"></a>

## FWebAPIEditorStyle::Unregister

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.cpp, строка 48 · function

```
void FWebAPIEditorStyle::Unregister()
```

AST · строки 48–52

```
50 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*UE::WebAPI::Private::StyleInstance.Get())
51 Вызывает UE::WebAPI::Private::StyleInstance.Reset()
```

<a id="sym-358059"></a>

## FWebAPIEditorStyle::GetStyleSetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.cpp, строка 54 · function

```
FName FWebAPIEditorStyle::GetStyleSetName()
```

AST · строки 54–57

```
56 Возвращает UE::WebAPI::Private::NAME_StyleName
```

<a id="sym-358060"></a>

## FWebAPIEditorStyle::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.cpp, строка 59 · function

```
const ISlateStyle & FWebAPIEditorStyle::Get()
```

Границы Ctags · строки 59–63

```
61 Вызывает check(UE::WebAPI::Private::StyleInstance.IsValid())
62 Возвращает *UE::WebAPI::Private::StyleInstance.Get()
```

<a id="sym-358061"></a>

## FWebAPIEditorStyle::Register

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.h, строка 13 · prototype

```
void FWebAPIEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0359.md#sym-358057)

<a id="sym-358062"></a>

## FWebAPIEditorStyle::Unregister

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.h, строка 14 · prototype

```
void FWebAPIEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0359.md#sym-358058)

<a id="sym-358063"></a>

## FWebAPIEditorStyle::GetStyleSetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.h, строка 16 · prototype

```
FName FWebAPIEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0359.md#sym-358059)

<a id="sym-358064"></a>

## FWebAPIEditorStyle::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.h, строка 18 · prototype

```
const ISlateStyle & FWebAPIEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0359.md#sym-358060)

<a id="sym-358065"></a>

## FWebAPIEditorStyle::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorStyle.h, строка 21 · prototype

```
TUniquePtr<class FSlateStyleSet> FWebAPIEditorStyle::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-358066"></a>

## UWebAPIEditorSubsystem::UWebAPIEditorSubsystem

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 10 · function

```
UWebAPIEditorSubsystem::UWebAPIEditorSubsystem()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-358067"></a>

## UWebAPIEditorSubsystem::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 14 · function

```
void UWebAPIEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 14–20

```
16 Вызывает Super::Initialize(Collection)
18 Вызывает OnDefinitionPreImport().AddUObject(this, &UWebAPIEditorSubsystem::HandleDefinitionPreImport)
19 Вызывает OnDefinitionPostImport().AddUObject(this, &UWebAPIEditorSubsystem::HandleDefinitionPostImport)
```

<a id="sym-358068"></a>

## UWebAPIEditorSubsystem::Deinitialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 22 · function

```
void UWebAPIEditorSubsystem::Deinitialize()
```

AST · строки 22–28

```
24 Вызывает OnDefinitionPreImport().RemoveAll(this)
25 Вызывает OnDefinitionPostImport().RemoveAll(this)
27 Вызывает Super::Deinitialize()
```

<a id="sym-358069"></a>

## UWebAPIEditorSubsystem::OnDefinitionPreImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 30 · function

```
UWebAPIEditorSubsystem::FOnWebAPIDefinitionPreImport & UWebAPIEditorSubsystem::OnDefinitionPreImport()
```

Границы Ctags · строки 30–33

```
32 Возвращает OnDefinitionPreImportDelegate
```

<a id="sym-358070"></a>

## UWebAPIEditorSubsystem::OnDefinitionPostImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 35 · function

```
UWebAPIEditorSubsystem::FOnWebAPIDefinitionPostImport & UWebAPIEditorSubsystem::OnDefinitionPostImport()
```

Границы Ctags · строки 35–38

```
37 Возвращает OnDefinitionPostImportDelegate
```

<a id="sym-358071"></a>

## UWebAPIEditorSubsystem::OnModuleCreated

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 40 · function

```
UWebAPIEditorSubsystem::FOnModuleCreated & UWebAPIEditorSubsystem::OnModuleCreated()
```

Границы Ctags · строки 40–43

```
42 Возвращает OnModuleCreatedDelegate
```

<a id="sym-358072"></a>

## UWebAPIEditorSubsystem::HandleDefinitionPreImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 45 · function

```
void UWebAPIEditorSubsystem::HandleDefinitionPreImport(UWebAPIDefinition * InDefinition)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-358073"></a>

## UWebAPIEditorSubsystem::HandleDefinitionPostImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 49 · function

```
void UWebAPIEditorSubsystem::HandleDefinitionPostImport(bool bInImportSuccessful,FName InFactoryName,UWebAPIDefinition * InDefinition)
```

AST · строки 49–69

```
51 Если (!bInImportSuccessful)
53   Завершает вызов без значения
56 Вызывает checkf(InFactoryName != NAME_None, TEXT("The importing Factory must provide a name."))
58 Если (const TSharedPtr<IWebAPIProviderInterface> NamedProvider = IWebAPIEditorModuleInterface::Get().GetProvider(InFactoryName))
60   Вызывает NamedProvider->ConvertToWebAPISchema(InDefinition) .Next([](EWebAPIConversionResult bInConversionResult) { })
65   Завершает вызов без значения
68 Вызывает UE_LOGF(LogWebAPIEditor, Error, "UWebAPIEditorSubsystem::HandleDefinitionPostImport(): Provider \"%ls\" wasn't found!", *InFactoryName.ToString())
```

<a id="sym-358074"></a>

## UWebAPIEditorSubsystem::HandleDefinitionPostImport::__anonf25b95be0102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorSubsystem.cpp, строка 62 · function

```
UWebAPIEditorSubsystem::HandleDefinitionPostImport::__anonf25b95be0102(EWebAPIConversionResult bInConversionResult)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
62 Пустое тело функции.
```

<a id="sym-358075"></a>

## UE::WebAPI::FWebAPIStringUtilities::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorUtilities.cpp, строка 14 · function

```
TSharedRef<FWebAPIStringUtilities> UE::WebAPI::FWebAPIStringUtilities::Get()
```

AST · строки 14–18

```
16 Объявляет — static TSharedRef<FWebAPIStringUtilities> Instance = MakeShared<FWebAPIStringUtilities>();
17 Возвращает Instance
```

<a id="sym-358076"></a>

## UE::WebAPI::FWebAPIStringUtilities::ToPascalCase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorUtilities.cpp, строка 20 · function

```
FString UE::WebAPI::FWebAPIStringUtilities::ToPascalCase(const FStringView InString)
```

AST · строки 20–89

```
22 Вызывает check(!InString.IsEmpty())
24 Если (!BreakIterator.IsValid())
26   Записывает в BreakIterator значение FBreakIterator::CreateCamelCaseBreakIterator()
29 Объявляет — FString CleanString = FString(InString);
32 Вызывает CleanString.ReplaceInline(TEXT("'"), TEXT(""))
33 Вызывает CleanString.ReplaceInline(TEXT("`"), TEXT(""))
34 Вызывает CleanString.ReplaceInline(TEXT("\""), TEXT(""))
36 Объявляет — FString Result;
37 Вызывает BreakIterator->SetStringRef(CleanString)
38 Цикл — for (int32 PrevBreak = 0, NameBreak = BreakIterator->MoveToNext(); NameBreak != INDEX_NONE; NameBreak = BreakIterator->MoveToNext())
40   Вызывает Result.AppendChar(FChar::ToUpper(CleanString[PrevBreak++]))
41   Если (PrevBreak < CleanString.Len())
43     Вызывает Result.AppendChars(&CleanString[PrevBreak], NameBreak - PrevBreak)
45   Записывает в PrevBreak значение NameBreak
47 Вызывает BreakIterator->ClearString()
48 Вызывает BreakIterator->ResetToBeginning()
51 Вызывает Result.ReplaceInline(TEXT(" "), TEXT(""))
54 Вызывает Result.ReplaceInline(TEXT("_"), TEXT(""))
57 Объявляет — FDateTime ParsedDateTime;
58 Объявляет — bool bDateTimeParsed = FDateTime::Parse(Result, ParsedDateTime);
60 Если (bDateTimeParsed || FMath::IsWithin(Result.Len(), 4, 8 + 2 + 1))
63   Если (FChar::IsDigit(Result[0]))
65     Объявляет — static const TCHAR* Delimeters[4] = { TEXT("_"), TEXT("-"), TEXT("."), TEXT("/") };
67     Объявляет — TArray<FString> SplitString;
68     Вызывает Result.ParseIntoArray(SplitString, Delimeters, 4)
70     Если (FMath::IsWithin(SplitString.Num(), 2, 3 + 1))
72       Записывает в bDateTimeParsed значение true
77 Если (!bDateTimeParsed)
80   Вызывает Result.ReplaceInline(TEXT("-"), TEXT(""))
83   Вызывает Result.ReplaceInline(TEXT("."), TEXT(""))
86 Вызывает ensureAlwaysMsgf(!Result.IsEmpty(), TEXT("Resulting string is empty!"))
88 Возвращает Result
```

<a id="sym-358077"></a>

## UE::WebAPI::FWebAPIStringUtilities::ToInitials

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorUtilities.cpp, строка 91 · function

```
FString UE::WebAPI::FWebAPIStringUtilities::ToInitials(FStringView InString)
```

AST · строки 91–111

```
93 Вызывает check(!InString.IsEmpty())
95 Если (!BreakIterator.IsValid())
97   Записывает в BreakIterator значение FBreakIterator::CreateCamelCaseBreakIterator()
100 Объявляет — FString Result;
101 Вызывает BreakIterator->SetStringRef(InString)
102 Цикл — for (int32 PrevBreak = 0, NameBreak = BreakIterator->MoveToNext(); NameBreak != INDEX_NONE; NameBreak = BreakIterator->MoveToNext())
104   Вызывает Result.AppendChar(FChar::ToUpper(InString[PrevBreak++]))
105   Записывает в PrevBreak значение NameBreak
107 Вызывает BreakIterator->ClearString()
108 Вызывает BreakIterator->ResetToBeginning()
110 Возвращает Result
```

<a id="sym-358078"></a>

## UE::WebAPI::FWebAPIStringUtilities::MakeValidMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorUtilities.cpp, строка 113 · function

```
FString UE::WebAPI::FWebAPIStringUtilities::MakeValidMemberName(FStringView InString,const FString & InPrefix) const
```

AST · строки 113–170

```
115 Вызывает check(!InString.IsEmpty())
117 Объявляет — FString Result(InString);
120 Вызывает Result.ReplaceInline(TEXT("$"), TEXT(""))
121 Вызывает Result.ReplaceInline(TEXT("@"), TEXT(""))
122 Вызывает Result.ReplaceInline(TEXT("#"), TEXT(""))
125 Вызывает Result.ReplaceInline(TEXT("{"), TEXT(""))
126 Вызывает Result.ReplaceInline(TEXT("}"), TEXT(""))
127 Вызывает Result.ReplaceInline(TEXT("("), TEXT(""))
128 Вызывает Result.ReplaceInline(TEXT(")"), TEXT(""))
129 Вызывает Result.ReplaceInline(TEXT("{"), TEXT(""))
130 Вызывает Result.ReplaceInline(TEXT("}"), TEXT(""))
133 Вызывает Result.ReplaceInline(TEXT("*"), TEXT("Any"))
136 Вызывает Result.ReplaceInline(TEXT("'"), TEXT(""))
137 Вызывает Result.ReplaceInline(TEXT("`"), TEXT(""))
138 Вызывает Result.ReplaceInline(TEXT("\""), TEXT(""))
141 Вызывает Result.ReplaceInline(TEXT(","), TEXT(""))
144 Вызывает Result.ReplaceInline(TEXT(" "), TEXT(""))
146 Вызывает Result.ReplaceInline(TEXT("_"), TEXT(""))
149 Вызывает Result.ReplaceInline(TEXT("-"), TEXT(""))
152 Вызывает Result.ReplaceInline(TEXT("."), TEXT(""))
155 Вызывает Result.ReplaceInline(TEXT("/"), TEXT("_"))
157 Вызывает Result.ReplaceInline(TEXT("+"), TEXT(""))
158 Вызывает Result.ReplaceInline(TEXT("*"), TEXT(""))
160 Вызывает ensureAlwaysMsgf(!Result.IsEmpty(), TEXT("Resulting string is empty!"))
163 Если (Result.Left(1).IsNumeric())
165   Вызывает ensureAlwaysMsgf(!InPrefix.IsEmpty(), TEXT("The member name is invalid (is a number, etc.) but no prefix was provided."))
166   Записывает в Result значение InPrefix + TEXT("_") + Result
169 Возвращает Result
```

<a id="sym-358079"></a>

## UE::WebAPI::FWebAPIEditorUtilities::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorUtilities.cpp, строка 172 · function

```
TSharedRef<FWebAPIEditorUtilities> UE::WebAPI::FWebAPIEditorUtilities::Get()
```

AST · строки 172–176

```
174 Объявляет — static TSharedRef<FWebAPIEditorUtilities> Instance = MakeShared<FWebAPIEditorUtilities>();
175 Возвращает Instance
```

<a id="sym-358080"></a>

## UE::WebAPI::FWebAPIEditorUtilities::GetHeadersForClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorUtilities.cpp, строка 178 · function

```
bool UE::WebAPI::FWebAPIEditorUtilities::GetHeadersForClass(const TSubclassOf<UObject> & InClass,TArray<FString> & OutHeaders)
```

AST · строки 178–186

```
180 Если (const FString* IncludePath = InClass->FindMetaData(TEXT("IncludePath")))
182   Вызывает OutHeaders.Add(*IncludePath)
183   Возвращает true
185 Возвращает false
```

<a id="sym-358081"></a>

## UE::WebAPI::FWebAPIEditorUtilities::GetModulesForClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorUtilities.cpp, строка 188 · function

```
bool UE::WebAPI::FWebAPIEditorUtilities::GetModulesForClass(const TSubclassOf<UObject> & InClass,TArray<FString> & OutModules)
```

AST · строки 188–197

```
190 Объявляет — FString ModuleName;
191 Если (FSourceCodeNavigation::FindClassModuleName(InClass, ModuleName))
193   Вызывает OutModules.Add(ModuleName)
194   Возвращает true
196 Возвращает false
```

<a id="sym-358082"></a>

## FWebAPIEditorWidgetsUtilities::GetColorForVerb

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorWidgetUtilities.h, строка 10 · function

```
FSlateColor FWebAPIEditorWidgetsUtilities::GetColorForVerb(uint8 InVerb)
```

Возвращает результат FSlateColor с аргументами FColor{255, 128, 64}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–10

```
10 Возвращает FSlateColor(FColor{255, 128, 64})
```

<a id="sym-358083"></a>

## FWebAPIEditorWidgetsUtilities::GetIconNameForVerb

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIEditorWidgetUtilities.h, строка 11 · function

```
FName FWebAPIEditorWidgetsUtilities::GetIconNameForVerb(uint8 InVerb)
```

AST · строки 11–11

```
11 Возвращает NAME_None
```

<a id="sym-358084"></a>

## FWebAPIMessageLog::FWebAPIMessageLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIMessageLog.cpp, строка 13 · function

```
FWebAPIMessageLog::FWebAPIMessageLog()
```

AST · строки 13–26

```
15 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
17 Объявляет — FMessageLogInitializationOptions LogOptions;
20 Записывает в LogOptions.bShowPages значение false
21 Записывает в LogOptions.bShowFilters значение false
22 Записывает в LogOptions.bAllowClear значение true
23 Записывает в LogOptions.MaxPageCount значение 1
25 Записывает в MessageLogListing значение MessageLogModule.CreateLogListing("WebAPI", LogOptions)
```

<a id="sym-358085"></a>

## FWebAPIMessageLog::LogInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIMessageLog.cpp, строка 28 · function

```
void FWebAPIMessageLog::LogInfo(const FText & InMessage,const FString & InCallerName)
```

AST · строки 28–31

```
30 Вызывает Log<EVerbosityLevel::Log>(InMessage, InCallerName)
```

<a id="sym-358086"></a>

## FWebAPIMessageLog::LogWarning

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIMessageLog.cpp, строка 33 · function

```
void FWebAPIMessageLog::LogWarning(const FText & InMessage,const FString & InCallerName)
```

AST · строки 33–36

```
35 Вызывает Log<EVerbosityLevel::Warning>(InMessage, InCallerName)
```

<a id="sym-358087"></a>

## FWebAPIMessageLog::LogError

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIMessageLog.cpp, строка 38 · function

```
void FWebAPIMessageLog::LogError(const FText & InMessage,const FString & InCallerName)
```

AST · строки 38–41

```
40 Вызывает Log<EVerbosityLevel::Error>(InMessage, InCallerName)
```

<a id="sym-358088"></a>

## FWebAPIMessageLog::Log

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIMessageLog.cpp, строка 44 · function

```
void FWebAPIMessageLog::Log(const FText & InMessage,const FString & InCallerName)
```

AST · строки 44–76

```
46 Если (!ensure(MessageLogListing.IsValid()))
48   Завершает вызов без значения
52 Объявляет — static TMap<EVerbosityLevel, EMessageSeverity::Type> VerbosityToSeverity = { { EVerbosityLevel::Log, EMessageSeverity::Info }, { EVerbosityLevel::Warning, EMessageSeverity::Warning }, { EVerbosityLevel::Error, EMessageSeverity::Error } };
59 Объявляет — const EMessageSeverity::Type Severity = VerbosityToSeverity[VerbosityLevel];
61 Объявляет — TArray<TSharedRef<FTokenizedMessage>> Messages;
62 Объявляет — const TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(Severity);
64 Вызывает Line->AddToken(FTextToken::Create(FText::Format(LOCTEXT("TimeStampFormat", "{0}"), FText::FromString(FDateTime::Now().ToString(TEXT("%H:%M:%S - "))))))
65 Вызывает Line->AddToken(FTextToken::Create(FText::Format(LOCTEXT("CallerNameFormat", "{0} - "), FText::FromString(InCallerName))))
66 Вызывает Line->AddToken(FTextToken::Create(InMessage))
67 Вызывает Messages.Add(Line)
70 Объявляет — constexpr bool bMirrorToOutputLog = VerbosityLevel > EVerbosityLevel::Warning;
71 Вызывает MessageLogListing->AddMessages(MoveTemp(Messages), bMirrorToOutputLog)
74 Объявляет — constexpr bool bSelected = true;
75 Вызывает MessageLogListing->SelectMessage(Line, bSelected)
```

<a id="sym-358089"></a>

## FWebAPIMessageLog::ClearLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIMessageLog.cpp, строка 78 · function

```
void FWebAPIMessageLog::ClearLog() const
```

Передаёт управление MessageLogListing->ClearMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает MessageLogListing->ClearMessages()
```

<a id="sym-358090"></a>

## FWebAPIGeneratedPluginTemplateDescription::FWebAPIGeneratedPluginTemplateDescription

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 19 · function

```
FWebAPIGeneratedPluginTemplateDescription::FWebAPIGeneratedPluginTemplateDescription(FText InName,FText InDescription,FString InOnDiskPath,bool bInCanContainContent=true,EHostType::Type InModuleDescriptorType=EHostType::Runtime,ELoadingPhase::Type InLoadingPhase=ELoadingPhase::Default)
```

AST · строки 19–23

```
20 Инициализирует — : FPluginTemplateDescription(InName, InDescription, InOnDiskPath, bInCanContainContent, InModuleDescriptorType, InLoadingPhase)
22 Записывает в bCanBePlacedInEngine значение false
```

<a id="sym-358091"></a>

## FWebAPIGeneratedPluginTemplateDescription::CustomizeDescriptorBeforeCreation

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 25 · function

```
void FWebAPIGeneratedPluginTemplateDescription::CustomizeDescriptorBeforeCreation(FPluginDescriptor & Descriptor)
```

AST · строки 25–33

```
28 Объявляет — FModuleDescriptor& ModuleDescriptor = Descriptor.Modules[0];
29 Записывает в ModuleDescriptor.Name значение FName(ModuleDescriptor.Name.ToString() + TEXT("Generated"))
32 Вызывает Descriptor.Plugins.Add(FPluginReferenceDescriptor(TEXT("WebAPI"), true))
```

<a id="sym-358092"></a>

## FWebAPIPluginWizardDefinition::FWebAPIPluginWizardDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 36 · function

```
FWebAPIPluginWizardDefinition::FWebAPIPluginWizardDefinition(bool bInIsContentOnlyProject)
```

AST · строки 36–42

```
37 Инициализирует — : bIsContentOnlyProject(bInIsContentOnlyProject)
39 Записывает в PluginBaseDir значение IPluginManager::Get().FindPlugin(TEXT("WebAPI"))->GetBaseDir()
41 Вызывает PopulateTemplatesSource()
```

<a id="sym-358093"></a>

## FWebAPIPluginWizardDefinition::PopulateTemplatesSource

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 44 · function

```
void FWebAPIPluginWizardDefinition::PopulateTemplatesSource()
```

AST · строки 44–56

```
46 Объявляет — const FText GeneratedAPITemplateName = LOCTEXT("GeneratedAPILabel", "Generated API");
47 Объявляет — const FText GeneratedAPIDescription = LOCTEXT("GeneratedAPITemplateDesc", "Create a plugin to contain code generated by a WebAPI definition.");
49 Объявляет — const TSharedRef<FPluginTemplateDescription> GeneratedAPITemplate = MakeShared<FWebAPIGeneratedPluginTemplateDescription>(GeneratedAPITemplateName, GeneratedAPIDescription, PluginBaseDir / TEXT("Templates") / TEXT("GeneratedAPI"), true, EHostType::Runtime);
50 Вызывает TemplateDefinitions.Add(GeneratedAPITemplate)
52 Вызывает TemplateDefinitions.Sort([](const TSharedRef<FPluginTemplateDescription>& A, const TSharedRef<FPluginTemplateDescription>& B) { return A->Name.CompareTo(B->Name) <= 0; })
```

<a id="sym-358094"></a>

## FWebAPIPluginWizardDefinition::PopulateTemplatesSource::__anon96a7be510102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 53 · function

```
FWebAPIPluginWizardDefinition::PopulateTemplatesSource::__anon96a7be510102(const TSharedRef<FPluginTemplateDescription>& A, const TSharedRef<FPluginTemplateDescription>& B)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает A->Name.CompareTo(B->Name) <= 0
```

<a id="sym-358095"></a>

## FWebAPIPluginWizardDefinition::GetTemplatesSource

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 58 · function

```
const TArray<TSharedRef<FPluginTemplateDescription>> & FWebAPIPluginWizardDefinition::GetTemplatesSource() const
```

Границы Ctags · строки 58–61

```
60 Возвращает TemplateDefinitions
```

<a id="sym-358096"></a>

## FWebAPIPluginWizardDefinition::OnTemplateSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 63 · function

```
void FWebAPIPluginWizardDefinition::OnTemplateSelectionChanged(TSharedPtr<FPluginTemplateDescription> InSelectedItem,ESelectInfo::Type SelectInfo)
```

Выполняет присваивание CurrentTemplateDefinition из InSelectedItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в CurrentTemplateDefinition значение InSelectedItem
```

<a id="sym-358097"></a>

## FWebAPIPluginWizardDefinition::GetSelectedTemplate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 68 · function

```
TSharedPtr<FPluginTemplateDescription> FWebAPIPluginWizardDefinition::GetSelectedTemplate() const
```

AST · строки 68–71

```
70 Возвращает CurrentTemplateDefinition
```

<a id="sym-358098"></a>

## FWebAPIPluginWizardDefinition::HasValidTemplateSelection

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 73 · function

```
bool FWebAPIPluginWizardDefinition::HasValidTemplateSelection() const
```

Возвращает результат CurrentTemplateDefinition.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает CurrentTemplateDefinition.IsValid()
```

<a id="sym-358099"></a>

## FWebAPIPluginWizardDefinition::ClearTemplateSelection

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 78 · function

```
void FWebAPIPluginWizardDefinition::ClearTemplateSelection()
```

Передаёт управление CurrentTemplateDefinition.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает CurrentTemplateDefinition.Reset()
```

<a id="sym-358100"></a>

## FWebAPIPluginWizardDefinition::HasModules

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 83 · function

```
bool FWebAPIPluginWizardDefinition::HasModules() const
```

AST · строки 83–88

```
85 Объявляет — const FString SourceFolderPath = GetPluginFolderPath() / TEXT("Source");
87 Возвращает FPaths::DirectoryExists(SourceFolderPath)
```

<a id="sym-358101"></a>

## FWebAPIPluginWizardDefinition::IsMod

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 90 · function

```
bool FWebAPIPluginWizardDefinition::IsMod() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-358102"></a>

## FWebAPIPluginWizardDefinition::GetInstructions

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 95 · function

```
FText FWebAPIPluginWizardDefinition::GetInstructions() const
```

Возвращает результат LOCTEXT с аргументами "ChoosePluginTemplate", "Choose a template and then specify a name to create a new plugin.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает LOCTEXT("ChoosePluginTemplate", "Choose a template and then specify a name to create a new plugin.")
```

<a id="sym-358103"></a>

## FWebAPIPluginWizardDefinition::GetPluginIconPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 100 · function

```
bool FWebAPIPluginWizardDefinition::GetPluginIconPath(FString & OutIconPath) const
```

AST · строки 100–103

```
102 Возвращает GetTemplateIconPath(CurrentTemplateDefinition.ToSharedRef(), OutIconPath)
```

<a id="sym-358104"></a>

## FWebAPIPluginWizardDefinition::GetPluginModuleDescriptor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 105 · function

```
EHostType::Type FWebAPIPluginWizardDefinition::GetPluginModuleDescriptor() const
```

AST · строки 105–115

```
107 Объявляет — EHostType::Type ModuleDescriptorType = EHostType::Runtime;
109 Если (CurrentTemplateDefinition.IsValid())
111   Записывает в ModuleDescriptorType значение CurrentTemplateDefinition->ModuleDescriptorType
114 Возвращает ModuleDescriptorType
```

<a id="sym-358105"></a>

## FWebAPIPluginWizardDefinition::GetPluginLoadingPhase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 117 · function

```
ELoadingPhase::Type FWebAPIPluginWizardDefinition::GetPluginLoadingPhase() const
```

AST · строки 117–127

```
119 Объявляет — ELoadingPhase::Type Phase = ELoadingPhase::Default;
121 Если (CurrentTemplateDefinition.IsValid())
123   Записывает в Phase значение CurrentTemplateDefinition->LoadingPhase
126 Возвращает Phase
```

<a id="sym-358106"></a>

## FWebAPIPluginWizardDefinition::GetTemplateIconPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 129 · function

```
bool FWebAPIPluginWizardDefinition::GetTemplateIconPath(TSharedRef<FPluginTemplateDescription> Template,FString & OutIconPath) const
```

AST · строки 129–143

```
131 Объявляет — bool bRequiresDefaultIcon = false;
133 Объявляет — const FString TemplateFolderName = GetFolderForTemplate(Template);
135 Записывает в OutIconPath значение TemplateFolderName / TEXT("Resources/Icon128.png")
136 Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*OutIconPath))
138   Записывает в OutIconPath значение PluginBaseDir / TEXT("Resources/DefaultIcon128.png")
139   Записывает в bRequiresDefaultIcon значение true
142 Возвращает bRequiresDefaultIcon
```

<a id="sym-358107"></a>

## FWebAPIPluginWizardDefinition::GetFoldersForSelection

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 145 · function

```
TArray<FString> FWebAPIPluginWizardDefinition::GetFoldersForSelection() const
```

AST · строки 145–155

```
147 Объявляет — TArray<FString> SelectedFolders;
149 Если (CurrentTemplateDefinition.IsValid())
151   Вызывает SelectedFolders.Add(GetFolderForTemplate(CurrentTemplateDefinition.ToSharedRef()))
154 Возвращает SelectedFolders
```

<a id="sym-358108"></a>

## FWebAPIPluginWizardDefinition::PluginCreated

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 157 · function

```
void FWebAPIPluginWizardDefinition::PluginCreated(const FString & PluginName,bool bWasSuccessful) const
```

AST · строки 157–160

```
159 Вызывает GEditor->GetEditorSubsystem<UWebAPIEditorSubsystem>()->OnModuleCreated().Broadcast(PluginName)
```

<a id="sym-358109"></a>

## FWebAPIPluginWizardDefinition::GetPluginFolderPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 162 · function

```
FString FWebAPIPluginWizardDefinition::GetPluginFolderPath() const
```

AST · строки 162–165

```
164 Возвращает GetFolderForTemplate(CurrentTemplateDefinition.ToSharedRef())
```

<a id="sym-358110"></a>

## FWebAPIPluginWizardDefinition::GetFolderForTemplate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.cpp, строка 167 · function

```
FString FWebAPIPluginWizardDefinition::GetFolderForTemplate(TSharedRef<FPluginTemplateDescription> InTemplate) const
```

AST · строки 167–170

```
169 Возвращает InTemplate->OnDiskPath
```

<a id="sym-358111"></a>

## FWebAPIPluginWizardDefinition::FWebAPIPluginWizardDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 14 · prototype

```
FWebAPIPluginWizardDefinition::FWebAPIPluginWizardDefinition(bool bIsContentOnlyProject=false)
```

[Разбор связанной реализации](symbols-0359.md#sym-358092)

<a id="sym-358112"></a>

## FWebAPIPluginWizardDefinition::GetTemplatesSource

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 17 · prototype

```
const TArray<TSharedRef<FPluginTemplateDescription>> & FWebAPIPluginWizardDefinition::GetTemplatesSource() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358095)

Комментарий исходника

```
Begin IPluginWizardDefinition interface
```

<a id="sym-358113"></a>

## FWebAPIPluginWizardDefinition::OnTemplateSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 18 · prototype

```
void FWebAPIPluginWizardDefinition::OnTemplateSelectionChanged(TSharedPtr<FPluginTemplateDescription> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0359.md#sym-358096)

<a id="sym-358114"></a>

## FWebAPIPluginWizardDefinition::GetSelectedTemplate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 19 · prototype

```
TSharedPtr<FPluginTemplateDescription> FWebAPIPluginWizardDefinition::GetSelectedTemplate() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358097)

<a id="sym-358115"></a>

## FWebAPIPluginWizardDefinition::ClearTemplateSelection

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 20 · prototype

```
void FWebAPIPluginWizardDefinition::ClearTemplateSelection()
```

[Разбор связанной реализации](symbols-0359.md#sym-358099)

<a id="sym-358116"></a>

## FWebAPIPluginWizardDefinition::HasValidTemplateSelection

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 21 · prototype

```
bool FWebAPIPluginWizardDefinition::HasValidTemplateSelection() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358098)

<a id="sym-358117"></a>

## FWebAPIPluginWizardDefinition::CanShowOnStartup

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 23 · function

```
bool FWebAPIPluginWizardDefinition::CanShowOnStartup() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-358118"></a>

## FWebAPIPluginWizardDefinition::HasModules

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 24 · prototype

```
bool FWebAPIPluginWizardDefinition::HasModules() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358100)

<a id="sym-358119"></a>

## FWebAPIPluginWizardDefinition::IsMod

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 25 · prototype

```
bool FWebAPIPluginWizardDefinition::IsMod() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358101)

<a id="sym-358120"></a>

## FWebAPIPluginWizardDefinition::OnShowOnStartupCheckboxChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 26 · function

```
void FWebAPIPluginWizardDefinition::OnShowOnStartupCheckboxChanged(ECheckBoxState CheckBoxState)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-358121"></a>

## FWebAPIPluginWizardDefinition::GetShowOnStartupCheckBoxState

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 27 · function

```
ECheckBoxState FWebAPIPluginWizardDefinition::GetShowOnStartupCheckBoxState() const
```

AST · строки 27–27

```
27 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-358122"></a>

## FWebAPIPluginWizardDefinition::GetCustomHeaderWidget

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 28 · function

```
TSharedPtr<class SWidget> FWebAPIPluginWizardDefinition::GetCustomHeaderWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-358123"></a>

## FWebAPIPluginWizardDefinition::GetInstructions

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 29 · prototype

```
FText FWebAPIPluginWizardDefinition::GetInstructions() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358102)

<a id="sym-358124"></a>

## FWebAPIPluginWizardDefinition::GetPluginIconPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 31 · prototype

```
bool FWebAPIPluginWizardDefinition::GetPluginIconPath(FString & OutIconPath) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358103)

<a id="sym-358125"></a>

## FWebAPIPluginWizardDefinition::GetPluginModuleDescriptor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 32 · prototype

```
EHostType::Type FWebAPIPluginWizardDefinition::GetPluginModuleDescriptor() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358104)

<a id="sym-358126"></a>

## FWebAPIPluginWizardDefinition::GetPluginLoadingPhase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 33 · prototype

```
ELoadingPhase::Type FWebAPIPluginWizardDefinition::GetPluginLoadingPhase() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358105)

<a id="sym-358127"></a>

## FWebAPIPluginWizardDefinition::GetTemplateIconPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 34 · prototype

```
bool FWebAPIPluginWizardDefinition::GetTemplateIconPath(TSharedRef<FPluginTemplateDescription> InTemplate,FString & OutIconPath) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358106)

<a id="sym-358128"></a>

## FWebAPIPluginWizardDefinition::GetPluginFolderPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 35 · prototype

```
FString FWebAPIPluginWizardDefinition::GetPluginFolderPath() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358109)

<a id="sym-358129"></a>

## FWebAPIPluginWizardDefinition::GetFoldersForSelection

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 36 · prototype

```
TArray<FString> FWebAPIPluginWizardDefinition::GetFoldersForSelection() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358107)

<a id="sym-358130"></a>

## FWebAPIPluginWizardDefinition::PluginCreated

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 37 · prototype

```
void FWebAPIPluginWizardDefinition::PluginCreated(const FString & PluginName,bool bWasSuccessful) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358108)

<a id="sym-358131"></a>

## FWebAPIPluginWizardDefinition::PopulateTemplatesSource

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 42 · prototype

```
void FWebAPIPluginWizardDefinition::PopulateTemplatesSource()
```

[Разбор связанной реализации](symbols-0359.md#sym-358093)

Комментарий исходника

```
Creates the templates that can be used by the plugin manager to generate the plugin
```

<a id="sym-358132"></a>

## FWebAPIPluginWizardDefinition::GetFolderForTemplate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIPluginWizardDefinition.h, строка 45 · prototype

```
FString FWebAPIPluginWizardDefinition::GetFolderForTemplate(TSharedRef<FPluginTemplateDescription> InTemplate) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358110)

Комментарий исходника

```
Gets the folder for the specified template.
```

<a id="sym-358133"></a>

## IWebAPIProviderInterface::ConvertToWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProvider.cpp, строка 6 · function

```
TFuture<EWebAPIConversionResult> IWebAPIProviderInterface::ConvertToWebAPISchema(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

AST · строки 6–10

```
9 Возвращает MakeFulfilledPromise<EWebAPIConversionResult>(EWebAPIConversionResult::Failed).GetFuture()
```

<a id="sym-358134"></a>

## FWebAPIProviderSettings::MakeRequestTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 10 · function

```
FString FWebAPIProviderSettings::MakeRequestTypeName(const FWebAPITypeNameVariant & InOperationName) const
```

AST · строки 10–16

```
12 Объявляет — FStringFormatNamedArguments FormatArgs;
13 Вызывает FormatArgs.Add(TEXT("OperationName"), InOperationName.ToString(true))
15 Возвращает MakeValidMemberName(PopulateTemplate(RequestTypeNameTemplate, FormatArgs))
```

<a id="sym-358135"></a>

## FWebAPIProviderSettings::MakeResponseTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 18 · function

```
FString FWebAPIProviderSettings::MakeResponseTypeName(const FWebAPITypeNameVariant & InOperationName,const uint32 & InResponseCode) const
```

AST · строки 18–27

```
22 Объявляет — FStringFormatNamedArguments FormatArgs;
23 Вызывает FormatArgs.Add(TEXT("OperationName"), InOperationName.ToString(true))
24 Вызывает FormatArgs.Add(TEXT("ResponseCode"), InResponseCode > 0 ? FString::FormatAsNumber(InResponseCode) : TEXT("Default"))
26 Возвращает MakeValidMemberName(PopulateTemplate(ResponseTypeNameTemplate, FormatArgs))
```

<a id="sym-358136"></a>

## FWebAPIProviderSettings::MakeNestedPropertyTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 29 · function

```
FString FWebAPIProviderSettings::MakeNestedPropertyTypeName(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName) const
```

AST · строки 29–38

```
33 Объявляет — FStringFormatNamedArguments FormatArgs;
34 Вызывает FormatArgs.Add(TEXT("ModelName"), InModelName.ToString(true))
35 Вызывает FormatArgs.Add(TEXT("PropertyName"), ToPascalCase(InPropertyName.ToString(true)))
37 Возвращает MakeValidMemberName(PopulateTemplate(NestedPropertyTypeNameTemplate, FormatArgs))
```

<a id="sym-358137"></a>

## FWebAPIProviderSettings::MakeParameterTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 40 · function

```
FString FWebAPIProviderSettings::MakeParameterTypeName(const FWebAPINameVariant & InParameterName) const
```

AST · строки 40–46

```
42 Объявляет — FStringFormatNamedArguments FormatArgs;
43 Вызывает FormatArgs.Add(TEXT("ParameterName"), InParameterName.ToString(true))
45 Возвращает MakeValidMemberName(PopulateTemplate(ParameterTypeNameTemplate, FormatArgs))
```

<a id="sym-358138"></a>

## FWebAPIProviderSettings::MakeOperationObjectName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 48 · function

```
FName FWebAPIProviderSettings::MakeOperationObjectName(const TObjectPtr<UWebAPIService> & InService,const FWebAPITypeNameVariant & InOperationName) const
```

AST · строки 48–57

```
50 Объявляет — FStringFormatNamedArguments FormatArgs;
51 Вызывает FormatArgs.Add(TEXT("ClassName"), UWebAPIOperation::StaticClass()->GetName())
52 Вызывает FormatArgs.Add(TEXT("ServiceName"), InService->Name.ToString(true))
53 Вызывает FormatArgs.Add(TEXT("OperationName"), InOperationName.ToString(true))
55 Возвращает MakeUniqueObjectName(InService, UWebAPIOperation::StaticClass(), FName(MakeValidMemberName(PopulateTemplate(OperationObjectNameTemplate, FormatArgs))))
```

<a id="sym-358139"></a>

## FWebAPIProviderSettings::GetUnsetEnumValueName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 59 · function

```
const FString & FWebAPIProviderSettings::GetUnsetEnumValueName()
```

Границы Ctags · строки 59–62

```
61 Возвращает UnsetEnumValueName
```

<a id="sym-358140"></a>

## FWebAPIProviderSettings::GetDefaultPropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 64 · function

```
const FString & FWebAPIProviderSettings::GetDefaultPropertyName()
```

Границы Ctags · строки 64–67

```
66 Возвращает DefaultPropertyName
```

<a id="sym-358141"></a>

## FWebAPIProviderSettings::GetDefaultArrayPropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 69 · function

```
const FString & FWebAPIProviderSettings::GetDefaultArrayPropertyName()
```

Границы Ctags · строки 69–72

```
71 Возвращает DefaultArrayPropertyName
```

<a id="sym-358142"></a>

## FWebAPIProviderSettings::ToPascalCase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 74 · function

```
FString FWebAPIProviderSettings::ToPascalCase(const FWebAPINameVariant & InString) const
```

AST · строки 74–77

```
76 Возвращает UE::WebAPI::FWebAPIStringUtilities::Get()->ToPascalCase(InString.ToString(true))
```

<a id="sym-358143"></a>

## FWebAPIProviderSettings::ToInitials

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 79 · function

```
FString FWebAPIProviderSettings::ToInitials(const FWebAPINameVariant & InString) const
```

AST · строки 79–82

```
81 Возвращает UE::WebAPI::FWebAPIStringUtilities::Get()->ToInitials(InString.ToString(true))
```

<a id="sym-358144"></a>

## FWebAPIProviderSettings::MakeValidMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 84 · function

```
FString FWebAPIProviderSettings::MakeValidMemberName(const FWebAPINameVariant & InString,const FString & InPrefix) const
```

AST · строки 84–87

```
86 Возвращает UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(InString.ToString(true), InPrefix)
```

<a id="sym-358145"></a>

## FWebAPIProviderSettings::Singularize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 90 · function

```
FString FWebAPIProviderSettings::Singularize(const FString & InString) const
```

AST · строки 90–118

```
92 Объявляет — const TArray<FString> EsEnds = { TEXT("s"), TEXT("sh"), TEXT("ch"), TEXT("x"), TEXT("z") };
94 Если (InString.EndsWith(TEXT("es")))
96   Объявляет — FString Candidate = InString.LeftChop(2);
97   Если (Algo::AnyOf(EsEnds, [&](const FString& InEnd) { return InString.EndsWith(InEnd); }))
102     Возвращает Candidate
106 Если (InString.EndsWith(TEXT("ies")))
108   Объявляет — const FString Candidate = InString.LeftChop(3);
109   Возвращает Candidate + TEXT("y")
112 Если (InString.EndsWith(TEXT("s")))
114   Возвращает InString.LeftChop(1)
117 Возвращает InString
```

<a id="sym-358146"></a>

## FWebAPIProviderSettings::Singularize::__anon2a9717440102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 98 · function

```
FWebAPIProviderSettings::Singularize::__anon2a9717440102(const FString& InEnd)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&]
99 Возвращает InString.EndsWith(InEnd)
```

<a id="sym-358147"></a>

## FWebAPIProviderSettings::Pluralize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 121 · function

```
FString FWebAPIProviderSettings::Pluralize(const FString & InString) const
```

AST · строки 121–139

```
123 Объявляет — const TArray<FString> EsEnds = { TEXT("s"), TEXT("sh"), TEXT("ch"), TEXT("x"), TEXT("z") };
125 Если (Algo::AnyOf(EsEnds, [&](const FString& InEnd) { return InString.EndsWith(InEnd); }))
130   Возвращает InString + TEXT("es")
133 Если (InString.EndsWith(TEXT("y")))
135   Возвращает InString.Left(InString.Len() - 1) + TEXT("ies")
138 Возвращает InString + TEXT("s")
```

<a id="sym-358148"></a>

## FWebAPIProviderSettings::Pluralize::__anon2a9717440202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 126 · function

```
FWebAPIProviderSettings::Pluralize::__anon2a9717440202(const FString& InEnd)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [&]
127 Возвращает InString.EndsWith(InEnd)
```

<a id="sym-358149"></a>

## FWebAPIProviderSettings::PopulateTemplate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/WebAPIProviderSettings.cpp, строка 141 · function

```
FString FWebAPIProviderSettings::PopulateTemplate(const FString & InTemplateString,const FStringFormatNamedArguments & InArgs) const
```

Возвращает результат FString::Format с аргументами *InTemplateString, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–146

```
145 Возвращает FString::Format(*InTemplateString, InArgs)
```

<a id="sym-358150"></a>

## FWebAPICodeGenBase::FWebAPICodeGenBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 10 · prototype

```
FWebAPICodeGenBase::FWebAPICodeGenBase()
```

[Разбор связанной реализации](symbols-0358.md#sym-357319)

<a id="sym-358151"></a>

## FWebAPICodeGenBase::~FWebAPICodeGenBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 11 · prototype

```
FWebAPICodeGenBase::~FWebAPICodeGenBase()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358152"></a>

## FWebAPICodeGenBase::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 32 · prototype

```
void FWebAPICodeGenBase::SetModule(const FString & InModule)
```

[Разбор связанной реализации](symbols-0358.md#sym-357320)

Комментарий исходника

```
Sets the containing module name.
```

<a id="sym-358153"></a>

## FWebAPICodeGenBase::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 35 · function

```
FString FWebAPICodeGenBase::GetName(bool bJustName=false)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("")
```

<a id="sym-358154"></a>

## FWebAPICodeGenBase::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 38 · function

```
void FWebAPICodeGenBase::GetModuleDependencies(TSet<FString> & OutModules) const
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-358155"></a>

## FWebAPICodeGenBase::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 41 · function

```
void FWebAPICodeGenBase::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-358156"></a>

## FWebAPICodeGenBase::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 44 · prototype

```
void FWebAPICodeGenBase::GetIncludePaths(TSet<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357321)

Комментарий исходника

```
Append any include paths for this file to the given Set.
```

<a id="sym-358157"></a>

## FWebAPICodeGenBase::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenBase.h, строка 47 · prototype

```
const FName & FWebAPICodeGenBase::GetTypeName()
```

[Разбор связанной реализации](symbols-0358.md#sym-357322)

Комментарий исходника

```
CodeGen Type.
```

<a id="sym-358158"></a>

## FWebAPICodeGenClass::FWebAPICodeGenClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenClass.h, строка 19 · prototype

```
FWebAPICodeGenClass::FWebAPICodeGenClass(const FWebAPICodeGenStruct & InStruct)
```

[Разбор связанной реализации](symbols-0358.md#sym-357323)

<a id="sym-358159"></a>

## FWebAPICodeGenClass::FindOrAddFunction

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenClass.h, строка 25 · prototype

```
const TSharedPtr<FWebAPICodeGenFunction> & FWebAPICodeGenClass::FindOrAddFunction(const FWebAPINameVariant & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357324)

Комментарий исходника

```
Finds or creates a function with the given name.
```

<a id="sym-358160"></a>

## FWebAPICodeGenClass::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenClass.h, строка 32 · function

```
const FName & FWebAPICodeGenClass::GetTypeName()
```

Границы Ctags · строки 32–32

```
32 Возвращает TypeName
```

<a id="sym-358161"></a>

## FWebAPICodeGenEnumValue::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenEnum.h, строка 31 · prototype

```
void FWebAPICodeGenEnumValue::FromWebAPI(const UWebAPIEnumValue * InSrcEnumValue)
```

[Разбор связанной реализации](symbols-0358.md#sym-357326)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358162"></a>

## FWebAPICodeGenEnumValue::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenEnum.h, строка 38 · function

```
const FName & FWebAPICodeGenEnumValue::GetTypeName()
```

Границы Ctags · строки 38–38

```
38 Возвращает TypeName
```

<a id="sym-358163"></a>

## FWebAPICodeGenEnum::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenEnum.h, строка 58 · prototype

```
void FWebAPICodeGenEnum::GetModuleDependencies(TSet<FString> & OutModules) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357327)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358164"></a>

## FWebAPICodeGenEnum::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenEnum.h, строка 59 · prototype

```
void FWebAPICodeGenEnum::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357328)

<a id="sym-358165"></a>

## FWebAPICodeGenEnum::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenEnum.h, строка 60 · prototype

```
FString FWebAPICodeGenEnum::GetName(bool bJustName=false)
```

[Разбор связанной реализации](symbols-0358.md#sym-357329)

<a id="sym-358166"></a>

## FWebAPICodeGenEnum::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenEnum.h, строка 64 · prototype

```
void FWebAPICodeGenEnum::FromWebAPI(const UWebAPIEnum * InSrcEnum)
```

[Разбор связанной реализации](symbols-0358.md#sym-357330)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358167"></a>

## FWebAPICodeGenEnum::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenEnum.h, строка 71 · function

```
const FName & FWebAPICodeGenEnum::GetTypeName()
```

Границы Ctags · строки 71–71

```
71 Возвращает TypeName
```

<a id="sym-358168"></a>

## FWebAPICodeGenFile::AddItem

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 49 · prototype

```
void FWebAPICodeGenFile::AddItem(const TSharedPtr<FWebAPICodeGenBase> & InItem)
```

[Разбор связанной реализации](symbols-0358.md#sym-357331)

Комментарий исходника

```
Adds the given item as a SubItem and appends include paths.
```

<a id="sym-358169"></a>

## FWebAPICodeGenFile::AddItems

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 53 · prototype

```
void FWebAPICodeGenFile::AddItems(const TArray<TSharedPtr<CodeGenType>> & InItems)
```

[Разбор связанной реализации](symbols-0359.md#sym-358175)

Комментарий исходника

```
Adds the given item as a SubItem and appends include paths.
```

<a id="sym-358170"></a>

## FWebAPICodeGenFile::GetFullPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 56 · prototype

```
FString FWebAPICodeGenFile::GetFullPath()
```

[Разбор связанной реализации](symbols-0358.md#sym-357332)

Комментарий исходника

```
Returns the full, absolute path to the file.
```

<a id="sym-358171"></a>

## FWebAPICodeGenFile::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 59 · prototype

```
void FWebAPICodeGenFile::SetModule(const FString & InModule)
```

[Разбор связанной реализации](symbols-0358.md#sym-357333)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358172"></a>

## FWebAPICodeGenFile::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 60 · prototype

```
void FWebAPICodeGenFile::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357334)

<a id="sym-358173"></a>

## FWebAPICodeGenFile::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 61 · prototype

```
void FWebAPICodeGenFile::GetIncludePaths(TSet<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357335)

<a id="sym-358174"></a>

## FWebAPICodeGenFile::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 69 · function

```
const FName & FWebAPICodeGenFile::GetTypeName()
```

Границы Ctags · строки 69–69

```
69 Возвращает TypeName
```

<a id="sym-358175"></a>

## FWebAPICodeGenFile::AddItems

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenFile.h, строка 73 · function

```
void FWebAPICodeGenFile::AddItems(const TArray<TSharedPtr<CodeGenType>> & InItems)
```

AST · строки 73–81

```
75 Операция — static_assert(std::is_base_of_v<FWebAPICodeGenBase, CodeGenType>, "CodeGenType must be derived from FWebAPICodeGenBase");
77 Перебор — for(const TSharedPtr<CodeGenType>& Item : InItems)
79   Вызывает AddItem(Item)
```

<a id="sym-358176"></a>

## FWebAPICodeGenOperationParameter::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 30 · prototype

```
void FWebAPICodeGenOperationParameter::FromWebAPI(const class UWebAPIOperationParameter * InSrcOperationParameter)
```

[Разбор связанной реализации](symbols-0358.md#sym-357336)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358177"></a>

## FWebAPICodeGenOperationParameter::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 36 · function

```
const FName & FWebAPICodeGenOperationParameter::GetTypeName()
```

Границы Ctags · строки 36–36

```
36 Возвращает TypeName
```

<a id="sym-358178"></a>

## FWebAPICodeGenOperationRequest::FindOrAddParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 51 · prototype

```
const TSharedPtr<FWebAPICodeGenOperationParameter> & FWebAPICodeGenOperationRequest::FindOrAddParameter(const FString & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357337)

Комментарий исходника

```
Finds or creates a parameter with the given name.
```

<a id="sym-358179"></a>

## FWebAPICodeGenOperationRequest::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 54 · prototype

```
void FWebAPICodeGenOperationRequest::GetModuleDependencies(TSet<FString> & OutModules) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357339)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358180"></a>

## FWebAPICodeGenOperationRequest::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 55 · prototype

```
void FWebAPICodeGenOperationRequest::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357340)

<a id="sym-358181"></a>

## FWebAPICodeGenOperationRequest::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 56 · prototype

```
void FWebAPICodeGenOperationRequest::SetModule(const FString & InModule)
```

[Разбор связанной реализации](symbols-0358.md#sym-357341)

<a id="sym-358182"></a>

## FWebAPICodeGenOperationRequest::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 60 · prototype

```
void FWebAPICodeGenOperationRequest::FromWebAPI(const class UWebAPIOperationRequest * InSrcOperationRequest)
```

[Разбор связанной реализации](symbols-0358.md#sym-357342)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358183"></a>

## FWebAPICodeGenOperationRequest::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 67 · function

```
const FName & FWebAPICodeGenOperationRequest::GetTypeName()
```

Границы Ctags · строки 67–67

```
67 Возвращает TypeName
```

<a id="sym-358184"></a>

## FWebAPICodeGenOperationResponse::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 87 · prototype

```
void FWebAPICodeGenOperationResponse::GetModuleDependencies(TSet<FString> & OutModules) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357343)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358185"></a>

## FWebAPICodeGenOperationResponse::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 88 · prototype

```
void FWebAPICodeGenOperationResponse::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357344)

<a id="sym-358186"></a>

## FWebAPICodeGenOperationResponse::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 89 · prototype

```
void FWebAPICodeGenOperationResponse::SetModule(const FString & InModule)
```

[Разбор связанной реализации](symbols-0358.md#sym-357345)

<a id="sym-358187"></a>

## FWebAPICodeGenOperationResponse::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 93 · prototype

```
void FWebAPICodeGenOperationResponse::FromWebAPI(const class UWebAPIOperationResponse * InSrcOperationResponse)
```

[Разбор связанной реализации](symbols-0358.md#sym-357346)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358188"></a>

## FWebAPICodeGenOperationResponse::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 100 · function

```
const FName & FWebAPICodeGenOperationResponse::GetTypeName()
```

Границы Ctags · строки 100–100

```
100 Возвращает TypeName
```

<a id="sym-358189"></a>

## FWebAPICodeGenOperation::FindOrAddResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 135 · prototype

```
const TSharedPtr<FWebAPICodeGenOperationResponse> & FWebAPICodeGenOperation::FindOrAddResponse(const uint32 & InResponseCode)
```

[Разбор связанной реализации](symbols-0358.md#sym-357347)

Комментарий исходника

```
Finds or creates a response with the given name.
```

<a id="sym-358190"></a>

## FWebAPICodeGenOperation::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 138 · prototype

```
void FWebAPICodeGenOperation::GetModuleDependencies(TSet<FString> & OutModules) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357349)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358191"></a>

## FWebAPICodeGenOperation::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 139 · prototype

```
void FWebAPICodeGenOperation::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357350)

<a id="sym-358192"></a>

## FWebAPICodeGenOperation::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 140 · prototype

```
void FWebAPICodeGenOperation::SetModule(const FString & InModule)
```

[Разбор связанной реализации](symbols-0358.md#sym-357351)

<a id="sym-358193"></a>

## FWebAPICodeGenOperation::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 141 · prototype

```
FString FWebAPICodeGenOperation::GetName(bool bJustName=false)
```

[Разбор связанной реализации](symbols-0358.md#sym-357352)

<a id="sym-358194"></a>

## FWebAPICodeGenOperation::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 145 · prototype

```
void FWebAPICodeGenOperation::FromWebAPI(const class UWebAPIOperation * InSrcOperation)
```

[Разбор связанной реализации](symbols-0358.md#sym-357353)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358195"></a>

## FWebAPICodeGenOperation::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenOperation.h, строка 152 · function

```
const FName & FWebAPICodeGenOperation::GetTypeName()
```

Границы Ctags · строки 152–152

```
152 Возвращает TypeName
```

<a id="sym-358196"></a>

## FWebAPICodeGenProperty::FWebAPICodeGenProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenProperty.h, строка 16 · prototype

```
FWebAPICodeGenProperty::FWebAPICodeGenProperty()
```

[Разбор связанной реализации](symbols-0358.md#sym-357354)

<a id="sym-358197"></a>

## FWebAPICodeGenProperty::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenProperty.h, строка 43 · prototype

```
void FWebAPICodeGenProperty::GetModuleDependencies(TSet<FString> & OutModules) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357355)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358198"></a>

## FWebAPICodeGenProperty::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenProperty.h, строка 44 · prototype

```
void FWebAPICodeGenProperty::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357356)

<a id="sym-358199"></a>

## FWebAPICodeGenProperty::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenProperty.h, строка 48 · prototype

```
void FWebAPICodeGenProperty::FromWebAPI(const class UWebAPIProperty * InSrcProperty)
```

[Разбор связанной реализации](symbols-0358.md#sym-357357)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358200"></a>

## FWebAPICodeGenProperty::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenProperty.h, строка 55 · function

```
const FName & FWebAPICodeGenProperty::GetTypeName()
```

Границы Ctags · строки 55–55

```
55 Возвращает TypeName
```

<a id="sym-358201"></a>

## FWebAPICodeGenSettings::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenSettings.h, строка 40 · prototype

```
void FWebAPICodeGenSettings::GetModuleDependencies(TSet<FString> & OutModules) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357358)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358202"></a>

## FWebAPICodeGenSettings::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenSettings.h, строка 41 · prototype

```
void FWebAPICodeGenSettings::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357359)

<a id="sym-358203"></a>

## FWebAPICodeGenSettings::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenSettings.h, строка 45 · prototype

```
void FWebAPICodeGenSettings::FromWebAPI(const UWebAPIDefinition * InSrcModel)
```

[Разбор связанной реализации](symbols-0358.md#sym-357360)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358204"></a>

## FWebAPICodeGenSettings::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenSettings.h, строка 52 · function

```
const FName & FWebAPICodeGenSettings::GetTypeName()
```

Границы Ctags · строки 52–52

```
52 Возвращает TypeName
```

<a id="sym-358205"></a>

## FWebAPICodeGenStruct::FindOrAddProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenStruct.h, строка 30 · prototype

```
const TSharedPtr<FWebAPICodeGenProperty> & FWebAPICodeGenStruct::FindOrAddProperty(const FWebAPINameVariant & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357361)

Комментарий исходника

```
Finds or creates a property with the given name.
```

<a id="sym-358206"></a>

## FWebAPICodeGenStruct::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenStruct.h, строка 33 · prototype

```
void FWebAPICodeGenStruct::GetModuleDependencies(TSet<FString> & OutModules) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357363)

Комментарий исходника

```
~ Begin FWebAPICodeGenBase Interface.
```

<a id="sym-358207"></a>

## FWebAPICodeGenStruct::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenStruct.h, строка 34 · prototype

```
void FWebAPICodeGenStruct::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357364)

<a id="sym-358208"></a>

## FWebAPICodeGenStruct::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenStruct.h, строка 35 · prototype

```
FString FWebAPICodeGenStruct::GetName(bool bJustName=false)
```

[Разбор связанной реализации](symbols-0358.md#sym-357365)

<a id="sym-358209"></a>

## FWebAPICodeGenStruct::FindRecursiveProperties

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenStruct.h, строка 39 · prototype

```
bool FWebAPICodeGenStruct::FindRecursiveProperties(TArray<TSharedPtr<FWebAPICodeGenProperty>> & OutProperties)
```

[Разбор связанной реализации](symbols-0358.md#sym-357366)

Комментарий исходника

```
Find and return properties that are of the same type as the containing class.
```

<a id="sym-358210"></a>

## FWebAPICodeGenStruct::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenStruct.h, строка 42 · prototype

```
void FWebAPICodeGenStruct::FromWebAPI(const UWebAPIModel * InSrcModel)
```

[Разбор связанной реализации](symbols-0358.md#sym-357367)

Комментарий исходника

```
Populates this object from the given WebAPI object.
```

<a id="sym-358211"></a>

## FWebAPICodeGenStruct::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/Dom/WebAPICodeGenStruct.h, строка 49 · function

```
const FName & FWebAPICodeGenStruct::GetTypeName()
```

Границы Ctags · строки 49–49

```
49 Возвращает TypeName
```

<a id="sym-358212"></a>

## IWebAPICodeGeneratorInterface::IsAvailable

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 40 · prototype

```
TFuture<bool> IWebAPICodeGeneratorInterface::IsAvailable()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358213"></a>

## IWebAPICodeGeneratorInterface::Generate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 43 · prototype

```
TFuture<EWebAPIGenerationResult> IWebAPICodeGeneratorInterface::Generate(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357386)

Комментарий исходника

```
Generate code for the given WebAPI Definition.
```

<a id="sym-358214"></a>

## UWebAPICodeGeneratorBase::IsAvailable

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 56 · prototype

```
TFuture<bool> UWebAPICodeGeneratorBase::IsAvailable()
```

[Разбор связанной реализации](symbols-0358.md#sym-357387)

Комментарий исходника

```
Check to see if this generator is available for use.
```

<a id="sym-358215"></a>

## UWebAPICodeGeneratorBase::Generate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 59 · prototype

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::Generate(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357379)

Комментарий исходника

```
Generate code for the given WebAPI Definition.
```

<a id="sym-358216"></a>

## UWebAPICodeGeneratorBase::GenerateServiceOperations

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 62 · prototype

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateServiceOperations(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const FString & InServiceName,const TArray<TSharedPtr<FWebAPICodeGenOperation>> & InOperations)
```

[Разбор связанной реализации](symbols-0358.md#sym-357388)

Комментарий исходника

```
Converts the given Service to a CodeGen Operation array.
```

<a id="sym-358217"></a>

## UWebAPICodeGeneratorBase::GenerateEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 65 · prototype

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateEnum(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenEnum> & InEnum)
```

[Разбор связанной реализации](symbols-0358.md#sym-357389)

Комментарий исходника

```
Converts the given Enum to a CodeGen Enum object.
```

<a id="sym-358218"></a>

## UWebAPICodeGeneratorBase::GenerateModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 68 · prototype

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateModel(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenStruct> & InStruct)
```

[Разбор связанной реализации](symbols-0358.md#sym-357390)

Комментарий исходника

```
Converts the given Model to a CodeGen Struct object.
```

<a id="sym-358219"></a>

## UWebAPICodeGeneratorBase::GenerateFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 71 · prototype

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateFile(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenFile> & InFile)
```

[Разбор связанной реализации](symbols-0358.md#sym-357391)

Комментарий исходника

```
Converts the given Definition to a CodeGen File object.
```

<a id="sym-358220"></a>

## UWebAPICodeGeneratorBase::GenerateSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 74 · prototype

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateSettings(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenClass> & InSettingsClass)
```

[Разбор связанной реализации](symbols-0358.md#sym-357392)

Комментарий исходника

```
Converts the given Definition to a CodeGen Settings object.
```

<a id="sym-358221"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 81 · prototype

```
bool UWebAPICodeGeneratorBase::CheckNameConflicts(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TArray<TSharedPtr<CodeGenType>> & InItems) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357372)

<a id="sym-358222"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGenerator.h, строка 84 · prototype

```
bool UWebAPICodeGeneratorBase::CheckNameConflicts(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TArray<TSharedPtr<FWebAPICodeGenFile>> & InItems) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357375)

<a id="sym-358223"></a>

## FWebAPIDefinitionTargetModule::GetPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGeneratorSettings.h, строка 26 · prototype

```
FString FWebAPIDefinitionTargetModule::GetPath()
```

[Разбор связанной реализации](symbols-0359.md#sym-358008)

Комментарий исходника

```
Resolves and returns the path, use instead of AbsolutePath.
```

<a id="sym-358224"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGeneratorSettings.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNamespaceChangedDelegate,const FString &)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNamespaceChangedDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-358225"></a>

## FWebAPICodeGeneratorSettings::FWebAPICodeGeneratorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGeneratorSettings.h, строка 43 · prototype

```
FWebAPICodeGeneratorSettings::FWebAPICodeGeneratorSettings()
```

[Разбор связанной реализации](symbols-0358.md#sym-357393)

<a id="sym-358226"></a>

## FWebAPICodeGeneratorSettings::GetGeneratorClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGeneratorSettings.h, строка 80 · prototype

```
TScriptInterface<class IWebAPICodeGeneratorInterface> FWebAPICodeGeneratorSettings::GetGeneratorClass() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357394)

Комментарий исходника

```
Resolves and returns an instance of the CodeGeneratorClass.
```

<a id="sym-358227"></a>

## FWebAPICodeGeneratorSettings::GetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGeneratorSettings.h, строка 83 · prototype

```
const FString & FWebAPICodeGeneratorSettings::GetNamespace() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357395)

Комментарий исходника

```
Returns the specified pseudo-namespace.
```

<a id="sym-358228"></a>

## FWebAPICodeGeneratorSettings::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGeneratorSettings.h, строка 86 · prototype

```
void FWebAPICodeGeneratorSettings::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357396)

Комментарий исходника

```
Sets the specified pseudo-namespace.
```

<a id="sym-358229"></a>

## FWebAPICodeGeneratorSettings::OnNamespaceChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/CodeGen/WebAPICodeGeneratorSettings.h, строка 89 · prototype

```
FOnNamespaceChangedDelegate & FWebAPICodeGeneratorSettings::OnNamespaceChanged()
```

[Разбор связанной реализации](symbols-0358.md#sym-357397)

Комментарий исходника

```
When the pseudo-namespace changes.
```

<a id="sym-358230"></a>

## UE::WebAPI::WebAPIModelCompositionType::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPICompositeModel.h, строка 27 · prototype

```
const FString & UE::WebAPI::WebAPIModelCompositionType::ToString(const EWebAPIModelCompositionType & InEnumValue)
```

[Разбор связанной реализации](symbols-0358.md#sym-357849)

<a id="sym-358231"></a>

## UE::WebAPI::WebAPIModelCompositionType::FromString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPICompositeModel.h, строка 28 · prototype

```
const EWebAPIModelCompositionType & UE::WebAPI::WebAPIModelCompositionType::FromString(const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0358.md#sym-357850)

<a id="sym-358232"></a>

## UWebAPICompositeModel::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPICompositeModel.h, строка 59 · prototype

```
FString UWebAPICompositeModel::GetSortKey() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357851)

Комментарий исходника

```
Used for sorting in the UI.
```

<a id="sym-358233"></a>

## UWebAPICompositeModel::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPICompositeModel.h, строка 62 · prototype

```
void UWebAPICompositeModel::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357852)

Комментарий исходника

```
Recursively sets the namespace of this and all child objects.
```

<a id="sym-358234"></a>

## UWebAPIEnum::AddValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 60 · prototype

```
TObjectPtr<UWebAPIEnumValue> UWebAPIEnum::AddValue()
```

[Разбор связанной реализации](symbols-0358.md#sym-357853)

Комментарий исходника

```
Add and return a reference to a new Enum Value.
```

<a id="sym-358235"></a>

## UWebAPIEnum::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 63 · prototype

```
FString UWebAPIEnum::GetSortKey() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357854)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358236"></a>

## UWebAPIEnum::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 64 · prototype

```
void UWebAPIEnum::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357855)

<a id="sym-358237"></a>

## UWebAPIEnum::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 65 · prototype

```
void UWebAPIEnum::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

[Разбор связанной реализации](symbols-0358.md#sym-357856)

<a id="sym-358238"></a>

## UWebAPIEnum::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 66 · prototype

```
bool UWebAPIEnum::ToJson(TSharedPtr<FJsonObject> & OutJson)
```

[Разбор связанной реализации](symbols-0358.md#sym-357857)

<a id="sym-358239"></a>

## UWebAPIEnum::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 67 · prototype

```
void UWebAPIEnum::BindToTypeInfo()
```

[Разбор связанной реализации](symbols-0358.md#sym-357859)

<a id="sym-358240"></a>

## UWebAPIEnum::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 69 · prototype

```
void UWebAPIEnum::SetCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357860)

<a id="sym-358241"></a>

## UWebAPIEnum::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 70 · prototype

```
void UWebAPIEnum::AppendCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357861)

<a id="sym-358242"></a>

## UWebAPIEnum::GetDefaultValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIEnum.h, строка 75 · prototype

```
FString UWebAPIEnum::GetDefaultValue(bool bQualified=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357858)

Комментарий исходника

```
Default value as a string, usually the first enum value.
```

<a id="sym-358243"></a>

## UWebAPIProperty::IsRequired

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 45 · prototype

```
bool UWebAPIProperty::IsRequired() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357862)

Комментарий исходника

```
Returns if this property is required to have it's value set by the user.
```

<a id="sym-358244"></a>

## UWebAPIProperty::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 48 · prototype

```
void UWebAPIProperty::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357863)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358245"></a>

## UWebAPIProperty::GetDefaultValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 52 · prototype

```
FString UWebAPIProperty::GetDefaultValue(bool bQualified=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357864)

Комментарий исходника

```
Default value as a string, if applicable.
```

<a id="sym-358246"></a>

## UWebAPIProperty::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 58 · prototype

```
EDataValidationResult UWebAPIProperty::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357865)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358247"></a>

## UWebAPIModel::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 97 · prototype

```
FString UWebAPIModel::GetSortKey() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357866)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358248"></a>

## UWebAPIModel::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 98 · prototype

```
void UWebAPIModel::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357867)

<a id="sym-358249"></a>

## UWebAPIModel::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 99 · prototype

```
void UWebAPIModel::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

[Разбор связанной реализации](symbols-0358.md#sym-357868)

<a id="sym-358250"></a>

## UWebAPIModel::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 100 · prototype

```
void UWebAPIModel::BindToTypeInfo()
```

[Разбор связанной реализации](symbols-0358.md#sym-357869)

<a id="sym-358251"></a>

## UWebAPIModel::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 102 · prototype

```
void UWebAPIModel::SetCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357870)

<a id="sym-358252"></a>

## UWebAPIModel::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 103 · prototype

```
void UWebAPIModel::AppendCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357871)

<a id="sym-358253"></a>

## UWebAPIModel::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIModel.h, строка 111 · prototype

```
EDataValidationResult UWebAPIModel::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357872)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358254"></a>

## UE::WebAPI::WebAPIParameterStorage::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 38 · prototype

```
const FString & UE::WebAPI::WebAPIParameterStorage::ToString(const EWebAPIParameterStorage & InEnumValue)
```

[Разбор связанной реализации](symbols-0358.md#sym-357873)

<a id="sym-358255"></a>

## UE::WebAPI::WebAPIParameterStorage::FromString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 39 · prototype

```
const EWebAPIParameterStorage & UE::WebAPI::WebAPIParameterStorage::FromString(const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0358.md#sym-357874)

<a id="sym-358256"></a>

## UWebAPIOperationParameter::IsRequired

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 62 · prototype

```
bool UWebAPIOperationParameter::IsRequired() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357875)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358257"></a>

## UWebAPIOperationParameter::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 63 · prototype

```
void UWebAPIOperationParameter::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357876)

<a id="sym-358258"></a>

## UWebAPIOperationRequest::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 79 · prototype

```
void UWebAPIOperationRequest::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357877)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358259"></a>

## UWebAPIOperationRequest::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 80 · prototype

```
void UWebAPIOperationRequest::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

[Разбор связанной реализации](symbols-0358.md#sym-357878)

<a id="sym-358260"></a>

## UWebAPIOperation::UWebAPIOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 129 · prototype

```
UWebAPIOperation::UWebAPIOperation()
```

[Разбор связанной реализации](symbols-0358.md#sym-357879)

<a id="sym-358261"></a>

## UWebAPIOperation::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 186 · prototype

```
void UWebAPIOperation::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357880)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358262"></a>

## UWebAPIOperation::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 187 · prototype

```
void UWebAPIOperation::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

[Разбор связанной реализации](symbols-0358.md#sym-357881)

<a id="sym-358263"></a>

## UWebAPIOperation::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 189 · prototype

```
void UWebAPIOperation::SetCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357883)

<a id="sym-358264"></a>

## UWebAPIOperation::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 190 · prototype

```
void UWebAPIOperation::AppendCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357884)

<a id="sym-358265"></a>

## UWebAPIOperation::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 195 · prototype

```
void UWebAPIOperation::BindToTypeInfo()
```

[Разбор связанной реализации](symbols-0358.md#sym-357882)

Комментарий исходника

```
Associates this model with it's own TypeInfo.
```

<a id="sym-358266"></a>

## UWebAPIOperation::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIOperation.h, строка 201 · prototype

```
EDataValidationResult UWebAPIOperation::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357885)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358267"></a>

## UWebAPIParameter::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIParameter.h, строка 40 · prototype

```
void UWebAPIParameter::SetCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357886)

<a id="sym-358268"></a>

## UWebAPIParameter::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIParameter.h, строка 41 · prototype

```
void UWebAPIParameter::AppendCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357887)

<a id="sym-358269"></a>

## IWebAPISchemaObjectInterface::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 30 · prototype

```
FString IWebAPISchemaObjectInterface::GetSortKey() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357888)

Комментарий исходника

```
Used for sorting in the UI.
```

<a id="sym-358270"></a>

## IWebAPISchemaObjectInterface::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 33 · prototype

```
void IWebAPISchemaObjectInterface::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357889)

Комментарий исходника

```
Recursively sets the namespace of this and all child objects.
```

<a id="sym-358271"></a>

## IWebAPISchemaObjectInterface::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 36 · prototype

```
void IWebAPISchemaObjectInterface::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

[Разбор связанной реализации](symbols-0358.md#sym-357891)

Комментарий исходника

```
Recursively visit each element in the schema.
```

<a id="sym-358272"></a>

## IWebAPISchemaObjectInterface::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 38 · prototype

```
bool IWebAPISchemaObjectInterface::ToJson(TSharedPtr<FJsonObject> & OutJson)
```

[Разбор связанной реализации](symbols-0358.md#sym-357892)

<a id="sym-358273"></a>

## IWebAPISchemaObjectInterface::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 42 · prototype

```
void IWebAPISchemaObjectInterface::SetCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357893)

Комментарий исходника

```
Sets the last generated code as text for debugging.
```

<a id="sym-358274"></a>

## IWebAPISchemaObjectInterface::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 45 · prototype

```
void IWebAPISchemaObjectInterface::AppendCodeText(const FString & InCodeText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357894)

Комментарий исходника

```
Appends the last generated code as text for debugging.
```

<a id="sym-358275"></a>

## FWebAPITypeNameVariant::FWebAPITypeNameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 67 · prototype

```
FWebAPITypeNameVariant::FWebAPITypeNameVariant()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358276"></a>

## FWebAPITypeNameVariant::FWebAPITypeNameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 69 · prototype

```
FWebAPITypeNameVariant::FWebAPITypeNameVariant(const TObjectPtr<UWebAPITypeInfo> & InTypeName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357900)

<a id="sym-358277"></a>

## FWebAPITypeNameVariant::FWebAPITypeNameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 71 · prototype

```
FWebAPITypeNameVariant::FWebAPITypeNameVariant(const FString & InStringName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357901)

<a id="sym-358278"></a>

## FWebAPITypeNameVariant::FWebAPITypeNameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 73 · prototype

```
FWebAPITypeNameVariant::FWebAPITypeNameVariant(const TCHAR * InStringName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357902)

<a id="sym-358279"></a>

## FWebAPITypeNameVariant::HasTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 76 · prototype

```
bool FWebAPITypeNameVariant::HasTypeInfo() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357903)

Комментарий исходника

```
Check if this has valid TypeInfo.
```

<a id="sym-358280"></a>

## FWebAPITypeNameVariant::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 79 · prototype

```
bool FWebAPITypeNameVariant::IsValid() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357904)

Комментарий исходника

```
Check that either TypeInfo is set and valid, or a TypeString is non-empty.
```

<a id="sym-358281"></a>

## FWebAPITypeNameVariant::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 82 · prototype

```
FString FWebAPITypeNameVariant::ToMemberName(const FString & InPrefix={}) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357905)

Комментарий исходника

```
Get the fully formatted name as a valid member name. Optionally provide a prefix for invalid member names (ie. that start with a number).
```

<a id="sym-358282"></a>

## FWebAPITypeNameVariant::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 85 · prototype

```
FString FWebAPITypeNameVariant::ToString(bool bInJustName=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357906)

Комментарий исходника

```
Retrieve the String of whichever property is valid.
```

<a id="sym-358283"></a>

## FWebAPITypeNameVariant::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 87 · prototype

```
FString FWebAPITypeNameVariant::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357907)

<a id="sym-358284"></a>

## FWebAPITypeNameVariant::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 89 · prototype

```
FString FWebAPITypeNameVariant::GetJsonName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357908)

<a id="sym-358285"></a>

## FWebAPITypeNameVariant::operator =

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 92 · function

```
FWebAPITypeNameVariant & FWebAPITypeNameVariant::operator =(const FString & InStringName)
```

Границы Ctags · строки 92–96

```
94 Записывает в TypeString значение InStringName
95 Возвращает *this
```

<a id="sym-358286"></a>

## operator ==

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 99 · function

```
bool operator ==(const FWebAPITypeNameVariant & A,const FWebAPITypeNameVariant & B)
```

AST · строки 99–104

```
101 Возвращает A.HasTypeInfo() && B.HasTypeInfo() ? A.TypeInfo == B.TypeInfo : A.ToString(true) == B.ToString(true)
```

<a id="sym-358287"></a>

## operator !=

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 106 · function

```
bool operator !=(const FWebAPITypeNameVariant & A,const FWebAPITypeNameVariant & B)
```

AST · строки 106–109

```
108 Возвращает !(A == B)
```

<a id="sym-358288"></a>

## FWebAPINameInfo::FWebAPINameInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 130 · prototype

```
FWebAPINameInfo::FWebAPINameInfo()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358289"></a>

## FWebAPINameInfo::FWebAPINameInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 133 · prototype

```
FWebAPINameInfo::FWebAPINameInfo(const FString & InName,const FString & InJsonName,const FWebAPITypeNameVariant & InTypeInfo={})
```

[Разбор связанной реализации](symbols-0358.md#sym-357895)

Комментарий исходника

```
Optionally provide TypeInfo to infer a prefix, for example "b" for booleans.
```

<a id="sym-358290"></a>

## FWebAPINameInfo::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 136 · prototype

```
FString FWebAPINameInfo::ToString(bool bInJustName=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357896)

Комментарий исходника

```
Get the fully formatted name, with prefix.
```

<a id="sym-358291"></a>

## FWebAPINameInfo::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 139 · prototype

```
FString FWebAPINameInfo::ToMemberName(const FString & InPrefix={}) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357897)

Комментарий исходника

```
Get the fully formatted name as a valid member name.
```

<a id="sym-358292"></a>

## FWebAPINameInfo::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 142 · prototype

```
FString FWebAPINameInfo::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357898)

Комментарий исходника

```
The name for UI display.
```

<a id="sym-358293"></a>

## FWebAPINameInfo::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 145 · prototype

```
FString FWebAPINameInfo::GetJsonName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357899)

Комментарий исходника

```
The json field name that the target API expects, rather than the UE friendly one.
```

<a id="sym-358294"></a>

## operator ==

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 148 · function

```
bool operator ==(const FWebAPINameInfo & A,const FWebAPINameInfo & B)
```

Результат определяет оператор == для левого операнда A.Name и правого операнда B.Name.

AST · строки 148–151

```
150 Возвращает A.Name == B.Name
```

<a id="sym-358295"></a>

## operator !=

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 153 · function

```
bool operator !=(const FWebAPINameInfo & A,const FWebAPINameInfo & B)
```

AST · строки 153–156

```
155 Возвращает !(A == B)
```

<a id="sym-358296"></a>

## FWebAPINameVariant::FWebAPINameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 173 · prototype

```
FWebAPINameVariant::FWebAPINameVariant()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358297"></a>

## FWebAPINameVariant::FWebAPINameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 175 · prototype

```
FWebAPINameVariant::FWebAPINameVariant(const FWebAPINameInfo & InNameInfo)
```

[Разбор связанной реализации](symbols-0358.md#sym-357909)

<a id="sym-358298"></a>

## FWebAPINameVariant::FWebAPINameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 177 · prototype

```
FWebAPINameVariant::FWebAPINameVariant(const FString & InStringName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357910)

<a id="sym-358299"></a>

## FWebAPINameVariant::FWebAPINameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 179 · prototype

```
FWebAPINameVariant::FWebAPINameVariant(const TCHAR * InStringName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357911)

<a id="sym-358300"></a>

## FWebAPINameVariant::HasNameInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 182 · prototype

```
bool FWebAPINameVariant::HasNameInfo() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357912)

Комментарий исходника

```
Check if this has a valid NameInfo.
```

<a id="sym-358301"></a>

## FWebAPINameVariant::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 185 · prototype

```
bool FWebAPINameVariant::IsValid() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357913)

Комментарий исходника

```
Check that either NameInfo is set and valid, or a NameString is non-empty.
```

<a id="sym-358302"></a>

## FWebAPINameVariant::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 188 · prototype

```
FString FWebAPINameVariant::ToString(bool bInJustName=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357914)

Комментарий исходника

```
Retrieve the String of whichever property is valid.
```

<a id="sym-358303"></a>

## FWebAPINameVariant::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 191 · prototype

```
FString FWebAPINameVariant::ToMemberName(const FString & InPrefix={}) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357915)

Комментарий исходника

```
Get the fully formatted name as a valid member name. Optionally provide a prefix for invalid member names (ie. that start with a number).
```

<a id="sym-358304"></a>

## FWebAPINameVariant::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 194 · prototype

```
FString FWebAPINameVariant::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357916)

Комментарий исходника

```
The name for UI display.
```

<a id="sym-358305"></a>

## FWebAPINameVariant::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 197 · prototype

```
FString FWebAPINameVariant::GetJsonName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357917)

Комментарий исходника

```
The json field name that the target API expects, rather than the UE friendly one.
```

<a id="sym-358306"></a>

## FWebAPINameVariant::operator =

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 200 · prototype

```
FWebAPINameVariant & FWebAPINameVariant::operator =(const FString & InStringName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357918)

Комментарий исходника

```
Copy-assignment.
```

<a id="sym-358307"></a>

## operator ==

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 203 · function

```
bool operator ==(const FWebAPINameVariant & A,const FWebAPINameVariant & B)
```

AST · строки 203–208

```
205 Возвращает A.HasNameInfo() && B.HasNameInfo() ? A.NameInfo == B.NameInfo : A.ToString(true) == B.ToString(true)
```

<a id="sym-358308"></a>

## operator !=

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 210 · function

```
bool operator !=(const FWebAPINameVariant & A,const FWebAPINameVariant & B)
```

AST · строки 210–213

```
212 Возвращает !(A == B)
```

<a id="sym-358309"></a>

## UWebAPIModelBase::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 262 · prototype

```
void UWebAPIModelBase::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357919)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358310"></a>

## UWebAPIModelBase::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 266 · prototype

```
void UWebAPIModelBase::BindToTypeInfo()
```

[Разбор связанной реализации](symbols-0358.md#sym-357920)

Комментарий исходника

```
Associates this model with it's own TypeInfo.
```

<a id="sym-358311"></a>

## UWebAPIModelBase::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 272 · prototype

```
EDataValidationResult UWebAPIModelBase::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357921)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358312"></a>

## UWebAPISchema::UWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 285 · prototype

```
UWebAPISchema::UWebAPISchema()
```

[Разбор связанной реализации](symbols-0358.md#sym-357922)

<a id="sym-358313"></a>

## UWebAPISchema::AddModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 329 · prototype

```
ModelType * UWebAPISchema::AddModel(const TObjectPtr<UWebAPITypeInfo> & InTypeInfo={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358321)

Комментарий исходника

```
Add and return a reference to a new Model
```

<a id="sym-358314"></a>

## UWebAPISchema::AddEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 332 · prototype

```
class:UWebAPIEnum * UWebAPISchema::AddEnum(const TObjectPtr<UWebAPITypeInfo> & InTypeInfo={})
```

[Разбор связанной реализации](symbols-0358.md#sym-357923)

Комментарий исходника

```
Add and return a reference to a new Enum.
```

<a id="sym-358315"></a>

## UWebAPISchema::AddParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 335 · prototype

```
class:UWebAPIParameter * UWebAPISchema::AddParameter(const TObjectPtr<UWebAPITypeInfo> & InTypeInfo)
```

[Разбор связанной реализации](symbols-0358.md#sym-357924)

Комментарий исходника

```
Add and return a reference to a new Parameter. These can be referenced by operations rather than defining them inline.
```

<a id="sym-358316"></a>

## UWebAPISchema::GetOrMakeService

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 338 · prototype

```
TObjectPtr<class UWebAPIService> UWebAPISchema::GetOrMakeService(const FString & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357925)

Комментарий исходника

```
Find/Add and return a reference to an existing/new Service.
```

<a id="sym-358317"></a>

## UWebAPISchema::Clear

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 341 · prototype

```
void UWebAPISchema::Clear()
```

[Разбор связанной реализации](symbols-0358.md#sym-357926)

Комментарий исходника

```
Resets the Schema to defaults.
```

<a id="sym-358318"></a>

## UWebAPISchema::GetMessageLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 344 · prototype

```
const TSharedPtr<FWebAPIMessageLog> & UWebAPISchema::GetMessageLog() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357927)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358319"></a>

## UWebAPISchema::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 348 · prototype

```
void UWebAPISchema::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

[Разбор связанной реализации](symbols-0358.md#sym-357928)

Комментарий исходника

```
Recursively visit each element in the schema.
```

<a id="sym-358320"></a>

## UWebAPISchema::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 354 · prototype

```
EDataValidationResult UWebAPISchema::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357929)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358321"></a>

## UWebAPISchema::AddModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPISchema.h, строка 362 · function

```
ModelType * UWebAPISchema::AddModel(const TObjectPtr<UWebAPITypeInfo> & InTypeInfo)
```

AST · строки 362–393

```
364 Операция — static_assert(TIsDerivedFrom<ModelType, UWebAPIModelBase>::Value, "Type is not derived from UWebAPIModelBase.");
366 Вызывает check(InTypeInfo)
368 Объявляет — const TObjectPtr<UWebAPIModelBase>& AddedModelBase = Models.Add_GetRef(NewObject<ModelType>(this));
370 Объявляет — const TObjectPtr<ModelType> AddedModel = Cast<ModelType>(AddedModelBase);
371 Записывает в AddedModel->Name значение InTypeInfo
373 Объявляет — FStringFormatNamedArguments FormatArgs;
374 Вызывает FormatArgs.Add(TEXT("ClassName"), ModelType::StaticClass()->GetName())
375 Вызывает FormatArgs.Add(TEXT("ModelName"), AddedModel->Name.ToString(true))
377 Объявляет — const FName ModelObjectName = MakeUniqueObjectName(this, ModelType::StaticClass(), FName(FString::Format(TEXT("{ClassName}_{ModelName}"), FormatArgs)));
378 Вызывает AddedModel->Rename(*ModelObjectName.ToString(), AddedModel->GetOuter())
380 Если (InTypeInfo)
382   Объявляет — const FText LogMessage = FText::FormatNamed( NSLOCTEXT("WebAPISchema", "AddedModelWithName", "Added a new Model \"{ModelName}\"."), TEXT("ModelName"), FText::FromString(AddedModel->Name.ToString(true)));
385   Вызывает GetMessageLog()->LogInfo(LogMessage, UWebAPISchema::LogName)
387 Иначе
389   Вызывает GetMessageLog()->LogInfo(NSLOCTEXT("WebAPISchema", "AddedModel", "Added a new (unnamed) Model."), UWebAPISchema::LogName)
392 Возвращает AddedModel
```

<a id="sym-358322"></a>

## UWebAPIService::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIService.h, строка 33 · prototype

```
void UWebAPIService::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0358.md#sym-357930)

Комментарий исходника

```
~ Begin IWebAPISchemaObjectInterface Interface.
```

<a id="sym-358323"></a>

## UWebAPIService::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIService.h, строка 34 · prototype

```
void UWebAPIService::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-358324"></a>

## UWebAPIService::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIService.h, строка 41 · prototype

```
EDataValidationResult UWebAPIService::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357932)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358325"></a>

## UE::WebAPI::WebAPISchemaType::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 36 · prototype

```
const FString & UE::WebAPI::WebAPISchemaType::ToString(EWebAPISchemaType SchemaType)
```

[Разбор связанной реализации](symbols-0358.md#sym-357933)

<a id="sym-358326"></a>

## UWebAPITypeInfo::UWebAPITypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 128 · prototype

```
UWebAPITypeInfo::UWebAPITypeInfo()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358327"></a>

## UWebAPITypeInfo::IsEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 130 · prototype

```
bool UWebAPITypeInfo::IsEnum() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357934)

<a id="sym-358328"></a>

## UWebAPITypeInfo::Duplicate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 133 · prototype

```
TObjectPtr<UWebAPITypeInfo> UWebAPITypeInfo::Duplicate(const TObjectPtr<class UWebAPITypeRegistry> & InTypeRegistry) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357935)

Комментарий исходника

```
Duplicate this TypeInfo to the provided TypeRegistry.
```

<a id="sym-358329"></a>

## UWebAPITypeInfo::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 136 · prototype

```
FString UWebAPITypeInfo::ToString(bool bInJustName=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357936)

Комментарий исходника

```
Get the fully formatted name, with prefix and namespace.
```

<a id="sym-358330"></a>

## UWebAPITypeInfo::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 139 · prototype

```
FString UWebAPITypeInfo::ToMemberName(const FString & InPrefix={}) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357937)

Комментарий исходника

```
Get the fully formatted name as a valid member name. Optionally provide a prefix for invalid member names (ie. that start with a number).
```

<a id="sym-358331"></a>

## UWebAPITypeInfo::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 142 · prototype

```
FString UWebAPITypeInfo::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357938)

Комментарий исходника

```
The name for UI display.
```

<a id="sym-358332"></a>

## UWebAPITypeInfo::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 145 · prototype

```
FString UWebAPITypeInfo::GetJsonName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357939)

Комментарий исходника

```
The json field name that the target API expects, rather than the UE friendly one.
```

<a id="sym-358333"></a>

## UWebAPITypeInfo::GetDefaultValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 148 · prototype

```
FString UWebAPITypeInfo::GetDefaultValue(bool bQualified=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357940)

Комментарий исходника

```
Default value as a string.
```

<a id="sym-358334"></a>

## UWebAPITypeInfo::SetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 151 · prototype

```
void UWebAPITypeInfo::SetName(const FString & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357941)

Комментарий исходника

```
Set's the name and updates the underlying object id.
```

<a id="sym-358335"></a>

## UWebAPITypeInfo::SetNested

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 154 · prototype

```
void UWebAPITypeInfo::SetNested(const FWebAPITypeNameVariant & InNester)
```

[Разбор связанной реализации](symbols-0358.md#sym-357942)

Комментарий исходника

```
Set's this type as nested, using the provided Type as ContainingType.
```

<a id="sym-358336"></a>

## UWebAPITypeInfo::GetModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 157 · prototype

```
UObject * UWebAPITypeInfo::GetModel() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357943)

Комментарий исходника

```
Get the (mutable) Model. Will return nullptr if not set.
```

<a id="sym-358337"></a>

## UWebAPITypeInfo::SetModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 165 · function

```
void UWebAPITypeInfo::SetModel(const ModelType * InModel)
```

AST · строки 165–168

```
167 Записывает в Model значение const_cast<UObject*>(static_cast<const UObject*>(InModel))
```

<a id="sym-358338"></a>

## UWebAPITypeInfo::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 174 · prototype

```
EDataValidationResult UWebAPITypeInfo::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357945)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358339"></a>

## operator !=

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPIType.h, строка 180 · function

```
bool operator !=(const UWebAPITypeInfo & A,const UWebAPITypeInfo & B)
```

AST · строки 180–183

```
182 Возвращает !(A == B)
```

<a id="sym-358340"></a>

## UWebAPIStaticTypeRegistry::GetOrMakeBuiltinType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 21 · prototype

```
const TObjectPtr<UWebAPITypeInfo> & UWebAPIStaticTypeRegistry::GetOrMakeBuiltinType(const FString & InName,const FString & InJsonName,const FSlateColor & InPinColor,const FString & InPrefix=TEXT (""),FName InDeclarationType=NAME_None)
```

[Разбор связанной реализации](symbols-0358.md#sym-357946)

Комментарий исходника

```
Find or create the TypeInfo for the given built-in type.
```

<a id="sym-358341"></a>

## UWebAPIStaticTypeRegistry::FindBuiltinType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 24 · prototype

```
const TObjectPtr<UWebAPITypeInfo> * UWebAPIStaticTypeRegistry::FindBuiltinType(const FString & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357947)

Комментарий исходника

```
Finds the TypeInfo with the give name.
```

<a id="sym-358342"></a>

## UWebAPIStaticTypeRegistry::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 27 · prototype

```
void UWebAPIStaticTypeRegistry::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0358.md#sym-357949)

Комментарий исходника

```
Initializes and registers the built-in types.
```

<a id="sym-358343"></a>

## UWebAPIStaticTypeRegistry::GetGraphEditorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 30 · prototype

```
const UGraphEditorSettings * UWebAPIStaticTypeRegistry::GetGraphEditorSettings()
```

[Разбор связанной реализации](symbols-0358.md#sym-357950)

Комментарий исходника

```
Used to retrieve PinColor.
```

<a id="sym-358344"></a>

## UWebAPIStaticTypeRegistry::InitializeTypes

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 76 · prototype

```
void UWebAPIStaticTypeRegistry::InitializeTypes()
```

[Разбор связанной реализации](symbols-0358.md#sym-357951)

Комментарий исходника

```
Initializes common built-in types.
```

<a id="sym-358345"></a>

## UWebAPITypeRegistry::GetOrMakeGeneratedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 94 · prototype

```
TObjectPtr<UWebAPITypeInfo> UWebAPITypeRegistry::GetOrMakeGeneratedType(const EWebAPISchemaType & InSchemaType,const FString & InName,const FString & InJsonName,const FString & InPrefix=TEXT (""),FName InDeclarationType=NAME_None)
```

[Разбор связанной реализации](symbols-0358.md#sym-357952)

Комментарий исходника

```
Find or create the TypeInfo for the given SchemaType and Name.
@note Providing the schema type allows for a Model and Service (for example) to have the same name but not be considered the same type.
```

<a id="sym-358346"></a>

## UWebAPITypeRegistry::GetOrMakeGeneratedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 95 · prototype

```
TObjectPtr<UWebAPITypeInfo> UWebAPITypeRegistry::GetOrMakeGeneratedType(const EWebAPISchemaType & InSchemaType,const FString & InName,const FString & InJsonName,const TObjectPtr<const UWebAPITypeInfo> & InTemplateTypeInfo)
```

[Разбор связанной реализации](symbols-0358.md#sym-357953)

<a id="sym-358347"></a>

## UWebAPITypeRegistry::FindGeneratedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 98 · prototype

```
const TObjectPtr<UWebAPITypeInfo> * UWebAPITypeRegistry::FindGeneratedType(const EWebAPISchemaType & InSchemaType,const FString & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357954)

Комментарий исходника

```
Find and return the TypeInfo for the given SchemaType and Name. Returns nullptr if not found.
```

<a id="sym-358348"></a>

## UWebAPITypeRegistry::GetGeneratedTypes

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 101 · prototype

```
const TArray<TObjectPtr<UWebAPITypeInfo>> & UWebAPITypeRegistry::GetGeneratedTypes() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357956)

Комментарий исходника

```
Returns the array containing all registered TypeInfo's for generation.
```

<a id="sym-358349"></a>

## UWebAPITypeRegistry::GetMutableGeneratedTypes

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 104 · prototype

```
TArray<TObjectPtr<UWebAPITypeInfo>> & UWebAPITypeRegistry::GetMutableGeneratedTypes()
```

[Разбор связанной реализации](symbols-0358.md#sym-357957)

Комментарий исходника

```
Returns the mutable array containing all registered TypeInfo's for generation.
```

<a id="sym-358350"></a>

## UWebAPITypeRegistry::Clear

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 107 · prototype

```
void UWebAPITypeRegistry::Clear()
```

[Разбор связанной реализации](symbols-0358.md#sym-357958)

Комментарий исходника

```
Clears all stored type information.
```

<a id="sym-358351"></a>

## UWebAPITypeRegistry::CheckAllNamed

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 110 · prototype

```
bool UWebAPITypeRegistry::CheckAllNamed() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357959)

Комментарий исходника

```
Checks for any unnamed types, logs a message and returns false if one or more unnamed still exist.
```

<a id="sym-358352"></a>

## UWebAPITypeRegistry::CheckAllNamed

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 113 · prototype

```
bool UWebAPITypeRegistry::CheckAllNamed(TArray<TObjectPtr<UWebAPITypeInfo>> & OutUnnamedTypes) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357960)

Комментарий исходника

```
Checks for and outputs any unnamed types, logs a message and returns false if one or more unnamed still exist.
```

<a id="sym-358353"></a>

## UWebAPITypeRegistry::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 119 · prototype

```
EDataValidationResult UWebAPITypeRegistry::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357962)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358354"></a>

## UE::WebAPI::MakeTypeInfoName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Dom/WebAPITypeRegistry.h, строка 137 · prototype

```
FName UE::WebAPI::MakeTypeInfoName(UObject * InOuter,const EWebAPISchemaType & InSchemaType,const FString & InName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357963)

Комментарий исходника

```
Creates a unique FName for TypeInfo's based on the given parameters.
```

<a id="sym-358355"></a>

## UWebAPIDefinitionFactory::UWebAPIDefinitionFactory

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 24 · prototype

```
UWebAPIDefinitionFactory::UWebAPIDefinitionFactory()
```

[Разбор связанной реализации](symbols-0358.md#sym-357964)

<a id="sym-358356"></a>

## UWebAPIDefinitionFactory::CanImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 27 · prototype

```
bool UWebAPIDefinitionFactory::CanImportWebAPI(const FString & InFileName,const FString & InFileContents)
```

[Разбор связанной реализации](symbols-0358.md#sym-357965)

Комментарий исходника

```
Check if the factory can import the given file (and it's contents).
```

<a id="sym-358357"></a>

## UWebAPIDefinitionFactory::ImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 30 · prototype

```
TFuture<bool> UWebAPIDefinitionFactory::ImportWebAPI(UWebAPIDefinition * InDefinition,const FString & InFileName,const FString & InFileContents)
```

[Разбор связанной реализации](symbols-0358.md#sym-357966)

Комментарий исходника

```
Perform the import or re-import.
```

<a id="sym-358358"></a>

## UWebAPIDefinitionFactory::PostImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 33 · prototype

```
TFuture<void> UWebAPIDefinitionFactory::PostImportWebAPI(UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357970)

Комментарий исходника

```
Called after a successful import.
```

<a id="sym-358359"></a>

## UWebAPIDefinitionFactory::IsValidFileExtension

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 36 · prototype

```
bool UWebAPIDefinitionFactory::IsValidFileExtension(const FString & InFileExtension) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357972)

Комментарий исходника

```
Checks that the provided file extension (not the whole file name or path!) is valid for this factory.
```

<a id="sym-358360"></a>

## UWebAPIDefinitionFactory::FactoryCanImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 39 · prototype

```
bool UWebAPIDefinitionFactory::FactoryCanImport(const FString & InFileName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357973)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-358361"></a>

## UWebAPIDefinitionFactory::FactoryCreateFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 40 · prototype

```
UObject * UWebAPIDefinitionFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * InParms,FFeedbackContext * InWarn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0358.md#sym-357974)

<a id="sym-358362"></a>

## UWebAPIDefinitionFactory::CanReimport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 44 · prototype

```
bool UWebAPIDefinitionFactory::CanReimport(UObject * InObj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0358.md#sym-357976)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-358363"></a>

## UWebAPIDefinitionFactory::SetReimportPaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 45 · prototype

```
void UWebAPIDefinitionFactory::SetReimportPaths(UObject * InObj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0358.md#sym-357978)

<a id="sym-358364"></a>

## UWebAPIDefinitionFactory::Reimport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 46 · prototype

```
EReimportResult::Type UWebAPIDefinitionFactory::Reimport(UObject * InObj)
```

[Разбор связанной реализации](symbols-0358.md#sym-357979)

<a id="sym-358365"></a>

## UWebAPIDefinitionFactory::ReadFileContents

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 51 · prototype

```
FString UWebAPIDefinitionFactory::ReadFileContents(const FString & InFileName) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357982)

Комментарий исходника

```
Could be on-disk or URL.
```

<a id="sym-358366"></a>

## UWebAPIDefinitionFactory::IsValidFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/Factories/WebAPIDefinitionFactory.h, строка 54 · prototype

```
bool UWebAPIDefinitionFactory::IsValidFile(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357983)

Комментарий исходника

```
Checks that the provided file contains a valid file extension.
```

<a id="sym-358367"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnWebAPIProvidersChanged)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebAPIProvidersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-358368"></a>

## IWebAPIEditorModuleInterface::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 28 · function

```
IWebAPIEditorModuleInterface & IWebAPIEditorModuleInterface::Get()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static const FName ModuleName = "WebAPIEditor";
31 Возвращает FModuleManager::LoadModuleChecked<IWebAPIEditorModuleInterface>(ModuleName)
```

<a id="sym-358369"></a>

## IWebAPIEditorModuleInterface::GetAssetCategory

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 34 · prototype

```
EAssetTypeCategories::Type IWebAPIEditorModuleInterface::GetAssetCategory() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358370"></a>

## IWebAPIEditorModuleInterface::AddProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 37 · prototype

```
bool IWebAPIEditorModuleInterface::AddProvider(FName InProviderName,TSharedRef<IWebAPIProviderInterface> InProvider)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358371"></a>

## IWebAPIEditorModuleInterface::RemoveProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 40 · prototype

```
void IWebAPIEditorModuleInterface::RemoveProvider(FName InProviderName)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358372"></a>

## IWebAPIEditorModuleInterface::GetProvider

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 43 · prototype

```
TSharedPtr<IWebAPIProviderInterface> IWebAPIEditorModuleInterface::GetProvider(FName InProviderName)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358373"></a>

## IWebAPIEditorModuleInterface::GetProviders

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 46 · prototype

```
bool IWebAPIEditorModuleInterface::GetProviders(TArray<TSharedRef<IWebAPIProviderInterface>> & OutProviders)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358374"></a>

## IWebAPIEditorModuleInterface::OnProvidersChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 49 · prototype

```
FOnWebAPIProvidersChanged & IWebAPIEditorModuleInterface::OnProvidersChanged()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358375"></a>

## IWebAPIEditorModuleInterface::AddCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 52 · prototype

```
bool IWebAPIEditorModuleInterface::AddCodeGenerator(FName InCodeGeneratorName,const TSubclassOf<UObject> & InCodeGenerator)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358376"></a>

## IWebAPIEditorModuleInterface::RemoveCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 55 · prototype

```
void IWebAPIEditorModuleInterface::RemoveCodeGenerator(FName InCodeGeneratorName)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358377"></a>

## IWebAPIEditorModuleInterface::GetCodeGenerator

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 58 · prototype

```
TScriptInterface<IWebAPICodeGeneratorInterface> IWebAPIEditorModuleInterface::GetCodeGenerator(FName InCodeGeneratorName)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358378"></a>

## IWebAPIEditorModuleInterface::GetCodeGenerators

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 61 · prototype

```
bool IWebAPIEditorModuleInterface::GetCodeGenerators(TArray<TScriptInterface<IWebAPICodeGeneratorInterface>> & OutCodeGenerators)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358379"></a>

## IWebAPIEditorModuleInterface::GetStaticTypeRegistry

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 64 · prototype

```
UWebAPIStaticTypeRegistry * IWebAPIEditorModuleInterface::GetStaticTypeRegistry() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358380"></a>

## IWebAPIEditorModuleInterface::DECLARE_EVENT_OneParam

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 66 · prototype

```
IWebAPIEditorModuleInterface::DECLARE_EVENT_OneParam(FUVEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 66–66

```
Объявляет событие. Аргументы объявления — (FUVEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-358381"></a>

## IWebAPIEditorModuleInterface::OnRegisterLayoutExtensions

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/IWebAPIEditorModule.h, строка 67 · prototype

```
FOnRegisterLayoutExtensions & IWebAPIEditorModuleInterface::OnRegisterLayoutExtensions()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-358382"></a>

## FWebAPITemplateString::FWebAPITemplateString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPICommon.h, строка 17 · prototype

```
FWebAPITemplateString::FWebAPITemplateString()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358383"></a>

## FWebAPITemplateString::FWebAPITemplateString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPICommon.h, строка 19 · function

```
FWebAPITemplateString::FWebAPITemplateString(FString && InString)
```

AST · строки 19–22

```
20 Инициализирует — : String(MoveTemp(InString))
21 Пустое тело функции.
```

<a id="sym-358384"></a>

## FWebAPITemplateString::PopulateTemplate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPICommon.h, строка 24 · prototype

```
FString FWebAPITemplateString::PopulateTemplate(const FStringFormatNamedArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-358385"></a>

## FWebAPITemplateString::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPICommon.h, строка 27 · prototype

```
bool FWebAPITemplateString::IsValid()
```

Комментарий исходника

```
Gets the validity of the template string.
```

<a id="sym-358386"></a>

## FWebAPITemplateString::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPICommon.h, строка 30 · prototype

```
bool FWebAPITemplateString::IsValid(const FStringFormatNamedArguments & InArgs)
```

Комментарий исходника

```
Gets the validity of the template string for the given named arguments.
```

<a id="sym-358387"></a>

## UWebAPIDefinition::UWebAPIDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 24 · prototype

```
UWebAPIDefinition::UWebAPIDefinition()
```

[Разбор связанной реализации](symbols-0359.md#sym-358010)

<a id="sym-358388"></a>

## UWebAPIDefinition::AddOrGetImportedDataCache

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 34 · prototype

```
UObject * UWebAPIDefinition::AddOrGetImportedDataCache(FName InKey,const TSubclassOf<UObject> & InDataCacheClass)
```

[Разбор связанной реализации](symbols-0359.md#sym-358012)

Комментарий исходника

```
Retrieves the custom data for the given key, or creates it if it doesn't exist.
```

<a id="sym-358389"></a>

## UWebAPIDefinition::AddOrGetImportedDataCache

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 37 · function

```
DataCacheType * UWebAPIDefinition::AddOrGetImportedDataCache(FName InKey)
```

AST · строки 37–41

```
39 Операция — static_assert(TIsDerivedFrom<DataCacheType, UObject>::IsDerived, "DataCacheType should derive from UObject");
40 Возвращает Cast<DataCacheType>(AddOrGetImportedDataCache(InKey, DataCacheType::StaticClass()))
```

<a id="sym-358390"></a>

## UWebAPIDefinition::GetCopyrightNotice

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 44 · prototype

```
FString UWebAPIDefinition::GetCopyrightNotice() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358013)

Комментарий исходника

```
Get the user-specified Copyright Notice, or from the Project Settings if unspecified.
```

<a id="sym-358391"></a>

## UWebAPIDefinition::GetProviderSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 47 · prototype

```
const FWebAPIProviderSettings & UWebAPIDefinition::GetProviderSettings() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358014)

Комментарий исходника

```
Settings for the WebAPI provider.
```

<a id="sym-358392"></a>

## UWebAPIDefinition::GetProviderSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 50 · prototype

```
FWebAPIProviderSettings & UWebAPIDefinition::GetProviderSettings()
```

[Разбор связанной реализации](symbols-0359.md#sym-358015)

Комментарий исходника

```
Settings for the WebAPI provider.
```

<a id="sym-358393"></a>

## UWebAPIDefinition::GetGeneratorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 53 · prototype

```
const FWebAPICodeGeneratorSettings & UWebAPIDefinition::GetGeneratorSettings() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358016)

Комментарий исходника

```
Settings for the code generation.
```

<a id="sym-358394"></a>

## UWebAPIDefinition::GetGeneratorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 56 · prototype

```
FWebAPICodeGeneratorSettings & UWebAPIDefinition::GetGeneratorSettings()
```

[Разбор связанной реализации](symbols-0359.md#sym-358017)

Комментарий исходника

```
Settings for the code generation.
```

<a id="sym-358395"></a>

## UWebAPIDefinition::GetWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 58 · prototype

```
UWebAPISchema * UWebAPIDefinition::GetWebAPISchema()
```

[Разбор связанной реализации](symbols-0359.md#sym-358018)

<a id="sym-358396"></a>

## UWebAPIDefinition::GetWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 59 · prototype

```
const UWebAPISchema * UWebAPIDefinition::GetWebAPISchema() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358019)

<a id="sym-358397"></a>

## UWebAPIDefinition::GetMessageLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 60 · prototype

```
const TSharedPtr<FWebAPIMessageLog> & UWebAPIDefinition::GetMessageLog() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358020)

<a id="sym-358398"></a>

## UWebAPIDefinition::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 66 · prototype

```
EDataValidationResult UWebAPIDefinition::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358021)

Комментарий исходника

```
@return		Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-358399"></a>

## UWebAPIDefinition::OnNamespaceChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIDefinition.h, строка 93 · prototype

```
void UWebAPIDefinition::OnNamespaceChanged(const FString & InNewNamespace)
```

[Разбор связанной реализации](symbols-0359.md#sym-358022)

<a id="sym-358400"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebAPIEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-358401"></a>

## UWebAPIEditorSettings::GetContainerName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSettings.h, строка 21 · function

```
FName UWebAPIEditorSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FName("Project")
```

<a id="sym-358402"></a>

## UWebAPIEditorSettings::GetCategoryName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSettings.h, строка 22 · function

```
FName UWebAPIEditorSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FName("Plugins")
```

<a id="sym-358403"></a>

## UWebAPIEditorSettings::GetGeneratorClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSettings.h, строка 24 · prototype

```
TScriptInterface<class IWebAPICodeGeneratorInterface> UWebAPIEditorSettings::GetGeneratorClass() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358056)

<a id="sym-358404"></a>

## UWebAPIEditorSubsystem::UWebAPIEditorSubsystem

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 22 · prototype

```
UWebAPIEditorSubsystem::UWebAPIEditorSubsystem()
```

[Разбор связанной реализации](symbols-0359.md#sym-358066)

<a id="sym-358405"></a>

## UWebAPIEditorSubsystem::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 24 · prototype

```
void UWebAPIEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0359.md#sym-358067)

<a id="sym-358406"></a>

## UWebAPIEditorSubsystem::Deinitialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 25 · prototype

```
void UWebAPIEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0359.md#sym-358068)

<a id="sym-358407"></a>

## UWebAPIEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 32 · prototype

```
UWebAPIEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWebAPIDefinitionPreImport,UWebAPIDefinition *)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebAPIDefinitionPreImport,UWebAPIDefinition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-358408"></a>

## UWebAPIEditorSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 41 · prototype

```
UWebAPIEditorSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWebAPIDefinitionPostImport,bool,FName,UWebAPIDefinition *)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebAPIDefinitionPostImport,bool,FName,UWebAPIDefinition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-358409"></a>

## UWebAPIEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 46 · prototype

```
UWebAPIEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnModuleCreated,FString)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModuleCreated,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-358410"></a>

## UWebAPIEditorSubsystem::OnDefinitionPreImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 48 · prototype

```
FOnWebAPIDefinitionPreImport & UWebAPIEditorSubsystem::OnDefinitionPreImport()
```

[Разбор связанной реализации](symbols-0359.md#sym-358069)

<a id="sym-358411"></a>

## UWebAPIEditorSubsystem::OnDefinitionPostImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 49 · prototype

```
FOnWebAPIDefinitionPostImport & UWebAPIEditorSubsystem::OnDefinitionPostImport()
```

[Разбор связанной реализации](symbols-0359.md#sym-358070)

<a id="sym-358412"></a>

## UWebAPIEditorSubsystem::OnModuleCreated

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 50 · prototype

```
FOnModuleCreated & UWebAPIEditorSubsystem::OnModuleCreated()
```

[Разбор связанной реализации](symbols-0359.md#sym-358071)

<a id="sym-358413"></a>

## UWebAPIEditorSubsystem::HandleDefinitionPreImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 57 · prototype

```
void UWebAPIEditorSubsystem::HandleDefinitionPreImport(UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0359.md#sym-358072)

<a id="sym-358414"></a>

## UWebAPIEditorSubsystem::HandleDefinitionPostImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorSubsystem.h, строка 58 · prototype

```
void UWebAPIEditorSubsystem::HandleDefinitionPostImport(bool bInImportSuccessful,FName InFactoryName,UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0359.md#sym-358073)

<a id="sym-358415"></a>

## UE::WebAPI::FWebAPIStringUtilities::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 15 · prototype

```
TSharedRef<FWebAPIStringUtilities> UE::WebAPI::FWebAPIStringUtilities::Get()
```

[Разбор связанной реализации](symbols-0359.md#sym-358075)

Комментарий исходника

```
Get the singleton instance.
```

<a id="sym-358416"></a>

## UE::WebAPI::FWebAPIStringUtilities::ToPascalCase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 18 · prototype

```
FString UE::WebAPI::FWebAPIStringUtilities::ToPascalCase(FStringView InString)
```

[Разбор связанной реализации](symbols-0359.md#sym-358076)

Комментарий исходника

```
Converts the input string to PascalCase. The result may still contain characters illegal for a member name.
```

<a id="sym-358417"></a>

## UE::WebAPI::FWebAPIStringUtilities::ToInitials

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 21 · prototype

```
FString UE::WebAPI::FWebAPIStringUtilities::ToInitials(FStringView InString)
```

[Разбор связанной реализации](symbols-0359.md#sym-358077)

Комментарий исходника

```
Converts the input string to its initials.
```

<a id="sym-358418"></a>

## UE::WebAPI::FWebAPIStringUtilities::MakeValidMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 24 · prototype

```
FString UE::WebAPI::FWebAPIStringUtilities::MakeValidMemberName(FStringView InString,const FString & InPrefix={}) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358078)

Комментарий исходника

```
Makes the input string valid for use as a member name, ie. no reserved characters. Provide an optional prefix to apply to invalid names (ie. start with a number).
```

<a id="sym-358419"></a>

## UE::WebAPI::FWebAPIStringUtilities::FWebAPIStringUtilities

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 32 · prototype

```
UE::WebAPI::FWebAPIStringUtilities::FWebAPIStringUtilities()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358420"></a>

## UE::WebAPI::FWebAPIEditorUtilities::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 39 · prototype

```
TSharedRef<FWebAPIEditorUtilities> UE::WebAPI::FWebAPIEditorUtilities::Get()
```

[Разбор связанной реализации](symbols-0359.md#sym-358079)

Комментарий исходника

```
Get the singleton instance.
```

<a id="sym-358421"></a>

## UE::WebAPI::FWebAPIEditorUtilities::GetHeadersForClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 42 · prototype

```
bool UE::WebAPI::FWebAPIEditorUtilities::GetHeadersForClass(const TSubclassOf<UObject> & InClass,TArray<FString> & OutHeaders)
```

[Разбор связанной реализации](symbols-0359.md#sym-358080)

Комментарий исходника

```
Get all required headers to reference the provided class.
```

<a id="sym-358422"></a>

## UE::WebAPI::FWebAPIEditorUtilities::GetModulesForClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 45 · prototype

```
bool UE::WebAPI::FWebAPIEditorUtilities::GetModulesForClass(const TSubclassOf<UObject> & InClass,TArray<FString> & OutModules)
```

[Разбор связанной реализации](symbols-0359.md#sym-358081)

Комментарий исходника

```
Get all required modules to reference the provided class.
```

<a id="sym-358423"></a>

## UE::WebAPI::FWebAPIEditorUtilities::FWebAPIEditorUtilities

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIEditorUtilities.h, строка 51 · prototype

```
UE::WebAPI::FWebAPIEditorUtilities::FWebAPIEditorUtilities()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358424"></a>

## UE::Json::Concepts::CNumerical::Requires

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 20 · prototype

```
decltype(std::is_same_v<typename TNumericLimits<T>::NumericType,T> &&!std::is_same_v<T,bool>) UE::Json::Concepts::CNumerical::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-358425"></a>

## UE::Json::Concepts::CFromJsonable::Requires

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 29 · prototype

```
decltype(Val.FromJson (Arg)) UE::Json::Concepts::CFromJsonable::Requires(T & Val,const TSharedRef<FJsonObject> & Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-358426"></a>

## UE::Json::Concepts::CMap::Requires

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 38 · prototype

```
decltype(MapPtr=Ptr) UE::Json::Concepts::CMap::Requires(const TMap<typename T::KeyType,typename T::ValueType> * MapPtr,T * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-358427"></a>

## UE::Json::TJsonReference::TJsonReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 89 · function

```
UE::Json::TJsonReference::TJsonReference()
```

AST · строки 89–92

```
90 Инициализирует — : Object(nullptr)
91 Пустое тело функции.
```

<a id="sym-358428"></a>

## UE::Json::TJsonReference::ResolveDeferred

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 95 · function

```
void UE::Json::TJsonReference::ResolveDeferred(const FString & InJsonPath)
```

AST · строки 95–99

```
97 Записывает в bHasPendingResolve значение true
98 Записывает в Path значение InJsonPath
```

<a id="sym-358429"></a>

## UE::Json::TJsonReference::TryResolve

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 102 · function

```
bool UE::Json::TJsonReference::TryResolve(const TSharedRef<FJsonObject> & InRootObject,const TFunctionRef<ObjectType (TSharedRef<FJsonObject> &)> & InSetter)
```

AST · строки 102–126

```
105 Если (!bHasPendingResolve)
107   Возвращает Object.IsValid()
110 Объявляет — TArray<FString> PathSegments;
111 Вызывает GetPathSegments(PathSegments)
112 Вызывает PathSegments.RemoveAt(0)
114 Объявляет — const TSharedPtr<FJsonObject> RootObject = InRootObject;
115 Объявляет — const TSharedPtr<FJsonObject>* SubObject = &RootObject;
116 Перебор — for(const FString& PathSegment : PathSegments)
118   Если (!(*SubObject)->TryGetObjectField(PathSegment, SubObject))
120     Возвращает false
124 Записывает в Object значение MoveTemp(InSetter(SubObject->ToSharedRef()))
125 Возвращает Object.IsValid()
```

<a id="sym-358430"></a>

## UE::Json::TJsonReference::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 129 · function

```
ObjectType * UE::Json::TJsonReference::Get()
```

AST · строки 129–137

```
131 Если (!Object.IsValid())
133   Записывает в Object значение MakeShared<ObjectType, Mode>()
136 Возвращает Object.Get()
```

<a id="sym-358431"></a>

## UE::Json::TJsonReference::GetShared

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 140 · function

```
TSharedPtr<ObjectType> UE::Json::TJsonReference::GetShared()
```

AST · строки 140–148

```
142 Если (!Object.IsValid())
144   Записывает в Object значение MakeShared<ObjectType, Mode>()
147 Возвращает Object
```

<a id="sym-358432"></a>

## UE::Json::TJsonReference::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 151 · function

```
ObjectType * UE::Json::TJsonReference::Get() const
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает Object.Get()
```

<a id="sym-358433"></a>

## UE::Json::TJsonReference::GetShared

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 157 · function

```
TSharedPtr<ObjectType> UE::Json::TJsonReference::GetShared() const
```

AST · строки 157–160

```
159 Возвращает Object
```

<a id="sym-358434"></a>

## UE::Json::TJsonReference::Set

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 163 · function

```
bool UE::Json::TJsonReference::Set(ObjectType && InObject)
```

AST · строки 163–173

```
165 Если (Object.IsValid())
167   Возвращает false
170 Записывает в bHasPendingResolve значение false
171 Записывает в Object значение MoveTemp(InObject)
172 Возвращает true
```

<a id="sym-358435"></a>

## UE::Json::TJsonReference::Set

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 176 · function

```
bool UE::Json::TJsonReference::Set(TSharedPtr<ObjectType> && InObject)
```

AST · строки 176–186

```
178 Если (Object.IsValid())
180   Возвращает false
183 Записывает в bHasPendingResolve значение false
184 Записывает в Object значение MoveTemp(InObject)
185 Возвращает true
```

<a id="sym-358436"></a>

## UE::Json::TJsonReference::Set

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 189 · function

```
bool UE::Json::TJsonReference::Set(const TSharedPtr<ObjectType> & InObject)
```

AST · строки 189–199

```
191 Если (Object.IsValid())
193   Возвращает false
196 Записывает в bHasPendingResolve значение false
197 Записывает в Object значение InObject
198 Возвращает true
```

<a id="sym-358437"></a>

## UE::Json::TJsonReference::IsSet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 202 · function

```
bool UE::Json::TJsonReference::IsSet() const
```

Возвращает результат Object.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает Object.IsValid()
```

<a id="sym-358438"></a>

## UE::Json::TJsonReference::operator bool

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 208 · function

```
UE::Json::TJsonReference::operator bool() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

Границы Ctags · строки 208–211

```
210 Возвращает Object != nullptr
```

<a id="sym-358439"></a>

## UE::Json::TJsonReference::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 214 · function

```
bool UE::Json::TJsonReference::IsValid() const
```

AST · строки 214–214

```
214 Возвращает Object != nullptr || bHasPendingResolve
```

<a id="sym-358440"></a>

## UE::Json::TJsonReference::operator *

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 217 · function

```
ObjectType & UE::Json::TJsonReference::operator *() const
```

Границы Ctags · строки 217–221

```
219 Вызывает check(IsValid())
220 Возвращает *Object
```

<a id="sym-358441"></a>

## UE::Json::TJsonReference::operator ->

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 224 · function

```
ObjectType * UE::Json::TJsonReference::operator ->() const
```

AST · строки 224–228

```
226 Вызывает check(IsValid())
227 Возвращает Get()
```

<a id="sym-358442"></a>

## UE::Json::TJsonReference::GetPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 230 · function

```
const FString & UE::Json::TJsonReference::GetPath() const
```

Границы Ctags · строки 230–233

```
232 Возвращает Path
```

<a id="sym-358443"></a>

## UE::Json::TJsonReference::GetPathSegments

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 236 · function

```
bool UE::Json::TJsonReference::GetPathSegments(TArray<FString> & OutSegments) const
```

AST · строки 236–239

```
238 Возвращает Path.ParseIntoArray(OutSegments, TEXT("/")) > 0
```

<a id="sym-358444"></a>

## UE::Json::TJsonReference::GetLastPathSegment

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 241 · function

```
FString UE::Json::TJsonReference::GetLastPathSegment() const
```

AST · строки 241–249

```
243 Объявляет — TArray<FString> PathSegments;
244 Если (GetPathSegments(PathSegments))
246   Возвращает PathSegments.Last()
248 Возвращает TEXT("")
```

<a id="sym-358445"></a>

## UE::Json::As

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 265 · function

```
TEnableIf<TypeTraits::TIsNumeric_V<ValueType>,void>::Type UE::Json::As(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 265–268

```
267 Записывает в OutValue значение InJsonValue->AsNumber()
```

<a id="sym-358446"></a>

## UE::Json::As

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 273 · function

```
TEnableIf<TypeTraits::TIsStringLike<ValueType>::Value,void>::Type UE::Json::As(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 273–276

```
275 Записывает в OutValue значение InJsonValue->AsString()
```

<a id="sym-358447"></a>

## UE::Json::As

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 281 · function

```
TEnableIf<std::is_same_v<ValueType,bool>,void>::Type UE::Json::As(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 281–284

```
283 Записывает в OutValue значение InJsonValue->AsBool()
```

<a id="sym-358448"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 289 · prototype

```
TEnableIf<TypeTraits::TIsNumeric_V<ValueType>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358500)

<a id="sym-358449"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 293 · prototype

```
TEnableIf<TypeTraits::TIsNumeric_V<ValueType>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358501)

<a id="sym-358450"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 298 · prototype

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,EnumType & OutValue,const TMap<FString,EnumType> & InNameToValue={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358502)

<a id="sym-358451"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 302 · prototype

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,EnumType & OutValue,const TMap<FString,EnumType> & InNameToValue={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358503)

<a id="sym-358452"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 307 · prototype

```
TEnableIf<TypeTraits::TIsStringLike<ValueType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 99](symbols-0359.md#sym-358503) · [строка 218](symbols-0359.md#sym-358513) · [строка 268](symbols-0359.md#sym-358517) · [строка 298](symbols-0359.md#sym-358519)

<a id="sym-358453"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 311 · prototype

```
TEnableIf<TypeTraits::TIsStringLike<ValueType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-358454"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 316 · prototype

```
TEnableIf<std::is_same_v<ValueType,bool>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358508)

<a id="sym-358455"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 320 · prototype

```
TEnableIf<std::is_same_v<ValueType,bool>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358509)

<a id="sym-358456"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 325 · prototype

```
TEnableIf<TIsTArray_V<ContainerType>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ContainerType & OutValues)
```

[Разбор связанной реализации](symbols-0359.md#sym-358510)

<a id="sym-358457"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 329 · prototype

```
TEnableIf<TIsTArray_V<ContainerType>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ContainerType & OutValues)
```

[Разбор связанной реализации](symbols-0359.md#sym-358511)

<a id="sym-358458"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 334 · prototype

```
TEnableIf<TypeTraits::TIsStringLike<KeyType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TMap<KeyType,ValueType> & OutValues)
```

[Разбор связанной реализации](symbols-0359.md#sym-358512)

<a id="sym-358459"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 338 · prototype

```
TEnableIf<TypeTraits::TIsStringLike<KeyType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TMap<KeyType,ValueType> & OutValues)
```

[Разбор связанной реализации](symbols-0359.md#sym-358513)

<a id="sym-358460"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 342 · prototype

```
TEnableIf<TIsTMap<MapType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,MapType & OutValues)
```

[Разбор связанной реализации](symbols-0359.md#sym-358514)

<a id="sym-358461"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 346 · prototype

```
TEnableIf<TIsTMap<MapType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,MapType & OutValues)
```

[Разбор связанной реализации](symbols-0359.md#sym-358515)

<a id="sym-358462"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 353 · prototype

```
TEnableIf<!TypeTraits::TIsDerivedFromMap_V<ValueType> && TypeTraits::THasFromJson_V<ValueType>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358520)

<a id="sym-358463"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 359 · prototype

```
TEnableIf<!TypeTraits::TIsDerivedFromMap_V<ValueType> && TypeTraits::THasFromJson_V<ValueType>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358521)

<a id="sym-358464"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 363 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TVariant<ValueTypes...> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358543)

Комментарий исходника

```
Variant
```

<a id="sym-358465"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 366 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TVariant<ValueTypes...> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358544)

<a id="sym-358466"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 370 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TUniqueObj<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358524)

Комментарий исходника

```
UniqueObj
```

<a id="sym-358467"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 373 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TUniqueObj<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358525)

<a id="sym-358468"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 377 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TJsonReference<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358526)

Комментарий исходника

```
TJsonReference
```

<a id="sym-358469"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 380 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TJsonReference<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358527)

<a id="sym-358470"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 384 · prototype

```
TEnableIf<std::is_same_v<ValueType,TJsonReference<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358528)

<a id="sym-358471"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 388 · prototype

```
TEnableIf<std::is_same_v<ValueType,TJsonReference<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358529)

<a id="sym-358472"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 395 · prototype

```
TEnableIf<!TypeTraits::TIsDerivedFromMap_V<ValueType> && TypeTraits::THasFromJson_V<ValueType>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358520)

<a id="sym-358473"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 401 · prototype

```
TEnableIf<!TypeTraits::TIsDerivedFromMap_V<ValueType> && TypeTraits::THasFromJson_V<ValueType>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358521)

<a id="sym-358474"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 413 · prototype

```
UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358522)

<a id="sym-358475"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 425 · prototype

```
UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358523)

<a id="sym-358476"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 429 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TUniqueObj<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358524)

Комментарий исходника

```
UniqueObj
```

<a id="sym-358477"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 432 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TUniqueObj<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358525)

<a id="sym-358478"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 436 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TSharedPtr<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358530)

Комментарий исходника

```
SharedPtr
```

<a id="sym-358479"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 439 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TSharedPtr<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358531)

<a id="sym-358480"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 443 · prototype

```
TEnableIf<std::is_same_v<ValueType,TSharedPtr<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358532)

<a id="sym-358481"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 447 · prototype

```
TEnableIf<std::is_same_v<ValueType,TSharedPtr<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358533)

<a id="sym-358482"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 451 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TSharedRef<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358534)

Комментарий исходника

```
SharedRef
```

<a id="sym-358483"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 454 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TSharedRef<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358535)

<a id="sym-358484"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 459 · prototype

```
TEnableIf<!TIsEnumClass<ValueType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358516)

<a id="sym-358485"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 463 · prototype

```
TEnableIf<!TIsEnumClass<ValueType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<ValueType> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358517)

<a id="sym-358486"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 468 · prototype

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<EnumType> & OutValue,const TMap<FString,EnumType> & InNameToValue={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358518)

<a id="sym-358487"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 472 · prototype

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<EnumType> & OutValue,const TMap<FString,EnumType> & InNameToValue={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358519)

<a id="sym-358488"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 476 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<TUniqueObj<ValueType>> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358536)

Комментарий исходника

```
Optional UniqueObj
```

<a id="sym-358489"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 479 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<TUniqueObj<ValueType>> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358537)

<a id="sym-358490"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 483 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<TSharedRef<ValueType>> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358538)

Комментарий исходника

```
Optional SharedRef
```

<a id="sym-358491"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 486 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<TSharedRef<ValueType>> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358539)

<a id="sym-358492"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 490 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358540)

Комментарий исходника

```
JsonObject
```

<a id="sym-358493"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 493 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TSharedPtr<FJsonObject> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358541)

<a id="sym-358494"></a>

## UE::Json::FVariantValueVisitor::FVariantValueVisitor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 498 · function

```
UE::Json::FVariantValueVisitor::FVariantValueVisitor(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 498–501

```
499 Инициализирует — : JsonValue(InJsonValue)
500 Пустое тело функции.
```

<a id="sym-358495"></a>

## UE::Json::FVariantValueVisitor::operator ()

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 504 · function

```
bool UE::Json::FVariantValueVisitor::operator ()(ValueType & OutValue)
```

AST · строки 504–514

```
506 Объявляет — ValueType TempValue;
507 Если (UE::Json::TryGet(JsonValue, TempValue))
509   Записывает в OutValue значение MoveTemp(TempValue)
510   Возвращает true
513 Возвращает false
```

<a id="sym-358496"></a>

## UE::Json::FVariantObjectVisitor::FVariantObjectVisitor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 521 · function

```
UE::Json::FVariantObjectVisitor::FVariantObjectVisitor(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName)
```

AST · строки 521–525

```
522 Инициализирует — : JsonObject(InJsonObject) , FieldName(InFieldName)
524 Пустое тело функции.
```

<a id="sym-358497"></a>

## UE::Json::FVariantObjectVisitor::operator ()

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 528 · function

```
bool UE::Json::FVariantObjectVisitor::operator ()(ValueType & OutValue)
```

AST · строки 528–536

```
530 Если (UE::Json::TryGetField(JsonObject, FieldName, OutValue))
532   Возвращает true
535 Возвращает false
```

<a id="sym-358498"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 543 · prototype

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TVariant<ValueTypes...> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358543)

<a id="sym-358499"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.h, строка 546 · prototype

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TVariant<ValueTypes...> & OutValue)
```

[Разбор связанной реализации](symbols-0359.md#sym-358544)

<a id="sym-358500"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 15 · function

```
TEnableIf<TypeTraits::TIsNumeric_V<ValueType>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

Возвращает результат InJsonValue->TryGetNumber с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает InJsonValue->TryGetNumber(OutValue)
```

<a id="sym-358501"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 22 · function

```
TEnableIf<TypeTraits::TIsNumeric_V<ValueType>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

Возвращает результат InJsonObject->TryGetNumberField с аргументами InFieldName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает InJsonObject->TryGetNumberField(InFieldName, OutValue)
```

<a id="sym-358502"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 30 · function

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,EnumType & OutValue,const TMap<FString,EnumType> & InNameToValue)
```

AST · строки 30–87

```
35 Объявляет — bool bResult = false;
38 Если (InJsonValue->Type != EJson::Boolean)
41   Объявляет — uint8 IntValue;
42   Записывает в bResult значение InJsonValue->TryGetNumber(IntValue)
43   Если (bResult)
45     Записывает в OutValue значение StaticCast<EnumType>(IntValue)
47   Иначе
49     Объявляет — static const UEnum* TypeEnum = nullptr;
51     Если (TIsUEnumClass<EnumType>::Value)
53       Записывает в TypeEnum значение StaticEnum<EnumType>()
56     Если (!TypeEnum && InNameToValue.IsEmpty())
59       Возвращает bResult
62     Объявляет — FString StrValue;
63     Записывает в bResult значение InJsonValue->TryGetString(StrValue)
64     Если (bResult)
66       Если (TypeEnum)
68         Если (int64 EnumValue = TypeEnum->GetValueByNameString(StrValue); EnumValue != INDEX_NONE)
71           Записывает в OutValue значение StaticCast<EnumType>(EnumValue)
74       Иначе
74         Если (const EnumType* NameToValue = InNameToValue.Find(StrValue))
76           Записывает в OutValue значение *NameToValue
78         Иначе
81           Записывает в bResult значение false
86 Возвращает bResult
```

<a id="sym-358503"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 91 · function

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,EnumType & OutValue,const TMap<FString,EnumType> & InNameToValue)
```

AST · строки 91–102

```
97 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
99   Возвращает TryGet(JsonField, OutValue, InNameToValue)
101 Возвращает false
```

<a id="sym-358504"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 106 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,FString & OutValue)
```

Возвращает результат InJsonValue->TryGetString с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает InJsonValue->TryGetString(OutValue)
```

<a id="sym-358505"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 112 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,FString & OutValue)
```

Возвращает результат InJsonObject->TryGetStringField с аргументами InFieldName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает InJsonObject->TryGetStringField(InFieldName, OutValue)
```

<a id="sym-358506"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 119 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,FText & OutValue)
```

AST · строки 119–128

```
121 Объявляет — FString StrValue;
122 Если (InJsonValue->TryGetString(StrValue))
124   Записывает в OutValue значение FText::FromString(StrValue)
125   Возвращает true
127 Возвращает false
```

<a id="sym-358507"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 131 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,FText & OutValue)
```

AST · строки 131–140

```
133 Объявляет — FString StrValue;
134 Если (InJsonObject->TryGetStringField(InFieldName, StrValue))
136   Записывает в OutValue значение FText::FromString(StrValue)
137   Возвращает true
139 Возвращает false
```

<a id="sym-358508"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 145 · function

```
TEnableIf<std::is_same_v<ValueType,bool>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

Возвращает результат InJsonValue->TryGetBool с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает InJsonValue->TryGetBool(OutValue)
```

<a id="sym-358509"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 152 · function

```
TEnableIf<std::is_same_v<ValueType,bool>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

Возвращает результат InJsonObject->TryGetBoolField с аргументами InFieldName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает InJsonObject->TryGetBoolField(InFieldName, OutValue)
```

<a id="sym-358510"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 160 · function

```
TEnableIf<TIsTArray_V<ContainerType>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ContainerType & OutValues)
```

AST · строки 160–179

```
162 Операция — using ValueType = typename ContainerType::ElementType;
163 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Values = nullptr;
164 Если (InJsonValue->TryGetArray(Values))
166   Объявляет — bool bSuccess = true;
167   Если (Values->Num() > 0)
169     Вызывает OutValues.Reserve(Values->Num())
170     Перебор — for(const TSharedPtr<FJsonValue>& JsonValue : *Values)
172       Объявляет — ValueType& Value = OutValues.Emplace_GetRef();
173       Обновляет bSuccess операцией &= с TryGet(JsonValue, Value)
176   Возвращает bSuccess
178 Возвращает false
```

<a id="sym-358511"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 183 · function

```
TEnableIf<TIsTArray_V<ContainerType>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ContainerType & OutValues)
```

AST · строки 183–191

```
185 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
187   Операция — using ValueType = typename ContainerType::ElementType;
188   Возвращает TryGet<ContainerType>(JsonField, OutValues)
190 Возвращает false
```

<a id="sym-358512"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 196 · function

```
TEnableIf<TypeTraits::TIsStringLike<KeyType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TMap<KeyType,ValueType> & OutValues)
```

AST · строки 196–210

```
198 Объявляет — const TSharedPtr<FJsonObject>* JsonObject = nullptr;
199 Если (InJsonValue->TryGetObject(JsonObject))
201   Вызывает OutValues.Reserve(JsonObject->Get()->Values.Num())
202   Перебор — for(TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue, ESPMode::ThreadSafe>>& FieldValuePair : JsonObject->Get()->Values)
204     Объявляет — ValueType& ItemValue = OutValues.Emplace(MoveTemp(FieldValuePair.Key));
205     Вызывает TryGet(FieldValuePair.Value, ItemValue)
207   Возвращает true
209 Возвращает false
```

<a id="sym-358513"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 214 · function

```
TEnableIf<TypeTraits::TIsStringLike<KeyType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TMap<KeyType,ValueType> & OutValues)
```

AST · строки 214–221

```
216 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
218   Возвращает TryGet(JsonField, OutValues)
220 Возвращает false
```

<a id="sym-358514"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 225 · function

```
TEnableIf<TIsTMap<MapType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,MapType & OutValues)
```

AST · строки 225–231

```
227 Операция — using KeyType = typename MapType::KeyType;
228 Операция — using ValueType = typename MapType::ValueType;
230 Возвращает TryGet<KeyType, ValueType>(InJsonValue, OutValues)
```

<a id="sym-358515"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 235 · function

```
TEnableIf<TIsTMap<MapType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,MapType & OutValues)
```

AST · строки 235–241

```
237 Операция — using KeyType = typename MapType::KeyType;
238 Операция — using ValueType = typename MapType::ValueType;
240 Возвращает TryGetField<KeyType, ValueType>(InJsonObject, InFieldName, OutValues)
```

<a id="sym-358516"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 246 · function

```
TEnableIf<!TIsEnumClass<ValueType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<ValueType> & OutValue)
```

AST · строки 246–255

```
248 Объявляет — ValueType Value;
249 Если (TryGet<ValueType>(InJsonValue, Value))
251   Записывает в OutValue значение Value
252   Возвращает true
254 Возвращает true
```

<a id="sym-358517"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 259 · function

```
TEnableIf<!TIsEnumClass<ValueType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<ValueType> & OutValue)
```

AST · строки 259–271

```
261 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
264   Если (!OutValue.IsSet())
266     Записывает в OutValue значение ValueType{}
268   Возвращает TryGet(JsonField, OutValue)
270 Возвращает true
```

<a id="sym-358518"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 276 · function

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<EnumType> & OutValue,const TMap<FString,EnumType> & InNameToValue)
```

AST · строки 276–285

```
278 Объявляет — EnumType Value;
279 Если (TryGet<TDecay<EnumType>>(InJsonValue, Value, InNameToValue))
281   Записывает в OutValue значение Value
282   Возвращает true
284 Возвращает true
```

<a id="sym-358519"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 289 · function

```
TEnableIf<TIsEnumClass<EnumType>::Value,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<EnumType> & OutValue,const TMap<FString,EnumType> & InNameToValue)
```

AST · строки 289–301

```
291 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
293   Если (!OutValue.IsSet())
295     Записывает в OutValue значение EnumType{}
298   Возвращает TryGet(JsonField, OutValue.GetValue(), InNameToValue)
300 Возвращает true
```

<a id="sym-358520"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 308 · function

```
TEnableIf<!TypeTraits::TIsDerivedFromMap_V<ValueType> && TypeTraits::THasFromJson_V<ValueType>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 308–316

```
310 Объявляет — const TSharedPtr<FJsonObject>* Value;
311 Если (InJsonValue->TryGetObject(Value))
313   Возвращает OutValue.FromJson(Value->ToSharedRef())
315 Возвращает false
```

<a id="sym-358521"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 322 · function

```
TEnableIf<!TypeTraits::TIsDerivedFromMap_V<ValueType> && TypeTraits::THasFromJson_V<ValueType>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

AST · строки 322–329

```
324 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
326   Возвращает TryGet(JsonField, OutValue)
328 Возвращает false
```

<a id="sym-358522"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 341 · function

```
UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 341–345

```
343 Операция — static_assert(TypeTraits::THasFromJson_V<ValueType>, "ValueType must implement FromJson");
344 Возвращает false
```

<a id="sym-358523"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 356 · function

```
UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

AST · строки 356–360

```
358 Операция — static_assert(TypeTraits::THasFromJson_V<ValueType>, "ValueType must implement FromJson");
359 Возвращает false
```

<a id="sym-358524"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 364 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TUniqueObj<ValueType> & OutValue)
```

AST · строки 364–367

```
366 Возвращает Json::TryGet(InJsonValue, OutValue.Get())
```

<a id="sym-358525"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 370 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TUniqueObj<ValueType> & OutValue)
```

AST · строки 370–377

```
372 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
374   Возвращает TryGet(JsonField, OutValue.Get())
376 Возвращает false
```

<a id="sym-358526"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 381 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TJsonReference<ValueType> & OutValue)
```

AST · строки 381–394

```
383 Объявляет — const TSharedPtr<FJsonObject>* JsonObject = nullptr;
384 Если (InJsonValue->TryGetObject(JsonObject))
386   Объявляет — FString ReferencePath;
387   Если (JsonObject->Get()->TryGetStringField(TEXT("$ref"), ReferencePath))
389     Вызывает OutValue.ResolveDeferred(ReferencePath)
390     Возвращает true
393 Возвращает Json::TryGet(InJsonValue, *OutValue.Get())
```

<a id="sym-358527"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 397 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TJsonReference<ValueType> & OutValue)
```

AST · строки 397–404

```
399 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
401   Возвращает TryGet(JsonField, OutValue)
403 Возвращает false
```

<a id="sym-358528"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 408 · function

```
TEnableIf<std::is_same_v<ValueType,TJsonReference<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 408–411

```
410 Возвращает TryGet<typename ValueType::ElementType>(InJsonValue, OutValue)
```

<a id="sym-358529"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 415 · function

```
TEnableIf<std::is_same_v<ValueType,TJsonReference<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

AST · строки 415–418

```
417 Возвращает TryGet<typename ValueType::ElementType>(InJsonObject, InFieldName, OutValue)
```

<a id="sym-358530"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 422 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TSharedPtr<ValueType> & OutValue)
```

AST · строки 422–436

```
424 Если (InJsonValue->IsNull())
426   Возвращает true
430 Если (!OutValue.IsValid())
432   Записывает в OutValue значение MakeShared<ValueType>()
435 Возвращает Json::TryGet(InJsonValue, *OutValue.Get())
```

<a id="sym-358531"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 439 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TSharedPtr<ValueType> & OutValue)
```

AST · строки 439–446

```
441 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
443   Возвращает TryGet<ValueType>(JsonField, OutValue)
445 Возвращает false
```

<a id="sym-358532"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 450 · function

```
TEnableIf<std::is_same_v<ValueType,TSharedPtr<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 450–453

```
452 Возвращает TryGet<typename ValueType::ElementType>(InJsonValue, OutValue)
```

<a id="sym-358533"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 457 · function

```
TEnableIf<std::is_same_v<ValueType,TSharedPtr<typename ValueType::ElementType>>,bool>::Type UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,ValueType & OutValue)
```

AST · строки 457–460

```
459 Возвращает TryGet<typename ValueType::ElementType>(InJsonObject, InFieldName, OutValue)
```

<a id="sym-358534"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 464 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TSharedRef<ValueType> & OutValue)
```

AST · строки 464–467

```
466 Возвращает Json::TryGet(InJsonValue, OutValue.Get())
```

<a id="sym-358535"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 470 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TSharedRef<ValueType> & OutValue)
```

AST · строки 470–477

```
472 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
474   Возвращает TryGet(JsonField, OutValue)
476 Возвращает false
```

<a id="sym-358536"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 481 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<TUniqueObj<ValueType>> & OutValue)
```

AST · строки 481–503

```
483 Если (OutValue.IsSet())
485   Объявляет — TUniqueObj<ValueType>& Value = OutValue.GetValue();
486   Если (TryGet(InJsonValue, OutValue.GetValue()))
488     Записывает в OutValue значение Value
489     Возвращает true
492 Иначе
494   Объявляет — TUniqueObj<ValueType> Value;
495   Если (TryGet(InJsonValue, Value))
497     Записывает в OutValue значение Value
498     Возвращает true
502 Возвращает true
```

<a id="sym-358537"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 506 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<TUniqueObj<ValueType>> & OutValue)
```

AST · строки 506–513

```
508 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
510   Возвращает TryGet(JsonField, OutValue)
512 Возвращает true
```

<a id="sym-358538"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 517 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TOptional<TSharedRef<ValueType>> & OutValue)
```

AST · строки 517–526

```
519 Объявляет — TSharedRef<ValueType> Value = MakeShared<ValueType>();
520 Если (TryGet(InJsonValue, Value))
522   Записывает в OutValue значение Value
523   Возвращает true
525 Возвращает true
```

<a id="sym-358539"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 529 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TOptional<TSharedRef<ValueType>> & OutValue)
```

AST · строки 529–536

```
531 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
533   Возвращает TryGet(JsonField, OutValue)
535 Возвращает true
```

<a id="sym-358540"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 540 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,ValueType & OutValue)
```

AST · строки 540–549

```
542 Объявляет — const TSharedPtr<FJsonObject>* Value = nullptr;
543 Если (InJsonValue->TryGetObject(Value))
545   Записывает в OutValue значение *Value
546   Возвращает true
548 Возвращает false
```

<a id="sym-358541"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 552 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TSharedPtr<FJsonObject> & OutValue)
```

AST · строки 552–559

```
554 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
556   Возвращает TryGet<>(JsonField, OutValue)
558 Возвращает false
```

<a id="sym-358542"></a>

## UE::Json::TryParse

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 562 · function

```
bool UE::Json::TryParse(const TSharedPtr<FJsonValue> & InJsonValue,TVariant<ValueTypes...> & OutValue)
```

AST · строки 562–581

```
564 Операция — using VariantType = TVariant<ValueTypes...>;
565 Если (TypeIndex < TVariantSize_V<VariantType>)
567   Операция — using ValueType = typename TNthTypeFromParameterPack<TypeIndex, ValueTypes...>::Type;
568   Объявляет — ValueType Value;
569   Если (UE::Json::TryGet(InJsonValue, Value))
571     Вызывает OutValue.template Set<ValueType>(MoveTemp(Value))
572     Возвращает true
575   Возвращает TryParse<TypeIndex + 1, ValueTypes...>(InJsonValue, OutValue)
577 Иначе
579   Возвращает false
```

<a id="sym-358543"></a>

## UE::Json::TryGet

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 585 · function

```
bool UE::Json::TryGet(const TSharedPtr<FJsonValue> & InJsonValue,TVariant<ValueTypes...> & OutValue)
```

AST · строки 585–592

```
587 Если (TryParse<0, ValueTypes...>(InJsonValue, OutValue))
589   Возвращает true
591 Возвращает false
```

<a id="sym-358544"></a>

## UE::Json::TryGetField

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIJsonUtilities.inl, строка 595 · function

```
bool UE::Json::TryGetField(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InFieldName,TVariant<ValueTypes...> & OutValue)
```

AST · строки 595–602

```
597 Если (const TSharedPtr<FJsonValue> JsonField = InJsonObject->TryGetField(InFieldName))
599   Возвращает TryGet(JsonField, OutValue)
601 Возвращает false
```

<a id="sym-358545"></a>

## FWebAPIMessageLog::FWebAPIMessageLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIMessageLog.h, строка 24 · prototype

```
FWebAPIMessageLog::FWebAPIMessageLog()
```

[Разбор связанной реализации](symbols-0359.md#sym-358084)

<a id="sym-358546"></a>

## FWebAPIMessageLog::LogInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIMessageLog.h, строка 31 · prototype

```
void FWebAPIMessageLog::LogInfo(const FText & InMessage,const FString & InCallerName=TEXT (""))
```

[Разбор связанной реализации](symbols-0359.md#sym-358085)

Комментарий исходника

```
Log an information message
@param InMessage			The text message to log
@param InCallerName		Message type: provider or generator name
```

<a id="sym-358547"></a>

## FWebAPIMessageLog::LogWarning

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIMessageLog.h, строка 38 · prototype

```
void FWebAPIMessageLog::LogWarning(const FText & InMessage,const FString & InCallerName=TEXT (""))
```

[Разбор связанной реализации](symbols-0359.md#sym-358086)

Комментарий исходника

```
Logs a warning message
@param InMessage			The text message to log
@param InCallerName		Message type: provider or generator name
```

<a id="sym-358548"></a>

## FWebAPIMessageLog::LogError

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIMessageLog.h, строка 45 · prototype

```
void FWebAPIMessageLog::LogError(const FText & InMessage,const FString & InCallerName=TEXT (""))
```

[Разбор связанной реализации](symbols-0359.md#sym-358087)

Комментарий исходника

```
Logs an error message
@param InMessage			The text message to log
@param InCallerName		Message type: provider or generator name
```

<a id="sym-358549"></a>

## FWebAPIMessageLog::ClearLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIMessageLog.h, строка 48 · prototype

```
void FWebAPIMessageLog::ClearLog() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358089)

Комментарий исходника

```
Removes all messages from log.
```

<a id="sym-358550"></a>

## FWebAPIMessageLog::GetMessageLogListing

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIMessageLog.h, строка 51 · function

```
TSharedPtr<IMessageLogListing> FWebAPIMessageLog::GetMessageLogListing() const
```

AST · строки 51–51

```
51 Возвращает MessageLogListing
```

<a id="sym-358551"></a>

## FWebAPIMessageLog::Log

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIMessageLog.h, строка 60 · prototype

```
void FWebAPIMessageLog::Log(const FText & InMessage,const FString & InCallerName=TEXT (""))
```

[Разбор связанной реализации](symbols-0359.md#sym-358088)

Комментарий исходника

```
Log a message
@param InMessage			The text message to log
@param InCallerName		Message type: provider or generator name
```

<a id="sym-358552"></a>

## IWebAPIProviderInterface::~IWebAPIProviderInterface

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProvider.h, строка 23 · prototype

```
IWebAPIProviderInterface::~IWebAPIProviderInterface()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358553"></a>

## IWebAPIProviderInterface::ConvertToWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProvider.h, строка 26 · prototype

```
TFuture<EWebAPIConversionResult> IWebAPIProviderInterface::ConvertToWebAPISchema(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

[Разбор связанной реализации](symbols-0359.md#sym-358133)

Комментарий исходника

```
Convert and modify the WebAPISchema for the given Definition. Returns true if successful.
```

<a id="sym-358554"></a>

## FWebAPIProviderSettings::MakeRequestTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 17 · prototype

```
FString FWebAPIProviderSettings::MakeRequestTypeName(const FWebAPITypeNameVariant & InOperationName) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358134)

Комментарий исходника

```
Makes a unique TypeName based on the provided Operation name.
```

<a id="sym-358555"></a>

## FWebAPIProviderSettings::MakeResponseTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 20 · prototype

```
FString FWebAPIProviderSettings::MakeResponseTypeName(const FWebAPITypeNameVariant & InOperationName,const uint32 & InResponseCode) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358135)

Комментарий исходника

```
Makes a unique TypeName based on the provided Operation name and response code.
```

<a id="sym-358556"></a>

## FWebAPIProviderSettings::MakeNestedPropertyTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 23 · prototype

```
FString FWebAPIProviderSettings::MakeNestedPropertyTypeName(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358136)

Комментарий исходника

```
Makes a unique TypeName based on the provided Model and Property names.
```

<a id="sym-358557"></a>

## FWebAPIProviderSettings::MakeParameterTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 26 · prototype

```
FString FWebAPIProviderSettings::MakeParameterTypeName(const FWebAPINameVariant & InParameterName) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358137)

Комментарий исходника

```
Makes a unique TypeName based on the provided Parameter name.
```

<a id="sym-358558"></a>

## FWebAPIProviderSettings::MakeOperationObjectName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 29 · prototype

```
FName FWebAPIProviderSettings::MakeOperationObjectName(const TObjectPtr<UWebAPIService> & InService,const FWebAPITypeNameVariant & InOperationName) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358138)

Комментарий исходника

```
Makes a unique TypeName based on the provided Service and Operations names.
```

<a id="sym-358559"></a>

## FWebAPIProviderSettings::GetUnsetEnumValueName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 32 · prototype

```
const FString & FWebAPIProviderSettings::GetUnsetEnumValueName()
```

[Разбор связанной реализации](symbols-0359.md#sym-358139)

Комментарий исходника

```
Return the name of an "unset" value for a generated enum. This allows optional enums that aren't otherwise supported as FProperties.
```

<a id="sym-358560"></a>

## FWebAPIProviderSettings::GetDefaultPropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 35 · prototype

```
const FString & FWebAPIProviderSettings::GetDefaultPropertyName()
```

[Разбор связанной реализации](symbols-0359.md#sym-358140)

Комментарий исходника

```
Return the default name given to (single item) properties.
```

<a id="sym-358561"></a>

## FWebAPIProviderSettings::GetDefaultArrayPropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 38 · prototype

```
const FString & FWebAPIProviderSettings::GetDefaultArrayPropertyName()
```

[Разбор связанной реализации](symbols-0359.md#sym-358141)

Комментарий исходника

```
Return the default name given to array properties.
```

<a id="sym-358562"></a>

## FWebAPIProviderSettings::ToPascalCase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 41 · prototype

```
FString FWebAPIProviderSettings::ToPascalCase(const FWebAPINameVariant & InString) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358142)

Комментарий исходника

```
Converts the given string to Pascal Case (aka. Upper Camel Case).
```

<a id="sym-358563"></a>

## FWebAPIProviderSettings::ToInitials

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 44 · prototype

```
FString FWebAPIProviderSettings::ToInitials(const FWebAPINameVariant & InString) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358143)

Комментарий исходника

```
Converts the given string to it's initials.
```

<a id="sym-358564"></a>

## FWebAPIProviderSettings::MakeValidMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 47 · prototype

```
FString FWebAPIProviderSettings::MakeValidMemberName(const FWebAPINameVariant & InString,const FString & InPrefix={}) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358144)

Комментарий исходника

```
Strips the provided string of invalid characters for a member name. Optionally provide a prefix for invalid member names (ie. that start with a number).
```

<a id="sym-358565"></a>

## FWebAPIProviderSettings::Singularize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 50 · prototype

```
FString FWebAPIProviderSettings::Singularize(const FString & InString) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358145)

Комментарий исходника

```
Returns a singularized version of the provided plural string. Currently only works for english words.
```

<a id="sym-358566"></a>

## FWebAPIProviderSettings::Pluralize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 53 · prototype

```
FString FWebAPIProviderSettings::Pluralize(const FString & InString) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358147)

Комментарий исходника

```
Returns a pluralized version of the provided string. Currently only works for english words.
```

<a id="sym-358567"></a>

## FWebAPIProviderSettings::PopulateTemplate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Public/WebAPIProviderSettings.h, строка 88 · prototype

```
FString FWebAPIProviderSettings::PopulateTemplate(const FString & InTemplateString,const FStringFormatNamedArguments & InArgs) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358149)

Комментарий исходника

```
Makes a unique TypeName based on the provided Operation Name.
```

<a id="sym-358568"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 41 · prototype

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<CodeGenType> & InCodeGenObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-358569"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 44 · prototype

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const CodeGenType & InCodeGenObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-358570"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 47 · function

```
void UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TArray<TSharedPtr<CodeGenType>> & InCodeGenObjects,TArray<TSharedPtr<FJsonValue>> & OutJson)
```

AST · строки 47–55

```
49 Вызывает OutJson.Reserve(InCodeGenObjects.Num())
50 Перебор — for(const TSharedPtr<CodeGenType>& Element : InCodeGenObjects)
52   Объявляет — TSharedPtr<FJsonObject> ElementJson = ToJson(Element);
53   Вызывает OutJson.Add(MakeShared<FJsonValueObject>(ElementJson))
```

<a id="sym-358571"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 58 · prototype

```
void UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TArray<TSharedPtr<FWebAPICodeGenBase>> & InCodeGenObjects,TArray<TSharedPtr<FJsonValue>> & OutJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358602)

<a id="sym-358572"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 60 · function

```
void UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSet<FString> & InArray,TArray<TSharedPtr<FJsonValue>> & OutJson)
```

AST · строки 60–68

```
62 Вызывает OutJson.Reserve(InArray.Num())
63 Перебор — for(const FString& Element : InArray)
65   Объявляет — TSharedPtr<FJsonValueString> ElementJson = MakeShared<FJsonValueString>(Element);
66   Вызывает OutJson.Add(MoveTemp(ElementJson))
```

<a id="sym-358573"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 70 · function

```
void UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TArray<FString> & InArray,TArray<TSharedPtr<FJsonValue>> & OutJson)
```

AST · строки 70–78

```
72 Вызывает OutJson.Reserve(InArray.Num())
73 Перебор — for(const FString& Element : InArray)
75   Объявляет — TSharedPtr<FJsonValueString> ElementJson = MakeShared<FJsonValueString>(Element);
76   Вызывает OutJson.Add(MoveTemp(ElementJson))
```

<a id="sym-358574"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 81 · function

```
void UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TArray<FWebAPICodeGenEnumValue> & InArray,TArray<TSharedPtr<FJsonValue>> & OutJson)
```

AST · строки 81–97

```
83 Вызывает OutJson.Reserve(InArray.Num())
84 Перебор — for(const FWebAPICodeGenEnumValue& Element : InArray)
86   Объявляет — TSharedPtr<FJsonObject> ElementJson = MakeShared<FJsonObject>();
87   Вызывает ElementJson->SetStringField(TEXT("name"), Element.Name)
88   Вызывает ElementJson->SetStringField(TEXT("displayName"), Element.DisplayName)
89   Вызывает ElementJson->SetStringField(TEXT("jsonName"), Element.JsonName)
90   Вызывает ElementJson->SetStringField(TEXT("description"), Element.Description)
91   Если (Element.IntegralValue >= 0)
93     Вызывает ElementJson->SetNumberField(TEXT("explicitValue"), Element.IntegralValue)
95   Вызывает OutJson.Add(MakeShared<FJsonValueObject>(ElementJson))
```

<a id="sym-358575"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 99 · function

```
void UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TMap<FString,FString> & InMap,TArray<TSharedPtr<FJsonValue>> & OutJson)
```

AST · строки 99–112

```
101 Вызывает OutJson.Reserve(InMap.Num())
102 Перебор — for(const TPair<FString, FString>& Element : InMap)
104   Объявляет — const TSharedPtr<FJsonObject> ElementJson = MakeShared<FJsonObject>();
105   Вызывает ElementJson->SetStringField(TEXT("key"), Element.Key)
106   Если (!Element.Value.IsEmpty())
108     Вызывает ElementJson->SetStringField(TEXT("value"), Element.Value)
110   Вызывает OutJson.Add(MakeShared<FJsonValueObject>(ElementJson))
```

<a id="sym-358576"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 116 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const FWebAPITypeNameVariant & InCodeGenObject)
```

AST · строки 116–136

```
118 Вызывает check(InCodeGenObject.IsValid())
120 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
121 Если (InCodeGenObject.HasTypeInfo())
123   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject.TypeInfo->Name)
124   Вызывает JsonObject->SetStringField(TEXT("jsonName"), InCodeGenObject.TypeInfo->JsonName)
125   Вызывает JsonObject->SetStringField(TEXT("jsonType"), InCodeGenObject.TypeInfo->JsonType.ToString())
126   Вызывает JsonObject->SetStringField(TEXT("jsonPropertyToSerialize"), InCodeGenObject.TypeInfo->JsonPropertyToSerialize)
127   Вызывает JsonObject->SetStringField(TEXT("printFormatSpecifier"), InCodeGenObject.TypeInfo->PrintFormatSpecifier)
128   Вызывает JsonObject->SetStringField(TEXT("printFormatExpression"), InCodeGenObject.TypeInfo->PrintFormatExpression)
129   Вызывает JsonObject->SetStringField(TEXT("namespace"), InCodeGenObject.TypeInfo->Namespace)
130   Вызывает JsonObject->SetStringField(TEXT("prefix"), InCodeGenObject.TypeInfo->Prefix)
131   Вызывает JsonObject->SetStringField(TEXT("declarationType"), InCodeGenObject.TypeInfo->DeclarationType.ToString())
132   Вызывает JsonObject->SetBoolField(TEXT("isBuiltinType"), InCodeGenObject.TypeInfo->bIsBuiltinType)
135 Возвращает JsonObject
```

<a id="sym-358577"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 140 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const FWebAPINameVariant & InCodeGenObject)
```

AST · строки 140–153

```
142 Вызывает check(InCodeGenObject.IsValid())
144 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
145 Если (InCodeGenObject.HasNameInfo())
147   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject.NameInfo.Name)
148   Вызывает JsonObject->SetStringField(TEXT("jsonName"), InCodeGenObject.NameInfo.JsonName)
149   Вызывает JsonObject->SetStringField(TEXT("prefix"), InCodeGenObject.NameInfo.Prefix)
152 Возвращает JsonObject
```

<a id="sym-358578"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 157 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenBase> & InCodeGenObject)
```

AST · строки 157–176

```
159 Вызывает check(InCodeGenObject)
161 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
163 Вызывает JsonObject->SetStringField(TEXT("description"), InCodeGenObject->Description)
164 Вызывает JsonObject->SetStringField(TEXT("module"), InCodeGenObject->Module)
165 Вызывает JsonObject->SetStringField(TEXT("namespace"), InCodeGenObject->Namespace)
167 Объявляет — TArray<TSharedPtr<FJsonValue>> SpecifiersJson;
168 Вызывает ToJson(InCodeGenObject->Specifiers, SpecifiersJson)
169 Вызывает JsonObject->SetArrayField(TEXT("specifiers"), SpecifiersJson)
171 Объявляет — TArray<TSharedPtr<FJsonValue>> MetadataJson;
172 Вызывает ToJson(InCodeGenObject->Metadata, MetadataJson)
173 Вызывает JsonObject->SetArrayField(TEXT("metadata"), MetadataJson)
175 Возвращает JsonObject
```

<a id="sym-358579"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 180 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenProperty> & InCodeGenObject)
```

AST · строки 180–224

```
182 Вызывает check(InCodeGenObject)
184 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenBase>(StaticCastSharedPtr<FWebAPICodeGenBase>(InCodeGenObject));
186 Если (InCodeGenObject->Name.HasNameInfo())
188   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
189   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
191 Иначе
193   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
196 Если (InCodeGenObject->Type.HasTypeInfo())
198   Объявляет — const TSharedPtr<FJsonObject> TypeJson = ToJson(InCodeGenObject->Type);
199   Вызывает JsonObject->SetObjectField(TEXT("type"), TypeJson)
201   Объявляет — FString DefaultValue = InCodeGenObject->Type.TypeInfo->DefaultValue;
203   Если (InCodeGenObject->bIsArray)
205     Записывает в DefaultValue значение TEXT("{ }")
207   Вызывает JsonObject->SetStringField(TEXT("defaultValue"), DefaultValue)
209 Иначе
211   Вызывает JsonObject->SetStringField(TEXT("type"), InCodeGenObject->Type.ToString(true))
214 Если (!InCodeGenObject->DefaultValue.IsEmpty())
216   Вызывает JsonObject->SetStringField(TEXT("defaultValue"), InCodeGenObject->DefaultValue)
219 Вызывает JsonObject->SetBoolField(TEXT("isRequired"), InCodeGenObject->bIsRequired)
220 Вызывает JsonObject->SetBoolField(TEXT("isArray"), InCodeGenObject->bIsArray)
221 Вызывает JsonObject->SetBoolField(TEXT("isMixin"), InCodeGenObject->bIsMixin)
223 Возвращает JsonObject
```

<a id="sym-358580"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 228 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenEnum> & InCodeGenObject)
```

AST · строки 228–249

```
230 Вызывает check(InCodeGenObject)
232 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenBase>(StaticCastSharedPtr<FWebAPICodeGenBase>(InCodeGenObject));
234 Если (InCodeGenObject->Name.HasTypeInfo())
236   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
237   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
239 Иначе
241   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
244 Объявляет — TArray<TSharedPtr<FJsonValue>> ValuesJson;
245 Вызывает ToJson(InCodeGenObject->Values, ValuesJson)
246 Вызывает JsonObject->SetArrayField(TEXT("values"), ValuesJson)
248 Возвращает JsonObject
```

<a id="sym-358581"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 253 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenStruct> & InCodeGenObject)
```

AST · строки 253–274

```
255 Вызывает check(InCodeGenObject)
257 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenBase>(StaticCastSharedPtr<FWebAPICodeGenBase>(InCodeGenObject));
259 Если (InCodeGenObject->Name.HasTypeInfo())
261   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
262   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
264 Иначе
266   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
269 Объявляет — TArray<TSharedPtr<FJsonValue>> PropertiesJson;
270 Вызывает ToJson(InCodeGenObject->Properties, PropertiesJson)
271 Вызывает JsonObject->SetArrayField(TEXT("properties"), PropertiesJson)
273 Возвращает JsonObject
```

<a id="sym-358582"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 278 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenClass> & InCodeGenObject)
```

AST · строки 278–289

```
280 Вызывает check(InCodeGenObject)
282 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenStruct>(StaticCastSharedPtr<FWebAPICodeGenStruct>(InCodeGenObject));
284 Объявляет — TArray<TSharedPtr<FJsonValue>> FunctionsJson;
285 Вызывает ToJson(InCodeGenObject->Functions, FunctionsJson)
286 Вызывает JsonObject->SetArrayField(TEXT("functions"), FunctionsJson)
288 Возвращает JsonObject
```

<a id="sym-358583"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 293 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenFunctionParameter> & InCodeGenObject)
```

AST · строки 293–300

```
295 Вызывает check(InCodeGenObject)
297 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenProperty>(StaticCastSharedPtr<FWebAPICodeGenProperty>(InCodeGenObject));
299 Возвращает JsonObject
```

<a id="sym-358584"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 304 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenFunction> & InCodeGenObject)
```

AST · строки 304–341

```
306 Вызывает check(InCodeGenObject)
308 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenBase>(StaticCastSharedPtr<FWebAPICodeGenBase>(InCodeGenObject));
310 Если (InCodeGenObject->Name.HasNameInfo())
312   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
313   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
315 Иначе
317   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
320 Вызывает JsonObject->SetBoolField(TEXT("isOverride"), InCodeGenObject->bIsOverride)
321 Вызывает JsonObject->SetBoolField(TEXT("isConst"), InCodeGenObject->bIsOverride)
323 Если (InCodeGenObject->ReturnType.HasTypeInfo())
325   Объявляет — const TSharedPtr<FJsonObject> TypeJson = ToJson(InCodeGenObject->ReturnType);
326   Вызывает JsonObject->SetObjectField(TEXT("returnType"), TypeJson)
328 Иначе
330   Вызывает JsonObject->SetStringField(TEXT("returnType"), InCodeGenObject->ReturnType.ToString(true))
333 Вызывает JsonObject->SetBoolField(TEXT("isReturnTypeConst"), InCodeGenObject->bIsConstReturnType)
334 Вызывает JsonObject->SetStringField(TEXT("body"), InCodeGenObject->Body)
336 Объявляет — TArray<TSharedPtr<FJsonValue>> ParameterJson;
337 Вызывает ToJson(InCodeGenObject->Parameters, ParameterJson)
338 Вызывает JsonObject->SetArrayField(TEXT("parameters"), ParameterJson)
340 Возвращает JsonObject
```

<a id="sym-358585"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 345 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenOperationParameter> & InCodeGenObject)
```

AST · строки 345–355

```
347 Вызывает check(InCodeGenObject)
349 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenProperty>(StaticCastSharedPtr<FWebAPICodeGenProperty>(InCodeGenObject));
351 Вызывает JsonObject->SetStringField(TEXT("storage"), UE::WebAPI::WebAPIParameterStorage::ToString(InCodeGenObject->Storage))
352 Вызывает JsonObject->SetStringField(TEXT("mediaType"), InCodeGenObject->MediaType)
354 Возвращает JsonObject
```

<a id="sym-358586"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 359 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenOperationRequest> & InCodeGenObject)
```

AST · строки 359–380

```
361 Вызывает check(InCodeGenObject)
363 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenBase>(StaticCastSharedPtr<FWebAPICodeGenBase>(InCodeGenObject));
365 Если (InCodeGenObject->Name.HasTypeInfo())
367   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
368   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
370 Иначе
372   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
375 Объявляет — TArray<TSharedPtr<FJsonValue>> ParametersJson;
376 Вызывает ToJson(InCodeGenObject->Parameters, ParametersJson)
377 Вызывает JsonObject->SetArrayField(TEXT("properties"), ParametersJson)
379 Возвращает JsonObject
```

<a id="sym-358587"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 384 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenOperationResponse> & InCodeGenObject)
```

AST · строки 384–409

```
386 Вызывает check(InCodeGenObject)
388 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenStruct>(StaticCastSharedPtr<FWebAPICodeGenStruct>(InCodeGenObject));
390 Если (InCodeGenObject->Name.HasTypeInfo())
392   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
393   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
395 Иначе
397   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
400 Вызывает JsonObject->SetNumberField(TEXT("responseCode"), InCodeGenObject->ResponseCode)
401 Вызывает JsonObject->SetStringField(TEXT("message"), InCodeGenObject->Message)
403 Вызывает checkf(InCodeGenObject->Base.IsValid(), TEXT("OperationResponse should have a base type set."))
405 Объявляет — const TSharedPtr<FJsonObject> BaseJson = ToJson(InCodeGenObject->Base);
406 Вызывает JsonObject->SetObjectField(TEXT("base"), BaseJson)
408 Возвращает JsonObject
```

<a id="sym-358588"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 413 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenOperation> & InCodeGenObject)
```

AST · строки 413–444

```
415 Вызывает check(InCodeGenObject)
417 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenBase>(StaticCastSharedPtr<FWebAPICodeGenBase>(InCodeGenObject));
419 Если (InCodeGenObject->Name.HasTypeInfo())
421   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
422   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
424 Иначе
426   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
429 Вызывает JsonObject->SetStringField(TEXT("path"), InCodeGenObject->Path)
430 Вызывает JsonObject->SetStringField(TEXT("service"), InCodeGenObject->ServiceName)
431 Вызывает JsonObject->SetStringField(TEXT("verb"), InCodeGenObject->Verb)
433 Объявляет — TArray<TSharedPtr<FJsonValue>> RequestsJson;
434 Вызывает ToJson(InCodeGenObject->Requests, RequestsJson)
435 Вызывает JsonObject->SetArrayField(TEXT("requests"), RequestsJson)
437 Объявляет — TArray<TSharedPtr<FJsonValue>> ResponsesJson;
438 Вызывает ToJson(InCodeGenObject->Responses, ResponsesJson)
439 Вызывает JsonObject->SetArrayField(TEXT("responses"), ResponsesJson)
441 Вызывает JsonObject->SetStringField(TEXT("settingsTypeName"), InCodeGenObject->SettingsTypeName)
443 Возвращает JsonObject
```

<a id="sym-358589"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 448 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenSettings> & InCodeGenObject)
```

AST · строки 448–478

```
450 Вызывает check(InCodeGenObject)
452 Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson<FWebAPICodeGenBase>(StaticCastSharedPtr<FWebAPICodeGenBase>(InCodeGenObject));
454 Если (InCodeGenObject->Name.HasTypeInfo())
456   Объявляет — const TSharedPtr<FJsonObject> NameJson = ToJson(InCodeGenObject->Name);
457   Вызывает JsonObject->SetObjectField(TEXT("name"), NameJson)
459 Иначе
461   Вызывает JsonObject->SetStringField(TEXT("name"), InCodeGenObject->Name.ToString(true))
464 Если (InCodeGenObject->ParentType.IsValid())
466   Вызывает JsonObject->SetStringField(TEXT("base"), InCodeGenObject->ParentType->GetName())
468 Вызывает JsonObject->SetStringField(TEXT("host"), InCodeGenObject->Host)
469 Вызывает JsonObject->SetStringField(TEXT("baseUrl"), InCodeGenObject->BaseUrl)
470 Вызывает JsonObject->SetStringField(TEXT("userAgent"), InCodeGenObject->UserAgent)
471 Вызывает JsonObject->SetStringField(TEXT("dateTimeFormat"), InCodeGenObject->DateTimeFormat)
473 Объявляет — TArray<TSharedPtr<FJsonValue>> SchemesJson;
474 Вызывает ToJson(InCodeGenObject->Schemes, SchemesJson)
475 Вызывает JsonObject->SetArrayField(TEXT("schemes"), SchemesJson)
477 Возвращает JsonObject
```

<a id="sym-358590"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 482 · function

```
TSharedPtr<FJsonObject> UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TSharedPtr<FWebAPICodeGenFile> & InCodeGenObject)
```

AST · строки 482–628

```
484 Вызывает check(InCodeGenObject)
486 Объявляет — const TFunction<FString(FWebAPITypeNameVariant)> MakeForwardDeclarationString = [](const FWebAPITypeNameVariant& InTypeName) { const FString ObjectType = InTypeName.TypeInfo->IsEnum() ? TEXT("enum class") : InTypeName.TypeInfo->Prefix == TEXT("F") ? TEXT("struct") : TEXT("class"); const FString Suffix = InTypeName.TypeInfo->IsEnum() ? TEXT(" : uint8") : TEXT(""); return FString::Printf(TEXT("%s %s%s"), *ObjectType, *InTypeName.ToString(), *Suffix); };
500 Объявляет — const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
502 Вызывает JsonObject->SetStringField(TEXT("baseFilePath"), InCodeGenObject->BaseFilePath)
503 Вызывает JsonObject->SetStringField(TEXT("relativeFilePath"), InCodeGenObject->RelativeFilePath)
504 Вызывает JsonObject->SetStringField(TEXT("fileName"), InCodeGenObject->FileName)
505 Вызывает JsonObject->SetStringField(TEXT("fileType"), InCodeGenObject->FileType)
506 Вызывает JsonObject->SetStringField(TEXT("namespace"), InCodeGenObject->Namespace)
507 Вызывает JsonObject->SetStringField(TEXT("module"), InCodeGenObject->Module)
508 Вызывает JsonObject->SetStringField(TEXT("copyrightNotice"), InCodeGenObject->CopyrightNotice)
510 Объявляет — TArray<TSharedPtr<FJsonValue>> IncludePathJson;
511 Вызывает ToJson(InCodeGenObject->IncludePaths, IncludePathJson)
512 Вызывает JsonObject->SetArrayField(TEXT("includePaths"), IncludePathJson)
514 Объявляет — TArray<FString> ForwardDeclarations;
517 Объявляет — TArray<TSharedPtr<FJsonValue>> EnumsJson;
518 Вызывает Algo::TransformIf( InCodeGenObject->SubItems, EnumsJson, [](const TSharedPtr<FWebAPICodeGenBase>& InItem) { return InItem->GetTypeName() == TEXT("Enum"); }, [&](const TSharedPtr<FWebAPICodeGenBase>& InItem) { const TSharedPtr<FWebAPICodeGenEnum> Enum = StaticCastSharedPtr<FWebAPICodeGenEnum>(InItem); ForwardDeclarations.Add(MakeForwardDeclarationString(Enum->Name)); TSharedPtr<FJsonObject> EnumJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Enum); return MakeShared<FJsonValueObject>(EnumJson); })
535 Объявляет — TArray<TSharedPtr<FJsonValue>> StructsJson;
536 Вызывает Algo::TransformIf( InCodeGenObject->SubItems, StructsJson, [](const TSharedPtr<FWebAPICodeGenBase>& InItem) { return InItem->GetTypeName() == TEXT("Struct"); }, [&](const TSharedPtr<FWebAPICodeGenBase>& InItem) { const TSharedPtr<FWebAPICodeGenStruct> Struct = StaticCastSharedPtr<FWebAPICodeGenStruct>(InItem); ForwardDeclarations.Add(MakeForwardDeclarationString(Struct->Name)); TSharedPtr<FJsonObject> StructJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Struct); return MakeShared<FJsonValueObject>(StructJson); })
553 Объявляет — TArray<TSharedPtr<FJsonValue>> ClassesJson;
554 Вызывает Algo::TransformIf( InCodeGenObject->SubItems, ClassesJson, [](const TSharedPtr<FWebAPICodeGenBase>& InItem) { return InItem->GetTypeName() == TEXT("Class"); }, [&](const TSharedPtr<FWebAPICodeGenBase>& InItem) { const TSharedPtr<FWebAPICodeGenClass> Class = StaticCastSharedPtr<FWebAPICodeGenClass>(InItem); ForwardDeclarations.Add(MakeForwardDeclarationString(Class->Name)); TSharedPtr<FJsonObject> ClassJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Class); return MakeShared<FJsonValueObject>(ClassJson); })
571 Объявляет — TArray<TSharedPtr<FJsonValue>> OperationsJson;
572 Объявляет — TArray<TSharedPtr<FJsonValue>> RequestsJson;
573 Объявляет — TArray<TSharedPtr<FJsonValue>> ResponsesJson;
574 Вызывает Algo::TransformIf( InCodeGenObject->SubItems, OperationsJson, [](const TSharedPtr<FWebAPICodeGenBase>& InItem) { return InItem->GetTypeName() == TEXT("Operation"); }, [&](const TSharedPtr<FWebAPICodeGenBase>& InItem) { const TSharedPtr<FWebAPICodeGenOperation> Operation = StaticCastSharedPtr<FWebAPICodeGenOperation>(InItem); TSharedPtr<FJsonObject> OperationJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Operation); ForwardDeclarations.Add(MakeForwardDeclarationString(Operation->Name)); RequestsJson.Append(OperationJson->GetArrayField(TEXT("requests"))); ResponsesJson.Append(OperationJson->GetArrayField(TEXT("responses"))); return MakeShared<FJsonValueObject>(OperationJson); })
595 Объявляет — TArray<TSharedPtr<FJsonObject>> SettingsJsonArray;
596 Вызывает Algo::TransformIf( InCodeGenObject->SubItems, SettingsJsonArray, [](const TSharedPtr<FWebAPICodeGenBase>& InItem) { return InItem->GetTypeName() == TEXT("Settings"); }, [](const TSharedPtr<FWebAPICodeGenBase>& InItem) { const TSharedPtr<FWebAPICodeGenSettings> Settings = StaticCastSharedPtr<FWebAPICodeGenSettings>(InItem); TSharedPtr<FJsonObject> SettingsJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Settings); return SettingsJson; })
611 Вызывает JsonObject->SetArrayField(TEXT("enums"), EnumsJson)
612 Вызывает JsonObject->SetArrayField(TEXT("structs"), StructsJson)
613 Вызывает JsonObject->SetArrayField(TEXT("classes"), ClassesJson)
614 Вызывает JsonObject->SetArrayField(TEXT("operations"), OperationsJson)
615 Вызывает JsonObject->SetArrayField(TEXT("requests"), RequestsJson)
616 Вызывает JsonObject->SetArrayField(TEXT("responses"), ResponsesJson)
618 Объявляет — TArray<TSharedPtr<FJsonValue>> ForwardDeclarationsJson;
619 Вызывает ToJson(ForwardDeclarations, ForwardDeclarationsJson)
620 Вызывает JsonObject->SetArrayField(TEXT("forwardDeclarations"), ForwardDeclarationsJson)
622 Если (!SettingsJsonArray.IsEmpty())
624   Вызывает JsonObject->SetObjectField(TEXT("settings"), SettingsJsonArray.Last())
627 Возвращает JsonObject
```

<a id="sym-358591"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0102

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 488 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0102(const FWebAPITypeNameVariant& InTypeName)
```

Лямбда AST · строки 488–498

```
487 Захват лямбды — []
489 Объявляет — const FString ObjectType = InTypeName.TypeInfo->IsEnum() ? TEXT("enum class") : InTypeName.TypeInfo->Prefix == TEXT("F") ? TEXT("struct") : TEXT("class");
495 Объявляет — const FString Suffix = InTypeName.TypeInfo->IsEnum() ? TEXT(" : uint8") : TEXT("");
497 Возвращает FString::Printf(TEXT("%s %s%s"), *ObjectType, *InTypeName.ToString(), *Suffix)
```

<a id="sym-358592"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0202

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 522 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0202(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — []
523 Возвращает InItem->GetTypeName() == TEXT("Enum")
```

<a id="sym-358593"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0302

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 526 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0302(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 526–532

```
525 Захват лямбды — [&]
527 Объявляет — const TSharedPtr<FWebAPICodeGenEnum> Enum = StaticCastSharedPtr<FWebAPICodeGenEnum>(InItem);
528 Вызывает ForwardDeclarations.Add(MakeForwardDeclarationString(Enum->Name))
530 Объявляет — TSharedPtr<FJsonObject> EnumJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Enum);
531 Возвращает MakeShared<FJsonValueObject>(EnumJson)
```

<a id="sym-358594"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0402

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 540 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0402(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — []
541 Возвращает InItem->GetTypeName() == TEXT("Struct")
```

<a id="sym-358595"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0502

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 544 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0502(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 544–550

```
543 Захват лямбды — [&]
545 Объявляет — const TSharedPtr<FWebAPICodeGenStruct> Struct = StaticCastSharedPtr<FWebAPICodeGenStruct>(InItem);
546 Вызывает ForwardDeclarations.Add(MakeForwardDeclarationString(Struct->Name))
548 Объявляет — TSharedPtr<FJsonObject> StructJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Struct);
549 Возвращает MakeShared<FJsonValueObject>(StructJson)
```

<a id="sym-358596"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0602

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 558 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0602(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — []
559 Возвращает InItem->GetTypeName() == TEXT("Class")
```

<a id="sym-358597"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0702

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 562 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0702(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 562–568

```
561 Захват лямбды — [&]
563 Объявляет — const TSharedPtr<FWebAPICodeGenClass> Class = StaticCastSharedPtr<FWebAPICodeGenClass>(InItem);
564 Вызывает ForwardDeclarations.Add(MakeForwardDeclarationString(Class->Name))
566 Объявляет — TSharedPtr<FJsonObject> ClassJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Class);
567 Возвращает MakeShared<FJsonValueObject>(ClassJson)
```

<a id="sym-358598"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0802

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 578 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0802(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 578–580

```
577 Захват лямбды — []
579 Возвращает InItem->GetTypeName() == TEXT("Operation")
```

<a id="sym-358599"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0902

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 582 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0902(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 582–592

```
581 Захват лямбды — [&]
583 Объявляет — const TSharedPtr<FWebAPICodeGenOperation> Operation = StaticCastSharedPtr<FWebAPICodeGenOperation>(InItem);
584 Объявляет — TSharedPtr<FJsonObject> OperationJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Operation);
586 Вызывает ForwardDeclarations.Add(MakeForwardDeclarationString(Operation->Name))
588 Вызывает RequestsJson.Append(OperationJson->GetArrayField(TEXT("requests")))
589 Вызывает ResponsesJson.Append(OperationJson->GetArrayField(TEXT("responses")))
591 Возвращает MakeShared<FJsonValueObject>(OperationJson)
```

<a id="sym-358600"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0a02

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 600 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0a02(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — []
601 Возвращает InItem->GetTypeName() == TEXT("Settings")
```

<a id="sym-358601"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0b02

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 604 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ToJson::__anon5c16364d0b02(const TSharedPtr<FWebAPICodeGenBase>& InItem)
```

Лямбда AST · строки 604–608

```
603 Захват лямбды — []
605 Объявляет — const TSharedPtr<FWebAPICodeGenSettings> Settings = StaticCastSharedPtr<FWebAPICodeGenSettings>(InItem);
606 Объявляет — TSharedPtr<FJsonObject> SettingsJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(Settings);
607 Возвращает SettingsJson
```

<a id="sym-358602"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 631 · function

```
void UE::WebAPI::Generator::LiquidJS::Private::ToJson(const TArray<TSharedPtr<FWebAPICodeGenBase>> & InCodeGenObjects,TArray<TSharedPtr<FJsonValue>> & OutJson)
```

AST · строки 631–656

```
633 Вызывает OutJson.Reserve(InCodeGenObjects.Num())
634 Перебор — for(const TSharedPtr<FWebAPICodeGenBase>& CodeGenObject : InCodeGenObjects)
636   Объявляет — TSharedPtr<FJsonObject> ElementJson = MakeShared<FJsonObject>();
637   Объявляет — const FName& CodeGenObjectType = CodeGenObject->GetTypeName();
638   Если (CodeGenObjectType == TEXT("Enum"))
640     Записывает в ElementJson значение ToJson(StaticCastSharedPtr<FWebAPICodeGenEnum>(CodeGenObject))
642   Иначе
642     Если (CodeGenObjectType == TEXT("Struct"))
644       Записывает в ElementJson значение ToJson(StaticCastSharedPtr<FWebAPICodeGenStruct>(CodeGenObject))
646     Иначе
646       Если (CodeGenObjectType == TEXT("Operation"))
648         Записывает в ElementJson значение ToJson(StaticCastSharedPtr<FWebAPICodeGenOperation>(CodeGenObject))
650       Иначе
650         Если (CodeGenObjectType == TEXT("Class"))
652           Записывает в ElementJson значение ToJson(StaticCastSharedPtr<FWebAPICodeGenClass>(CodeGenObject))
654   Вызывает OutJson.Add(MakeShared<FJsonValueObject>(ElementJson))
```

<a id="sym-358603"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ExecuteOnGameThread

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 660 · function

```
TFuture<ResultType> UE::WebAPI::Generator::LiquidJS::Private::ExecuteOnGameThread(const TFunction<ResultType ()> & Function)
```

AST · строки 660–678

```
662 Объявляет — TSharedRef<TPromise<ResultType>, ESPMode::ThreadSafe> Promise = MakeShared<TPromise<ResultType>>();
663 Объявляет — TFunction<void()> PromiseKeeper = [Promise, Function] { Promise->SetValue(Function()); };
669 Если (!IsInGameThread())
671   Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(PromiseKeeper))
673 Иначе
675   Вызывает PromiseKeeper()
677 Возвращает Promise->GetFuture()
```

<a id="sym-358604"></a>

## UE::WebAPI::Generator::LiquidJS::Private::ExecuteOnGameThread::__anon5c16364d0c02

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 665 · function

```
UE::WebAPI::Generator::LiquidJS::Private::ExecuteOnGameThread::__anon5c16364d0c02
```

Лямбда AST · строки 665–667

```
664 Захват лямбды — [Promise, Function]
666 Вызывает Promise->SetValue(Function())
```

<a id="sym-358605"></a>

## UWebAPILiquidJSCodeGenerator::IsAvailable

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 685 · function

```
TFuture<bool> UWebAPILiquidJSCodeGenerator::IsAvailable()
```

AST · строки 685–728

```
687 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShared<TPromise<bool>, ESPMode::ThreadSafe>();
689 Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
691 Объявляет — const FString URL = GetMutableDefault<UWebAPILiquidJSSettings>()->GetServiceUrl(TEXT("/api/ping"));
693 Объявляет — const TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Request = HttpModule.CreateRequest();
694 Вызывает Request->SetVerb(TEXT("GET"))
695 Вызывает Request->SetURL(URL)
696 Вызывает Request->SetHeader(TEXT("User-Agent"), TEXT("X-UnrealEngine-Agent"))
697 Вызывает Request->SetHeader(TEXT("Accept"), TEXT("application/json"))
698 Вызывает Request->SetHeader(TEXT("Accept-Encoding"), TEXT("identity"))
699 Вызывает Request->SetTimeout(10.0f)
701 Объявляет — std::atomic<bool> bHasRetried = false;
703 Вызывает Request->OnProcessRequestComplete().BindLambda( [Promise, &bHasRetried, Request](FHttpRequestPtr, FHttpResponsePtr InResponse, bool bInWasSuccessful) { if(bInWasSuccessful && EHttpResponseCodes::IsOk(InResponse->GetResponseCode())) { Promise->SetValue(true); } else { if(!bHasRetried.load(std::memory_order_relaxed)) { // Try starting bool bRetryResult = FModuleManager::Get().GetModulePtr<FWebAPILiquidJSModule>(TEXT("WebAPILiquidJS"))->TryStartWebApp(); bHasRetried.store(true, std::memory_order_relaxed); Request->ProcessRequest(); return; } Promise->SetValue(false); } })
725 Вызывает Request->ProcessRequest()
727 Возвращает Promise->GetFuture()
```

<a id="sym-358606"></a>

## UWebAPILiquidJSCodeGenerator::IsAvailable::__anon5c16364d0d02

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 705 · function

```
UWebAPILiquidJSCodeGenerator::IsAvailable::__anon5c16364d0d02(FHttpRequestPtr, FHttpResponsePtr InResponse, bool bInWasSuccessful)
```

Лямбда AST · строки 705–723

```
704 Захват лямбды — [Promise, &bHasRetried, Request]
706 Если (bInWasSuccessful && EHttpResponseCodes::IsOk(InResponse->GetResponseCode()))
708   Вызывает Promise->SetValue(true)
710 Иначе
712   Если (!bHasRetried.load(std::memory_order_relaxed))
715     Объявляет — bool bRetryResult = FModuleManager::Get().GetModulePtr<FWebAPILiquidJSModule>(TEXT("WebAPILiquidJS"))->TryStartWebApp();
716     Вызывает bHasRetried.store(true, std::memory_order_relaxed)
717     Вызывает Request->ProcessRequest()
718     Завершает вызов без значения
721   Вызывает Promise->SetValue(false)
```

<a id="sym-358607"></a>

## UWebAPILiquidJSCodeGenerator::GenerateFile

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 730 · function

```
TFuture<EWebAPIGenerationResult> UWebAPILiquidJSCodeGenerator::GenerateFile(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenFile> & InFile)
```

AST · строки 730–827

```
732 Вызывает check(InDefinition.IsValid())
734 Объявляет — const TSharedRef<TPromise<EWebAPIGenerationResult>, ESPMode::ThreadSafe> Promise = MakeShared<TPromise<EWebAPIGenerationResult>, ESPMode::ThreadSafe>();
736 Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
738 Объявляет — const FString FileType = InFile->FileType.EndsWith(TEXT("h")) ? TEXT("decl") : TEXT("defn");
742 Объявляет — const FString URL = GetDefault<UWebAPILiquidJSSettings>()->GetServiceUrl(TEXT("api/gen/") + FileType);
744 Объявляет — const TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Request = HttpModule.CreateRequest();
745 Вызывает Request->SetVerb(TEXT("POST"))
746 Вызывает Request->SetURL(URL)
747 Вызывает Request->SetHeader(TEXT("User-Agent"), TEXT("X-UnrealEngine-Agent"))
748 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
749 Вызывает Request->SetHeader(TEXT("Accept"), TEXT("application/json"))
750 Вызывает Request->SetHeader(TEXT("Accept-Encoding"), TEXT("identity"))
752 Объявляет — const TSharedPtr<FJsonObject> FileJson = UE::WebAPI::Generator::LiquidJS::Private::ToJson(InFile);
753 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
754   Объявляет — bool bWriteResult = InDefinition->GetGeneratorSettings().bWriteResult;
755   Ветка препроцессора — #else
756     Объявляет — bool bWriteResult = true;
759 Объявляет — FString JsonString;
760 Объявляет — const TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&JsonString);
761 Вызывает FJsonSerializer::Serialize(FileJson.ToSharedRef(), Writer)
763 Вызывает Request->SetContentAsString(JsonString)
765 Вызывает Request->OnProcessRequestComplete().BindLambda( [Promise, InFile, bWriteResult, InDefinition](FHttpRequestPtr, FHttpResponsePtr InResponse, bool bInWasSuccessful) { if(bInWasSuccessful && InResponse->GetResponseCode() == 200) { const FString GeneratedCodeString = InResponse->GetContentAsString(); // Write the result to the original schema objects (allows for visualization and debug of generated code) Algo::ForEach(InFile->SchemaObjects, [&GeneratedCodeString](const TWeakObjectPtr<UObject>& InSchemaObject) { if(InSchemaObject.IsValid()) { const TScriptInterface<IWebAPISchemaObjectInterface> AsInterface = InSchemaObject.Get(); AsInterface.GetInterface()->AppendCodeText(GeneratedCodeString); } }); if(bWriteResult) { FFileHelper::SaveStringToFile(GeneratedCodeString, *InFile->GetFullPath()); } Promise->SetValue(EWebAPIGenerationResult::Succeeded); } else { const FString JsonString = InResponse->GetContentAsString(); const TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonString); FFormatNamedArguments Args; Args.Add(TEXT("Code"), InResponse->GetResponseCode()); Args.Add(TEXT("Url"), FText::FromString(InResponse->GetURL())); TSharedPtr<FJsonObject> JsonObject; if (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid()) { FString ErrorName; JsonObject->TryGetStringField(TEXT("errorName"), ErrorName); FString Message; JsonObject->TryGetStringField(TEXT("message"), Message); FString Stack; JsonObject->TryGetStringField(TEXT("stack"), Stack); Args.Add(TEXT("Error"), FText::FromString(ErrorName)); Args.Add(TEXT("Message"), FText::FromString(Message)); Args.Add(TEXT("StackTrace"), FText::FromString(Stack)); InDefinition->GetMessageLog()->LogError(FText::Format(LOCTEXT("HttpErrorWithMessage", "HTTP Response Code: {Code}\nError: {Error}\nMessage: {Message}\nStackTrace: {StackTrace}"), Args), UWebAPILiquidJSCodeGenerator::LogName); } else { InDefinition->GetMessageLog()->LogError(FText::Format(LOCTEXT("HttpError", "HTTP Response Code: {Code}\nUrl: {Url}"), Args), UWebAPILiquidJSCodeGenerator::LogName); } Promise->SetValue(EWebAPIGenerationResult::Failed); } })
824 Вызывает Request->ProcessRequest()
826 Возвращает Promise->GetFuture()
```

<a id="sym-358608"></a>

## UWebAPILiquidJSCodeGenerator::GenerateFile::__anon5c16364d0e02

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 767 · function

```
UWebAPILiquidJSCodeGenerator::GenerateFile::__anon5c16364d0e02(FHttpRequestPtr, FHttpResponsePtr InResponse, bool bInWasSuccessful)
```

Лямбда AST · строки 767–822

```
766 Захват лямбды — [Promise, InFile, bWriteResult, InDefinition]
768 Если (bInWasSuccessful && InResponse->GetResponseCode() == 200)
770   Объявляет — const FString GeneratedCodeString = InResponse->GetContentAsString();
773   Вызывает Algo::ForEach(InFile->SchemaObjects, [&GeneratedCodeString](const TWeakObjectPtr<UObject>& InSchemaObject) { if(InSchemaObject.IsValid()) { const TScriptInterface<IWebAPISchemaObjectInterface> AsInterface = InSchemaObject.Get(); AsInterface.GetInterface()->AppendCodeText(GeneratedCodeString); } })
782   Если (bWriteResult)
784     Вызывает FFileHelper::SaveStringToFile(GeneratedCodeString, *InFile->GetFullPath())
787   Вызывает Promise->SetValue(EWebAPIGenerationResult::Succeeded)
789 Иначе
791   Объявляет — const FString JsonString = InResponse->GetContentAsString();
792   Объявляет — const TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonString);
794   Объявляет — FFormatNamedArguments Args;
795   Вызывает Args.Add(TEXT("Code"), InResponse->GetResponseCode())
796   Вызывает Args.Add(TEXT("Url"), FText::FromString(InResponse->GetURL()))
798   Объявляет — TSharedPtr<FJsonObject> JsonObject;
799   Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
801     Объявляет — FString ErrorName;
802     Вызывает JsonObject->TryGetStringField(TEXT("errorName"), ErrorName)
804     Объявляет — FString Message;
805     Вызывает JsonObject->TryGetStringField(TEXT("message"), Message)
807     Объявляет — FString Stack;
808     Вызывает JsonObject->TryGetStringField(TEXT("stack"), Stack)
810     Вызывает Args.Add(TEXT("Error"), FText::FromString(ErrorName))
811     Вызывает Args.Add(TEXT("Message"), FText::FromString(Message))
812     Вызывает Args.Add(TEXT("StackTrace"), FText::FromString(Stack))
813     Вызывает InDefinition->GetMessageLog()->LogError(FText::Format(LOCTEXT("HttpErrorWithMessage", "HTTP Response Code: {Code}\nError: {Error}\nMessage: {Message}\nStackTrace: {StackTrace}"), Args), UWebAPILiquidJSCodeGenerator::LogName)
815   Иначе
817     Вызывает InDefinition->GetMessageLog()->LogError(FText::Format(LOCTEXT("HttpError", "HTTP Response Code: {Code}\nUrl: {Url}"), Args), UWebAPILiquidJSCodeGenerator::LogName)
820   Вызывает Promise->SetValue(EWebAPIGenerationResult::Failed)
```

<a id="sym-358609"></a>

## UWebAPILiquidJSCodeGenerator::GenerateFile::__anon5c16364d0e02::__anon5c16364d0f02

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.cpp, строка 774 · function

```
UWebAPILiquidJSCodeGenerator::GenerateFile::__anon5c16364d0e02::__anon5c16364d0f02(const TWeakObjectPtr<UObject>& InSchemaObject)
```

Лямбда AST · строки 774–780

```
773 Захват лямбды — [&GeneratedCodeString]
775 Если (InSchemaObject.IsValid())
777   Объявляет — const TScriptInterface<IWebAPISchemaObjectInterface> AsInterface = InSchemaObject.Get();
778   Вызывает AsInterface.GetInterface()->AppendCodeText(GeneratedCodeString)
```

<a id="sym-358610"></a>

## UWebAPILiquidJSCodeGenerator::IsAvailable

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.h, строка 19 · prototype

```
TFuture<bool> UWebAPILiquidJSCodeGenerator::IsAvailable()
```

[Разбор связанной реализации](symbols-0359.md#sym-358605)

<a id="sym-358611"></a>

## UWebAPILiquidJSCodeGenerator::GenerateFile

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSCodeGenerator.h, строка 20 · prototype

```
TFuture<EWebAPIGenerationResult> UWebAPILiquidJSCodeGenerator::GenerateFile(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenFile> & InFile)
```

[Разбор связанной реализации](symbols-0359.md#sym-358607)

<a id="sym-358612"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogWebAPILiquidJS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-358613"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebAPILiquidJS,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-358614"></a>

## FWebAPILiquidJSModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSModule.cpp, строка 13 · function

```
void FWebAPILiquidJSModule::StartupModule()
```

AST · строки 13–25

```
15 Объявляет — IWebAPIEditorModuleInterface& WebAPIEditorModule = IWebAPIEditorModuleInterface::Get();
17 Вызывает WebAPIEditorModule.AddCodeGenerator(TEXT("LiquidJS"), UWebAPILiquidJSCodeGenerator::StaticClass())
19 Записывает в WebApp значение MakeShared<FWebAPILiquidJSProcess>()
20 Объявляет — TSharedPtr<FWebAPILiquidJSProcess> WebAppLocal = WebApp;
21 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([WebAppLocal] { WebAppLocal->TryStart(); })
```

<a id="sym-358615"></a>

## FWebAPILiquidJSModule::StartupModule::__anon600d9db10102

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSModule.cpp, строка 22 · function

```
FWebAPILiquidJSModule::StartupModule::__anon600d9db10102
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [WebAppLocal]
23 Вызывает WebAppLocal->TryStart()
```

<a id="sym-358616"></a>

## FWebAPILiquidJSModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSModule.cpp, строка 27 · function

```
void FWebAPILiquidJSModule::ShutdownModule()
```

AST · строки 27–38

```
29 Вызывает WebApp->Shutdown()
30 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
32 Объявляет — static FName WebAPIEditorModuleName = TEXT("WebAPIEditorModule");
33 Если (FModuleManager::Get().IsModuleLoaded(WebAPIEditorModuleName))
35   Объявляет — IWebAPIEditorModuleInterface& WebAPIEditorModule = IWebAPIEditorModuleInterface::Get();
36   Вызывает WebAPIEditorModule.RemoveCodeGenerator(TEXT("LiquidJS"))
```

<a id="sym-358617"></a>

## FWebAPILiquidJSModule::TryStartWebApp

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSModule.cpp, строка 40 · function

```
bool FWebAPILiquidJSModule::TryStartWebApp() const
```

AST · строки 40–52

```
42 Если (!WebApp.IsValid())
44   Возвращает false
46 Иначе
46   Если (WebApp->GetStatus() >= FWebAPILiquidJSProcess::EStatus::Launching)
48     Возвращает true
51 Возвращает WebApp->TryStart()
```

<a id="sym-358618"></a>

## FWebAPILiquidJSModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSModule.h, строка 13 · prototype

```
void FWebAPILiquidJSModule::StartupModule()
```

[Разбор связанной реализации](symbols-0359.md#sym-358614)

<a id="sym-358619"></a>

## FWebAPILiquidJSModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSModule.h, строка 14 · prototype

```
void FWebAPILiquidJSModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0359.md#sym-358616)

<a id="sym-358620"></a>

## FWebAPILiquidJSModule::TryStartWebApp

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSModule.h, строка 16 · prototype

```
bool FWebAPILiquidJSModule::TryStartWebApp() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358617)

<a id="sym-358621"></a>

## FWebAPILiquidJSProcess::FWebAPILiquidJSProcess

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 16 · function

```
FWebAPILiquidJSProcess::FWebAPILiquidJSProcess()
```

AST · строки 16–20

```
17 Инициализирует — : Status(EStatus::Stopped) , bForceBuildWebApp(false)
19 Пустое тело функции.
```

<a id="sym-358622"></a>

## FWebAPILiquidJSProcess::TryStart

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 22 · function

```
bool FWebAPILiquidJSProcess::TryStart()
```

AST · строки 22–50

```
24 Вызывает Shutdown()
26 Записывает в Status значение EStatus::Launching
28 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
30 Объявляет — const FString WebApp = IPluginManager::Get().FindPlugin("WebAPI")->GetBaseDir() / TEXT("WebAPIGeneratorApp");
31 Записывает в Root значение PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*WebApp)
33 Если (!PlatformFile.DirectoryExists(*Root))
35   Вызывает UE_LOGF(LogWebAPILiquidJS, Warning, "WebAPIGeneratorApp folder doesn't exist (%ls)", *Root)
36   Возвращает false
39 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
40 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
41 Записывает в NotificationConfig.TitleText значение LOCTEXT("WebAPILiquidJS_Launch", "Launching WebAPILiquidJS")
42 Ветка препроцессора — #if !NO_LOGGING
43   Записывает в NotificationConfig.LogCategory значение &LogWebAPILiquidJS
45 Записывает в NotificationConfig.bIsHeadless значение false
46 Записывает в TaskNotification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
48 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FWebAPILiquidJSProcess"), 8 * 1024, TPri_BelowNormal)
49 Возвращает true
```

<a id="sym-358623"></a>

## FWebAPILiquidJSProcess::Shutdown

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 52 · function

```
void FWebAPILiquidJSProcess::Shutdown()
```

AST · строки 52–70

```
54 Записывает в Status значение EStatus::Stopped
56 Вызывает SetExternalLoggerEnabled(false)
58 Если (Process.IsValid())
60   Вызывает FPlatformProcess::TerminateProc(Process, true)
61   Вызывает Process.Reset()
64 Если (Thread)
66   Вызывает Thread->Kill(true)
67   Операция — delete Thread
68   Записывает в Thread значение nullptr
```

<a id="sym-358624"></a>

## FWebAPILiquidJSProcess::GetStatus

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 72 · function

```
FWebAPILiquidJSProcess::EStatus FWebAPILiquidJSProcess::GetStatus() const
```

Возвращает результат Status.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Status.load()
```

<a id="sym-358625"></a>

## FWebAPILiquidJSProcess::SetExternalLoggerEnabled

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 77 · function

```
void FWebAPILiquidJSProcess::SetExternalLoggerEnabled(bool bEnableExternalLog) const
```

AST · строки 77–89

```
79 Если (bEnableExternalLog)
81   Объявляет — const UWebAPILiquidJSSettings* Settings = GetDefault<UWebAPILiquidJSSettings>();
83   Объявляет — const TSharedRef<FInternetAddr> Address = ISocketSubsystem::Get()->CreateInternetAddr();
85   Объявляет — bool bIsValidIp = false;
86   Вызывает Address->SetIp(TEXT("127.0.0.1"), bIsValidIp)
87   Вызывает Address->SetPort(Settings->Port + 2)
```

<a id="sym-358626"></a>

## FWebAPILiquidJSProcess::Run

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 91 · function

```
uint32 FWebAPILiquidJSProcess::Run()
```

AST · строки 91–285

```
93 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
95 Ветка препроцессора — #if PLATFORM_WINDOWS
96   Объявляет — const FString StartScript = Root / TEXT("Start.bat");
97   Ветка препроцессора — #elif PLATFORM_MAC
98     Объявляет — const FString StartScript = Root / TEXT("Start.command");
99     Ветка препроцессора — #else
100       Объявляет — const FString StartScript = Root / TEXT("Start.sh");
103 Объявляет — const FText ErrorTitle = LOCTEXT("WebAPILiquidJS_ErrorTitle", "Failed to Launch the WebAPILiquidJS process");
105 Если (!PlatformFile.FileExists(*StartScript))
107   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("WebAPILiquidJS_FilesMissing", "Missing files in WebAPIGeneratorApp folder"), false )
112   Записывает в Status значение EStatus::Error
113   Возвращает 0
116 Объявляет — const UWebAPILiquidJSSettings* Settings = GetDefault<UWebAPILiquidJSSettings>();
118 Объявляет — FString Args = FString::Printf(TEXT("--port %d --uews %d --uehttp %d --monitor "), Settings->Port, Settings->WebSocketServerPort, Settings->HttpServerPort);
123 Если (Settings->bForceWebAppBuildAtStartup || bForceBuildWebApp)
125   Вызывает Args.Append(TEXT("--build "))
128 Если (Settings->bWebAppLogRequestDuration)
130   Вызывает Args.Append(TEXT("--log "))
133 Объявляет — void* ReadPipe = nullptr;
134 Объявляет — void* WritePipe = nullptr;
136 Если (!FPlatformProcess::CreatePipe(ReadPipe, WritePipe))
138   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("WebAPILiquidJS_PipeFailed", "Failed to create Pipes for the WebAPILiquidJS process"), false )
143   Записывает в Status значение EStatus::Error
144   Возвращает 0
147 Вызывает check(ReadPipe)
148 Вызывает check(WritePipe)
150 Записывает в Process значение FPlatformProcess::CreateProc( *StartScript, /* Path to start script */ *Args, /* Arguments with port numbers */ false, /* bLaunchDetached */ true, /* bLaunchHidden */ true, /* bLaunchReallyHidden */ nullptr, /* OutProcessID */ 0, /* PriorityModifier */ *Root, /* OptionalWorkingDirectory */ WritePipe /* PipeWriteChild */ )
162 Если (!Process.IsValid())
164   Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
165   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("WebAPILiquidJS_LaunchFailed", "Failed to start WebAPILiquidJS process"), false )
171   Записывает в Status значение EStatus::Error
172   Возвращает 0
175 Объявляет — bool bLoadDone = false;
176 Объявляет — auto LogReadPipe = [&](void* InReadPipe) { const FString ProcessOutput = FPlatformProcess::ReadPipe(InReadPipe); if (ProcessOutput.Len() > 0) { TArray<FString> Lines; ProcessOutput.ParseIntoArray(Lines, TEXT("\n"), false); for (const FString& Line : Lines) { if (Line.Len() == 0) { continue; } if (!bLoadDone) { if (Line.StartsWith(TEXT("ERROR: "))) { bLoadDone = true; const FString ErrorMessage = Line.Mid(7); TaskNotification->SetComplete(ErrorTitle, FText::FromString(ErrorMessage), false); Status = EStatus::Error; } else if (Line.StartsWith(TEXT("DONE: "))) { bLoadDone = true; const FString CompleteMessage = Line.Mid(6); TaskNotification->SetComplete( LOCTEXT("WebAPILiquidJS_SuccessTitle", "WebAPILiquidJS is running"), FText::FromString(CompleteMessage), true); Status = EStatus::Running; if (Settings->bWebAppLogRequestDuration) { SetExternalLoggerEnabled(true); } } else { TaskNotification->SetProgressText(FText::FromString(Line)); } } else { UE_LOGF(LogWebAPILiquidJS, Log, "%ls", *Line); } } } return ProcessOutput.Len(); };
230 Вызывает UE_LOGF(LogWebAPILiquidJS, Log, "WebApp started, initial launch will take longer as it will be building the WebApp")
232 Цикл с условием — while (FPlatformProcess::IsProcRunning(Process))
234   Объявляет — const int32 BytesRead = LogReadPipe(ReadPipe);
235   Если (!BytesRead)
237     Вызывает FPlatformProcess::Sleep(0.2f)
242 Вызывает LogReadPipe(ReadPipe)
244 Если (!bLoadDone)
246   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("WebAPILiquidJS_LaunchFailed2", "WebApp exited"), false )
252 Иначе
254   Вызывает UE_LOGF(LogWebAPILiquidJS, Log, "WebApp exited")
257 Объявляет — EStatus PreStopStatus = Status;
258 Записывает в Status значение EStatus::Stopped
260 Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
261 Вызывает Process.Reset()
264 Если (PreStopStatus == EStatus::Error && !bForceBuildWebApp && !Settings->bForceWebAppBuildAtStartup)
266   Записывает в bForceBuildWebApp значение true
268   Вызывает Async(EAsyncExecution::TaskGraphMainThread, [this]() { FAsyncTaskNotificationConfig NotificationConfig; NotificationConfig.TitleText = LOCTEXT("WebAPILiquidJS_Launch", "Launching WebAPILiquidJS"); #if !NO_LOGGING NotificationConfig.LogCategory = &LogWebAPILiquidJS; #endif NotificationConfig.bIsHeadless = false; TaskNotification.Reset(); TaskNotification = MakeUnique<FAsyncTaskNotification>(NotificationConfig); }).Wait()
281   Возвращает Run()
284 Возвращает 0
```

<a id="sym-358627"></a>

## FWebAPILiquidJSProcess::Run::__anon6d42ed8a0102

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 177 · function

```
FWebAPILiquidJSProcess::Run::__anon6d42ed8a0102(void* InReadPipe)
```

Лямбда AST · строки 177–228

```
176 Захват лямбды — [&]
178 Объявляет — const FString ProcessOutput = FPlatformProcess::ReadPipe(InReadPipe);
179 Если (ProcessOutput.Len() > 0)
181   Объявляет — TArray<FString> Lines;
182   Вызывает ProcessOutput.ParseIntoArray(Lines, TEXT("\n"), false)
184   Перебор — for (const FString& Line : Lines)
186     Если (Line.Len() == 0)
188       Переходит к следующей итерации — continue;
191     Если (!bLoadDone)
193       Если (Line.StartsWith(TEXT("ERROR: ")))
195         Записывает в bLoadDone значение true
196         Объявляет — const FString ErrorMessage = Line.Mid(7);
197         Вызывает TaskNotification->SetComplete(ErrorTitle, FText::FromString(ErrorMessage), false)
198         Записывает в Status значение EStatus::Error
200       Иначе
200         Если (Line.StartsWith(TEXT("DONE: ")))
202           Записывает в bLoadDone значение true
203           Объявляет — const FString CompleteMessage = Line.Mid(6);
204           Вызывает TaskNotification->SetComplete( LOCTEXT("WebAPILiquidJS_SuccessTitle", "WebAPILiquidJS is running"), FText::FromString(CompleteMessage), true)
208           Записывает в Status значение EStatus::Running
210           Если (Settings->bWebAppLogRequestDuration)
212             Вызывает SetExternalLoggerEnabled(true)
215         Иначе
217           Вызывает TaskNotification->SetProgressText(FText::FromString(Line))
220     Иначе
222       Вызывает UE_LOGF(LogWebAPILiquidJS, Log, "%ls", *Line)
227 Возвращает ProcessOutput.Len()
```

<a id="sym-358628"></a>

## FWebAPILiquidJSProcess::Run::__anon6d42ed8a0202

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.cpp, строка 269 · function

```
FWebAPILiquidJSProcess::Run::__anon6d42ed8a0202()
```

Лямбда AST · строки 269–279

```
268 Захват лямбды — [this]
270 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
271 Записывает в NotificationConfig.TitleText значение LOCTEXT("WebAPILiquidJS_Launch", "Launching WebAPILiquidJS")
272 Ветка препроцессора — #if !NO_LOGGING
273   Записывает в NotificationConfig.LogCategory значение &LogWebAPILiquidJS
275 Записывает в NotificationConfig.bIsHeadless значение false
277 Вызывает TaskNotification.Reset()
278 Записывает в TaskNotification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
```

<a id="sym-358629"></a>

## FWebAPILiquidJSProcess::FWebAPILiquidJSProcess

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.h, строка 26 · prototype

```
FWebAPILiquidJSProcess::FWebAPILiquidJSProcess()
```

[Разбор связанной реализации](symbols-0359.md#sym-358621)

<a id="sym-358630"></a>

## FWebAPILiquidJSProcess::~FWebAPILiquidJSProcess

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.h, строка 28 · prototype

```
FWebAPILiquidJSProcess::~FWebAPILiquidJSProcess()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-358631"></a>

## FWebAPILiquidJSProcess::TryStart

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.h, строка 31 · prototype

```
bool FWebAPILiquidJSProcess::TryStart()
```

[Разбор связанной реализации](symbols-0359.md#sym-358622)

Комментарий исходника

```
Starts the webapp external process, first launch will take some time as it needs to compile the webapp
```

<a id="sym-358632"></a>

## FWebAPILiquidJSProcess::Shutdown

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.h, строка 34 · prototype

```
void FWebAPILiquidJSProcess::Shutdown()
```

[Разбор связанной реализации](symbols-0359.md#sym-358623)

Комментарий исходника

```
Shutdown the webapp external process
```

<a id="sym-358633"></a>

## FWebAPILiquidJSProcess::GetStatus

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.h, строка 37 · prototype

```
EStatus FWebAPILiquidJSProcess::GetStatus() const
```

[Разбор связанной реализации](symbols-0359.md#sym-358624)

Комментарий исходника

```
Get the webapp's status.
```

<a id="sym-358634"></a>

## FWebAPILiquidJSProcess::SetExternalLoggerEnabled

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.h, строка 40 · prototype

```
void FWebAPILiquidJSProcess::SetExternalLoggerEnabled(bool bEnableExternalLog) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358625)

Комментарий исходника

```
Enable / disable external logger
```

<a id="sym-358635"></a>

## FWebAPILiquidJSProcess::Run

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSProcess.h, строка 43 · prototype

```
uint32 FWebAPILiquidJSProcess::Run()
```

[Разбор связанной реализации](symbols-0359.md#sym-358626)

<a id="sym-358636"></a>

## UWebAPILiquidJSSettings::GetServiceUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSSettings.cpp, строка 5 · function

```
FString UWebAPILiquidJSSettings::GetServiceUrl(const FString & InSubPath)
```

AST · строки 5–24

```
8 Объявляет — FString SubPath = InSubPath;
9 Вызывает SubPath.RemoveFromStart(TEXT("/"))
11 Если (Port != FormattedWithPort)
13   Записывает в FormattedServiceUrl значение FString::Format(*ServiceUrl, FStringFormatNamedArguments( {{ TEXT("Port"), Port }} ))
16   Вызывает FormattedServiceUrl.RemoveFromEnd(TEXT("/"))
17   Записывает в FormattedWithPort значение Port
19   Вызывает check(!FormattedServiceUrl.Contains(TEXT("{")))
20   Вызывает check(!FormattedServiceUrl.Contains(TEXT("}")))
23 Возвращает FormattedServiceUrl + TEXT("/") + SubPath
```

<a id="sym-358637"></a>

## UWebAPILiquidJSSettings::GetServiceUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSSettings.cpp, строка 26 · function

```
FString UWebAPILiquidJSSettings::GetServiceUrl(const FString & InSubPath) const
```

AST · строки 26–38

```
28 Если (Port != FormattedWithPort)
31   Вызывает checkNoEntry()
34 Объявляет — FString SubPath = InSubPath;
35 Вызывает SubPath.RemoveFromStart(TEXT("/"))
37 Возвращает FormattedServiceUrl + TEXT("/") + SubPath
```

<a id="sym-358638"></a>

## UWebAPILiquidJSSettings::GetContainerName

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSSettings.h, строка 15 · function

```
FName UWebAPILiquidJSSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FName("Project")
```

<a id="sym-358639"></a>

## UWebAPILiquidJSSettings::GetCategoryName

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSSettings.h, строка 16 · function

```
FName UWebAPILiquidJSSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FName("Plugins")
```

<a id="sym-358640"></a>

## UWebAPILiquidJSSettings::GetServiceUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSSettings.h, строка 47 · prototype

```
FString UWebAPILiquidJSSettings::GetServiceUrl(const FString & InSubPath={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358636)

Комментарий исходника

```
Returns a formatted Url.
```

<a id="sym-358641"></a>

## UWebAPILiquidJSSettings::GetServiceUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/Private/WebAPILiquidJSSettings.h, строка 50 · prototype

```
FString UWebAPILiquidJSSettings::GetServiceUrl(const FString & InSubPath={}) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358637)

Комментарий исходника

```
Returns a formatted Url.
```

<a id="sym-358642"></a>

## UWebAPIOpenAPIFactoryBase::UWebAPIOpenAPIFactoryBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Factories/WebAPIOpenAPIFactoryBase.cpp, строка 10 · function

```
UWebAPIOpenAPIFactoryBase::UWebAPIOpenAPIFactoryBase()
```

AST · строки 10–13

```
12 Вызывает Formats.Add(TEXT("json;JavaScript Object Notation"))
```

<a id="sym-358643"></a>

## UWebAPIOpenAPIFactoryBase::IsValidFileExtension

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Factories/WebAPIOpenAPIFactoryBase.cpp, строка 15 · function

```
bool UWebAPIOpenAPIFactoryBase::IsValidFileExtension(const FString & InFileExtension) const
```

AST · строки 15–18

```
17 Возвращает InFileExtension.Equals(JsonFileType.ToString(), ESearchCase::IgnoreCase)
```

<a id="sym-358644"></a>

## UWebAPIOpenAPIFactoryBase::UWebAPIOpenAPIFactoryBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Factories/WebAPIOpenAPIFactoryBase.h, строка 18 · prototype

```
UWebAPIOpenAPIFactoryBase::UWebAPIOpenAPIFactoryBase()
```

[Разбор связанной реализации](symbols-0359.md#sym-358642)

<a id="sym-358645"></a>

## UWebAPIOpenAPIFactoryBase::ImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Factories/WebAPIOpenAPIFactoryBase.h, строка 20 · prototype

```
TFuture<bool> UWebAPIOpenAPIFactoryBase::ImportWebAPI(UWebAPIDefinition * InDefinition,const FString & InFileName,const FString & InFileContents)
```

Реализация для этой записи пока не установлена.

<a id="sym-358646"></a>

## LoadFromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 30 · function

```
void LoadFromJson(const TSharedPtr<SchemaObjectType> & InSchemaObject,const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 30–33

```
32 Вызывает InSchemaObject->FromJson(InJsonObject.ToSharedRef())
```

<a id="sym-358647"></a>

## LoadFromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 36 · function

```
void LoadFromJson(const TSharedPtr<UE::WebAPI::OpenAPI::V3::FPathsObject> & InSchemaObject,const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 36–40

```
38 Объявляет — UE::WebAPI::OpenAPI::V3::FPathsObject& SchemaObject = InSchemaObject.ToSharedRef().Get();
39 Вызывает UE::Json::FromJson(InJsonObject.ToSharedRef(), SchemaObject)
```

<a id="sym-358648"></a>

## LoadFromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 43 · function

```
void LoadFromJson(TArray<TSharedPtr<SchemaObjectType>> & InSchemaObject,const TSharedPtr<FJsonValueArray> & InJsonValue)
```

AST · строки 43–55

```
45 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonArray = nullptr;
46 Если (InJsonValue->TryGetArray(JsonArray))
48   Перебор — for(const TSharedPtr<FJsonValue>& JsonItem : *JsonArray)
50     Объявляет — TSharedPtr<SchemaObjectType> SchemaObject = MakeShared<SchemaObjectType>();
51     Вызывает SchemaObject->FromJson(JsonItem->AsObject().ToSharedRef())
52     Вызывает InSchemaObject.Add(SchemaObject)
```

<a id="sym-358649"></a>

## TryAssign

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 59 · function

```
TEnableIf<!std::is_same_v<DestinationType,SourceType>,void>::Type TryAssign(TSharedPtr<DestinationType> & InDst,const TSharedPtr<SourceType> & InSrc)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-358650"></a>

## TryAssign

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 63 · function

```
TEnableIf<std::is_same_v<DestinationType,SourceType>,void>::Type TryAssign(TSharedPtr<DestinationType> & InDst,const TSharedPtr<SourceType> & InSrc)
```

Выполняет присваивание InDst из InSrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в InDst значение InSrc
```

<a id="sym-358651"></a>

## InitializeForFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 69 · function

```
TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> InitializeForFile(const FString & InFile,const TUniqueFunction<void (const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> &,const TSharedPtr<SchemaObjectType> &)> & InAttachFunc={})
```

AST · строки 69–99

```
73 Вызывает ensureAlways(FPaths::FileExists(InFile))
75 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(InFile);
77 Объявляет — TSharedPtr<SchemaObjectType> Input = MakeShared<SchemaObjectType>();
78 Вызывает LoadFromJson(Input, JsonObject)
80 Если (InAttachFunc)
82   Записывает в InputDefinition значение MakeShared<UE::WebAPI::OpenAPI::V3::FOpenAPIObject>()
83   Вызывает InAttachFunc(InputDefinition, Input)
85 Иначе
87   Вызывает TryAssign(InputDefinition, Input)
90 Записывает в OutputDefinition значение TStrongObjectPtr(NewObject<UWebAPIDefinition>())
94 Возвращает MakeShared<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter>( InputDefinition, OutputDefinition->GetWebAPISchema(), OutputDefinition->GetMessageLog().ToSharedRef(), OutputDefinition->GetProviderSettings())
```

<a id="sym-358652"></a>

## InitializeArrayForFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 102 · function

```
TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> InitializeArrayForFile(const FString & InFile,const TUniqueFunction<void (const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> &,const TArray<TSharedPtr<SchemaObjectType>> &)> & InAttachFunc={})
```

AST · строки 102–128

```
106 Вызывает ensureAlways(FPaths::FileExists(InFile))
108 Объявляет — TSharedPtr<FJsonValueArray> JsonValueArray = LoadJsonArray(InFile);
110 Объявляет — TArray<TSharedPtr<SchemaObjectType>> InputArray;
111 Вызывает LoadFromJson(InputArray, JsonValueArray)
113 Если (InAttachFunc)
115   Записывает в InputDefinition значение MakeShared<UE::WebAPI::OpenAPI::V3::FOpenAPIObject>()
116   Вызывает InAttachFunc(InputDefinition, InputArray)
119 Записывает в OutputDefinition значение TStrongObjectPtr(NewObject<UWebAPIDefinition>())
123 Возвращает MakeShared<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter>( InputDefinition, OutputDefinition->GetWebAPISchema(), OutputDefinition->GetMessageLog().ToSharedRef(), OutputDefinition->GetProviderSettings())
```

<a id="sym-358653"></a>

## GetSampleFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 130 · function

```
FString GetSampleFile(const FString & InName) const
```

AST · строки 130–140

```
132 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
133 Вызывает check(Plugin.IsValid())
135 Объявляет — FString FilePath = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Source"), TEXT("WebAPIOpenAPI"), TEXT("Private"), TEXT("Tests"), TEXT("Samples"), TEXT("V3"), InName + TEXT(".json"));
138 Вызывает ensure(FPaths::FileExists(FilePath))
139 Возвращает FilePath
```

<a id="sym-358654"></a>

## GetAPISample

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 142 · function

```
FString GetAPISample() const
```

AST · строки 142–145

```
144 Возвращает GetSampleFile(TEXT("petstore_V3"))
```

<a id="sym-358655"></a>

## LoadJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 147 · function

```
TSharedPtr<FJsonObject> LoadJson(const FString & InFile) const
```

AST · строки 147–165

```
149 Объявляет — FString FileContents;
150 Вызывает FFileHelper::LoadFileToString(FileContents, *InFile)
152 Объявляет — TSharedPtr<FJsonObject> JsonObject;
153 Если (FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(FileContents), JsonObject))
155   Возвращает JsonObject
158 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonValues;
159 Если (FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(FileContents), JsonValues))
161   Возвращает JsonValues.IsEmpty() ? nullptr : JsonValues[0]->AsObject()
164 Возвращает nullptr
```

<a id="sym-358656"></a>

## LoadJsonArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 167 · function

```
TSharedPtr<FJsonValueArray> LoadJsonArray(const FString & InFile) const
```

AST · строки 167–175

```
169 Объявляет — FString FileContents;
170 Вызывает FFileHelper::LoadFileToString(FileContents, *InFile)
172 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonValueArray;
173 Вызывает FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(FileContents), JsonValueArray)
174 Возвращает MakeShared<FJsonValueArray>(JsonValueArray)
```

<a id="sym-358657"></a>

## FindNamedModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 178 · function

```
TObjectPtr<OutputModelType> FindNamedModel(const TArray<TObjectPtr<InputModelType>> & InModels,const FString & InName) const
```

AST · строки 178–212

```
180 Операция — static_assert(TIsDerivedFrom<InputModelType, UWebAPIModelBase>::Value, "InputModelType is not derived from UWebAPIModelBase.");
181 Операция — static_assert(TIsDerivedFrom<OutputModelType, InputModelType>::Value, "OutputModelType is not derived from InputModelType.");
183 Объявляет — const TObjectPtr<InputModelType>* FoundModel = InModels.FindByPredicate([InName](const TObjectPtr<InputModelType> InModelBase) { // @note: order matters! if constexpr (std::is_base_of_v<UWebAPIParameter, InputModelType>) { if(const TObjectPtr<UWebAPIParameter> Parameter = Cast<UWebAPIParameter>(InModelBase)) { return Parameter->Name.ToString(true).Equals(InName); } } if constexpr (std::is_base_of_v<UWebAPIModel, InputModelType>) { if(const TObjectPtr<UWebAPIModel> Model = Cast<UWebAPIModel>(InModelBase)) { return Model->Name.ToString(true).Equals(InName); } } if constexpr (std::is_base_of_v<UWebAPIEnum, InputModelType>) { if(const TObjectPtr<UWebAPIEnum> Enum = Cast<UWebAPIEnum>(InModelBase)) { return Enum->Name.ToString(true).Equals(InName); } } return false; });
211 Возвращает FoundModel ? Cast<OutputModelType>(*FoundModel) : nullptr
```

<a id="sym-358658"></a>

## FindNamedModel::__anonf2f0a7270102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 184 · function

```
FindNamedModel::__anonf2f0a7270102(const TObjectPtr<InputModelType> InModelBase)
```

Лямбда AST · строки 184–209

```
183 Захват лямбды — [InName]
186 Если (std::is_base_of_v<UWebAPIParameter, InputModelType>)
188   Если (const TObjectPtr<UWebAPIParameter> Parameter = Cast<UWebAPIParameter>(InModelBase))
190     Возвращает Parameter->Name.ToString(true).Equals(InName)
193 Если (std::is_base_of_v<UWebAPIModel, InputModelType>)
195   Если (const TObjectPtr<UWebAPIModel> Model = Cast<UWebAPIModel>(InModelBase))
197     Возвращает Model->Name.ToString(true).Equals(InName)
200 Если (std::is_base_of_v<UWebAPIEnum, InputModelType>)
202   Если (const TObjectPtr<UWebAPIEnum> Enum = Cast<UWebAPIEnum>(InModelBase))
204     Возвращает Enum->Name.ToString(true).Equals(InName)
208 Возвращает false
```

<a id="sym-358659"></a>

## FindNamedModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 215 · function

```
TObjectPtr<OutputModelType> FindNamedModel(const TArray<TObjectPtr<OutputModelType>> & InModels,const FString & InName) const
```

AST · строки 215–248

```
217 Операция — static_assert(TIsDerivedFrom<OutputModelType, UWebAPIModelBase>::Value, "OutputModelType is not derived from UWebAPIModelBase.");
219 Объявляет — const TObjectPtr<OutputModelType>* FoundModel = InModels.FindByPredicate([InName](const TObjectPtr<OutputModelType> InModelBase) { // @note: order matters! if constexpr (std::is_base_of_v<UWebAPIParameter, OutputModelType>) { if(const TObjectPtr<UWebAPIParameter> Parameter = Cast<UWebAPIParameter>(InModelBase)) { return Parameter->Name.ToString(true).Equals(InName); } } if constexpr (std::is_base_of_v<UWebAPIModel, OutputModelType>) { if(const TObjectPtr<UWebAPIModel> Model = Cast<UWebAPIModel>(InModelBase)) { return Model->Name.ToString(true).Equals(InName); } } if constexpr (std::is_base_of_v<UWebAPIEnum, OutputModelType>) { if(const TObjectPtr<UWebAPIEnum> Enum = Cast<UWebAPIEnum>(InModelBase)) { return Enum->Name.ToString(true).Equals(InName); } } return false; });
247 Возвращает FoundModel ? Cast<OutputModelType>(*FoundModel) : nullptr
```

<a id="sym-358660"></a>

## FindNamedModel::__anonf2f0a7270202

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 220 · function

```
FindNamedModel::__anonf2f0a7270202(const TObjectPtr<OutputModelType> InModelBase)
```

Лямбда AST · строки 220–245

```
219 Захват лямбды — [InName]
222 Если (std::is_base_of_v<UWebAPIParameter, OutputModelType>)
224   Если (const TObjectPtr<UWebAPIParameter> Parameter = Cast<UWebAPIParameter>(InModelBase))
226     Возвращает Parameter->Name.ToString(true).Equals(InName)
229 Если (std::is_base_of_v<UWebAPIModel, OutputModelType>)
231   Если (const TObjectPtr<UWebAPIModel> Model = Cast<UWebAPIModel>(InModelBase))
233     Возвращает Model->Name.ToString(true).Equals(InName)
236 Если (std::is_base_of_v<UWebAPIEnum, OutputModelType>)
238   Если (const TObjectPtr<UWebAPIEnum> Enum = Cast<UWebAPIEnum>(InModelBase))
240     Возвращает Enum->Name.ToString(true).Equals(InName)
244 Возвращает false
```

<a id="sym-358661"></a>

## FindNamedProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 250 · function

```
TObjectPtr<UWebAPIProperty> FindNamedProperty(const TObjectPtr<UWebAPIModel> & InModel,const FString & InName,const FString & InTypeName={}) const
```

AST · строки 250–266

```
252 Объявляет — const TObjectPtr<UWebAPIProperty>* FoundProperty = InModel->Properties.FindByPredicate([InName, InTypeName](const TObjectPtr<UWebAPIProperty> InProperty) { if(InTypeName.IsEmpty()) { return InProperty->Name.ToString(true).Equals(InName); } else { return InProperty->Name.ToString(true).Equals(InName) && InProperty->Type.ToString(true).Equals(InTypeName); } });
265 Возвращает FoundProperty ? *FoundProperty : nullptr
```

<a id="sym-358662"></a>

## FindNamedProperty::__anonf2f0a7270302

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 253 · function

```
FindNamedProperty::__anonf2f0a7270302(const TObjectPtr<UWebAPIProperty> InProperty)
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [InName, InTypeName]
254 Если (InTypeName.IsEmpty())
256   Возвращает InProperty->Name.ToString(true).Equals(InName)
258 Иначе
260   Возвращает InProperty->Name.ToString(true).Equals(InName) && InProperty->Type.ToString(true).Equals(InTypeName)
```

<a id="sym-358663"></a>

## TestNull

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 269 · function

```
bool TestNull(const FString & What,TObjectPtr<ValueType> Pointer)
```

AST · строки 269–272

```
271 Возвращает FAutomationTestBase::TestNull(*What, Pointer.Get())
```

<a id="sym-358664"></a>

## TestNotNull

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 274 · function

```
bool TestNotNull(const FString & What,TObjectPtr<ValueType> Pointer)
```

AST · строки 274–277

```
276 Возвращает FAutomationTestBase::TestNotNull<ValueType>(*What, Pointer.Get())
```

<a id="sym-358665"></a>

## TestFoundProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 279 · function

```
bool TestFoundProperty(const FString & What,const TObjectPtr<UWebAPIModel> & InModel,const FString & InName,const FString & InTypeName={})
```

AST · строки 279–308

```
281 Объявляет — const TObjectPtr<UWebAPIProperty>* FoundProperty = InModel->Properties.FindByPredicate([InName, InTypeName](const TObjectPtr<UWebAPIProperty> InProperty) { if(InTypeName.IsEmpty()) { return InProperty->Name.ToString(true).Equals(InName); } else { return InProperty->Name.ToString(true).Equals(InName) && InProperty->Type.ToString(true).Equals(InTypeName); } });
294 Если (FoundProperty == nullptr)
296   Если (InTypeName.IsEmpty())
298     Вызывает AddError(FString::Printf(TEXT("Expected a property named '%s'."), *InName), 1)
300   Иначе
302     Вызывает AddError(FString::Printf(TEXT("Expected a property named '%s' of type '%s'."), *InName, *InTypeName), 1)
304   Возвращает false
307 Возвращает TestTrue(What, true)
```

<a id="sym-358666"></a>

## TestFoundProperty::__anonf2f0a7270402

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 282 · function

```
TestFoundProperty::__anonf2f0a7270402(const TObjectPtr<UWebAPIProperty> InProperty)
```

Лямбда AST · строки 282–292

```
281 Захват лямбды — [InName, InTypeName]
283 Если (InTypeName.IsEmpty())
285   Возвращает InProperty->Name.ToString(true).Equals(InName)
287 Иначе
289   Возвращает InProperty->Name.ToString(true).Equals(InName) && InProperty->Type.ToString(true).Equals(InTypeName)
```

<a id="sym-358667"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 311 · function

```
END_DEFINE_SPEC(FWebAPIOpenAPI3Spec)
```

Границы Ctags · строки 311–754

```
315 Вызывает BeforeEach([this] { //Factory.Reset(); InputDefinition.Reset(); OutputDefinition.Reset(); })
322 Вызывает Describe("Petstore", [this] { It("Parse", [this] { const FString FilePath = GetAPISample(); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FOpenAPIObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
334 Вызывает Describe("ComponentsObject", [this] { It("Converts", [this] { const FString FilePath = GetSampleFile("ComponentsObjectExample"); const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeForFile<UE::WebAPI::OpenAPI::V3::FOpenAPIObject>(FilePath); const bool bWasConverted = Converter->Convert(); if(TestTrue("ComponentsObject converted to WebAPI", bWasConverted)) { const TArray<TObjectPtr<UWebAPIModelBase>> AllConvertedModels = OutputDefinition->GetWebAPISchema()->Models; // Test Models { TArray<TObjectPtr<UWebAPIModel>> ConvertedModels; for(const TObjectPtr<UWebAPIModelBase>& Model : AllConvertedModels) { if(Model->IsA(UWebAPIModel::StaticClass())) { ConvertedModels.Add(Cast<UWebAPIModel>(Model)); } } // Can be populated with other models, ie. nested models so check that it contains AT LEAST 3 TestTrue("Converted 3 models", ConvertedModels.Num() >= 3); const TObjectPtr<UWebAPIModel> GeneralErrorModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("GeneralError")); if(TestNotNull("GeneralError model found", GeneralErrorModel)) { TestFoundProperty("Code property found", GeneralErrorModel, TEXT("Code"), TEXT("int32")); TestFoundProperty("Message property found", GeneralErrorModel, TEXT("Message"), TEXT("String")); } const TObjectPtr<UWebAPIModel> CategoryModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("Category")); if(TestNotNull("Category model found", CategoryModel)) { TestFoundProperty("Id property found", CategoryModel, TEXT("Id"), TEXT("int64")); TestFoundProperty("Name property found", CategoryModel, TEXT("Name"), TEXT("String")); } const TObjectPtr<UWebAPIModel> TagModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("Tag")); if(TestNotNull("Tag model found", TagModel)) { TestFoundProperty("Id property found", TagModel, TEXT("Id"), TEXT("int64")); TestFoundProperty("Name property found", TagModel, TEXT("Name"), TEXT("String")); } } } }); })
385 Вызывает Describe("PathsObject", [this] { It("Converts", [this] { const FString FilePath = GetSampleFile("PathsObjectExample"); const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeForFile<UE::WebAPI::OpenAPI::V3::FPathsObject>( FilePath, [](const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TSharedPtr<UE::WebAPI::OpenAPI::V3::FPathsObject>& InPathsObject) { InRootObject->Paths = *InPathsObject; }); const bool bWasConverted = Converter->Convert(); if(TestTrue("PathsObject converted to WebAPI", bWasConverted)) { const TMap<FString, TObjectPtr<UWebAPIService>> ConvertedServices = OutputDefinition->GetWebAPISchema()->Services; TestTrue("Converted 1 service", ConvertedServices.Num() >= 1); TArray<TObjectPtr<UWebAPIService>> ServiceArray; ConvertedServices.GenerateValueArray(ServiceArray); const TObjectPtr<UWebAPIService> FirstService = ServiceArray[0]; TestTrue("Service has 1 operation", FirstService->Operations.Num() >= 1); const TObjectPtr<UWebAPIOperation> GetPetsOperation = FirstService->Operations[0]; if(TestNotNull("Get Pets operation found", GetPetsOperation)) { TestTrue("Operation has 1 response", GetPetsOperation->Responses.Num() >= 1); const TObjectPtr<UWebAPIOperationResponse> FirstResponse = GetPetsOperation->Responses[0]; if(TestEqual("Response is for code 200", FirstResponse->Code, 200)) { TestTrue("Response has 1 property", FirstResponse->Properties.Num() >= 1); const TObjectPtr<UWebAPIProperty> FirstProperty = FirstResponse->Properties[0]; if(TestEqual("Response contains a property named Pets", FirstProperty->Name.ToString(true), TEXT("Pets"))) { TestTrue("Pets property is an array", FirstProperty->bIsArray); TestEqual("Pets property is stored in the message body", FirstResponse->Storage, EWebAPIResponseStorage::Body); } } } } }); })
431 Вызывает Describe("ServersObject", [this] { It("Converts with Variables", [this] { const FString FilePath = GetSampleFile("ServerObjectExample_Variables"); const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeArrayForFile<UE::WebAPI::OpenAPI::V3::FServerObject>( FilePath, [](const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TArray<TSharedPtr<UE::WebAPI::OpenAPI::V3::FServerObject>>& InServersObject) { InRootObject->Servers = InServersObject; }); const bool bWasConverted = Converter->Convert(); if(TestTrue("ServersObject converted to WebAPI", bWasConverted)) { const FString ExpectedUrl = TEXT("{username}.gigantic-server.com:{port}"); TestEqual(FString::Printf(TEXT("Host is \"%s\""), *ExpectedUrl), OutputDefinition->GetWebAPISchema()->Host, ExpectedUrl); } }); })
452 Вызывает Describe("InfoObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("InfoObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FInfoObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
464 Вызывает Describe("OpenAPIObject", [this] { It("Parse", [this] { }); })
472 Вызывает Describe("ContactObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("ContactObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FContactObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
484 Вызывает Describe("LicenseObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("LicenseObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FLicenseObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
498 Вызывает Describe("ServerVariableObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("ServerObjectExample_Variables"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FServerObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
510 Вызывает Describe("PathItemObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("PathItemObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FPathItemObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
522 Вызывает Describe("ResponseObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("ResponseObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FResponseObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
534 Вызывает Describe("OperationObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("OperationObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FOperationObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
546 Вызывает Describe("ExternalDocumentationObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("ExternalDocumentationObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FExternalDocumentationObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
558 Вызывает Describe("ParameterObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("ParameterObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FParameterObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
570 Вызывает Describe("RequestBodyObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("RequestBodyObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FRequestBodyObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
582 Вызывает Describe("MediaTypeObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("MediaTypeObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FMediaTypeObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
594 Вызывает Describe("EncodingObject", [this] { It("Parse", [this] { // const FString FilePath = GetSampleFile("EncodingObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FEncodingObject Object; // Object.FromJson(JsonObject.ToSharedRef()); }); })
606 Вызывает Describe("CallbackObject", [this] { It("Parse", [this] { // const FString FilePath = GetSampleFile("CallbackObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FCallbackObject Object; // Object.FromJson(JsonObject.ToSharedRef()); }); })
618 Вызывает Describe("ExampleObject", [this] { It("Parse", [this] { // const FString FilePath = GetSampleFile("ExampleObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FExampleObject Object; // Object.FromJson(JsonObject.ToSharedRef()); }); })
630 Вызывает Describe("LinkObject", [this] { It("Parse", [this] { // const FString FilePath = GetSampleFile("LinkObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FLinkObject Object; // Object.FromJson(JsonObject.ToSharedRef()); }); })
642 Вызывает Describe("HeaderObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("HeaderObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FHeaderObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
654 Вызывает Describe("TagObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("TagObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FTagObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
666 Вызывает Describe("ReferenceObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("ReferenceObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FReferenceObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
678 Вызывает Describe("SchemaObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("SchemaObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FSchemaObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
690 Вызывает Describe("DiscriminatorObject", [this] { It("Parse", [this] { // const FString FilePath = GetSampleFile("DiscriminatorObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FDiscriminatorObject Object; // Object.FromJson(JsonObject.ToSharedRef()); }); })
702 Вызывает Describe("XMLObject", [this] { It("Parse", [this] { }); })
710 Вызывает Describe("SecuritySchemeObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("SecuritySchemeObject_ApiKey"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FSecuritySchemeObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
722 Вызывает Describe("OAuthFlowsObject", [this] { It("Parse", [this] { }); })
730 Вызывает Describe("OAuthFlowObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("OAuthFlowObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FOAuthFlowObject Object; Object.FromJson(JsonObject.ToSharedRef()); }); })
742 Вызывает Describe("SecurityRequirementObject", [this] { It("Parse", [this] { const FString FilePath = GetSampleFile("SecurityRequirementObjectExample_OAuth2"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FSecurityRequirementObject Object; UE::Json::FromJson(JsonObject.ToSharedRef(), Object); //Object.FromJson(JsonObject.ToSharedRef()); }); })
```

<a id="sym-358668"></a>

## END_DEFINE_SPEC::__anonf2f0a7270502

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 316 · function

```
END_DEFINE_SPEC::__anonf2f0a7270502
```

Лямбда AST · строки 316–320

```
315 Захват лямбды — [this]
318 Вызывает InputDefinition.Reset()
319 Вызывает OutputDefinition.Reset()
```

<a id="sym-358669"></a>

## END_DEFINE_SPEC::__anonf2f0a7270602

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 323 · function

```
END_DEFINE_SPEC::__anonf2f0a7270602
```

Лямбда AST · строки 323–332

```
322 Захват лямбды — [this]
324 Вызывает It("Parse", [this] { const FString FilePath = GetAPISample(); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FOpenAPIObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358670"></a>

## END_DEFINE_SPEC::__anonf2f0a7270602::__anonf2f0a7270702

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 325 · function

```
END_DEFINE_SPEC::__anonf2f0a7270602::__anonf2f0a7270702
```

Лямбда AST · строки 325–331

```
324 Захват лямбды — [this]
326 Объявляет — const FString FilePath = GetAPISample();
327 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
329 Объявляет — UE::WebAPI::OpenAPI::V3::FOpenAPIObject Object;
330 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358671"></a>

## END_DEFINE_SPEC::__anonf2f0a7270802

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 335 · function

```
END_DEFINE_SPEC::__anonf2f0a7270802
```

Лямбда AST · строки 335–383

```
334 Захват лямбды — [this]
336 Вызывает It("Converts", [this] { const FString FilePath = GetSampleFile("ComponentsObjectExample"); const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeForFile<UE::WebAPI::OpenAPI::V3::FOpenAPIObject>(FilePath); const bool bWasConverted = Converter->Convert(); if(TestTrue("ComponentsObject converted to WebAPI", bWasConverted)) { const TArray<TObjectPtr<UWebAPIModelBase>> AllConvertedModels = OutputDefinition->GetWebAPISchema()->Models; // Test Models { TArray<TObjectPtr<UWebAPIModel>> ConvertedModels; for(const TObjectPtr<UWebAPIModelBase>& Model : AllConvertedModels) { if(Model->IsA(UWebAPIModel::StaticClass())) { ConvertedModels.Add(Cast<UWebAPIModel>(Model)); } } // Can be populated with other models, ie. nested models so check that it contains AT LEAST 3 TestTrue("Converted 3 models", ConvertedModels.Num() >= 3); const TObjectPtr<UWebAPIModel> GeneralErrorModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("GeneralError")); if(TestNotNull("GeneralError model found", GeneralErrorModel)) { TestFoundProperty("Code property found", GeneralErrorModel, TEXT("Code"), TEXT("int32")); TestFoundProperty("Message property found", GeneralErrorModel, TEXT("Message"), TEXT("String")); } const TObjectPtr<UWebAPIModel> CategoryModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("Category")); if(TestNotNull("Category model found", CategoryModel)) { TestFoundProperty("Id property found", CategoryModel, TEXT("Id"), TEXT("int64")); TestFoundProperty("Name property found", CategoryModel, TEXT("Name"), TEXT("String")); } const TObjectPtr<UWebAPIModel> TagModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("Tag")); if(TestNotNull("Tag model found", TagModel)) { TestFoundProperty("Id property found", TagModel, TEXT("Id"), TEXT("int64")); TestFoundProperty("Name property found", TagModel, TEXT("Name"), TEXT("String")); } } } })
```

<a id="sym-358672"></a>

## END_DEFINE_SPEC::__anonf2f0a7270802::__anonf2f0a7270902

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 337 · function

```
END_DEFINE_SPEC::__anonf2f0a7270802::__anonf2f0a7270902
```

Лямбда AST · строки 337–382

```
336 Захват лямбды — [this]
338 Объявляет — const FString FilePath = GetSampleFile("ComponentsObjectExample");
339 Объявляет — const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeForFile<UE::WebAPI::OpenAPI::V3::FOpenAPIObject>(FilePath);
341 Объявляет — const bool bWasConverted = Converter->Convert();
342 Если (TestTrue("ComponentsObject converted to WebAPI", bWasConverted))
344   Объявляет — const TArray<TObjectPtr<UWebAPIModelBase>> AllConvertedModels = OutputDefinition->GetWebAPISchema()->Models;
348   Объявляет — TArray<TObjectPtr<UWebAPIModel>> ConvertedModels;
349   Перебор — for(const TObjectPtr<UWebAPIModelBase>& Model : AllConvertedModels)
351     Если (Model->IsA(UWebAPIModel::StaticClass()))
353       Вызывает ConvertedModels.Add(Cast<UWebAPIModel>(Model))
358   Вызывает TestTrue("Converted 3 models", ConvertedModels.Num() >= 3)
360   Объявляет — const TObjectPtr<UWebAPIModel> GeneralErrorModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("GeneralError"));
361   Если (TestNotNull("GeneralError model found", GeneralErrorModel))
363     Вызывает TestFoundProperty("Code property found", GeneralErrorModel, TEXT("Code"), TEXT("int32"))
364     Вызывает TestFoundProperty("Message property found", GeneralErrorModel, TEXT("Message"), TEXT("String"))
367   Объявляет — const TObjectPtr<UWebAPIModel> CategoryModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("Category"));
368   Если (TestNotNull("Category model found", CategoryModel))
370     Вызывает TestFoundProperty("Id property found", CategoryModel, TEXT("Id"), TEXT("int64"))
371     Вызывает TestFoundProperty("Name property found", CategoryModel, TEXT("Name"), TEXT("String"))
374   Объявляет — const TObjectPtr<UWebAPIModel> TagModel = FindNamedModel<UWebAPIModel>(ConvertedModels, TEXT("Tag"));
375   Если (TestNotNull("Tag model found", TagModel))
377     Вызывает TestFoundProperty("Id property found", TagModel, TEXT("Id"), TEXT("int64"))
378     Вызывает TestFoundProperty("Name property found", TagModel, TEXT("Name"), TEXT("String"))
```

<a id="sym-358673"></a>

## END_DEFINE_SPEC::__anonf2f0a7270a02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 386 · function

```
END_DEFINE_SPEC::__anonf2f0a7270a02
```

Лямбда AST · строки 386–429

```
385 Захват лямбды — [this]
387 Вызывает It("Converts", [this] { const FString FilePath = GetSampleFile("PathsObjectExample"); const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeForFile<UE::WebAPI::OpenAPI::V3::FPathsObject>( FilePath, [](const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TSharedPtr<UE::WebAPI::OpenAPI::V3::FPathsObject>& InPathsObject) { InRootObject->Paths = *InPathsObject; }); const bool bWasConverted = Converter->Convert(); if(TestTrue("PathsObject converted to WebAPI", bWasConverted)) { const TMap<FString, TObjectPtr<UWebAPIService>> ConvertedServices = OutputDefinition->GetWebAPISchema()->Services; TestTrue("Converted 1 service", ConvertedServices.Num() >= 1); TArray<TObjectPtr<UWebAPIService>> ServiceArray; ConvertedServices.GenerateValueArray(ServiceArray); const TObjectPtr<UWebAPIService> FirstService = ServiceArray[0]; TestTrue("Service has 1 operation", FirstService->Operations.Num() >= 1); const TObjectPtr<UWebAPIOperation> GetPetsOperation = FirstService->Operations[0]; if(TestNotNull("Get Pets operation found", GetPetsOperation)) { TestTrue("Operation has 1 response", GetPetsOperation->Responses.Num() >= 1); const TObjectPtr<UWebAPIOperationResponse> FirstResponse = GetPetsOperation->Responses[0]; if(TestEqual("Response is for code 200", FirstResponse->Code, 200)) { TestTrue("Response has 1 property", FirstResponse->Properties.Num() >= 1); const TObjectPtr<UWebAPIProperty> FirstProperty = FirstResponse->Properties[0]; if(TestEqual("Response contains a property named Pets", FirstProperty->Name.ToString(true), TEXT("Pets"))) { TestTrue("Pets property is an array", FirstProperty->bIsArray); TestEqual("Pets property is stored in the message body", FirstResponse->Storage, EWebAPIResponseStorage::Body); } } } } })
```

<a id="sym-358674"></a>

## END_DEFINE_SPEC::__anonf2f0a7270a02::__anonf2f0a7270b02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 388 · function

```
END_DEFINE_SPEC::__anonf2f0a7270a02::__anonf2f0a7270b02
```

Лямбда AST · строки 388–428

```
387 Захват лямбды — [this]
389 Объявляет — const FString FilePath = GetSampleFile("PathsObjectExample");
390 Объявляет — const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeForFile<UE::WebAPI::OpenAPI::V3::FPathsObject>( FilePath, [](const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TSharedPtr<UE::WebAPI::OpenAPI::V3::FPathsObject>& InPathsObject) { InRootObject->Paths = *InPathsObject; });
397 Объявляет — const bool bWasConverted = Converter->Convert();
398 Если (TestTrue("PathsObject converted to WebAPI", bWasConverted))
400   Объявляет — const TMap<FString, TObjectPtr<UWebAPIService>> ConvertedServices = OutputDefinition->GetWebAPISchema()->Services;
401   Вызывает TestTrue("Converted 1 service", ConvertedServices.Num() >= 1)
403   Объявляет — TArray<TObjectPtr<UWebAPIService>> ServiceArray;
404   Вызывает ConvertedServices.GenerateValueArray(ServiceArray)
405   Объявляет — const TObjectPtr<UWebAPIService> FirstService = ServiceArray[0];
407   Вызывает TestTrue("Service has 1 operation", FirstService->Operations.Num() >= 1)
409   Объявляет — const TObjectPtr<UWebAPIOperation> GetPetsOperation = FirstService->Operations[0];
410   Если (TestNotNull("Get Pets operation found", GetPetsOperation))
412     Вызывает TestTrue("Operation has 1 response", GetPetsOperation->Responses.Num() >= 1)
414     Объявляет — const TObjectPtr<UWebAPIOperationResponse> FirstResponse = GetPetsOperation->Responses[0];
415     Если (TestEqual("Response is for code 200", FirstResponse->Code, 200))
417       Вызывает TestTrue("Response has 1 property", FirstResponse->Properties.Num() >= 1)
419       Объявляет — const TObjectPtr<UWebAPIProperty> FirstProperty = FirstResponse->Properties[0];
420       Если (TestEqual("Response contains a property named Pets", FirstProperty->Name.ToString(true), TEXT("Pets")))
422         Вызывает TestTrue("Pets property is an array", FirstProperty->bIsArray)
423         Вызывает TestEqual("Pets property is stored in the message body", FirstResponse->Storage, EWebAPIResponseStorage::Body)
```

<a id="sym-358675"></a>

## END_DEFINE_SPEC::__anonf2f0a7270a02::__anonf2f0a7270b02::__anonf2f0a7270c02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 393 · function

```
END_DEFINE_SPEC::__anonf2f0a7270a02::__anonf2f0a7270b02::__anonf2f0a7270c02(const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TSharedPtr<UE::WebAPI::OpenAPI::V3::FPathsObject>& InPathsObject)
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — []
394 Записывает в InRootObject->Paths значение *InPathsObject
```

<a id="sym-358676"></a>

## END_DEFINE_SPEC::__anonf2f0a7270d02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 432 · function

```
END_DEFINE_SPEC::__anonf2f0a7270d02
```

Лямбда AST · строки 432–450

```
431 Захват лямбды — [this]
433 Вызывает It("Converts with Variables", [this] { const FString FilePath = GetSampleFile("ServerObjectExample_Variables"); const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeArrayForFile<UE::WebAPI::OpenAPI::V3::FServerObject>( FilePath, [](const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TArray<TSharedPtr<UE::WebAPI::OpenAPI::V3::FServerObject>>& InServersObject) { InRootObject->Servers = InServersObject; }); const bool bWasConverted = Converter->Convert(); if(TestTrue("ServersObject converted to WebAPI", bWasConverted)) { const FString ExpectedUrl = TEXT("{username}.gigantic-server.com:{port}"); TestEqual(FString::Printf(TEXT("Host is \"%s\""), *ExpectedUrl), OutputDefinition->GetWebAPISchema()->Host, ExpectedUrl); } })
```

<a id="sym-358677"></a>

## END_DEFINE_SPEC::__anonf2f0a7270d02::__anonf2f0a7270e02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 434 · function

```
END_DEFINE_SPEC::__anonf2f0a7270d02::__anonf2f0a7270e02
```

Лямбда AST · строки 434–449

```
433 Захват лямбды — [this]
435 Объявляет — const FString FilePath = GetSampleFile("ServerObjectExample_Variables");
436 Объявляет — const TSharedPtr<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter> Converter = InitializeArrayForFile<UE::WebAPI::OpenAPI::V3::FServerObject>( FilePath, [](const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TArray<TSharedPtr<UE::WebAPI::OpenAPI::V3::FServerObject>>& InServersObject) { InRootObject->Servers = InServersObject; });
443 Объявляет — const bool bWasConverted = Converter->Convert();
444 Если (TestTrue("ServersObject converted to WebAPI", bWasConverted))
446   Объявляет — const FString ExpectedUrl = TEXT("{username}.gigantic-server.com:{port}");
447   Вызывает TestEqual(FString::Printf(TEXT("Host is \"%s\""), *ExpectedUrl), OutputDefinition->GetWebAPISchema()->Host, ExpectedUrl)
```

<a id="sym-358678"></a>

## END_DEFINE_SPEC::__anonf2f0a7270d02::__anonf2f0a7270e02::__anonf2f0a7270f02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 439 · function

```
END_DEFINE_SPEC::__anonf2f0a7270d02::__anonf2f0a7270e02::__anonf2f0a7270f02(const TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> InRootObject, const TArray<TSharedPtr<UE::WebAPI::OpenAPI::V3::FServerObject>>& InServersObject)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — []
440 Записывает в InRootObject->Servers значение InServersObject
```

<a id="sym-358679"></a>

## END_DEFINE_SPEC::__anonf2f0a7271002

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 453 · function

```
END_DEFINE_SPEC::__anonf2f0a7271002
```

Лямбда AST · строки 453–462

```
452 Захват лямбды — [this]
454 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("InfoObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FInfoObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358680"></a>

## END_DEFINE_SPEC::__anonf2f0a7271002::__anonf2f0a7271102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 455 · function

```
END_DEFINE_SPEC::__anonf2f0a7271002::__anonf2f0a7271102
```

Лямбда AST · строки 455–461

```
454 Захват лямбды — [this]
456 Объявляет — const FString FilePath = GetSampleFile("InfoObjectExample");
457 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
459 Объявляет — UE::WebAPI::OpenAPI::V3::FInfoObject Object;
460 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358681"></a>

## END_DEFINE_SPEC::__anonf2f0a7271202

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 465 · function

```
END_DEFINE_SPEC::__anonf2f0a7271202
```

Лямбда AST · строки 465–470

```
464 Захват лямбды — [this]
466 Вызывает It("Parse", [this] { })
```

<a id="sym-358682"></a>

## END_DEFINE_SPEC::__anonf2f0a7271202::__anonf2f0a7271302

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 467 · function

```
END_DEFINE_SPEC::__anonf2f0a7271202::__anonf2f0a7271302
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — [this]
467 Пустое тело функции.
```

<a id="sym-358683"></a>

## END_DEFINE_SPEC::__anonf2f0a7271402

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 473 · function

```
END_DEFINE_SPEC::__anonf2f0a7271402
```

Лямбда AST · строки 473–482

```
472 Захват лямбды — [this]
474 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("ContactObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FContactObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358684"></a>

## END_DEFINE_SPEC::__anonf2f0a7271402::__anonf2f0a7271502

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 475 · function

```
END_DEFINE_SPEC::__anonf2f0a7271402::__anonf2f0a7271502
```

Лямбда AST · строки 475–481

```
474 Захват лямбды — [this]
476 Объявляет — const FString FilePath = GetSampleFile("ContactObjectExample");
477 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
479 Объявляет — UE::WebAPI::OpenAPI::V3::FContactObject Object;
480 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358685"></a>

## END_DEFINE_SPEC::__anonf2f0a7271602

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 485 · function

```
END_DEFINE_SPEC::__anonf2f0a7271602
```

Лямбда AST · строки 485–494

```
484 Захват лямбды — [this]
486 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("LicenseObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FLicenseObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358686"></a>

## END_DEFINE_SPEC::__anonf2f0a7271602::__anonf2f0a7271702

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 487 · function

```
END_DEFINE_SPEC::__anonf2f0a7271602::__anonf2f0a7271702
```

Лямбда AST · строки 487–493

```
486 Захват лямбды — [this]
488 Объявляет — const FString FilePath = GetSampleFile("LicenseObjectExample");
489 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
491 Объявляет — UE::WebAPI::OpenAPI::V3::FLicenseObject Object;
492 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358687"></a>

## END_DEFINE_SPEC::__anonf2f0a7271802

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 499 · function

```
END_DEFINE_SPEC::__anonf2f0a7271802
```

Лямбда AST · строки 499–508

```
498 Захват лямбды — [this]
500 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("ServerObjectExample_Variables"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FServerObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358688"></a>

## END_DEFINE_SPEC::__anonf2f0a7271802::__anonf2f0a7271902

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 501 · function

```
END_DEFINE_SPEC::__anonf2f0a7271802::__anonf2f0a7271902
```

Лямбда AST · строки 501–507

```
500 Захват лямбды — [this]
502 Объявляет — const FString FilePath = GetSampleFile("ServerObjectExample_Variables");
503 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
505 Объявляет — UE::WebAPI::OpenAPI::V3::FServerObject Object;
506 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358689"></a>

## END_DEFINE_SPEC::__anonf2f0a7271a02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 511 · function

```
END_DEFINE_SPEC::__anonf2f0a7271a02
```

Лямбда AST · строки 511–520

```
510 Захват лямбды — [this]
512 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("PathItemObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FPathItemObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358690"></a>

## END_DEFINE_SPEC::__anonf2f0a7271a02::__anonf2f0a7271b02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 513 · function

```
END_DEFINE_SPEC::__anonf2f0a7271a02::__anonf2f0a7271b02
```

Лямбда AST · строки 513–519

```
512 Захват лямбды — [this]
514 Объявляет — const FString FilePath = GetSampleFile("PathItemObjectExample");
515 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
517 Объявляет — UE::WebAPI::OpenAPI::V3::FPathItemObject Object;
518 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358691"></a>

## END_DEFINE_SPEC::__anonf2f0a7271c02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 523 · function

```
END_DEFINE_SPEC::__anonf2f0a7271c02
```

Лямбда AST · строки 523–532

```
522 Захват лямбды — [this]
524 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("ResponseObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FResponseObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358692"></a>

## END_DEFINE_SPEC::__anonf2f0a7271c02::__anonf2f0a7271d02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 525 · function

```
END_DEFINE_SPEC::__anonf2f0a7271c02::__anonf2f0a7271d02
```

Лямбда AST · строки 525–531

```
524 Захват лямбды — [this]
526 Объявляет — const FString FilePath = GetSampleFile("ResponseObjectExample");
527 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
529 Объявляет — UE::WebAPI::OpenAPI::V3::FResponseObject Object;
530 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358693"></a>

## END_DEFINE_SPEC::__anonf2f0a7271e02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 535 · function

```
END_DEFINE_SPEC::__anonf2f0a7271e02
```

Лямбда AST · строки 535–544

```
534 Захват лямбды — [this]
536 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("OperationObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FOperationObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358694"></a>

## END_DEFINE_SPEC::__anonf2f0a7271e02::__anonf2f0a7271f02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 537 · function

```
END_DEFINE_SPEC::__anonf2f0a7271e02::__anonf2f0a7271f02
```

Лямбда AST · строки 537–543

```
536 Захват лямбды — [this]
538 Объявляет — const FString FilePath = GetSampleFile("OperationObjectExample");
539 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
541 Объявляет — UE::WebAPI::OpenAPI::V3::FOperationObject Object;
542 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358695"></a>

## END_DEFINE_SPEC::__anonf2f0a7272002

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 547 · function

```
END_DEFINE_SPEC::__anonf2f0a7272002
```

Лямбда AST · строки 547–556

```
546 Захват лямбды — [this]
548 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("ExternalDocumentationObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FExternalDocumentationObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358696"></a>

## END_DEFINE_SPEC::__anonf2f0a7272002::__anonf2f0a7272102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 549 · function

```
END_DEFINE_SPEC::__anonf2f0a7272002::__anonf2f0a7272102
```

Лямбда AST · строки 549–555

```
548 Захват лямбды — [this]
550 Объявляет — const FString FilePath = GetSampleFile("ExternalDocumentationObjectExample");
551 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
553 Объявляет — UE::WebAPI::OpenAPI::V3::FExternalDocumentationObject Object;
554 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358697"></a>

## END_DEFINE_SPEC::__anonf2f0a7272202

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 559 · function

```
END_DEFINE_SPEC::__anonf2f0a7272202
```

Лямбда AST · строки 559–568

```
558 Захват лямбды — [this]
560 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("ParameterObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FParameterObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358698"></a>

## END_DEFINE_SPEC::__anonf2f0a7272202::__anonf2f0a7272302

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 561 · function

```
END_DEFINE_SPEC::__anonf2f0a7272202::__anonf2f0a7272302
```

Лямбда AST · строки 561–567

```
560 Захват лямбды — [this]
562 Объявляет — const FString FilePath = GetSampleFile("ParameterObjectExample");
563 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
565 Объявляет — UE::WebAPI::OpenAPI::V3::FParameterObject Object;
566 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358699"></a>

## END_DEFINE_SPEC::__anonf2f0a7272402

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 571 · function

```
END_DEFINE_SPEC::__anonf2f0a7272402
```

Лямбда AST · строки 571–580

```
570 Захват лямбды — [this]
572 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("RequestBodyObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FRequestBodyObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358700"></a>

## END_DEFINE_SPEC::__anonf2f0a7272402::__anonf2f0a7272502

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 573 · function

```
END_DEFINE_SPEC::__anonf2f0a7272402::__anonf2f0a7272502
```

Лямбда AST · строки 573–579

```
572 Захват лямбды — [this]
574 Объявляет — const FString FilePath = GetSampleFile("RequestBodyObjectExample");
575 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
577 Объявляет — UE::WebAPI::OpenAPI::V3::FRequestBodyObject Object;
578 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358701"></a>

## END_DEFINE_SPEC::__anonf2f0a7272602

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 583 · function

```
END_DEFINE_SPEC::__anonf2f0a7272602
```

Лямбда AST · строки 583–592

```
582 Захват лямбды — [this]
584 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("MediaTypeObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FMediaTypeObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358702"></a>

## END_DEFINE_SPEC::__anonf2f0a7272602::__anonf2f0a7272702

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 585 · function

```
END_DEFINE_SPEC::__anonf2f0a7272602::__anonf2f0a7272702
```

Лямбда AST · строки 585–591

```
584 Захват лямбды — [this]
586 Объявляет — const FString FilePath = GetSampleFile("MediaTypeObjectExample");
587 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
589 Объявляет — UE::WebAPI::OpenAPI::V3::FMediaTypeObject Object;
590 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358703"></a>

## END_DEFINE_SPEC::__anonf2f0a7272802

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 595 · function

```
END_DEFINE_SPEC::__anonf2f0a7272802
```

Лямбда AST · строки 595–604

```
594 Захват лямбды — [this]
596 Вызывает It("Parse", [this] { // const FString FilePath = GetSampleFile("EncodingObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FEncodingObject Object; // Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358704"></a>

## END_DEFINE_SPEC::__anonf2f0a7272802::__anonf2f0a7272902

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 597 · function

```
END_DEFINE_SPEC::__anonf2f0a7272802::__anonf2f0a7272902
```

Лямбда AST · строки 597–603

```
596 Захват лямбды — [this]
597 Пустое тело функции.
```

<a id="sym-358705"></a>

## END_DEFINE_SPEC::__anonf2f0a7272a02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 607 · function

```
END_DEFINE_SPEC::__anonf2f0a7272a02
```

Лямбда AST · строки 607–616

```
606 Захват лямбды — [this]
608 Вызывает It("Parse", [this] { // const FString FilePath = GetSampleFile("CallbackObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FCallbackObject Object; // Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358706"></a>

## END_DEFINE_SPEC::__anonf2f0a7272a02::__anonf2f0a7272b02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 609 · function

```
END_DEFINE_SPEC::__anonf2f0a7272a02::__anonf2f0a7272b02
```

Лямбда AST · строки 609–615

```
608 Захват лямбды — [this]
609 Пустое тело функции.
```

<a id="sym-358707"></a>

## END_DEFINE_SPEC::__anonf2f0a7272c02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 619 · function

```
END_DEFINE_SPEC::__anonf2f0a7272c02
```

Лямбда AST · строки 619–628

```
618 Захват лямбды — [this]
620 Вызывает It("Parse", [this] { // const FString FilePath = GetSampleFile("ExampleObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FExampleObject Object; // Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358708"></a>

## END_DEFINE_SPEC::__anonf2f0a7272c02::__anonf2f0a7272d02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 621 · function

```
END_DEFINE_SPEC::__anonf2f0a7272c02::__anonf2f0a7272d02
```

Лямбда AST · строки 621–627

```
620 Захват лямбды — [this]
621 Пустое тело функции.
```

<a id="sym-358709"></a>

## END_DEFINE_SPEC::__anonf2f0a7272e02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 631 · function

```
END_DEFINE_SPEC::__anonf2f0a7272e02
```

Лямбда AST · строки 631–640

```
630 Захват лямбды — [this]
632 Вызывает It("Parse", [this] { // const FString FilePath = GetSampleFile("LinkObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FLinkObject Object; // Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358710"></a>

## END_DEFINE_SPEC::__anonf2f0a7272e02::__anonf2f0a7272f02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 633 · function

```
END_DEFINE_SPEC::__anonf2f0a7272e02::__anonf2f0a7272f02
```

Лямбда AST · строки 633–639

```
632 Захват лямбды — [this]
633 Пустое тело функции.
```

<a id="sym-358711"></a>

## END_DEFINE_SPEC::__anonf2f0a7273002

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 643 · function

```
END_DEFINE_SPEC::__anonf2f0a7273002
```

Лямбда AST · строки 643–652

```
642 Захват лямбды — [this]
644 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("HeaderObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FHeaderObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358712"></a>

## END_DEFINE_SPEC::__anonf2f0a7273002::__anonf2f0a7273102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 645 · function

```
END_DEFINE_SPEC::__anonf2f0a7273002::__anonf2f0a7273102
```

Лямбда AST · строки 645–651

```
644 Захват лямбды — [this]
646 Объявляет — const FString FilePath = GetSampleFile("HeaderObjectExample");
647 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
649 Объявляет — UE::WebAPI::OpenAPI::V3::FHeaderObject Object;
650 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358713"></a>

## END_DEFINE_SPEC::__anonf2f0a7273202

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 655 · function

```
END_DEFINE_SPEC::__anonf2f0a7273202
```

Лямбда AST · строки 655–664

```
654 Захват лямбды — [this]
656 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("TagObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FTagObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358714"></a>

## END_DEFINE_SPEC::__anonf2f0a7273202::__anonf2f0a7273302

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 657 · function

```
END_DEFINE_SPEC::__anonf2f0a7273202::__anonf2f0a7273302
```

Лямбда AST · строки 657–663

```
656 Захват лямбды — [this]
658 Объявляет — const FString FilePath = GetSampleFile("TagObjectExample");
659 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
661 Объявляет — UE::WebAPI::OpenAPI::V3::FTagObject Object;
662 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358715"></a>

## END_DEFINE_SPEC::__anonf2f0a7273402

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 667 · function

```
END_DEFINE_SPEC::__anonf2f0a7273402
```

Лямбда AST · строки 667–676

```
666 Захват лямбды — [this]
668 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("ReferenceObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FReferenceObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358716"></a>

## END_DEFINE_SPEC::__anonf2f0a7273402::__anonf2f0a7273502

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 669 · function

```
END_DEFINE_SPEC::__anonf2f0a7273402::__anonf2f0a7273502
```

Лямбда AST · строки 669–675

```
668 Захват лямбды — [this]
670 Объявляет — const FString FilePath = GetSampleFile("ReferenceObjectExample");
671 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
673 Объявляет — UE::WebAPI::OpenAPI::V3::FReferenceObject Object;
674 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358717"></a>

## END_DEFINE_SPEC::__anonf2f0a7273602

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 679 · function

```
END_DEFINE_SPEC::__anonf2f0a7273602
```

Лямбда AST · строки 679–688

```
678 Захват лямбды — [this]
680 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("SchemaObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FSchemaObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358718"></a>

## END_DEFINE_SPEC::__anonf2f0a7273602::__anonf2f0a7273702

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 681 · function

```
END_DEFINE_SPEC::__anonf2f0a7273602::__anonf2f0a7273702
```

Лямбда AST · строки 681–687

```
680 Захват лямбды — [this]
682 Объявляет — const FString FilePath = GetSampleFile("SchemaObjectExample");
683 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
685 Объявляет — UE::WebAPI::OpenAPI::V3::FSchemaObject Object;
686 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358719"></a>

## END_DEFINE_SPEC::__anonf2f0a7273802

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 691 · function

```
END_DEFINE_SPEC::__anonf2f0a7273802
```

Лямбда AST · строки 691–700

```
690 Захват лямбды — [this]
692 Вызывает It("Parse", [this] { // const FString FilePath = GetSampleFile("DiscriminatorObjectExample"); // const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); // // UE::WebAPI::OpenAPI::V3::FDiscriminatorObject Object; // Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358720"></a>

## END_DEFINE_SPEC::__anonf2f0a7273802::__anonf2f0a7273902

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 693 · function

```
END_DEFINE_SPEC::__anonf2f0a7273802::__anonf2f0a7273902
```

Лямбда AST · строки 693–699

```
692 Захват лямбды — [this]
693 Пустое тело функции.
```

<a id="sym-358721"></a>

## END_DEFINE_SPEC::__anonf2f0a7273a02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 703 · function

```
END_DEFINE_SPEC::__anonf2f0a7273a02
```

Лямбда AST · строки 703–708

```
702 Захват лямбды — [this]
704 Вызывает It("Parse", [this] { })
```

<a id="sym-358722"></a>

## END_DEFINE_SPEC::__anonf2f0a7273a02::__anonf2f0a7273b02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 705 · function

```
END_DEFINE_SPEC::__anonf2f0a7273a02::__anonf2f0a7273b02
```

Лямбда AST · строки 705–707

```
704 Захват лямбды — [this]
705 Пустое тело функции.
```

<a id="sym-358723"></a>

## END_DEFINE_SPEC::__anonf2f0a7273c02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 711 · function

```
END_DEFINE_SPEC::__anonf2f0a7273c02
```

Лямбда AST · строки 711–720

```
710 Захват лямбды — [this]
712 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("SecuritySchemeObject_ApiKey"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FSecuritySchemeObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358724"></a>

## END_DEFINE_SPEC::__anonf2f0a7273c02::__anonf2f0a7273d02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 713 · function

```
END_DEFINE_SPEC::__anonf2f0a7273c02::__anonf2f0a7273d02
```

Лямбда AST · строки 713–719

```
712 Захват лямбды — [this]
714 Объявляет — const FString FilePath = GetSampleFile("SecuritySchemeObject_ApiKey");
715 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
717 Объявляет — UE::WebAPI::OpenAPI::V3::FSecuritySchemeObject Object;
718 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358725"></a>

## END_DEFINE_SPEC::__anonf2f0a7273e02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 723 · function

```
END_DEFINE_SPEC::__anonf2f0a7273e02
```

Лямбда AST · строки 723–728

```
722 Захват лямбды — [this]
724 Вызывает It("Parse", [this] { })
```

<a id="sym-358726"></a>

## END_DEFINE_SPEC::__anonf2f0a7273e02::__anonf2f0a7273f02

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 725 · function

```
END_DEFINE_SPEC::__anonf2f0a7273e02::__anonf2f0a7273f02
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — [this]
725 Пустое тело функции.
```

<a id="sym-358727"></a>

## END_DEFINE_SPEC::__anonf2f0a7274002

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 731 · function

```
END_DEFINE_SPEC::__anonf2f0a7274002
```

Лямбда AST · строки 731–740

```
730 Захват лямбды — [this]
732 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("OAuthFlowObjectExample"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FOAuthFlowObject Object; Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358728"></a>

## END_DEFINE_SPEC::__anonf2f0a7274002::__anonf2f0a7274102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 733 · function

```
END_DEFINE_SPEC::__anonf2f0a7274002::__anonf2f0a7274102
```

Лямбда AST · строки 733–739

```
732 Захват лямбды — [this]
734 Объявляет — const FString FilePath = GetSampleFile("OAuthFlowObjectExample");
735 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
737 Объявляет — UE::WebAPI::OpenAPI::V3::FOAuthFlowObject Object;
738 Вызывает Object.FromJson(JsonObject.ToSharedRef())
```

<a id="sym-358729"></a>

## END_DEFINE_SPEC::__anonf2f0a7274202

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 743 · function

```
END_DEFINE_SPEC::__anonf2f0a7274202
```

Лямбда AST · строки 743–753

```
742 Захват лямбды — [this]
744 Вызывает It("Parse", [this] { const FString FilePath = GetSampleFile("SecurityRequirementObjectExample_OAuth2"); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V3::FSecurityRequirementObject Object; UE::Json::FromJson(JsonObject.ToSharedRef(), Object); //Object.FromJson(JsonObject.ToSharedRef()); })
```

<a id="sym-358730"></a>

## END_DEFINE_SPEC::__anonf2f0a7274202::__anonf2f0a7274302

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPIOpenAPI3.spec.cpp, строка 745 · function

```
END_DEFINE_SPEC::__anonf2f0a7274202::__anonf2f0a7274302
```

Лямбда AST · строки 745–752

```
744 Захват лямбды — [this]
746 Объявляет — const FString FilePath = GetSampleFile("SecurityRequirementObjectExample_OAuth2");
747 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
749 Объявляет — UE::WebAPI::OpenAPI::V3::FSecurityRequirementObject Object;
750 Вызывает UE::Json::FromJson(JsonObject.ToSharedRef(), Object)
```

<a id="sym-358731"></a>

## GetSampleFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 24 · function

```
FString GetSampleFile(const FString & InName) const
```

AST · строки 24–34

```
26 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
27 Вызывает check(Plugin.IsValid())
29 Объявляет — FString FilePath = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Source"), TEXT("WebAPIOpenAPI"), TEXT("Private"), TEXT("Tests"), TEXT("Samples"), TEXT("V2"), InName + TEXT(".json"));
32 Вызывает ensure(FPaths::FileExists(FilePath))
33 Возвращает FilePath
```

<a id="sym-358732"></a>

## GetAPISample

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 36 · function

```
FString GetAPISample() const
```

AST · строки 36–39

```
38 Возвращает GetSampleFile(TEXT("petstore_v2"))
```

<a id="sym-358733"></a>

## LoadJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 41 · function

```
TSharedPtr<FJsonObject> LoadJson(const FString & InFile) const
```

AST · строки 41–49

```
43 Объявляет — FString FileContents;
44 Вызывает FFileHelper::LoadFileToString(FileContents, *InFile)
46 Объявляет — TSharedPtr<FJsonObject> JsonObject;
47 Вызывает FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(FileContents), JsonObject)
48 Возвращает JsonObject
```

<a id="sym-358734"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 51 · function

```
END_DEFINE_SPEC(FWebAPISwaggerSpec)
```

Границы Ctags · строки 51–149

```
55 Объявляет — using namespace UE::WebAPI::OpenAPI;
57 Вызывает BeforeEach([this] { const FString FilePath = GetAPISample(); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); InputDefinition = MakeShared<UE::WebAPI::OpenAPI::V2::FSwagger>(); InputDefinition->FromJson(JsonObject.ToSharedRef()); OutputDefinition = TStrongObjectPtr(NewObject<UWebAPIDefinition>()); Converter = MakeShared<UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter>( InputDefinition, OutputDefinition->GetWebAPISchema(), OutputDefinition->GetMessageLog().ToSharedRef(), OutputDefinition->GetProviderSettings()); })
74 Вызывает Describe("PetStore", [this] { It("Parses", [this] { const FString FilePath = GetAPISample(); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V2::FSwagger Object; Object.FromJson(JsonObject.ToSharedRef()); TestEqual("Swagger Version", Object.Swagger, "2.0"); TestEqual("Info Version", Object.Info->Version, "1.0.5"); if(TestTrue("Host Set", Object.Host.IsSet())) { TestEqual("Host", Object.Host.GetValue(), "petstore.swagger.io"); } if(TestTrue("BasePath Set", Object.BasePath.IsSet())) { TestEqual("BasePath", Object.BasePath.GetValue(), "/v2"); } if(TestTrue("Tags Set", Object.Tags.IsSet())) { TestEqual("Tag Num", Object.Tags->Num(), 3); } if(TestTrue("Schemes Set", Object.Schemes.IsSet())) { TestEqual("Scheme Num", Object.Schemes->Num(), 2); } TestEqual("Paths Num", Object.Paths.Num(), 14); if(TestTrue("Security Definitions Set", Object.SecurityDefinitions.IsSet())) { TestEqual("Security Definitions Num", Object.SecurityDefinitions->Num(), 2); } if(TestTrue("Definitions Set", Object.Definitions.IsSet())) { TestEqual("Definitions Num", Object.Definitions->Num(), 6); } if(TestTrue("External Docs Set", Object.ExternalDocs.IsSet())) { TestEqual("External Docs URL", Object.ExternalDocs.GetValue()->Url, TEXT("http://swagger.io")); } }); })
125 Вызывает Describe("Type Conversion", [this] { BeforeEach([this] { const FString FilePath = GetAPISample(); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); InputDefinition = MakeShared<UE::WebAPI::OpenAPI::V2::FSwagger>(); InputDefinition->FromJson(JsonObject.ToSharedRef()); OutputDefinition = TStrongObjectPtr(NewObject<UWebAPIDefinition>()); Converter = MakeShared<UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter>( InputDefinition, OutputDefinition->GetWebAPISchema(), OutputDefinition->GetMessageLog().ToSharedRef(), OutputDefinition->GetProviderSettings()); }); It("Default value should be set in metadata", [this] { }); })
```

<a id="sym-358735"></a>

## END_DEFINE_SPEC::__anon919dec180102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 58 · function

```
END_DEFINE_SPEC::__anon919dec180102
```

Лямбда AST · строки 58–72

```
57 Захват лямбды — [this]
59 Объявляет — const FString FilePath = GetAPISample();
60 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
62 Записывает в InputDefinition значение MakeShared<UE::WebAPI::OpenAPI::V2::FSwagger>()
63 Вызывает InputDefinition->FromJson(JsonObject.ToSharedRef())
65 Записывает в OutputDefinition значение TStrongObjectPtr(NewObject<UWebAPIDefinition>())
67 Записывает в Converter значение MakeShared<UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter>( InputDefinition, OutputDefinition->GetWebAPISchema(), OutputDefinition->GetMessageLog().ToSharedRef(), OutputDefinition->GetProviderSettings())
```

<a id="sym-358736"></a>

## END_DEFINE_SPEC::__anon919dec180202

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anon919dec180202
```

Лямбда AST · строки 75–123

```
74 Захват лямбды — [this]
76 Вызывает It("Parses", [this] { const FString FilePath = GetAPISample(); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); UE::WebAPI::OpenAPI::V2::FSwagger Object; Object.FromJson(JsonObject.ToSharedRef()); TestEqual("Swagger Version", Object.Swagger, "2.0"); TestEqual("Info Version", Object.Info->Version, "1.0.5"); if(TestTrue("Host Set", Object.Host.IsSet())) { TestEqual("Host", Object.Host.GetValue(), "petstore.swagger.io"); } if(TestTrue("BasePath Set", Object.BasePath.IsSet())) { TestEqual("BasePath", Object.BasePath.GetValue(), "/v2"); } if(TestTrue("Tags Set", Object.Tags.IsSet())) { TestEqual("Tag Num", Object.Tags->Num(), 3); } if(TestTrue("Schemes Set", Object.Schemes.IsSet())) { TestEqual("Scheme Num", Object.Schemes->Num(), 2); } TestEqual("Paths Num", Object.Paths.Num(), 14); if(TestTrue("Security Definitions Set", Object.SecurityDefinitions.IsSet())) { TestEqual("Security Definitions Num", Object.SecurityDefinitions->Num(), 2); } if(TestTrue("Definitions Set", Object.Definitions.IsSet())) { TestEqual("Definitions Num", Object.Definitions->Num(), 6); } if(TestTrue("External Docs Set", Object.ExternalDocs.IsSet())) { TestEqual("External Docs URL", Object.ExternalDocs.GetValue()->Url, TEXT("http://swagger.io")); } })
```

<a id="sym-358737"></a>

## END_DEFINE_SPEC::__anon919dec180202::__anon919dec180302

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anon919dec180202::__anon919dec180302
```

Лямбда AST · строки 77–122

```
76 Захват лямбды — [this]
78 Объявляет — const FString FilePath = GetAPISample();
79 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
81 Объявляет — UE::WebAPI::OpenAPI::V2::FSwagger Object;
82 Вызывает Object.FromJson(JsonObject.ToSharedRef())
84 Вызывает TestEqual("Swagger Version", Object.Swagger, "2.0")
85 Вызывает TestEqual("Info Version", Object.Info->Version, "1.0.5")
86 Если (TestTrue("Host Set", Object.Host.IsSet()))
88   Вызывает TestEqual("Host", Object.Host.GetValue(), "petstore.swagger.io")
91 Если (TestTrue("BasePath Set", Object.BasePath.IsSet()))
93   Вызывает TestEqual("BasePath", Object.BasePath.GetValue(), "/v2")
96 Если (TestTrue("Tags Set", Object.Tags.IsSet()))
98   Вызывает TestEqual("Tag Num", Object.Tags->Num(), 3)
101 Если (TestTrue("Schemes Set", Object.Schemes.IsSet()))
103   Вызывает TestEqual("Scheme Num", Object.Schemes->Num(), 2)
106 Вызывает TestEqual("Paths Num", Object.Paths.Num(), 14)
108 Если (TestTrue("Security Definitions Set", Object.SecurityDefinitions.IsSet()))
110   Вызывает TestEqual("Security Definitions Num", Object.SecurityDefinitions->Num(), 2)
113 Если (TestTrue("Definitions Set", Object.Definitions.IsSet()))
115   Вызывает TestEqual("Definitions Num", Object.Definitions->Num(), 6)
118 Если (TestTrue("External Docs Set", Object.ExternalDocs.IsSet()))
120   Вызывает TestEqual("External Docs URL", Object.ExternalDocs.GetValue()->Url, TEXT("http://swagger.io"))
```

<a id="sym-358738"></a>

## END_DEFINE_SPEC::__anon919dec180402

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anon919dec180402
```

Лямбда AST · строки 126–148

```
125 Захват лямбды — [this]
127 Вызывает BeforeEach([this] { const FString FilePath = GetAPISample(); const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath); InputDefinition = MakeShared<UE::WebAPI::OpenAPI::V2::FSwagger>(); InputDefinition->FromJson(JsonObject.ToSharedRef()); OutputDefinition = TStrongObjectPtr(NewObject<UWebAPIDefinition>()); Converter = MakeShared<UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter>( InputDefinition, OutputDefinition->GetWebAPISchema(), OutputDefinition->GetMessageLog().ToSharedRef(), OutputDefinition->GetProviderSettings()); })
144 Вызывает It("Default value should be set in metadata", [this] { })
```

<a id="sym-358739"></a>

## END_DEFINE_SPEC::__anon919dec180402::__anon919dec180502

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anon919dec180402::__anon919dec180502
```

Лямбда AST · строки 128–142

```
127 Захват лямбды — [this]
129 Объявляет — const FString FilePath = GetAPISample();
130 Объявляет — const TSharedPtr<FJsonObject> JsonObject = LoadJson(FilePath);
132 Записывает в InputDefinition значение MakeShared<UE::WebAPI::OpenAPI::V2::FSwagger>()
133 Вызывает InputDefinition->FromJson(JsonObject.ToSharedRef())
135 Записывает в OutputDefinition значение TStrongObjectPtr(NewObject<UWebAPIDefinition>())
137 Записывает в Converter значение MakeShared<UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter>( InputDefinition, OutputDefinition->GetWebAPISchema(), OutputDefinition->GetMessageLog().ToSharedRef(), OutputDefinition->GetProviderSettings())
```

<a id="sym-358740"></a>

## END_DEFINE_SPEC::__anon919dec180402::__anon919dec180602

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/Tests/WebAPISwagger.spec.cpp, строка 145 · function

```
END_DEFINE_SPEC::__anon919dec180402::__anon919dec180602
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
145 Пустое тело функции.
```

<a id="sym-358741"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::FWebAPISwaggerSchemaConverter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 34 · function

```
UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::FWebAPISwaggerSchemaConverter(const TSharedPtr<const UE::WebAPI::OpenAPI::V2::FSwagger> & InSwagger,UWebAPISchema * InWebAPISchema,const TSharedRef<FWebAPIMessageLog> & InMessageLog,const FWebAPIProviderSettings & InProviderSettings)
```

AST · строки 34–41

```
36 Инициализирует — : InputSchema(InSwagger) , OutputSchema(InWebAPISchema) , MessageLog(InMessageLog) , ProviderSettings(InProviderSettings)
40 Пустое тело функции.
```

<a id="sym-358742"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::Convert

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 43 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::Convert()
```

AST · строки 43–66

```
45 Записывает в OutputSchema->APIName значение InputSchema->Info->Title
46 Записывает в OutputSchema->Version значение InputSchema->Info->Version
47 Записывает в OutputSchema->Host значение InputSchema->Host.Get(TEXT(""))
48 Записывает в OutputSchema->BaseUrl значение InputSchema->BasePath.Get(TEXT(""))
49 Записывает в OutputSchema->URISchemes значение InputSchema->Schemes.Get({ TEXT("https") })
52 Если (OutputSchema->Host.IsEmpty())
54   Вызывает MessageLog->LogWarning(LOCTEXT("NoHostProvided", "The specification did not contain a host Url, this should be specified manually in the generated project settings."), FWebAPISwaggerProvider::LogName)
58 Объявляет — bool bSuccessfullyConverted = InputSchema->Tags.IsSet() ? ConvertTags(InputSchema->Tags.GetValue(), OutputSchema.Get()) : true;
61 Обновляет bSuccessfullyConverted операцией &= с ConvertModels(InputSchema->Definitions.Get({}), OutputSchema.Get())
62 Обновляет bSuccessfullyConverted операцией &= с ConvertParameters(InputSchema->Parameters.Get({}), OutputSchema.Get())
63 Обновляет bSuccessfullyConverted операцией &= с ConvertPaths(InputSchema->Paths, OutputSchema.Get())
65 Возвращает bSuccessfullyConverted
```

<a id="sym-358743"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::NameTransformer

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 68 · function

```
FString UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::NameTransformer(const FWebAPINameVariant & InString) const
```

Возвращает результат ProviderSettings.ToPascalCase с аргументами InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает ProviderSettings.ToPascalCase(InString)
```

<a id="sym-358744"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 73 · function

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType(FString InJsonType,FString InTypeHint,FString InDefinitionName,const TSharedPtr<OpenAPI::V2::FSchema> & InSchema) const
```

AST · строки 73–191

```
79 Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
81 Объявляет — static TMap<EJson, FString> EJson_ValueToTypeName = { {EJson::None, TEXT("None")}, {EJson::Null, TEXT("nullptr")}, {EJson::String, TEXT("FString")}, {EJson::Boolean, TEXT("bool")}, {EJson::Number, TEXT("int32")}, {EJson::Array, TEXT("TArray")}, {EJson::Object, TEXT("UObject")}, };
91 Объявляет — static TMap<EJson, TObjectPtr<UWebAPITypeInfo>> EJson_ValueToTypeInfo = { {EJson::None, StaticTypeRegistry->Void}, {EJson::Null, StaticTypeRegistry->Nullptr}, {EJson::String, StaticTypeRegistry->String}, {EJson::Boolean, StaticTypeRegistry->Boolean}, {EJson::Number, StaticTypeRegistry->Int32}, {EJson::Array, StaticTypeRegistry->String}, {EJson::Object, StaticTypeRegistry->Object}, };
101 Объявляет — static TMap<FString, TObjectPtr<UWebAPITypeInfo>> JsonTypeValueToTypeInfo = { {TEXT("None"), StaticTypeRegistry->Void}, {TEXT("Null"), StaticTypeRegistry->Nullptr}, {TEXT("String"), StaticTypeRegistry->String}, {TEXT("Boolean"), StaticTypeRegistry->Boolean}, {TEXT("Number"), StaticTypeRegistry->Int32}, {TEXT("Array"), StaticTypeRegistry->String}, {TEXT("Object"), StaticTypeRegistry->Object}, };
112 Объявляет — static TMap<FString, TObjectPtr<UWebAPITypeInfo>> TypeMap = { {TEXT("File"), StaticTypeRegistry->Nullptr}, {TEXT("file"), StaticTypeRegistry->FilePath}, {TEXT("any"), StaticTypeRegistry->Object}, {TEXT("object"), StaticTypeRegistry->Object}, {TEXT("array"), StaticTypeRegistry->String}, {TEXT("map"), StaticTypeRegistry->String}, {TEXT("boolean"), StaticTypeRegistry->Boolean}, {TEXT("byte"), StaticTypeRegistry->Byte}, {TEXT("integer"), StaticTypeRegistry->Int32}, {TEXT("int"), StaticTypeRegistry->Int32}, {TEXT("int32"), StaticTypeRegistry->Int32}, {TEXT("short"), StaticTypeRegistry->Int16}, {TEXT("int16"), StaticTypeRegistry->Int16}, {TEXT("long"), StaticTypeRegistry->Int64}, {TEXT("int64"), StaticTypeRegistry->Int64}, {TEXT("float"), StaticTypeRegistry->Float}, {TEXT("double"), StaticTypeRegistry->Double}, {TEXT("number"), StaticTypeRegistry->Int32}, {TEXT("char"), StaticTypeRegistry->Char}, {TEXT("date"), StaticTypeRegistry->DateTime}, {TEXT("date-time"), StaticTypeRegistry->DateTime}, {TEXT("password"), StaticTypeRegistry->String}, {TEXT("string"), StaticTypeRegistry->String}, {TEXT("void"), StaticTypeRegistry->Void}, {TEXT("null"), StaticTypeRegistry->Nullptr} };
143 Объявляет — TObjectPtr<UWebAPITypeInfo> Result = nullptr;
146 Если ((InJsonType == TEXT("Object") || InJsonType == TEXT("Array")) && !InDefinitionName.IsEmpty())
148   Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfo = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, InDefinitionName))
150     Записывает в Result значение *FoundTypeInfo
155 Если (!Result)
158   Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfoAlt = TypeMap.Find(InTypeHint.IsEmpty() ? InJsonType : InTypeHint))
160     Записывает в Result значение *FoundTypeInfoAlt
163   Иначе
163     Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfo = JsonTypeValueToTypeInfo.Find(InJsonType))
165       Записывает в Result значение *FoundTypeInfo
169   Если (Result != nullptr && !Result->bIsBuiltinType)
172     Если (!InDefinitionName.IsEmpty())
175       Записывает в Result значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType(EWebAPISchemaType::Model, InDefinitionName, InDefinitionName, Result)
179       Записывает в Result->Prefix значение TEXT("F")
180       Вызывает ensure(!Result->Name.IsEmpty())
182     Иначе
184       Вызывает checkNoEntry()
185       Записывает в Result значение Result->Duplicate(OutputSchema->TypeRegistry)
190 Возвращает Result
```

<a id="sym-358745"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetTypeForContentType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 193 · function

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetTypeForContentType(const FString & InContentType)
```

AST · строки 193–210

```
195 Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
197 Объявляет — static TMap<FString, TObjectPtr<UWebAPITypeInfo>> ContentTypeToTypeInfo = { {TEXT("application/json"), StaticTypeRegistry->JsonObject}, {TEXT("application/xml"), StaticTypeRegistry->String}, {TEXT("text/plain"), StaticTypeRegistry->String} };
203 Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfo = ContentTypeToTypeInfo.Find(InContentType.ToLower()))
205   Возвращает *FoundTypeInfo
209 Возвращает StaticTypeRegistry->String
```

<a id="sym-358746"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetDefaultJsonTypeForStorage

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 213 · function

```
FString UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetDefaultJsonTypeForStorage(const EWebAPIParameterStorage & InStorage)
```

Границы Ctags · строки 213–224

```
215 Объявляет — static TMap<EWebAPIParameterStorage, FString> StorageToJsonType = { { EWebAPIParameterStorage::Body, TEXT("object") }, { EWebAPIParameterStorage::Cookie, TEXT("string") }, { EWebAPIParameterStorage::Header, TEXT("string") }, { EWebAPIParameterStorage::Path, TEXT("string") }, { EWebAPIParameterStorage::Query, TEXT("string") }, };
223 Возвращает StorageToJsonType[InStorage]
```

<a id="sym-358747"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetDefaultJsonTypeForStorage

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 227 · function

```
FString UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetDefaultJsonTypeForStorage(const EWebAPIResponseStorage & InStorage)
```

Границы Ctags · строки 227–235

```
229 Объявляет — static TMap<EWebAPIResponseStorage, FString> StorageToJsonType = { { EWebAPIResponseStorage::Body, TEXT("object") }, { EWebAPIResponseStorage::Header, TEXT("string") }, };
234 Возвращает StorageToJsonType[InStorage]
```

<a id="sym-358748"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 238 · function

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType(const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName,FString InJsonType)
```

AST · строки 238–310

```
240 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V2::FSchemaBase>::Value, "Type is not derived from OpenAPI::V2::FSchemaBase.");
242 Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
244 Объявляет — FString DefinitionName = InDefinitionName;
246 Если (InSchema->Items.IsSet())
248   Объявляет — const TSharedPtr<UE::WebAPI::OpenAPI::V2::FSchema> ItemSchema = ResolveReference(InSchema->Items.GetValue(), DefinitionName);
249   Если (!InSchema->Items->GetPath().IsEmpty())
251     Записывает в DefinitionName значение InSchema->Items->GetLastPathSegment()
253   Возвращает ResolveType(ItemSchema, DefinitionName)
256 Объявляет — TObjectPtr<UWebAPITypeInfo> Result = ResolveType( InSchema->Type.Get(InJsonType.IsEmpty() ? TEXT("object") : InJsonType), InSchema->Format.Get(TEXT("")), DefinitionName);
260 Если (InSchema->Enum.IsSet() && !InSchema->Enum.GetValue().IsEmpty())
262   Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, NameTransformer(DefinitionName)))
264     Записывает в Result значение *FoundGeneratedType
266   Иначе
268     Записывает в Result значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(DefinitionName), DefinitionName, StaticTypeRegistry->Enum)
275 Иначе
275   Если (!Result->IsEnum() && (Result == StaticTypeRegistry->Object || Result->ToString(true).IsEmpty()))
277     Если (!DefinitionName.IsEmpty())
279       Если (const TObjectPtr<UWebAPITypeInfo>* FoundBuiltinType = StaticTypeRegistry->FindBuiltinType(DefinitionName))
281         Записывает в Result значение *FoundBuiltinType
283       Иначе
283         Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedModelType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, DefinitionName))
285           Записывает в Result значение *FoundGeneratedModelType
287         Иначе
287           Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedParameterType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Parameter, DefinitionName))
289             Записывает в Result значение *FoundGeneratedParameterType
291           Иначе
293             Объявляет — FFormatNamedArguments Args;
294             Вызывает Args.Add(TEXT("DefinitionName"), FText::FromString(DefinitionName))
295             Вызывает MessageLog->LogInfo(FText::Format(LOCTEXT("CannotResolveType", "ResolveType (object) failed to find a matching type for definition \"{DefinitionName}\", creating a new one."), Args), FWebAPISwaggerProvider::LogName)
297             Записывает в Result значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(DefinitionName), {}, TEXT("F"))
302             Записывает в Result->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
307 Вызывает check(Result)
309 Возвращает Result
```

<a id="sym-358749"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 313 · function

```
TSharedPtr<OpenAPI::V2::FSchema> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Границы Ctags · строки 313–321

```
315 Если (const TSharedPtr<OpenAPI::V2::FSchema>* FoundDefinition = InputSchema->Definitions->Find(InDefinitionName))
317   Возвращает *FoundDefinition
320 Возвращает nullptr
```

<a id="sym-358750"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 324 · function

```
TSharedPtr<OpenAPI::V2::FParameter> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Границы Ctags · строки 324–332

```
326 Если (const TSharedPtr<OpenAPI::V2::FParameter>* FoundDefinition = InputSchema->Parameters->Find(InDefinitionName))
328   Возвращает *FoundDefinition
331 Возвращает nullptr
```

<a id="sym-358751"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolvePropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 334 · function

```
FWebAPINameVariant UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolvePropertyName(const TObjectPtr<UWebAPIProperty> & InProperty,const FWebAPITypeNameVariant & InPotentialName,const TOptional<bool> & bInIsArray)
```

AST · строки 334–371

```
336 Вызывает check(InProperty)
338 Объявляет — const bool bIsArray = bInIsArray.Get(InProperty->bIsArray);
341 Если (bIsArray && InProperty->Name == ProviderSettings.GetDefaultArrayPropertyName())
343   Если (InPotentialName.IsValid())
345     Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(ProviderSettings.Pluralize(InPotentialName.ToString(true)), InProperty->Name.GetJsonName());
346     Возвращает NameInfo
349   Если (InProperty->Type.HasTypeInfo() && !InProperty->Type.TypeInfo->bIsBuiltinType)
351     Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(ProviderSettings.Pluralize(InProperty->Type.ToString(true)), InProperty->Name.GetJsonName());
352     Возвращает NameInfo
355 Иначе
355   Если (InProperty->Name == ProviderSettings.GetDefaultPropertyName())
357     Если (InPotentialName.IsValid())
359       Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(InPotentialName.ToString(true), InProperty->Name.GetJsonName());
360       Возвращает NameInfo
363     Если (InProperty->Type.HasTypeInfo() && !InProperty->Type.TypeInfo->bIsBuiltinType)
365       Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(InProperty->Type.ToString(true), InProperty->Name.GetJsonName());
366       Возвращает NameInfo
370 Возвращает InProperty->Name
```

<a id="sym-358752"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 374 · function

```
TSharedPtr<ObjectType> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference(const Json::TJsonReference<ObjectType> & InJsonReference,FString & OutDefinitionName,bool bInCheck)
```

AST · строки 374–401

```
376 Если (InJsonReference.IsSet())
378   Возвращает InJsonReference.GetShared()
381 Если (!InJsonReference.IsValid())
383   Возвращает nullptr
386 Объявляет — FString DefinitionName = InJsonReference.GetLastPathSegment();
387 Если (TSharedPtr<ObjectType> FoundDefinition = ResolveReference<ObjectType>(DefinitionName))
389   Записывает в OutDefinitionName значение DefinitionName
390   Возвращает FoundDefinition
393 Если (bInCheck)
395   Объявляет — FFormatNamedArguments Args;
396   Вызывает Args.Add(TEXT("ReferencePath"), FText::FromString(InJsonReference.GetPath()))
397   Вызывает MessageLog->LogWarning(FText::Format(LOCTEXT("CannotResolveJsonReference", "Couldn't resolve JsonReference \"{ReferencePath}\""), Args), FWebAPISwaggerProvider::LogName)
400 Возвращает nullptr
```

<a id="sym-358753"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 404 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::IsArray(const TSharedPtr<UE::WebAPI::OpenAPI::V2::FSchema> & InSchema)
```

AST · строки 404–407

```
406 Возвращает InSchema->Type.Get(TEXT("")) == TEXT("array")
```

<a id="sym-358754"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 410 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::IsArray(const TSharedPtr<UE::WebAPI::OpenAPI::V2::FParameter> & InSchema)
```

AST · строки 410–415

```
412 Возвращает InSchema->Type.Get(InSchema->Schema.IsSet() ? InSchema->Schema.GetValue().GetShared()->Type.Get(TEXT("")) : TEXT("")) == TEXT("array")
```

<a id="sym-358755"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModelBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 418 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModelBase(const TSharedPtr<SchemaType> & InSchema,ModelType * OutModel)
```

AST с фрагментами · строки 418–443

```
421 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V2::FSchemaBase>::Value, "Type is not derived from OpenAPI::V2::FSchemaBase.");
423 Записывает в OutModel->Description значение InSchema->Description.Get(TEXT(""))
425 Вызывает SET_OPTIONAL(InSchema->bRequired, OutModel->bIsRequired)
427 Вызывает SET_OPTIONAL_FLAGGED(InSchema->Minimum, OutModel->MinimumValue, OutModel->bUseMinimumValue)
428 Вызывает SET_OPTIONAL_FLAGGED(InSchema->Maximum, OutModel->MaximumValue, OutModel->bUseMaximumValue)
430 Если (!OutModel->bUseMinimumValue)
432   Вызывает SET_OPTIONAL_FLAGGED(InSchema->MinLength, OutModel->MinimumValue, OutModel->bUseMinimumValue)
435 Если (!OutModel->bUseMaximumValue)
437   Вызывает SET_OPTIONAL_FLAGGED(InSchema->MaxLength, OutModel->MaximumValue, OutModel->bUseMaximumValue)
440 Вызывает SET_OPTIONAL_FLAGGED(InSchema->Pattern, OutModel->Pattern, OutModel->bUsePattern)
442 Возвращает true
```

<a id="sym-358756"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 446 · function

```
TObjectPtr<UWebAPIEnum> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertEnum(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InEnumTypeName) const
```

AST · строки 446–488

```
448 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V2::FSchemaBase>::Value, "Type is not derived from OpenAPI::V2::FSchemaBase.");
450 Объявляет — FWebAPITypeNameVariant EnumTypeName;
451 Если (InEnumTypeName.IsValid())
453   Записывает в EnumTypeName значение InEnumTypeName
455 Иначе
457   Объявляет — const FString EnumName = InSrcSchema->Name;
458   Вызывает check(!EnumName.IsEmpty())
460   Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
461   Записывает в EnumTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(EnumName), EnumName, StaticTypeRegistry->Enum)
468 Объявляет — const TObjectPtr<UWebAPIEnum>& DstEnum = OutputSchema->AddEnum(EnumTypeName.TypeInfo.Get());
469 Записывает в DstEnum->Name значение EnumTypeName
470 Записывает в DstEnum->Description значение InSrcSchema->Description.Get(TEXT(""))
472 Объявляет — UWebAPIModelBase* ModelBase = Cast<UWebAPIModelBase>(DstEnum);
473 Если (!ConvertModelBase(InSrcSchema, ModelBase))
475   Возвращает nullptr
478 Перебор — for (const FString& SrcEnumValue : InSrcSchema->Enum.GetValue())
480   Объявляет — const TObjectPtr<UWebAPIEnumValue> DstEnumValue = DstEnum->AddValue();
481   Записывает в DstEnumValue->Name.NameInfo.Name значение NameTransformer(SrcEnumValue)
482   Записывает в DstEnumValue->Name.NameInfo.JsonName значение SrcEnumValue
485 Вызывает DstEnum->BindToTypeInfo()
487 Возвращает DstEnum
```

<a id="sym-358757"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 491 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const TSharedPtr<OpenAPI::V2::FParameter> & InSchema,const FString & InDefinitionName,UWebAPIProperty * OutProperty)
```

Границы Ctags · строки 491–552

```
498 Объявляет — const FString DefinitionName = !InDefinitionName.IsEmpty() ? InDefinitionName : ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName);
502 Записывает в OutProperty->Type значение ResolveType(InSchema, DefinitionName)
504 Объявляет — UWebAPIModelBase* ModelBase = OutProperty;
505 Если (!ConvertModelBase(InSchema, ModelBase))
507   Возвращает false
510 Записывает в OutProperty->bIsArray значение IsArray(InSchema)
512 Записывает в OutProperty->Name значение FWebAPINameInfo(NameTransformer(InPropertyName.ToString()), InPropertyName.GetJsonName(), OutProperty->Type)
513 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, InModelName, {})
514 Записывает в OutProperty->bIsRequired значение InSchema->bRequired.Get(false)
515 Вызывает OutProperty->BindToTypeInfo()
518 Если (InSchema->Enum.IsSet() && !InSchema->Enum->IsEmpty())
520   Объявляет — const FWebAPITypeNameVariant EnumTypeName = OutProperty->Type;
521   Вызывает EnumTypeName.TypeInfo->SetNested(InModelName)
522   Объявляет — FString EnumName = OutProperty->Name.ToString(true);
525   Если (EnumName != InModelName)
527     Записывает в EnumName значение ProviderSettings.MakeNestedPropertyTypeName(InModelName, OutProperty->Name.ToString(true))
529   Вызывает EnumTypeName.TypeInfo->SetName(EnumName)
531   Объявляет — const UWebAPIEnum* Enum = ConvertEnum(InSchema, EnumTypeName);
533   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitEnumForPropertyOfModel", "Implicit enum created for property \"{PropertyName}\" of model \"{ModelName}\"."), TEXT("PropertyName"), FText::FromString(*InPropertyName.ToString(true)), TEXT("ModelName"), FText::FromString(*InModelName.ToString(true)));
537   Вызывает MessageLog->LogInfo(LogMessage, FWebAPISwaggerProvider::LogName)
539   Обновляет Enum->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
540   Записывает в Enum->Name.TypeInfo->JsonName значение InPropertyName.GetJsonName()
542   Записывает в OutProperty->Type значение Enum->Name
543   Вызывает OutProperty->Type.TypeInfo->SetModel(Enum)
546 Иначе
546   Если (OutProperty->Type.ToString(true).IsEmpty())
548     Вызывает UE_LOGF(LogWebAPIOpenAPI, Error, "Shouldn't hit this!")
551 Возвращает true
```

<a id="sym-358758"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 554 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const FWebAPITypeNameVariant & InPropertyTypeName,UWebAPIProperty * OutProperty)
```

AST · строки 554–564

```
556 Записывает в OutProperty->Type значение InPropertyTypeName
558 Записывает в OutProperty->Name значение FWebAPINameInfo(NameTransformer(InPropertyName.ToString()), InPropertyName.GetJsonName(), OutProperty->Type)
559 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, OutProperty->Type.ToString(true), {})
560 Записывает в OutProperty->bIsRequired значение false
561 Вызывает OutProperty->BindToTypeInfo()
563 Возвращает true
```

<a id="sym-358759"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperationParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 566 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperationParameter(const FWebAPINameVariant & InParameterName,const TSharedPtr<OpenAPI::V2::FParameter> & InParameter,const FString & InDefinitionName,UWebAPIOperationParameter * OutParameter)
```

AST · строки 566–659

```
573 Объявляет — Json::TJsonReference<OpenAPI::V2::FSchema> ParameterSchema = InParameter->Schema.Get({});
575 Объявляет — static TMap<FString, EWebAPIParameterStorage> InToStorage = { {TEXT("query"), EWebAPIParameterStorage::Query}, {TEXT("header"), EWebAPIParameterStorage::Header}, {TEXT("path"), EWebAPIParameterStorage::Path}, {TEXT("formData"), EWebAPIParameterStorage::Body}, {TEXT("body"), EWebAPIParameterStorage::Body} };
583 Записывает в OutParameter->Storage значение InToStorage[InParameter->In]
585 Если (ParameterSchema.IsSet())
587   Записывает в OutParameter->Type значение ResolveType(ParameterSchema.GetShared(), InDefinitionName)
589 Иначе
591   Записывает в OutParameter->Type значение ResolveType(InParameter, InDefinitionName, GetDefaultJsonTypeForStorage(OutParameter->Storage))
594 Записывает в OutParameter->bIsArray значение IsArray(InParameter)
595 Если (!OutParameter->Type.HasTypeInfo())
597   Записывает в OutParameter->Type значение ResolveType(InParameter->Type.Get(GetDefaultJsonTypeForStorage(OutParameter->Storage)), InParameter->Format.Get(TEXT("")), InDefinitionName, ParameterSchema.GetShared())
603 Объявляет — UWebAPIModelBase* ModelBase = Cast<UWebAPIModelBase>(OutParameter);
604 Если (!ConvertModelBase(InParameter, ModelBase))
606   Возвращает false
609 Записывает в OutParameter->Name значение FWebAPINameInfo(InParameterName.ToString(true), InParameterName.GetJsonName(), OutParameter->Type)
612 Если (OutParameter->Type.ToString(true).IsEmpty())
614   Объявляет — const FWebAPITypeNameVariant ModelTypeName = OutParameter->Type;
615   Вызывает ModelTypeName.TypeInfo->SetName(InDefinitionName)
616   Записывает в ModelTypeName.TypeInfo->Prefix значение TEXT("F")
618   Объявляет — UWebAPIModel* Model = OutputSchema->AddModel<UWebAPIModel>( ModelTypeName.HasTypeInfo() ? ModelTypeName.TypeInfo.Get() : nullptr);
620   Вызывает PatchModel(InParameter->Schema.GetValue().GetShared(), {}, Model)
622   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitModelForParameterOfOperation", "Implicit model created for parameter \"{ParameterName}\" of operation \"{OperationName}\"."), TEXT("ParameterName"), FText::FromString(*InParameterName.ToString(true)), TEXT("OperationName"), FText::FromString(TEXT("?")));
626   Вызывает MessageLog->LogInfo(LogMessage, FWebAPISwaggerProvider::LogName)
628   Обновляет Model->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
630   Записывает в Model->Name.TypeInfo->JsonName значение InParameterName.GetJsonName()
631   Записывает в Model->Name.TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
633   Записывает в OutParameter->Type значение Model->Name
634   Вызывает OutParameter->Type.TypeInfo->SetModel(Model)
638 Если (InParameter->In == TEXT("body"))
640   Если (OutParameter->Name.ToString(true) == TEXT("Body"))
642     Записывает в OutParameter->Name значение InDefinitionName
645   Если (OutParameter->bIsArray)
647     Объявляет — FString Name = OutParameter->Name.ToString(true);
648     Записывает в Name значение ProviderSettings.Singularize(Name)
649     Записывает в Name значение ProviderSettings.Pluralize(Name)
650     Записывает в OutParameter->Name значение Name
654 Записывает в OutParameter->Description значение InParameter->Description.Get(TEXT(""))
655 Записывает в OutParameter->bIsRequired значение InParameter->bRequired.Get(false)
656 Вызывает OutParameter->BindToTypeInfo()
658 Возвращает true
```

<a id="sym-358760"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 661 · function

```
TObjectPtr<UWebAPIParameter> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameter(const TSharedPtr<OpenAPI::V2::FParameter> & InSrcParameter)
```

AST · строки 661–779

```
663 Объявляет — const FString* ParameterName = InputSchema->Parameters->FindKey(InSrcParameter);
664 Вызывает check(ParameterName)
666 Объявляет — const FString ParameterJsonName = InSrcParameter->Name.IsEmpty() ? *ParameterName : InSrcParameter->Name;
668 Объявляет — const FWebAPITypeNameVariant ParameterTypeName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Parameter, ProviderSettings.MakeParameterTypeName(NameTransformer(*ParameterName)), ParameterJsonName, TEXT("F"));
674 Записывает в ParameterTypeName.TypeInfo->Suffix значение TEXT("Parameter")
677 Объявляет — FString SrcParameterDefinitionName = NameTransformer(*ParameterName);
680 Объявляет — const TSharedPtr<OpenAPI::V2::FSchema> SrcParameterSchema = ResolveReference(InSrcParameter->Schema.Get({}), SrcParameterDefinitionName, false);
682 Объявляет — UWebAPIParameter* DstParameter = OutputSchema->AddParameter(ParameterTypeName.TypeInfo.Get());
684 Объявляет — static TMap<FString, EWebAPIParameterStorage> InToStorage = { {TEXT("query"), EWebAPIParameterStorage::Query}, {TEXT("header"), EWebAPIParameterStorage::Header}, {TEXT("path"), EWebAPIParameterStorage::Path}, {TEXT("formData"), EWebAPIParameterStorage::Body}, {TEXT("body"), EWebAPIParameterStorage::Body} };
692 Записывает в DstParameter->Storage значение InToStorage[InSrcParameter->In]
694 Записывает в DstParameter->bIsArray значение IsArray(InSrcParameter)
695 Если (!DstParameter->Type.HasTypeInfo())
697   Записывает в DstParameter->Type значение ResolveType(InSrcParameter->Type.Get(GetDefaultJsonTypeForStorage(DstParameter->Storage)), InSrcParameter->Format.Get(TEXT("")), SrcParameterDefinitionName, SrcParameterSchema)
703 Объявляет — UWebAPIModel* Model = Cast<UWebAPIModel>(DstParameter);
704 Если (!PatchModel(InSrcParameter, ParameterTypeName, Model))
706   Возвращает nullptr
711 Объявляет — FString PropertyName = DstParameter->bIsArray ? ProviderSettings.GetDefaultArrayPropertyName() : ProviderSettings.GetDefaultPropertyName();
712 Записывает в SrcParameterDefinitionName значение ProviderSettings.MakeNestedPropertyTypeName(SrcParameterDefinitionName, PropertyName)
714 Объявляет — TObjectPtr<UWebAPIProperty>& DstProperty = DstParameter->Property = Model->Properties.Add_GetRef(NewObject<UWebAPIProperty>(Model));
715 Вызывает PatchProperty(Model->Name, PropertyName, InSrcParameter, SrcParameterDefinitionName, DstProperty)
722 Если (SrcParameterSchema.IsValid() && SrcParameterSchema->Enum.IsSet() && !SrcParameterSchema->Enum->IsEmpty())
724   Объявляет — const FWebAPITypeNameVariant EnumTypeName = DstParameter->Type;
725   Вызывает EnumTypeName.TypeInfo->SetName(ProviderSettings.MakeParameterTypeName(*ParameterName))
726   Вызывает EnumTypeName.TypeInfo->SetNested(ParameterTypeName)
728   Объявляет — const UWebAPIEnum* Enum = ConvertEnum(SrcParameterSchema, EnumTypeName);
730   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitEnumForParameter", "Implicit enum created for parameter \"{Name}\"."), TEXT("Name"), FText::FromString(**ParameterName));
733   Вызывает MessageLog->LogInfo(LogMessage, FWebAPISwaggerProvider::LogName)
735   Обновляет Enum->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
737   Записывает в DstParameter->Type значение Enum->Name
738   Вызывает DstParameter->Type.TypeInfo->SetModel(Enum)
741 Иначе
741   Если (DstParameter->Type.ToString(true).IsEmpty())
743     Объявляет — const FWebAPITypeNameVariant ModelTypeName = DstParameter->Name;
744     Вызывает ModelTypeName.TypeInfo->SetName(SrcParameterDefinitionName)
745     Записывает в ModelTypeName.TypeInfo->Prefix значение TEXT("F")
746     Вызывает ModelTypeName.TypeInfo->SetNested(ParameterTypeName)
748     Вызывает PatchModel(InSrcParameter, {}, DstParameter)
750     Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitModelForParameter", "Implicit model created for parameter \"{ParameterName}\"."), TEXT("ParameterName"), FText::FromString(**ParameterName));
753     Вызывает MessageLog->LogInfo(LogMessage, FWebAPISwaggerProvider::LogName)
755     Обновляет DstParameter->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
757     Записывает в DstParameter->Name.TypeInfo->JsonName значение ParameterTypeName.GetJsonName()
758     Записывает в DstParameter->Name.TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
763 Если (InSrcParameter->In == TEXT("body"))
765   Записывает в DstParameter->Name значение SrcParameterDefinitionName
767   Если (DstParameter->bIsArray)
769     Записывает в DstParameter->Name значение ProviderSettings.Pluralize(SrcParameterDefinitionName)
773 Вызывает DstParameter->BindToTypeInfo()
775 Записывает в DstParameter->Description значение InSrcParameter->Description.Get(TEXT(""))
776 Записывает в DstParameter->bIsRequired значение InSrcParameter->bRequired.Get(false)
778 Возвращает DstParameter
```

<a id="sym-358761"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 781 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertRequest(const FWebAPITypeNameVariant & InOperationName,const TSharedPtr<OpenAPI::V2::FOperation> & InOperation,UWebAPIOperationRequest * OutRequest)
```

AST · строки 781–853

```
783 Объявляет — const FWebAPITypeNameVariant RequestTypeName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, ProviderSettings.MakeRequestTypeName(InOperationName), InOperationName.ToString(true), IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Object);
788 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
789   Обновляет RequestTypeName.TypeInfo->DebugString операцией += с TEXT(">ConvertRequest")
791 Записывает в RequestTypeName.TypeInfo->Prefix значение TEXT("F")
793 Записывает в OutRequest->Name значение RequestTypeName
795 Если (InOperation->Parameters.IsSet())
797   Перебор — for (Json::TJsonReference<OpenAPI::V2::FParameter>& SrcParameter : InOperation->Parameters.GetValue())
799     Объявляет — FString SrcParameterDefinitionName;
800     Вызывает SrcParameter.Set(ResolveReference(SrcParameter, SrcParameterDefinitionName))
802     Объявляет — FWebAPINameVariant ParameterName = FWebAPINameInfo(NameTransformer(SrcParameter->Name), SrcParameter->Name);
803     Если (SrcParameterDefinitionName.IsEmpty())
805       Записывает в SrcParameterDefinitionName значение ProviderSettings.MakeNestedPropertyTypeName(InOperationName, ParameterName)
809     Объявляет — Json::TJsonReference<OpenAPI::V2::FSchema> SrcParameterSchema = SrcParameter->Schema.Get({});
811     Если (!SrcParameterSchema.GetPath().IsEmpty())
813       Записывает в SrcParameterDefinitionName значение SrcParameterSchema.GetLastPathSegment()
816     Если (SrcParameterSchema.IsSet() && SrcParameterSchema->Items.IsSet() && !SrcParameterSchema->Items->GetPath().IsEmpty())
818       Записывает в SrcParameterDefinitionName значение SrcParameterSchema->Items->GetLastPathSegment()
821     Объявляет — UWebAPIOperationParameter* DstParameter = OutRequest->Parameters.Add_GetRef(NewObject<UWebAPIOperationParameter>(OutRequest));
822     Вызывает ConvertOperationParameter(ParameterName, SrcParameter.GetShared(), SrcParameterDefinitionName, DstParameter)
823     Вызывает DstParameter->BindToTypeInfo()
826     Если (SrcParameter->Name.Equals(TEXT("body"), ESearchCase::IgnoreCase) && !SrcParameterDefinitionName.IsEmpty())
829       Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, SrcParameterDefinitionName))
831         Записывает в DstParameter->Model значение Cast<UWebAPIModel>((*FoundGeneratedType)->GetModel())
832         Возвращает true
838 Иначе
838   Если (ProviderSettings.bEnableArbitraryJsonPayloads)
840     Объявляет — FWebAPINameVariant ParameterName = TEXT("Value");
842     Объявляет — const TObjectPtr<UWebAPIOperationParameter> DstParameter = OutRequest->Parameters.Add_GetRef(NewObject<UWebAPIOperationParameter>(OutRequest));
843     Записывает в DstParameter->Type значение IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->JsonObject
844     Записывает в DstParameter->Name значение FWebAPINameInfo(ParameterName.ToString(true), ParameterName.GetJsonName(), DstParameter->Type)
845     Записывает в DstParameter->bIsMixin значение true
846     Записывает в DstParameter->Storage значение EWebAPIParameterStorage::Body
847     Вызывает DstParameter->BindToTypeInfo()
850 Вызывает OutRequest->BindToTypeInfo()
852 Возвращает true
```

<a id="sym-358762"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 855 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertResponse(const FWebAPITypeNameVariant & InOperationName,uint32 InResponseCode,const TSharedPtr<OpenAPI::V2::FResponse> & InResponse,UWebAPIOperationResponse * OutResponse)
```

AST · строки 855–895

```
857 Объявляет — const FWebAPITypeNameVariant ResponseTypeName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, ProviderSettings.MakeResponseTypeName(InOperationName, InResponseCode), InOperationName.ToString(true), IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Object);
862 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
863   Обновляет ResponseTypeName.TypeInfo->DebugString операцией += с TEXT(">ConvertResponse")
865 Записывает в ResponseTypeName.TypeInfo->Prefix значение TEXT("F")
867 Вызывает check(ResponseTypeName.HasTypeInfo())
869 Записывает в OutResponse->Name значение ResponseTypeName
870 Записывает в OutResponse->Code значение InResponseCode
871 Записывает в OutResponse->Description значение InResponse->Description
872 Записывает в OutResponse->Message значение OutResponse->Description
874 Если (InResponse->Schema.IsSet())
877   Объявляет — Json::TJsonReference<OpenAPI::V2::FSchema> SrcResponseSchema = InResponse->Schema.Get({});
879   Объявляет — FString SrcPropertyDefinitionName;
880   Вызывает SrcResponseSchema.Set(ResolveReference(SrcResponseSchema, SrcPropertyDefinitionName))
882   Объявляет — const FString PropertyName = SrcResponseSchema->Type.Get(GetDefaultJsonTypeForStorage(OutResponse->Storage)) == TEXT("array") ? ProviderSettings.GetDefaultArrayPropertyName() : ProviderSettings.GetDefaultPropertyName();
883   Объявляет — UWebAPIProperty* DstProperty = OutResponse->Properties.Add_GetRef(NewObject<UWebAPIProperty>(OutResponse));
884   Записывает в DstProperty->bIsMixin значение true
885   Вызывает PatchProperty(OutResponse->Name, PropertyName, SrcResponseSchema.GetShared(), SrcPropertyDefinitionName, DstProperty)
892 Вызывает OutResponse->BindToTypeInfo()
894 Возвращает true
```

<a id="sym-358763"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 897 · function

```
TObjectPtr<UWebAPIOperation> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperation(const FString & InPath,const FString & InVerb,const TSharedPtr<OpenAPI::V2::FOperation> & InSrcOperation,const FWebAPITypeNameVariant & InOperationTypeName)
```

AST · строки 897–985

```
899 Объявляет — FString OperationName = InSrcOperation->OperationId.Get(InSrcOperation->Summary.Get(TEXT("")));
900 Записывает в OperationName значение NameTransformer(OperationName)
901 Записывает в OperationName значение ProviderSettings.MakeValidMemberName(OperationName, InVerb)
903 Вызывает check(!OperationName.IsEmpty())
905 Объявляет — FWebAPITypeNameVariant OperationTypeName;
906 Если (InOperationTypeName.IsValid())
908   Записывает в OperationName значение InOperationTypeName.ToString(true)
909   Записывает в OperationTypeName значение InOperationTypeName
911 Иначе
913   Записывает в OperationTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Operation, NameTransformer(*OperationName), *OperationName, TEXT("U"))
918   Вызывает OperationTypeName.TypeInfo->SetName(OperationName)
920   Ветка препроцессора — #if WITH_WEBAPI_DEBUG
921     Обновляет OperationTypeName.TypeInfo->DebugString операцией += с TEXT(">ConvertOperation")
926 Объявляет — const FString FirstTag = ProviderSettings.ToPascalCase(InSrcOperation->Tags.Get({TEXT("Default")})[0]);
927 Объявляет — TObjectPtr<UWebAPIService>* Service = OutputSchema->Services.Find(FirstTag);
928 Вызывает checkf(Service, TEXT("An operation must belong to a service!"))
930 Объявляет — const TObjectPtr<UWebAPIOperation> DstOperation = (*Service)->Operations.Add_GetRef(NewObject<UWebAPIOperation>(*Service));
931 Записывает в DstOperation->Service значение *Service
932 Записывает в DstOperation->Verb значение InVerb
933 Записывает в DstOperation->Path значение InPath
935 Записывает в DstOperation->Name значение OperationTypeName
937 Записывает в DstOperation->Description значение InSrcOperation->Description.Get( InSrcOperation->OperationId.Get(InSrcOperation->Summary.Get( InSrcOperation->OperationId.Get(TEXT("")))))
940 Записывает в DstOperation->bIsDeprecated значение InSrcOperation->bDeprecated.Get(false)
942 Вызывает ConvertRequest(DstOperation->Name, InSrcOperation, DstOperation->Request)
944 Если (InSrcOperation->Consumes.IsSet())
946   Вызывает DstOperation->RequestContentTypes.Append(InSrcOperation->Consumes.GetValue())
949 Если (InSrcOperation->Produces.IsSet())
951   Вызывает DstOperation->ResponseContentTypes.Append(InSrcOperation->Produces.GetValue())
954 Если (ensure(!InSrcOperation->Responses.IsEmpty()))
956   Перебор — for (TPair<FString, TSharedPtr<OpenAPI::V2::FResponse>>& SrcResponse : InSrcOperation->Responses)
959     Объявляет — const uint32 Code = FCString::Atoi(*SrcResponse.Key);
960     Объявляет — const TObjectPtr<UWebAPIOperationResponse> DstResponse = DstOperation->Responses.Add_GetRef(NewObject<UWebAPIOperationResponse>(DstOperation));
961     Вызывает ConvertResponse(DstOperation->Name, Code, SrcResponse.Value, DstResponse)
964     Если (DstResponse->Properties.IsEmpty() && !DstOperation->ResponseContentTypes.IsEmpty() && DstResponse->Code == 200)
966       Объявляет — const FString PropertyName = ProviderSettings.GetDefaultPropertyName();
967       Объявляет — const TObjectPtr<UWebAPIProperty>& DstProperty = DstResponse->Properties.Add_GetRef(NewObject<UWebAPIProperty>(DstResponse));
968       Записывает в DstProperty->bIsMixin значение true
969       Вызывает PatchProperty(DstResponse->Name, PropertyName, GetTypeForContentType(DstOperation->ResponseContentTypes[0]), DstProperty)
973       Записывает в DstProperty->Name значение PropertyName
974       Записывает в DstResponse->Storage значение EWebAPIResponseStorage::Body
979 Вызывает check(DstOperation->Name.HasTypeInfo())
981 Объявляет — const FName OperationObjectName = ProviderSettings.MakeOperationObjectName(*Service, OperationName);
982 Вызывает DstOperation->Rename(*OperationObjectName.ToString(), DstOperation->GetOuter())
984 Возвращает DstOperation
```

<a id="sym-358764"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 987 · function

```
TObjectPtr<UWebAPIService> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService(const FWebAPINameVariant & InName) const
```

AST · строки 987–991

```
989 Объявляет — const FString TagName = NameTransformer(InName);
990 Возвращает OutputSchema->GetOrMakeService(TagName)
```

<a id="sym-358765"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 993 · function

```
TObjectPtr<UWebAPIService> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService(const TSharedPtr<OpenAPI::V2::FTag> & InTag) const
```

AST · строки 993–998

```
995 Объявляет — const TObjectPtr<UWebAPIService> Service = ConvertService(InTag->Name);
996 Записывает в Service->Description значение InTag->Description.Get(TEXT(""))
997 Возвращает Service
```

<a id="sym-358766"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModels

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 1000 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModels(const TMap<FString,TSharedPtr<OpenAPI::V2::FSchema>> & InSchemas,UWebAPISchema * OutSchema)
```

AST · строки 1000–1047

```
1002 Объявляет — bool bAllConverted = true;
1003 Перебор — for (const TTuple<FString, TSharedPtr<OpenAPI::V2::FSchema>>& Item : InSchemas)
1005   Объявляет — const FString& Name = Item.Key;
1006   Объявляет — const TSharedPtr<OpenAPI::V2::FSchema>& Schema = Item.Value;
1008   Если (!Schema.IsValid())
1010     Записывает в bAllConverted значение false
1011     Объявляет — FFormatNamedArguments Args;
1012     Вызывает Args.Add(TEXT("ModelName"), FText::FromString(Name))
1013     Вызывает MessageLog->LogWarning( FText::Format(LOCTEXT("SchemaInvalid", "The schema for model \"{ModelName}\" was invalid/null."), Args), FWebAPISwaggerProvider::LogName)
1016     Переходит к следующей итерации — continue;
1019   Объявляет — FWebAPITypeNameVariant ModelName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(Name), Name, TEXT("F"));
1025   Объявляет — UWebAPIModel* Model = OutSchema->AddModel<UWebAPIModel>(ModelName.TypeInfo.Get());
1026   Вызывает PatchModel(Schema, {}, Model)
1030 Перебор — for (const TObjectPtr<UWebAPIModelBase>& ModelBase : OutputSchema->Models)
1032   Если (const UWebAPIModel* Model = Cast<UWebAPIModel>(ModelBase))
1034     Вызывает Model->Name.TypeInfo->SetModel(Model)
1036   Иначе
1036     Если (const UWebAPIEnum* Enum = Cast<UWebAPIEnum>(ModelBase))
1038       Вызывает Enum->Name.TypeInfo->SetModel(Enum)
1040     Иначе
1040       Если (const UWebAPIParameter* ParameterModel = Cast<UWebAPIParameter>(ModelBase))
1042         Вызывает ParameterModel->Type.TypeInfo->SetModel(ParameterModel)
1046 Возвращает bAllConverted
```

<a id="sym-358767"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameters

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 1049 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameters(const TMap<FString,TSharedPtr<OpenAPI::V2::FParameter>> & InParameters,UWebAPISchema * OutSchema)
```

AST · строки 1049–1067

```
1051 Объявляет — bool bAllConverted = true;
1052 Перебор — for (const TTuple<FString, TSharedPtr<OpenAPI::V2::FParameter>>& Item : InParameters)
1054   Объявляет — const FWebAPITypeNameVariant& Name = Item.Key;
1055   Объявляет — const TSharedPtr<OpenAPI::V2::FParameter>& SrcParameter = Item.Value;
1057   Обновляет bAllConverted операцией &= с ConvertParameter(SrcParameter) != nullptr
1061 Перебор — for (const TObjectPtr<UWebAPIModelBase>& Model : OutputSchema->Models)
1063   Вызывает Model->BindToTypeInfo()
1066 Возвращает bAllConverted
```

<a id="sym-358768"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertSecurity

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 1069 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertSecurity(const UE::WebAPI::OpenAPI::V2::FSwagger & InSwagger,UWebAPISchema * OutSchema)
```

AST · строки 1069–1084

```
1071 Если (InSwagger.SecurityDefinitions.IsSet())
1073   Перебор — for (const TTuple<FString, TSharedPtr<OpenAPI::V2::FSecurityScheme>>& Item : InSwagger. SecurityDefinitions.GetValue())
1076     Объявляет — const FString& Name = Item.Key;
1077     Объявляет — const TSharedPtr<OpenAPI::V2::FSecurityScheme>& SecuritySchema = Item.Value;
1080   Возвращает true
1083 Возвращает false
```

<a id="sym-358769"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertTags

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 1086 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertTags(const TArray<TSharedPtr<OpenAPI::V2::FTag>> & InTags,UWebAPISchema * OutSchema) const
```

AST · строки 1086–1094

```
1088 Перебор — for (const TSharedPtr<OpenAPI::V2::FTag>& Tag : InTags)
1090   Вызывает ConvertService(Tag)
1093 Возвращает OutSchema->Services.Num() > 0
```

<a id="sym-358770"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertPaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.cpp, строка 1096 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertPaths(const TMap<FString,TSharedPtr<OpenAPI::V2::FPath>> & InPaths,UWebAPISchema * OutSchema)
```

AST · строки 1096–1204

```
1098 Перебор — for (const TTuple<FString, TSharedPtr<OpenAPI::V2::FPath>>& Item : InPaths)
1100   Объявляет — const FString& Url = Item.Key;
1101   Объявляет — const TSharedPtr<OpenAPI::V2::FPath>& Path = Item.Value;
1103   Объявляет — TMap<FString, TSharedPtr<OpenAPI::V2::FOperation>> SrcVerbs;
1104   Если (Path->Get.IsValid())
1106     Вызывает SrcVerbs.Add(TEXT("Get"), Path->Get)
1108   Если (Path->Put.IsValid())
1110     Вызывает SrcVerbs.Add(TEXT("Put"), Path->Put)
1112   Если (Path->Post.IsValid())
1114     Вызывает SrcVerbs.Add(TEXT("Post"), Path->Post)
1116   Если (Path->Delete.IsValid())
1118     Вызывает SrcVerbs.Add(TEXT("Delete"), Path->Delete)
1120   Если (Path->Options.IsValid())
1122     Вызывает SrcVerbs.Add(TEXT("Options"), Path->Options)
1124   Если (Path->Head.IsValid())
1126     Вызывает SrcVerbs.Add(TEXT("Head"), Path->Head)
1128   Если (Path->Patch.IsValid())
1130     Вызывает SrcVerbs.Add(TEXT("Patch"), Path->Patch)
1134   Перебор — for (const TPair<FString, TSharedPtr<OpenAPI::V2::FOperation>>& VerbOperationPair : SrcVerbs)
1136     Объявляет — FString Verb = VerbOperationPair.Key;
1137     Если (VerbOperationPair.Value != nullptr && VerbOperationPair.Value.IsValid())
1140       Объявляет — TSharedPtr<OpenAPI::V2::FOperation> SrcOperation = VerbOperationPair.Value;
1142       Объявляет — TArray<FString> Tags;
1143       Если (SrcOperation.IsValid() && SrcOperation->Tags.IsSet())
1145         Записывает в Tags значение SrcOperation->Tags.GetValue()
1147       Иначе
1149         Записывает в Tags значение { TEXT("Default") }
1152       Перебор — for (FString& Tag : Tags)
1155         Объявляет — TObjectPtr<UWebAPIService> Service = ConvertService(Tag);
1156         Записывает в Tag значение NameTransformer(Tag)
1158         Объявляет — FString OperationName = SrcOperation->OperationId.Get(Verb + Tag);
1159         Записывает в OperationName значение NameTransformer(OperationName)
1160         Записывает в OperationName значение ProviderSettings.MakeValidMemberName(OperationName, Verb)
1162         Объявляет — FString OperationNamePrefix = TEXT("");
1163         Объявляет — int32 OperationNameSuffix = 0;
1166         Цикл с условием — while(OutSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Operation, OperationNamePrefix + OperationName + (OperationNameSuffix > 0 ? FString::FormatAsNumber(OperationNameSuffix) : TEXT(""))) != nullptr)
1169           Если (!OperationName.StartsWith(Verb))
1171             Записывает в OperationNamePrefix значение Verb
1173           Обновляет OperationNameSuffix операцией += с 1
1176         Записывает в OperationName значение OperationNamePrefix + OperationName + (OperationNameSuffix > 0 ? FString::FormatAsNumber(OperationNameSuffix) : TEXT(""))
1178         Объявляет — TObjectPtr<UWebAPITypeInfo> OperationTypeInfo = OutSchema->TypeRegistry-> GetOrMakeGeneratedType( EWebAPISchemaType::Operation, OperationName, OperationName, TEXT("U"));
1185         Объявляет — const TObjectPtr<UWebAPIOperation> Operation = ConvertOperation(Url, Verb, SrcOperation, OperationTypeInfo);
1186         Записывает в Operation->Service значение Service
1187         Записывает в Operation->Verb значение Verb
1188         Записывает в Operation->Path значение Url
1190         Объявляет — FStringFormatNamedArguments FormatArgs;
1191         Вызывает FormatArgs.Add(TEXT("ClassName"), UWebAPIOperation::StaticClass()->GetName())
1192         Вызывает FormatArgs.Add(TEXT("ServiceName"), Service->Name.ToString(true))
1193         Вызывает FormatArgs.Add(TEXT("OperationName"), OperationName)
1195         Объявляет — const FName OperationObjectName = ProviderSettings.MakeOperationObjectName(Service, OperationName);
1196         Вызывает Operation->Rename(*OperationObjectName.ToString(), Operation->GetOuter())
1198         Вызывает Operation->BindToTypeInfo()
1203 Возвращает true
```

<a id="sym-358771"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::FWebAPISwaggerSchemaConverter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 33 · prototype

```
UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::FWebAPISwaggerSchemaConverter(const TSharedPtr<const UE::WebAPI::OpenAPI::V2::FSwagger> & InSwagger,UWebAPISchema * InWebAPISchema,const TSharedRef<FWebAPIMessageLog> & InMessageLog,const FWebAPIProviderSettings & InProviderSettings)
```

[Разбор связанной реализации](symbols-0359.md#sym-358741)

<a id="sym-358772"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::Convert

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 39 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::Convert()
```

[Разбор связанной реализации](symbols-0359.md#sym-358742)

<a id="sym-358773"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::NameTransformer

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 42 · prototype

```
FString UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::NameTransformer(const FWebAPINameVariant & InString) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358743)

<a id="sym-358774"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 44 · prototype

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType(FString InJsonType,FString InTypeHint,FString InDefinitionName,const TSharedPtr<OpenAPI::V2::FSchema> & InSchema=nullptr) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358744)

<a id="sym-358775"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 47 · prototype

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveType(const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName={},FString InJsonType={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358748)

<a id="sym-358776"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetTypeForContentType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 49 · prototype

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetTypeForContentType(const FString & InContentType)
```

[Разбор связанной реализации](symbols-0359.md#sym-358745)

<a id="sym-358777"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetDefaultJsonTypeForStorage

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 52 · prototype

```
FString UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::GetDefaultJsonTypeForStorage(const StorageType & InStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-358778"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 55 · prototype

```
TSharedPtr<ObjectType> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-358779"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 59 · prototype

```
TSharedPtr<ObjectType> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference(const Json::TJsonReference<ObjectType> & InJsonReference,FString & OutDefinitionName,bool bInCheck=true)
```

[Разбор связанной реализации](symbols-0359.md#sym-358752)

Комментарий исходника

```
Only resolves if necessary.
```

<a id="sym-358780"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolvePropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 63 · prototype

```
FWebAPINameVariant UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolvePropertyName(const TObjectPtr<UWebAPIProperty> & InProperty,const FWebAPITypeNameVariant & InPotentialName,const TOptional<bool> & bInIsArray={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358751)

<a id="sym-358781"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 66 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::IsArray(const TSharedPtr<SchemaType> & InSchema)
```

Реализация для этой записи пока не установлена.

<a id="sym-358782"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModelBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 69 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModelBase(const TSharedPtr<SchemaType> & InSchema,ModelType * OutModel)
```

[Разбор связанной реализации](symbols-0359.md#sym-358755)

<a id="sym-358783"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 72 · prototype

```
TObjectPtr<UWebAPIEnum> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertEnum(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InEnumTypeName={}) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358756)

<a id="sym-358784"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 76 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPINameVariant & InPropertyName,UWebAPIProperty * OutProperty)
```

Комментарий исходника

```
Modifies an existing Property using the supplied source object.
```

<a id="sym-358785"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 80 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName,UWebAPIProperty * OutProperty)
```

[Разбор связанной реализации](symbols-0359.md#sym-358805)

Комментарий исходника

```
Modifies an existing Property using the supplied source object.
```

<a id="sym-358786"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 83 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const FWebAPITypeNameVariant & InPropertyTypeName,UWebAPIProperty * OutProperty)
```

[Разбор связанной реализации](symbols-0359.md#sym-358758)

Комментарий исходника

```
Modifies an existing Property using the supplied TypeInfo.
```

<a id="sym-358787"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 87 · prototype

```
TObjectPtr<UWebAPIProperty> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertProperty(const TSharedPtr<SchemaType> & InSrcSchema,const TObjectPtr<UWebAPIModel> & InModel,const FWebAPINameVariant & InPropertyName={},const FString & InDefinitionName={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358806)

Комментарий исходника

```
Creates a new Property from the supplied source object.
```

<a id="sym-358788"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 91 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

[Разбор связанной реализации](symbols-0359.md#sym-358807)

Комментарий исходника

```
Modifies an existing Model using the supplied source object.
```

<a id="sym-358789"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 95 · prototype

```
TObjectPtr<UWebAPIModel> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358809)

Комментарий исходника

```
Creates a new Model from the supplied source object.
```

<a id="sym-358790"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperationParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 97 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperationParameter(const FWebAPINameVariant & InParameterName,const TSharedPtr<OpenAPI::V2::FParameter> & InParameter,const FString & InDefinitionName,UWebAPIOperationParameter * OutParameter)
```

[Разбор связанной реализации](symbols-0359.md#sym-358759)

<a id="sym-358791"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 99 · prototype

```
TObjectPtr<UWebAPIParameter> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameter(const TSharedPtr<OpenAPI::V2::FParameter> & InSrcParameter)
```

[Разбор связанной реализации](symbols-0359.md#sym-358760)

<a id="sym-358792"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 101 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertRequest(const FWebAPITypeNameVariant & InOperationName,const TSharedPtr<OpenAPI::V2::FOperation> & InOperation,UWebAPIOperationRequest * OutRequest)
```

[Разбор связанной реализации](symbols-0359.md#sym-358761)

<a id="sym-358793"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 103 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertResponse(const FWebAPITypeNameVariant & InOperationName,uint32 InResponseCode,const TSharedPtr<OpenAPI::V2::FResponse> & InResponse,UWebAPIOperationResponse * OutResponse)
```

[Разбор связанной реализации](symbols-0359.md#sym-358762)

<a id="sym-358794"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 105 · prototype

```
TObjectPtr<UWebAPIOperation> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertOperation(const FString & InPath,const FString & InVerb,const TSharedPtr<OpenAPI::V2::FOperation> & InSrcOperation,const FWebAPITypeNameVariant & InOperationTypeName={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358763)

<a id="sym-358795"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 107 · prototype

```
TObjectPtr<UWebAPIService> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService(const FWebAPINameVariant & InName) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358764)

<a id="sym-358796"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 108 · prototype

```
TObjectPtr<UWebAPIService> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertService(const TSharedPtr<OpenAPI::V2::FTag> & InTag) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358765)

<a id="sym-358797"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModels

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 110 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModels(const TMap<FString,TSharedPtr<OpenAPI::V2::FSchema>> & InSchemas,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358766)

<a id="sym-358798"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameters

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 111 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertParameters(const TMap<FString,TSharedPtr<OpenAPI::V2::FParameter>> & InParameters,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358767)

<a id="sym-358799"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertSecurity

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 113 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertSecurity(const UE::WebAPI::OpenAPI::V2::FSwagger & InSwagger,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358768)

<a id="sym-358800"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertTags

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 115 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertTags(const TArray<TSharedPtr<OpenAPI::V2::FTag>> & InTags,UWebAPISchema * OutSchema) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358769)

<a id="sym-358801"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertPaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 117 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertPaths(const TMap<FString,TSharedPtr<OpenAPI::V2::FPath>> & InPaths,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358770)

<a id="sym-358802"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 127 · prototype

```
TSharedPtr<OpenAPI::V2::FSchema> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference(const FString & InDefinitionName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358749)

<a id="sym-358803"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 130 · prototype

```
TSharedPtr<OpenAPI::V2::FParameter> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ResolveReference(const FString & InDefinitionName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358750)

<a id="sym-358804"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.h, строка 134 · prototype

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel(const TSharedPtr<OpenAPI::V2::FParameter> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

[Разбор связанной реализации](symbols-0359.md#sym-358808)

Комментарий исходника

```
Modifies an existing Model using the supplied source object.
```

<a id="sym-358805"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.inl, строка 15 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName,UWebAPIProperty * OutProperty)
```

AST · строки 15–103

```
21 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V2::FSchemaBase>::Value, "Type is not derived from OpenAPI::V2::FSchemaBase.");
23 Объявляет — FString DefinitionName = !InDefinitionName.IsEmpty() ? InDefinitionName : ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName);
27 Объявляет — TSharedPtr<UE::WebAPI::OpenAPI::V2::FSchema> ItemSchema = InSchema;
28 Если (InSchema->Items.IsSet())
30   Если (!InSchema->Items->GetPath().IsEmpty())
32     Записывает в ItemSchema значение ResolveReference(InSchema->Items.GetValue(), DefinitionName)
33     Записывает в DefinitionName значение InSchema->Items->GetLastPathSegment()
37 Записывает в OutProperty->Type значение ResolveType<SchemaType>(ItemSchema, DefinitionName)
39 Объявляет — UWebAPIModelBase* ModelBase = OutProperty;
40 Если (!ConvertModelBase<SchemaType, UWebAPIModelBase>(ItemSchema, ModelBase))
42   Возвращает false
45 Записывает в OutProperty->bIsArray значение IsArray(InSchema)
47 Записывает в OutProperty->Name значение FWebAPINameInfo(NameTransformer(InPropertyName.ToString()), InPropertyName.GetJsonName(), OutProperty->Type)
48 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, OutProperty->Type.ToString(true), {})
49 Записывает в OutProperty->bIsRequired значение InSchema->bRequired.Get(false)
50 Вызывает OutProperty->BindToTypeInfo()
53 Если (InSchema->Enum.IsSet() && !InSchema->Enum->IsEmpty())
55   Объявляет — const FWebAPITypeNameVariant EnumTypeName = OutProperty->Type;
56   Вызывает EnumTypeName.TypeInfo->SetName(ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName))
58   Объявляет — const UWebAPIEnum* Enum = ConvertEnum(InSchema, EnumTypeName);
60   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitEnumForPropertyOfModel", "Implicit enum created for property \"{PropertyName}\" of model \"{ModelName}\"."), TEXT("PropertyName"), FText::FromString(*InPropertyName.ToString(true)), TEXT("ModelName"), FText::FromString(*InModelName.ToString(true)));
64   Вызывает MessageLog->LogInfo(LogMessage, FWebAPISwaggerProvider::LogName)
66   Обновляет Enum->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
68   Записывает в Enum->Name.TypeInfo->JsonName значение InPropertyName.GetJsonName()
69   Вызывает Enum->Name.TypeInfo->SetNested(InModelName)
71   Записывает в OutProperty->Type значение Enum->Name
72   Вызывает OutProperty->Type.TypeInfo->SetModel(Enum)
75 Иначе
75   Если (OutProperty->Type.ToString(true).IsEmpty())
77     Объявляет — const FWebAPITypeNameVariant ModelTypeName = OutProperty->Type;
78     Вызывает ModelTypeName.TypeInfo->SetName(ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName))
79     Записывает в ModelTypeName.TypeInfo->Prefix значение TEXT("F")
80     Вызывает ModelTypeName.TypeInfo->SetNested(InModelName)
82     Объявляет — UWebAPIModel* Model = OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.HasTypeInfo() ? ModelTypeName.TypeInfo.Get() : nullptr);
83     Вызывает PatchModel(InSchema, {}, Model)
85     Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitModelForPropertyOfModel", "Implicit model created for property \"{PropertyName}\" of model \"{ModelName}\"."), TEXT("PropertyName"), FText::FromString(*InPropertyName.ToString(true)), TEXT("ModelName"), FText::FromString(*InModelName.ToString(true)));
89     Вызывает MessageLog->LogInfo(LogMessage, FWebAPISwaggerProvider::LogName)
91     Обновляет Model->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
93     Записывает в Model->Name.TypeInfo->JsonName значение InPropertyName.GetJsonName()
94     Записывает в Model->Name.TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
96     Записывает в OutProperty->Type значение Model->Name
97     Вызывает OutProperty->Type.TypeInfo->SetModel(Model)
100 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, InModelName)
102 Возвращает true
```

<a id="sym-358806"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.inl, строка 106 · function

```
TObjectPtr<UWebAPIProperty> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertProperty(const TSharedPtr<SchemaType> & InSrcSchema,const TObjectPtr<UWebAPIModel> & InModel,const FWebAPINameVariant & InPropertyName,const FString & InDefinitionName)
```

AST · строки 106–127

```
108 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V2::FSchemaBase>::Value, "Type is not derived from OpenAPI::V2::FSchemaBase.");
110 Объявляет — const FWebAPINameVariant SrcPropertyName = InPropertyName;
111 Объявляет — FString SrcPropertyDefinitionName = ProviderSettings.MakeNestedPropertyTypeName(*InModel->Name.ToString(true), SrcPropertyName);
112 Объявляет — const TSharedPtr<OpenAPI::V2::FSchema> SrcPropertyValue = ResolveReference(InSrcSchema, SrcPropertyDefinitionName);
114 Если (SrcPropertyValue)
116   Объявляет — const TObjectPtr<UWebAPIProperty>& DstProperty = InModel->Properties.Add_GetRef(NewObject<UWebAPIProperty>(InModel));
117   Вызывает PatchProperty(InModel->Name, FWebAPINameInfo(NameTransformer(SrcPropertyName), SrcPropertyName.GetJsonName(), InModel->Name), SrcPropertyValue, SrcPropertyDefinitionName, DstProperty)
123   Возвращает DstProperty
126 Возвращает nullptr
```

<a id="sym-358807"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.inl, строка 130 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

AST · строки 130–200

```
132 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V2::FSchemaBase>::Value, "Type is not derived from OpenAPI::V2::FSchemaBase.");
134 Объявляет — FWebAPITypeNameVariant ModelTypeName;
135 Если (InModelTypeName.IsValid())
137   Записывает в ModelTypeName значение InModelTypeName
139 Иначе
139   Если (OutModel && OutModel->Name.HasTypeInfo())
141     Записывает в ModelTypeName значение OutModel->Name
143   Иначе
145     Объявляет — const FString ModelName = InSrcSchema->Name;
146     Вызывает check(!ModelName.IsEmpty())
148     Записывает в ModelTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(*ModelName), *ModelName, TEXT("F"))
155 Если (!InSrcSchema.IsValid())
157   Объявляет — FFormatNamedArguments Args;
158   Вызывает Args.Add(TEXT("ModelName"), FText::FromString(*ModelTypeName.ToString(true)))
159   Вызывает MessageLog->LogWarning( FText::Format(LOCTEXT("SchemaInvalid", "The schema for model \"{ModelName}\" was invalid/null."), Args), FWebAPISwaggerProvider::LogName)
164   Возвращает false
167 Объявляет — const TObjectPtr<UWebAPIModel>& Model = OutModel ? OutModel : OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.TypeInfo.Get());
169 Объявляет — UWebAPIModelBase* ModelBase = Model;
170 Если (!ConvertModelBase(InSrcSchema, ModelBase))
172   Возвращает false
175 Записывает в Model->Name значение ModelTypeName
177 Если (InSrcSchema->Properties.IsSet() && !InSrcSchema->Properties->IsEmpty())
179   Перебор — for (const TTuple<FString, Json::TJsonReference<OpenAPI::V2::FSchema>>& NamePropertyPair : InSrcSchema->Properties.GetValue())
181     Объявляет — const FString& SrcPropertyName = NamePropertyPair.Key;
182     Объявляет — FString SrcPropertyDefinitionName = ProviderSettings.MakeNestedPropertyTypeName(*ModelTypeName.ToString(true), SrcPropertyName);
183     Объявляет — TSharedPtr<OpenAPI::V2::FSchema> SrcPropertyValue = ResolveReference(NamePropertyPair.Value, SrcPropertyDefinitionName);
185     Если (SrcPropertyValue)
187       Объявляет — TObjectPtr<UWebAPIProperty>& DstProperty = Model->Properties.Add_GetRef(NewObject<UWebAPIProperty>(Model));
188       Вызывает PatchProperty(Model->Name, FWebAPINameInfo(NameTransformer(SrcPropertyName), SrcPropertyName, ModelTypeName), SrcPropertyValue, SrcPropertyDefinitionName, DstProperty)
197 Вызывает Model->BindToTypeInfo()
199 Возвращает true
```

<a id="sym-358808"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.inl, строка 203 · function

```
bool UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::PatchModel(const TSharedPtr<OpenAPI::V2::FParameter> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

Границы Ctags · строки 203–251

```
205 Объявляет — FWebAPITypeNameVariant ModelTypeName;
206 Если (InModelTypeName.IsValid() && InModelTypeName.HasTypeInfo())
208   Записывает в ModelTypeName значение InModelTypeName
210 Иначе
210   Если (OutModel && OutModel->Name.HasTypeInfo())
212     Записывает в ModelTypeName значение OutModel->Name
214   Иначе
216     Объявляет — const FString ModelName = InSrcSchema->Name;
217     Вызывает check(!ModelName.IsEmpty())
219     Записывает в ModelTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(*ModelName), *ModelName, TEXT("F"))
226 Если (!InSrcSchema.IsValid())
228   Объявляет — FFormatNamedArguments Args;
229   Вызывает Args.Add(TEXT("ModelName"), FText::FromString(*ModelTypeName.ToString(true)))
230   Вызывает MessageLog->LogWarning( FText::Format(LOCTEXT("SchemaInvalid", "The schema for model \"{ModelName}\" was invalid/null."), Args), FWebAPISwaggerProvider::LogName)
235   Возвращает false
238 Объявляет — UWebAPIModel* Model = OutModel ? OutModel : OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.TypeInfo.Get());
240 Объявляет — UWebAPIModelBase* ModelBase = Model;
241 Если (!ConvertModelBase<OpenAPI::V2::FParameter, UWebAPIModelBase>(InSrcSchema, ModelBase))
243   Возвращает false
246 Записывает в Model->Name значение ModelTypeName
248 Вызывает Model->BindToTypeInfo()
250 Возвращает true
```

<a id="sym-358809"></a>

## UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerConverter.inl, строка 254 · function

```
TObjectPtr<UWebAPIModel> UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter::ConvertModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName)
```

AST · строки 254–282

```
256 Вызывает check(InSrcSchema.IsValid())
258 Объявляет — FWebAPITypeNameVariant ModelTypeName;
259 Если (InModelTypeName.IsValid() && ModelTypeName.HasTypeInfo())
261   Записывает в ModelTypeName значение InModelTypeName
263 Иначе
265   Объявляет — const FString ModelName = InSrcSchema->Name;
266   Вызывает check(!ModelName.IsEmpty())
268   Записывает в ModelTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(*ModelName), *ModelName, TEXT("F"))
275 Объявляет — const TObjectPtr<UWebAPIModel>& Model = OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.TypeInfo.Get());
276 Если (PatchModel(InSrcSchema, ModelTypeName, Model))
278   Возвращает Model
281 Возвращает nullptr
```

<a id="sym-358810"></a>

## FWebAPIOperationResponseKeyFuncs::GetSetKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.cpp, строка 15 · function

```
uint32 FWebAPIOperationResponseKeyFuncs::GetSetKey(const TObjectPtr<UWebAPIOperationResponse> & Element)
```

AST · строки 15–15

```
15 Возвращает Element->Code
```

<a id="sym-358811"></a>

## FWebAPIOperationResponseKeyFuncs::GetKeyHash

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.cpp, строка 16 · function

```
uint32 FWebAPIOperationResponseKeyFuncs::GetKeyHash(const uint32 & Key)
```

AST · строки 16–16

```
16 Возвращает Key
```

<a id="sym-358812"></a>

## FWebAPIOperationResponseKeyFuncs::Matches

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.cpp, строка 17 · function

```
bool FWebAPIOperationResponseKeyFuncs::Matches(const uint32 & A,const uint32 & B)
```

AST · строки 17–17

```
17 Возвращает (A == B)
```

<a id="sym-358813"></a>

## UWebAPISwaggerFactory::UWebAPISwaggerFactory

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.cpp, строка 20 · function

```
UWebAPISwaggerFactory::UWebAPISwaggerFactory()
```

AST · строки 20–23

```
21 Инициализирует — : Provider(MakeShared<FWebAPISwaggerProvider>())
22 Пустое тело функции.
```

<a id="sym-358814"></a>

## UWebAPISwaggerFactory::CanImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.cpp, строка 25 · function

```
bool UWebAPISwaggerFactory::CanImportWebAPI(const FString & InFileName,const FString & InFileContents)
```

AST · строки 25–34

```
27 Объявляет — TSharedPtr<FJsonObject> JsonObject;
28 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(InFileContents), JsonObject))
30   Возвращает false
33 Возвращает JsonObject->HasField(TEXT("swagger"))
```

<a id="sym-358815"></a>

## UWebAPISwaggerFactory::ImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.cpp, строка 36 · function

```
TFuture<bool> UWebAPISwaggerFactory::ImportWebAPI(UWebAPIDefinition * InDefinition,const FString & InFileName,const FString & InFileContents)
```

AST · строки 36–55

```
38 Объявляет — TSharedPtr<FJsonObject> JsonObject;
39 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(InFileContents), JsonObject))
41   Вызывает UE_LOGF(LogWebAPIOpenAPI, Error, "Couldn't deserialize file contents as Json")
42   Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
46 Объявляет — UWebAPISwaggerAssetData* ImportData = InDefinition->AddOrGetImportedDataCache<UWebAPISwaggerAssetData>("Swagger");
47 Записывает в ImportData->FileContents значение InFileContents
50 Возвращает Provider->ConvertToWebAPISchema(InDefinition) .Next([](EWebAPIConversionResult bInConversionResult) { return bInConversionResult == EWebAPIConversionResult::Succeeded; })
```

<a id="sym-358816"></a>

## UWebAPISwaggerFactory::ImportWebAPI::__anoncefb83ac0102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.cpp, строка 52 · function

```
UWebAPISwaggerFactory::ImportWebAPI::__anoncefb83ac0102(EWebAPIConversionResult bInConversionResult)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает bInConversionResult == EWebAPIConversionResult::Succeeded
```

<a id="sym-358817"></a>

## UWebAPISwaggerFactory::UWebAPISwaggerFactory

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.h, строка 29 · prototype

```
UWebAPISwaggerFactory::UWebAPISwaggerFactory()
```

[Разбор связанной реализации](symbols-0359.md#sym-358813)

<a id="sym-358818"></a>

## UWebAPISwaggerFactory::CanImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.h, строка 31 · prototype

```
bool UWebAPISwaggerFactory::CanImportWebAPI(const FString & InFileName,const FString & InFileContents)
```

[Разбор связанной реализации](symbols-0359.md#sym-358814)

<a id="sym-358819"></a>

## UWebAPISwaggerFactory::ImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerFactory.h, строка 32 · prototype

```
TFuture<bool> UWebAPISwaggerFactory::ImportWebAPI(UWebAPIDefinition * InDefinition,const FString & InFileName,const FString & InFileContents)
```

[Разбор связанной реализации](symbols-0359.md#sym-358815)

<a id="sym-358820"></a>

## FWebAPISwaggerProvider::ConvertToWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerProvider.cpp, строка 16 · function

```
TFuture<EWebAPIConversionResult> FWebAPISwaggerProvider::ConvertToWebAPISchema(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

AST · строки 16–69

```
18 Объявляет — TFuture<EWebAPIConversionResult> FailedWithErrorsResult = MakeFulfilledPromise<EWebAPIConversionResult>(EWebAPIConversionResult::FailedWithErrors).GetFuture();
19 Объявляет — TFuture<EWebAPIConversionResult> FailedWithWarningsResult = MakeFulfilledPromise<EWebAPIConversionResult>(EWebAPIConversionResult::FailedWithWarnings).GetFuture();
21 Если (!InDefinition.IsValid())
23   Вызывает UE_LOGF(LogWebAPIOpenAPI, Error, "The WebAPI Definition was invalid.")
24   Возвращает FailedWithErrorsResult
28 Объявляет — const UWebAPISwaggerAssetData* AssetData = InDefinition->AddOrGetImportedDataCache<UWebAPISwaggerAssetData>(TEXT("Swagger"));
30 Объявляет — const TSharedPtr<FWebAPIMessageLog> MessageLog = InDefinition->GetMessageLog();
31 Вызывает check(MessageLog.IsValid())
34 Объявляет — TSharedPtr<FJsonObject> JsonObject;
35 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(AssetData->FileContents), JsonObject))
37   Вызывает MessageLog->LogError(FText::FromString(TEXT("Couldn't deserialize file contents as Json.")), FWebAPISwaggerProvider::LogName)
38   Возвращает FailedWithErrorsResult
42 Объявляет — TSharedPtr<UE::WebAPI::OpenAPI::V2::FSwagger> Root = MakeShared<UE::WebAPI::OpenAPI::V2::FSwagger>();
43 Если (!Root->FromJson(JsonObject.ToSharedRef()))
45   Вызывает MessageLog->LogError(FText::FromString(TEXT("Failed to load the Swagger schema.")), FWebAPISwaggerProvider::LogName)
46   Возвращает FailedWithErrorsResult
50 Объявляет — UWebAPISchema* WebAPISchema = InDefinition->GetWebAPISchema();
51 Вызывает WebAPISchema->TypeRegistry->Clear()
52 Объявляет — const TSharedRef<UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter, ESPMode::ThreadSafe> Converter = MakeShared<UE::WebAPI::Swagger::FWebAPISwaggerSchemaConverter>( Root, WebAPISchema, MessageLog.ToSharedRef(), InDefinition->GetProviderSettings());
57 Если (Converter->Convert())
59   Если (!WebAPISchema->TypeRegistry->CheckAllNamed())
61     Возвращает FailedWithWarningsResult
64   Возвращает MakeFulfilledPromise<EWebAPIConversionResult>(EWebAPIConversionResult::Succeeded).GetFuture()
67 Вызывает MessageLog->LogError(FText::FromString(TEXT("Failed to convert the Swagger schema to the WebAPI schema.")), FWebAPISwaggerProvider::LogName)
68 Возвращает FailedWithErrorsResult
```

<a id="sym-358821"></a>

## UE::WebAPI::OpenAPI::V2::FItems::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 9 · function

```
bool UE::WebAPI::OpenAPI::V2::FItems::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 9–30

```
11 Объявляет — bool bSetAField = false;
12 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("type"), Type)
13 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("format"), Format)
14 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("items"), Items)
15 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("collectionFormat"), CollectionFormat)
16 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("default"), Default)
17 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maximum"), Maximum)
18 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMaximum"), ExclusiveMaximum)
19 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minimum"), Minimum)
20 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMinimum"), ExclusiveMinimum)
21 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxLength"), MaxLength)
22 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minLength"), MinLength)
23 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("pattern"), Pattern)
24 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minItems"), MinItems)
25 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxItems"), MaxItems)
26 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("uniqueItems"), bUniqueItems)
27 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("enum"), Enum)
28 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("multipleOf"), MultipleOf)
29 Возвращает bSetAField
```

<a id="sym-358822"></a>

## UE::WebAPI::OpenAPI::V2::FExternalDocumentation::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 32 · function

```
bool UE::WebAPI::OpenAPI::V2::FExternalDocumentation::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 32–38

```
34 Объявляет — bool bSetAField = false;
35 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
36 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("url"), Url)
37 Возвращает bSetAField
```

<a id="sym-358823"></a>

## UE::WebAPI::OpenAPI::V2::FXML::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 40 · function

```
bool UE::WebAPI::OpenAPI::V2::FXML::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 40–49

```
42 Объявляет — bool bSetAField = false;
43 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
44 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("namespace"), Namespace)
45 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("prefix"), Prefix)
46 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("attribute"), Attribute)
47 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("wrapped"), Wrapped)
48 Возвращает bSetAField
```

<a id="sym-358824"></a>

## UE::WebAPI::OpenAPI::V2::FSchemaBase::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 51 · function

```
bool UE::WebAPI::OpenAPI::V2::FSchemaBase::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 51–72

```
53 Объявляет — bool bSetAField = false;
54 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
55 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
56 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("default"), Default)
57 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maximum"), Maximum)
58 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMaximum"), bExclusiveMaximum)
59 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minimum"), Minimum)
60 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMinimum"), bExclusiveMinimum)
61 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxLength"), MaxLength)
62 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minLength"), MinLength)
63 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("pattern"), Pattern)
64 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxItems"), MaxItems)
65 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minItems"), MinItems)
66 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("uniqueItems"), bUniqueItems)
67 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("required"), bRequired)
68 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("enum"), Enum)
69 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("type"), Type)
70 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("items"), Items)
71 Возвращает bSetAField
```

<a id="sym-358825"></a>

## UE::WebAPI::OpenAPI::V2::FSchema::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 74 · function

```
bool UE::WebAPI::OpenAPI::V2::FSchema::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 74–88

```
76 Объявляет — bool bSetAField = Super::FromJson(InJson);
77 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("format"), Format)
78 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("title"), Title)
79 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("allOf"), AllOf)
80 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("properties"), Properties)
81 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("additionalProperties"), AdditionalProperties)
82 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("discriminator"), Discriminator)
83 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("readOnly"), bReadOnly)
84 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("xml"), XML)
85 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
86 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("example"), Example)
87 Возвращает bSetAField
```

<a id="sym-358826"></a>

## UE::WebAPI::OpenAPI::V2::FParameter::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 90 · function

```
bool UE::WebAPI::OpenAPI::V2::FParameter::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 90–99

```
92 Объявляет — bool bSetAField = Super::FromJson(InJson);
93 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("in"), In)
94 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
95 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("format"), Format)
96 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("schema"), Schema)
97 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("multipleOf"), MultipleOf)
98 Возвращает bSetAField
```

<a id="sym-358827"></a>

## UE::WebAPI::OpenAPI::V2::FHeader::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 101 · function

```
bool UE::WebAPI::OpenAPI::V2::FHeader::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 101–123

```
103 Объявляет — bool bSetAField = false;
104 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
105 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("type"), Type)
106 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("format"), Format)
107 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("items"), Items)
108 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("collectionFormat"), CollectionFormat)
109 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("default"), Default)
110 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maximum"), Maximum)
111 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMaximum"), bExclusiveMaximum)
112 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minimum"), Minimum)
113 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMinimum"), bExclusiveMinimum)
114 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxLength"), MaxLength)
115 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minLength"), MinLength)
116 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("pattern"), Pattern)
117 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxItems"), MaxItems)
118 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minItems"), MinItems)
119 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("uniqueItems"), bUniqueItems)
120 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("enum"), Enum)
121 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("multipleOf"), MultipleOf)
122 Возвращает bSetAField
```

<a id="sym-358828"></a>

## UE::WebAPI::OpenAPI::V2::FExample::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 125 · function

```
bool UE::WebAPI::OpenAPI::V2::FExample::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 125–129

```
127 Объявляет — const bool bSetAField = false;
128 Возвращает bSetAField
```

<a id="sym-358829"></a>

## UE::WebAPI::OpenAPI::V2::FResponse::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 131 · function

```
bool UE::WebAPI::OpenAPI::V2::FResponse::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 131–139

```
133 Объявляет — bool bSetAField = false;
134 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
135 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("schema"), Schema)
136 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("headers"), Headers)
137 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("examples"), Examples)
138 Возвращает bSetAField
```

<a id="sym-358830"></a>

## UE::WebAPI::OpenAPI::V2::FScopes::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 141 · function

```
bool UE::WebAPI::OpenAPI::V2::FScopes::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 141–145

```
143 Объявляет — const bool bSetAField = false;
144 Возвращает bSetAField
```

<a id="sym-358831"></a>

## UE::WebAPI::OpenAPI::V2::FSecurityScheme::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 147 · function

```
bool UE::WebAPI::OpenAPI::V2::FSecurityScheme::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 147–159

```
149 Объявляет — bool bSetAField = false;
150 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("type"), Type)
151 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
152 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
153 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("in"), In)
154 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("flow"), Flow)
155 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("authorizationUrl"), AuthorizationUrl)
156 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("tokenUrl"), TokenUrl)
157 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("scopes"), Scopes)
158 Возвращает bSetAField
```

<a id="sym-358832"></a>

## UE::WebAPI::OpenAPI::V2::FSecurityRequirement::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 161 · function

```
bool UE::WebAPI::OpenAPI::V2::FSecurityRequirement::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 161–165

```
163 Объявляет — const bool bSetAField = false;
164 Возвращает bSetAField
```

<a id="sym-358833"></a>

## UE::WebAPI::OpenAPI::V2::FTag::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 167 · function

```
bool UE::WebAPI::OpenAPI::V2::FTag::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 167–174

```
169 Объявляет — bool bSetAField = false;
170 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
171 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
172 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
173 Возвращает bSetAField
```

<a id="sym-358834"></a>

## UE::WebAPI::OpenAPI::V2::FPath::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 176 · function

```
bool UE::WebAPI::OpenAPI::V2::FPath::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 176–188

```
178 Объявляет — bool bSetAField = false;
179 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("get"), Get)
180 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("put"), Put)
181 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("post"), Post)
182 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("delete"), Delete)
183 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("options"), Options)
184 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("head"), Head)
185 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("patch"), Patch)
186 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("parameters"), Parameters)
187 Возвращает bSetAField
```

<a id="sym-358835"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 190 · function

```
bool UE::WebAPI::OpenAPI::V2::FSwagger::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 190–251

```
192 Объявляет — bool bSetAField = false;
194 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("swagger"), Swagger)
195 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("definitions"), Definitions)
196 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("info"), Info)
197 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("host"), Host)
198 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("basePath"), BasePath)
199 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("schemes"), Schemes)
200 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("consumes"), Consumes)
201 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("produces"), Produces)
202 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("paths"), Paths)
203 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("parameters"), Parameters)
204 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("responses"), Responses)
205 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("securityDefinitions"), SecurityDefinitions)
206 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("security"), Security)
207 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("tags"), Tags)
208 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
210 Вызывает Algo::ForEachIf(Definitions.Get({}), [](const TPair<FString, TSharedPtr<FSchema>>& KVP) { return KVP.Value->Name.IsEmpty(); }, [](const TPair<FString, TSharedPtr<FSchema>>& KVP) { KVP.Value->Name = KVP.Key; })
220 Вызывает Algo::ForEachIf(Parameters.Get({}), [](const TPair<FString, TSharedPtr<FParameter>>& KVP) { return KVP.Value->Name.IsEmpty(); }, [](const TPair<FString, TSharedPtr<FParameter>>& KVP) { KVP.Value->Name = KVP.Key; })
230 Вызывает Algo::ForEachIf(Responses.Get({}), [](const TPair<FString, TSharedPtr<FResponse>>& KVP) { return !KVP.Value->Name.IsSet(); }, [](const TPair<FString, TSharedPtr<FResponse>>& KVP) { KVP.Value->Name = KVP.Key; })
240 Вызывает Algo::ForEachIf(SecurityDefinitions.Get({}), [](const TPair<FString, TSharedPtr<FSecurityScheme>>& KVP) { return !KVP.Value->Name.IsSet(); }, [](const TPair<FString, TSharedPtr<FSecurityScheme>>& KVP) { KVP.Value->Name = KVP.Key; })
250 Возвращает bSetAField
```

<a id="sym-358836"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 212 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650102(const TPair<FString, TSharedPtr<FSchema>>& KVP)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — []
213 Возвращает KVP.Value->Name.IsEmpty()
```

<a id="sym-358837"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650202

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 216 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650202(const TPair<FString, TSharedPtr<FSchema>>& KVP)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — []
217 Записывает в KVP.Value->Name значение KVP.Key
```

<a id="sym-358838"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650302

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 222 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650302(const TPair<FString, TSharedPtr<FParameter>>& KVP)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — []
223 Возвращает KVP.Value->Name.IsEmpty()
```

<a id="sym-358839"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650402

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 226 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650402(const TPair<FString, TSharedPtr<FParameter>>& KVP)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — []
227 Записывает в KVP.Value->Name значение KVP.Key
```

<a id="sym-358840"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650502

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 232 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650502(const TPair<FString, TSharedPtr<FResponse>>& KVP)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — []
233 Возвращает !KVP.Value->Name.IsSet()
```

<a id="sym-358841"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650602

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 236 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650602(const TPair<FString, TSharedPtr<FResponse>>& KVP)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — []
237 Записывает в KVP.Value->Name значение KVP.Key
```

<a id="sym-358842"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650702

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 242 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650702(const TPair<FString, TSharedPtr<FSecurityScheme>>& KVP)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — []
243 Возвращает !KVP.Value->Name.IsSet()
```

<a id="sym-358843"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650802

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 246 · function

```
UE::WebAPI::OpenAPI::V2::FSwagger::FromJson::__anon09d5b6650802(const TPair<FString, TSharedPtr<FSecurityScheme>>& KVP)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Записывает в KVP.Value->Name значение KVP.Key
```

<a id="sym-358844"></a>

## UE::WebAPI::OpenAPI::V2::FLicense::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 253 · function

```
bool UE::WebAPI::OpenAPI::V2::FLicense::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 253–259

```
255 Объявляет — bool bSetAField = false;
256 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
257 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("url"), URL)
258 Возвращает bSetAField
```

<a id="sym-358845"></a>

## UE::WebAPI::OpenAPI::V2::FContact::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 261 · function

```
bool UE::WebAPI::OpenAPI::V2::FContact::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 261–268

```
263 Объявляет — bool bSetAField = false;
264 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
265 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("url"), URL)
266 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("email"), Email)
267 Возвращает bSetAField
```

<a id="sym-358846"></a>

## UE::WebAPI::OpenAPI::V2::FInfo::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 270 · function

```
bool UE::WebAPI::OpenAPI::V2::FInfo::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 270–280

```
272 Объявляет — bool bSetAField = false;
273 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("title"), Title)
274 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
275 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("termsOfService"), TermsOfService)
276 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("contact"), Contact)
277 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("license"), License)
278 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("version"), Version)
279 Возвращает bSetAField
```

<a id="sym-358847"></a>

## UE::WebAPI::OpenAPI::V2::FOperation::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 282 · function

```
bool UE::WebAPI::OpenAPI::V2::FOperation::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 282–297

```
284 Объявляет — bool bSetAField = false;
285 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("tags"), Tags)
286 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("summary"), Summary)
287 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
288 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
289 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("operationId"), OperationId)
290 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("consumes"), Consumes)
291 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("produces"), Produces)
292 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("parameters"), Parameters)
293 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("responses"), Responses)
294 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("schemes"), Schemes)
295 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("security"), Security)
296 Возвращает bSetAField
```

<a id="sym-358848"></a>

## UE::WebAPI::OpenAPI::V2::FReference::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V2/WebAPISwaggerSchema.cpp, строка 299 · function

```
bool UE::WebAPI::OpenAPI::V2::FReference::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 299–304

```
301 Объявляет — bool bSetAField = false;
302 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("$ref"), $Ref)
303 Возвращает bSetAField
```

<a id="sym-358849"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::FWebAPIOpenAPISchemaConverter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 36 · function

```
UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::FWebAPIOpenAPISchemaConverter(const TSharedPtr<const UE::WebAPI::OpenAPI::V3::FOpenAPIObject> & InOpenAPI,UWebAPISchema * InWebAPISchema,const TSharedRef<FWebAPIMessageLog> & InMessageLog,const FWebAPIProviderSettings & InProviderSettings)
```

AST · строки 36–44

```
38 Инициализирует — : InputSchema(InOpenAPI) , OutputSchema(InWebAPISchema) , MessageLog(InMessageLog) , ProviderSettings(InProviderSettings)
43 Пустое тело функции.
```

<a id="sym-358850"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::Convert

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 46 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::Convert()
```

AST · строки 46–99

```
48 Если (InputSchema->Info.IsValid())
50   Записывает в OutputSchema->APIName значение InputSchema->Info->Title
51   Записывает в OutputSchema->Version значение InputSchema->Info->Version
55 Если (InputSchema->Servers.IsSet() && !InputSchema->Servers->IsEmpty() && InputSchema->Servers.GetValue()[0].IsValid())
59   Объявляет — const TSharedPtr<V3::FServerObject> Server = InputSchema->Servers.GetValue()[0];
61   Объявляет — FString Url = Server->Url;
62   Объявляет — FString Scheme;
63   Вызывает FParse::SchemeNameFromURI(*Url, Scheme)
66   Если (!Scheme.IsEmpty())
68     Вызывает OutputSchema->URISchemes.Add(Scheme)
71   Записывает в Url значение Url.Replace(*(Scheme + TEXT("://")), TEXT(""))
72   Вызывает Url.Split(TEXT("/"), &OutputSchema->Host, &OutputSchema->BaseUrl)
75   Если (OutputSchema->Host.IsEmpty())
77     Вызывает MessageLog->LogWarning(LOCTEXT("NoHostProvided", "The specification did not contain a host Url, this should be specified manually in the generated project settings."), FWebAPIOpenAPIProvider::LogName)
82 Если (OutputSchema->URISchemes.IsEmpty())
84   Записывает в OutputSchema->URISchemes значение { TEXT("https") }
88 Объявляет — bool bSuccessfullyConverted = InputSchema->Tags.IsSet() ? ConvertTags(InputSchema->Tags.GetValue(), OutputSchema.Get()) : true;
92 Обновляет bSuccessfullyConverted операцией &= с InputSchema->Components.IsValid() ? ConvertModels(InputSchema->Components->Schemas, OutputSchema.Get()) : true
96 Обновляет bSuccessfullyConverted операцией &= с ConvertPaths(InputSchema->Paths, OutputSchema.Get())
98 Возвращает bSuccessfullyConverted
```

<a id="sym-358851"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::NameTransformer

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 101 · function

```
FString UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::NameTransformer(const FWebAPINameVariant & InString) const
```

Возвращает результат ProviderSettings.ToPascalCase с аргументами InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает ProviderSettings.ToPascalCase(InString)
```

<a id="sym-358852"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveMappedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 106 · function

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveMappedType(const FString & InType)
```

AST · строки 106–146

```
108 Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
111 Объявляет — static TMap<FString, TObjectPtr<UWebAPITypeInfo>> TypeMap = { {TEXT("file"), StaticTypeRegistry->FilePath}, {TEXT("any"), StaticTypeRegistry->Object}, {TEXT("object"), StaticTypeRegistry->Object}, {TEXT("array"), StaticTypeRegistry->String}, {TEXT("boolean"), StaticTypeRegistry->Boolean}, {TEXT("byte"), StaticTypeRegistry->Byte}, {TEXT("integer"), StaticTypeRegistry->Int32}, {TEXT("int"), StaticTypeRegistry->Int32}, {TEXT("int32"), StaticTypeRegistry->Int32}, {TEXT("short"), StaticTypeRegistry->Int16}, {TEXT("int16"), StaticTypeRegistry->Int16}, {TEXT("long"), StaticTypeRegistry->Int64}, {TEXT("int64"), StaticTypeRegistry->Int64}, {TEXT("float"), StaticTypeRegistry->Float}, {TEXT("double"), StaticTypeRegistry->Double}, {TEXT("number"), StaticTypeRegistry->Int32}, {TEXT("char"), StaticTypeRegistry->Char}, {TEXT("date"), StaticTypeRegistry->DateTime}, {TEXT("date-time"), StaticTypeRegistry->DateTime}, {TEXT("password"), StaticTypeRegistry->String}, {TEXT("string"), StaticTypeRegistry->String}, {TEXT("void"), StaticTypeRegistry->Void}, {TEXT("null"), StaticTypeRegistry->Nullptr} };
140 Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfo = TypeMap.Find(InType))
142   Возвращает *FoundTypeInfo
145 Возвращает nullptr
```

<a id="sym-358853"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 148 · function

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType(FString InType,FString InFormat,FString InDefinitionName,const TSharedPtr<OpenAPI::V3::FSchemaObject> & InSchema)
```

AST · строки 148–235

```
154 Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
156 Объявляет — static TMap<EJson, FString> EJson_ValueToTypeName = { {EJson::None, TEXT("None")}, {EJson::Null, TEXT("nullptr")}, {EJson::String, TEXT("FString")}, {EJson::Boolean, TEXT("bool")}, {EJson::Number, TEXT("int32")}, {EJson::Array, TEXT("TArray")}, {EJson::Object, TEXT("UObject")}, };
166 Объявляет — static TMap<EJson, TObjectPtr<UWebAPITypeInfo>> EJson_ValueToTypeInfo = { {EJson::None, StaticTypeRegistry->Void}, {EJson::Null, StaticTypeRegistry->Nullptr}, {EJson::String, StaticTypeRegistry->String}, {EJson::Boolean, StaticTypeRegistry->Boolean}, {EJson::Number, StaticTypeRegistry->Int32}, {EJson::Array, StaticTypeRegistry->String}, {EJson::Object, StaticTypeRegistry->Object}, };
176 Объявляет — static TMap<FString, TObjectPtr<UWebAPITypeInfo>> JsonTypeValueToTypeInfo = { {TEXT("None"), StaticTypeRegistry->Void}, {TEXT("Null"), StaticTypeRegistry->Nullptr}, {TEXT("String"), StaticTypeRegistry->String}, {TEXT("Boolean"), StaticTypeRegistry->Boolean}, {TEXT("Number"), StaticTypeRegistry->Int32}, {TEXT("Array"), StaticTypeRegistry->String}, {TEXT("Object"), StaticTypeRegistry->Object}, };
186 Объявляет — TObjectPtr<UWebAPITypeInfo> Result = nullptr;
189 Если ((InType == TEXT("Object") || InType == TEXT("Array")) && !InDefinitionName.IsEmpty())
191   Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfo = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, InDefinitionName))
193     Записывает в Result значение *FoundTypeInfo
198 Если (!Result)
201   Если (const TObjectPtr<UWebAPITypeInfo>& FoundMappedTypeInfo = ResolveMappedType(InFormat.IsEmpty() ? InType : InFormat))
203     Возвращает FoundMappedTypeInfo
206   Иначе
206     Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfo = JsonTypeValueToTypeInfo.Find(InType))
208       Записывает в Result значение *FoundTypeInfo
212   Если (Result != nullptr && !Result->bIsBuiltinType)
215     Если (!InDefinitionName.IsEmpty())
218       Записывает в Result значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, InDefinitionName, InDefinitionName, Result)
223       Записывает в Result->Prefix значение TEXT("F")
224       Вызывает ensure(!Result->Name.IsEmpty())
226     Иначе
228       Вызывает checkNoEntry()
229       Записывает в Result значение Result->Duplicate(OutputSchema->TypeRegistry)
234 Возвращает Result
```

<a id="sym-358854"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetTypeForContentType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 237 · function

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetTypeForContentType(const FString & InContentType)
```

AST · строки 237–254

```
239 Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
241 Объявляет — static TMap<FString, TObjectPtr<UWebAPITypeInfo>> ContentTypeToTypeInfo = { {TEXT("application/json"), StaticTypeRegistry->JsonObject}, {TEXT("application/xml"), StaticTypeRegistry->String}, {TEXT("text/plain"), StaticTypeRegistry->String} };
247 Если (const TObjectPtr<UWebAPITypeInfo>* FoundTypeInfo = ContentTypeToTypeInfo.Find(InContentType.ToLower()))
249   Возвращает *FoundTypeInfo
253 Возвращает StaticTypeRegistry->String
```

<a id="sym-358855"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolvePropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 256 · function

```
FWebAPINameVariant UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolvePropertyName(const TObjectPtr<UWebAPIProperty> & InProperty,const FWebAPITypeNameVariant & InPotentialName,const TOptional<bool> & bInIsArray)
```

AST · строки 256–293

```
258 Вызывает check(InProperty)
260 Объявляет — const bool bIsArray = bInIsArray.Get(InProperty->bIsArray);
263 Если (bIsArray && InProperty->Name == ProviderSettings.GetDefaultArrayPropertyName())
265   Если (InPotentialName.IsValid())
267     Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(ProviderSettings.Pluralize(InPotentialName.ToString(true)), InProperty->Name.GetJsonName());
268     Возвращает NameInfo
271   Если (InProperty->Type.HasTypeInfo() && !InProperty->Type.TypeInfo->bIsBuiltinType)
273     Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(ProviderSettings.Pluralize(InProperty->Type.ToString(true)), InProperty->Name.GetJsonName());
274     Возвращает NameInfo
277 Иначе
277   Если (InProperty->Name == ProviderSettings.GetDefaultPropertyName())
279     Если (InPotentialName.IsValid())
281       Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(InPotentialName.ToString(true), InProperty->Name.GetJsonName());
282       Возвращает NameInfo
285     Если (InProperty->Type.HasTypeInfo() && !InProperty->Type.TypeInfo->bIsBuiltinType)
287       Объявляет — FWebAPINameInfo NameInfo = FWebAPINameInfo(InProperty->Type.ToString(true), InProperty->Name.GetJsonName());
288       Возвращает NameInfo
292 Возвращает InProperty->Name
```

<a id="sym-358856"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 295 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const FWebAPITypeNameVariant & InPropertyTypeName,UWebAPIProperty * OutProperty)
```

AST · строки 295–306

```
297 Записывает в OutProperty->Type значение InPropertyTypeName
298 Вызывает check(OutProperty->Type.IsValid())
300 Записывает в OutProperty->Name значение FWebAPINameInfo(NameTransformer(InPropertyName.ToString()), InPropertyName.GetJsonName(), OutProperty->Type)
301 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, OutProperty->Type.ToString(true), {})
302 Записывает в OutProperty->bIsRequired значение false
303 Вызывает OutProperty->BindToTypeInfo()
305 Возвращает true
```

<a id="sym-358857"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperationParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 308 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperationParameter(const FWebAPINameVariant & InParameterName,const TSharedPtr<OpenAPI::V3::FParameterObject> & InParameter,const FString & InDefinitionName,UWebAPIOperationParameter * OutParameter)
```

AST · строки 308–390

```
315 Объявляет — const TSharedPtr<V3::FSchemaObject> ParameterSchema = ResolveReference(InParameter->Schema.Get({}));
317 Объявляет — static TMap<FString, EWebAPIParameterStorage> InToStorage = { {TEXT("query"), EWebAPIParameterStorage::Query}, {TEXT("header"), EWebAPIParameterStorage::Header}, {TEXT("path"), EWebAPIParameterStorage::Path}, {TEXT("formData"), EWebAPIParameterStorage::Body}, {TEXT("body"), EWebAPIParameterStorage::Body} };
325 Записывает в OutParameter->Storage значение InToStorage[InParameter->In]
327 Если (ParameterSchema.IsValid())
329   Записывает в OutParameter->Type значение ResolveType(ParameterSchema, InDefinitionName)
332 Записывает в OutParameter->bIsArray значение IsArray(InParameter)
334 Объявляет — UWebAPIModelBase* ModelBase = Cast<UWebAPIModelBase>(OutParameter);
335 Если (!ConvertModelBase(InParameter, ModelBase))
337   Возвращает false
340 Записывает в OutParameter->Name значение FWebAPINameInfo(InParameterName.ToString(true), InParameterName.GetJsonName(), OutParameter->Type)
343 Если (OutParameter->Type.ToString(true).IsEmpty())
345   Объявляет — const FWebAPITypeNameVariant ModelTypeName = OutParameter->Type;
346   Вызывает ModelTypeName.TypeInfo->SetName(InDefinitionName)
347   Записывает в ModelTypeName.TypeInfo->Prefix значение TEXT("F")
349   Объявляет — UWebAPIModel* Model = OutputSchema->AddModel<UWebAPIModel>( ModelTypeName.HasTypeInfo() ? ModelTypeName.TypeInfo.Get() : nullptr);
351   Вызывает ConvertModel(InParameter->Schema.GetValue().GetShared(), {}, Model)
353   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitModelForParameterOfOperation", "Implicit model created for parameter \"{ParameterName}\" of operation \"{OperationName}\"."), TEXT("ParameterName"), FText::FromString(*InParameterName.ToString(true)), TEXT("OperationName"), FText::FromString(TEXT("?")));
357   Вызывает MessageLog->LogInfo(LogMessage, FWebAPIOpenAPIProvider::LogName)
359   Обновляет Model->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
361   Записывает в Model->Name.TypeInfo->JsonName значение InParameterName.GetJsonName()
362   Записывает в Model->Name.TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
364   Записывает в OutParameter->Type значение Model->Name
365   Вызывает OutParameter->Type.TypeInfo->SetModel(Model)
369 Если (InParameter->In == TEXT("body"))
371   Если (OutParameter->Name.ToString(true) == TEXT("Body"))
373     Записывает в OutParameter->Name значение InDefinitionName
376   Если (OutParameter->bIsArray)
378     Объявляет — FString Name = OutParameter->Name.ToString(true);
379     Записывает в Name значение ProviderSettings.Singularize(Name)
380     Записывает в Name значение ProviderSettings.Pluralize(Name)
381     Записывает в OutParameter->Name значение Name
385 Записывает в OutParameter->Description значение InParameter->Description.Get(TEXT(""))
386 Записывает в OutParameter->bIsRequired значение InParameter->bRequired.Get(false)
387 Вызывает OutParameter->BindToTypeInfo()
389 Возвращает true
```

<a id="sym-358858"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 392 · function

```
TObjectPtr<UWebAPIParameter> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameter(const TSharedPtr<OpenAPI::V3::FParameterObject> & InSrcParameter)
```

AST · строки 392–518

```
394 Объявляет — const FString* ParameterName = nullptr;
395 Перебор — for (const TPair<FString, Json::TJsonReference<V3::FParameterObject>>& ParameterPair : InputSchema->Components->Parameters)
397   Если (ParameterPair.Value.IsSet() && ParameterPair.Value.GetShared() == InSrcParameter)
399     Записывает в ParameterName значение &ParameterPair.Key
400     Выходит из ближайшего цикла или switch — break;
404 Вызывает check(ParameterName)
406 Если (!ParameterName)
408   Возвращает nullptr
411 Объявляет — const FString ParameterJsonName = InSrcParameter->Name.IsEmpty() ? *ParameterName : InSrcParameter->Name;
413 Объявляет — const FWebAPITypeNameVariant ParameterTypeName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Parameter, ProviderSettings.MakeParameterTypeName(NameTransformer(*ParameterName)), ParameterJsonName, TEXT("F"));
419 Записывает в ParameterTypeName.TypeInfo->Suffix значение TEXT("Parameter")
422 Объявляет — FString SrcParameterDefinitionName = NameTransformer(*ParameterName);
425 Объявляет — const TSharedPtr<OpenAPI::V3::FSchemaObject> SrcParameterSchema = ResolveReference(InSrcParameter->Schema.Get({}), SrcParameterDefinitionName, false);
427 Объявляет — const TObjectPtr<UWebAPIParameter> DstParameter = OutputSchema->AddParameter(ParameterTypeName.TypeInfo.Get());
429 Объявляет — static TMap<FString, EWebAPIParameterStorage> InToStorage = { {TEXT("query"), EWebAPIParameterStorage::Query}, {TEXT("header"), EWebAPIParameterStorage::Header}, {TEXT("path"), EWebAPIParameterStorage::Path}, {TEXT("formData"), EWebAPIParameterStorage::Body}, {TEXT("body"), EWebAPIParameterStorage::Body} };
437 Записывает в DstParameter->Storage значение InToStorage[InSrcParameter->In]
438 Записывает в DstParameter->bIsArray значение IsArray(InSrcParameter)
440 Объявляет — const TObjectPtr<UWebAPIModel> Model = Cast<UWebAPIModel>(DstParameter);
441 Если (!ConvertModel(InSrcParameter, ParameterTypeName, Model))
443   Возвращает nullptr
448 Объявляет — FString PropertyName = DstParameter->bIsArray ? ProviderSettings.GetDefaultArrayPropertyName() : ProviderSettings.GetDefaultPropertyName();
449 Записывает в SrcParameterDefinitionName значение ProviderSettings.MakeNestedPropertyTypeName(SrcParameterDefinitionName, PropertyName)
451 Объявляет — TObjectPtr<UWebAPIProperty>& DstProperty = DstParameter->Property = Model->Properties.Add_GetRef(NewObject<UWebAPIProperty>(Model));
452 Вызывает ConvertProperty(Model->Name, PropertyName, InSrcParameter, SrcParameterDefinitionName, DstProperty)
459 Если (SrcParameterSchema.IsValid() && SrcParameterSchema->Enum.IsSet() && !SrcParameterSchema->Enum->IsEmpty())
461   Объявляет — const FWebAPITypeNameVariant EnumTypeName = DstParameter->Type;
462   Вызывает EnumTypeName.TypeInfo->SetName(ProviderSettings.MakeParameterTypeName(*ParameterName))
463   Вызывает EnumTypeName.TypeInfo->SetNested(ParameterTypeName)
465   Объявляет — const UWebAPIEnum* Enum = ConvertEnum(SrcParameterSchema, EnumTypeName);
467   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitEnumForParameter", "Implicit enum created for parameter \"{Name}\"."), TEXT("Name"), FText::FromString(**ParameterName));
470   Вызывает MessageLog->LogInfo(LogMessage, FWebAPIOpenAPIProvider::LogName)
472   Обновляет Enum->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
474   Записывает в DstParameter->Type значение Enum->Name
475   Вызывает DstParameter->Type.TypeInfo->SetModel(Enum)
478 Иначе
478   Если (DstParameter->Type.ToString(true).IsEmpty())
480     Объявляет — const FWebAPITypeNameVariant ModelTypeName = DstParameter->Name;
481     Вызывает ModelTypeName.TypeInfo->SetName(SrcParameterDefinitionName)
482     Записывает в ModelTypeName.TypeInfo->Prefix значение TEXT("F")
483     Вызывает ModelTypeName.TypeInfo->SetNested(ParameterTypeName)
486     Вызывает ConvertModel(InSrcParameter, {}, DstParameter)
488     Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitModelForParameter", "Implicit model created for parameter \"{ParameterName}\"."), TEXT("ParameterName"), FText::FromString(**ParameterName));
491     Вызывает MessageLog->LogInfo(LogMessage, FWebAPIOpenAPIProvider::LogName)
493     Обновляет DstParameter->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
495     Записывает в DstParameter->Name.TypeInfo->JsonName значение ParameterTypeName.GetJsonName()
496     Записывает в DstParameter->Name.TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
501 Если (InSrcParameter->In == TEXT("body"))
503   Записывает в DstParameter->Name значение SrcParameterDefinitionName
505   Если (DstParameter->bIsArray)
507     Записывает в DstParameter->Name значение ProviderSettings.Pluralize(SrcParameterDefinitionName)
511 Вызывает DstParameter->BindToTypeInfo()
514 Записывает в DstParameter->Description значение InSrcParameter->Description.Get(TEXT(""))
515 Записывает в DstParameter->bIsRequired значение InSrcParameter->bRequired.Get(false)
517 Возвращает DstParameter
```

<a id="sym-358859"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 520 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertRequest(const FWebAPITypeNameVariant & InOperationName,const TSharedPtr<OpenAPI::V3::FOperationObject> & InOperation,UWebAPIOperationRequest * OutRequest)
```

AST · строки 520–616

```
522 Объявляет — const FWebAPITypeNameVariant RequestTypeName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, ProviderSettings.MakeRequestTypeName(InOperationName), InOperationName.ToString(true), IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Object);
527 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
528   Обновляет RequestTypeName.TypeInfo->DebugString операцией += с TEXT(">ConvertRequest")
530 Записывает в RequestTypeName.TypeInfo->Prefix значение TEXT("F")
532 Записывает в OutRequest->Name значение RequestTypeName
534 Если (!InOperation->Parameters.IsEmpty())
536   Перебор — for (Json::TJsonReference<OpenAPI::V3::FParameterObject>& SrcParameter : InOperation->Parameters)
538     Объявляет — FString SrcParameterDefinitionName;
540     Объявляет — TSharedPtr<OpenAPI::V3::FSchemaObject> SrcParameterSchema = ResolveReference(SrcParameter->Schema.Get({}), SrcParameterDefinitionName);
542     Объявляет — FWebAPINameVariant ParameterName = FWebAPINameInfo(NameTransformer(SrcParameter->Name), SrcParameter->Name);
543     Если (SrcParameterDefinitionName.IsEmpty())
545       Записывает в SrcParameterDefinitionName значение ProviderSettings.MakeNestedPropertyTypeName(InOperationName, ParameterName)
548     Объявляет — const TObjectPtr<UWebAPIOperationParameter> DstParameter = OutRequest->Parameters.Add_GetRef(NewObject<UWebAPIOperationParameter>(OutRequest));
549     Вызывает ConvertOperationParameter(ParameterName, SrcParameter.GetShared(), SrcParameterDefinitionName, DstParameter)
550     Вызывает DstParameter->BindToTypeInfo()
553     Если (SrcParameter->Name.Equals(TEXT("body"), ESearchCase::IgnoreCase) && !SrcParameterDefinitionName.IsEmpty())
556       Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, SrcParameterDefinitionName))
558         Записывает в DstParameter->Model значение Cast<UWebAPIModel>((*FoundGeneratedType)->GetModel())
559         Возвращает true
564 Иначе
564   Если (TSharedPtr<OpenAPI::V3::FRequestBodyObject> SrcRequestBody = ResolveReference(InOperation->RequestBody))
566     Если (!SrcRequestBody->Content.IsEmpty())
568       Объявляет — TSharedPtr<V3::FMediaTypeObject> MediaType = nullptr;
571       Если (const TSharedPtr<V3::FMediaTypeObject>* JsonMediaType = SrcRequestBody->Content.Find(UE::WebAPI::MimeType::NAME_Json.ToString()))
573         Записывает в MediaType значение *JsonMediaType
575       Иначе
575         Если (!SrcRequestBody->Content.IsEmpty())
577           Объявляет — TArray<FString> Keys;
578           Вызывает SrcRequestBody->Content.GetKeys(Keys)
579           Записывает в MediaType значение SrcRequestBody->Content[Keys[0]]
582       Если (MediaType.IsValid())
584         Объявляет — FString MediaTypeDefinitionName;
585         Объявляет — TSharedPtr<OpenAPI::V3::FSchemaObject> MediaTypeSchema = ResolveReference(MediaType->Schema, MediaTypeDefinitionName);
587         Объявляет — const TObjectPtr<UWebAPIOperationParameter> DstParameter = OutRequest->Parameters.Add_GetRef(NewObject<UWebAPIOperationParameter>(OutRequest));
588         Записывает в DstParameter->Type значение ResolveType(MediaTypeSchema, MediaTypeDefinitionName)
589         Вызывает check(DstParameter->Type.IsValid())
591         Записывает в DstParameter->Name значение ProviderSettings.GetDefaultPropertyName()
592         Записывает в DstParameter->Name значение ResolvePropertyName(DstParameter, DstParameter->Type.ToString(true))
593         Вызывает check(DstParameter->Name.IsValid())
595         Записывает в DstParameter->Storage значение EWebAPIParameterStorage::Body
596         Вызывает DstParameter->BindToTypeInfo()
601   Иначе
601     Если (ProviderSettings.bEnableArbitraryJsonPayloads)
603       Объявляет — FWebAPINameVariant ParameterName = TEXT("Value");
605       Объявляет — const TObjectPtr<UWebAPIOperationParameter> DstParameter = OutRequest->Parameters.Add_GetRef(NewObject<UWebAPIOperationParameter>(OutRequest));
606       Записывает в DstParameter->Type значение IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->JsonObject
607       Записывает в DstParameter->Name значение FWebAPINameInfo(ParameterName.ToString(true), ParameterName.GetJsonName(), DstParameter->Type)
608       Записывает в DstParameter->bIsMixin значение true
609       Записывает в DstParameter->Storage значение EWebAPIParameterStorage::Body
610       Вызывает DstParameter->BindToTypeInfo()
613 Вызывает OutRequest->BindToTypeInfo()
615 Возвращает true
```

<a id="sym-358860"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 618 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertResponse(const FWebAPITypeNameVariant & InOperationName,uint32 InResponseCode,const TSharedPtr<OpenAPI::V3::FResponseObject> & InResponse,UWebAPIOperationResponse * OutResponse)
```

AST · строки 618–668

```
620 Объявляет — const FWebAPITypeNameVariant ResponseTypeName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, ProviderSettings.MakeResponseTypeName(InOperationName, InResponseCode), InOperationName.ToString(true), IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Object);
625 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
626   Обновляет ResponseTypeName.TypeInfo->DebugString операцией += с TEXT(">ConvertResponse")
628 Записывает в ResponseTypeName.TypeInfo->Prefix значение TEXT("F")
630 Вызывает check(ResponseTypeName.HasTypeInfo())
632 Записывает в OutResponse->Name значение ResponseTypeName
633 Записывает в OutResponse->Code значение InResponseCode
634 Записывает в OutResponse->Description значение InResponse->Description
635 Записывает в OutResponse->Message значение OutResponse->Description
637 Если (InResponse->Content.IsSet())
639   Перебор — for(const TPair<FString, Json::TJsonReference<V3::FMediaTypeObject>>& Item : InResponse->Content.GetValue())
642     Объявляет — FString SrcPropertyDefinitionName;
643     Объявляет — TSharedPtr<V3::FSchemaObject> SrcResponseSchema = ResolveReference(Item.Value->Schema, SrcPropertyDefinitionName);
645     Объявляет — const FString PropertyName = SrcResponseSchema->Type.Get(GetDefaultJsonTypeForStorage(OutResponse->Storage)) == TEXT("array") ? ProviderSettings.GetDefaultArrayPropertyName() : ProviderSettings.GetDefaultPropertyName();
646     Объявляет — const TObjectPtr<UWebAPIProperty>& DstProperty = OutResponse->Properties.Add_GetRef(NewObject<UWebAPIProperty>(OutResponse));
647     Записывает в DstProperty->bIsMixin значение true
648     Вызывает ConvertProperty(OutResponse->Name, PropertyName, SrcResponseSchema, SrcPropertyDefinitionName, DstProperty)
656 Если (InResponse->Headers.IsSet())
658   Перебор — for (const TPair<FString, Json::TJsonReference<OpenAPI::V3::FHeaderObject>>& SrcHeader : InResponse->Headers.GetValue())
660     Объявляет — FString Key = SrcHeader.Key;
661     Объявляет — Json::TJsonReference<OpenAPI::V3::FHeaderObject> Value = SrcHeader.Value;
665 Вызывает OutResponse->BindToTypeInfo()
667 Возвращает true
```

<a id="sym-358861"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 670 · function

```
TObjectPtr<UWebAPIOperation> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperation(const FString & InPath,const FString & InVerb,const TSharedPtr<OpenAPI::V3::FOperationObject> & InSrcOperation,const FWebAPITypeNameVariant & InOperationTypeName)
```

AST · строки 670–764

```
672 Объявляет — FString OperationName = InSrcOperation->OperationId.Get(InSrcOperation->Summary.Get(TEXT("")));
673 Если (OperationName.IsEmpty())
677   Объявляет — TArray<FString> SplitPath;
678   Вызывает InPath.ParseIntoArray(SplitPath, TEXT("/"))
680   Вызывает Algo::ForEach(SplitPath, [&](FString& Str) { Str = NameTransformer(Str); })
685   Записывает в OperationName значение NameTransformer(InVerb) + FString::Join(SplitPath, TEXT(""))
689 Записывает в OperationName значение NameTransformer(OperationName)
690 Записывает в OperationName значение ProviderSettings.MakeValidMemberName(OperationName, InVerb)
692 Вызывает check(!OperationName.IsEmpty())
694 Объявляет — FWebAPITypeNameVariant OperationTypeName;
695 Если (InOperationTypeName.IsValid())
697   Записывает в OperationName значение InOperationTypeName.ToString(true)
698   Записывает в OperationTypeName значение InOperationTypeName
700 Иначе
702   Записывает в OperationTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Operation, NameTransformer(*OperationName), *OperationName, TEXT("U"))
707   Вызывает OperationTypeName.TypeInfo->SetName(OperationName)
709   Ветка препроцессора — #if WITH_WEBAPI_DEBUG
710     Обновляет OperationTypeName.TypeInfo->DebugString операцией += с TEXT(">ConvertOperation")
715 Объявляет — const FString FirstTag = ProviderSettings.ToPascalCase(InSrcOperation->Tags.Get({TEXT("Default")})[0]);
716 Объявляет — const TObjectPtr<UWebAPIService>* Service = OutputSchema->Services.Find(FirstTag);
717 Вызывает checkf(Service, TEXT("An operation must belong to a service!"))
719 Объявляет — const TObjectPtr<UWebAPIOperation> DstOperation = (*Service)->Operations.Add_GetRef(NewObject<UWebAPIOperation>(*Service));
720 Записывает в DstOperation->Service значение *Service
721 Записывает в DstOperation->Verb значение InVerb
722 Записывает в DstOperation->Path значение InPath
724 Записывает в DstOperation->Name значение OperationTypeName
726 Записывает в DstOperation->Description значение InSrcOperation->Description.Get( InSrcOperation->OperationId.Get(InSrcOperation->Summary.Get( InSrcOperation->OperationId.Get(TEXT("")))))
729 Записывает в DstOperation->bIsDeprecated значение InSrcOperation->bDeprecated.Get(false)
731 Вызывает ConvertRequest(DstOperation->Name, InSrcOperation, DstOperation->Request)
733 Если (ensure(!InSrcOperation->Responses.IsEmpty()))
735   Перебор — for (const TPair<FString, Json::TJsonReference<OpenAPI::V3::FResponseObject>>& SrcResponse : InSrcOperation->Responses)
738     Объявляет — const uint32 Code = FCString::Atoi(*SrcResponse.Key);
739     Объявляет — const TObjectPtr<UWebAPIOperationResponse> DstResponse = DstOperation->Responses.Add_GetRef(NewObject<UWebAPIOperationResponse>(DstOperation));
740     Вызывает ConvertResponse(DstOperation->Name, Code, ResolveReference(SrcResponse.Value), DstResponse)
743     Если (DstResponse->Properties.IsEmpty() && !DstOperation->ResponseContentTypes.IsEmpty() && DstResponse->Code == 200)
745       Объявляет — const FString PropertyName = ProviderSettings.GetDefaultPropertyName();
746       Объявляет — const TObjectPtr<UWebAPIProperty>& DstProperty = DstResponse->Properties.Add_GetRef(NewObject<UWebAPIProperty>(DstResponse));
747       Записывает в DstProperty->bIsMixin значение true
748       Вызывает ConvertProperty(DstResponse->Name, PropertyName, GetTypeForContentType(DstOperation->ResponseContentTypes[0]), DstProperty)
752       Записывает в DstProperty->Name значение PropertyName
753       Записывает в DstResponse->Storage значение EWebAPIResponseStorage::Body
758 Вызывает check(DstOperation->Name.HasTypeInfo())
760 Объявляет — const FName OperationObjectName = ProviderSettings.MakeOperationObjectName(*Service, OperationName);
761 Вызывает DstOperation->Rename(*OperationObjectName.ToString(), DstOperation->GetOuter())
763 Возвращает DstOperation
```

<a id="sym-358862"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperation::__anonf7f096090102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 681 · function

```
UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperation::__anonf7f096090102(FString& Str)
```

Лямбда AST · строки 681–683

```
680 Захват лямбды — [&]
682 Записывает в Str значение NameTransformer(Str)
```

<a id="sym-358863"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 766 · function

```
TObjectPtr<UWebAPIService> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService(const FWebAPINameVariant & InName) const
```

AST · строки 766–770

```
768 Объявляет — const FString TagName = NameTransformer(InName);
769 Возвращает OutputSchema->GetOrMakeService(TagName)
```

<a id="sym-358864"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 772 · function

```
TObjectPtr<UWebAPIService> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService(const TSharedPtr<OpenAPI::V3::FTagObject> & InTag) const
```

AST · строки 772–777

```
774 Объявляет — const TObjectPtr<UWebAPIService> Service = ConvertService(InTag->Name);
775 Записывает в Service->Description значение InTag->Description.Get(TEXT(""))
776 Возвращает Service
```

<a id="sym-358865"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModels

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 779 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModels(const TMap<FString,Json::TJsonReference<OpenAPI::V3::FSchemaObject>> & InSchemas,UWebAPISchema * OutSchema)
```

AST · строки 779–826

```
781 Объявляет — bool bAllConverted = true;
782 Перебор — for (const TTuple<FString, Json::TJsonReference<OpenAPI::V3::FSchemaObject>>& Item : InSchemas)
784   Объявляет — const FString& Name = Item.Key;
785   Объявляет — const TSharedPtr<V3::FSchemaObject> Schema = ResolveReference(Item.Value);
787   Если (!Schema.IsValid())
789     Записывает в bAllConverted значение false
790     Объявляет — FFormatNamedArguments Args;
791     Вызывает Args.Add(TEXT("ModelName"), FText::FromString(Name))
792     Вызывает MessageLog->LogWarning( FText::Format(LOCTEXT("SchemaInvalid", "The schema for model \"{ModelName}\" was invalid/null."), Args), FWebAPIOpenAPIProvider::LogName)
795     Переходит к следующей итерации — continue;
798   Объявляет — FWebAPITypeNameVariant ModelName = OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(Name), Name, TEXT("F"));
804   Объявляет — const TObjectPtr<UWebAPIModel>& Model = OutSchema->AddModel<UWebAPIModel>(ModelName.TypeInfo.Get());
805   Вызывает ConvertModel(Schema, {}, Model)
809 Перебор — for (const TObjectPtr<UWebAPIModelBase>& ModelBase : OutputSchema->Models)
811   Если (const TObjectPtr<UWebAPIModel>& Model = Cast<UWebAPIModel>(ModelBase))
813     Вызывает Model->BindToTypeInfo()
815   Иначе
815     Если (const TObjectPtr<UWebAPIEnum>& Enum = Cast<UWebAPIEnum>(ModelBase))
817       Вызывает Enum->BindToTypeInfo()
819     Иначе
819       Если (const TObjectPtr<UWebAPIParameter>& ParameterModel = Cast<UWebAPIParameter>(ModelBase))
821         Вызывает ParameterModel->BindToTypeInfo()
825 Возвращает bAllConverted
```

<a id="sym-358866"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 828 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters(const TArray<Json::TJsonReference<OpenAPI::V3::FParameterObject>> & InParameters,UWebAPISchema * OutSchema)
```

AST · строки 828–843

```
830 Объявляет — bool bAllConverted = true;
831 Перебор — for (const Json::TJsonReference<OpenAPI::V3::FParameterObject>& Item : InParameters)
833   Обновляет bAllConverted операцией &= с ConvertParameter(ResolveReference(Item)) != nullptr
837 Перебор — for (const TObjectPtr<UWebAPIModelBase>& Model : OutputSchema->Models)
839   Вызывает Model->BindToTypeInfo()
842 Возвращает bAllConverted
```

<a id="sym-358867"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 845 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters(const TMap<FString,TSharedPtr<OpenAPI::V3::FParameterObject>> & InParameters,UWebAPISchema * OutSchema)
```

AST · строки 845–863

```
847 Объявляет — bool bAllConverted = true;
848 Перебор — for (const TTuple<FString, TSharedPtr<OpenAPI::V3::FParameterObject>>& Item : InParameters)
850   Объявляет — const FWebAPITypeNameVariant& Name = Item.Key;
851   Объявляет — const TSharedPtr<OpenAPI::V3::FParameterObject>& SrcParameter = Item.Value;
853   Обновляет bAllConverted операцией &= с ConvertParameter(SrcParameter) != nullptr
857 Перебор — for (const TObjectPtr<UWebAPIModelBase>& Model : OutputSchema->Models)
859   Вызывает Model->BindToTypeInfo()
862 Возвращает bAllConverted
```

<a id="sym-358868"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertSecurity

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 865 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertSecurity(const UE::WebAPI::OpenAPI::V3::FOpenAPIObject & InOpenAPI,UWebAPISchema * OutSchema)
```

AST · строки 865–912

```
867 Если (!InOpenAPI.Components->SecuritySchemes.IsEmpty())
869   Перебор — for (const TPair<FString, Json::TJsonReference<OpenAPI::V3::FSecuritySchemeObject>>& Item : InOpenAPI.Components->SecuritySchemes)
871     Объявляет — const FString& Name = Item.Key;
872     Объявляет — const TSharedPtr<OpenAPI::V3::FSecuritySchemeObject>& SecurityScheme = ResolveReference(Item.Value);
873     Если (SecurityScheme->Type == TEXT("http") && SecurityScheme->Scheme == TEXT("basic"))
877     Иначе
877       Если (SecurityScheme->Type == TEXT("http") && SecurityScheme->Scheme == TEXT("bearer"))
883       Иначе
883         Если (SecurityScheme->Type == TEXT("oauth2"))
886           Объявляет — FString FlowName = SecurityScheme->Flows.IsValid() ? TEXT("") : TEXT("");
887           Объявляет — V3::FOAuthFlowsObject Flow = (SecurityScheme->Flows.Get())[0];
889           Если (FlowName == TEXT("clientCredentials"))
893           Иначе
893             Если (FlowName == TEXT("authorizationCode"))
897             Иначе
908   Возвращает true
911 Возвращает false
```

<a id="sym-358869"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertTags

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 914 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertTags(const TArray<TSharedPtr<OpenAPI::V3::FTagObject>> & InTags,UWebAPISchema * OutSchema) const
```

AST · строки 914–922

```
916 Перебор — for (const TSharedPtr<OpenAPI::V3::FTagObject>& Tag : InTags)
918   Вызывает ConvertService(Tag)
921 Возвращает OutSchema->Services.Num() > 0
```

<a id="sym-358870"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertPaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.cpp, строка 924 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertPaths(const TMap<FString,TSharedPtr<OpenAPI::V3::FPathItemObject>> & InPaths,UWebAPISchema * OutSchema)
```

AST · строки 924–1035

```
926 Перебор — for (const TTuple<FString, TSharedPtr<OpenAPI::V3::FPathItemObject>>& Item : InPaths)
928   Объявляет — const FString& Url = Item.Key;
929   Объявляет — const TSharedPtr<OpenAPI::V3::FPathItemObject>& Path = Item.Value;
931   Вызывает ConvertParameters(Path->Parameters, OutputSchema.Get())
933   Объявляет — TMap<FString, TSharedPtr<OpenAPI::V3::FOperationObject>> SrcVerbs;
934   Если (Path->Get.IsValid())
936     Вызывает SrcVerbs.Add(TEXT("Get"), Path->Get)
938   Если (Path->Put.IsValid())
940     Вызывает SrcVerbs.Add(TEXT("Put"), Path->Put)
942   Если (Path->Post.IsValid())
944     Вызывает SrcVerbs.Add(TEXT("Post"), Path->Post)
946   Если (Path->Delete.IsValid())
948     Вызывает SrcVerbs.Add(TEXT("Delete"), Path->Delete)
950   Если (Path->Options.IsValid())
952     Вызывает SrcVerbs.Add(TEXT("Options"), Path->Options)
954   Если (Path->Head.IsValid())
956     Вызывает SrcVerbs.Add(TEXT("Head"), Path->Head)
958   Если (Path->Patch.IsValid())
960     Вызывает SrcVerbs.Add(TEXT("Patch"), Path->Patch)
964   Перебор — for (const TPair<FString, TSharedPtr<OpenAPI::V3::FOperationObject>>& VerbOperationPair : SrcVerbs)
966     Объявляет — FString Verb = VerbOperationPair.Key;
967     Если (VerbOperationPair.Value == nullptr || !VerbOperationPair.Value.IsValid())
969       Переходит к следующей итерации — continue;
972     Объявляет — TSharedPtr<OpenAPI::V3::FOperationObject> SrcOperation = VerbOperationPair.Value;
974     Объявляет — TArray<FString> Tags;
975     Если (SrcOperation.IsValid() && SrcOperation->Tags.IsSet())
977       Записывает в Tags значение SrcOperation->Tags.GetValue()
979     Иначе
981       Записывает в Tags значение { TEXT("Default") }
984     Перебор — for (FString& Tag : Tags)
987       Объявляет — TObjectPtr<UWebAPIService> Service = ConvertService(Tag);
988       Записывает в Tag значение NameTransformer(Tag)
990       Объявляет — FString OperationName = SrcOperation->OperationId.Get(Verb + Tag);
991       Записывает в OperationName значение NameTransformer(OperationName)
992       Записывает в OperationName значение ProviderSettings.MakeValidMemberName(OperationName, Verb)
994       Объявляет — FString OperationNamePrefix = TEXT("");
995       Объявляет — int32 OperationNameSuffix = 0;
998       Цикл с условием — while(OutSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Operation, OperationNamePrefix + OperationName + (OperationNameSuffix > 0 ? FString::FormatAsNumber(OperationNameSuffix) : TEXT(""))) != nullptr)
1001         Если (!OperationName.StartsWith(Verb))
1003           Записывает в OperationNamePrefix значение Verb
1005         Обновляет OperationNameSuffix операцией += с 1
1008       Записывает в OperationName значение OperationNamePrefix + OperationName + (OperationNameSuffix > 0 ? FString::FormatAsNumber(OperationNameSuffix) : TEXT(""))
1010       Объявляет — TObjectPtr<UWebAPITypeInfo> OperationTypeInfo = OutSchema->TypeRegistry-> GetOrMakeGeneratedType( EWebAPISchemaType::Operation, OperationName, OperationName, TEXT("U"));
1017       Объявляет — const TObjectPtr<UWebAPIOperation> Operation = ConvertOperation(Url, Verb, SrcOperation, OperationTypeInfo);
1018       Записывает в Operation->Service значение Service
1019       Записывает в Operation->Verb значение Verb
1020       Записывает в Operation->Path значение Url
1022       Объявляет — FStringFormatNamedArguments FormatArgs;
1023       Вызывает FormatArgs.Add(TEXT("ClassName"), UWebAPIOperation::StaticClass()->GetName())
1024       Вызывает FormatArgs.Add(TEXT("ServiceName"), Service->Name.ToString(true))
1025       Вызывает FormatArgs.Add(TEXT("OperationName"), OperationName)
1027       Объявляет — const FName OperationObjectName = ProviderSettings.MakeOperationObjectName(Service, OperationName);
1028       Вызывает Operation->Rename(*OperationObjectName.ToString(), Operation->GetOuter())
1030       Вызывает Operation->BindToTypeInfo()
1034 Возвращает true
```

<a id="sym-358871"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::FWebAPIOpenAPISchemaConverter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 28 · prototype

```
UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::FWebAPIOpenAPISchemaConverter(const TSharedPtr<const UE::WebAPI::OpenAPI::V3::FOpenAPIObject> & InOpenAPI,UWebAPISchema * InWebAPISchema,const TSharedRef<FWebAPIMessageLog> & InMessageLog,const FWebAPIProviderSettings & InProviderSettings)
```

[Разбор связанной реализации](symbols-0359.md#sym-358849)

<a id="sym-358872"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::Convert

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 34 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::Convert()
```

[Разбор связанной реализации](symbols-0359.md#sym-358850)

<a id="sym-358873"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::NameTransformer

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 37 · prototype

```
FString UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::NameTransformer(const FWebAPINameVariant & InString) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358851)

<a id="sym-358874"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveMappedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 39 · prototype

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveMappedType(const FString & InType)
```

[Разбор связанной реализации](symbols-0359.md#sym-358852)

<a id="sym-358875"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 41 · prototype

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType(FString InType,FString InFormat,FString InDefinitionName,const TSharedPtr<OpenAPI::V3::FSchemaObject> & InSchema=nullptr)
```

[Разбор связанной реализации](symbols-0359.md#sym-358853)

<a id="sym-358876"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 44 · prototype

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType(const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName={},FString InJsonType={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358912)

<a id="sym-358877"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetTypeForContentType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 46 · prototype

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetTypeForContentType(const FString & InContentType)
```

[Разбор связанной реализации](symbols-0359.md#sym-358854)

<a id="sym-358878"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetDefaultJsonTypeForStorage

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 49 · prototype

```
FString UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetDefaultJsonTypeForStorage(const StorageType & InStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-358879"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 52 · prototype

```
TSharedPtr<ObjectType> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-358880"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 56 · prototype

```
TSharedPtr<ObjectType> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const UE::Json::TJsonReference<ObjectType> & InJsonReference,FString & OutDefinitionName,bool bInCheck=true)
```

Комментарий исходника

```
Only resolves if necessary.
```

<a id="sym-358881"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 60 · prototype

```
TSharedPtr<ObjectType> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const UE::Json::TJsonReference<ObjectType> & InJsonReference,bool bInCheck=true)
```

[Разбор связанной реализации](symbols-0359.md#sym-358919)

Комментарий исходника

```
Only resolves if necessary.
```

<a id="sym-358882"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolvePropertyName

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 62 · prototype

```
FWebAPINameVariant UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolvePropertyName(const TObjectPtr<UWebAPIProperty> & InProperty,const FWebAPITypeNameVariant & InPotentialName,const TOptional<bool> & bInIsArray={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358855)

<a id="sym-358883"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 65 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::IsArray(const TSharedPtr<SchemaType> & InSchema)
```

Реализация для этой записи пока не установлена.

<a id="sym-358884"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModelBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 68 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModelBase(const TSharedPtr<SchemaType> & InSchema,ModelType * OutModel)
```

[Разбор связанной реализации](symbols-0359.md#sym-358922)

<a id="sym-358885"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 71 · prototype

```
TObjectPtr<UWebAPIEnum> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertEnum(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InEnumTypeName={}) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358923)

<a id="sym-358886"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 75 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName,UWebAPIProperty * OutProperty)
```

[Разбор связанной реализации](symbols-0359.md#sym-358925)

Комментарий исходника

```
Modifies an existing Property using the supplied source object.
```

<a id="sym-358887"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 78 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const FWebAPITypeNameVariant & InPropertyTypeName,UWebAPIProperty * OutProperty)
```

[Разбор связанной реализации](symbols-0359.md#sym-358856)

Комментарий исходника

```
Modifies an existing Property using the supplied TypeInfo.
```

<a id="sym-358888"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 82 · prototype

```
TObjectPtr<UWebAPIProperty> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty(const TSharedPtr<SchemaType> & InSrcSchema,const TObjectPtr<UWebAPIModel> & InModel,const FWebAPINameVariant & InPropertyName={},const FString & InDefinitionName={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358926)

Комментарий исходника

```
Creates a new Property from the supplied source object.
```

<a id="sym-358889"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 86 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

[Разбор связанной реализации](symbols-0359.md#sym-358927)

Комментарий исходника

```
Modifies an existing Model using the supplied source object.
```

<a id="sym-358890"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 90 · prototype

```
TObjectPtr<UWebAPIModel> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358929)

Комментарий исходника

```
Creates a new Model from the supplied source object.
```

<a id="sym-358891"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperationParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 92 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperationParameter(const FWebAPINameVariant & InParameterName,const TSharedPtr<OpenAPI::V3::FParameterObject> & InParameter,const FString & InDefinitionName,UWebAPIOperationParameter * OutParameter)
```

[Разбор связанной реализации](symbols-0359.md#sym-358857)

<a id="sym-358892"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 94 · prototype

```
TObjectPtr<UWebAPIParameter> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameter(const TSharedPtr<OpenAPI::V3::FParameterObject> & InSrcParameter)
```

[Разбор связанной реализации](symbols-0359.md#sym-358858)

<a id="sym-358893"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 96 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertRequest(const FWebAPITypeNameVariant & InOperationName,const TSharedPtr<OpenAPI::V3::FOperationObject> & InOperation,UWebAPIOperationRequest * OutRequest)
```

[Разбор связанной реализации](symbols-0359.md#sym-358859)

<a id="sym-358894"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 98 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertResponse(const FWebAPITypeNameVariant & InOperationName,uint32 InResponseCode,const TSharedPtr<OpenAPI::V3::FResponseObject> & InResponse,UWebAPIOperationResponse * OutResponse)
```

[Разбор связанной реализации](symbols-0359.md#sym-358860)

<a id="sym-358895"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 100 · prototype

```
TObjectPtr<UWebAPIOperation> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertOperation(const FString & InPath,const FString & InVerb,const TSharedPtr<OpenAPI::V3::FOperationObject> & InSrcOperation,const FWebAPITypeNameVariant & InOperationTypeName={})
```

[Разбор связанной реализации](symbols-0359.md#sym-358861)

<a id="sym-358896"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 102 · prototype

```
TObjectPtr<UWebAPIService> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService(const FWebAPINameVariant & InName) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358863)

<a id="sym-358897"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 103 · prototype

```
TObjectPtr<UWebAPIService> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertService(const TSharedPtr<OpenAPI::V3::FTagObject> & InTag) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358864)

<a id="sym-358898"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModels

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 105 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModels(const TMap<FString,Json::TJsonReference<OpenAPI::V3::FSchemaObject>> & InSchemas,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358865)

<a id="sym-358899"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 107 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters(const TArray<Json::TJsonReference<OpenAPI::V3::FParameterObject>> & InParameters,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358866)

<a id="sym-358900"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 109 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertParameters(const TMap<FString,TSharedPtr<OpenAPI::V3::FParameterObject>> & InParameters,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358867)

<a id="sym-358901"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertSecurity

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 111 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertSecurity(const UE::WebAPI::OpenAPI::V3::FOpenAPIObject & InOpenAPI,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358868)

<a id="sym-358902"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertTags

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 113 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertTags(const TArray<TSharedPtr<OpenAPI::V3::FTagObject>> & InTags,UWebAPISchema * OutSchema) const
```

[Разбор связанной реализации](symbols-0359.md#sym-358869)

<a id="sym-358903"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertPaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 115 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertPaths(const TMap<FString,TSharedPtr<OpenAPI::V3::FPathItemObject>> & InPaths,UWebAPISchema * OutSchema)
```

[Разбор связанной реализации](symbols-0359.md#sym-358870)

<a id="sym-358904"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 125 · prototype

```
TSharedPtr<OpenAPI::V3::FSchemaObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358913)

<a id="sym-358905"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 128 · prototype

```
TSharedPtr<OpenAPI::V3::FParameterObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358914)

<a id="sym-358906"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 131 · prototype

```
TSharedPtr<OpenAPI::V3::FResponseObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358915)

<a id="sym-358907"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 134 · prototype

```
TSharedPtr<OpenAPI::V3::FSecuritySchemeObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358916)

<a id="sym-358908"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 137 · prototype

```
TSharedPtr<OpenAPI::V3::FRequestBodyObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

[Разбор связанной реализации](symbols-0359.md#sym-358917)

<a id="sym-358909"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.h, строка 141 · prototype

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel(const TSharedPtr<OpenAPI::V3::FParameterObject> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

[Разбор связанной реализации](symbols-0359.md#sym-358928)

Комментарий исходника

```
Modifies an existing Model using the supplied source object.
```

<a id="sym-358910"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetDefaultJsonTypeForStorage

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 15 · function

```
FString UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetDefaultJsonTypeForStorage(const EWebAPIParameterStorage & InStorage)
```

Границы Ctags · строки 15–26

```
17 Объявляет — static TMap<EWebAPIParameterStorage, FString> StorageToJsonType = { { EWebAPIParameterStorage::Body, TEXT("object") }, { EWebAPIParameterStorage::Cookie, TEXT("string") }, { EWebAPIParameterStorage::Header, TEXT("string") }, { EWebAPIParameterStorage::Path, TEXT("string") }, { EWebAPIParameterStorage::Query, TEXT("string") }, };
25 Возвращает StorageToJsonType[InStorage]
```

<a id="sym-358911"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetDefaultJsonTypeForStorage

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 29 · function

```
FString UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::GetDefaultJsonTypeForStorage(const EWebAPIResponseStorage & InStorage)
```

Границы Ctags · строки 29–37

```
31 Объявляет — static TMap<EWebAPIResponseStorage, FString> StorageToJsonType = { { EWebAPIResponseStorage::Body, TEXT("object") }, { EWebAPIResponseStorage::Header, TEXT("string") }, };
36 Возвращает StorageToJsonType[InStorage]
```

<a id="sym-358912"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 40 · function

```
TObjectPtr<UWebAPITypeInfo> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveType(const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName,FString InJsonType)
```

AST · строки 40–123

```
42 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V3::FSchemaObjectBase>::Value, "Type is not derived from OpenAPI::V3::FSchemaObjectBase.");
44 Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
46 Объявляет — FString DefinitionName = InDefinitionName;
47 Объявляет — TObjectPtr<UWebAPITypeInfo> Result = nullptr;
49 Объявляет — TSharedPtr<UE::WebAPI::OpenAPI::V3::FSchemaObject> ItemSchema = nullptr;
50 Если (InSchema.IsValid() && InSchema->Items.IsSet())
52   Записывает в ItemSchema значение ResolveReference(InSchema->Items.GetValue(), DefinitionName)
53   Если (!InSchema->Items->GetPath().IsEmpty())
55     Записывает в DefinitionName значение InSchema->Items->GetLastPathSegment()
57   Возвращает ResolveType(ItemSchema, DefinitionName)
60 Если (InSchema.IsValid())
62   Записывает в Result значение ResolveType(InSchema->Type.Get(InJsonType.IsEmpty() ? TEXT("object") : InJsonType), InSchema->Format.Get(TEXT("")), DefinitionName)
64 Иначе
66   Записывает в Result значение ResolveType(InJsonType, TEXT(""), DefinitionName)
67   Если (!Result)
69     Записывает в Result значение StaticTypeRegistry->Object
73 Если (InSchema.IsValid() && InSchema->Enum.IsSet() && !InSchema->Enum.GetValue().IsEmpty())
75   Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, NameTransformer(DefinitionName)))
77     Записывает в Result значение *FoundGeneratedType
79   Иначе
81     Записывает в Result значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(DefinitionName), DefinitionName, StaticTypeRegistry->Enum)
88 Иначе
88   Если (!Result->IsEnum() && (Result == StaticTypeRegistry->Object || Result->ToString(true).IsEmpty()))
90     Если (!DefinitionName.IsEmpty())
92       Если (const TObjectPtr<UWebAPITypeInfo>* FoundBuiltinType = StaticTypeRegistry->FindBuiltinType(DefinitionName))
94         Записывает в Result значение *FoundBuiltinType
96       Иначе
96         Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedModelType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Model, DefinitionName))
98           Записывает в Result значение *FoundGeneratedModelType
100         Иначе
100           Если (const TObjectPtr<UWebAPITypeInfo>* FoundGeneratedParameterType = OutputSchema->TypeRegistry->FindGeneratedType(EWebAPISchemaType::Parameter, DefinitionName))
102             Записывает в Result значение *FoundGeneratedParameterType
104           Иначе
106             Объявляет — FFormatNamedArguments Args;
107             Вызывает Args.Add(TEXT("DefinitionName"), FText::FromString(DefinitionName))
108             Вызывает MessageLog->LogInfo(FText::Format(LOCTEXT("CannotResolveType", "ResolveType (object) failed to find a matching type for definition \"{DefinitionName}\", creating a new one."), Args), FWebAPIOpenAPIProvider::LogName)
110             Записывает в Result значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(DefinitionName), {}, TEXT("F"))
115             Записывает в Result->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
120 Вызывает check(Result)
122 Возвращает Result
```

<a id="sym-358913"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 126 · function

```
TSharedPtr<OpenAPI::V3::FSchemaObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Границы Ctags · строки 126–143

```
128 Если (!InputSchema->Components.IsValid())
130   Возвращает nullptr
133 Если (const Json::TJsonReference<OpenAPI::V3::FSchemaObject>* FoundDefinition = InputSchema->Components->Schemas.Find(InDefinitionName))
135   Если (!FoundDefinition->IsSet())
137     Возвращает ResolveReference<OpenAPI::V3::FSchemaObject>(FoundDefinition->GetLastPathSegment())
139   Возвращает FoundDefinition->GetShared()
142 Возвращает nullptr
```

<a id="sym-358914"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 146 · function

```
TSharedPtr<OpenAPI::V3::FParameterObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Границы Ctags · строки 146–163

```
148 Если (!InputSchema->Components.IsValid())
150   Возвращает nullptr
153 Если (const Json::TJsonReference<OpenAPI::V3::FParameterObject>* FoundDefinition = InputSchema->Components->Parameters.Find(InDefinitionName))
155   Если (!FoundDefinition->IsSet())
157     Возвращает ResolveReference<OpenAPI::V3::FParameterObject>(FoundDefinition->GetLastPathSegment())
159   Возвращает FoundDefinition->GetShared()
162 Возвращает nullptr
```

<a id="sym-358915"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 166 · function

```
TSharedPtr<OpenAPI::V3::FResponseObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Границы Ctags · строки 166–183

```
168 Если (!InputSchema->Components.IsValid())
170   Возвращает nullptr
173 Если (const Json::TJsonReference<OpenAPI::V3::FResponseObject>* FoundDefinition = InputSchema->Components->Responses.Find(InDefinitionName))
175   Если (!FoundDefinition->IsSet())
177     Возвращает ResolveReference<OpenAPI::V3::FResponseObject>(FoundDefinition->GetLastPathSegment())
179   Возвращает FoundDefinition->GetShared()
182 Возвращает nullptr
```

<a id="sym-358916"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 186 · function

```
TSharedPtr<OpenAPI::V3::FSecuritySchemeObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Границы Ctags · строки 186–203

```
188 Если (!InputSchema->Components.IsValid())
190   Возвращает nullptr
193 Если (const Json::TJsonReference<OpenAPI::V3::FSecuritySchemeObject>* FoundDefinition = InputSchema->Components->SecuritySchemes.Find(InDefinitionName))
195   Если (!FoundDefinition->IsSet())
197     Возвращает ResolveReference<OpenAPI::V3::FSecuritySchemeObject>(FoundDefinition->GetLastPathSegment())
199   Возвращает FoundDefinition->GetShared()
202 Возвращает nullptr
```

<a id="sym-358917"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 206 · function

```
TSharedPtr<OpenAPI::V3::FRequestBodyObject> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const FString & InDefinitionName)
```

Границы Ctags · строки 206–218

```
208 Если (const Json::TJsonReference<OpenAPI::V3::FRequestBodyObject>* FoundDefinition = InputSchema->Components->RequestBodies.Find(InDefinitionName))
210   Если (!FoundDefinition->IsSet())
212     Возвращает ResolveReference<OpenAPI::V3::FRequestBodyObject>(FoundDefinition->GetLastPathSegment())
214   Возвращает FoundDefinition->GetShared()
217 Возвращает nullptr
```

<a id="sym-358918"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 221 · function

```
TSharedPtr<ObjectType> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const Json::TJsonReference<ObjectType> & InJsonReference,FString & OutDefinitionName,bool bInCheck)
```

AST · строки 221–248

```
223 Если (InJsonReference.IsSet())
225   Возвращает InJsonReference.GetShared()
228 Если (!InJsonReference.IsValid())
230   Возвращает nullptr
233 Объявляет — FString DefinitionName = InJsonReference.GetLastPathSegment();
234 Если (TSharedPtr<ObjectType> FoundDefinition = ResolveReference<ObjectType>(DefinitionName))
236   Записывает в OutDefinitionName значение DefinitionName
237   Возвращает FoundDefinition
240 Если (bInCheck)
242   Объявляет — FFormatNamedArguments Args;
243   Вызывает Args.Add(TEXT("ReferencePath"), FText::FromString(InJsonReference.GetPath()))
244   Вызывает MessageLog->LogWarning(FText::Format(LOCTEXT("CannotResolveJsonReference", "Couldn't resolve JsonReference \"{ReferencePath}\""), Args), FWebAPIOpenAPIProvider::LogName)
247 Возвращает nullptr
```

<a id="sym-358919"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 251 · function

```
TSharedPtr<ObjectType> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ResolveReference(const UE::Json::TJsonReference<ObjectType> & InJsonReference,bool bInCheck)
```

AST · строки 251–255

```
253 Объявляет — FString DefinitionName;
254 Возвращает ResolveReference(InJsonReference, DefinitionName, bInCheck)
```

<a id="sym-358920"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 258 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::IsArray(const TSharedPtr<UE::WebAPI::OpenAPI::V3::FSchemaObject> & InSchema)
```

AST · строки 258–261

```
260 Возвращает InSchema->Type.Get(TEXT("")) == TEXT("array")
```

<a id="sym-358921"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 264 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::IsArray(const TSharedPtr<UE::WebAPI::OpenAPI::V3::FParameterObject> & InSchema)
```

AST · строки 264–270

```
266 Объявляет — FString FoundDefinitionName;
267 Возвращает InSchema->Schema.IsSet() ? IsArray(ResolveReference(InSchema->Schema.GetValue(), FoundDefinitionName)) : false
```

<a id="sym-358922"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModelBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 273 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModelBase(const TSharedPtr<SchemaType> & InSchema,ModelType * OutModel)
```

AST · строки 273–279

```
276 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V3::FSchemaObjectBase>::Value, "Type is not derived from OpenAPI::V3::FSchemaObjectBase.");
278 Возвращает true
```

<a id="sym-358923"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 282 · function

```
TObjectPtr<UWebAPIEnum> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertEnum(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InEnumTypeName) const
```

AST · строки 282–324

```
284 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V3::FSchemaObjectBase>::Value, "Type is not derived from OpenAPI::V3::FSchemaObjectBase.");
286 Объявляет — FWebAPITypeNameVariant EnumTypeName;
287 Если (InEnumTypeName.IsValid())
289   Записывает в EnumTypeName значение InEnumTypeName
291 Иначе
293   Объявляет — const FString EnumName = InSrcSchema->Name;
294   Вызывает check(!EnumName.IsEmpty())
296   Объявляет — const TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
297   Записывает в EnumTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(EnumName), EnumName, StaticTypeRegistry->Enum)
304 Объявляет — const TObjectPtr<UWebAPIEnum>& DstEnum = OutputSchema->AddEnum(EnumTypeName.TypeInfo.Get());
305 Записывает в DstEnum->Name значение EnumTypeName
306 Записывает в DstEnum->Description значение InSrcSchema->Description.Get(TEXT(""))
308 Объявляет — UWebAPIModelBase* ModelBase = Cast<UWebAPIModelBase>(DstEnum);
309 Если (!ConvertModelBase(InSrcSchema, ModelBase))
311   Возвращает nullptr
314 Перебор — for (const FString& SrcEnumValue : InSrcSchema->Enum.GetValue())
316   Объявляет — const TObjectPtr<UWebAPIEnumValue> DstEnumValue = DstEnum->AddValue();
317   Записывает в DstEnumValue->Name.NameInfo.Name значение NameTransformer(SrcEnumValue)
318   Записывает в DstEnumValue->Name.NameInfo.JsonName значение SrcEnumValue
321 Вызывает DstEnum->BindToTypeInfo()
323 Возвращает DstEnum
```

<a id="sym-358924"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 327 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const TSharedPtr<OpenAPI::V3::FParameterObject> & InParameter,const FString & InDefinitionName,UWebAPIProperty * OutProperty)
```

Границы Ctags · строки 327–387

```
334 Объявляет — const FString DefinitionName = !InDefinitionName.IsEmpty() ? InDefinitionName : ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName);
338 Объявляет — UWebAPIModelBase* ModelBase = OutProperty;
339 Если (!ConvertModelBase(InParameter, ModelBase))
341   Возвращает false
344 Записывает в OutProperty->bIsArray значение IsArray(InParameter)
346 Записывает в OutProperty->Name значение FWebAPINameInfo(NameTransformer(InPropertyName.ToString()), InPropertyName.GetJsonName(), OutProperty->Type)
347 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, InModelName, {})
348 Записывает в OutProperty->bIsRequired значение InParameter->bRequired.Get(false)
349 Вызывает OutProperty->BindToTypeInfo()
351 Если (InParameter->Schema.IsSet())
353   Объявляет — const TSharedPtr<V3::FSchemaObject> Schema = ResolveReference(InParameter->Schema.GetValue());
354   Записывает в OutProperty->Type значение ResolveType(Schema)
357   Если (InParameter->Schema.GetValue()->Enum.IsSet() && !InParameter->Schema.GetValue()->Enum->IsEmpty())
359     Объявляет — const FWebAPITypeNameVariant EnumTypeName = OutProperty->Type;
360     Вызывает EnumTypeName.TypeInfo->SetNested(InModelName)
361     Объявляет — FString EnumName = OutProperty->Name.ToString(true);
364     Если (EnumName != InModelName)
366       Записывает в EnumName значение ProviderSettings.MakeNestedPropertyTypeName(InModelName, OutProperty->Name.ToString(true))
368     Вызывает EnumTypeName.TypeInfo->SetName(EnumName)
370     Объявляет — const UWebAPIEnum* Enum = ConvertEnum(Schema, EnumTypeName);
372     Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitEnumForPropertyOfModel", "Implicit enum created for property \"{PropertyName}\" of model \"{ModelName}\"."), TEXT("PropertyName"), FText::FromString(*InPropertyName.ToString(true)), TEXT("ModelName"), FText::FromString(*InModelName.ToString(true)));
376     Вызывает MessageLog->LogInfo(LogMessage, FWebAPIOpenAPIProvider::LogName)
378     Обновляет Enum->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
379     Записывает в Enum->Name.TypeInfo->JsonName значение InPropertyName.GetJsonName()
381     Записывает в OutProperty->Type значение Enum->Name
382     Вызывает OutProperty->Type.TypeInfo->SetModel(Enum)
386 Возвращает true
```

<a id="sym-358925"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 390 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty(const FWebAPITypeNameVariant & InModelName,const FWebAPINameVariant & InPropertyName,const TSharedPtr<SchemaType> & InSchema,const FString & InDefinitionName,UWebAPIProperty * OutProperty)
```

AST · строки 390–485

```
396 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V3::FSchemaObjectBase>::Value, "Type is not derived from OpenAPI::V3::FSchemaObjectBase.");
398 Объявляет — FString DefinitionName = !InDefinitionName.IsEmpty() ? InDefinitionName : ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName);
402 Объявляет — TSharedPtr<UE::WebAPI::OpenAPI::V3::FSchemaObject> ItemSchema = InSchema;
403 Если (InSchema->Items.IsSet())
405   Если (!InSchema->Items->GetPath().IsEmpty())
407     Записывает в ItemSchema значение ResolveReference(InSchema->Items.GetValue(), DefinitionName)
408     Записывает в DefinitionName значение InSchema->Items->GetLastPathSegment()
411 Иначе
413   Записывает в ItemSchema значение InSchema
416 Записывает в OutProperty->Type значение ResolveType<SchemaType>(ItemSchema, DefinitionName)
417 Вызывает check(OutProperty->Type.IsValid())
419 Объявляет — UWebAPIModelBase* ModelBase = OutProperty;
420 Если (!ConvertModelBase(ItemSchema, ModelBase))
422   Возвращает false
425 Записывает в OutProperty->bIsArray значение IsArray(InSchema)
427 Записывает в OutProperty->Name значение FWebAPINameInfo(NameTransformer(InPropertyName.ToString()), InPropertyName.GetJsonName(), OutProperty->Type)
428 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, OutProperty->Type.ToString(true), {})
429 Записывает в OutProperty->bIsRequired значение InSchema->bRequired.Get(false)
430 Вызывает OutProperty->BindToTypeInfo()
433 Если (InSchema->Enum.IsSet() && !InSchema->Enum->IsEmpty())
435   Объявляет — const FWebAPITypeNameVariant EnumTypeName = OutProperty->Type;
436   Вызывает EnumTypeName.TypeInfo->SetName(ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName))
438   Объявляет — const UWebAPIEnum* Enum = ConvertEnum(InSchema, EnumTypeName);
440   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitEnumForPropertyOfModel", "Implicit enum created for property \"{PropertyName}\" of model \"{ModelName}\"."), TEXT("PropertyName"), FText::FromString(*InPropertyName.ToString(true)), TEXT("ModelName"), FText::FromString(*InModelName.ToString(true)));
444   Вызывает MessageLog->LogInfo(LogMessage, FWebAPIOpenAPIProvider::LogName)
446   Обновляет Enum->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
448   Записывает в Enum->Name.TypeInfo->JsonName значение InPropertyName.GetJsonName()
449   Вызывает Enum->Name.TypeInfo->SetNested(InModelName)
451   Записывает в OutProperty->Type значение Enum->Name
452   Вызывает OutProperty->Type.TypeInfo->SetModel(Enum)
455 Иначе
455   Если (OutProperty->Type.ToString(true).IsEmpty())
457     Вызывает check(OutProperty->Type.HasTypeInfo())
459     Объявляет — const FWebAPITypeNameVariant ModelTypeName = OutProperty->Type;
460     Вызывает ModelTypeName.TypeInfo->SetName(ProviderSettings.MakeNestedPropertyTypeName(InModelName, InPropertyName))
461     Записывает в ModelTypeName.TypeInfo->Prefix значение TEXT("F")
462     Вызывает ModelTypeName.TypeInfo->SetNested(InModelName)
464     Объявляет — UWebAPIModel* Model = OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.HasTypeInfo() ? ModelTypeName.TypeInfo.Get() : nullptr);
465     Вызывает ConvertModel(InSchema, {}, Model)
467     Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedImplicitModelForPropertyOfModel", "Implicit model created for property \"{PropertyName}\" of model \"{ModelName}\"."), TEXT("PropertyName"), FText::FromString(*InPropertyName.ToString(true)), TEXT("ModelName"), FText::FromString(*InModelName.ToString(true)));
471     Вызывает MessageLog->LogInfo(LogMessage, FWebAPIOpenAPIProvider::LogName)
473     Обновляет Model->Name.TypeInfo->DebugString операцией += с LogMessage.ToString()
475     Записывает в Model->Name.TypeInfo->JsonName значение InPropertyName.GetJsonName()
476     Записывает в Model->Name.TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
478     Записывает в OutProperty->Type значение Model->Name
479     Вызывает OutProperty->Type.TypeInfo->SetModel(Model)
482 Записывает в OutProperty->Name значение ResolvePropertyName(OutProperty, InModelName)
484 Возвращает true
```

<a id="sym-358926"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 488 · function

```
TObjectPtr<UWebAPIProperty> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertProperty(const TSharedPtr<SchemaType> & InSrcSchema,const TObjectPtr<UWebAPIModel> & InModel,const FWebAPINameVariant & InPropertyName,const FString & InDefinitionName)
```

AST · строки 488–509

```
490 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V3::FSchemaObjectBase>::Value, "Type is not derived from OpenAPI::V3::FSchemaObjectBase.");
492 Объявляет — const FWebAPINameVariant SrcPropertyName = InPropertyName;
493 Объявляет — FString SrcPropertyDefinitionName = ProviderSettings.MakeNestedPropertyTypeName(*InModel->Name.ToString(true), SrcPropertyName);
494 Объявляет — const TSharedPtr<OpenAPI::V3::FSchemaObject> SrcPropertyValue = ResolveReference(InSrcSchema, SrcPropertyDefinitionName);
496 Если (SrcPropertyValue)
498   Объявляет — const TObjectPtr<UWebAPIProperty>& DstProperty = InModel->Properties.Add_GetRef(NewObject<UWebAPIProperty>(InModel));
499   Вызывает ConvertProperty(InModel->Name, FWebAPINameInfo(NameTransformer(SrcPropertyName), SrcPropertyName.GetJsonName(), InModel->Name), SrcPropertyValue, SrcPropertyDefinitionName, DstProperty)
505   Возвращает DstProperty
508 Возвращает nullptr
```

<a id="sym-358927"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 512 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

AST · строки 512–580

```
514 Операция — static_assert(TIsDerivedFrom<SchemaType, OpenAPI::V3::FSchemaObjectBase>::Value, "Type is not derived from OpenAPI::V3::FSchemaObjectBase.");
516 Объявляет — FWebAPITypeNameVariant ModelTypeName;
517 Если (InModelTypeName.IsValid())
519   Записывает в ModelTypeName значение InModelTypeName
521 Иначе
521   Если (OutModel && OutModel->Name.HasTypeInfo())
523     Записывает в ModelTypeName значение OutModel->Name
525   Иначе
527     Объявляет — const FString ModelName = InSrcSchema->Name;
528     Вызывает check(!ModelName.IsEmpty())
530     Записывает в ModelTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(*ModelName), *ModelName, TEXT("F"))
537 Если (!InSrcSchema.IsValid())
539   Объявляет — FFormatNamedArguments Args;
540   Вызывает Args.Add(TEXT("ModelName"), FText::FromString(*ModelTypeName.ToString(true)))
541   Вызывает MessageLog->LogWarning( FText::Format(LOCTEXT("SchemaInvalid", "The schema for model \"{ModelName}\" was invalid/null."), Args), FWebAPIOpenAPIProvider::LogName)
546   Возвращает false
549 Объявляет — const TObjectPtr<UWebAPIModel>& Model = OutModel ? OutModel : OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.TypeInfo.Get());
551 Объявляет — UWebAPIModelBase* ModelBase = Model;
552 Если (!ConvertModelBase(InSrcSchema, ModelBase))
554   Возвращает false
557 Записывает в Model->Name значение ModelTypeName
559 Если (InSrcSchema->Properties.IsSet() && !InSrcSchema->Properties->IsEmpty())
561   Перебор — for (const TTuple<FString, Json::TJsonReference<OpenAPI::V3::FSchemaObject>>& NamePropertyPair : InSrcSchema->Properties.GetValue())
563     Объявляет — const FString& SrcPropertyName = NamePropertyPair.Key;
565     Объявляет — FString SrcPropertyDefinitionName = ProviderSettings.MakeNestedPropertyTypeName(*ModelTypeName.ToString(true), SrcPropertyName);
566     Объявляет — TSharedPtr<OpenAPI::V3::FSchemaObject> SrcPropertySchema = ResolveReference(NamePropertyPair.Value, SrcPropertyDefinitionName);
568     Объявляет — TObjectPtr<UWebAPIProperty>& DstProperty = Model->Properties.Add_GetRef(NewObject<UWebAPIProperty>(Model));
569     Вызывает ConvertProperty(Model->Name, FWebAPINameInfo(NameTransformer(SrcPropertyName), SrcPropertyName, ModelTypeName), SrcPropertySchema, SrcPropertyDefinitionName, DstProperty)
577 Вызывает Model->BindToTypeInfo()
579 Возвращает true
```

<a id="sym-358928"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 583 · function

```
bool UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel(const TSharedPtr<OpenAPI::V3::FParameterObject> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName,UWebAPIModel * OutModel)
```

Границы Ctags · строки 583–631

```
585 Объявляет — FWebAPITypeNameVariant ModelTypeName;
586 Если (InModelTypeName.IsValid() && InModelTypeName.HasTypeInfo())
588   Записывает в ModelTypeName значение InModelTypeName
590 Иначе
590   Если (OutModel && OutModel->Name.HasTypeInfo())
592     Записывает в ModelTypeName значение OutModel->Name
594   Иначе
596     Объявляет — const FString ModelName = InSrcSchema->Name;
597     Вызывает check(!ModelName.IsEmpty())
599     Записывает в ModelTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(*ModelName), *ModelName, TEXT("F"))
606 Если (!InSrcSchema.IsValid())
608   Объявляет — FFormatNamedArguments Args;
609   Вызывает Args.Add(TEXT("ModelName"), FText::FromString(*ModelTypeName.ToString(true)))
610   Вызывает MessageLog->LogWarning( FText::Format(LOCTEXT("SchemaInvalid", "The schema for model \"{ModelName}\" was invalid/null."), Args), FWebAPIOpenAPIProvider::LogName)
615   Возвращает false
618 Объявляет — UWebAPIModel* Model = OutModel ? OutModel : OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.TypeInfo.Get());
620 Объявляет — UWebAPIModelBase* ModelBase = Model;
621 Если (!ConvertModelBase(InSrcSchema, ModelBase))
623   Возвращает false
626 Записывает в Model->Name значение ModelTypeName
628 Вызывает Model->BindToTypeInfo()
630 Возвращает true
```

<a id="sym-358929"></a>

## UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIConverter.inl, строка 634 · function

```
TObjectPtr<UWebAPIModel> UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter::ConvertModel(const TSharedPtr<SchemaType> & InSrcSchema,const FWebAPITypeNameVariant & InModelTypeName)
```

AST · строки 634–662

```
636 Вызывает check(InSrcSchema.IsValid())
638 Объявляет — FWebAPITypeNameVariant ModelTypeName;
639 Если (InModelTypeName.IsValid() && ModelTypeName.HasTypeInfo())
641   Записывает в ModelTypeName значение InModelTypeName
643 Иначе
645   Объявляет — const FString ModelName = InSrcSchema->Name;
646   Вызывает check(!ModelName.IsEmpty())
648   Записывает в ModelTypeName значение OutputSchema->TypeRegistry->GetOrMakeGeneratedType( EWebAPISchemaType::Model, NameTransformer(*ModelName), *ModelName, TEXT("F"))
655 Объявляет — UWebAPIModel* Model = OutputSchema->AddModel<UWebAPIModel>(ModelTypeName.TypeInfo.Get());
656 Если (ConvertModel(InSrcSchema, ModelTypeName, Model))
658   Возвращает Model
661 Возвращает nullptr
```

<a id="sym-358930"></a>

## UWebAPIOpenAPIFactory::UWebAPIOpenAPIFactory

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIFactory.cpp, строка 12 · function

```
UWebAPIOpenAPIFactory::UWebAPIOpenAPIFactory()
```

AST · строки 12–15

```
13 Инициализирует — : Provider(MakeShared<FWebAPIOpenAPIProvider>())
14 Пустое тело функции.
```

<a id="sym-358931"></a>

## UWebAPIOpenAPIFactory::CanImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIFactory.cpp, строка 17 · function

```
bool UWebAPIOpenAPIFactory::CanImportWebAPI(const FString & InFileName,const FString & InFileContents)
```

AST · строки 17–26

```
19 Объявляет — TSharedPtr<FJsonObject> JsonObject;
20 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(InFileContents), JsonObject))
22   Возвращает false
25 Возвращает JsonObject->HasField(TEXT("openapi"))
```

<a id="sym-358932"></a>

## UWebAPIOpenAPIFactory::ImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIFactory.cpp, строка 28 · function

```
TFuture<bool> UWebAPIOpenAPIFactory::ImportWebAPI(UWebAPIDefinition * InDefinition,const FString & InFileName,const FString & InFileContents)
```

AST · строки 28–47

```
30 Объявляет — TSharedPtr<FJsonObject> JsonObject;
31 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(InFileContents), JsonObject))
33   Вызывает UE_LOGF(LogWebAPIOpenAPI, Error, "Couldn't deserialize file contents as Json")
34   Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
38 Объявляет — UWebAPIOpenAPIAssetData* ImportData = InDefinition->AddOrGetImportedDataCache<UWebAPIOpenAPIAssetData>("OpenAPI");
39 Записывает в ImportData->FileContents значение InFileContents
42 Возвращает Provider->ConvertToWebAPISchema(InDefinition) .Next([](EWebAPIConversionResult bInConversionResult) { return bInConversionResult == EWebAPIConversionResult::Succeeded; })
```

<a id="sym-358933"></a>

## UWebAPIOpenAPIFactory::ImportWebAPI::__anonc44ace090102

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIFactory.cpp, строка 44 · function

```
UWebAPIOpenAPIFactory::ImportWebAPI::__anonc44ace090102(EWebAPIConversionResult bInConversionResult)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — []
45 Возвращает bInConversionResult == EWebAPIConversionResult::Succeeded
```

<a id="sym-358934"></a>

## UWebAPIOpenAPIFactory::UWebAPIOpenAPIFactory

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIFactory.h, строка 29 · prototype

```
UWebAPIOpenAPIFactory::UWebAPIOpenAPIFactory()
```

[Разбор связанной реализации](symbols-0359.md#sym-358930)

<a id="sym-358935"></a>

## UWebAPIOpenAPIFactory::CanImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIFactory.h, строка 31 · prototype

```
bool UWebAPIOpenAPIFactory::CanImportWebAPI(const FString & InFileName,const FString & InFileContents)
```

[Разбор связанной реализации](symbols-0359.md#sym-358931)

<a id="sym-358936"></a>

## UWebAPIOpenAPIFactory::ImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIFactory.h, строка 32 · prototype

```
TFuture<bool> UWebAPIOpenAPIFactory::ImportWebAPI(UWebAPIDefinition * InDefinition,const FString & InFileName,const FString & InFileContents)
```

[Разбор связанной реализации](symbols-0359.md#sym-358932)

<a id="sym-358937"></a>

## FWebAPIOpenAPIProvider::ConvertToWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPIProvider.cpp, строка 14 · function

```
TFuture<EWebAPIConversionResult> FWebAPIOpenAPIProvider::ConvertToWebAPISchema(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

AST · строки 14–64

```
16 Объявляет — TFuture<EWebAPIConversionResult> FailedWithErrorsResult = MakeFulfilledPromise<EWebAPIConversionResult>(EWebAPIConversionResult::FailedWithErrors).GetFuture();
17 Объявляет — TFuture<EWebAPIConversionResult> FailedWithWarningsResult = MakeFulfilledPromise<EWebAPIConversionResult>(EWebAPIConversionResult::FailedWithWarnings).GetFuture();
19 Если (!InDefinition.IsValid())
21   Возвращает FailedWithErrorsResult
25 Объявляет — const UWebAPIOpenAPIAssetData* AssetData = InDefinition->AddOrGetImportedDataCache<UWebAPIOpenAPIAssetData>(TEXT("OpenAPI"));
27 Объявляет — const TSharedPtr<FWebAPIMessageLog> MessageLog = InDefinition->GetMessageLog();
30 Объявляет — TSharedPtr<FJsonObject> JsonObject;
31 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(AssetData->FileContents), JsonObject))
33   Возвращает FailedWithErrorsResult
37 Объявляет — TSharedPtr<UE::WebAPI::OpenAPI::V3::FOpenAPIObject> Root = MakeShared<UE::WebAPI::OpenAPI::V3::FOpenAPIObject>();
38 Если (!Root->FromJson(JsonObject.ToSharedRef()))
40   Вызывает MessageLog->LogError(FText::FromString(TEXT("Failed to load the OpenAPI schema.")), FWebAPIOpenAPIProvider::LogName)
41   Возвращает FailedWithErrorsResult
45 Объявляет — UWebAPISchema* WebAPISchema = InDefinition->GetWebAPISchema();
46 Вызывает WebAPISchema->TypeRegistry->Clear()
47 Объявляет — const TSharedRef<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter, ESPMode::ThreadSafe> Converter = MakeShared<UE::WebAPI::OpenAPI::FWebAPIOpenAPISchemaConverter>( Root, WebAPISchema, MessageLog.ToSharedRef(), InDefinition->GetProviderSettings());
52 Если (Converter->Convert())
54   Если (!WebAPISchema->TypeRegistry->CheckAllNamed())
56     Возвращает FailedWithWarningsResult
59   Возвращает MakeFulfilledPromise<EWebAPIConversionResult>(EWebAPIConversionResult::Succeeded).GetFuture()
62 Вызывает MessageLog->LogError(FText::FromString(TEXT("Failed to convert the OpenAPI schema to the WebAPI schema.")), FWebAPIOpenAPIProvider::LogName)
63 Возвращает FailedWithErrorsResult
```

<a id="sym-358938"></a>

## UE::WebAPI::OpenAPI::V3::FSchemaObjectBase::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 8 · function

```
bool UE::WebAPI::OpenAPI::V3::FSchemaObjectBase::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 8–17

```
10 Объявляет — bool bSetAField = false;
11 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
12 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
13 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("required"), bRequired)
14 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("deprecated"), bDeprecated)
15 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("example"), Example)
16 Возвращает bSetAField
```

<a id="sym-358939"></a>

## UE::WebAPI::OpenAPI::V3::FParameterObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 19 · function

```
bool UE::WebAPI::OpenAPI::V3::FParameterObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 19–31

```
21 Объявляет — bool bSetAField = Super::FromJson(InJson);
22 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("in"), In)
23 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("allowEmptyValue"), bAllowEmptyValue)
24 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("style"), Style)
25 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("explode"), bExplode)
26 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("allowReserved"), bAllowReserved)
27 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("schema"), Schema)
28 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("examples"), Examples)
29 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("content"), Content)
30 Возвращает bSetAField
```

<a id="sym-358940"></a>

## UE::WebAPI::OpenAPI::V3::FComponentsObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 33 · function

```
bool UE::WebAPI::OpenAPI::V3::FComponentsObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 33–46

```
35 Объявляет — bool bSetAField = false;
36 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("schemas"), Schemas)
37 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("responses"), Responses)
38 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("parameters"), Parameters)
39 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("examples"), Examples)
40 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("requestBodies"), RequestBodies)
41 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("headers"), Headers)
42 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("securitySchemes"), SecuritySchemes)
43 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("links"), Links)
44 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("callbacks"), Callbacks)
45 Возвращает bSetAField
```

<a id="sym-358941"></a>

## UE::WebAPI::OpenAPI::V3::FContactObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 48 · function

```
bool UE::WebAPI::OpenAPI::V3::FContactObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 48–55

```
50 Объявляет — bool bSetAField = false;
51 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
52 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("url"), Url)
53 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("email"), Email)
54 Возвращает bSetAField
```

<a id="sym-358942"></a>

## UE::WebAPI::OpenAPI::V3::FDiscriminatorObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 57 · function

```
bool UE::WebAPI::OpenAPI::V3::FDiscriminatorObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 57–63

```
59 Объявляет — bool bSetAField = false;
60 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("propertyName"), PropertyName)
61 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("mapping"), Mapping)
62 Возвращает bSetAField
```

<a id="sym-358943"></a>

## UE::WebAPI::OpenAPI::V3::FEncodingObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 65 · function

```
bool UE::WebAPI::OpenAPI::V3::FEncodingObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 65–74

```
67 Объявляет — bool bSetAField = false;
68 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("contentType"), ContentType)
69 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("headers"), Headers)
70 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("style"), Style)
71 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("explode"), bExplode)
72 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("allowReserved"), bAllowReserved)
73 Возвращает bSetAField
```

<a id="sym-358944"></a>

## UE::WebAPI::OpenAPI::V3::FExampleObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 76 · function

```
bool UE::WebAPI::OpenAPI::V3::FExampleObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 76–84

```
78 Объявляет — bool bSetAField = false;
79 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("summary"), Summary)
80 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
82 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalValue"), ExternalValue)
83 Возвращает bSetAField
```

<a id="sym-358945"></a>

## UE::WebAPI::OpenAPI::V3::FExternalDocumentationObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 86 · function

```
bool UE::WebAPI::OpenAPI::V3::FExternalDocumentationObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 86–92

```
88 Объявляет — bool bSetAField = false;
89 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
90 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("url"), Url)
91 Возвращает bSetAField
```

<a id="sym-358946"></a>

## UE::WebAPI::OpenAPI::V3::FHeaderObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 94 · function

```
bool UE::WebAPI::OpenAPI::V3::FHeaderObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 94–98

```
96 Объявляет — const bool bSetAField = Super::FromJson(InJson);
97 Возвращает bSetAField
```

<a id="sym-358947"></a>

## UE::WebAPI::OpenAPI::V3::FInfoObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 100 · function

```
bool UE::WebAPI::OpenAPI::V3::FInfoObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 100–110

```
102 Объявляет — bool bSetAField = false;
103 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("title"), Title)
104 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
105 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("termsOfService"), TermsOfService)
106 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("contact"), Contact)
107 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("license"), License)
108 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("version"), Version)
109 Возвращает bSetAField
```

<a id="sym-358948"></a>

## UE::WebAPI::OpenAPI::V3::FLicenseObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 112 · function

```
bool UE::WebAPI::OpenAPI::V3::FLicenseObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 112–118

```
114 Объявляет — bool bSetAField = false;
115 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
116 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("url"), Url)
117 Возвращает bSetAField
```

<a id="sym-358949"></a>

## UE::WebAPI::OpenAPI::V3::FLinkObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 120 · function

```
bool UE::WebAPI::OpenAPI::V3::FLinkObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 120–128

```
122 Объявляет — bool bSetAField = false;
123 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("operationRef"), OperationRef)
124 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("operationId"), OperationId)
125 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
126 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("server"), Server)
127 Возвращает bSetAField
```

<a id="sym-358950"></a>

## UE::WebAPI::OpenAPI::V3::FMediaTypeObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 130 · function

```
bool UE::WebAPI::OpenAPI::V3::FMediaTypeObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 130–138

```
132 Объявляет — bool bSetAField = false;
133 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("schema"), Schema)
134 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("example"), Example)
135 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("examples"), Examples)
136 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("encoding"), Encoding)
137 Возвращает bSetAField
```

<a id="sym-358951"></a>

## UE::WebAPI::OpenAPI::V3::FOAuthFlowObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 140 · function

```
bool UE::WebAPI::OpenAPI::V3::FOAuthFlowObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 140–148

```
142 Объявляет — bool bSetAField = false;
143 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("authorizationUrl"), AuthorizationUrl)
144 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("tokenUrl"), TokenUrl)
145 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("refreshUrl"), RefreshUrl)
146 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("scopes"), Scopes)
147 Возвращает bSetAField
```

<a id="sym-358952"></a>

## UE::WebAPI::OpenAPI::V3::FOAuthFlowsObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 150 · function

```
bool UE::WebAPI::OpenAPI::V3::FOAuthFlowsObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 150–158

```
152 Объявляет — bool bSetAField = false;
153 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("implicit"), Implicit)
154 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("password"), Password)
155 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("clientCredentials"), ClientCredentials)
156 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("authorizationCode"), AuthorizationCode)
157 Возвращает bSetAField
```

<a id="sym-358953"></a>

## UE::WebAPI::OpenAPI::V3::FOpenAPIObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 160 · function

```
bool UE::WebAPI::OpenAPI::V3::FOpenAPIObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 160–172

```
162 Объявляет — bool bSetAField = false;
163 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("openapi"), OpenAPI)
164 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("info"), Info)
165 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("servers"), Servers)
166 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("paths"), Paths)
167 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("components"), Components)
168 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("security"), Security)
169 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("tags"), Tags)
170 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
171 Возвращает bSetAField
```

<a id="sym-358954"></a>

## UE::WebAPI::OpenAPI::V3::FOperationObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 174 · function

```
bool UE::WebAPI::OpenAPI::V3::FOperationObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 174–190

```
176 Объявляет — bool bSetAField = false;
177 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("tags"), Tags)
178 Обновляет bSetAField операцией |= с Json::TryGetField<FString>(InJson, TEXT("summary"), Summary)
179 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
180 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
181 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("operationId"), OperationId)
182 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("parameters"), Parameters)
183 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("requestBody"), RequestBody)
184 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("responses"), Responses)
185 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("callbacks"), Callbacks)
186 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("deprecated"), bDeprecated)
187 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("security"), Security)
188 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("servers"), Servers)
189 Возвращает bSetAField
```

<a id="sym-358955"></a>

## UE::WebAPI::OpenAPI::V3::FReferenceObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 192 · function

```
bool UE::WebAPI::OpenAPI::V3::FReferenceObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 192–197

```
194 Объявляет — bool bSetAField = false;
195 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("$ref"), $Ref)
196 Возвращает bSetAField
```

<a id="sym-358956"></a>

## UE::WebAPI::OpenAPI::V3::FRequestBodyObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 199 · function

```
bool UE::WebAPI::OpenAPI::V3::FRequestBodyObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 199–206

```
201 Объявляет — bool bSetAField = false;
202 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
203 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("content"), Content)
204 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("required"), bRequired)
205 Возвращает bSetAField
```

<a id="sym-358957"></a>

## UE::WebAPI::OpenAPI::V3::FResponseObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 208 · function

```
bool UE::WebAPI::OpenAPI::V3::FResponseObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 208–216

```
210 Объявляет — bool bSetAField = false;
211 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
212 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
213 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("headers"), Headers)
214 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("content"), Content)
215 Возвращает bSetAField
```

<a id="sym-358958"></a>

## UE::WebAPI::OpenAPI::V3::FSchemaObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 218 · function

```
bool UE::WebAPI::OpenAPI::V3::FSchemaObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 218–255

```
220 Объявляет — bool bSetAField = Super::FromJson(InJson);
222 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("type"), Type)
223 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("format"), Format)
224 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("default"), Default)
225 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("allOf"), AllOf)
226 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("oneOf"), OneOf)
227 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("anyOf"), AnyOf)
228 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("not"), Not)
230 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("title"), Title)
231 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("multipleOf"), MultipleOf)
232 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minimum"), Minimum)
233 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMinimum"), bExclusiveMinimum)
234 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maximum"), Maximum)
235 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("exclusiveMaximum"), bExclusiveMaximum)
236 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minLength"), MinLength)
237 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxLength"), MaxLength)
238 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("pattern"), Pattern)
239 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minItems"), MinItems)
240 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxItems"), MaxItems)
241 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("uniqueItems"), bUniqueItems)
242 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("minProperties"), MinProperties)
243 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("maxProperties"), MaxProperties)
244 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("enum"), Enum)
245 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("items"), Items)
246 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("nullable"), bNullable)
247 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("discriminator"), Discriminator)
248 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("readOnly"), bReadOnly)
249 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("writeOnly"), bWriteOnly)
250 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("xml"), Xml)
251 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
252 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("properties"), Properties)
254 Возвращает bSetAField
```

<a id="sym-358959"></a>

## UE::WebAPI::OpenAPI::V3::FSecuritySchemeObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 257 · function

```
bool UE::WebAPI::OpenAPI::V3::FSecuritySchemeObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 257–269

```
259 Объявляет — bool bSetAField = false;
260 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("type"), Type)
261 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
262 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
263 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("in"), In)
264 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("scheme"), Scheme)
265 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("bearerFormat"), BearerFormat)
266 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("flows"), Flows)
267 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("openIdConnectUrl"), OpenIdConnectUrl)
268 Возвращает bSetAField
```

<a id="sym-358960"></a>

## UE::WebAPI::OpenAPI::V3::FServerObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 271 · function

```
bool UE::WebAPI::OpenAPI::V3::FServerObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 271–278

```
273 Объявляет — bool bSetAField = false;
274 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("url"), Url)
275 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
276 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("variables"), Variables)
277 Возвращает bSetAField
```

<a id="sym-358961"></a>

## UE::WebAPI::OpenAPI::V3::FServerVariableObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 280 · function

```
bool UE::WebAPI::OpenAPI::V3::FServerVariableObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 280–287

```
282 Объявляет — bool bSetAField = false;
283 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("enum"), Enum)
284 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("default"), Default)
285 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
286 Возвращает bSetAField
```

<a id="sym-358962"></a>

## UE::WebAPI::OpenAPI::V3::FTagObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 289 · function

```
bool UE::WebAPI::OpenAPI::V3::FTagObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 289–296

```
291 Объявляет — bool bSetAField = false;
292 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
293 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
294 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("externalDocs"), ExternalDocs)
295 Возвращает bSetAField
```

<a id="sym-358963"></a>

## UE::WebAPI::OpenAPI::V3::FXMLObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 298 · function

```
bool UE::WebAPI::OpenAPI::V3::FXMLObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 298–307

```
300 Объявляет — bool bSetAField = false;
301 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("name"), Name)
302 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("namespace"), Namespace)
303 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("prefix"), Prefix)
304 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("attribute"), bAttribute)
305 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("wrapped"), bWrapped)
306 Возвращает bSetAField
```

<a id="sym-358964"></a>

## UE::WebAPI::OpenAPI::V3::FPathItemObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 310 · function

```
bool UE::WebAPI::OpenAPI::V3::FPathItemObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

AST · строки 310–327

```
315 Объявляет — bool bSetAField = false;
316 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("summary"), Summary)
317 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("description"), Description)
318 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("get"), Get)
319 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("put"), Put)
320 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("post"), Post)
321 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("delete"), Delete)
322 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("options"), Options)
323 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("head"), Head)
324 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("patch"), Patch)
325 Обновляет bSetAField операцией |= с Json::TryGetField(InJson, TEXT("trace"), Trace)
326 Возвращает bSetAField
```

<a id="sym-358965"></a>

## UE::Json::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 330 · function

```
bool UE::Json::FromJson(const TSharedRef<FJsonObject> & InJsonObject,UE::WebAPI::OpenAPI::V3::FPathsObject & OutObject)
```

Границы Ctags · строки 330–333

```
332 Возвращает UE::Json::TryGet(MakeShared<FJsonValueObject>(InJsonObject), OutObject)
```

<a id="sym-358966"></a>

## UE::Json::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/V3/WebAPIOpenAPISchema.cpp, строка 335 · function

```
bool UE::Json::FromJson(const TSharedRef<FJsonObject> & InJsonObject,UE::WebAPI::OpenAPI::V3::FSecurityRequirementObject & OutObject)
```

Границы Ctags · строки 335–338

```
337 Возвращает UE::Json::TryGet(MakeShared<FJsonValueObject>(InJsonObject), OutObject)
```

<a id="sym-358967"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/WebAPIOpenAPILog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogWebAPIOpenAPI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-358968"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/WebAPIOpenAPILog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebAPIOpenAPI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-358969"></a>

## FWebAPIOpenAPIModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/WebAPIOpenAPIModule.cpp, строка 11 · function

```
void FWebAPIOpenAPIModule::StartupModule()
```

AST · строки 11–20

```
13 Объявляет — IWebAPIEditorModuleInterface& WebAPIEditorModule = IWebAPIEditorModuleInterface::Get();
15 Объявляет — const TSharedRef<FWebAPISwaggerProvider> SwaggerAdapter = MakeShared<FWebAPISwaggerProvider>();
16 Вызывает WebAPIEditorModule.AddProvider(TEXT("Swagger"), SwaggerAdapter)
18 Объявляет — const TSharedRef<FWebAPIOpenAPIProvider> OpenAPIAdapter = MakeShared<FWebAPIOpenAPIProvider>();
19 Вызывает WebAPIEditorModule.AddProvider(TEXT("OpenAPI"), OpenAPIAdapter)
```

<a id="sym-358970"></a>

## FWebAPIOpenAPIModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/WebAPIOpenAPIModule.cpp, строка 22 · function

```
void FWebAPIOpenAPIModule::ShutdownModule()
```

AST · строки 22–31

```
24 Объявляет — static FName WebAPIEditorModuleName = TEXT("WebAPIEditorModule");
25 Если (FModuleManager::Get().IsModuleLoaded(WebAPIEditorModuleName))
27   Объявляет — IWebAPIEditorModuleInterface& WebAPIEditorModule = IWebAPIEditorModuleInterface::Get();
28   Вызывает WebAPIEditorModule.RemoveProvider(TEXT("Swagger"))
29   Вызывает WebAPIEditorModule.RemoveProvider(TEXT("OpenAPI"))
```

<a id="sym-358971"></a>

## FWebAPIOpenAPIModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/WebAPIOpenAPIModule.h, строка 12 · prototype

```
void FWebAPIOpenAPIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0359.md#sym-358969)

<a id="sym-358972"></a>

## FWebAPIOpenAPIModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Private/WebAPIOpenAPIModule.h, строка 13 · prototype

```
void FWebAPIOpenAPIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0359.md#sym-358970)

<a id="sym-358973"></a>

## FWebAPISwaggerProvider::ConvertToWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerProvider.h, строка 16 · prototype

```
TFuture<EWebAPIConversionResult> FWebAPISwaggerProvider::ConvertToWebAPISchema(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

[Разбор связанной реализации](symbols-0359.md#sym-358820)

<a id="sym-358974"></a>

## UE::WebAPI::OpenAPI::V2::FReference::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 29 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FReference::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358848)

<a id="sym-358975"></a>

## UE::WebAPI::OpenAPI::V2::FItems::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 54 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FItems::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358821)

<a id="sym-358976"></a>

## UE::WebAPI::OpenAPI::V2::FExternalDocumentation::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 64 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FExternalDocumentation::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358822)

<a id="sym-358977"></a>

## UE::WebAPI::OpenAPI::V2::FXML::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 77 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FXML::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358823)

<a id="sym-358978"></a>

## UE::WebAPI::OpenAPI::V2::FSchemaBase::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 102 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FSchemaBase::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358824)

<a id="sym-358979"></a>

## UE::WebAPI::OpenAPI::V2::FSchema::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 125 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FSchema::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358825)

<a id="sym-358980"></a>

## UE::WebAPI::OpenAPI::V2::FParameter::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 142 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FParameter::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358826)

<a id="sym-358981"></a>

## UE::WebAPI::OpenAPI::V2::FHeader::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 168 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FHeader::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358827)

<a id="sym-358982"></a>

## UE::WebAPI::OpenAPI::V2::FExample::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 176 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FExample::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358828)

Комментарий исходника

```
Key is mime-type
```

<a id="sym-358983"></a>

## UE::WebAPI::OpenAPI::V2::FResponse::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 189 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FResponse::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358829)

<a id="sym-358984"></a>

## UE::WebAPI::OpenAPI::V2::FScopes::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 195 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FScopes::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358830)

<a id="sym-358985"></a>

## UE::WebAPI::OpenAPI::V2::FSecurityScheme::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 211 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FSecurityScheme::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358831)

<a id="sym-358986"></a>

## UE::WebAPI::OpenAPI::V2::FSecurityRequirement::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 218 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FSecurityRequirement::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358832)

<a id="sym-358987"></a>

## UE::WebAPI::OpenAPI::V2::FTag::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 229 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FTag::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358833)

<a id="sym-358988"></a>

## UE::WebAPI::OpenAPI::V2::FPath::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 246 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FPath::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358834)

<a id="sym-358989"></a>

## UE::WebAPI::OpenAPI::V2::FSwagger::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 269 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FSwagger::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358835)

<a id="sym-358990"></a>

## UE::WebAPI::OpenAPI::V2::FLicense::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 279 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FLicense::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358844)

<a id="sym-358991"></a>

## UE::WebAPI::OpenAPI::V2::FContact::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 290 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FContact::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358845)

<a id="sym-358992"></a>

## UE::WebAPI::OpenAPI::V2::FInfo::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 304 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FInfo::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358846)

<a id="sym-358993"></a>

## UE::WebAPI::OpenAPI::V2::FOperation::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V2/WebAPISwaggerSchema.h, строка 324 · prototype

```
bool UE::WebAPI::OpenAPI::V2::FOperation::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358847)

<a id="sym-358994"></a>

## FWebAPIOpenAPIProvider::ConvertToWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V3/WebAPIOpenAPIProvider.h, строка 14 · prototype

```
TFuture<EWebAPIConversionResult> FWebAPIOpenAPIProvider::ConvertToWebAPISchema(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

[Разбор связанной реализации](symbols-0359.md#sym-358937)

<a id="sym-358995"></a>

## UE::WebAPI::OpenAPI::V3::FSchemaObjectBase::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V3/WebAPIOpenAPISchema.h, строка 72 · prototype

```
bool UE::WebAPI::OpenAPI::V3::FSchemaObjectBase::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358938)

<a id="sym-358996"></a>

## UE::WebAPI::OpenAPI::V3::FParameterObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V3/WebAPIOpenAPISchema.h, строка 96 · prototype

```
bool UE::WebAPI::OpenAPI::V3::FParameterObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358939)

<a id="sym-358997"></a>

## UE::WebAPI::OpenAPI::V3::FSchemaObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V3/WebAPIOpenAPISchema.h, строка 141 · prototype

```
bool UE::WebAPI::OpenAPI::V3::FSchemaObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358958)

<a id="sym-358998"></a>

## UE::WebAPI::OpenAPI::V3::FPathItemObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V3/WebAPIOpenAPISchema.h, строка 163 · prototype

```
bool UE::WebAPI::OpenAPI::V3::FPathItemObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358964)

<a id="sym-358999"></a>

## UE::WebAPI::OpenAPI::V3::FComponentsObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V3/WebAPIOpenAPISchema.h, строка 182 · prototype

```
bool UE::WebAPI::OpenAPI::V3::FComponentsObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358940)

<a id="sym-359000"></a>

## UE::WebAPI::OpenAPI::V3::FContactObject::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/Public/V3/WebAPIOpenAPISchema.h, строка 194 · prototype

```
bool UE::WebAPI::OpenAPI::V3::FContactObject::FromJson(const TSharedRef<FJsonObject> & InJson)
```

[Разбор связанной реализации](symbols-0359.md#sym-358941)

