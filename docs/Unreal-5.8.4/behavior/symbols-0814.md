# Записи 813001–814000

[По модулям](README.md) · [Предыдущий том](symbols-0813.md) · [Следующий том](symbols-0815.md)

<a id="sym-813001"></a>

## FLuaContext::SetObjectProperty

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 39 · prototype

```
bool FLuaContext::SetObjectProperty(const FString & PropertyName,UObject * NewValue)
```

[Разбор связанной реализации](symbols-0813.md#sym-812981)

<a id="sym-813002"></a>

## FLuaContext::GetObjectProperty

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 40 · prototype

```
UObject * FLuaContext::GetObjectProperty(const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0813.md#sym-812982)

<a id="sym-813003"></a>

## FLuaContext::SetBoolProperty

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 41 · prototype

```
bool FLuaContext::SetBoolProperty(const FString & PropertyName,bool NewValue)
```

[Разбор связанной реализации](symbols-0813.md#sym-812983)

<a id="sym-813004"></a>

## FLuaContext::GetBoolProperty

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 42 · prototype

```
bool FLuaContext::GetBoolProperty(const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0813.md#sym-812984)

<a id="sym-813005"></a>

## FLuaContext::SetStringProperty

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 43 · prototype

```
bool FLuaContext::SetStringProperty(const FString & PropertyName,const FString & NewValue)
```

[Разбор связанной реализации](symbols-0813.md#sym-812985)

<a id="sym-813006"></a>

## FLuaContext::GetStringProperty

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 44 · prototype

```
FString FLuaContext::GetStringProperty(const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0813.md#sym-812986)

<a id="sym-813007"></a>

## FLuaContext::CallFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 46 · prototype

```
bool FLuaContext::CallFunction(const FString & FunctionName)
```

[Разбор связанной реализации](symbols-0813.md#sym-812976)

<a id="sym-813008"></a>

## FLuaContext::InvokeScriptFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 47 · prototype

```
void FLuaContext::InvokeScriptFunction(FFrame & Stack,RESULT_DECL)
```

[Разбор связанной реализации](symbols-0813.md#sym-812987)

<a id="sym-813009"></a>

## FLuaContext::GetScriptDefinedFields

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 50 · prototype

```
void FLuaContext::GetScriptDefinedFields(TArray<FScriptField> & OutFields)
```

[Разбор связанной реализации](symbols-0813.md#sym-812988)

<a id="sym-813010"></a>

## FLuaUtils::RegisterLibrary

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 56 · prototype

```
void FLuaUtils::RegisterLibrary(lua_State * LuaState,const luaL_Reg Lib[],const ANSICHAR * LibName)
```

[Разбор связанной реализации](symbols-0813.md#sym-812933)

<a id="sym-813011"></a>

## FLuaUtils::CallFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 57 · prototype

```
bool FLuaUtils::CallFunction(lua_State * LuaState,const ANSICHAR * FunctionName)
```

[Разбор связанной реализации](symbols-0813.md#sym-812934)

<a id="sym-813012"></a>

## FLuaUtils::DoesFunctionExist

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 58 · prototype

```
bool FLuaUtils::DoesFunctionExist(lua_State * LuaState,const char * FunctionName)
```

[Разбор связанной реализации](symbols-0813.md#sym-812935)

<a id="sym-813013"></a>

## FLuaVector2D::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 63 · prototype

```
FVector2D FLuaVector2D::Get(lua_State * LuaState,int ParamIndex)
```

[Разбор связанной реализации](symbols-0813.md#sym-812948)

<a id="sym-813014"></a>

## FLuaVector2D::Return

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 64 · prototype

```
void FLuaVector2D::Return(lua_State * LuaState,const FVector2D & Vec)
```

[Разбор связанной реализации](symbols-0813.md#sym-812949)

<a id="sym-813015"></a>

## FLuaVector::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 69 · prototype

```
FVector FLuaVector::Get(lua_State * LuaState,int ParamIndex)
```

[Разбор связанной реализации](symbols-0813.md#sym-812950)

<a id="sym-813016"></a>

## FLuaVector::Return

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 70 · prototype

```
void FLuaVector::Return(lua_State * LuaState,const FVector & Vec)
```

[Разбор связанной реализации](symbols-0813.md#sym-812951)

<a id="sym-813017"></a>

## FLuaVector4::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 75 · prototype

```
FVector4 FLuaVector4::Get(lua_State * LuaState,int ParamIndex)
```

[Разбор связанной реализации](symbols-0813.md#sym-812952)

<a id="sym-813018"></a>

## FLuaVector4::Return

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 76 · prototype

```
void FLuaVector4::Return(lua_State * LuaState,const FVector4 & Vec)
```

[Разбор связанной реализации](symbols-0813.md#sym-812953)

<a id="sym-813019"></a>

## FLuaQuat::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 81 · prototype

```
FQuat FLuaQuat::Get(lua_State * LuaState,int ParamIndex)
```

[Разбор связанной реализации](symbols-0813.md#sym-812954)

<a id="sym-813020"></a>

## FLuaQuat::Return

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 82 · prototype

```
void FLuaQuat::Return(lua_State * LuaState,const FQuat & Vec)
```

[Разбор связанной реализации](symbols-0813.md#sym-812955)

<a id="sym-813021"></a>

## FLuaLinearColor::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 87 · prototype

```
FLinearColor FLuaLinearColor::Get(lua_State * LuaState,int ParamIndex)
```

[Разбор связанной реализации](symbols-0813.md#sym-812956)

<a id="sym-813022"></a>

## FLuaLinearColor::Return

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 88 · prototype

```
void FLuaLinearColor::Return(lua_State * LuaState,const FLinearColor & Vec)
```

[Разбор связанной реализации](symbols-0813.md#sym-812957)

<a id="sym-813023"></a>

## FLuaTransform::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 93 · prototype

```
FTransform FLuaTransform::Get(lua_State * LuaState,int ParamIndex)
```

[Разбор связанной реализации](symbols-0813.md#sym-812959)

<a id="sym-813024"></a>

## FLuaTransform::Return

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/LuaIntegration.h, строка 94 · prototype

```
void FLuaTransform::Return(lua_State * LuaState,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0813.md#sym-812960)

<a id="sym-813025"></a>

## UScriptBlueprint::UScriptBlueprint

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 16 · function

```
UScriptBlueprint::UScriptBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer)
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в AssetImportData значение CreateEditorOnlyDefaultSubobject<UAssetImportData>(TEXT("AssetImportData"))
```

<a id="sym-813026"></a>

## UScriptBlueprint::GetAssetRegistryTags

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 25 · function

```
void UScriptBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 25–33

```
27 Если (AssetImportData)
29   Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
32 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-813027"></a>

## UScriptBlueprint::PostLoad

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 34 · function

```
void UScriptBlueprint::PostLoad()
```

AST · строки 34–41

```
36 Вызывает Super::PostLoad()
37 Если (!SourceFilePath_DEPRECATED.IsEmpty() && AssetImportData)
39   Вызывает AssetImportData->UpdateFilenameOnly(SourceFilePath_DEPRECATED)
```

<a id="sym-813028"></a>

## UScriptBlueprint::GetBlueprintClass

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 45 · function

```
UClass * UScriptBlueprint::GetBlueprintClass() const
```

Возвращает результат UScriptBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UScriptBlueprintGeneratedClass::StaticClass()
```

<a id="sym-813029"></a>

## UScriptBlueprint::ValidateGeneratedClass

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 50 · function

```
bool UScriptBlueprint::ValidateGeneratedClass(const UClass * InClass)
```

AST · строки 50–64

```
52 Объявляет — const UScriptBlueprintGeneratedClass* GeneratedClass = Cast<const UScriptBlueprintGeneratedClass>(InClass);
53 Если ( !ensure(GeneratedClass) )
55   Возвращает false
57 Объявляет — const UScriptBlueprint* Blueprint = Cast<UScriptBlueprint>(GetBlueprintFromClass(GeneratedClass));
58 Если ( !ensure(Blueprint) )
60   Возвращает false
63 Возвращает true
```

<a id="sym-813030"></a>

## UScriptBlueprint::IsCodeDirty

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 66 · function

```
bool UScriptBlueprint::IsCodeDirty() const
```

AST · строки 66–85

```
68 Если (!AssetImportData)
70   Возвращает true
73 Объявляет — const TArray<FAssetImportInfo::FSourceFile>& Data = AssetImportData->SourceData.SourceFiles;
75 Если (Data.Num() == 1)
78   Если (IFileManager::Get().GetTimeStamp(*AssetImportData->GetFirstFilename()) <= Data[0].Timestamp)
80     Возвращает false
84 Возвращает true
```

<a id="sym-813031"></a>

## UScriptBlueprint::UpdateScriptStatus

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 87 · function

```
void UScriptBlueprint::UpdateScriptStatus()
```

AST · строки 87–93

```
89 Если (IsCodeDirty())
91   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(this)
```

<a id="sym-813032"></a>

## UScriptBlueprint::UpdateSourceCodeIfChanged

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprint.cpp, строка 95 · function

```
void UScriptBlueprint::UpdateSourceCodeIfChanged()
```

AST · строки 95–107

```
97 Если (IsCodeDirty() && AssetImportData)
99   Объявляет — FString NewScript;
100   Объявляет — FString Filename = AssetImportData->GetFirstFilename();
101   Если (FFileHelper::LoadFileToString(NewScript, *Filename))
103     Записывает в SourceCode значение NewScript
104     Вызывает AssetImportData->Update(Filename)
```

<a id="sym-813033"></a>

## UScriptBlueprintGeneratedClass::UScriptBlueprintGeneratedClass

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 17 · function

```
UScriptBlueprintGeneratedClass::UScriptBlueprintGeneratedClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-813034"></a>

## UScriptBlueprintGeneratedClass::AddUniqueNativeFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 22 · function

```
void UScriptBlueprintGeneratedClass::AddUniqueNativeFunction(const FName & InName,FNativeFuncPtr InPointer)
```

AST · строки 22–34

```
25 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < NativeFunctionLookupTable.Num(); ++FunctionIndex)
27   Объявляет — FNativeFunctionLookup& NativeFunctionLookup = NativeFunctionLookupTable[FunctionIndex];
28   Если (NativeFunctionLookup.Name == InName)
30     Завершает вызов без значения
33 Операция — new(NativeFunctionLookupTable)FNativeFunctionLookup(InName, InPointer)
```

<a id="sym-813035"></a>

## UScriptBlueprintGeneratedClass::RemoveNativeFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 36 · function

```
void UScriptBlueprintGeneratedClass::RemoveNativeFunction(const FName & InName)
```

AST · строки 36–48

```
39 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < NativeFunctionLookupTable.Num(); ++FunctionIndex)
41   Объявляет — FNativeFunctionLookup& NativeFunctionLookup = NativeFunctionLookupTable[FunctionIndex];
42   Если (NativeFunctionLookup.Name == InName)
44     Вызывает NativeFunctionLookupTable.RemoveAt(FunctionIndex)
45     Завершает вызов без значения
```

<a id="sym-813036"></a>

## UScriptBlueprintGeneratedClass::PurgeClass

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 50 · function

```
void UScriptBlueprintGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

AST · строки 50–54

```
52 Вызывает Super::PurgeClass(bRecompilingOnLoad)
53 Вызывает ScriptProperties.Empty()
```

<a id="sym-813037"></a>

## UScriptBlueprintGeneratedClass::Serialize

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 56 · function

```
void UScriptBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 56–73

```
58 Вызывает Super::Serialize(Ar)
60 Если (Ar.CustomVer(FCoreObjectVersion::GUID) >= FCoreObjectVersion::FProperties)
62   Операция — Ar << ScriptProperties
64 Ветка препроцессора — #if WITH_EDITORONLY_DATA
65   Объявляет — else if (Ar.IsLoading())
67   Перебор — for (UProperty* Property : ScriptProperties_DEPRECATED)
69     Вызывает ScriptProperties.Add(Property)
```

<a id="sym-813038"></a>

## FScriptContextBase::PushScriptPropertyValues

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 75 · function

```
void FScriptContextBase::PushScriptPropertyValues(UScriptBlueprintGeneratedClass * Class,const UObject * Obj)
```

AST · строки 75–106

```
78 Перебор — for (TFieldPath<FProperty>& Property : Class->ScriptProperties)
80   Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property.Get()))
82     Объявляет — float Value = FloatProperty->GetFloatingPointPropertyValue(Property->ContainerPtrToValuePtr<float>(Obj));
83     Вызывает SetFloatProperty(Property->GetName(), Value)
85   Иначе
85     Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property.Get()))
87       Объявляет — int32 Value = IntProperty->GetSignedIntPropertyValue(Property->ContainerPtrToValuePtr<int32>(Obj));
88       Вызывает SetIntProperty(Property->GetName(), Value)
90     Иначе
90       Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property.Get()))
92         Объявляет — bool Value = BoolProperty->GetPropertyValue(Property->ContainerPtrToValuePtr<void>(Obj));
93         Вызывает SetBoolProperty(Property->GetName(), Value)
95       Иначе
95         Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property.Get()))
97           Объявляет — UObject* Value = ObjectProperty->GetObjectPropertyValue(Property->ContainerPtrToValuePtr<UObject*>(Obj));
98           Вызывает SetObjectProperty(Property->GetName(), Value)
100         Иначе
100           Если (FStrProperty* StringProperty = CastField<FStrProperty>(Property.Get()))
102             Объявляет — FString Value = StringProperty->GetPropertyValue(Property->ContainerPtrToValuePtr<UObject*>(Obj));
103             Вызывает SetStringProperty(Property->GetName(), Value)
```

<a id="sym-813039"></a>

## FScriptContextBase::FetchScriptPropertyValues

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 108 · function

```
void FScriptContextBase::FetchScriptPropertyValues(UScriptBlueprintGeneratedClass * Class,UObject * Obj)
```

AST · строки 108–139

```
111 Перебор — for (TFieldPath<FProperty>& Property: Class->ScriptProperties)
113   Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property.Get()))
115     Объявляет — float Value = GetFloatProperty(Property->GetName());
116     Вызывает FloatProperty->SetFloatingPointPropertyValue(Property->ContainerPtrToValuePtr<float>(Obj), Value)
118   Иначе
118     Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property.Get()))
120       Объявляет — int32 Value = GetIntProperty(Property->GetName());
121       Вызывает IntProperty->SetPropertyValue(Property->ContainerPtrToValuePtr<int32>(Obj), Value)
123     Иначе
123       Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property.Get()))
125         Объявляет — bool Value = GetBoolProperty(Property->GetName());
126         Вызывает BoolProperty->SetPropertyValue(Property->ContainerPtrToValuePtr<float>(Obj), Value)
128       Иначе
128         Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property.Get()))
130           Объявляет — UObject* Value = GetObjectProperty(Property->GetName());
131           Вызывает ObjectProperty->SetObjectPropertyValue(Property->ContainerPtrToValuePtr<UObject*>(Obj), Value)
133         Иначе
133           Если (FStrProperty* StringProperty = CastField<FStrProperty>(Property.Get()))
135             Объявляет — FString Value = GetStringProperty(Property->GetName());
136             Вызывает StringProperty->SetPropertyValue(Property->ContainerPtrToValuePtr<FString>(Obj), Value)
```

<a id="sym-813040"></a>

## FScriptContextBase::CreateContext

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 141 · function

```
FScriptContextBase * FScriptContextBase::CreateContext(const FString & SourceCode,UScriptBlueprintGeneratedClass * Class,UObject * Owner)
```

AST · строки 141–164

```
143 Объявляет — FScriptContextBase* NewContext = NULL;
144 Ветка препроцессора — #if WITH_LUA
145   Записывает в NewContext значение new FLuaContext()
147 Если (NewContext)
149   Если (NewContext->Initialize(SourceCode, Owner))
152     Если (Class && Owner)
154       Вызывает NewContext->PushScriptPropertyValues(Class, Owner)
157   Иначе
159     Операция — delete NewContext
160     Записывает в NewContext значение NULL
163 Возвращает NewContext
```

<a id="sym-813041"></a>

## FScriptContextBase::GetSupportedScriptFileFormats

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptBlueprintGeneratedClass.cpp, строка 166 · function

```
void FScriptContextBase::GetSupportedScriptFileFormats(TArray<FString> & OutFormats)
```

AST · строки 166–171

```
168 Ветка препроцессора — #if WITH_LUA
169   Вызывает OutFormats.Add(TEXT("lua;Script"))
```

<a id="sym-813042"></a>

## UScriptContext::UScriptContext

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContext.cpp, строка 8 · function

```
UScriptContext::UScriptContext(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в Context значение NULL
```

<a id="sym-813043"></a>

## UScriptContext::PostInitProperties

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContext.cpp, строка 14 · function

```
void UScriptContext::PostInitProperties()
```

AST · строки 14–30

```
16 Вызывает Super::PostInitProperties()
18 Если (!HasAnyFlags(RF_ClassDefaultObject))
20   Объявляет — auto ContextOwner = GetOuter();
21   Если (ContextOwner && !ContextOwner->HasAnyFlags(RF_ClassDefaultObject))
23     Объявляет — auto ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(ContextOwner->GetClass());
24     Если (ScriptClass)
26       Записывает в Context значение FScriptContextBase::CreateContext(ScriptClass->SourceCode, ScriptClass, ContextOwner)
```

<a id="sym-813044"></a>

## UScriptContext::BeginDestroy

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContext.cpp, строка 32 · function

```
void UScriptContext::BeginDestroy()
```

AST · строки 32–42

```
34 Если (Context)
36   Вызывает Context->Destroy()
37   Операция — delete Context
38   Записывает в Context значение NULL
41 Вызывает Super::BeginDestroy()
```

<a id="sym-813045"></a>

## UScriptContext::CallScriptFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContext.cpp, строка 44 · function

```
void UScriptContext::CallScriptFunction(FString FunctionName)
```

AST · строки 44–54

```
46 Если (Context)
48   Объявляет — auto ContextOwner = GetOuter();
49   Объявляет — auto ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(ContextOwner->GetClass());
50   Вызывает Context->PushScriptPropertyValues(ScriptClass, ContextOwner)
51   Вызывает Context->CallFunction(FunctionName)
52   Вызывает Context->FetchScriptPropertyValues(ScriptClass, ContextOwner)
```

<a id="sym-813046"></a>

## UScriptContextComponent::UScriptContextComponent

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContextComponent.cpp, строка 8 · function

```
UScriptContextComponent::UScriptContextComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–17

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в PrimaryComponentTick.bCanEverTick значение true
12 Записывает в bTickInEditor значение false
13 Записывает в bAutoActivate значение true
14 Записывает в bWantsInitializeComponent значение true
16 Записывает в Context значение nullptr
```

<a id="sym-813047"></a>

## UScriptContextComponent::OnRegister

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContextComponent.cpp, строка 19 · function

```
void UScriptContextComponent::OnRegister()
```

AST · строки 19–37

```
21 Вызывает Super::OnRegister()
23 Объявляет — UObject* ContextOwner = GetOuter();
24 Если (ContextOwner && !HasAnyFlags(RF_ClassDefaultObject) && !ContextOwner->HasAnyFlags(RF_ClassDefaultObject))
26   Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(ContextOwner->GetClass());
27   Если (ScriptClass && GetWorld() && GetWorld()->WorldType != EWorldType::Editor)
29     Записывает в Context значение FScriptContextBase::CreateContext(ScriptClass->SourceCode, ScriptClass, ContextOwner)
30     Если (!Context || !Context->CanTick())
32       Записывает в bAutoActivate значение false
33       Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-813048"></a>

## UScriptContextComponent::InitializeComponent

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContextComponent.cpp, строка 39 · function

```
void UScriptContextComponent::InitializeComponent()
```

AST · строки 39–52

```
41 Вызывает Super::InitializeComponent()
43 Если (Context)
45   Объявляет — UObject* ContextOwner = GetOuter();
46   Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(ContextOwner->GetClass());
47   Вызывает check(ScriptClass)
48   Вызывает Context->PushScriptPropertyValues(ScriptClass, ContextOwner)
49   Вызывает Context->BeginPlay()
50   Вызывает Context->FetchScriptPropertyValues(ScriptClass, ContextOwner)
```

<a id="sym-813049"></a>

## UScriptContextComponent::TickComponent

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContextComponent.cpp, строка 54 · function

```
void UScriptContextComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 54–66

```
56 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
57 Если (Context)
59   Объявляет — UObject* ContextOwner = GetOuter();
60   Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(ContextOwner->GetClass());
61   Вызывает check(ScriptClass)
62   Вызывает Context->PushScriptPropertyValues(ScriptClass, ContextOwner)
63   Вызывает Context->Tick(DeltaTime)
64   Вызывает Context->FetchScriptPropertyValues(ScriptClass, ContextOwner)
```

<a id="sym-813050"></a>

## UScriptContextComponent::BeginDestroy

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContextComponent.cpp, строка 68 · function

```
void UScriptContextComponent::BeginDestroy()
```

AST · строки 68–78

```
70 Если (Context)
72   Вызывает Context->Destroy()
73   Операция — delete Context
74   Записывает в Context значение nullptr
77 Вызывает Super::BeginDestroy()
```

<a id="sym-813051"></a>

## UScriptContextComponent::CallScriptFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptContextComponent.cpp, строка 80 · function

```
void UScriptContextComponent::CallScriptFunction(FString FunctionName)
```

AST · строки 80–91

```
82 Если (Context)
84   Объявляет — UObject* ContextOwner = GetOuter();
85   Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(ContextOwner->GetClass());
86   Вызывает check(ScriptClass)
87   Вызывает Context->PushScriptPropertyValues(ScriptClass, ContextOwner)
88   Вызывает Context->CallFunction(FunctionName)
89   Вызывает Context->FetchScriptPropertyValues(ScriptClass, ContextOwner)
```

<a id="sym-813052"></a>

## FScriptObjectReferencer::Init

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.cpp, строка 7 · function

```
void FScriptObjectReferencer::Init()
```

AST · строки 7–11

```
9 Вызывает check(Singleton == NULL)
10 Записывает в Singleton значение new FScriptObjectReferencer()
```

<a id="sym-813053"></a>

## FScriptObjectReferencer::Shutdown

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.cpp, строка 13 · function

```
void FScriptObjectReferencer::Shutdown()
```

AST · строки 13–17

```
15 Операция — delete Singleton
16 Записывает в Singleton значение NULL
```

<a id="sym-813054"></a>

## FScriptObjectReferencer::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.cpp, строка 19 · function

```
FScriptObjectReferencer & FScriptObjectReferencer::Get()
```

Границы Ctags · строки 19–23

```
21 Вызывает check(Singleton)
22 Возвращает *Singleton
```

<a id="sym-813055"></a>

## FScriptObjectReferencer::AddObjectReference

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.cpp, строка 25 · function

```
void FScriptObjectReferencer::AddObjectReference(UObject * Object)
```

Передаёт управление ScriptCreatedObjects.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ScriptCreatedObjects.Add(Object)
```

<a id="sym-813056"></a>

## FScriptObjectReferencer::RemoveObjectReference

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.cpp, строка 30 · function

```
void FScriptObjectReferencer::RemoveObjectReference(UObject * Object)
```

Передаёт управление ScriptCreatedObjects.Remove с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ScriptCreatedObjects.Remove(Object)
```

<a id="sym-813057"></a>

## FScriptObjectReferencer::AddReferencedObjects

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.cpp, строка 35 · function

```
void FScriptObjectReferencer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 35–43

```
37 Вызывает Collector.AllowEliminatingReferences(false)
38 Перебор — for (auto& Object : ScriptCreatedObjects)
40   Вызывает Collector.AddReferencedObject(Object)
42 Вызывает Collector.AllowEliminatingReferences(true)
```

<a id="sym-813058"></a>

## FScriptObjectReferencer::Init

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.h, строка 18 · prototype

```
void FScriptObjectReferencer::Init()
```

[Разбор связанной реализации](symbols-0814.md#sym-813052)

Комментарий исходника

```
Initializes the singleton instance
```

<a id="sym-813059"></a>

## FScriptObjectReferencer::Shutdown

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.h, строка 21 · prototype

```
void FScriptObjectReferencer::Shutdown()
```

[Разбор связанной реализации](symbols-0814.md#sym-813053)

Комментарий исходника

```
Destroys the singleton
```

<a id="sym-813060"></a>

## FScriptObjectReferencer::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.h, строка 24 · prototype

```
FScriptObjectReferencer & FScriptObjectReferencer::Get()
```

[Разбор связанной реализации](symbols-0814.md#sym-813054)

Комментарий исходника

```
Access to the singleton instance
```

<a id="sym-813061"></a>

## FScriptObjectReferencer::AddObjectReference

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.h, строка 31 · prototype

```
void FScriptObjectReferencer::AddObjectReference(UObject * Object)
```

[Разбор связанной реализации](symbols-0814.md#sym-813055)

Комментарий исходника

```
Adds a new object reference

@param Object Object reference
```

<a id="sym-813062"></a>

## FScriptObjectReferencer::RemoveObjectReference

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.h, строка 38 · prototype

```
void FScriptObjectReferencer::RemoveObjectReference(UObject * Object)
```

[Разбор связанной реализации](symbols-0814.md#sym-813056)

Комментарий исходника

```
Removes an existing object reference

@param Object Object reference
```

<a id="sym-813063"></a>

## FScriptObjectReferencer::AddReferencedObjects

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.h, строка 41 · prototype

```
void FScriptObjectReferencer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0814.md#sym-813057)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-813064"></a>

## FScriptObjectReferencer::GetReferencerName

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptObjectReferencer.h, строка 42 · function

```
FString FScriptObjectReferencer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FScriptObjectReferencer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TEXT("FScriptObjectReferencer")
```

<a id="sym-813065"></a>

## FindScriptPropertyHelper

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPlugin.cpp, строка 9 · function

```
FProperty * FindScriptPropertyHelper(UClass * Class,FName PropertyName)
```

AST · строки 9–20

```
11 Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
13   Объявляет — FProperty* Property = *PropertyIt;
14   Если (Property->GetFName() == PropertyName)
16     Возвращает Property
19 Возвращает NULL
```

<a id="sym-813066"></a>

## DEFINE_LOG_CATEGORY

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPlugin.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogScriptPlugin)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-813067"></a>

## FScriptPlugin::StartupModule

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPlugin.cpp, строка 27 · prototype

```
void FScriptPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-813068"></a>

## FScriptPlugin::ShutdownModule

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPlugin.cpp, строка 28 · prototype

```
void FScriptPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0814.md#sym-813070)

<a id="sym-813069"></a>

## IMPLEMENT_MODULE

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPlugin.cpp, строка 31 · function

```
IMPLEMENT_MODULE(FScriptPlugin,ScriptPlugin)
```

Передаёт управление FScriptObjectReferencer::Init без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 31–38

```
36 Вызывает FScriptObjectReferencer::Init()
```

<a id="sym-813070"></a>

## FScriptPlugin::ShutdownModule

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPlugin.cpp, строка 40 · function

```
void FScriptPlugin::ShutdownModule()
```

Передаёт управление FScriptObjectReferencer::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FScriptObjectReferencer::Shutdown()
```

<a id="sym-813071"></a>

## UScriptPluginComponent::UScriptPluginComponent

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPluginComponent.cpp, строка 8 · function

```
UScriptPluginComponent::UScriptPluginComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–17

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в PrimaryComponentTick.bCanEverTick значение true
12 Записывает в bTickInEditor значение false
13 Записывает в bAutoActivate значение true
14 Записывает в bWantsInitializeComponent значение true
16 Записывает в Context значение nullptr
```

<a id="sym-813072"></a>

## UScriptPluginComponent::OnRegister

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPluginComponent.cpp, строка 19 · function

```
void UScriptPluginComponent::OnRegister()
```

AST · строки 19–34

```
21 Вызывает Super::OnRegister()
23 Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(GetClass());
24 Объявляет — UWorld* MyWorld = (ScriptClass ? GetWorld() : nullptr);
25 Если (MyWorld && MyWorld->WorldType != EWorldType::Editor)
27   Записывает в Context значение FScriptContextBase::CreateContext(ScriptClass->SourceCode, ScriptClass, this)
28   Если (!Context || !Context->CanTick())
30     Записывает в bAutoActivate значение false
31     Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-813073"></a>

## UScriptPluginComponent::InitializeComponent

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPluginComponent.cpp, строка 36 · function

```
void UScriptPluginComponent::InitializeComponent()
```

AST · строки 36–46

```
38 Вызывает Super::InitializeComponent()
39 Если (Context)
41   Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(GetClass());
42   Вызывает Context->PushScriptPropertyValues(ScriptClass, this)
43   Вызывает Context->BeginPlay()
44   Вызывает Context->FetchScriptPropertyValues(ScriptClass, this)
```

<a id="sym-813074"></a>

## UScriptPluginComponent::TickComponent

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPluginComponent.cpp, строка 48 · function

```
void UScriptPluginComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 48–58

```
50 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
51 Если (Context)
53   Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(GetClass());
54   Вызывает Context->PushScriptPropertyValues(ScriptClass, this)
55   Вызывает Context->Tick(DeltaTime)
56   Вызывает Context->FetchScriptPropertyValues(ScriptClass, this)
```

<a id="sym-813075"></a>

## UScriptPluginComponent::OnUnregister

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPluginComponent.cpp, строка 60 · function

```
void UScriptPluginComponent::OnUnregister()
```

AST · строки 60–70

```
62 Если (Context)
64   Вызывает Context->Destroy()
65   Операция — delete Context
66   Записывает в Context значение nullptr
69 Вызывает Super::OnUnregister()
```

<a id="sym-813076"></a>

## UScriptPluginComponent::CallScriptFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPluginComponent.cpp, строка 72 · function

```
bool UScriptPluginComponent::CallScriptFunction(FString FunctionName)
```

AST · строки 72–83

```
74 Объявляет — bool bSuccess = false;
75 Если (Context)
77   Объявляет — UScriptBlueprintGeneratedClass* ScriptClass = UScriptBlueprintGeneratedClass::GetScriptGeneratedClass(GetClass());
78   Вызывает Context->PushScriptPropertyValues(ScriptClass, this)
79   Записывает в bSuccess значение Context->CallFunction(FunctionName)
80   Вызывает Context->FetchScriptPropertyValues(ScriptClass, this)
82 Возвращает bSuccess
```

<a id="sym-813077"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptPluginLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScriptPlugin,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-813078"></a>

## AScriptTestActor::AScriptTestActor

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptTestActor.cpp, строка 7 · function

```
AScriptTestActor::AScriptTestActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super( ObjectInitializer )
9 Пустое тело функции.
```

<a id="sym-813079"></a>

## AScriptTestActor::TestFunction

Plugins/ScriptPlugin/Source/ScriptPlugin/Private/ScriptTestActor.cpp, строка 12 · function

```
float AScriptTestActor::TestFunction(float InValue,float InFactor,bool bMultiply)
```

AST · строки 12–22

```
14 Если (bMultiply)
16   Возвращает InValue * InFactor
18 Иначе
20   Возвращает InValue / InFactor
```

<a id="sym-813080"></a>

## IScriptPlugin::Get

Plugins/ScriptPlugin/Source/ScriptPlugin/Public/IScriptPlugin.h, строка 22 · function

```
IScriptPlugin & IScriptPlugin::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked< IScriptPlugin >( "ScriptPlugin" )
```

<a id="sym-813081"></a>

## IScriptPlugin::IsAvailable

Plugins/ScriptPlugin/Source/ScriptPlugin/Public/IScriptPlugin.h, строка 32 · function

```
bool IScriptPlugin::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded( "ScriptPlugin" )
```

<a id="sym-813082"></a>

## UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfo::FWidgetUniqueInvalidatedInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 51 · function

```
UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfo::FWidgetUniqueInvalidatedInfo(Message::FWidgetId InWidgetId,EInvalidateWidgetReason InReason)
```

AST · строки 51–53

```
52 Инициализирует — : WidgetId(InWidgetId), Reason(InReason), Count(1), bRoot(true)
53 Пустое тело функции.
```

<a id="sym-813083"></a>

## UE::SlateInsights::Private::FWidgetUpdateInfo::FWidgetUpdateInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 67 · function

```
UE::SlateInsights::Private::FWidgetUpdateInfo::FWidgetUpdateInfo(Message::FWidgetId InWidgetId,int32 InAffectedCount,double InDuration,EWidgetUpdateFlags InUpdateFlags)
```

AST · строки 67–69

```
68 Инициализирует — : WidgetId(InWidgetId), AffectedCount(InAffectedCount), Count(1), Duration(InDuration), UpdateFlags(InUpdateFlags)
69 Пустое тело функции.
```

<a id="sym-813084"></a>

## UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::SLATE_BEGIN_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 81 · function

```
UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::SLATE_BEGIN_ARGS(FWidgetUniqueInvalidatedInfoRow)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-813085"></a>

## UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::SLATE_END_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 82 · prototype

```
UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-813086"></a>

## UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::Construct

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 87 · function

```
void UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView,TSharedPtr<FWidgetUniqueInvalidatedInfo> InItem,const FText & InWidgetName)
```

AST · строки 87–100

```
92 Записывает в Info значение InItem
93 Записывает в WidgetName значение InWidgetName
95 Вызывает SMultiColumnTableRow<TSharedPtr<FWidgetUniqueInvalidatedInfo>>::Construct( FSuperRowType::FArguments() .Padding(5.0f), OwnerTableView )
```

<a id="sym-813087"></a>

## UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::GenerateWidgetForColumn

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 102 · function

```
TSharedRef<SWidget> UE::SlateInsights::Private::FWidgetUniqueInvalidatedInfoRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 102–140

```
104 Если (ColumnName == ColumnWidgetId)
106   Объявляет — const EVisibility ExpanderArrowVisibility = Info->Investigators.Num() ? EVisibility::Visible : EVisibility::Hidden;
107   Объявляет — const FString TraceAndCallStackTipText = Info->ScriptTrace.IsEmpty() ? Info->Callstack : Info->ScriptTrace + "\n" + Info->Callstack;
109   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .Visibility(ExpanderArrowVisibility) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(WidgetName) .ToolTipText(FText::AsCultureInvariant(TraceAndCallStackTipText)) ]
128 Если (ColumnName == ColumnNumber)
130   Возвращает SNew(STextBlock) .Text(FText::AsNumber(Info->Count))
133 Если (ColumnName == ColumnFlag)
135   Возвращает SNew(SSlateTraceInvalidateWidgetReasonFlags) .Reason(Info->Reason)
139 Возвращает SNullWidget::NullWidget
```

<a id="sym-813088"></a>

## UE::SlateInsights::Private::FWidgetUpdateInfoRow::SLATE_BEGIN_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 146 · function

```
UE::SlateInsights::Private::FWidgetUpdateInfoRow::SLATE_BEGIN_ARGS(FWidgetUpdateInfoRow)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-813089"></a>

## UE::SlateInsights::Private::FWidgetUpdateInfoRow::SLATE_END_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 147 · prototype

```
UE::SlateInsights::Private::FWidgetUpdateInfoRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-813090"></a>

## UE::SlateInsights::Private::FWidgetUpdateInfoRow::Construct

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 152 · function

```
void UE::SlateInsights::Private::FWidgetUpdateInfoRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<FWidgetUpdateInfo> InItem,const FText & InWidgetName)
```

AST · строки 152–160

```
157 Записывает в Info значение InItem
158 Записывает в WidgetName значение InWidgetName
159 Вызывает SMultiColumnTableRow<TSharedPtr<FWidgetUpdateInfo>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-813091"></a>

## UE::SlateInsights::Private::FWidgetUpdateInfoRow::GenerateWidgetForColumn

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 162 · function

```
TSharedRef<SWidget> UE::SlateInsights::Private::FWidgetUpdateInfoRow::GenerateWidgetForColumn(const FName & Column)
```

AST · строки 162–191

```
164 Если (Column == ColumnWidgetId)
166   Возвращает SNew(STextBlock) .Text(WidgetName)
169 Иначе
169   Если (Column == ColumnNumber)
171     Возвращает SNew(STextBlock) .Text(FText::AsNumber(Info->Count))
174   Иначе
174     Если (Column == ColumnAffectedCount)
176       Возвращает SNew(STextBlock) .Text(FText::AsNumber(Info->AffectedCount))
179     Иначе
179       Если (Column == ColumnDuration)
181         Возвращает SNew(STextBlock) .Text(FText::FromString(UE::Insights::FormatTimeAuto(Info->Duration)))
184       Иначе
184         Если (Column == ColumnFlag)
186           Возвращает SNew(SSlateTraceWidgetUpdateFlags) .UpdateFlags(Info->UpdateFlags)
190 Возвращает SNullWidget::NullWidget
```

<a id="sym-813092"></a>

## UE::SlateInsights::Private::GetWidgetName

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 194 · function

```
FText UE::SlateInsights::Private::GetWidgetName(const TraceServices::IAnalysisSession * AnalysisSession,Message::FWidgetId WidgetId)
```

AST · строки 194–210

```
196 Если (AnalysisSession)
198   Объявляет — const FSlateProvider* SlateProvider = AnalysisSession->ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
199   Если (SlateProvider)
201     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
203     Если (const Message::FWidgetInfo* WidgetInfo = SlateProvider->FindWidget(WidgetId))
205       Возвращает FText::FromString(WidgetInfo->DebugInfo)
209 Возвращает FText::GetEmpty()
```

<a id="sym-813093"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::SLATE_BEGIN_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 216 · function

```
UE::SlateInsights::Private::SSlateWidgetSearch::SLATE_BEGIN_ARGS(SSlateWidgetSearch)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-813094"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::SLATE_END_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 217 · function

```
UE::SlateInsights::Private::SSlateWidgetSearch::SLATE_END_ARGS()
```

Границы Ctags · строки 217–272

```
221 Записывает в NumericInterface значение MakeUnique<TDefaultNumericTypeInterface<uint64>>()
223 Объявляет — TSharedRef<SGridPanel> GridPanel = SNew(SGridPanel) .FillColumn(1, 1.0f);
226 Объявляет — int32 SlotCount = 0;
227 Объявляет — auto BuildLabelAndValue = [GridPanel, &SlotCount](const FText& Label, TSharedPtr<STextBlock>& ValueWidget) { GridPanel->AddSlot(0, SlotCount) [ SNew(STextBlock) .Text(Label) ]; GridPanel->AddSlot(1, SlotCount) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ValueWidget, STextBlock) ]; ++SlotCount; };
244 Вызывает BuildLabelAndValue(LOCTEXT("WidgetID", "Widget ID"), WidgetIdWidget)
245 Вызывает BuildLabelAndValue(LOCTEXT("Path", "Path"), PathWidget)
246 Вызывает BuildLabelAndValue(LOCTEXT("DebugInfo", "Debug Info"), DebugInfoWidget)
247 Вызывает BuildLabelAndValue(LOCTEXT("CreatedTime", "Created Time"), CreatedTimeWidget)
248 Вызывает BuildLabelAndValue(LOCTEXT("DestroyedTime", "Destroyed Time"), DestroyedTimeWidget)
251 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 4.f)) [ SAssignNew(SearchBoxWidget, SSearchBox) .HintText(LOCTEXT("WidgetSearchBoxHint", "Search Widget ID")) .OnTextChanged(this, &SSlateWidgetSearch::HandleSearchBox_OnTextChanged) .IsEnabled(this, &SSlateWidgetSearch::HandleSearchBox_IsEnabled) .ToolTipText(LOCTEXT("FilterSearchHint", "Type a Widget ID here to search for the widget")) ] + SVerticalBox::Slot() .AutoHeight() [ GridPanel ] ]
```

<a id="sym-813095"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::SLATE_END_ARGS::__anonb80c28de0102

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 228 · function

```
UE::SlateInsights::Private::SSlateWidgetSearch::SLATE_END_ARGS::__anonb80c28de0102(const FText& Label, TSharedPtr<STextBlock>& ValueWidget)
```

Лямбда AST · строки 228–242

```
227 Захват лямбды — [GridPanel, &SlotCount]
229 Операция — GridPanel->AddSlot(0, SlotCount) [ SNew(STextBlock) .Text(Label) ]
235 Операция — GridPanel->AddSlot(1, SlotCount) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ValueWidget, STextBlock) ]
241 Операция — ++SlotCount
```

<a id="sym-813096"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::SetSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 274 · function

```
void UE::SlateInsights::Private::SSlateWidgetSearch::SetSession(const TraceServices::IAnalysisSession * InAnalysisSession)
```

AST · строки 274–278

```
276 Записывает в AnalysisSession значение InAnalysisSession
277 Вызывает Search()
```

<a id="sym-813097"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::HandleSearchBox_IsEnabled

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 280 · function

```
bool UE::SlateInsights::Private::SSlateWidgetSearch::HandleSearchBox_IsEnabled() const
```

Результат определяет оператор != для левого операнда AnalysisSession и правого операнда nullptr.

AST · строки 280–283

```
282 Возвращает AnalysisSession != nullptr
```

<a id="sym-813098"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::HandleSearchBox_OnTextChanged

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 285 · function

```
void UE::SlateInsights::Private::SSlateWidgetSearch::HandleSearchBox_OnTextChanged(const FText & InText)
```

AST · строки 285–307

```
287 Если (InText.IsEmptyOrWhitespace())
289   Записывает в WidgetId значение 0
290   Вызывает Search()
291   Вызывает SearchBoxWidget->SetError(FText::GetEmpty())
293 Иначе
295   Объявляет — TOptional<uint64> Result = NumericInterface->FromString(InText.ToString(), WidgetId);
296   Если (Result.IsSet())
298     Записывает в WidgetId значение Result.GetValue()
299     Вызывает Search()
300     Вызывает SearchBoxWidget->SetError(FText::GetEmpty())
302   Иначе
304     Вызывает SearchBoxWidget->SetError(LOCTEXT("NotAValidId", "Not a valid Widget Id. Widget Ids are numbers."))
```

<a id="sym-813099"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::Search

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 309 · function

```
void UE::SlateInsights::Private::SSlateWidgetSearch::Search(Message::FWidgetId WidgetToSearch)
```

AST · строки 309–317

```
311 Если (WidgetToSearch.GetValue() != WidgetId)
313   Записывает в WidgetId значение WidgetToSearch.GetValue()
314   Вызывает Search()
315   Вызывает SearchBoxWidget->SetError(FText::GetEmpty())
```

<a id="sym-813100"></a>

## UE::SlateInsights::Private::SSlateWidgetSearch::Search

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 319 · function

```
void UE::SlateInsights::Private::SSlateWidgetSearch::Search()
```

AST · строки 319–353

```
321 Объявляет — bool bClearText = true;
322 Если (AnalysisSession && PathWidget && WidgetId != 0)
324   Объявляет — const FSlateProvider* SlateProvider = AnalysisSession->ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
325   Если (SlateProvider)
327     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
329     Если (const Message::FWidgetInfo* WidgetInfo = SlateProvider->FindWidget(WidgetId))
331       Записывает в bClearText значение false
333       Вызывает WidgetIdWidget->SetText(FText::FromString(NumericInterface->ToString(WidgetInfo->WidgetId.GetValue())))
334       Вызывает PathWidget->SetText(FText::FromString(WidgetInfo->Path))
335       Вызывает DebugInfoWidget->SetText(FText::FromString(WidgetInfo->DebugInfo))
337       Объявляет — const double StartTime = SlateProvider->GetWidgetTimeline().GetEventStartTime(WidgetInfo->EventIndex);
338       Вызывает CreatedTimeWidget->SetText(FText::FromString(UE::Insights::FormatTime(StartTime, UE::Insights::FTimeValue::Millisecond)))
339       Объявляет — const double EndTime = SlateProvider->GetWidgetTimeline().GetEventEndTime(WidgetInfo->EventIndex);
340       Вызывает DestroyedTimeWidget->SetText(FText::FromString(UE::Insights::FormatTime(EndTime, UE::Insights::FTimeValue::Millisecond)))
345 Если (bClearText)
347   Вызывает WidgetIdWidget->SetText(FText::GetEmpty())
348   Вызывает PathWidget->SetText(FText::GetEmpty())
349   Вызывает DebugInfoWidget->SetText(FText::GetEmpty())
350   Вызывает CreatedTimeWidget->SetText(FText::GetEmpty())
351   Вызывает DestroyedTimeWidget->SetText(FText::GetEmpty())
```

<a id="sym-813101"></a>

## UE::SlateInsights::SSlateFrameSchematicView::Construct

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 368 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::Construct(const FArguments & InArgs)
```

AST · строки 368–532

```
370 Записывает в StartTime значение -1.0
371 Записывает в EndTime значение -1.0
373 Записывает в WidgetUpdateSortColumn значение FName()
374 Записывает в bWidgetUpdateSortAscending значение false
376 Записывает в TimingViewSession значение nullptr
378 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.0f)) [ SAssignNew(ExpandableSearchBox, SExpandableArea) .InitiallyCollapsed(true) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("SearchWidget", "Search Widget")) ] .BodyContent() [ SAssignNew(WidgetSearchBox, Private::SSlateWidgetSearch) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.0f)) [ SNew(SHeader) [ SNew(STextBlock) .Text(LOCTEXT("Invalidation_Title", "Invalidation")) ] ] + SVerticalBox::Slot() .FillHeight(0.5f) [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(InvalidationSummary, STextBlock) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(WidgetInvalidateInfoListView, STreeView<TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>>) .TreeItemsSource(&WidgetInvalidationInfos) .OnGenerateRow(this, &SSlateFrameSchematicView::HandleUniqueInvalidatedMakeTreeRowWidget) .OnGetChildren(this, &SSlateFrameSchematicView::HandleUniqueInvalidatedChildrenForInfo) .OnItemToString_Debug(this, &SSlateFrameSchematicView::HandleWidgetInvalidateListToStringDebug) .OnContextMenuOpening(this, &SSlateFrameSchematicView::HandleWidgetInvalidateListContextMenu) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(Private::ColumnWidgetId) .DefaultLabel(LOCTEXT("WidgetColumn", "Widget")) .FillWidth(1.f) .HAlignCell(EHorizontalAlignment::HAlign_Left) + SHeaderRow::Column(Private::ColumnNumber) .DefaultLabel(LOCTEXT("AmountColumn", "Amount")) .FillSized(50.f) .HAlignCell(EHorizontalAlignment::HAlign_Right) + SHeaderRow::Column(Private::ColumnFlag) .DefaultLabel(LOCTEXT("ReasonColumn", "Reason")) .FixedWidth(95.f) .HAlignCell(EHorizontalAlignment::HAlign_Right) ) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.0f)) [ SNew(SHeader) [ SNew(STextBlock) .Text(LOCTEXT("Update_Title", "Update")) ] ] + SVerticalBox::Slot() .FillHeight(0.5f) [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(UpdateSummary, STextBlock) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(WidgetUpdateInfoListView, SListView<TSharedPtr<Private::FWidgetUpdateInfo>>) .ScrollbarVisibility(EVisibility::Visible) .ListItemsSource(&WidgetUpdateInfos) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &SSlateFrameSchematicView::HandleWidgetUpdateInfoGenerateWidget) .OnContextMenuOpening(this, &SSlateFrameSchematicView::HandleWidgetUpdateInfoContextMenu) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(Private::ColumnWidgetId) .DefaultLabel(LOCTEXT("WidgetColumn", "Widget")) .HAlignCell(EHorizontalAlignment::HAlign_Left) .FillWidth(1.f) .SortMode(this, &SSlateFrameSchematicView::HandleWidgetUpdateGetSortMode, Private::ColumnWidgetId) .OnSort(this, &SSlateFrameSchematicView::HandleWidgetUpdateInfoSort) + SHeaderRow::Column(Private::ColumnAffectedCount) .DefaultLabel(LOCTEXT("AffectedColumn", "Affected")) .FillSized(50.f) .HAlignCell(EHorizontalAlignment::HAlign_Right) .SortMode(this, &SSlateFrameSchematicView::HandleWidgetUpdateGetSortMode, Private::ColumnAffectedCount) .OnSort(this, &SSlateFrameSchematicView::HandleWidgetUpdateInfoSort) + SHeaderRow::Column(Private::ColumnDuration) .DefaultLabel(LOCTEXT("Duration", "Duration")) .FillSized(75.f) .HAlignCell(EHorizontalAlignment::HAlign_Right) .SortMode(this, &SSlateFrameSchematicView::HandleWidgetUpdateGetSortMode, Private::ColumnDuration) .OnSort(this, &SSlateFrameSchematicView::HandleWidgetUpdateInfoSort) + SHeaderRow::Column(Private::ColumnNumber) .DefaultLabel(LOCTEXT("AmountColumn", "Amount")) .FillSized(50.f) .HAlignCell(EHorizontalAlignment::HAlign_Right) + SHeaderRow::Column(Private::ColumnFlag) .DefaultLabel(LOCTEXT("UpdateFlagColumn", "Update")) .FixedWidth(95.f) .HAlignCell(EHorizontalAlignment::HAlign_Right) ) ] ] ] ]
529 Вызывает WidgetSearchBox->SetSession(AnalysisSession)
531 Вызывает RefreshNodes()
```

<a id="sym-813102"></a>

## UE::SlateInsights::SSlateFrameSchematicView::~SSlateFrameSchematicView

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 534 · function

```
UE::SlateInsights::SSlateFrameSchematicView::~SSlateFrameSchematicView()
```

AST · строки 534–541

```
536 Если (TimingViewSession)
538   Вызывает TimingViewSession->OnTimeMarkerChanged().RemoveAll(this)
539   Вызывает TimingViewSession->OnSelectionChanged().RemoveAll(this)
```

<a id="sym-813103"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SetSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 543 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::SetSession(UE::Insights::Timing::ITimingViewSession * InTimingViewSession,const TraceServices::IAnalysisSession * InAnalysisSession)
```

AST · строки 543–569

```
545 Если (TimingViewSession)
547   Вызывает TimingViewSession->OnTimeMarkerChanged().RemoveAll(this)
548   Вызывает TimingViewSession->OnSelectionChanged().RemoveAll(this)
549   Вызывает TimingViewSession->OnSelectedEventChanged().RemoveAll(this)
552 Записывает в TimingViewSession значение InTimingViewSession
553 Записывает в AnalysisSession значение InAnalysisSession
555 Если (InTimingViewSession)
558   Вызывает InTimingViewSession->OnTimeMarkerChanged().AddSP(this, &SSlateFrameSchematicView::HandleTimeMarkerChanged)
559   Вызывает InTimingViewSession->OnSelectionChanged().AddSP(this, &SSlateFrameSchematicView::HandleSelectionChanged)
560   Вызывает TimingViewSession->OnSelectedEventChanged().AddSP(this, &SSlateFrameSchematicView::HandleSelectionEventChanged)
563 Если (WidgetSearchBox)
565   Вызывает WidgetSearchBox->SetSession(InAnalysisSession)
568 Вызывает RefreshNodes()
```

<a id="sym-813104"></a>

## UE::SlateInsights::SSlateFrameSchematicView::IsSessionSet

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 571 · function

```
bool UE::SlateInsights::SSlateFrameSchematicView::IsSessionSet() const
```

Результат определяет оператор != для левого операнда TimingViewSession и правого операнда nullptr.

AST · строки 571–574

```
573 Возвращает TimingViewSession != nullptr
```

<a id="sym-813105"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedMakeTreeRowWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 576 · function

```
TSharedRef<ITableRow> UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedMakeTreeRowWidget(TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 576–582

```
578 Возвращает SNew(Private::FWidgetUniqueInvalidatedInfoRow, OwnerTable, InInfo, Private::GetWidgetName(AnalysisSession, InInfo->WidgetId))
```

<a id="sym-813106"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedChildrenForInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 584 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedChildrenForInfo(TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> InInfo,TArray<TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>> & OutChildren)
```

Выполняет присваивание OutChildren из InInfo->Investigators. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 584–587

```
586 Записывает в OutChildren значение InInfo->Investigators
```

<a id="sym-813107"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoGenerateWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 589 · function

```
TSharedRef<ITableRow> UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoGenerateWidget(TSharedPtr<Private::FWidgetUpdateInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 589–595

```
591 Возвращает SNew(Private::FWidgetUpdateInfoRow, OwnerTable, Item, Private::GetWidgetName(AnalysisSession, Item->WidgetId))
```

<a id="sym-813108"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 597 · function

```
TSharedPtr<SWidget> UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoContextMenu()
```

AST · строки 597–612

```
599 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
600 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
602 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SearchWidget", "Search Widget"), LOCTEXT("SearchWidgetTooltip", "Search for this widget in the 'Search Widget' tool."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSlateFrameSchematicView::HandleWidgetUpdateInfoSearchWidget), FCanExecuteAction::CreateSP(this, &SSlateFrameSchematicView::CanWidgetUpdateInfoSearchWidget) ))
611 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-813109"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetUpdateInfoSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 614 · function

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetUpdateInfoSearchWidget() const
```

AST · строки 614–617

```
616 Возвращает WidgetUpdateInfoListView->GetSelectedItems().Num() == 1
```

<a id="sym-813110"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 619 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSearchWidget()
```

AST · строки 619–636

```
621 Если (WidgetSearchBox != nullptr && ExpandableSearchBox != nullptr)
623   Объявляет — TArray<TSharedPtr<Private::FWidgetUpdateInfo>> SelectedItems = WidgetUpdateInfoListView->GetSelectedItems();
624   Если (SelectedItems.Num() != 1)
626     Завершает вызов без значения
629   Объявляет — TSharedPtr<Private::FWidgetUpdateInfo> SelectedItem = SelectedItems.Last();
630   Если (SelectedItem)
632     Вызывает WidgetSearchBox->Search(SelectedItem->WidgetId)
633     Вызывает ExpandableSearchBox->SetExpanded(true)
```

<a id="sym-813111"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSort

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 638 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

AST · строки 638–650

```
640 Если (WidgetUpdateSortColumn == ColumnId)
642   Записывает в bWidgetUpdateSortAscending значение !bWidgetUpdateSortAscending
644 Иначе
646   Записывает в bWidgetUpdateSortAscending значение true
648 Записывает в WidgetUpdateSortColumn значение ColumnId
649 Вызывает SortWidgetUpdateInfos()
```

<a id="sym-813112"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateGetSortMode

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 652 · function

```
EColumnSortMode::Type UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateGetSortMode(FName ColumnId) const
```

AST · строки 652–657

```
654 Возвращает WidgetUpdateSortColumn == ColumnId ? (bWidgetUpdateSortAscending? EColumnSortMode::Ascending : EColumnSortMode::Descending) : EColumnSortMode::None
```

<a id="sym-813113"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleTimeMarkerChanged

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 659 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

AST · строки 659–668

```
661 Если (!FMath::IsNearlyEqual(StartTime, InTimeMarker) && !FMath::IsNearlyEqual(EndTime, InTimeMarker))
663   Записывает в StartTime значение InTimeMarker
664   Записывает в EndTime значение InTimeMarker
666   Вызывает RefreshNodes()
```

<a id="sym-813114"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionChanged

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 670 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

AST · строки 670–679

```
672 Если (!FMath::IsNearlyEqual(StartTime, InStartTime) && !FMath::IsNearlyEqual(EndTime, InEndTime))
674   Записывает в StartTime значение InStartTime
675   Записывает в EndTime значение InEndTime
677   Вызывает RefreshNodes()
```

<a id="sym-813115"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionEventChanged

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 681 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionEventChanged(const TSharedPtr<const ITimingEvent> InEvent)
```

AST · строки 681–695

```
683 Если (InEvent)
685   Объявляет — const double EventStartTime = InEvent->GetStartTime();
686   Объявляет — const double EventEndTime = InEvent->GetEndTime();
687   Если (!FMath::IsNearlyEqual(StartTime, EventStartTime) && !FMath::IsNearlyEqual(EndTime, EventEndTime))
689     Записывает в StartTime значение EventStartTime
690     Записывает в EndTime значение EventEndTime
692     Вызывает RefreshNodes()
```

<a id="sym-813116"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 697 · function

```
TSharedPtr<SWidget> UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListContextMenu()
```

AST · строки 697–730

```
699 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
700 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
702 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SearchWidget", "Search Widget"), LOCTEXT("SearchWidgetTooltip", "Search for this widget in the 'Search Widget' tool."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSlateFrameSchematicView::HandleWidgetInvalidateListSearchWidget), FCanExecuteAction::CreateSP(this, &SSlateFrameSchematicView::CanWidgetInvalidateListSearchWidget) ))
711 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GotoRootInvalidationWidget", "Go to root widget(s)"), LOCTEXT("GotoRootInvalidationWidgetTooltip", "Go to child widget that caused invalidation. Stops early if multiple widgets caused invalidation."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSlateFrameSchematicView::HandleWidgetInvalidateListGotoRootWidget), FCanExecuteAction::CreateSP(this, &SSlateFrameSchematicView::CanWidgetInvalidateListGotoRootWidget) ))
720 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ViewScriptAndCallStack", "View script and call stack"), LOCTEXT("ViewScriptAndCallStackTooltip", "Open a window containing the script stack and the call stack. Script stack may be empty."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSlateFrameSchematicView::HandleWidgetInvalidateListViewScriptAndCallStack), FCanExecuteAction::CreateSP(this, &SSlateFrameSchematicView::CanWidgetInvalidateListViewScriptAndCallStack) ))
729 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-813117"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListToStringDebug

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 732 · function

```
FString UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListToStringDebug(TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> InInfo)
```

AST · строки 732–735

```
734 Возвращает Private::GetWidgetName(AnalysisSession, InInfo->WidgetId).ToString()
```

<a id="sym-813118"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 738 · function

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListSearchWidget() const
```

AST · строки 738–741

```
740 Возвращает WidgetInvalidateInfoListView->GetSelectedItems().Num() == 1
```

<a id="sym-813119"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 743 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListSearchWidget()
```

AST · строки 743–760

```
745 Если (WidgetSearchBox != nullptr && ExpandableSearchBox != nullptr)
747   Объявляет — TArray<TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>> SelectedItems = WidgetInvalidateInfoListView->GetSelectedItems();
748   Если (SelectedItems.Num() != 1)
750     Завершает вызов без значения
753   Объявляет — TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> SelectedItem = SelectedItems.Last();
754   Если (SelectedItem)
756     Вызывает WidgetSearchBox->Search(SelectedItem->WidgetId)
757     Вызывает ExpandableSearchBox->SetExpanded(true)
```

<a id="sym-813120"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListGotoRootWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 762 · function

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListGotoRootWidget() const
```

AST · строки 762–765

```
764 Возвращает WidgetInvalidateInfoListView->GetSelectedItems().Num() == 1
```

<a id="sym-813121"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListGotoRootWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 767 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListGotoRootWidget()
```

AST · строки 767–791

```
769 Объявляет — TArray<TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>> SelectedItems = WidgetInvalidateInfoListView->GetSelectedItems();
770 Если (SelectedItems.Num() != 1)
772   Завершает вызов без значения
775 Объявляет — TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> SelectedItem = SelectedItems.Last();
777 Объявляет — bool bExpandedItem = false;
778 Цикл с условием — while (SelectedItem->Investigators.Num() == 1)
780   Вызывает WidgetInvalidateInfoListView->SetItemExpansion(SelectedItem, true /** InShouldExpandItem */)
781   Записывает в SelectedItem значение SelectedItem->Investigators.Last()
782   Записывает в bExpandedItem значение true
785 Если (bExpandedItem)
787   Вызывает WidgetInvalidateInfoListView->ClearSelection()
788   Вызывает WidgetInvalidateInfoListView->SetItemSelection(SelectedItem, true, ESelectInfo::Direct)
789   Вызывает WidgetInvalidateInfoListView->RequestNavigateToItem(SelectedItem)
```

<a id="sym-813122"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListViewScriptAndCallStack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 793 · function

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListViewScriptAndCallStack() const
```

AST · строки 793–802

```
795 Если (WidgetInvalidateInfoListView->GetSelectedItems().Num() == 1)
797   Объявляет — TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> SelectedItem = WidgetInvalidateInfoListView->GetSelectedItems().Last();
798   Возвращает !SelectedItem->Callstack.IsEmpty()
801 Возвращает false
```

<a id="sym-813123"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListViewScriptAndCallStack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 804 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListViewScriptAndCallStack()
```

AST · строки 804–839

```
806 Если (WidgetInvalidateInfoListView->GetSelectedItems().Num() == 1)
808   Объявляет — TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> Info = WidgetInvalidateInfoListView->GetSelectedItems().Last();
809   Объявляет — const FString TraceAndCallStackTipText = Info->ScriptTrace.IsEmpty() ? Info->Callstack : Info->ScriptTrace + "\n" + Info->Callstack;
810   Объявляет — const FText WidgetName = Private::GetWidgetName(AnalysisSession, Info->WidgetId);
813   Объявляет — TSharedRef< SWindow > ViewScriptAndCallstackWindow = SNew(SWindow) .Title(WidgetName) .ClientSize(FVector2D(1200, 600)) .ActivationPolicy(EWindowActivationPolicy::Never) .IsInitiallyMaximized(false) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .OnMouseDoubleClick(this, &SSlateFrameSchematicView::OnMouseButtonDoubleClick) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ScriptAndCallStackTextBox, SMultiLineEditableTextBox) .Style(FSlateInsightsStyle::Get(), "Callstack.TextBox") .Text(FText::AsCultureInvariant(TraceAndCallStackTipText)) .SelectWordOnMouseDoubleClick(false) ] ] ];
837   Вызывает FSlateApplication::Get().AddModalWindow(ViewScriptAndCallstackWindow, FSlateApplication::Get().GetActiveModalWindow())
```

<a id="sym-813124"></a>

## UE::SlateInsights::ExtractFilepathAndLineNumber

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 841 · function

```
bool UE::SlateInsights::ExtractFilepathAndLineNumber(FString & PotentialFilePath,int32 & LineNumber)
```

AST · строки 841–861

```
844 Ветка препроцессора — #if PLATFORM_WINDOWS
845   Объявляет — const FRegexPattern SourceCodeRegexPattern(TEXT("([a-zA-Z]:/[^:\\n\\r()]+(h|cpp)):([0-9]+)"));
846   Объявляет — const int32 LineNumberCaptureGroupID = 3;
847   Ветка препроцессора — #else
848     Объявляет — const FRegexPattern SourceCodeRegexPattern(TEXT("((//([^:/\\n]+[/])*)([^/]+)(h|cpp)):([0-9]+))"));
849     Объявляет — const int32 LineNumberCaptureGroupID = 6;
852 Объявляет — FRegexMatcher SourceCodeRegexMatcher(SourceCodeRegexPattern, PotentialFilePath);
853 Если (SourceCodeRegexMatcher.FindNext())
855   Записывает в PotentialFilePath значение SourceCodeRegexMatcher.GetCaptureGroup(1)
856   Записывает в LineNumber значение FCString::Strtoi(*SourceCodeRegexMatcher.GetCaptureGroup(LineNumberCaptureGroupID), nullptr, 10)
857   Возвращает true
860 Возвращает false
```

<a id="sym-813125"></a>

## UE::SlateInsights::SSlateFrameSchematicView::OnMouseButtonDoubleClick

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 863 · function

```
FReply UE::SlateInsights::SSlateFrameSchematicView::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 863–894

```
865 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
868   Объявляет — FString PotentialCodeFilePath;
869   Если (ScriptAndCallStackTextBox)
871     Вызывает ScriptAndCallStackTextBox->GetCurrentTextLine(PotentialCodeFilePath)
873     Объявляет — int32 LeftBrace = INDEX_NONE;
874     Объявляет — int32 RightBrace = INDEX_NONE;
875     Если (PotentialCodeFilePath.FindChar('[', LeftBrace) && PotentialCodeFilePath.FindChar(']', RightBrace))
877       Вызывает PotentialCodeFilePath.MidInline(LeftBrace + 1, RightBrace - LeftBrace - 1)
880       Объявляет — int32 LineNumber = 0;
881       Записывает в PotentialCodeFilePath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*PotentialCodeFilePath)
882       Если (ExtractFilepathAndLineNumber(PotentialCodeFilePath, LineNumber) && PotentialCodeFilePath.Len() && IFileManager::Get().FileSize(*PotentialCodeFilePath) != INDEX_NONE)
884         Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
885         Вызывает SourceCodeAccessModule.GetAccessor().OpenFileAtLine(PotentialCodeFilePath, LineNumber)
888       Возвращает FReply::Handled()
893 Возвращает FReply::Unhandled()
```

<a id="sym-813126"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 896 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes()
```

AST · строки 896–951

```
898 Вызывает WidgetInvalidationInfos.Reset()
899 Вызывает WidgetUpdateInfos.Reset()
901 Если (TimingViewSession && AnalysisSession)
903   Если (StartTime <= EndTime && EndTime >= 0.0)
905     Объявляет — const FSlateProvider* SlateProvider = AnalysisSession->ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
906     Если (SlateProvider)
908       Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
910       Если (FMath::IsNearlyEqual(StartTime, EndTime))
913         Объявляет — const FSlateProvider::FApplicationTickedTimeline& ApplicationTimeline = SlateProvider->GetApplicationTickedTimeline();
914         Объявляет — FSlateProvider::TScopedEnumerateOutsideRange<FSlateProvider::FApplicationTickedTimeline> ScopedRange(ApplicationTimeline);
916         Вызывает ApplicationTimeline.EnumerateEvents(StartTime, EndTime, [this](double EventStartTime, double EventEndTime, uint32 /*Depth*/, const Message::FApplicationTickedMessage& Message) { this->StartTime = FMath::Min(StartTime, EventStartTime); this->EndTime = FMath::Max(EndTime, EventEndTime+Message.DeltaTime); return TraceServices::EEventEnumerate::Continue; })
925       Вызывает RefreshNodes_Invalidation(SlateProvider)
926       Вызывает RefreshNodes_Update(SlateProvider)
928     Иначе
930       Объявляет — FText InvalidText = LOCTEXT("Summary_NoSession", "No session selected");
931       Вызывает InvalidationSummary->SetText(InvalidText)
932       Вызывает UpdateSummary->SetText(InvalidText)
935   Иначе
937     Объявляет — FText InvalidText = LOCTEXT("Summary_NoSelection", "No frame selected");
938     Вызывает InvalidationSummary->SetText(InvalidText)
939     Вызывает UpdateSummary->SetText(InvalidText)
942 Иначе
944   Объявляет — FText InvalidText = LOCTEXT("Summary_NoSession", "No session selected");
945   Вызывает InvalidationSummary->SetText(InvalidText)
946   Вызывает UpdateSummary->SetText(InvalidText)
949 Вызывает WidgetInvalidateInfoListView->RebuildList()
950 Вызывает WidgetUpdateInfoListView->RebuildList()
```

<a id="sym-813127"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes::__anonb80c28de0202

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 918 · function

```
UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes::__anonb80c28de0202(double EventStartTime, double EventEndTime, uint32 , const Message::FApplicationTickedMessage& Message)
```

Лямбда AST · строки 918–922

```
917 Захват лямбды — [this]
919 Записывает в this->StartTime значение FMath::Min(StartTime, EventStartTime)
920 Записывает в this->EndTime значение FMath::Max(EndTime, EventEndTime+Message.DeltaTime)
921 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-813128"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Invalidation

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 953 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Invalidation(const FSlateProvider * SlateProvider)
```

AST · строки 953–1015

```
955 Объявляет — TMap<Message::FWidgetId, TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>> InvalidationMap;
958 Объявляет — const FSlateProvider::FWidgetInvalidatedTimeline& InvalidatedTimeline = SlateProvider->GetWidgetInvalidatedTimeline();
959 Вызывает InvalidatedTimeline.EnumerateEvents(StartTime, EndTime, [&InvalidationMap, &SlateProvider](double EventStartTime, double EventEndTime, uint32 /*Depth*/, const Message::FWidgetInvalidatedMessage& Message) { TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> WidgetInfo; TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> InvestigatorInfo; if (TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>* FoundInfo = InvalidationMap.Find(Message.WidgetId)) { WidgetInfo = *FoundInfo; WidgetInfo->Reason |= Message.InvalidationReason; ++WidgetInfo->Count; } else { WidgetInfo = MakeShared<Private::FWidgetUniqueInvalidatedInfo>(Message.WidgetId, Message.InvalidationReason); InvalidationMap.Add(Message.WidgetId, WidgetInfo); } if (Message.InvestigatorId) { if (TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>* FoundInfo = InvalidationMap.Find(Message.InvestigatorId)) { InvestigatorInfo = *FoundInfo; } else { InvestigatorInfo = MakeShared<Private::FWidgetUniqueInvalidatedInfo>(Message.InvestigatorId, EInvalidateWidgetReason::None); InvalidationMap.Add(Message.InvestigatorId, InvestigatorInfo); } InvestigatorInfo->bRoot = false; WidgetInfo->Investigators.AddUnique(InvestigatorInfo); } if (!Message.ScriptTrace.IsEmpty()) { WidgetInfo->ScriptTrace = Message.ScriptTrace; } const FString* Callstack = SlateProvider->FindInvalidationCallstack(Message.SourceCycle); if (Callstack) { WidgetInfo->Callstack = *Callstack; } return TraceServices::EEventEnumerate::Continue; })
1006 Перебор — for (const auto& Itt : InvalidationMap)
1008   Объявляет — const TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>& Info = Itt.Value;
1009   Если (Info->bRoot)
1011     Вызывает WidgetInvalidationInfos.Add(Info)
1014 Вызывает InvalidationSummary->SetText(FText::Format(LOCTEXT("InvalidationSummary_Formated", "{0} widgets invalidated."), FText::AsNumber(WidgetInvalidationInfos.Num())))
```

<a id="sym-813129"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Invalidation::__anonb80c28de0302

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 961 · function

```
UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Invalidation::__anonb80c28de0302(double EventStartTime, double EventEndTime, uint32 , const Message::FWidgetInvalidatedMessage& Message)
```

Лямбда AST · строки 961–1004

```
960 Захват лямбды — [&InvalidationMap, &SlateProvider]
962 Объявляет — TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> WidgetInfo;
963 Объявляет — TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> InvestigatorInfo;
965 Если (TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>* FoundInfo = InvalidationMap.Find(Message.WidgetId))
967   Записывает в WidgetInfo значение *FoundInfo
968   Обновляет WidgetInfo->Reason операцией |= с Message.InvalidationReason
969   Операция — ++WidgetInfo->Count
971 Иначе
973   Записывает в WidgetInfo значение MakeShared<Private::FWidgetUniqueInvalidatedInfo>(Message.WidgetId, Message.InvalidationReason)
974   Вызывает InvalidationMap.Add(Message.WidgetId, WidgetInfo)
977 Если (Message.InvestigatorId)
979   Если (TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>* FoundInfo = InvalidationMap.Find(Message.InvestigatorId))
981     Записывает в InvestigatorInfo значение *FoundInfo
983   Иначе
985     Записывает в InvestigatorInfo значение MakeShared<Private::FWidgetUniqueInvalidatedInfo>(Message.InvestigatorId, EInvalidateWidgetReason::None)
986     Вызывает InvalidationMap.Add(Message.InvestigatorId, InvestigatorInfo)
988   Записывает в InvestigatorInfo->bRoot значение false
989   Вызывает WidgetInfo->Investigators.AddUnique(InvestigatorInfo)
992 Если (!Message.ScriptTrace.IsEmpty())
994   Записывает в WidgetInfo->ScriptTrace значение Message.ScriptTrace
997 Объявляет — const FString* Callstack = SlateProvider->FindInvalidationCallstack(Message.SourceCycle);
998 Если (Callstack)
1000   Записывает в WidgetInfo->Callstack значение *Callstack
1003 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-813130"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Update

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1017 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Update(const FSlateProvider * SlateProvider)
```

AST · строки 1017–1052

```
1019 Объявляет — TMap<Message::FWidgetId, TSharedPtr<Private::FWidgetUpdateInfo>> WidgetUpdateInfosMap;
1020 Объявляет — const FSlateProvider::FWidgetUpdatedTimeline& UpdatedTimeline = SlateProvider->GetWidgetUpdatedTimeline();
1021 Вызывает UpdatedTimeline.EnumerateEvents(StartTime, EndTime, [&WidgetUpdateInfosMap](double EventStartTime, double EventEndTime, uint32 /*Depth*/, const Message::FWidgetUpdatedMessage& Message) { if (TSharedPtr<Private::FWidgetUpdateInfo>* Info = WidgetUpdateInfosMap.Find(Message.WidgetId)) { Private::FWidgetUpdateInfo& UpdateInfo = *(*Info); // if we have the same flag again, then we have a duplicate if ((UpdateInfo.UpdateFlags & Message.UpdateFlags) != EWidgetUpdateFlags::None) { ++UpdateInfo.Count; } UpdateInfo.AffectedCount = FMath::Max(UpdateInfo.AffectedCount, Message.AffectedCount); // If the new update is the paint message, take it's time since it include the tick and active timer if (EnumHasAnyFlags(UpdateInfo.UpdateFlags, EWidgetUpdateFlags::NeedsRepaint|EWidgetUpdateFlags::NeedsVolatilePaint)) { UpdateInfo.Duration = Message.Duration; } UpdateInfo.UpdateFlags |= Message.UpdateFlags; } else { WidgetUpdateInfosMap.Add( Message.WidgetId, MakeShared<Private::FWidgetUpdateInfo>(Message.WidgetId, Message.AffectedCount, Message.Duration, Message.UpdateFlags)); } return TraceServices::EEventEnumerate::Continue; })
1048 Вызывает WidgetUpdateInfosMap.GenerateValueArray(WidgetUpdateInfos)
1049 Вызывает SortWidgetUpdateInfos()
1051 Вызывает UpdateSummary->SetText(FText::Format(LOCTEXT("UpdateSummary_Formated", "{0} widgets updated."), FText::AsNumber(WidgetUpdateInfos.Num())))
```

<a id="sym-813131"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Update::__anonb80c28de0402

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1023 · function

```
UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Update::__anonb80c28de0402(double EventStartTime, double EventEndTime, uint32 , const Message::FWidgetUpdatedMessage& Message)
```

Лямбда AST · строки 1023–1047

```
1022 Захват лямбды — [&WidgetUpdateInfosMap]
1024 Если (TSharedPtr<Private::FWidgetUpdateInfo>* Info = WidgetUpdateInfosMap.Find(Message.WidgetId))
1026   Объявляет — Private::FWidgetUpdateInfo& UpdateInfo = *(*Info);
1028   Если ((UpdateInfo.UpdateFlags & Message.UpdateFlags) != EWidgetUpdateFlags::None)
1030     Операция — ++UpdateInfo.Count
1032   Записывает в UpdateInfo.AffectedCount значение FMath::Max(UpdateInfo.AffectedCount, Message.AffectedCount)
1034   Если (EnumHasAnyFlags(UpdateInfo.UpdateFlags, EWidgetUpdateFlags::NeedsRepaint|EWidgetUpdateFlags::NeedsVolatilePaint))
1036     Записывает в UpdateInfo.Duration значение Message.Duration
1038   Обновляет UpdateInfo.UpdateFlags операцией |= с Message.UpdateFlags
1040 Иначе
1042   Вызывает WidgetUpdateInfosMap.Add( Message.WidgetId, MakeShared<Private::FWidgetUpdateInfo>(Message.WidgetId, Message.AffectedCount, Message.Duration, Message.UpdateFlags))
1046 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-813132"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1054 · function

```
void UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos()
```

AST · строки 1054–1105

```
1056 Если (bWidgetUpdateSortAscending)
1058   Если (WidgetUpdateSortColumn == Private::ColumnAffectedCount)
1060     Вызывает WidgetUpdateInfos.Sort([](const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B) { return A->AffectedCount < B->AffectedCount; })
1065   Иначе
1065     Если (WidgetUpdateSortColumn == Private::ColumnDuration)
1067       Вызывает WidgetUpdateInfos.Sort([](const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B) { return A->Duration < B->Duration; })
1072     Иначе
1072       Если (WidgetUpdateSortColumn == Private::ColumnWidgetId)
1074         Вызывает WidgetUpdateInfos.Sort([](const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B) { return A->WidgetId.GetValue() < B->WidgetId.GetValue(); })
1080 Иначе
1082   Если (WidgetUpdateSortColumn == Private::ColumnAffectedCount)
1084     Вызывает WidgetUpdateInfos.Sort([](const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B) { return A->AffectedCount > B->AffectedCount; })
1089   Иначе
1089     Если (WidgetUpdateSortColumn == Private::ColumnDuration)
1091       Вызывает WidgetUpdateInfos.Sort([](const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B) { return A->Duration > B->Duration; })
1096     Иначе
1096       Если (WidgetUpdateSortColumn == Private::ColumnWidgetId)
1098         Вызывает WidgetUpdateInfos.Sort([](const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B) { return A->WidgetId.GetValue() > B->WidgetId.GetValue(); })
1104 Вызывает WidgetUpdateInfoListView->RebuildList()
```

<a id="sym-813133"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0502

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1061 · function

```
UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0502(const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B)
```

Лямбда AST · строки 1061–1063

```
1060 Захват лямбды — []
1062 Возвращает A->AffectedCount < B->AffectedCount
```

<a id="sym-813134"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0602

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1068 · function

```
UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0602(const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B)
```

Лямбда AST · строки 1068–1070

```
1067 Захват лямбды — []
1069 Возвращает A->Duration < B->Duration
```

<a id="sym-813135"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0702

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1075 · function

```
UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0702(const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B)
```

Лямбда AST · строки 1075–1077

```
1074 Захват лямбды — []
1076 Возвращает A->WidgetId.GetValue() < B->WidgetId.GetValue()
```

<a id="sym-813136"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0802

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1085 · function

```
UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0802(const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B)
```

Лямбда AST · строки 1085–1087

```
1084 Захват лямбды — []
1086 Возвращает A->AffectedCount > B->AffectedCount
```

<a id="sym-813137"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0902

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1092 · function

```
UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0902(const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B)
```

Лямбда AST · строки 1092–1094

```
1091 Захват лямбды — []
1093 Возвращает A->Duration > B->Duration
```

<a id="sym-813138"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0a02

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.cpp, строка 1099 · function

```
UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos::__anonb80c28de0a02(const TSharedPtr<Private::FWidgetUpdateInfo>& A, const TSharedPtr<Private::FWidgetUpdateInfo>& B)
```

Лямбда AST · строки 1099–1101

```
1098 Захват лямбды — []
1100 Возвращает A->WidgetId.GetValue() > B->WidgetId.GetValue()
```

<a id="sym-813139"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SLATE_BEGIN_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 35 · function

```
UE::SlateInsights::SSlateFrameSchematicView::SLATE_BEGIN_ARGS(SSlateFrameSchematicView)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-813140"></a>

## UE::SlateInsights::SSlateFrameSchematicView::~SSlateFrameSchematicView

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 37 · prototype

```
SLATE_END_ARGS () UE::SlateInsights::SSlateFrameSchematicView::~SSlateFrameSchematicView()
```

Реализация для этой записи пока не установлена.

<a id="sym-813141"></a>

## UE::SlateInsights::SSlateFrameSchematicView::Construct

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 39 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0814.md#sym-813101)

<a id="sym-813142"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SetSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 41 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::SetSession(UE::Insights::Timing::ITimingViewSession * InTimingViewSession,const TraceServices::IAnalysisSession * InAnalysisSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813103)

<a id="sym-813143"></a>

## UE::SlateInsights::SSlateFrameSchematicView::IsSessionSet

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 43 · prototype

```
bool UE::SlateInsights::SSlateFrameSchematicView::IsSessionSet() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813104)

<a id="sym-813144"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedMakeTreeRowWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 46 · prototype

```
TSharedRef<ITableRow> UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedMakeTreeRowWidget(TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0814.md#sym-813105)

<a id="sym-813145"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedChildrenForInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 47 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleUniqueInvalidatedChildrenForInfo(TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> InInfo,TArray<TSharedPtr<Private::FWidgetUniqueInvalidatedInfo>> & OutChildren)
```

[Разбор связанной реализации](symbols-0814.md#sym-813106)

<a id="sym-813146"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoGenerateWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 48 · prototype

```
TSharedRef<ITableRow> UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoGenerateWidget(TSharedPtr<Private::FWidgetUpdateInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0814.md#sym-813107)

<a id="sym-813147"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleTimeMarkerChanged

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 49 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

[Разбор связанной реализации](symbols-0814.md#sym-813113)

<a id="sym-813148"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionChanged

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 50 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0814.md#sym-813114)

<a id="sym-813149"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionEventChanged

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 51 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleSelectionEventChanged(const TSharedPtr<const ITimingEvent> InEvent)
```

[Разбор связанной реализации](symbols-0814.md#sym-813115)

<a id="sym-813150"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 53 · prototype

```
TSharedPtr<SWidget> UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListContextMenu()
```

[Разбор связанной реализации](symbols-0814.md#sym-813116)

<a id="sym-813151"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListToStringDebug

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 54 · prototype

```
FString UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListToStringDebug(TSharedPtr<Private::FWidgetUniqueInvalidatedInfo> Item)
```

[Разбор связанной реализации](symbols-0814.md#sym-813117)

<a id="sym-813152"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 55 · prototype

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListSearchWidget() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813118)

<a id="sym-813153"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 56 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListSearchWidget()
```

[Разбор связанной реализации](symbols-0814.md#sym-813119)

<a id="sym-813154"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListGotoRootWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 57 · prototype

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListGotoRootWidget() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813120)

<a id="sym-813155"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListGotoRootWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 58 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListGotoRootWidget()
```

[Разбор связанной реализации](symbols-0814.md#sym-813121)

<a id="sym-813156"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListViewScriptAndCallStack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 59 · prototype

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetInvalidateListViewScriptAndCallStack() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813122)

<a id="sym-813157"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListViewScriptAndCallStack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 60 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetInvalidateListViewScriptAndCallStack()
```

[Разбор связанной реализации](symbols-0814.md#sym-813123)

<a id="sym-813158"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 61 · prototype

```
TSharedPtr<SWidget> UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoContextMenu()
```

[Разбор связанной реализации](symbols-0814.md#sym-813108)

<a id="sym-813159"></a>

## UE::SlateInsights::SSlateFrameSchematicView::CanWidgetUpdateInfoSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 62 · prototype

```
bool UE::SlateInsights::SSlateFrameSchematicView::CanWidgetUpdateInfoSearchWidget() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813109)

<a id="sym-813160"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSearchWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 63 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSearchWidget()
```

[Разбор связанной реализации](symbols-0814.md#sym-813110)

<a id="sym-813161"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSort

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 64 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateInfoSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0814.md#sym-813111)

<a id="sym-813162"></a>

## UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateGetSortMode

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 65 · prototype

```
EColumnSortMode::Type UE::SlateInsights::SSlateFrameSchematicView::HandleWidgetUpdateGetSortMode(FName ColumnId) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813112)

<a id="sym-813163"></a>

## UE::SlateInsights::SSlateFrameSchematicView::OnMouseButtonDoubleClick

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 67 · prototype

```
FReply UE::SlateInsights::SSlateFrameSchematicView::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0814.md#sym-813125)

<a id="sym-813164"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 69 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes()
```

[Разбор связанной реализации](symbols-0814.md#sym-813126)

<a id="sym-813165"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Invalidation

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 70 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Invalidation(const FSlateProvider * SlateProvider)
```

[Разбор связанной реализации](symbols-0814.md#sym-813128)

<a id="sym-813166"></a>

## UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Update

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 71 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::RefreshNodes_Update(const FSlateProvider * SlateProvider)
```

[Разбор связанной реализации](symbols-0814.md#sym-813130)

<a id="sym-813167"></a>

## UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateFrameSchematicView.h, строка 73 · prototype

```
void UE::SlateInsights::SSlateFrameSchematicView::SortWidgetUpdateInfos()
```

[Разбор связанной реализации](symbols-0814.md#sym-813132)

<a id="sym-813168"></a>

## UE::SlateInsights::Private::Paint

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.cpp, строка 25 · function

```
void UE::SlateInsights::Private::Paint(const TArrayView<const T> & AllFlags,const FString & Text,T Value,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle)
```

AST · строки 25–73

```
28 Объявляет — const ISlateStyle& Style = FSlateInsightsStyle::Get();
29 Объявляет — const FSlateFontInfo FontInfo = Style.GetFontStyle(Name_Font);
30 Объявляет — const FSlateBrush* BackgroundBrush = Style.GetBrush(Name_WhiteBrush);
31 Объявляет — const FSlateColor InvertedForeground = Style.GetSlateColor(Name_ColorBackground);
32 Объявляет — const FSlateColor SelectionColor = Style.GetSlateColor(Name_ColorSelected);
34 Объявляет — const int32 ArrayCount = AllFlags.Num();
35 Цикл — for (int32 Index = 0; Index < ArrayCount; ++Index)
37   Если (EnumHasAllFlags(Value, AllFlags[Index]))
39     Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(BoxSize, FSlateLayoutTransform(BoxSizeX0 * Index)), BackgroundBrush, ESlateDrawEffect::None, SelectionColor.GetColor(InWidgetStyle) )
49   Иначе
51     Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(BoxSize, FSlateLayoutTransform(BoxSizeX0 * Index)), BackgroundBrush, ESlateDrawEffect::None, InvertedForeground.GetColor(InWidgetStyle) )
62   Вызывает FSlateDrawElement::MakeText ( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(BoxSizeX0 * Index), Text, Index, Index + 1, FontInfo, ESlateDrawEffect::None )
```

<a id="sym-813169"></a>

## UE::SlateInsights::SSlateTraceWidgetUpdateFlags::Construct

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.cpp, строка 76 · function

```
void UE::SlateInsights::SSlateTraceWidgetUpdateFlags::Construct(const FArguments & InArgs)
```

AST · строки 76–84

```
78 Записывает в UpdateFlagsValue значение InArgs._UpdateFlags
79 Вызывает SetToolTipText(LOCTEXT("UpdateFlagsTooltip", "T : Tick : The widget was updated/ticked.\n" "T : Active Timer Update : The widget had an active timer.\n" "P : Repaint : The widget was dirty and was repainted.\n" "V : Volatile Paint : The widget was volatile and was repainted."))
```

<a id="sym-813170"></a>

## UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::Construct

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.cpp, строка 86 · function

```
void UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::Construct(const FArguments & InArgs)
```

AST · строки 86–98

```
88 Записывает в Reason значение InArgs._Reason
89 Вызывает SetToolTipText(LOCTEXT("InvalidateWidgetReasonFlagsTooltip", "C : Child Order : A child was added or removed (this implies layout).\n" "L : Layout : The widget desired size changed.\n" "P : Paint : The widget needs repainting but nothing affecting its size.\n" "V : Volatile : The widget volatility changed.\n" "R : Render Transform : The widget render transform changed.\n" "V : Visibility : The widget visibility changed (this implies layout).\n" "A : Attribute Registration : Attributes got bound or unbound.\n" "P : Prepass : Re-cache desired size of all of this widget's children recursively."))
```

<a id="sym-813171"></a>

## UE::SlateInsights::SSlateTraceWidgetUpdateFlags::OnPaint

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.cpp, строка 100 · function

```
int32 UE::SlateInsights::SSlateTraceWidgetUpdateFlags::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 100–115

```
103 Объявляет — const EWidgetUpdateFlags AllUpdateFlags[] = { EWidgetUpdateFlags::NeedsTick, EWidgetUpdateFlags::NeedsActiveTimerUpdate, EWidgetUpdateFlags::NeedsRepaint, EWidgetUpdateFlags::NeedsVolatilePaint, };
109 Объявляет — const FString Text = TEXT("TTPV");
111 Вызывает Private::Paint<EWidgetUpdateFlags>(AllUpdateFlags, Text, UpdateFlagsValue, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle)
113 Операция — ++LayerId
114 Возвращает LayerId
```

<a id="sym-813172"></a>

## UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::OnPaint

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.cpp, строка 117 · function

```
int32 UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 117–136

```
120 Объявляет — const EInvalidateWidgetReason AllReasons[] = { EInvalidateWidgetReason::ChildOrder, EInvalidateWidgetReason::Layout, EInvalidateWidgetReason::Paint, EInvalidateWidgetReason::Volatility, EInvalidateWidgetReason::RenderTransform, EInvalidateWidgetReason::Visibility, EInvalidateWidgetReason::AttributeRegistration, EInvalidateWidgetReason::Prepass, };
130 Объявляет — const FString Text = TEXT("CLPVRVAP");
132 Вызывает Private::Paint<EInvalidateWidgetReason>(AllReasons, Text, Reason, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle)
134 Операция — ++LayerId
135 Возвращает LayerId
```

<a id="sym-813173"></a>

## UE::SlateInsights::SSlateTraceWidgetUpdateFlags::ComputeDesiredSize

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.cpp, строка 138 · function

```
FVector2D UE::SlateInsights::SSlateTraceWidgetUpdateFlags::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат FVector2D с аргументами 4 * Private::BoxSize.X, Private::BoxSize.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает FVector2D(4 * Private::BoxSize.X, Private::BoxSize.Y)
```

<a id="sym-813174"></a>

## UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::ComputeDesiredSize

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.cpp, строка 143 · function

```
FVector2D UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат FVector2D с аргументами 8 * Private::BoxSize.X, Private::BoxSize.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FVector2D(8 * Private::BoxSize.X, Private::BoxSize.Y)
```

<a id="sym-813175"></a>

## UE::SlateInsights::SSlateTraceWidgetUpdateFlags::SLATE_BEGIN_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 17 · function

```
UE::SlateInsights::SSlateTraceWidgetUpdateFlags::SLATE_BEGIN_ARGS(SSlateTraceWidgetUpdateFlags)
```

AST · строки 17–19

```
18 Инициализирует — : _UpdateFlags(EWidgetUpdateFlags::None)
19 Пустое тело функции.
```

<a id="sym-813176"></a>

## UE::SlateInsights::SSlateTraceWidgetUpdateFlags::SLATE_ARGUMENT

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 20 · prototype

```
UE::SlateInsights::SSlateTraceWidgetUpdateFlags::SLATE_ARGUMENT(EWidgetUpdateFlags,UpdateFlags)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-813177"></a>

## UE::SlateInsights::SSlateTraceWidgetUpdateFlags::OnPaint

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 26 · prototype

```
int32 UE::SlateInsights::SSlateTraceWidgetUpdateFlags::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813171)

<a id="sym-813178"></a>

## UE::SlateInsights::SSlateTraceWidgetUpdateFlags::ComputeDesiredSize

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 29 · prototype

```
FVector2D UE::SlateInsights::SSlateTraceWidgetUpdateFlags::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813173)

<a id="sym-813179"></a>

## UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::SLATE_BEGIN_ARGS

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 38 · function

```
UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::SLATE_BEGIN_ARGS(SSlateTraceInvalidateWidgetReasonFlags)
```

AST · строки 38–40

```
39 Инициализирует — : _Reason(EInvalidateWidgetReason::None)
40 Пустое тело функции.
```

<a id="sym-813180"></a>

## UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::SLATE_ARGUMENT

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 41 · prototype

```
UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::SLATE_ARGUMENT(EInvalidateWidgetReason,Reason)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-813181"></a>

## UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::OnPaint

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 47 · prototype

```
int32 UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813172)

<a id="sym-813182"></a>

## UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::ComputeDesiredSize

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SSlateTraceFlags.h, строка 50 · prototype

```
FVector2D UE::SlateInsights::SSlateTraceInvalidateWidgetReasonFlags::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813174)

<a id="sym-813183"></a>

## UE::SlateInsights::FSlateAnalyzer::FSlateAnalyzer

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateAnalyzer.cpp, строка 13 · function

```
UE::SlateInsights::FSlateAnalyzer::FSlateAnalyzer(TraceServices::IAnalysisSession & InSession,FSlateProvider & InSlateProvider)
```

AST · строки 13–17

```
14 Инициализирует — : Session(InSession) , SlateProvider(InSlateProvider)
16 Пустое тело функции.
```

<a id="sym-813184"></a>

## UE::SlateInsights::FSlateAnalyzer::OnAnalysisBegin

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateAnalyzer.cpp, строка 19 · function

```
void UE::SlateInsights::FSlateAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 19–33

```
21 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
23 Вызывает Builder.RouteEvent(RouteId_ApplicationTickAndDrawWidgets, "SlateTrace", "ApplicationTickAndDrawWidgets")
24 Вызывает Builder.RouteEvent(RouteId_AddWidget, "SlateTrace", "AddWidget")
25 Вызывает Builder.RouteEvent(RouteId_WidgetInfo, "SlateTrace", "WidgetInfo")
26 Вызывает Builder.RouteEvent(RouteId_RemoveWidget, "SlateTrace", "RemoveWidget")
27 Вызывает Builder.RouteEvent(RouteId_WidgetUpdated, "SlateTrace", "WidgetUpdated")
28 Вызывает Builder.RouteEvent(RouteId_WidgetInvalidated, "SlateTrace", "WidgetInvalidated")
29 Вызывает Builder.RouteEvent(RouteId_RootInvalidated, "SlateTrace", "RootInvalidated")
30 Вызывает Builder.RouteEvent(RouteId_RootChildOrderInvalidated, "SlateTrace", "RootChildOrderInvalidated")
31 Вызывает Builder.RouteEvent(RouteId_InvalidationCallstack, "SlateTrace", "InvalidationCallstack")
32 Вызывает Builder.RouteEvent(RouteId_WidgetUpdateSteps, "SlateTrace", "WidgetUpdateSteps")
```

<a id="sym-813185"></a>

## UE::SlateInsights::FSlateAnalyzer::OnEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateAnalyzer.cpp, строка 35 · function

```
bool UE::SlateInsights::FSlateAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 35–115

```
37 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FSlateAnalyzer"))
39 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
41 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = Context.EventData;
42 Выбор ветви — switch (RouteId)
44   Ветка RouteId_ApplicationTickAndDrawWidgets
46     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
48     Вызывает SlateProvider.AddApplicationTickedEvent(Time, Message::FApplicationTickedMessage(EventData))
49     Выходит из ближайшего цикла или switch — break;
51   Ветка RouteId_AddWidget
53     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
54     Объявляет — const uint64 WidgetId = EventData.GetValue<uint64>("WidgetId");
56     Вызывает SlateProvider.AddWidget(Time, WidgetId)
57     Выходит из ближайшего цикла или switch — break;
59   Ветка RouteId_WidgetInfo
61     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
63     Вызывает SlateProvider.SetWidgetInfo(Time, Message::FWidgetInfo(EventData))
64     Выходит из ближайшего цикла или switch — break;
66   Ветка RouteId_RemoveWidget
68     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
69     Объявляет — const uint64 WidgetId = EventData.GetValue<uint64>("WidgetId");
71     Вызывает SlateProvider.RemoveWidget(Time, WidgetId)
72     Выходит из ближайшего цикла или switch — break;
74   Ветка RouteId_WidgetUpdated
76     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
78     Вызывает SlateProvider.AddWidgetUpdatedEvent(Time, Message::FWidgetUpdatedMessage(EventData, Context.EventTime))
79     Выходит из ближайшего цикла или switch — break;
81   Ветка RouteId_WidgetInvalidated
83     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
85     Вызывает SlateProvider.AddWidgetInvalidatedEvent(Time, Message::FWidgetInvalidatedMessage::FromWidget(EventData))
86     Выходит из ближайшего цикла или switch — break;
88   Ветка RouteId_RootInvalidated
90     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
92     Вызывает SlateProvider.AddWidgetInvalidatedEvent(Time, Message::FWidgetInvalidatedMessage::FromRoot(EventData))
93     Выходит из ближайшего цикла или switch — break;
95   Ветка RouteId_RootChildOrderInvalidated
97     Объявляет — const double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
99     Вызывает SlateProvider.AddWidgetInvalidatedEvent(Time, Message::FWidgetInvalidatedMessage::FromChildOrder(EventData))
100     Выходит из ближайшего цикла или switch — break;
102   Ветка RouteId_InvalidationCallstack
104     Вызывает SlateProvider.ProcessInvalidationCallstack(Message::FInvalidationCallstackMessage(EventData))
105     Выходит из ближайшего цикла или switch — break;
107   Ветка RouteId_WidgetUpdateSteps
109     Вызывает SlateProvider.ProcessWidgetUpdateSteps(Context.EventTime, EventData)
110     Выходит из ближайшего цикла или switch — break;
114 Возвращает true
```

<a id="sym-813186"></a>

## UE::SlateInsights::FSlateAnalyzer::FSlateAnalyzer

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateAnalyzer.h, строка 19 · prototype

```
UE::SlateInsights::FSlateAnalyzer::FSlateAnalyzer(TraceServices::IAnalysisSession & InSession,FSlateProvider & InSlateProvider)
```

[Разбор связанной реализации](symbols-0814.md#sym-813183)

<a id="sym-813187"></a>

## UE::SlateInsights::FSlateAnalyzer::OnAnalysisBegin

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateAnalyzer.h, строка 21 · prototype

```
void UE::SlateInsights::FSlateAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0814.md#sym-813184)

<a id="sym-813188"></a>

## UE::SlateInsights::FSlateAnalyzer::OnAnalysisEnd

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateAnalyzer.h, строка 22 · function

```
void UE::SlateInsights::FSlateAnalyzer::OnAnalysisEnd()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-813189"></a>

## UE::SlateInsights::FSlateAnalyzer::OnEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateAnalyzer.h, строка 23 · prototype

```
bool UE::SlateInsights::FSlateAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0814.md#sym-813185)

<a id="sym-813190"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::FSlateFrameGraphSeries

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 40 · function

```
UE::SlateInsights::Private::FSlateFrameGraphSeries::FSlateFrameGraphSeries(uint32 Message::FApplicationTickedMessage::* InInvokeProjection)
```

AST · строки 40–48

```
41 Инициализирует — : CurrentMin(TNumericLimits<uint32>::Max()) , CurrentMax(TNumericLimits<uint32>::Lowest()) , InvokeProjection(InInvokeProjection)
45 Вызывает SetBaselineY(25.0f)
46 Вызывает SetScaleY(20.0f)
47 Вызывает EnableAutoZoom()
```

<a id="sym-813191"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::BeginUpdate

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 50 · function

```
void UE::SlateInsights::Private::FSlateFrameGraphSeries::BeginUpdate(FSlateFrameGraphTrack & InTrack,const FTimingTrackViewport & InViewport)
```

AST · строки 50–56

```
52 Вызывает ClearDirtyFlag()
53 Записывает в CurrentMin значение TNumericLimits<uint32>::Max()
54 Записывает в CurrentMax значение TNumericLimits<uint32>::Lowest()
55 Вызывает Values.Reset()
```

<a id="sym-813192"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::AddEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 58 · function

```
void UE::SlateInsights::Private::FSlateFrameGraphSeries::AddEvent(double StartTime,double EndTime,const Message::FApplicationTickedMessage & Message)
```

AST · строки 58–64

```
60 Объявляет — const uint32 Value = Invoke(InvokeProjection, Message);
61 Записывает в CurrentMin значение FMath::Min(CurrentMin, Value)
62 Записывает в CurrentMax значение FMath::Max(CurrentMax, Value)
63 Вызывает Values.Add({ (double)Value, StartTime, Message.DeltaTime })
```

<a id="sym-813193"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::EndUpdate

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 66 · function

```
void UE::SlateInsights::Private::FSlateFrameGraphSeries::EndUpdate(FSlateFrameGraphTrack & InTrack,const FTimingTrackViewport & InViewport,int32 InActiveSeriesIndex)
```

AST · строки 66–80

```
68 Объявляет — const bool bFoundValue = CurrentMax >= CurrentMin;
69 Если (bFoundValue)
71   Вызывает UpdateAutoZoom(InTrack, InViewport, InActiveSeriesIndex)
74 Объявляет — FGraphTrackBuilder GraphTrackBuilder {InTrack, *this, InViewport};
75 Перебор — for (const FValue& Value : Values)
77   Объявляет — constexpr bool bConnected = true;
78   Вызывает GraphTrackBuilder.AddEvent(Value.StartTime, Value.Duration, Value.Value, bConnected)
```

<a id="sym-813194"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::UpdateAutoZoom

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 82 · function

```
void UE::SlateInsights::Private::FSlateFrameGraphSeries::UpdateAutoZoom(const FSlateFrameGraphTrack & InTrack,const FTimingTrackViewport & InViewport,int32 InActiveSeriesIndex)
```

AST · строки 82–100

```
84 Если (IsAutoZoomEnabled())
86   Объявляет — float TopY, BottomY;
87   Вызывает ComputePosition(InViewport, InTrack, InActiveSeriesIndex, TopY, BottomY)
89   Если (CurrentMax == 0)
91     Вызывает SetBaselineY((double)BottomY)
92     Вызывает SetScaleY(1.0)
94   Иначе
96     Объявляет — const bool bIsAutoZoomAnimated = false;
97     Вызывает Super::UpdateAutoZoom(TopY+1.0, BottomY, (double)CurrentMin, (double)CurrentMax, false)
```

<a id="sym-813195"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::IsDrawn

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 102 · function

```
bool UE::SlateInsights::Private::FSlateFrameGraphSeries::IsDrawn() const
```

AST · строки 102–105

```
104 Возвращает IsVisible() && (Events.Num() > 0 || (LinePoints.Num() > 0 && LinePoints[0].Num() > 0) || Points.Num() > 0 || Boxes.Num() > 0)
```

<a id="sym-813196"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::GetSeriesHeight

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 107 · function

```
float UE::SlateInsights::Private::FSlateFrameGraphSeries::GetSeriesHeight(const FTimingViewLayout & InLayout) const
```

AST · строки 107–111

```
110 Возвращает (InLayout.EventDY + InLayout.EventH)
```

<a id="sym-813197"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::ComputePosition

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 113 · function

```
void UE::SlateInsights::Private::FSlateFrameGraphSeries::ComputePosition(const FTimingTrackViewport & InViewport,const FSlateFrameGraphTrack & InTrack,int32 InActiveSeriesIndex,float & OutTopY,float & OutBottomY) const
```

AST · строки 113–124

```
115 Объявляет — const float ActiveSeriesIndex = InTrack.GetLayout() == ESlateFrameGraphLayout::Overlay ? 0.0f : (float)InActiveSeriesIndex;
116 Объявляет — const float TimelineDY = FMath::Max(1.0f, InViewport.GetLayout().TimelineDY);
117 Объявляет — const float TopY = FMath::Max(1.0f, TimelineDY);
118 Объявляет — const float SeriesHeight = FMath::Max(0.0f, GetSeriesHeight(InViewport.GetLayout())) * InTrack.GetRequestedTrackSizeScale();
119 Объявляет — const float BottomY = TopY + SeriesHeight;
120 Объявляет — const float OffsetY = SeriesHeight * ActiveSeriesIndex;
122 Записывает в OutTopY значение OffsetY + TopY
123 Записывает в OutBottomY значение OffsetY + BottomY
```

<a id="sym-813198"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::SetColor_Detail

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 126 · function

```
void UE::SlateInsights::Private::FSlateFrameGraphSeries::SetColor_Detail(const FLinearColor & InColor)
```

AST · строки 126–130

```
128 Объявляет — const FLinearColor NewBorderColor(FMath::Min(InColor.R + 0.4f, 1.0f), FMath::Min(InColor.G + 0.4f, 1.0f), FMath::Min(InColor.B + 0.4f, 1.0f), 1.0f);
129 Вызывает SetColor(InColor, NewBorderColor, InColor.CopyWithNewOpacity(0.1f))
```

<a id="sym-813199"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::GetMinValue

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 132 · function

```
uint32 UE::SlateInsights::Private::FSlateFrameGraphSeries::GetMinValue() const
```

AST · строки 132–132

```
132 Возвращает CurrentMin
```

<a id="sym-813200"></a>

## UE::SlateInsights::Private::FSlateFrameGraphSeries::GetMaxValue

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 133 · function

```
uint32 UE::SlateInsights::Private::FSlateFrameGraphSeries::GetMaxValue() const
```

AST · строки 133–133

```
133 Возвращает CurrentMax
```

<a id="sym-813201"></a>

## UE::SlateInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 151 · function

```
UE::SlateInsights::INSIGHTS_IMPLEMENT_RTTI(FSlateFrameGraphTrack)
```

Границы Ctags · строки 151–178

```
160 Обновляет EnabledOptions операцией = //EGraphOptions::ShowDebugInfo | с EGraphOptions::ShowPoints | //EGraphOptions::ShowPointsWithBorder | EGraphOptions::ShowLines | //EGraphOptions::ShowPolygon | //EGraphOptions::UseEventDuration | //EGraphOptions::ShowBars | //EGraphOptions::ShowBaseline | EGraphOptions::ShowVerticalAxisGrid | //EGraphOptions::ShowHeader | Private::ShowLabelsOption | EGraphOptions::None
174 Обновляет VisibleOptions операцией &= с ~(EGraphOptions::UseEventDuration | EGraphOptions::ShowBars | EGraphOptions::ShowBaseline | EGraphOptions::ShowPolygon)
```

<a id="sym-813202"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::Draw

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 180 · function

```
void UE::SlateInsights::FSlateFrameGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 180–227

```
182 Вызывает Super::Draw(Context)
184 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
185 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
186 Объявляет — const ITimingViewDrawHelper& DrawHelper = Context.GetHelper();
189 Объявляет — const bool bShowLabel = IsAnyOptionEnabled(Private::ShowLabelsOption) && Layout == ESlateFrameGraphLayout::Stack && !Viewport.GetLayout().bIsCompactMode;
192 Если (bShowLabel)
194   Объявляет — int32 ActiveSeriesIndex = 0;
195   Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
197     Объявляет — Private::FSlateFrameGraphSeries& SlateGraphSeries = *StaticCastSharedPtr<Private::FSlateFrameGraphSeries>(Series);
199     Если (SlateGraphSeries.IsDrawn())
201       Объявляет — const FString NameString = SlateGraphSeries.GetName().ToString();
202       Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplicationBase::Get().GetRenderer()->GetFontMeasureService();
203       Объявляет — const FVector2D NameSize = FontMeasureService->Measure(NameString, DrawHelper.GetEventFont());
204       Объявляет — const FLinearColor TextBgColor(0.05f, 0.05f, 0.05f, 1.0f);
206       Объявляет — const float LocalPosY = FMath::RoundToFloat(GetPosY());
207       Объявляет — float TopY, BottomY;
208       Вызывает SlateGraphSeries.ComputePosition(Viewport, *this, ActiveSeriesIndex, TopY, BottomY)
209       Объявляет — const float BaselineY = ((TopY + BottomY) * 0.5f) - (NameSize.Y * 0.5f);
210       Объявляет — const float X = (Private::IndentSize) + 2.0f;
211       Вызывает DrawContext.DrawBox(DrawHelper.GetHeaderBackgroundLayerId(), X - 2.f, BaselineY + LocalPosY - 2.f, NameSize.X + 4.0f, NameSize.Y + 4.f, DrawHelper.GetWhiteBrush(), TextBgColor)
212       Вызывает DrawContext.DrawText(DrawHelper.GetHeaderBackgroundLayerId() + 1, X, BaselineY + LocalPosY, NameString, DrawHelper.GetEventFont(), Series->GetColor())
214       Если (SlateGraphSeries.GetMaxValue() > 0)
216         Объявляет — FString ValueAsString = FString::Printf(TEXT("[%u...%u]"), SlateGraphSeries.GetMinValue(), SlateGraphSeries.GetMaxValue());
217         Объявляет — const float ViewportWidth = (float)Viewport.TimeToSlateUnits(Viewport.GetEndTime());
218         Объявляет — const FVector2D ValueSize = FontMeasureService->Measure(ValueAsString, DrawHelper.GetEventFont());
219         Вызывает DrawContext.DrawBox(DrawHelper.GetHeaderBackgroundLayerId(), ViewportWidth - ValueSize.X - 2.f - Private::IndentSize, LocalPosY + TopY, ValueSize.X + 4.0f, ValueSize.Y + 4.f, DrawHelper.GetWhiteBrush(), TextBgColor)
220         Вызывает DrawContext.DrawText(DrawHelper.GetHeaderBackgroundLayerId() + 1, ViewportWidth - ValueSize.X - Private::IndentSize, LocalPosY + TopY + 2.f, ValueAsString, DrawHelper.GetEventFont(), Series->GetColor())
223       Операция — ActiveSeriesIndex++
```

<a id="sym-813203"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::UpdateTrackHeight

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 229 · function

```
void UE::SlateInsights::FSlateFrameGraphTrack::UpdateTrackHeight(const ITimingTrackUpdateContext & Context)
```

AST · строки 229–249

```
231 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
233 Объявляет — int32 NumLanes = 0;
234 Если (Layout == ESlateFrameGraphLayout::Overlay)
236   Записывает в NumLanes значение (NumActiveSeries > 0 ? 1 : 0)
238 Иначе
240   Записывает в NumLanes значение NumActiveSeries
243 Объявляет — const float CurrentTrackHeight = GetHeight();
244 Объявляет — const float TimelineDY2 = 2.0f * Viewport.GetLayout().TimelineDY;
245 Объявляет — const float DesiredTrackHeight = FMath::Max(0.0f, ((Viewport.GetLayout().ComputeTrackHeight(NumLanes) - TimelineDY2) * RequestedTrackSizeScale) + TimelineDY2);
248 Вызывает SetHeight(DesiredTrackHeight)
```

<a id="sym-813204"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::PreUpdate

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 251 · function

```
void UE::SlateInsights::FSlateFrameGraphTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 251–303

```
253 Вызывает AddAllSeries(Context)
255 Вызывает Super::PreUpdate(Context)
257 Объявляет — const bool bIsEntireGraphTrackDirty = IsDirty() || Context.GetViewport().IsHorizontalViewportDirty() || Context.GetViewport().IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged);
258 Объявляет — bool bNeedsUpdate = bIsEntireGraphTrackDirty;
260 Если (!bNeedsUpdate)
262   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
264     Если (Series->IsVisible() && Series->IsDirty())
267       Записывает в bNeedsUpdate значение true
268       Выходит из ближайшего цикла или switch — break;
273 Если (bNeedsUpdate)
275   Вызывает ClearDirtyFlag()
276   Записывает в NumActiveSeries значение 0
278   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
280   Объявляет — TArray<TSharedPtr<Private::FSlateFrameGraphSeries>, TInlineAllocator<Private::ExpectedNumberOfSeries>> SeriesToUpdate;
281   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
283     Объявляет — TSharedPtr<Private::FSlateFrameGraphSeries> SlateGraphSeries = StaticCastSharedPtr<Private::FSlateFrameGraphSeries>(Series);
284     Если (Series->IsVisible() && (bIsEntireGraphTrackDirty || Series->IsDirty()))
286       Вызывает SeriesToUpdate.Add(SlateGraphSeries)
288     Если (SlateGraphSeries->IsDrawn())
290       Операция — NumActiveSeries++
294   Если (SeriesToUpdate.Num())
296     Вызывает UpdateSeries(Viewport, SeriesToUpdate)
299   Вызывает UpdateStats()
302 Вызывает UpdateTrackHeight(Context)
```

<a id="sym-813205"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 305 · function

```
void UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 305–376

```
307 Вызывает Super::BuildContextMenu(MenuBuilder)
309 Вызывает MenuBuilder.BeginSection("Layout", LOCTEXT("TrackLayoutMenuHeader", "Track Layout"))
311 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("OverlayLayout", "Overlay"), LOCTEXT("OverlayLayout_Tooltip", "Draw series overlaid one on top of the other."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { Layout = ESlateFrameGraphLayout::Overlay; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return Layout == ESlateFrameGraphLayout::Overlay; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
329 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("StackLayout", "Stack"), LOCTEXT("StackLayout_Tooltip", "Draw series in a vertical stack."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { Layout = ESlateFrameGraphLayout::Stack; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return Layout == ESlateFrameGraphLayout::Stack; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
347 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("DrawLabels", "Labels"), LOCTEXT("DrawLabels_Tooltip", "Draw series labels (stack view only)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ToggleOptions(Private::ShowLabelsOption); }), FCanExecuteAction::CreateLambda([this]() { return Layout == ESlateFrameGraphLayout::Stack; }), FIsActionChecked::CreateLambda([this]() { return IsAnyOptionEnabled(Private::ShowLabelsOption); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
361 Вызывает MenuBuilder.EndSection()
363 Вызывает MenuBuilder.BeginSection("View", LOCTEXT("ViewHeader", "View"))
365 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ViewProperties", "View Properties"), LOCTEXT("ViewProperties_Tooltip", "Open a window to view the properties of this track. You can scrub the timeline to see properties change in real-time."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SharedData.OpenSlateFrameTab(); })), NAME_None, EUserInterfaceActionType::Button )
375 Вызывает MenuBuilder.EndSection()
```

<a id="sym-813206"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60102

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 318 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60102()
```

Лямбда AST · строки 318–321

```
317 Захват лямбды — [this]
319 Записывает в Layout значение ESlateFrameGraphLayout::Overlay
320 Вызывает SetDirtyFlag()
```

<a id="sym-813207"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60202

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 323 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60202()
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [this]
323 Возвращает Layout == ESlateFrameGraphLayout::Overlay
```

<a id="sym-813208"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60302

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 336 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60302()
```

Лямбда AST · строки 336–339

```
335 Захват лямбды — [this]
337 Записывает в Layout значение ESlateFrameGraphLayout::Stack
338 Вызывает SetDirtyFlag()
```

<a id="sym-813209"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60402

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 341 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60402()
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [this]
341 Возвращает Layout == ESlateFrameGraphLayout::Stack
```

<a id="sym-813210"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60502

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 353 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60502()
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this]
353 Вызывает ToggleOptions(Private::ShowLabelsOption)
```

<a id="sym-813211"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60602

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 354 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60602()
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — [this]
354 Возвращает Layout == ESlateFrameGraphLayout::Stack
```

<a id="sym-813212"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60702

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 355 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60702()
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [this]
355 Возвращает IsAnyOptionEnabled(Private::ShowLabelsOption)
```

<a id="sym-813213"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60802

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 370 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu::__anon5fabf3e60802()
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — [this]
370 Вызывает SharedData.OpenSlateFrameTab()
```

<a id="sym-813214"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::AddAllSeries

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 378 · function

```
void UE::SlateInsights::FSlateFrameGraphTrack::AddAllSeries(const ITimingTrackUpdateContext & Context)
```

AST · строки 378–454

```
380 Объявляет — const FSlateProvider* SlateProvider = SharedData.GetAnalysisSession().ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
382 Объявляет — bool bFirstSeries = AllSeries.Num() == 0;
383 Если (SlateProvider && bFirstSeries)
385   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
386   Объявляет — FSlateStyleSet& StyleSet = FSlateInsightsStyle::Get();
389   Объявляет — TSharedRef<Private::FSlateFrameGraphSeries> Series = MakeShared<Private::FSlateFrameGraphSeries>(&Message::FApplicationTickedMessage::WidgetCount);
390   Вызывает Series->SetVisibility(false)
391   Вызывает Series->SetName(LOCTEXT("WidgetCountName", "Widget Count"))
392   Вызывает Series->SetDescription(LOCTEXT("WidgetCountDescription", "Widget Count"))
393   Вызывает Series->SetColor_Detail(StyleSet.GetColor("SlateGraph.Color.WidgetCount"))
394   Вызывает AllSeries.Add(Series)
397   Объявляет — TSharedRef<Private::FSlateFrameGraphSeries> Series = MakeShared<Private::FSlateFrameGraphSeries>(&Message::FApplicationTickedMessage::TickCount);
398   Вызывает Series->SetVisibility(true)
399   Вызывает Series->SetName(LOCTEXT("TickCountName", "Tick Count"))
400   Вызывает Series->SetDescription(LOCTEXT("TickCountDescription", "Tick Count"))
401   Вызывает Series->SetColor_Detail(StyleSet.GetColor("SlateGraph.Color.TickCount"))
402   Вызывает AllSeries.Add(Series)
405   Объявляет — TSharedRef<Private::FSlateFrameGraphSeries> Series = MakeShared<Private::FSlateFrameGraphSeries>(&Message::FApplicationTickedMessage::TimerCount);
406   Вызывает Series->SetVisibility(true)
407   Вызывает Series->SetName(LOCTEXT("TimerCountName", "Timer Count"))
408   Вызывает Series->SetDescription(LOCTEXT("TimerCountDescription", "Timer Count"))
409   Вызывает Series->SetColor_Detail(StyleSet.GetColor("SlateGraph.Color.TimerCount"))
410   Вызывает AllSeries.Add(Series)
413   Объявляет — TSharedRef<Private::FSlateFrameGraphSeries> Series = MakeShared<Private::FSlateFrameGraphSeries>(&Message::FApplicationTickedMessage::RepaintCount);
414   Вызывает Series->SetVisibility(false)
415   Вызывает Series->SetName(LOCTEXT("RepaintCountName", "Repaint Count"))
416   Вызывает Series->SetDescription(LOCTEXT("RepaintCountDescription", "Repaint Count"))
417   Вызывает Series->SetColor_Detail(StyleSet.GetColor("SlateGraph.Color.RepaintCount"))
418   Вызывает AllSeries.Add(Series)
429   Объявляет — TSharedRef<Private::FSlateFrameGraphSeries> Series = MakeShared<Private::FSlateFrameGraphSeries>(&Message::FApplicationTickedMessage::PaintCount);
430   Вызывает Series->SetVisibility(true)
431   Вызывает Series->SetName(LOCTEXT("PaintName", "Paint Count"))
432   Вызывает Series->SetDescription(LOCTEXT("PaintDescription", "Paint Count"))
433   Вызывает Series->SetColor_Detail(StyleSet.GetColor("SlateGraph.Color.PaintCount"))
434   Вызывает AllSeries.Add(Series)
437   Объявляет — TSharedRef<Private::FSlateFrameGraphSeries> Series = MakeShared<Private::FSlateFrameGraphSeries>(&Message::FApplicationTickedMessage::InvalidateCount);
438   Вызывает Series->SetVisibility(true)
439   Вызывает Series->SetName(LOCTEXT("InvalidateName", "Invalidate Count"))
440   Вызывает Series->SetDescription(LOCTEXT("InvalidateDescription", "Invalidate Count"))
441   Вызывает Series->SetColor_Detail(StyleSet.GetColor("SlateGraph.Color.InvalidateCount"))
442   Вызывает AllSeries.Add(Series)
445   Объявляет — TSharedRef<Private::FSlateFrameGraphSeries> Series = MakeShared<Private::FSlateFrameGraphSeries>(&Message::FApplicationTickedMessage::RootInvalidatedCount);
446   Вызывает Series->SetVisibility(true)
447   Вызывает Series->SetName(LOCTEXT("RootInvalidateName", "Root Invalidated Count"))
448   Вызывает Series->SetDescription(LOCTEXT("RootInvalidateDescription", "Root Invalidate Count"))
449   Вызывает Series->SetColor_Detail(FColorList::OrangeRed)
450   Вызывает Series->SetColor_Detail(StyleSet.GetColor("SlateGraph.Color.RootInvalidateCount"))
451   Вызывает AllSeries.Add(Series)
```

<a id="sym-813215"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeries

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 456 · function

```
void UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeries(const FTimingTrackViewport & InViewport,TArrayView<TSharedPtr<Private::FSlateFrameGraphSeries>> Series)
```

AST · строки 456–488

```
458 Если (const FSlateProvider* SlateProvider = SharedData.GetAnalysisSession().ReadProvider<FSlateProvider>(FSlateProvider::ProviderName))
460   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
462   Перебор — for (TSharedPtr<Private::FSlateFrameGraphSeries>& Serie : Series)
464     Вызывает Serie->BeginUpdate(*this, InViewport)
468   Объявляет — const FSlateProvider::FApplicationTickedTimeline& ApplicationTimeline = SlateProvider->GetApplicationTickedTimeline();
469   Объявляет — FSlateProvider::TScopedEnumerateOutsideRange<FSlateProvider::FApplicationTickedTimeline> ScopedRange(ApplicationTimeline);
471   Вызывает ApplicationTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [&Series](double StartTime, double EndTime, uint32 /*Depth*/, const Message::FApplicationTickedMessage& Message) { for (TSharedPtr<Private::FSlateFrameGraphSeries>& Serie : Series) { Serie->AddEvent(StartTime, EndTime, Message); } return TraceServices::EEventEnumerate::Continue; })
482   Цикл — for (int32 Index = 0; Index < Series.Num(); ++Index)
484     Объявляет — TSharedPtr<Private::FSlateFrameGraphSeries>& Serie = Series[Index];
485     Вызывает Serie->EndUpdate(*this, InViewport, Index)
```

<a id="sym-813216"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeries::__anon5fabf3e60902

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.cpp, строка 473 · function

```
UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeries::__anon5fabf3e60902(double StartTime, double EndTime, uint32 , const Message::FApplicationTickedMessage& Message)
```

Лямбда AST · строки 473–479

```
472 Захват лямбды — [&Series]
474 Перебор — for (TSharedPtr<Private::FSlateFrameGraphSeries>& Serie : Series)
476   Вызывает Serie->AddEvent(StartTime, EndTime, Message)
478 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-813217"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::FSlateFrameGraphTrack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 38 · prototype

```
UE::SlateInsights::FSlateFrameGraphTrack::FSlateFrameGraphTrack(const FSlateTimingViewSession & InSharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-813218"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::Draw

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 41 · prototype

```
void UE::SlateInsights::FSlateFrameGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813202)

Комментарий исходника

```
~ Begin FGraphTrack interface
```

<a id="sym-813219"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::PreUpdate

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 42 · prototype

```
void UE::SlateInsights::FSlateFrameGraphTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0814.md#sym-813204)

<a id="sym-813220"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 43 · prototype

```
void UE::SlateInsights::FSlateFrameGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0814.md#sym-813205)

<a id="sym-813221"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::AddDefaultSeries

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 46 · prototype

```
void UE::SlateInsights::FSlateFrameGraphTrack::AddDefaultSeries()
```

Реализация для этой записи пока не установлена.

<a id="sym-813222"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::GetLayout

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 47 · function

```
ESlateFrameGraphLayout UE::SlateInsights::FSlateFrameGraphTrack::GetLayout() const
```

AST · строки 47–47

```
47 Возвращает Layout
```

<a id="sym-813223"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::GetRequestedTrackSizeScale

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 48 · function

```
float UE::SlateInsights::FSlateFrameGraphTrack::GetRequestedTrackSizeScale() const
```

AST · строки 48–48

```
48 Возвращает RequestedTrackSizeScale
```

<a id="sym-813224"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::AddAllSeries

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 51 · prototype

```
void UE::SlateInsights::FSlateFrameGraphTrack::AddAllSeries(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0814.md#sym-813214)

<a id="sym-813225"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeriesBounds

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 53 · prototype

```
bool UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeriesBounds(Private::FSlateFrameGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-813226"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeries

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 54 · prototype

```
void UE::SlateInsights::FSlateFrameGraphTrack::UpdateSeries(const FTimingTrackViewport & InViewport,TArrayView<TSharedPtr<Private::FSlateFrameGraphSeries>> Series)
```

[Разбор связанной реализации](symbols-0814.md#sym-813215)

<a id="sym-813227"></a>

## UE::SlateInsights::FSlateFrameGraphTrack::UpdateTrackHeight

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateFrameGraphTrack.h, строка 55 · prototype

```
void UE::SlateInsights::FSlateFrameGraphTrack::UpdateTrackHeight(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0814.md#sym-813203)

<a id="sym-813228"></a>

## UE::SlateInsights::FSlateInsightsModule::Get

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.cpp, строка 25 · function

```
FSlateInsightsModule & UE::SlateInsights::FSlateInsightsModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<FSlateInsightsModule>("SlateInsights")
```

<a id="sym-813229"></a>

## UE::SlateInsights::FSlateInsightsModule::StartupModule

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.cpp, строка 30 · function

```
void UE::SlateInsights::FSlateInsightsModule::StartupModule()
```

AST · строки 30–38

```
32 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
33 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
35 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
36 Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerLayoutExtension = UnrealInsightsModule.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
37 Вызывает TimingProfilerLayoutExtension.AddRaw(this, &FSlateInsightsModule::RegisterTimingProfilerLayoutExtensions)
```

<a id="sym-813230"></a>

## UE::SlateInsights::FSlateInsightsModule::ShutdownModule

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.cpp, строка 40 · function

```
void UE::SlateInsights::FSlateInsightsModule::ShutdownModule()
```

AST · строки 40–50

```
42 Если (IUnrealInsightsModule* UnrealInsightsModule = FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"))
44   Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerLayoutExtension = UnrealInsightsModule->OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
45   Вызывает TimingProfilerLayoutExtension.RemoveAll(this)
48 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
49 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-813231"></a>

## UE::SlateInsights::FSlateInsightsModule::GetSlateFrameSchematicViewTab

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.cpp, строка 52 · function

```
TSharedPtr<SSlateFrameSchematicView> UE::SlateInsights::FSlateInsightsModule::GetSlateFrameSchematicViewTab(bool bInvoke)
```

AST · строки 52–62

```
54 Если (bInvoke)
56   Если (TSharedPtr<FTabManager> TabManagerPin = InsightsTabManager.Pin())
58     Вызывает TabManagerPin->TryInvokeTab(Private::FrameViewTab)
61 Возвращает SlateFrameSchematicView.Pin()
```

<a id="sym-813232"></a>

## UE::SlateInsights::FSlateInsightsModule::RegisterTimingProfilerLayoutExtensions

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.cpp, строка 64 · function

```
void UE::SlateInsights::FSlateInsightsModule::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 64–95

```
66 Записывает в InsightsTabManager значение InOutExtender.GetTabManager()
71 Объявляет — FMinorTabConfig& MinorTabConfig = InOutExtender.AddMinorTabConfig();
72 Записывает в MinorTabConfig.TabId значение Private::FrameViewTab
73 Записывает в MinorTabConfig.TabLabel значение LOCTEXT("SlateTabTitle", "Slate Frame View")
74 Записывает в MinorTabConfig.TabTooltip значение LOCTEXT("SlateTabTitleTooltip", "Opens the Slate Frame View tab, allows for diagnostics  of a Slate frame.")
75 Записывает в MinorTabConfig.TabIcon значение FSlateIcon(FSlateInsightsStyle::Get().GetStyleSetName(), "SlateProfiler.Icon.Small")
76 Записывает в MinorTabConfig.WorkspaceGroup значение InOutExtender.GetWorkspaceGroup()
77 Записывает в MinorTabConfig.OnSpawnTab значение FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { TSharedRef<SSlateFrameSchematicView> Content = SNew(SSlateFrameSchematicView); SlateFrameSchematicView = Content; const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ Content ]; return DockTab; })
91 Вызывает InOutExtender.GetLayoutExtender().ExtendLayout(Private::FrameViewTab , ELayoutExtensionPosition::Before , FTabManager::FTab(Private::FrameViewTab, ETabState::ClosedTab))
```

<a id="sym-813233"></a>

## UE::SlateInsights::FSlateInsightsModule::RegisterTimingProfilerLayoutExtensions::__anon93f3f7e30102

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.cpp, строка 78 · function

```
UE::SlateInsights::FSlateInsightsModule::RegisterTimingProfilerLayoutExtensions::__anon93f3f7e30102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 78–89

```
77 Захват лямбды — [this]
79 Объявляет — TSharedRef<SSlateFrameSchematicView> Content = SNew(SSlateFrameSchematicView);
80 Записывает в SlateFrameSchematicView значение Content
82 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ Content ];
88 Возвращает DockTab
```

<a id="sym-813234"></a>

## IMPLEMENT_MODULE

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.cpp, строка 101 · prototype

```
IMPLEMENT_MODULE(UE::SlateInsights::FSlateInsightsModule,SlateInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-813235"></a>

## UE::SlateInsights::FSlateInsightsModule::Get

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.h, строка 24 · prototype

```
FSlateInsightsModule & UE::SlateInsights::FSlateInsightsModule::Get()
```

[Разбор связанной реализации](symbols-0814.md#sym-813228)

<a id="sym-813236"></a>

## UE::SlateInsights::FSlateInsightsModule::StartupModule

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.h, строка 27 · prototype

```
void UE::SlateInsights::FSlateInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0814.md#sym-813229)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-813237"></a>

## UE::SlateInsights::FSlateInsightsModule::ShutdownModule

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.h, строка 28 · prototype

```
void UE::SlateInsights::FSlateInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0814.md#sym-813230)

<a id="sym-813238"></a>

## UE::SlateInsights::FSlateInsightsModule::GetSlateFrameSchematicViewTab

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.h, строка 31 · prototype

```
TSharedPtr<SSlateFrameSchematicView> UE::SlateInsights::FSlateInsightsModule::GetSlateFrameSchematicViewTab(bool bInvoke)
```

[Разбор связанной реализации](symbols-0814.md#sym-813231)

<a id="sym-813239"></a>

## UE::SlateInsights::FSlateInsightsModule::RegisterTimingProfilerLayoutExtensions

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsModule.h, строка 34 · prototype

```
void UE::SlateInsights::FSlateInsightsModule::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0814.md#sym-813232)

<a id="sym-813240"></a>

## UE::SlateInsights::FSlateInsightsStyle::FSlateInsightsStyle

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsStyle.h, строка 22 · function

```
UE::SlateInsights::FSlateInsightsStyle::FSlateInsightsStyle()
```

AST · строки 22–52

```
23 Инициализирует — : FSlateStyleSet("SlateInsightsStyle")
25 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
26 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
27 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
29 Вызывает Set("SlateProfiler.Icon.Small", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_stats_40x", FVector2D(16.0f, 16.0f)))
31 Вызывает Set("SlateGraph.Color.WidgetCount", FLinearColor(FColorList::Aquamarine))
32 Вызывает Set("SlateGraph.Color.TickCount", FLinearColor(FColorList::BronzeII))
33 Вызывает Set("SlateGraph.Color.TimerCount", FLinearColor(FColorList::BlueViolet))
34 Вызывает Set("SlateGraph.Color.RepaintCount", FLinearColor(FColorList::CadetBlue))
35 Вызывает Set("SlateGraph.Color.VolatilePaintCount", FLinearColor(FColorList::MediumVioletRed))
36 Вызывает Set("SlateGraph.Color.PaintCount", FLinearColor(1.0f, 1.0f, 0.5f, 1.0f))
37 Вызывает Set("SlateGraph.Color.InvalidateCount", FLinearColor(FColorList::Orange))
38 Вызывает Set("SlateGraph.Color.RootInvalidateCount", FLinearColor(0.5f, 1.0f, 0.5f, 1.0f))
40 Объявляет — FSlateBrush* WhiteBrush = new FSlateBrush(*FCoreStyle::Get().GetBrush("GenericWhiteBox"));
41 Вызывает Set("Flag.Font", FCoreStyle::Get().GetFontStyle("NormalFont"))
42 Вызывает Set("Flag.WhiteBrush", WhiteBrush)
43 Вызывает Set("Flag.Color.Background", FCoreStyle::Get().GetSlateColor("InvertedForeground"))
44 Вызывает Set("Flag.Color.Selected", FCoreStyle::Get().GetSlateColor("SelectionColor"))
46 Вызывает Set("Callstack.TextBox", FEditableTextBoxStyle(FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("DarkEditableTextBox")) .SetBackgroundColor(FLinearColor(0.015f, 0.015f, 0.015f)) .SetForegroundColor(FLinearColor::White * 0.8f) )
51 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-813241"></a>

## UE::SlateInsights::FSlateInsightsStyle::Get

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsStyle.h, строка 54 · function

```
FSlateInsightsStyle & UE::SlateInsights::FSlateInsightsStyle::Get()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FSlateInsightsStyle Inst;
57 Возвращает Inst
```

<a id="sym-813242"></a>

## UE::SlateInsights::FSlateInsightsStyle::~FSlateInsightsStyle

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateInsightsStyle.h, строка 60 · function

```
UE::SlateInsights::FSlateInsightsStyle::~FSlateInsightsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-813243"></a>

## UE::SlateInsights::Message::FApplicationTickedMessage::FApplicationTickedMessage

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 16 · function

```
UE::SlateInsights::Message::FApplicationTickedMessage::FApplicationTickedMessage(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 16–29

```
17 Инициализирует — : DeltaTime(EventData.GetValue<float>("DeltaTime")) , WidgetCount(EventData.GetValue<uint32>("WidgetCount")) , TickCount(EventData.GetValue<uint32>("TickCount")) , TimerCount(EventData.GetValue<uint32>("TimerCount")) , RepaintCount(EventData.GetValue<uint32>("RepaintCount")) //, VolatilePaintCount(EventData.GetValue<uint32>("VolatilePaintCount")) , PaintCount(EventData.GetValue<uint32>("PaintCount")) , InvalidateCount(EventData.GetValue<uint32>("InvalidateCount")) , RootInvalidatedCount(EventData.GetValue<uint32>("RootInvalidatedCount")) , Flags(static_cast<ESlateTraceApplicationFlags>(EventData.GetValue<uint8>("SlateFlags")))
28 Операция — static_assert(sizeof(ESlateTraceApplicationFlags) == sizeof(uint8), "ESlateTraceApplicationFlags is not a uint8");
```

<a id="sym-813244"></a>

## UE::SlateInsights::Message::UE::SlateInsights::Message::FInvalidationCallstackMessage::FInvalidationCallstackMessage

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 31 · function

```
UE::SlateInsights::Message::UE::SlateInsights::Message::FInvalidationCallstackMessage::FInvalidationCallstackMessage(const UE::Trace::IAnalyzer::FEventData & EventData)
```

Передаёт управление EventData.GetString с аргументами "CallstackText", Callstack. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 31–35

```
34 Вызывает EventData.GetString("CallstackText", Callstack)
```

<a id="sym-813245"></a>

## UE::SlateInsights::Message::FWidgetInfo::FWidgetInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 37 · function

```
UE::SlateInsights::Message::FWidgetInfo::FWidgetInfo(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 37–45

```
38 Инициализирует — : WidgetId(EventData.GetValue<uint64>("WidgetId")) , Path() , DebugInfo() , EventIndex(0)
43 Вызывает EventData.GetString("Path", Path)
44 Вызывает EventData.GetString("DebugInfo", DebugInfo)
```

<a id="sym-813246"></a>

## UE::SlateInsights::Message::FWidgetUpdatedMessage::FWidgetUpdatedMessage

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 47 · function

```
UE::SlateInsights::Message::FWidgetUpdatedMessage::FWidgetUpdatedMessage(const UE::Trace::IAnalyzer::FEventData & EventData,const UE::Trace::IAnalyzer::FEventTime & EventTime)
```

AST · строки 47–54

```
48 Инициализирует — : WidgetId(EventData.GetValue<uint64>("WidgetId")) , Duration(EventTime.AsSeconds(EventData.GetValue<uint64>("CycleEnd")) - EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"))) , AffectedCount(EventData.GetValue<int32>("AffectedCount")) , UpdateFlags(static_cast<EWidgetUpdateFlags>(EventData.GetValue<uint8>("UpdateFlags")))
53 Операция — static_assert(sizeof(EWidgetUpdateFlags) == sizeof(uint8), "EWidgetUpdateFlags is not a uint8");
```

<a id="sym-813247"></a>

## UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 56 · function

```
FWidgetInvalidatedMessage UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromWidget(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 56–67

```
58 Операция — static_assert(sizeof(EInvalidateWidgetReason) == sizeof(uint8), "EInvalidateWidgetReason is not a uint8");
60 Объявляет — FWidgetInvalidatedMessage Message;
61 Записывает в Message.SourceCycle значение EventData.GetValue<uint64>("Cycle")
62 Записывает в Message.WidgetId значение EventData.GetValue<uint64>("WidgetId")
63 Записывает в Message.InvestigatorId значение EventData.GetValue<uint64>("InvestigatorId")
64 Записывает в Message.InvalidationReason значение static_cast<EInvalidateWidgetReason>(EventData.GetValue<uint8>("InvalidateWidgetReason"))
65 Вызывает EventData.GetString("ScriptTrace", Message.ScriptTrace)
66 Возвращает Message
```

<a id="sym-813248"></a>

## UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromRoot

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 69 · function

```
FWidgetInvalidatedMessage UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromRoot(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 69–78

```
71 Объявляет — FWidgetInvalidatedMessage Message;
72 Записывает в Message.SourceCycle значение EventData.GetValue<uint64>("Cycle")
73 Записывает в Message.WidgetId значение EventData.GetValue<uint64>("WidgetId")
74 Записывает в Message.InvestigatorId значение EventData.GetValue<uint64>("InvestigatorId")
75 Записывает в Message.InvalidationReason значение EInvalidateWidgetReason::Layout
76 Вызывает EventData.GetString("ScriptTrace", Message.ScriptTrace)
77 Возвращает Message
```

<a id="sym-813249"></a>

## UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromChildOrder

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 80 · function

```
FWidgetInvalidatedMessage UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromChildOrder(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 80–89

```
82 Объявляет — FWidgetInvalidatedMessage Message;
83 Записывает в Message.SourceCycle значение EventData.GetValue<uint64>("Cycle")
84 Записывает в Message.WidgetId значение EventData.GetValue<uint64>("WidgetId")
85 Записывает в Message.InvestigatorId значение EventData.GetValue<uint64>("InvestigatorId")
86 Записывает в Message.InvalidationReason значение EInvalidateWidgetReason::ChildOrder
87 Вызывает EventData.GetString("ScriptTrace", Message.ScriptTrace)
88 Возвращает Message
```

<a id="sym-813250"></a>

## UE::SlateInsights::FSlateProvider::FSlateProvider

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 93 · function

```
UE::SlateInsights::FSlateProvider::FSlateProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 93–103

```
94 Инициализирует — : Session(InSession) , WidgetTimelines(Session.GetLinearAllocator()) , ApplicationTickedTimeline(Session.GetLinearAllocator()) , WidgetUpdatedTimeline(Session.GetLinearAllocator()) , WidgetInvalidatedTimeline(Session.GetLinearAllocator()) , WidgetPaintTimelines(Session.GetLinearAllocator()) , WidgetUpdateStepsBufferNumber(0) , bAcceptWidgetUpdateStepsComand(true)
102 Пустое тело функции.
```

<a id="sym-813251"></a>

## UE::SlateInsights::FSlateProvider::AddApplicationTickedEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 105 · function

```
void UE::SlateInsights::FSlateProvider::AddApplicationTickedEvent(double Seconds,Message::FApplicationTickedMessage Message)
```

AST · строки 105–110

```
107 Вызывает Session.WriteAccessCheck()
109 Вызывает ApplicationTickedTimeline.EmplaceEvent(Seconds-Message.DeltaTime, Message)
```

<a id="sym-813252"></a>

## UE::SlateInsights::FSlateProvider::AddWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 112 · function

```
void UE::SlateInsights::FSlateProvider::AddWidget(double Seconds,uint64 WidgetId)
```

AST · строки 112–122

```
114 Вызывает Session.WriteAccessCheck()
116 Вызывает ensure(WidgetInfos.Find(WidgetId) == nullptr)
118 Объявляет — Message::FWidgetInfo Info;
119 Записывает в Info.WidgetId значение WidgetId
120 Записывает в Info.EventIndex значение WidgetTimelines.EmplaceBeginEvent(Seconds, WidgetId)
121 Вызывает WidgetInfos.Emplace(Info.WidgetId, MoveTemp(Info))
```

<a id="sym-813253"></a>

## UE::SlateInsights::FSlateProvider::SetWidgetInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 124 · function

```
void UE::SlateInsights::FSlateProvider::SetWidgetInfo(double Seconds,Message::FWidgetInfo Info)
```

AST · строки 124–138

```
126 Вызывает Session.WriteAccessCheck()
128 Если (Message::FWidgetInfo* FoundInfo = WidgetInfos.Find(Info.WidgetId))
130   Записывает в Info.EventIndex значение FoundInfo->EventIndex
131   Записывает в *FoundInfo значение MoveTemp(Info)
133 Иначе
135   Записывает в Info.EventIndex значение WidgetTimelines.EmplaceBeginEvent(Seconds, Info.WidgetId)
136   Вызывает WidgetInfos.Emplace(Info.WidgetId, MoveTemp(Info))
```

<a id="sym-813254"></a>

## UE::SlateInsights::FSlateProvider::RemoveWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 140 · function

```
void UE::SlateInsights::FSlateProvider::RemoveWidget(double Seconds,uint64 WidgetId)
```

AST · строки 140–148

```
142 Вызывает Session.WriteAccessCheck()
144 Если (Message::FWidgetInfo* FoundInfo = WidgetInfos.Find(WidgetId))
146   Вызывает WidgetTimelines.EndEvent(FoundInfo->EventIndex, Seconds)
```

<a id="sym-813255"></a>

## UE::SlateInsights::FSlateProvider::AddWidgetUpdatedEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 150 · function

```
void UE::SlateInsights::FSlateProvider::AddWidgetUpdatedEvent(double Seconds,Message::FWidgetUpdatedMessage UpdatedMessage)
```

AST · строки 150–155

```
152 Вызывает Session.WriteAccessCheck()
154 Вызывает WidgetUpdatedTimeline.EmplaceEvent(Seconds, UpdatedMessage)
```

<a id="sym-813256"></a>

## UE::SlateInsights::FSlateProvider::AddWidgetInvalidatedEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 157 · function

```
void UE::SlateInsights::FSlateProvider::AddWidgetInvalidatedEvent(double Seconds,Message::FWidgetInvalidatedMessage UpdatedMessage)
```

AST · строки 157–162

```
159 Вызывает Session.WriteAccessCheck()
161 Вызывает WidgetInvalidatedTimeline.EmplaceEvent(Seconds, UpdatedMessage)
```

<a id="sym-813257"></a>

## UE::SlateInsights::FSlateProvider::ProcessInvalidationCallstack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 164 · function

```
void UE::SlateInsights::FSlateProvider::ProcessInvalidationCallstack(Message::FInvalidationCallstackMessage CallstackMessage)
```

AST · строки 164–169

```
166 Вызывает Session.WriteAccessCheck()
168 Вызывает InvalidationCallstacks.Add(CallstackMessage.SourceCycle, CallstackMessage.Callstack)
```

<a id="sym-813258"></a>

## UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 171 · function

```
void UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps(const UE::Trace::IAnalyzer::FEventTime & EventTime,const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 171–277

```
173 Вызывает Session.WriteAccessCheck()
175 Объявляет — const UE::Trace::IAnalyzer::TArrayReader<uint8>& EventBuffer = EventData.GetArray<uint8>("Buffer");
176 Объявляет — uint32 BufferIndex = 0;
178 Объявляет — auto Readuint8 = [&EventBuffer, &BufferIndex]() -> uint8 { uint8 Result = EventBuffer[BufferIndex]; ++BufferIndex; return Result; };
185 Объявляет — auto Readuint32 = [&EventBuffer, &BufferIndex]() -> uint32 { uint32 Result = *reinterpret_cast<const uint32*>(EventBuffer.GetData() + BufferIndex); #if !PLATFORM_LITTLE_ENDIAN Algo::Reverse(&Result, sizeof(uint32)); #endif BufferIndex += sizeof(uint32); return Result; };
195 Объявляет — auto Readuint64 = [&EventBuffer, &BufferIndex]() -> uint64 { uint64 Result = *reinterpret_cast<const uint64*>(EventBuffer.GetData() + BufferIndex); #if !PLATFORM_LITTLE_ENDIAN Algo::Reverse(&Result, sizeof(uint64)); #endif BufferIndex += sizeof(uint64); return Result; };
205 Объявляет — auto HandleError = [this]() { while (WidgetUpdateStepsEventIndexes.Num()) { const TTuple<uint64, Message::FWidgetId> LastEntry = WidgetUpdateStepsEventIndexes.Pop(EAllowShrinking::No); WidgetPaintTimelines.EndEvent(LastEntry.Get<0>(), std::numeric_limits<double>::max()); } bAcceptWidgetUpdateStepsComand = false; };
215 Объявляет — uint8 kWidgetUpdateStepsCommand_NewRootPaint = 0xE0;
216 Объявляет — uint8 kWidgetUpdateStepsCommand_StartPaint = 0xE1;
217 Объявляет — uint8 kWidgetUpdateStepsCommand_EndPaint = 0xE2;
218 Объявляет — uint8 kWidgetUpdateStepsCommand_NewBuffer = 0xE7;
220 Объявляет — const uint8* Buffer = EventBuffer.GetData();
222 Если (EventBuffer.Num())
225   Если (EventBuffer[0] == kWidgetUpdateStepsCommand_NewBuffer)
227     Объявляет — const uint8 CommandId = Readuint8();
228     Вызывает check(CommandId == kWidgetUpdateStepsCommand_NewBuffer)
229     Объявляет — uint32 NewBufferIndex = Readuint32();
230     Если (NewBufferIndex != WidgetUpdateStepsBufferNumber + 1)
232       Вызывает HandleError()
234     Записывает в WidgetUpdateStepsBufferNumber значение NewBufferIndex
238 Цикл с условием — while(BufferIndex < EventBuffer.Num())
240   Объявляет — const uint8 CommandId = Readuint8();
241   Если (CommandId == kWidgetUpdateStepsCommand_StartPaint)
243     Объявляет — const uint64 Cycle = Readuint64();
244     Объявляет — const uint64 WidgetId = Readuint64();
245     Объявляет — const double Seconds = EventTime.AsSeconds(Cycle);
247     Если (bAcceptWidgetUpdateStepsComand)
249       Объявляет — Message::FWidgetUpdateStep WidgetUpdate;
250       Записывает в WidgetUpdate.WidgetId значение WidgetId
251       Записывает в WidgetUpdate.Depth значение WidgetUpdateStepsEventIndexes.Num()
252       Записывает в WidgetUpdate.UpdateStep значение Message::FWidgetUpdateStep::EUpdateStepType::Paint
253       Объявляет — uint64 EventIndex = WidgetPaintTimelines.EmplaceBeginEvent(Seconds, WidgetUpdate);
254       Вызывает WidgetUpdateStepsEventIndexes.Emplace(EventIndex, WidgetId)
257   Иначе
257     Если (CommandId == kWidgetUpdateStepsCommand_EndPaint)
259       Объявляет — const uint64 Cycle = Readuint64();
260       Объявляет — const double Seconds = EventTime.AsSeconds(Cycle);
261       Если (bAcceptWidgetUpdateStepsComand)
263         Объявляет — const TTuple<uint64, Message::FWidgetId> LastEntry = WidgetUpdateStepsEventIndexes.Pop(EAllowShrinking::No);
264         Вызывает WidgetPaintTimelines.EndEvent(LastEntry.Get<0>(), Seconds)
267     Иначе
267       Если (CommandId == kWidgetUpdateStepsCommand_NewRootPaint)
269         Вызывает HandleError()
270         Записывает в bAcceptWidgetUpdateStepsComand значение true
272       Иначе
274         Вызывает HandleError()
```

<a id="sym-813259"></a>

## UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0102

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 179 · function

```
uint8 UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0102()
```

Лямбда AST · строки 179–183

```
178 Захват лямбды — [&EventBuffer, &BufferIndex]
180 Объявляет — uint8 Result = EventBuffer[BufferIndex];
181 Операция — ++BufferIndex
182 Возвращает Result
```

<a id="sym-813260"></a>

## UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0202

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 186 · function

```
uint32 UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0202()
```

Лямбда AST · строки 186–193

```
185 Захват лямбды — [&EventBuffer, &BufferIndex]
187 Объявляет — uint32 Result = *reinterpret_cast<const uint32*>(EventBuffer.GetData() + BufferIndex);
188 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
189   Вызывает Algo::Reverse(&Result, sizeof(uint32))
191 Обновляет BufferIndex операцией += с sizeof(uint32)
192 Возвращает Result
```

<a id="sym-813261"></a>

## UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0302

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 196 · function

```
uint64 UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0302()
```

Лямбда AST · строки 196–203

```
195 Захват лямбды — [&EventBuffer, &BufferIndex]
197 Объявляет — uint64 Result = *reinterpret_cast<const uint64*>(EventBuffer.GetData() + BufferIndex);
198 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
199   Вызывает Algo::Reverse(&Result, sizeof(uint64))
201 Обновляет BufferIndex операцией += с sizeof(uint64)
202 Возвращает Result
```

<a id="sym-813262"></a>

## UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0402

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.cpp, строка 206 · function

```
UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps::__anon0c2c3d9f0402()
```

Лямбда AST · строки 206–213

```
205 Захват лямбды — [this]
207 Цикл с условием — while (WidgetUpdateStepsEventIndexes.Num())
209   Объявляет — const TTuple<uint64, Message::FWidgetId> LastEntry = WidgetUpdateStepsEventIndexes.Pop(EAllowShrinking::No);
210   Вызывает WidgetPaintTimelines.EndEvent(LastEntry.Get<0>(), std::numeric_limits<double>::max())
212 Записывает в bAcceptWidgetUpdateStepsComand значение false
```

<a id="sym-813263"></a>

## UE::SlateInsights::Message::FWidgetId::FWidgetId

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 33 · function

```
UE::SlateInsights::Message::FWidgetId::FWidgetId()
```

AST · строки 33–33

```
33 Инициализирует — : Value(0)
33 Пустое тело функции.
```

<a id="sym-813264"></a>

## UE::SlateInsights::Message::FWidgetId::FWidgetId

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 35 · function

```
UE::SlateInsights::Message::FWidgetId::FWidgetId(T InValue)
```

AST · строки 35–35

```
35 Инициализирует — : Value(InValue)
35 Пустое тело функции.
```

<a id="sym-813265"></a>

## UE::SlateInsights::Message::FWidgetId::operator bool

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 36 · function

```
UE::SlateInsights::Message::FWidgetId::operator bool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

Границы Ctags · строки 36–36

```
36 Возвращает Value != 0
```

<a id="sym-813266"></a>

## UE::SlateInsights::Message::FWidgetId::GetValue

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 37 · function

```
uint64 UE::SlateInsights::Message::FWidgetId::GetValue() const
```

AST · строки 37–37

```
37 Возвращает Value
```

<a id="sym-813267"></a>

## UE::SlateInsights::Message::GetTypeHash

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 38 · function

```
uint32 UE::SlateInsights::Message::GetTypeHash(const FWidgetId & Key)
```

AST · строки 38–38

```
38 Возвращает ::GetTypeHash(Key.Value)
```

<a id="sym-813268"></a>

## UE::SlateInsights::Message::operator ==

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 39 · function

```
bool UE::SlateInsights::Message::operator ==(const FWidgetId A,const FWidgetId B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 39–39

```
39 Возвращает A.Value == B.Value
```

<a id="sym-813269"></a>

## UE::SlateInsights::Message::operator !=

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 40 · function

```
bool UE::SlateInsights::Message::operator !=(const FWidgetId A,const FWidgetId B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 40–40

```
40 Возвращает A.Value != B.Value
```

<a id="sym-813270"></a>

## UE::SlateInsights::Message::FWidgetInfo::FWidgetInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 50 · prototype

```
UE::SlateInsights::Message::FWidgetInfo::FWidgetInfo()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-813271"></a>

## UE::SlateInsights::Message::FWidgetInfo::FWidgetInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 51 · prototype

```
UE::SlateInsights::Message::FWidgetInfo::FWidgetInfo(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0814.md#sym-813245)

<a id="sym-813272"></a>

## UE::SlateInsights::Message::operator ==

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 52 · function

```
bool UE::SlateInsights::Message::operator ==(const FWidgetInfo & A,FWidgetId B)
```

Результат определяет оператор == для левого операнда A.WidgetId и правого операнда B.

AST · строки 52–52

```
52 Возвращает A.WidgetId == B
```

<a id="sym-813273"></a>

## UE::SlateInsights::Message::FWidgetUpdatedMessage::FWidgetUpdatedMessage

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 65 · prototype

```
UE::SlateInsights::Message::FWidgetUpdatedMessage::FWidgetUpdatedMessage(const UE::Trace::IAnalyzer::FEventData & EventData,const UE::Trace::IAnalyzer::FEventTime & EventTime)
```

[Разбор связанной реализации](symbols-0814.md#sym-813246)

<a id="sym-813274"></a>

## UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 78 · prototype

```
FWidgetInvalidatedMessage UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromWidget(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0814.md#sym-813247)

<a id="sym-813275"></a>

## UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromRoot

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 79 · prototype

```
FWidgetInvalidatedMessage UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromRoot(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0814.md#sym-813248)

<a id="sym-813276"></a>

## UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromChildOrder

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 80 · prototype

```
FWidgetInvalidatedMessage UE::SlateInsights::Message::FWidgetInvalidatedMessage::FromChildOrder(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0814.md#sym-813249)

<a id="sym-813277"></a>

## UE::SlateInsights::Message::FApplicationTickedMessage::FApplicationTickedMessage

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 96 · prototype

```
UE::SlateInsights::Message::FApplicationTickedMessage::FApplicationTickedMessage(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0814.md#sym-813243)

<a id="sym-813278"></a>

## UE::SlateInsights::Message::FInvalidationCallstackMessage::FInvalidationCallstackMessage

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 104 · prototype

```
UE::SlateInsights::Message::FInvalidationCallstackMessage::FInvalidationCallstackMessage(const Trace::IAnalyzer::FEventData & EventData)
```

Реализация для этой записи пока не установлена.

<a id="sym-813279"></a>

## UE::SlateInsights::FSlateProvider::FSlateProvider

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 122 · prototype

```
UE::SlateInsights::FSlateProvider::FSlateProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813250)

<a id="sym-813280"></a>

## UE::SlateInsights::FSlateProvider::AddWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 125 · prototype

```
void UE::SlateInsights::FSlateProvider::AddWidget(double Seconds,uint64 WidgetId)
```

[Разбор связанной реализации](symbols-0814.md#sym-813252)

<a id="sym-813281"></a>

## UE::SlateInsights::FSlateProvider::SetWidgetInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 126 · prototype

```
void UE::SlateInsights::FSlateProvider::SetWidgetInfo(double Seconds,Message::FWidgetInfo Info)
```

[Разбор связанной реализации](symbols-0814.md#sym-813253)

<a id="sym-813282"></a>

## UE::SlateInsights::FSlateProvider::RemoveWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 127 · prototype

```
void UE::SlateInsights::FSlateProvider::RemoveWidget(double Seconds,uint64 WidgetId)
```

[Разбор связанной реализации](symbols-0814.md#sym-813254)

<a id="sym-813283"></a>

## UE::SlateInsights::FSlateProvider::AddApplicationTickedEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 130 · prototype

```
void UE::SlateInsights::FSlateProvider::AddApplicationTickedEvent(double Seconds,Message::FApplicationTickedMessage Message)
```

[Разбор связанной реализации](symbols-0814.md#sym-813251)

<a id="sym-813284"></a>

## UE::SlateInsights::FSlateProvider::AddWidgetUpdatedEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 131 · prototype

```
void UE::SlateInsights::FSlateProvider::AddWidgetUpdatedEvent(double Seconds,Message::FWidgetUpdatedMessage UpdatedMessage)
```

[Разбор связанной реализации](symbols-0814.md#sym-813255)

<a id="sym-813285"></a>

## UE::SlateInsights::FSlateProvider::AddWidgetInvalidatedEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 132 · prototype

```
void UE::SlateInsights::FSlateProvider::AddWidgetInvalidatedEvent(double Seconds,Message::FWidgetInvalidatedMessage InvalidatedMessage)
```

[Разбор связанной реализации](symbols-0814.md#sym-813256)

<a id="sym-813286"></a>

## UE::SlateInsights::FSlateProvider::ProcessInvalidationCallstack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 133 · prototype

```
void UE::SlateInsights::FSlateProvider::ProcessInvalidationCallstack(Message::FInvalidationCallstackMessage InvalidatedMessage)
```

[Разбор связанной реализации](symbols-0814.md#sym-813257)

<a id="sym-813287"></a>

## UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 134 · prototype

```
void UE::SlateInsights::FSlateProvider::ProcessWidgetUpdateSteps(const UE::Trace::IAnalyzer::FEventTime & EventTime,const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0814.md#sym-813258)

<a id="sym-813288"></a>

## UE::SlateInsights::FSlateProvider::GetApplicationTickedTimeline

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 138 · function

```
const FApplicationTickedTimeline & UE::SlateInsights::FSlateProvider::GetApplicationTickedTimeline() const
```

Границы Ctags · строки 138–142

```
140 Вызывает Session.ReadAccessCheck()
141 Возвращает ApplicationTickedTimeline
```

<a id="sym-813289"></a>

## UE::SlateInsights::FSlateProvider::GetWidgetUpdatedTimeline

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 146 · function

```
const FWidgetUpdatedTimeline & UE::SlateInsights::FSlateProvider::GetWidgetUpdatedTimeline() const
```

Границы Ctags · строки 146–150

```
148 Вызывает Session.ReadAccessCheck()
149 Возвращает WidgetUpdatedTimeline
```

<a id="sym-813290"></a>

## UE::SlateInsights::FSlateProvider::GetWidgetInvalidatedTimeline

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 154 · function

```
const FWidgetInvalidatedTimeline & UE::SlateInsights::FSlateProvider::GetWidgetInvalidatedTimeline() const
```

Границы Ctags · строки 154–158

```
156 Вызывает Session.ReadAccessCheck()
157 Возвращает WidgetInvalidatedTimeline
```

<a id="sym-813291"></a>

## UE::SlateInsights::FSlateProvider::GetWidgetTimeline

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 162 · function

```
const FWidgetTimeline & UE::SlateInsights::FSlateProvider::GetWidgetTimeline() const
```

Границы Ctags · строки 162–166

```
164 Вызывает Session.ReadAccessCheck()
165 Возвращает WidgetTimelines
```

<a id="sym-813292"></a>

## UE::SlateInsights::FSlateProvider::GetWidgetUpdateStepsTimeline

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 170 · function

```
const FWidgetUpdateStepsTimeline UE::SlateInsights::FSlateProvider::GetWidgetUpdateStepsTimeline() const
```

AST · строки 170–174

```
172 Вызывает Session.ReadAccessCheck()
173 Возвращает WidgetPaintTimelines
```

<a id="sym-813293"></a>

## UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::TScopedEnumerateOutsideRange

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 180 · function

```
UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::TScopedEnumerateOutsideRange(const T & InTimeline)
```

AST · строки 180–184

```
181 Инициализирует — : Timeline(InTimeline)
183 Вызывает const_cast<T&>(Timeline).SetEnumerateOutsideRange(true)
```

<a id="sym-813294"></a>

## UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::~TScopedEnumerateOutsideRange

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 185 · function

```
UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::~TScopedEnumerateOutsideRange()
```

AST · строки 185–188

```
187 Вызывает const_cast<T&>(Timeline).SetEnumerateOutsideRange(false)
```

<a id="sym-813295"></a>

## UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::TScopedEnumerateOutsideRange

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 189 · prototype

```
UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::TScopedEnumerateOutsideRange(const TScopedEnumerateOutsideRange &)
```

Явное объявление · строки 189–189

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-813296"></a>

## UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::operator =

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 190 · prototype

```
TScopedEnumerateOutsideRange & UE::SlateInsights::FSlateProvider::TScopedEnumerateOutsideRange::operator =(const TScopedEnumerateOutsideRange &)
```

Явное объявление · строки 190–190

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-813297"></a>

## UE::SlateInsights::FSlateProvider::FindWidget

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 196 · function

```
const Message::FWidgetInfo * UE::SlateInsights::FSlateProvider::FindWidget(Message::FWidgetId WidgetId) const
```

Возвращает результат WidgetInfos.Find с аргументами WidgetId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает WidgetInfos.Find(WidgetId)
```

<a id="sym-813298"></a>

## UE::SlateInsights::FSlateProvider::FindInvalidationCallstack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateProvider.h, строка 202 · function

```
const FString * UE::SlateInsights::FSlateProvider::FindInvalidationCallstack(uint64 SourceCycle) const
```

Возвращает результат InvalidationCallstacks.Find с аргументами SourceCycle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает InvalidationCallstacks.Find(SourceCycle)
```

<a id="sym-813299"></a>

## UE::SlateInsights::FSlateTimingViewExtender::OnBeginSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.cpp, строка 13 · function

```
void UE::SlateInsights::FSlateTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 13–27

```
15 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
16 Если (PerSessionData == nullptr)
18   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
19   Записывает в PerSessionData->SharedData значение MakeUnique<FSlateTimingViewSession>()
21   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
23 Иначе
25   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
```

<a id="sym-813300"></a>

## UE::SlateInsights::FSlateTimingViewExtender::OnEndSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.cpp, строка 29 · function

```
void UE::SlateInsights::FSlateTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 29–38

```
31 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
32 Если (PerSessionData != nullptr)
34   Вызывает PerSessionData->SharedData->OnEndSession(InSession)
37 Вызывает PerSessionDataMap.Remove(&InSession)
```

<a id="sym-813301"></a>

## UE::SlateInsights::FSlateTimingViewExtender::Tick

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.cpp, строка 40 · function

```
void UE::SlateInsights::FSlateTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 40–47

```
42 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
43 Если (PerSessionData != nullptr)
45   Вызывает PerSessionData->SharedData->Tick(InSession, InAnalysisSession)
```

<a id="sym-813302"></a>

## UE::SlateInsights::FSlateTimingViewExtender::ExtendFilterMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.cpp, строка 49 · function

```
void UE::SlateInsights::FSlateTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 49–56

```
51 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
52 Если (PerSessionData != nullptr)
54   Вызывает PerSessionData->SharedData->ExtendFilterMenu(InMenuBuilder)
```

<a id="sym-813303"></a>

## UE::SlateInsights::FSlateTimingViewExtender::OnBeginSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.h, строка 22 · prototype

```
void UE::SlateInsights::FSlateTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813299)

Комментарий исходника

```
~ Begin UE::Insights::Timing::ITimingViewExtender interface
```

<a id="sym-813304"></a>

## UE::SlateInsights::FSlateTimingViewExtender::OnEndSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.h, строка 23 · prototype

```
void UE::SlateInsights::FSlateTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813300)

<a id="sym-813305"></a>

## UE::SlateInsights::FSlateTimingViewExtender::Tick

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.h, строка 24 · prototype

```
void UE::SlateInsights::FSlateTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813301)

<a id="sym-813306"></a>

## UE::SlateInsights::FSlateTimingViewExtender::ExtendFilterMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewExtender.h, строка 25 · prototype

```
void UE::SlateInsights::FSlateTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0814.md#sym-813302)

<a id="sym-813307"></a>

## UE::SlateInsights::FSlateTimingViewSession::FSlateTimingViewSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 23 · function

```
UE::SlateInsights::FSlateTimingViewSession::FSlateTimingViewSession()
```

AST · строки 23–28

```
24 Инициализирует — : AnalysisSession(nullptr) , bApplicationTracksEnabled(true) , bWidgetUpdateStepsTracksEnabled(false)
27 Пустое тело функции.
```

<a id="sym-813308"></a>

## UE::SlateInsights::FSlateTimingViewSession::OnBeginSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 30 · function

```
void UE::SlateInsights::FSlateTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 30–38

```
32 Если (InTimingViewSession.GetName() == FInsightsManagerTabs::TimingProfilerTabId)
34   Записывает в TimingViewSession значение &InTimingViewSession
37 Вызывает SlateFrameGraphTrack.Reset()
```

<a id="sym-813309"></a>

## UE::SlateInsights::FSlateTimingViewSession::OnEndSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 40 · function

```
void UE::SlateInsights::FSlateTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 40–54

```
42 Если (&InTimingViewSession != TimingViewSession)
44   Завершает вызов без значения
47 Объявляет — const bool bInvoke = false;
48 Если (TSharedPtr<SSlateFrameSchematicView> SchematicView = FSlateInsightsModule::Get().GetSlateFrameSchematicViewTab(bInvoke))
50   Вызывает SchematicView->SetSession(nullptr, nullptr)
52 Вызывает SlateFrameGraphTrack.Reset()
53 Записывает в TimingViewSession значение nullptr
```

<a id="sym-813310"></a>

## UE::SlateInsights::FSlateTimingViewSession::Tick

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 56 · function

```
void UE::SlateInsights::FSlateTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 56–108

```
58 Если (&InTimingViewSession != TimingViewSession)
60   Завершает вызов без значения
63 Записывает в AnalysisSession значение &InAnalysisSession
65 Объявляет — const FSlateProvider* SlateProvider = InAnalysisSession.ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
67 Если (SlateProvider)
69   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(GetAnalysisSession());
72   Объявляет — const FSlateProvider::FWidgetUpdateStepsTimeline& StepsTimeline = SlateProvider->GetWidgetUpdateStepsTimeline();
73   Если (StepsTimeline.GetEventCount() > 0 && !WidgetUpdateStepsGraphTrack.IsValid())
75     Записывает в WidgetUpdateStepsGraphTrack значение MakeShared<FSlateWidgetUpdateStepsTimingTrack>(*this)
76     Вызывает WidgetUpdateStepsGraphTrack->SetVisibilityFlag(bWidgetUpdateStepsTracksEnabled)
78     Вызывает InTimingViewSession.AddScrollableTrack(WidgetUpdateStepsGraphTrack)
79     Вызывает InTimingViewSession.InvalidateScrollableTracksOrder()
83   Объявляет — const FSlateProvider::FApplicationTickedTimeline& TickedTimeline = SlateProvider->GetApplicationTickedTimeline();
84   Если (TickedTimeline.GetEventCount() > 0 && !SlateFrameGraphTrack.IsValid())
86     Записывает в SlateFrameGraphTrack значение MakeShared<FSlateFrameGraphTrack>(*this)
87     Вызывает SlateFrameGraphTrack->SetVisibilityFlag(bApplicationTracksEnabled)
89     Вызывает InTimingViewSession.AddScrollableTrack(SlateFrameGraphTrack)
90     Вызывает InTimingViewSession.InvalidateScrollableTracksOrder()
92     Объявляет — const bool bInvoke = false;
93     Если (TSharedPtr<SSlateFrameSchematicView> SchematicView = FSlateInsightsModule::Get().GetSlateFrameSchematicViewTab(bInvoke))
95       Вызывает SchematicView->SetSession(&InTimingViewSession, &InAnalysisSession)
99   Объявляет — const bool bInvoke = false;
100   Если (TSharedPtr<SSlateFrameSchematicView> SchematicView = FSlateInsightsModule::Get().GetSlateFrameSchematicViewTab(bInvoke))
102     Если (!SchematicView->IsSessionSet())
104       Вызывает SchematicView->SetSession(&InTimingViewSession, &InAnalysisSession)
```

<a id="sym-813311"></a>

## UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 110 · function

```
void UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 110–140

```
112 Вызывает InMenuBuilder.BeginSection("SlateTracks", LOCTEXT("SlateHeader", "Slate"))
114 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("SlateTickTracks", "Frame Info"), LOCTEXT("SlateTickTracks_Tooltip", "Show/hide the Slate Frame Info track"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSlateTimingViewSession::ToggleSlateTrack), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bApplicationTracksEnabled; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
126 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("SlateUpdateStepsTracks", "Update Steps"), LOCTEXT("SlateUpdateStepsTracks_Tooltip", "Show/hide the Layout/Paint track"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSlateTimingViewSession::ToggleWidgetUpdateTrack), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bWidgetUpdateStepsTracksEnabled; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
139 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-813312"></a>

## UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu::__anon2aa31b7b0102

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 121 · function

```
UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu::__anon2aa31b7b0102()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this]
121 Возвращает bApplicationTracksEnabled
```

<a id="sym-813313"></a>

## UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu::__anon2aa31b7b0202

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 133 · function

```
UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu::__anon2aa31b7b0202()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Возвращает bWidgetUpdateStepsTracksEnabled
```

<a id="sym-813314"></a>

## UE::SlateInsights::FSlateTimingViewSession::ToggleSlateTrack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 142 · function

```
void UE::SlateInsights::FSlateTimingViewSession::ToggleSlateTrack()
```

AST · строки 142–150

```
144 Записывает в bApplicationTracksEnabled значение !bApplicationTracksEnabled
146 Если (SlateFrameGraphTrack)
148   Вызывает SlateFrameGraphTrack->SetVisibilityFlag(bApplicationTracksEnabled)
```

<a id="sym-813315"></a>

## UE::SlateInsights::FSlateTimingViewSession::ToggleWidgetUpdateTrack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 152 · function

```
void UE::SlateInsights::FSlateTimingViewSession::ToggleWidgetUpdateTrack()
```

AST · строки 152–160

```
154 Записывает в bWidgetUpdateStepsTracksEnabled значение !bWidgetUpdateStepsTracksEnabled
156 Если (WidgetUpdateStepsGraphTrack)
158   Вызывает WidgetUpdateStepsGraphTrack->SetVisibilityFlag(bWidgetUpdateStepsTracksEnabled)
```

<a id="sym-813316"></a>

## UE::SlateInsights::FSlateTimingViewSession::OpenSlateFrameTab

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.cpp, строка 162 · function

```
void UE::SlateInsights::FSlateTimingViewSession::OpenSlateFrameTab() const
```

AST · строки 162–172

```
164 Если (TimingViewSession && AnalysisSession)
166   Объявляет — const bool bInvoke = true;
167   Если (TSharedPtr<SSlateFrameSchematicView> SchematicView = FSlateInsightsModule::Get().GetSlateFrameSchematicViewTab(bInvoke))
169     Вызывает SchematicView->SetSession(TimingViewSession, AnalysisSession)
```

<a id="sym-813317"></a>

## UE::SlateInsights::FSlateTimingViewSession::FSlateTimingViewSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 23 · prototype

```
UE::SlateInsights::FSlateTimingViewSession::FSlateTimingViewSession()
```

[Разбор связанной реализации](symbols-0814.md#sym-813307)

<a id="sym-813318"></a>

## UE::SlateInsights::FSlateTimingViewSession::OnBeginSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 25 · prototype

```
void UE::SlateInsights::FSlateTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813308)

<a id="sym-813319"></a>

## UE::SlateInsights::FSlateTimingViewSession::OnEndSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 26 · prototype

```
void UE::SlateInsights::FSlateTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813309)

<a id="sym-813320"></a>

## UE::SlateInsights::FSlateTimingViewSession::Tick

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 27 · prototype

```
void UE::SlateInsights::FSlateTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0814.md#sym-813310)

<a id="sym-813321"></a>

## UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 28 · prototype

```
void UE::SlateInsights::FSlateTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0814.md#sym-813311)

<a id="sym-813322"></a>

## UE::SlateInsights::FSlateTimingViewSession::GetAnalysisSession

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 31 · function

```
const TraceServices::IAnalysisSession & UE::SlateInsights::FSlateTimingViewSession::GetAnalysisSession() const
```

Границы Ctags · строки 31–34

```
33 Возвращает *AnalysisSession
```

<a id="sym-813323"></a>

## UE::SlateInsights::FSlateTimingViewSession::IsAnalysisSessionValid

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 37 · function

```
bool UE::SlateInsights::FSlateTimingViewSession::IsAnalysisSessionValid() const
```

Результат определяет оператор != для левого операнда AnalysisSession и правого операнда nullptr.

AST · строки 37–40

```
39 Возвращает AnalysisSession != nullptr
```

<a id="sym-813324"></a>

## UE::SlateInsights::FSlateTimingViewSession::ToggleSlateTrack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 43 · prototype

```
void UE::SlateInsights::FSlateTimingViewSession::ToggleSlateTrack()
```

[Разбор связанной реализации](symbols-0814.md#sym-813314)

Комментарий исходника

```
Show/Hide the slate track
```

<a id="sym-813325"></a>

## UE::SlateInsights::FSlateTimingViewSession::ToggleWidgetUpdateTrack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 46 · prototype

```
void UE::SlateInsights::FSlateTimingViewSession::ToggleWidgetUpdateTrack()
```

[Разбор связанной реализации](symbols-0814.md#sym-813315)

Комментарий исходника

```
Show/Hide the Update track
```

<a id="sym-813326"></a>

## UE::SlateInsights::FSlateTimingViewSession::OpenSlateFrameTab

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 49 · prototype

```
void UE::SlateInsights::FSlateTimingViewSession::OpenSlateFrameTab() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813316)

Комментарий исходника

```
Open a resume of the frame
```

<a id="sym-813327"></a>

## UE::SlateInsights::FSlateTimingViewSession::GetTimingView

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTimingViewSession.h, строка 52 · function

```
UE::Insights::Timing::ITimingViewSession * UE::SlateInsights::FSlateTimingViewSession::GetTimingView() const
```

AST · строки 52–55

```
54 Возвращает TimingViewSession
```

<a id="sym-813328"></a>

## UE::SlateInsights::FSlateTraceModule::GetModuleInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.cpp, строка 14 · function

```
void UE::SlateInsights::FSlateTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 14–18

```
16 Записывает в OutModuleInfo.Name значение ModuleName
17 Записывает в OutModuleInfo.DisplayName значение TEXT("Slate")
```

<a id="sym-813329"></a>

## UE::SlateInsights::FSlateTraceModule::OnAnalysisBegin

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.cpp, строка 20 · function

```
void UE::SlateInsights::FSlateTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 20–26

```
22 Объявляет — TSharedPtr<FSlateProvider> SlateProvider = MakeShared<FSlateProvider>(InSession);
23 Вызывает InSession.AddProvider(FSlateProvider::ProviderName, SlateProvider)
25 Вызывает InSession.AddAnalyzer(new FSlateAnalyzer(InSession, *SlateProvider))
```

<a id="sym-813330"></a>

## UE::SlateInsights::FSlateTraceModule::GetLoggers

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.cpp, строка 28 · function

```
void UE::SlateInsights::FSlateTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 28–31

```
30 Вызывает OutLoggers.Add(TEXT("Slate"))
```

<a id="sym-813331"></a>

## UE::SlateInsights::FSlateTraceModule::GenerateReports

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.cpp, строка 33 · function

```
void UE::SlateInsights::FSlateTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-813332"></a>

## UE::SlateInsights::FSlateTraceModule::GetModuleInfo

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.h, строка 18 · prototype

```
void UE::SlateInsights::FSlateTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0814.md#sym-813328)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-813333"></a>

## UE::SlateInsights::FSlateTraceModule::OnAnalysisBegin

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.h, строка 19 · prototype

```
void UE::SlateInsights::FSlateTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0814.md#sym-813329)

<a id="sym-813334"></a>

## UE::SlateInsights::FSlateTraceModule::GetLoggers

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.h, строка 20 · prototype

```
void UE::SlateInsights::FSlateTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0814.md#sym-813330)

<a id="sym-813335"></a>

## UE::SlateInsights::FSlateTraceModule::GenerateReports

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.h, строка 21 · prototype

```
void UE::SlateInsights::FSlateTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0814.md#sym-813331)

<a id="sym-813336"></a>

## UE::SlateInsights::FSlateTraceModule::GetCommandLineArgument

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateTraceModule.h, строка 22 · function

```
const TCHAR * UE::SlateInsights::FSlateTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "slatetrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("slatetrace")
```

<a id="sym-813337"></a>

## UE::SlateInsights::FWidgetPaintTimingEvent::FWidgetPaintTimingEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 29 · function

```
UE::SlateInsights::FWidgetPaintTimingEvent::FWidgetPaintTimingEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InStartTime,double InEndTime,uint32 InDepth,Message::FWidgetUpdateStep InWidgetPaint)
```

AST · строки 29–34

```
30 Инициализирует — : FTimingEvent(InTrack, InStartTime, InEndTime, InDepth) , WidgetPaint(InWidgetPaint)
32 Пустое тело функции.
```

<a id="sym-813338"></a>

## UE::SlateInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 40 · function

```
FWidgetPaintTimingEvent UE::SlateInsights::INSIGHTS_IMPLEMENT_RTTI(FSlateWidgetUpdateStepsTimingTrack)
```

Границы Ctags · строки 40–47

```
46 Пустое тело функции.
```

<a id="sym-813339"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildDrawState

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 49 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 49–99

```
51 Объявляет — const FSlateProvider* SlateProvider = SharedData.GetAnalysisSession().ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
52 Если (SlateProvider == nullptr)
54   Завершает вызов без значения
57 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
59 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
61 Если (bShowPaintEvent)
63   Объявляет — const FSlateProvider::FWidgetUpdateStepsTimeline& GraphTimeline = SlateProvider->GetWidgetUpdateStepsTimeline();
64   Объявляет — bool bContinueOnSmallEvent = false;
65   Вызывает GraphTimeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &Viewport, SlateProvider, &bContinueOnSmallEvent](double GraphStartTime, double GraphEndTime, uint32, const Message::FWidgetUpdateStep& MessageEvent) { const float EventDX = Viewport.GetViewportDXForDuration(GraphEndTime - GraphStartTime); if (!bShowChildWhenTrackIsTooSmall) { static const float kSmallEvent = 15.f; if (MessageEvent.Depth == 0 && EventDX < kSmallEvent) { bContinueOnSmallEvent = true; } if (bContinueOnSmallEvent && MessageEvent.Depth != 0) { return TraceServices::EEventEnumerate::Continue; } } if (const Message::FWidgetInfo* WigetInfo = SlateProvider->FindWidget(MessageEvent.WidgetId)) { const uint32 Color = (FTimingEvent::ComputeEventColor(*WigetInfo->DebugInfo) & 0xFF00FFFF) | 0xFFCF0000; Builder.AddEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, *WigetInfo->DebugInfo, 0, Color); } else { Builder.AddEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, TEXT("None"), 0, 0xFFCF0000); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-813340"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildDrawState::__anon706a62670102

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 67 · function

```
UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildDrawState::__anon706a62670102(double GraphStartTime, double GraphEndTime, uint32, const Message::FWidgetUpdateStep& MessageEvent)
```

Лямбда AST · строки 67–97

```
66 Захват лямбды — [this, &Builder, &Viewport, SlateProvider, &bContinueOnSmallEvent]
68 Объявляет — const float EventDX = Viewport.GetViewportDXForDuration(GraphEndTime - GraphStartTime);
70 Если (!bShowChildWhenTrackIsTooSmall)
72   Объявляет — static const float kSmallEvent = 15.f;
73   Если (MessageEvent.Depth == 0 && EventDX < kSmallEvent)
75     Записывает в bContinueOnSmallEvent значение true
78   Если (bContinueOnSmallEvent && MessageEvent.Depth != 0)
81     Возвращает TraceServices::EEventEnumerate::Continue
85 Если (const Message::FWidgetInfo* WigetInfo = SlateProvider->FindWidget(MessageEvent.WidgetId))
87   Объявляет — const uint32 Color = (FTimingEvent::ComputeEventColor(*WigetInfo->DebugInfo) & 0xFF00FFFF) | 0xFFCF0000;
88   Вызывает Builder.AddEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, *WigetInfo->DebugInfo, 0, Color)
90 Иначе
92   Вызывает Builder.AddEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, TEXT("None"), 0, 0xFFCF0000)
96 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-813341"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 101 · function

```
const TSharedPtr<const ITimingEvent> UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 InDepth) const
```

AST · строки 101–162

```
103 Объявляет — const FSlateProvider* SlateProvider = SharedData.GetAnalysisSession().ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
104 Если (SlateProvider == nullptr)
106   Возвращает nullptr
109 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
111 Объявляет — double Delta = 2.0 * SecondsPerPixel;
112 Объявляет — Message::FWidgetUpdateStep BestMatchEvent;
113 Объявляет — double BestGraphStartTime = 0.0;
114 Объявляет — double BestGraphEndTime = 0.0;
115 Объявляет — uint32 BestDepth = 0.0;
116 Объявляет — auto SetBestMatchEvent = [&BestMatchEvent, &BestGraphStartTime, &BestGraphEndTime, &BestDepth](double GraphStartTime, double GraphEndTime, uint32 Depth, const Message::FWidgetUpdateStep& MessageEvent) { BestMatchEvent = MessageEvent; BestGraphStartTime = GraphStartTime; BestGraphEndTime = GraphEndTime; BestDepth = Depth; };
124 Если (bShowPaintEvent)
126   Объявляет — const FSlateProvider::FWidgetUpdateStepsTimeline& GraphTimeline = SlateProvider->GetWidgetUpdateStepsTimeline();
127   Вызывает GraphTimeline.EnumerateEvents(InTime - Delta, InTime + Delta, [InTime, &Delta, &InDepth, &SetBestMatchEvent] (double GraphStartTime, double GraphEndTime, uint32, const Message::FWidgetUpdateStep& MessageEvent) { if (GraphStartTime <= InTime && GraphEndTime >= InTime && InDepth == MessageEvent.Depth) { Delta = 0.0f; SetBestMatchEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, MessageEvent); return TraceServices::EEventEnumerate::Stop; } double DeltaLeft = InTime - GraphEndTime; if (DeltaLeft >= 0 && DeltaLeft < Delta && InDepth == MessageEvent.Depth) { Delta = DeltaLeft; SetBestMatchEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, MessageEvent); } double DeltaRight = GraphStartTime - InTime; if (DeltaRight >= 0 && DeltaRight < Delta && InDepth == MessageEvent.Depth) { Delta = DeltaRight; SetBestMatchEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, MessageEvent); } return TraceServices::EEventEnumerate::Continue; })
155   Если (Delta < 2.0 * SecondsPerPixel)
157     Возвращает MakeShared<FWidgetPaintTimingEvent>(SharedThis(this), BestGraphStartTime, BestGraphEndTime, BestDepth, BestMatchEvent)
161 Возвращает nullptr
```

<a id="sym-813342"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent::__anon706a62670202

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 117 · function

```
UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent::__anon706a62670202(double GraphStartTime, double GraphEndTime, uint32 Depth, const Message::FWidgetUpdateStep& MessageEvent)
```

Лямбда AST · строки 117–122

```
116 Захват лямбды — [&BestMatchEvent, &BestGraphStartTime, &BestGraphEndTime, &BestDepth]
118 Записывает в BestMatchEvent значение MessageEvent
119 Записывает в BestGraphStartTime значение GraphStartTime
120 Записывает в BestGraphEndTime значение GraphEndTime
121 Записывает в BestDepth значение Depth
```

<a id="sym-813343"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent::__anon706a62670302

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 130 · function

```
UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent::__anon706a62670302(double GraphStartTime, double GraphEndTime, uint32, const Message::FWidgetUpdateStep& MessageEvent)
```

Лямбда AST · строки 130–153

```
128 Захват лямбды — [InTime, &Delta, &InDepth, &SetBestMatchEvent]
131 Если (GraphStartTime <= InTime && GraphEndTime >= InTime && InDepth == MessageEvent.Depth)
133   Записывает в Delta значение 0.0f
134   Вызывает SetBestMatchEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, MessageEvent)
135   Возвращает TraceServices::EEventEnumerate::Stop
138 Объявляет — double DeltaLeft = InTime - GraphEndTime;
139 Если (DeltaLeft >= 0 && DeltaLeft < Delta && InDepth == MessageEvent.Depth)
141   Записывает в Delta значение DeltaLeft
142   Вызывает SetBestMatchEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, MessageEvent)
145 Объявляет — double DeltaRight = GraphStartTime - InTime;
146 Если (DeltaRight >= 0 && DeltaRight < Delta && InDepth == MessageEvent.Depth)
148   Записывает в Delta значение DeltaRight
149   Вызывает SetBestMatchEvent(GraphStartTime, GraphEndTime, MessageEvent.Depth, MessageEvent)
152 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-813344"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::InitTooltip

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 164 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 164–201

```
166 Вызывает InOutTooltip.ResetContent()
168 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FWidgetPaintTimingEvent>())
170   Завершает вызов без значения
172 Объявляет — const FWidgetPaintTimingEvent& Event = InTooltipEvent.As<FWidgetPaintTimingEvent>();
174 Объявляет — const FSlateProvider* SlateProvider = SharedData.GetAnalysisSession().ReadProvider<FSlateProvider>(FSlateProvider::ProviderName);
175 Если (SlateProvider == nullptr)
177   Завершает вызов без значения
180 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
182 Если (const Message::FWidgetInfo* WigetInfo = SlateProvider->FindWidget(Event.WidgetPaint.WidgetId))
184   Вызывает InOutTooltip.AddTitle(FString::Printf(TEXT("Paint: %s"), *WigetInfo->DebugInfo))
185   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Start Time:"), UE::Insights::FormatTimeAuto(InTooltipEvent.GetStartTime(), 6))
186   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("End Time:"), UE::Insights::FormatTimeAuto(InTooltipEvent.GetEndTime(), 6))
187   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), UE::Insights::FormatTimeAuto(InTooltipEvent.GetDuration()))
188   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Widget Id:"), FText::AsNumber(WigetInfo->WidgetId.GetValue()).ToString())
189   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Widget Path:"), WigetInfo->Path)
191 Иначе
193   Вызывает InOutTooltip.AddTitle(TEXT("Paint: -"))
194   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Start Time:"), UE::Insights::FormatTimeAuto(InTooltipEvent.GetStartTime(), 6))
195   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("End Time:"), UE::Insights::FormatTimeAuto(InTooltipEvent.GetEndTime(), 6))
196   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), UE::Insights::FormatTimeAuto(InTooltipEvent.GetDuration()))
197   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Widget Id:"), FText::AsNumber(Event.WidgetPaint.WidgetId.GetValue()).ToString())
200 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-813345"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 203 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildContextMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 203–254

```
205 Если (SharedData.GetTimingView())
214   Вызывает InOutMenuBuilder.BeginSection("Slate", LOCTEXT("Slate", "Slate"))
227   Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("PaintEvent", "Paint Events"), LOCTEXT("PaintTooltip", "Show/Hide the paint events"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSlateWidgetUpdateStepsTimingTrack::ToggleShowPaintEvent), FCanExecuteAction::CreateLambda([]{return false;}), FIsActionChecked::CreateSP(this, &FSlateWidgetUpdateStepsTimingTrack::IsShowPaintEvents) ), NAME_None, EUserInterfaceActionType::Check )
239   Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("HideChildEvent", "Hide Short Child Events"), LOCTEXT("HideChildTooltip", "Show/Hide child events that are too short to be displayed properly."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSlateWidgetUpdateStepsTimingTrack::ToggleShowChildWhenTrackIsTooSmall), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSlateWidgetUpdateStepsTimingTrack::IsHideChildWhenTrackIsTooSmall) ), NAME_None, EUserInterfaceActionType::Check )
251   Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-813346"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildContextMenu::__anon706a62670402

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.cpp, строка 233 · function

```
UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildContextMenu::__anon706a62670402
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает false
```

<a id="sym-813347"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::FSlateWidgetUpdateStepsTimingTrack

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 23 · prototype

```
UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::FSlateWidgetUpdateStepsTimingTrack(const FSlateTimingViewSession & InSharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-813348"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildDrawState

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 26 · prototype

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0814.md#sym-813339)

Комментарий исходника

```
~ Begin FTimingEventsTrack interface
```

<a id="sym-813349"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::InitTooltip

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 28 · prototype

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813344)

Комментарий исходника

```
virtual void BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder& Builder, const ITimingTrackUpdateContext& Context) override;
```

<a id="sym-813350"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildContextMenu

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 29 · prototype

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0814.md#sym-813345)

<a id="sym-813351"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 33 · prototype

```
const TSharedPtr<const ITimingEvent> UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813341)

<a id="sym-813352"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::SetShowChildWhenTrackIsTooSmall

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 36 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::SetShowChildWhenTrackIsTooSmall(bool bValue)
```

AST · строки 36–40

```
38 Записывает в bShowChildWhenTrackIsTooSmall значение bValue
39 Вызывает SetDirtyFlag()
```

<a id="sym-813353"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::ToggleShowChildWhenTrackIsTooSmall

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 41 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::ToggleShowChildWhenTrackIsTooSmall()
```

AST · строки 41–45

```
43 Записывает в bShowChildWhenTrackIsTooSmall значение !bShowChildWhenTrackIsTooSmall
44 Вызывает SetDirtyFlag()
```

<a id="sym-813354"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::IsHideChildWhenTrackIsTooSmall

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 46 · function

```
bool UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::IsHideChildWhenTrackIsTooSmall() const
```

Возвращает результат применения оператора ! к bShowChildWhenTrackIsTooSmall.

AST · строки 46–49

```
48 Возвращает !bShowChildWhenTrackIsTooSmall
```

<a id="sym-813355"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::SetShowPaintEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 51 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::SetShowPaintEvent(bool bValue)
```

AST · строки 51–55

```
53 Записывает в bShowPaintEvent значение bValue
54 Вызывает SetDirtyFlag()
```

<a id="sym-813356"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::ToggleShowPaintEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 56 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::ToggleShowPaintEvent()
```

AST · строки 56–60

```
58 Записывает в bShowPaintEvent значение !bShowPaintEvent
59 Вызывает SetDirtyFlag()
```

<a id="sym-813357"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::IsShowPaintEvents

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 61 · function

```
bool UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::IsShowPaintEvents() const
```

AST · строки 61–64

```
63 Возвращает bShowPaintEvent
```

<a id="sym-813358"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::SetShowLayoutEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 66 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::SetShowLayoutEvent(bool bValue)
```

AST · строки 66–70

```
68 Записывает в bShowLayoutEvent значение bValue
69 Вызывает SetDirtyFlag()
```

<a id="sym-813359"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::ToggleShowLayoutEvent

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 71 · function

```
void UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::ToggleShowLayoutEvent()
```

AST · строки 71–75

```
73 Записывает в bShowLayoutEvent значение !bShowLayoutEvent
74 Вызывает SetDirtyFlag()
```

<a id="sym-813360"></a>

## UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::IsShowLayoutEvents

Plugins/Slate/SlateInsights/Source/SlateInsights/Private/SlateWidgetUpdateStepsTimingTrack.h, строка 76 · function

```
bool UE::SlateInsights::FSlateWidgetUpdateStepsTimingTrack::IsShowLayoutEvents() const
```

AST · строки 76–79

```
78 Возвращает bShowLayoutEvent
```

<a id="sym-813361"></a>

## FSlateScriptingCommandsModule::StartupModule

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/SlateScriptingCommandsModule.cpp, строка 6 · function

```
void FSlateScriptingCommandsModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-813362"></a>

## FSlateScriptingCommandsModule::ShutdownModule

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/SlateScriptingCommandsModule.cpp, строка 10 · function

```
void FSlateScriptingCommandsModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-813363"></a>

## DEFINE_LOG_CATEGORY

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 10 · function

```
DEFINE_LOG_CATEGORY(LogCommandsScripting)
```

Границы Ctags · строки 10–17

```
15 Возвращает InCommandInfo.Name == Name && InCommandInfo.Set == Set && InCommandInfo.ContextName == ContextName && (!bCheckInputChord || InCommandInfo.InputChord == InputChord)
```

<a id="sym-813364"></a>

## FScriptingCommand::MakeUICommandInfo

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 19 · function

```
TSharedPtr<FUICommandInfo> FScriptingCommand::MakeUICommandInfo() const
```

AST с фрагментами · строки 19–55

```
21 Объявляет — FInputBindingManager& BindingManager = FInputBindingManager::Get();
22 Объявляет — const FName CommandName = GetFullName();
23 Объявляет — const TSharedPtr<FBindingContext> Context = BindingManager.GetContextByName(CommandInfo.ContextName);
25 Если (!Context.IsValid())
27   Вызывает UE_LOGF(LogCommandsScripting, Error, "Context is not registered in the Input Binding Manager: %ls", *CommandInfo.ContextName.ToString())
28   Возвращает nullptr
30 Если (BindingManager.FindCommandInContext(CommandInfo.ContextName, CommandName))
32   Вызывает UE_LOGF(LogCommandsScripting, Error, "%ls: Command already registered in context %ls", *CommandName.ToString(), *CommandInfo.ContextName.ToString())
33   Возвращает nullptr
35 Если (BindingManager.FindCommandInContext(CommandInfo.ContextName, CommandInfo.InputChord, false))
37   Вызывает UE_LOGF(LogCommandsScripting, Error, "Input Chord already mapped in context: %ls", *CommandInfo.ContextName.ToString())
38   Возвращает nullptr
41 Объявляет — TSharedPtr<FUICommandInfo> NewCommand;
43 Вызывает FUICommandInfo::MakeCommandInfo( Context.ToSharedRef(), NewCommand, CommandName, CommandInfo.Label, CommandInfo.Description, FSlateIcon(), EUserInterfaceActionType::Button, CommandInfo.InputChord )
54 Возвращает NewCommand
```

<a id="sym-813365"></a>

## FScriptingCommand::UnregisterUICommandInfo

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 57 · function

```
bool FScriptingCommand::UnregisterUICommandInfo() const
```

AST · строки 57–69

```
59 Объявляет — FInputBindingManager& BindingManager = FInputBindingManager::Get();
60 Объявляет — const TSharedPtr<FBindingContext> Context = BindingManager.GetContextByName(CommandInfo.ContextName);
61 Объявляет — const TSharedPtr<FUICommandInfo> Command = BindingManager.FindCommandInContext(CommandInfo.ContextName, GetFullName());
63 Если (Context.IsValid() && Command.IsValid())
65   Вызывает FUICommandInfo::UnregisterCommandInfo(Context.ToSharedRef(), Command.ToSharedRef())
66   Возвращает true
68 Возвращает false
```

<a id="sym-813366"></a>

## FScriptingCommandsContext::MapCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 73 · function

```
bool FScriptingCommandsContext::MapCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

AST с фрагментами · строки 73–93

```
75 Объявляет — const TSharedPtr<FUICommandInfo> Command = FInputBindingManager::Get().FindCommandInContext( ScriptingCommand->CommandInfo.ContextName, ScriptingCommand->GetFullName());
78 Если (Command.IsValid())
80   Вызывает CleanupPointerArray(CommandLists)
82   Перебор — for (TWeakPtr<FUICommandList> CommandList : CommandLists)
84     Вызывает CommandList.Pin()->MapAction(Command, ScriptingCommand->OnExecuteAction, ScriptingCommand->OnCanExecuteAction)
87   Вызывает ScriptingCommands.AddUnique(ScriptingCommand)
88   Возвращает true
91 Вызывает UE_LOGF(LogCommandsScripting, Error, "Could not map command: %ls. The command could not be found in the Input Binding Manager", *ScriptingCommand->GetFullName().ToString())
92 Возвращает false
```

<a id="sym-813367"></a>

## FScriptingCommandsContext::UnmapCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 95 · function

```
bool FScriptingCommandsContext::UnmapCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

AST с фрагментами · строки 95–115

```
97 Объявляет — const TSharedPtr<FUICommandInfo> Command = FInputBindingManager::Get().FindCommandInContext( ScriptingCommand->CommandInfo.ContextName, ScriptingCommand->GetFullName());
100 Если (Command.IsValid())
102   Вызывает CleanupPointerArray(CommandLists)
104   Перебор — for (TWeakPtr<FUICommandList> CommandList : CommandLists)
106     Вызывает CommandList.Pin()->UnmapAction(Command)
109   Вызывает ScriptingCommands.Remove(ScriptingCommand)
110   Возвращает true
113 Вызывает UE_LOGF(LogCommandsScripting, Error, "Could not unmap command: %ls. The command could not be found in the Input Binding Manager", *ScriptingCommand->GetFullName().ToString())
114 Возвращает false
```

<a id="sym-813368"></a>

## FScriptingCommandsContext::RegisterCommandList

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 117 · function

```
bool FScriptingCommandsContext::RegisterCommandList(const TSharedRef<FUICommandList> CommandList)
```

AST с фрагментами · строки 117–130

```
119 Вызывает CleanupPointerArray(CommandLists)
121 Если (!CommandLists.Contains(CommandList))
123   Вызывает CommandLists.Add(CommandList)
124   Вызывает MapAllCommands(CommandList)
125   Возвращает true
128 Вызывает UE_LOGF(LogCommandsScripting, Warning, "Trying to register an already registered command list")
129 Возвращает false
```

<a id="sym-813369"></a>

## FScriptingCommandsContext::UnregisterCommandList

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 132 · function

```
bool FScriptingCommandsContext::UnregisterCommandList(const TSharedRef<FUICommandList> CommandList)
```

AST с фрагментами · строки 132–144

```
134 Вызывает CleanupPointerArray(CommandLists)
136 Если (CommandLists.Remove(CommandList) > 0)
138   Вызывает UnmapAllCommands(CommandList)
139   Возвращает true
142 Вызывает UE_LOGF(LogCommandsScripting, Warning, "Trying to unregister a non registered command list")
143 Возвращает false
```

<a id="sym-813370"></a>

## FScriptingCommandsContext::MapAllCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 146 · function

```
void FScriptingCommandsContext::MapAllCommands(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 146–161

```
148 Перебор — for (const TSharedPtr<FScriptingCommand>& ScriptingCommand : ScriptingCommands)
150   Если (ScriptingCommand.IsValid())
152     Объявляет — const TSharedPtr<FUICommandInfo> CommandInfo = FInputBindingManager::Get().FindCommandInContext( ContextName, ScriptingCommand->GetFullName());
155     Если (CommandInfo.IsValid())
157       Вызывает CommandList->MapAction(CommandInfo, ScriptingCommand->OnExecuteAction, ScriptingCommand->OnCanExecuteAction)
```

<a id="sym-813371"></a>

## FScriptingCommandsContext::UnmapAllCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 163 · function

```
void FScriptingCommandsContext::UnmapAllCommands(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 163–178

```
165 Перебор — for (const TSharedPtr<FScriptingCommand>& ScriptingCommand : ScriptingCommands)
167   Если (ScriptingCommand.IsValid())
169     Объявляет — const TSharedPtr<FUICommandInfo> CommandInfo = FInputBindingManager::Get().FindCommandInContext( ContextName, ScriptingCommand->GetFullName());
172     Если (CommandInfo.IsValid())
174       Вызывает CommandList->UnmapAction(CommandInfo)
```

<a id="sym-813372"></a>

## UUICommandsScriptingSubsystem::Initialize

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 181 · function

```
void UUICommandsScriptingSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 181–185

```
183 Вызывает FInputBindingManager::Get().OnRegisterCommandList.AddUObject(this, &UUICommandsScriptingSubsystem::RegisterCommandListForContext)
184 Вызывает FInputBindingManager::Get().OnUnregisterCommandList.AddUObject(this, &UUICommandsScriptingSubsystem::UnregisterCommandListForContext)
```

<a id="sym-813373"></a>

## UUICommandsScriptingSubsystem::Deinitialize

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 187 · function

```
void UUICommandsScriptingSubsystem::Deinitialize()
```

Передаёт управление UnregisterAllSets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает UnregisterAllSets()
```

<a id="sym-813374"></a>

## UUICommandsScriptingSubsystem::RegisterCommandListForContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 192 · function

```
void UUICommandsScriptingSubsystem::RegisterCommandListForContext(const FName ContextName,const TSharedRef<FUICommandList> CommandList)
```

AST · строки 192–197

```
195 Объявляет — FScriptingCommandsContext& CommandsContext = CommandsInContext.FindOrAdd(ContextName, ContextName);
196 Вызывает CommandsContext.RegisterCommandList(CommandList)
```

<a id="sym-813375"></a>

## UUICommandsScriptingSubsystem::UnregisterCommandListForContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 199 · function

```
void UUICommandsScriptingSubsystem::UnregisterCommandListForContext(const FName ContextName,const TSharedRef<FUICommandList> CommandList)
```

AST · строки 199–208

```
202 Объявляет — FScriptingCommandsContext *CommandsContext = CommandsInContext.Find(ContextName);
204 Если (CommandsContext)
206   Вызывает CommandsContext->UnregisterCommandList(CommandList)
```

<a id="sym-813376"></a>

## UUICommandsScriptingSubsystem::UnregisterContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 210 · function

```
bool UUICommandsScriptingSubsystem::UnregisterContext(const FName ContextName)
```

AST с фрагментами · строки 210–229

```
212 Объявляет — FScriptingCommandsContext *CommandsContext = CommandsInContext.Find(ContextName);
214 Если (CommandsContext)
216   Вызывает CleanupPointerArray(CommandsContext->CommandLists)
218   Перебор — for (const TWeakPtr<FUICommandList>& CommandList : CommandsContext->CommandLists)
220     Вызывает CommandsContext->UnmapAllCommands(CommandList.Pin().ToSharedRef())
223   Вызывает CommandsInContext.Remove(ContextName)
224   Возвращает true
227 Вызывает UE_LOGF(LogCommandsScripting, Warning, "Trying to unregister a non registered context")
228 Возвращает false
```

<a id="sym-813377"></a>

## UUICommandsScriptingSubsystem::RegisterCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 233 · function

```
bool UUICommandsScriptingSubsystem::RegisterCommand(const FScriptingCommandInfo CommandInfo,const FExecuteCommand OnExecuteCommand,const bool bOverrideExisting)
```

AST · строки 233–242

```
238 Объявляет — const FCanExecuteAction OnCanExecuteAction = FCanExecuteAction::CreateUObject(this, &UUICommandsScriptingSubsystem::DefaultCanExecuteAction, CommandInfo.Set);
241 Возвращает RegisterNewScriptingCommand(CommandInfo, OnExecuteCommand, OnCanExecuteAction, bOverrideExisting)
```

<a id="sym-813378"></a>

## UUICommandsScriptingSubsystem::RegisterCommandChecked

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 244 · function

```
bool UUICommandsScriptingSubsystem::RegisterCommandChecked(const FScriptingCommandInfo CommandInfo,const FExecuteCommand OnExecuteCommand,const FCanExecuteCommand OnCanExecuteCommand,const bool bOverrideExisting)
```

AST · строки 244–254

```
250 Объявляет — const FCanExecuteAction OnCanExecuteAction = FCanExecuteAction::CreateUObject(this, &UUICommandsScriptingSubsystem::HandleCanExecuteAction, OnCanExecuteCommand, CommandInfo);
253 Возвращает RegisterNewScriptingCommand(CommandInfo, OnExecuteCommand, OnCanExecuteAction, bOverrideExisting)
```

<a id="sym-813379"></a>

## UUICommandsScriptingSubsystem::UnregisterCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 256 · function

```
bool UUICommandsScriptingSubsystem::UnregisterCommand(FScriptingCommandInfo CommandInfo)
```

AST с фрагментами · строки 256–275

```
258 Если (FScriptingCommandSet* CommandSet = CommandSets.Find(CommandInfo.Set))
260   Объявляет — TSharedPtr<FScriptingCommand>* ScriptingCommand = CommandSet->ScriptingCommands.FindByPredicate([CommandInfo]( const TSharedPtr<FScriptingCommand> Command) { return Command.IsValid() && Command->CommandInfo.Equals(CommandInfo);});
262   Если (ScriptingCommand && ScriptingCommand->IsValid())
264     Вызывает UnregisterScriptingCommand(ScriptingCommand->ToSharedRef())
265     Вызывает CommandSet->ScriptingCommands.RemoveSingle(*ScriptingCommand)
266     Возвращает true
269   Вызывает UE_LOGF(LogCommandsScripting, Error, "Command not registered: %ls", *CommandInfo.GetFullName().ToString())
270   Возвращает false
273 Вызывает UE_LOGF(LogCommandsScripting, Error, "Command Set not registered: %ls", *CommandInfo.Set.ToString())
274 Возвращает false
```

<a id="sym-813380"></a>

## UUICommandsScriptingSubsystem::UnregisterCommand::__anon57143eb30102

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 261 · function

```
UUICommandsScriptingSubsystem::UnregisterCommand::__anon57143eb30102( const TSharedPtr<FScriptingCommand> Command)
```

Лямбда AST · строки 261–261

```
260 Захват лямбды — [CommandInfo]
261 Возвращает Command.IsValid() && Command->CommandInfo.Equals(CommandInfo)
```

<a id="sym-813381"></a>

## UUICommandsScriptingSubsystem::UnregisterCommandSet

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 277 · function

```
bool UUICommandsScriptingSubsystem::UnregisterCommandSet(const FName SetName)
```

AST с фрагментами · строки 277–294

```
279 Если (const FScriptingCommandSet* CommandSet = CommandSets.Find(SetName))
281   Перебор — for (const TSharedPtr<FScriptingCommand>& ScriptingCommand : CommandSet->ScriptingCommands)
283     Если (ScriptingCommand.IsValid())
285       Вызывает UnregisterScriptingCommand(ScriptingCommand.ToSharedRef())
288   Вызывает CommandSets.Remove(SetName)
289   Возвращает true
292 Вызывает UE_LOGF(LogCommandsScripting, Error, "Command Set not registered: %ls", *SetName.ToString())
293 Возвращает false
```

<a id="sym-813382"></a>

## UUICommandsScriptingSubsystem::UnregisterAllSets

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 296 · function

```
void UUICommandsScriptingSubsystem::UnregisterAllSets()
```

AST · строки 296–309

```
298 Перебор — for (const TPair<FName, FScriptingCommandSet>& CommandSet : CommandSets)
300   Перебор — for (const TSharedPtr<FScriptingCommand>& ScriptingCommand : CommandSet.Value.ScriptingCommands)
302     Если (ScriptingCommand.IsValid())
304       Вызывает UnregisterScriptingCommand(ScriptingCommand.ToSharedRef())
308 Вызывает CommandSets.Reset()
```

<a id="sym-813383"></a>

## UUICommandsScriptingSubsystem::GetAvailableContexts

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 311 · function

```
TArray<FName> UUICommandsScriptingSubsystem::GetAvailableContexts() const
```

AST · строки 311–317

```
313 Объявляет — TArray<FName> OutContexts;
315 Вызывает CommandsInContext.GetKeys(OutContexts)
316 Возвращает OutContexts
```

<a id="sym-813384"></a>

## UUICommandsScriptingSubsystem::IsContextRegistered

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 319 · function

```
bool UUICommandsScriptingSubsystem::IsContextRegistered(const FName ContextName) const
```

Возвращает результат CommandsInContext.Contains с аргументами ContextName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает CommandsInContext.Contains(ContextName)
```

<a id="sym-813385"></a>

## UUICommandsScriptingSubsystem::GetBindingCountForContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 324 · function

```
int UUICommandsScriptingSubsystem::GetBindingCountForContext(const FName ContextName)
```

AST с фрагментами · строки 324–334

```
326 Если (IsContextRegistered(ContextName))
328   Вызывает CleanupPointerArray(CommandsInContext[ContextName].CommandLists)
329   Возвращает CommandsInContext[ContextName].CommandLists.Num()
332 Вызывает UE_LOGF(LogCommandsScripting, Error, "Context not registered: %ls", *ContextName.ToString())
333 Возвращает 0
```

<a id="sym-813386"></a>

## UUICommandsScriptingSubsystem::GetRegisteredCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 336 · function

```
TArray<FScriptingCommandInfo> UUICommandsScriptingSubsystem::GetRegisteredCommands() const
```

AST · строки 336–351

```
338 Объявляет — TArray<FScriptingCommandInfo> OutCommandsInfo;
340 Перебор — for (const TPair<FName, FScriptingCommandSet>& CommandSet : CommandSets)
342   Перебор — for (const TSharedPtr<FScriptingCommand>& ScriptingCommand : CommandSet.Value.ScriptingCommands)
344     Если (ScriptingCommand.IsValid())
346       Вызывает OutCommandsInfo.Add(ScriptingCommand->CommandInfo)
350 Возвращает OutCommandsInfo
```

<a id="sym-813387"></a>

## UUICommandsScriptingSubsystem::IsCommandRegistered

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 353 · function

```
bool UUICommandsScriptingSubsystem::IsCommandRegistered(const FScriptingCommandInfo CommandInfo,const bool bCheckInputChord) const
```

AST · строки 353–366

```
355 Если (CommandSets.Contains(CommandInfo.Set))
357   Объявляет — const TSharedPtr<FScriptingCommand>* ExistingCommand = CommandSets[CommandInfo.Set].ScriptingCommands.FindByPredicate( [CommandInfo, bCheckInputChord](const TSharedPtr<FScriptingCommand> ScriptingCommand) { return ScriptingCommand.IsValid() && ScriptingCommand->CommandInfo.Equals(CommandInfo, bCheckInputChord); });
363   Возвращает ExistingCommand && ExistingCommand->IsValid()
365 Возвращает false
```

<a id="sym-813388"></a>

## UUICommandsScriptingSubsystem::IsCommandRegistered::__anon57143eb30202

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 359 · function

```
UUICommandsScriptingSubsystem::IsCommandRegistered::__anon57143eb30202(const TSharedPtr<FScriptingCommand> ScriptingCommand)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [CommandInfo, bCheckInputChord]
360 Возвращает ScriptingCommand.IsValid() && ScriptingCommand->CommandInfo.Equals(CommandInfo, bCheckInputChord)
```

<a id="sym-813389"></a>

## UUICommandsScriptingSubsystem::IsInputChordMapped

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 368 · function

```
bool UUICommandsScriptingSubsystem::IsInputChordMapped(const FName ContextName,const FInputChord InputChord) const
```

AST с фрагментами · строки 368–377

```
370 Если (!IsContextRegistered(ContextName))
372   Вызывает UE_LOGF(LogCommandsScripting, Error, "Context not registered: %ls", *ContextName.ToString())
373   Возвращает false
376 Возвращает FInputBindingManager::Get().FindCommandInContext(ContextName, InputChord, false) != nullptr
```

<a id="sym-813390"></a>

## UUICommandsScriptingSubsystem::SetCanSetExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 380 · function

```
void UUICommandsScriptingSubsystem::SetCanSetExecuteCommands(const FName SetName,const bool bShouldExecuteCommands)
```

AST с фрагментами · строки 380–390

```
382 Если (FScriptingCommandSet* CommandSet = CommandSets.Find(SetName))
384   Записывает в CommandSet->bCanExecuteCommands значение bShouldExecuteCommands
386 Иначе
388   Вызывает UE_LOGF(LogCommandsScripting, Error, "Command Set not registered: %ls", *SetName.ToString())
```

<a id="sym-813391"></a>

## UUICommandsScriptingSubsystem::CanSetExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 392 · function

```
bool UUICommandsScriptingSubsystem::CanSetExecuteCommands(const FName SetName) const
```

AST с фрагментами · строки 392–401

```
394 Если (const FScriptingCommandSet* CommandSet = CommandSets.Find(SetName))
396   Возвращает bCanExecuteCommands && CommandSet->bCanExecuteCommands
399 Вызывает UE_LOGF(LogCommandsScripting, Error, "Command Set not registered: %ls", *SetName.ToString())
400 Возвращает false
```

<a id="sym-813392"></a>

## UUICommandsScriptingSubsystem::SetCanExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 403 · function

```
void UUICommandsScriptingSubsystem::SetCanExecuteCommands(const bool bShouldExecuteCommands)
```

Выполняет присваивание bCanExecuteCommands из bShouldExecuteCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 403–406

```
405 Записывает в bCanExecuteCommands значение bShouldExecuteCommands
```

<a id="sym-813393"></a>

## UUICommandsScriptingSubsystem::IsCommandSetRegistered

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 408 · function

```
bool UUICommandsScriptingSubsystem::IsCommandSetRegistered(const FName SetName) const
```

Возвращает результат CommandSets.Contains с аргументами SetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает CommandSets.Contains(SetName)
```

<a id="sym-813394"></a>

## UUICommandsScriptingSubsystem::RegisterCommandSet

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 413 · function

```
bool UUICommandsScriptingSubsystem::RegisterCommandSet(const FName SetName)
```

AST с фрагментами · строки 413–423

```
415 Если (IsCommandSetRegistered(SetName))
417   Вызывает UE_LOGF(LogCommandsScripting, Warning, "Command Set already registered: %ls", *SetName.ToString())
418   Возвращает false
421 Вызывает CommandSets.Add(SetName)
422 Возвращает true
```

<a id="sym-813395"></a>

## UUICommandsScriptingSubsystem::CanExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 425 · function

```
bool UUICommandsScriptingSubsystem::CanExecuteCommands() const
```

AST · строки 425–428

```
427 Возвращает bCanExecuteCommands
```

<a id="sym-813396"></a>

## UUICommandsScriptingSubsystem::RegisterNewScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 432 · function

```
bool UUICommandsScriptingSubsystem::RegisterNewScriptingCommand(const FScriptingCommandInfo CommandInfo,const FExecuteCommand OnExecuteCommand,const FCanExecuteAction OnCanExecuteAction,const bool bOverrideExisting)
```

AST с фрагментами · строки 432–473

```
437 Если (!IsCommandSetRegistered(CommandInfo.Set))
439   Вызывает UE_LOGF(LogCommandsScripting, Error, "Trying to register a command in a non registered Command Set: %ls", *CommandInfo.Set.ToString())
440   Возвращает false
444 Объявляет — const FExecuteAction OnExecuteAction = FExecuteAction::CreateStatic( &UUICommandsScriptingSubsystem::HandleExecuteAction, OnExecuteCommand, CommandInfo);
448 Объявляет — const TSharedPtr<FScriptingCommand> ScriptingCommand = MakeShareable(new FScriptingCommand(CommandInfo, OnExecuteAction, OnCanExecuteAction));
451 Если (IsCommandRegistered(CommandInfo, false))
453   Если (!bOverrideExisting)
455     Вызывает UE_LOGF(LogCommandsScripting, Warning, "Previously registered command %ls won't be overriden", *CommandInfo.GetFullName().ToString())
456     Возвращает false
458   Если (!UnregisterCommand(CommandInfo))
460     Вызывает UE_LOGF(LogCommandsScripting, Error, "Could not override command: %ls", *CommandInfo.GetFullName().ToString())
461     Возвращает false
466 Если (RegisterScriptingCommand(ScriptingCommand.ToSharedRef()))
469   Вызывает CommandSets[CommandInfo.Set].ScriptingCommands.AddUnique(ScriptingCommand)
470   Возвращает true
472 Возвращает false
```

<a id="sym-813397"></a>

## UUICommandsScriptingSubsystem::RegisterScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 475 · function

```
bool UUICommandsScriptingSubsystem::RegisterScriptingCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

AST с фрагментами · строки 475–486

```
477 Объявляет — FScriptingCommandsContext* CommandsContext = CommandsInContext.Find(ScriptingCommand->CommandInfo.ContextName);
479 Если (CommandsContext)
481   Возвращает ScriptingCommand->MakeUICommandInfo() && CommandsContext->MapCommand(ScriptingCommand)
484 Вызывает UE_LOGF(LogCommandsScripting, Error, "Context not registered: %ls", *ScriptingCommand->CommandInfo.ContextName.ToString())
485 Возвращает false
```

<a id="sym-813398"></a>

## UUICommandsScriptingSubsystem::UnregisterScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 488 · function

```
bool UUICommandsScriptingSubsystem::UnregisterScriptingCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

AST с фрагментами · строки 488–499

```
490 Объявляет — FScriptingCommandsContext* CommandsContext = CommandsInContext.Find(ScriptingCommand->CommandInfo.ContextName);
492 Если (CommandsContext)
494   Возвращает CommandsContext->UnmapCommand(ScriptingCommand) && ScriptingCommand->UnregisterUICommandInfo()
497 Вызывает UE_LOGF(LogCommandsScripting, Error, "Context not registered: %ls", *ScriptingCommand->CommandInfo.ContextName.ToString())
498 Возвращает false
```

<a id="sym-813399"></a>

## UUICommandsScriptingSubsystem::HandleExecuteAction

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 502 · function

```
void UUICommandsScriptingSubsystem::HandleExecuteAction(const FExecuteCommand OnExecuteAction,const FScriptingCommandInfo CommandInfo)
```

Передаёт управление OnExecuteAction.Execute с аргументами CommandInfo. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает OnExecuteAction.Execute(CommandInfo)
```

<a id="sym-813400"></a>

## UUICommandsScriptingSubsystem::HandleCanExecuteAction

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 507 · function

```
bool UUICommandsScriptingSubsystem::HandleCanExecuteAction(const FCanExecuteCommand OnCanExecuteAction,const FScriptingCommandInfo CommandInfo) const
```

AST · строки 507–510

```
509 Возвращает CanSetExecuteCommands(CommandInfo.Set) && OnCanExecuteAction.Execute(CommandInfo)
```

<a id="sym-813401"></a>

## UUICommandsScriptingSubsystem::DefaultCanExecuteAction

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Private/UICommandsScriptingSubsystem.cpp, строка 512 · function

```
bool UUICommandsScriptingSubsystem::DefaultCanExecuteAction(const FName SetName) const
```

Возвращает результат CanSetExecuteCommands с аргументами SetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает CanSetExecuteCommands(SetName)
```

<a id="sym-813402"></a>

## FSlateScriptingCommandsModule::StartupModule

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/SlateScriptingCommandsModule.h, строка 12 · prototype

```
void FSlateScriptingCommandsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0814.md#sym-813361)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-813403"></a>

## FSlateScriptingCommandsModule::ShutdownModule

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/SlateScriptingCommandsModule.h, строка 13 · prototype

```
void FSlateScriptingCommandsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0814.md#sym-813362)

<a id="sym-813404"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCommandsScripting,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-813405"></a>

## FScriptingCommandInfo::Equals

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 54 · prototype

```
bool FScriptingCommandInfo::Equals(const FScriptingCommandInfo & InCommandInfo,const bool bCheckInputChord=false) const
```

Комментарий исходника

```
Compares this command info with the given one per context, set, name and optionally input chord
```

<a id="sym-813406"></a>

## FScriptingCommandInfo::GetFullName

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 57 · function

```
FName FScriptingCommandInfo::GetFullName() const
```

AST · строки 57–61

```
60 Возвращает *(ContextName.ToString() + "." + Set.ToString() + "." + Name.ToString())
```

<a id="sym-813407"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 65 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FExecuteCommand,FScriptingCommandInfo,CommandInfo)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FExecuteCommand,FScriptingCommandInfo,CommandInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-813408"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 68 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FCanExecuteCommand,FScriptingCommandInfo,CommandInfo)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanExecuteCommand,FScriptingCommandInfo,CommandInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-813409"></a>

## FScriptingCommand::FScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 78 · prototype

```
FScriptingCommand::FScriptingCommand()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-813410"></a>

## FScriptingCommand::FScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 80 · function

```
FScriptingCommand::FScriptingCommand(const FScriptingCommandInfo & InCommandInfo,const FExecuteAction InOnExecuteAction,const FCanExecuteAction InOnCanExecuteAction)
```

AST · строки 80–84

```
81 Инициализирует — : CommandInfo(InCommandInfo), OnExecuteAction(InOnExecuteAction), OnCanExecuteAction(InOnCanExecuteAction)
84 Пустое тело функции.
```

<a id="sym-813411"></a>

## FScriptingCommand::operator ==

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 95 · function

```
bool FScriptingCommand::operator ==(const FScriptingCommand & Other) const
```

Результат определяет оператор == для левого операнда Other.CommandInfo.Name и правого операнда CommandInfo.Name.

AST · строки 95–95

```
95 Возвращает Other.CommandInfo.Name == CommandInfo.Name
```

<a id="sym-813412"></a>

## FScriptingCommand::operator !=

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 96 · function

```
bool FScriptingCommand::operator !=(const FScriptingCommand & Other) const
```

AST · строки 96–96

```
96 Возвращает !(*this == Other)
```

<a id="sym-813413"></a>

## FScriptingCommand::operator ==

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 98 · function

```
bool FScriptingCommand::operator ==(const FName OtherName) const
```

Результат определяет оператор == для левого операнда OtherName и правого операнда CommandInfo.Name.

AST · строки 98–98

```
98 Возвращает OtherName == CommandInfo.Name
```

<a id="sym-813414"></a>

## FScriptingCommand::operator !=

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 99 · function

```
bool FScriptingCommand::operator !=(const FName OtherName) const
```

AST · строки 99–99

```
99 Возвращает !(*this == OtherName)
```

<a id="sym-813415"></a>

## FScriptingCommand::GetFullName

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 102 · function

```
FName FScriptingCommand::GetFullName() const
```

Возвращает результат CommandInfo.GetFullName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает CommandInfo.GetFullName()
```

<a id="sym-813416"></a>

## FScriptingCommand::MakeUICommandInfo

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 111 · prototype

```
TSharedPtr<FUICommandInfo> FScriptingCommand::MakeUICommandInfo() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813364)

Комментарий исходника

```
Registers a new UICommandInfo in the associated context through the binding manager.
At this point, the command is exposed to the manager but not mapped to any command list.
```

<a id="sym-813417"></a>

## FScriptingCommand::UnregisterUICommandInfo

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 114 · prototype

```
bool FScriptingCommand::UnregisterUICommandInfo() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813365)

Комментарий исходника

```
Unregisters this command's UICommandInfo from its associated context through the binding manager
```

<a id="sym-813418"></a>

## FScriptingCommandsContext::FScriptingCommandsContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 126 · prototype

```
FScriptingCommandsContext::FScriptingCommandsContext()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-813419"></a>

## FScriptingCommandsContext::FScriptingCommandsContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 128 · function

```
FScriptingCommandsContext::FScriptingCommandsContext(const FName InContextName)
```

AST · строки 128–128

```
128 Инициализирует — : ContextName(InContextName)
128 Пустое тело функции.
```

<a id="sym-813420"></a>

## FScriptingCommandsContext::MapCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 141 · prototype

```
bool FScriptingCommandsContext::MapCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

[Разбор связанной реализации](symbols-0814.md#sym-813366)

Комментарий исходника

```
Maps the given command to all the command lists of this context
```

<a id="sym-813421"></a>

## FScriptingCommandsContext::UnmapCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 144 · prototype

```
bool FScriptingCommandsContext::UnmapCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

[Разбор связанной реализации](symbols-0814.md#sym-813367)

Комментарий исходника

```
Unmaps the given command from all the command lists of this context
```

<a id="sym-813422"></a>

## FScriptingCommandsContext::RegisterCommandList

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 147 · prototype

```
bool FScriptingCommandsContext::RegisterCommandList(const TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0814.md#sym-813368)

Комментарий исходника

```
Registers a command list in this context then map to it all commands existing within this context
```

<a id="sym-813423"></a>

## FScriptingCommandsContext::UnregisterCommandList

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 150 · prototype

```
bool FScriptingCommandsContext::UnregisterCommandList(const TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0814.md#sym-813369)

Комментарий исходника

```
Unregisters command list from this context then unmap from it all commands existing within this context
```

<a id="sym-813424"></a>

## FScriptingCommandsContext::MapAllCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 153 · prototype

```
void FScriptingCommandsContext::MapAllCommands(TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0814.md#sym-813370)

Комментарий исходника

```
Maps all commands existing within this context to the given command list
```

<a id="sym-813425"></a>

## FScriptingCommandsContext::UnmapAllCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 156 · prototype

```
void FScriptingCommandsContext::UnmapAllCommands(TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0814.md#sym-813371)

Комментарий исходника

```
Unmaps all commands existing within this context from the given command list
```

<a id="sym-813426"></a>

## UUICommandsScriptingSubsystem::Initialize

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 192 · prototype

```
UE_API void UUICommandsScriptingSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0814.md#sym-813372)

Комментарий исходника

```
USubsystem Interface: handles initialization of instances of the system
This is where the subsystem binds to the CommandListRegistered delegate of the InputBindingManager

To expose command lists from external systems to this subsystem, call FInputBindingManager::RegisterCommandList
from the external system. The binding manager will then broadcast the registered command list to all subscribers.
```

<a id="sym-813427"></a>

## UUICommandsScriptingSubsystem::Deinitialize

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 195 · prototype

```
UE_API void UUICommandsScriptingSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0814.md#sym-813373)

Комментарий исходника

```
USubsystem Interface: handles deinitialization of instances of the system
```

<a id="sym-813428"></a>

## UUICommandsScriptingSubsystem::RegisterCommandListForContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 206 · prototype

```
UE_API void UUICommandsScriptingSubsystem::RegisterCommandListForContext(const FName ContextName,TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0814.md#sym-813374)

Комментарий исходника

```
Registers a command list in the given context. Optionally registering the context itself if it does not exist
Note the context should already be existing and registered through the binding manager.

This should be called by modules and tools looking to expose their command lists to the subsystem.

@param	ContextName		The context name as defined in the binding manager
@param	CommandList		The command list to register in this context
```

<a id="sym-813429"></a>

## UUICommandsScriptingSubsystem::UnregisterCommandListForContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 213 · prototype

```
UE_API void UUICommandsScriptingSubsystem::UnregisterCommandListForContext(const FName ContextName,TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0814.md#sym-813375)

Комментарий исходника

```
Unregisters a command list from the given context.
@param	ContextName		The context name as defined in the binding manager
@param	CommandList		The command list to register in this context
```

<a id="sym-813430"></a>

## UUICommandsScriptingSubsystem::UnregisterContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 219 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::UnregisterContext(const FName ContextName)
```

[Разбор связанной реализации](symbols-0814.md#sym-813376)

Комментарий исходника

```
Unregisters all command lists from the given context.
@param	ContextName		The context name as defined in the binding manager
```

<a id="sym-813431"></a>

## UUICommandsScriptingSubsystem::RegisterCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 231 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::RegisterCommand(FScriptingCommandInfo CommandInfo,FExecuteCommand OnExecuteCommand,bool bOverrideExisting=false)
```

[Разбор связанной реализации](symbols-0814.md#sym-813377)

Комментарий исходника

```
Registers a command within the given context and set.
The set must be registered beforehand.
@param	CommandInfo			The command infos such as name, label, description and input chord.
@param	OnExecuteCommand	The delegate to be executed for handling this command.
@param	bOverrideExisting	Whether existing command with matching context, set and name should be overriden
@return Whether the command was succesfully registered
```

<a id="sym-813432"></a>

## UUICommandsScriptingSubsystem::RegisterCommandChecked

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 243 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::RegisterCommandChecked(FScriptingCommandInfo CommandInfo,FExecuteCommand OnExecuteCommand,FCanExecuteCommand OnCanExecuteCommand,bool bOverrideExisting=false)
```

[Разбор связанной реализации](symbols-0814.md#sym-813378)

Комментарий исходника

```
Registers a command within the given context and set.
The set must be registered beforehand.
@param	CommandInfo				The command infos such as name, label, description and input chord.
@param	OnExecuteCommand 		The delegate to be executed for handling this command.
@param	OnCanExecuteCommand 	The delegate to be executed for checking if this command can be executed.
@param	bOverrideExisting		Whether existing command with matching context, set and name should be overriden
@return Whether the command was successfully registered
```

<a id="sym-813433"></a>

## UUICommandsScriptingSubsystem::UnregisterCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 251 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::UnregisterCommand(FScriptingCommandInfo CommandInfo)
```

[Разбор связанной реализации](symbols-0814.md#sym-813379)

Комментарий исходника

```
Unregisters a command previously registered. The command name, set and context will be used for comparison.
@return Whether the command was successfully unregistered.
```

<a id="sym-813434"></a>

## UUICommandsScriptingSubsystem::IsCommandRegistered

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 255 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::IsCommandRegistered(FScriptingCommandInfo CommandInfo,bool bCheckInputChord=true) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813387)

Комментарий исходника

```
Checks whether the given command is registered within the subsystem. Using name, set and context for comparison
```

<a id="sym-813435"></a>

## UUICommandsScriptingSubsystem::GetRegisteredCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 259 · prototype

```
UE_API TArray<FScriptingCommandInfo> UUICommandsScriptingSubsystem::GetRegisteredCommands() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813386)

Комментарий исходника

```
Retrieves the list of command info for all commands currently registered in the subsystem
```

<a id="sym-813436"></a>

## UUICommandsScriptingSubsystem::CanExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 263 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::CanExecuteCommands() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813395)

Комментарий исходника

```
Checks whether commands registered in the subsystem can be executed
```

<a id="sym-813437"></a>

## UUICommandsScriptingSubsystem::SetCanExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 267 · prototype

```
UE_API void UUICommandsScriptingSubsystem::SetCanExecuteCommands(bool bShouldExecuteCommands)
```

[Разбор связанной реализации](symbols-0814.md#sym-813392)

Комментарий исходника

```
Sets whether commands registered in the subsystem can be executed
```

<a id="sym-813438"></a>

## UUICommandsScriptingSubsystem::UnregisterAllSets

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 274 · prototype

```
UE_API void UUICommandsScriptingSubsystem::UnregisterAllSets()
```

[Разбор связанной реализации](symbols-0814.md#sym-813382)

Комментарий исходника

```
Unregisters all commands dynamically registered within all contexts and sets.
@warning this will unregister all commands currently registered by this subsystem
```

<a id="sym-813439"></a>

## UUICommandsScriptingSubsystem::RegisterCommandSet

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 282 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::RegisterCommandSet(FName SetName)
```

[Разбор связанной реализации](symbols-0814.md#sym-813394)

Комментарий исходника

```
Registers a new command set
@return Whether the set did not already exist and was successfully registered
```

<a id="sym-813440"></a>

## UUICommandsScriptingSubsystem::IsCommandSetRegistered

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 286 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::IsCommandSetRegistered(FName SetName) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813393)

Комментарий исходника

```
Checks whether the given set is currently registered in the subsystem
```

<a id="sym-813441"></a>

## UUICommandsScriptingSubsystem::UnregisterCommandSet

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 293 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::UnregisterCommandSet(FName SetName)
```

[Разбор связанной реализации](symbols-0814.md#sym-813381)

Комментарий исходника

```
Unregisters the corresponding command set with all commands registered within it
@return Whether the command set existed and was successfully unregistered
```

<a id="sym-813442"></a>

## UUICommandsScriptingSubsystem::SetCanSetExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 297 · prototype

```
UE_API void UUICommandsScriptingSubsystem::SetCanSetExecuteCommands(FName SetName,bool bShouldExecuteCommands)
```

[Разбор связанной реализации](symbols-0814.md#sym-813390)

Комментарий исходника

```
Enables or disables execution of commands registered within the given set
```

<a id="sym-813443"></a>

## UUICommandsScriptingSubsystem::CanSetExecuteCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 301 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::CanSetExecuteCommands(const FName SetName) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813391)

Комментарий исходника

```
Checks whether commands in the given set can be executed. This will also check CanExecuteCommands at a global scope
```

<a id="sym-813444"></a>

## UUICommandsScriptingSubsystem::GetAvailableContexts

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 309 · prototype

```
UE_API TArray<FName> UUICommandsScriptingSubsystem::GetAvailableContexts() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813383)

Комментарий исходника

```
Retrieves the list of names for all contexts currently registered in the subsystem.
This does not check whether the contexts are bound to any UI Command List.
```

<a id="sym-813445"></a>

## UUICommandsScriptingSubsystem::IsContextRegistered

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 316 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::IsContextRegistered(FName ContextName) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813384)

Комментарий исходника

```
Checks whether the context with the given name is currently registered in the subsystem
This does not check whether the context is bound to any UI Command List.
```

<a id="sym-813446"></a>

## UUICommandsScriptingSubsystem::GetBindingCountForContext

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 323 · prototype

```
UE_API int UUICommandsScriptingSubsystem::GetBindingCountForContext(FName ContextName)
```

[Разбор связанной реализации](symbols-0814.md#sym-813385)

Комментарий исходника

```
Retrieves the number of UI Command Lists registered within this context through the subsystem.
UI Command Lists are typically used to bind the list of commands associated with a single UI (i.e. a single viewport).
```

<a id="sym-813447"></a>

## UUICommandsScriptingSubsystem::IsInputChordMapped

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 330 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::IsInputChordMapped(FName ContextName,FInputChord InputChord) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813389)

Комментарий исходника

```
Checks whether the given input chord is already mapped to a command in the given context.
This includes commands not registered through the subsystem.
```

<a id="sym-813448"></a>

## UUICommandsScriptingSubsystem::RegisterNewScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 334 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::RegisterNewScriptingCommand(FScriptingCommandInfo CommandInfo,FExecuteCommand OnExecuteCommand,FCanExecuteAction OnCanExecuteAction,bool bOverrideExisting=false)
```

[Разбор связанной реализации](symbols-0814.md#sym-813396)

Комментарий исходника

```
The internal method to dynamically registers an editor command
```

<a id="sym-813449"></a>

## UUICommandsScriptingSubsystem::RegisterScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 338 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::RegisterScriptingCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

[Разбор связанной реализации](symbols-0814.md#sym-813397)

Комментарий исходника

```
Registers a context command in its command lists. This assumes the command is already contained in a set
```

<a id="sym-813450"></a>

## UUICommandsScriptingSubsystem::UnregisterScriptingCommand

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 341 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::UnregisterScriptingCommand(const TSharedRef<FScriptingCommand> ScriptingCommand)
```

[Разбор связанной реализации](symbols-0814.md#sym-813398)

Комментарий исходника

```
Unregisters a context command from its command lists. This assumes the command is already contained in a set
```

<a id="sym-813451"></a>

## UUICommandsScriptingSubsystem::HandleExecuteAction

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 345 · prototype

```
UE_API void UUICommandsScriptingSubsystem::HandleExecuteAction(FExecuteCommand OnExecuteAction,const FScriptingCommandInfo CommandInfo)
```

[Разбор связанной реализации](symbols-0814.md#sym-813399)

Комментарий исходника

```
The delegate bound to registered commands. It will broadcast back to the given dynamic delegate
```

<a id="sym-813452"></a>

## UUICommandsScriptingSubsystem::HandleCanExecuteAction

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 352 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::HandleCanExecuteAction(FCanExecuteCommand OnCanExecuteAction,const FScriptingCommandInfo CommandInfo) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813400)

Комментарий исходника

```
The delegate used to check whether a command can be executed.
@return true if the given delegate returns true and the given set and all subsystem commands are enabled
```

<a id="sym-813453"></a>

## UUICommandsScriptingSubsystem::DefaultCanExecuteAction

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/Public/UICommandsScriptingSubsystem.h, строка 359 · prototype

```
UE_API bool UUICommandsScriptingSubsystem::DefaultCanExecuteAction(FName SetName) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813401)

Комментарий исходника

```
The default delegate to check if a command can be executed (when the user does not provide a specific delegate).
@return true if the given set and all subsystem commands are enabled
```

<a id="sym-813454"></a>

## FMovieSceneSubtitleComponentTypes::Get

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitleComponentTypes.cpp, строка 13 · function

```
FMovieSceneSubtitleComponentTypes * FMovieSceneSubtitleComponentTypes::Get()
```

AST · строки 13–21

```
15 Если (!GMovieSceneSubtitlesComponentTypes.IsValid())
17   Вызывает check(!GMovieSceneSubtitlesComponentTypesDestroyed)
18   Вызывает GMovieSceneSubtitlesComponentTypes.Reset(new FMovieSceneSubtitleComponentTypes)
20 Возвращает GMovieSceneSubtitlesComponentTypes.Get()
```

<a id="sym-813455"></a>

## FMovieSceneSubtitleComponentTypes::Destroy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitleComponentTypes.cpp, строка 23 · function

```
void FMovieSceneSubtitleComponentTypes::Destroy()
```

AST · строки 23–27

```
25 Вызывает GMovieSceneSubtitlesComponentTypes.Reset()
26 Записывает в GMovieSceneSubtitlesComponentTypesDestroyed значение true
```

<a id="sym-813456"></a>

## FMovieSceneSubtitleComponentTypes::FMovieSceneSubtitleComponentTypes

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitleComponentTypes.cpp, строка 29 · function

```
FMovieSceneSubtitleComponentTypes::FMovieSceneSubtitleComponentTypes()
```

AST · строки 29–36

```
31 Объявляет — using namespace UE::MovieScene;
32 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
33 Вызывает check(ComponentRegistry)
35 Вызывает ComponentRegistry->NewComponentType(&SubtitleData, TEXT("SubtitleData Component"))
```

<a id="sym-813457"></a>

## UMovieSceneSubtitleSection::UMovieSceneSubtitleSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitleSection.cpp, строка 18 · function

```
UMovieSceneSubtitleSection::UMovieSceneSubtitleSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-813458"></a>

## UMovieSceneSubtitleSection::GetAutoSizeRange

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitleSection.cpp, строка 23 · function

```
TOptional<TRange<FFrameNumber>> UMovieSceneSubtitleSection::GetAutoSizeRange() const
```

AST · строки 23–34

```
25 Если (!Subtitle)
27   Возвращает TRange<FFrameNumber>()
31 Объявляет — const FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
32 Объявляет — const FFrameTime DurationToUse = Subtitle->GetMaximumDuration() * FrameRate;
33 Возвращает TRange<FFrameNumber>(GetInclusiveStartFrame(), GetInclusiveStartFrame() + DurationToUse.FrameNumber)
```

<a id="sym-813459"></a>

## UMovieSceneSubtitleSection::PopulateEvaluationFieldImpl

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitleSection.cpp, строка 36 · function

```
bool UMovieSceneSubtitleSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 36–43

```
39 Вызывает check(OutFieldBuilder)
41 Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, this)
42 Возвращает true
```

<a id="sym-813460"></a>

## UMovieSceneSubtitleSection::ImportEntityImpl

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitleSection.cpp, строка 45 · function

```
void UMovieSceneSubtitleSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 45–68

```
48 Вызывает check(OutImportedEntity)
50 Если (!Subtitle)
52   Завершает вызов без значения
55 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
56 Вызывает check(BuiltInComponents)
58 Объявляет — FMovieSceneSubtitleComponentTypes* SubtitleComponents = FMovieSceneSubtitleComponentTypes::Get();
59 Вызывает check(SubtitleComponents)
61 Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
63 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTagConditional(BuiltInComponents->Tags.Root, !ObjectBindingID.IsValid()) .Add(SubtitleComponents->SubtitleData, FSubtitleDataComponent{ this, EMovieScenePlayerStatus::Type::Stopped }))
```

<a id="sym-813461"></a>

## UMovieSceneSubtitlesSystem::UMovieSceneSubtitlesSystem

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesSystem.cpp, строка 17 · function

```
UMovieSceneSubtitlesSystem::UMovieSceneSubtitlesSystem(const FObjectInitializer & ObjInit)
```

AST · строки 17–26

```
18 Инициализирует — : UMovieSceneEntitySystem(ObjInit)
20 Объявляет — FMovieSceneSubtitleComponentTypes* SubtitlesComponents = FMovieSceneSubtitleComponentTypes::Get();
21 Вызывает check(SubtitlesComponents)
23 Записывает в RelevantComponent значение SubtitlesComponents->SubtitleData
25 Записывает в Phase значение ESystemPhase::Scheduling
```

<a id="sym-813462"></a>

## UMovieSceneSubtitlesSystem::~UMovieSceneSubtitlesSystem

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesSystem.cpp, строка 28 · function

```
UMovieSceneSubtitlesSystem::~UMovieSceneSubtitlesSystem()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-813463"></a>

## UMovieSceneSubtitlesSystem::OnSchedulePersistentTasks

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesSystem.cpp, строка 32 · function

```
void UMovieSceneSubtitlesSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 32–49

```
34 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
35 Вызывает check(BuiltInComponents)
37 Объявляет — const FMovieSceneSubtitleComponentTypes* SubtitleComponents = FMovieSceneSubtitleComponentTypes::Get();
38 Вызывает check(SubtitleComponents)
40 Вызывает check(Linker)
41 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
42 Вызывает check(InstanceRegistry)
44 Объявляет — FTaskID EvaluateTask = FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Write(SubtitleComponents->SubtitleData) .SetDesiredThread(ENamedThreads::GameThread) .Schedule_PerAllocation<FEvaluateSubtitles>(&Linker->EntityManager, TaskScheduler, *InstanceRegistry);
```

<a id="sym-813464"></a>

## UMovieSceneSubtitlesSystem::OnRun

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesSystem.cpp, строка 51 · function

```
void UMovieSceneSubtitlesSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 51–70

```
53 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
54 Вызывает check(BuiltInComponents)
56 Объявляет — const FMovieSceneSubtitleComponentTypes* SubtitleComponents = FMovieSceneSubtitleComponentTypes::Get();
57 Вызывает check(SubtitleComponents)
59 Вызывает check(Linker)
60 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
61 Вызывает check(InstanceRegistry)
63 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Write(SubtitleComponents->SubtitleData) .SetDesiredThread(ENamedThreads::GameThread) .template Dispatch_PerAllocation<FEvaluateSubtitles>(&Linker->EntityManager, InPrerequisites, &Subsequents, *InstanceRegistry)
```

<a id="sym-813465"></a>

## UMovieSceneSubtitlesTrack::UMovieSceneSubtitlesTrack

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 17 · function

```
UMovieSceneSubtitlesTrack::UMovieSceneSubtitlesTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-813466"></a>

## UMovieSceneSubtitlesTrack::AddNewSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 22 · function

```
UMovieSceneSection * UMovieSceneSubtitlesTrack::AddNewSubtitle(const USubtitleAssetUserData & Subtitle,FFrameNumber InStartTime)
```

Возвращает результат AddNewSubtitleOnRow с аргументами Subtitle, InStartTime, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает AddNewSubtitleOnRow(Subtitle, InStartTime, INDEX_NONE)
```

<a id="sym-813467"></a>

## UMovieSceneSubtitlesTrack::AddNewSubtitleOnRow

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 27 · function

```
UMovieSceneSection * UMovieSceneSubtitlesTrack::AddNewSubtitleOnRow(const USubtitleAssetUserData & Subtitle,FFrameNumber InStartTime,int32 InRowIndex)
```

AST · строки 27–52

```
29 Объявляет — UMovieSceneSubtitleSection* NewSection = Cast<UMovieSceneSubtitleSection>(CreateNewSection());
31 Объявляет — const FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
32 Объявляет — const float SubtitleDuration = Subtitle.GetMaximumDuration();
35 Объявляет — const bool UseDefaultDuration = Subtitle.Subtitles.IsEmpty();
38 Объявляет — const FFrameTime DurationToUse = UseDefaultDuration ? (DefaultSubtitleSectionDuration * FrameRate) : (SubtitleDuration * FrameRate);
40 Вызывает NewSection->InitialPlacementOnRow(SubtitleSections, InStartTime, DurationToUse.FrameNumber.Value, InRowIndex)
41 Вызывает NewSection->SetSubtitle(Subtitle)
44 Если (UseDefaultDuration)
46   Вызывает NewSection->SetColorTint(FColor::Orange)
49 Вызывает SubtitleSections.Add(NewSection)
51 Возвращает NewSection
```

<a id="sym-813468"></a>

## UMovieSceneSubtitlesTrack::SupportsType

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 54 · function

```
bool UMovieSceneSubtitlesTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 54–57

```
56 Возвращает SectionClass == UMovieSceneSubtitleSection::StaticClass()
```

<a id="sym-813469"></a>

## UMovieSceneSubtitlesTrack::RemoveAllAnimationData

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 59 · function

```
void UMovieSceneSubtitlesTrack::RemoveAllAnimationData()
```

Возвращает результат SubtitleSections.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает SubtitleSections.Empty()
```

<a id="sym-813470"></a>

## UMovieSceneSubtitlesTrack::HasSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 64 · function

```
bool UMovieSceneSubtitlesTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат SubtitleSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает SubtitleSections.Contains(&Section)
```

<a id="sym-813471"></a>

## UMovieSceneSubtitlesTrack::AddSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 69 · function

```
void UMovieSceneSubtitlesTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление SubtitleSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает SubtitleSections.Add(&Section)
```

<a id="sym-813472"></a>

## UMovieSceneSubtitlesTrack::RemoveSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 74 · function

```
void UMovieSceneSubtitlesTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление SubtitleSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает SubtitleSections.Remove(&Section)
```

<a id="sym-813473"></a>

## UMovieSceneSubtitlesTrack::RemoveSectionAt

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 79 · function

```
void UMovieSceneSubtitlesTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление SubtitleSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает SubtitleSections.RemoveAt(SectionIndex)
```

<a id="sym-813474"></a>

## UMovieSceneSubtitlesTrack::IsEmpty

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 84 · function

```
bool UMovieSceneSubtitlesTrack::IsEmpty() const
```

Возвращает результат SubtitleSections.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает SubtitleSections.IsEmpty()
```

<a id="sym-813475"></a>

## UMovieSceneSubtitlesTrack::GetAllSections

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 89 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneSubtitlesTrack::GetAllSections() const
```

Границы Ctags · строки 89–92

```
91 Возвращает SubtitleSections
```

<a id="sym-813476"></a>

## UMovieSceneSubtitlesTrack::SupportsMultipleRows

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 94 · function

```
bool UMovieSceneSubtitlesTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–97

```
96 Возвращает true
```

<a id="sym-813477"></a>

## UMovieSceneSubtitlesTrack::CreateNewSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/MovieSceneSubtitlesTrack.cpp, строка 99 · function

```
UMovieSceneSection * UMovieSceneSubtitlesTrack::CreateNewSection()
```

AST · строки 99–102

```
101 Возвращает NewObject<UMovieSceneSubtitleSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-813478"></a>

## USubtitleWidget::NativeConstruct

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitleWidget.cpp, строка 11 · function

```
void USubtitleWidget::NativeConstruct()
```

AST · строки 11–16

```
13 Вызывает Super::NativeConstruct()
15 Вызывает StopDisplayingAllSubtitles()
```

<a id="sym-813479"></a>

## USubtitleWidget::StartDisplayingSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitleWidget.cpp, строка 18 · function

```
void USubtitleWidget::StartDisplayingSubtitle(const FSubtitleAssetData & Subtitle)
```

AST · строки 18–72

```
21 Объявляет — UTextBlock* TextToModify = nullptr;
22 Объявляет — UBorder* BorderToModify = nullptr;
24 Объявляет — const ESubtitleType SubtitleType = Subtitle.SubtitleType;
26 Выбор ветви — switch (SubtitleType)
28   Ветка default
30     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "An unrecognized subtitle type was queued for display. Using the standard Subtitle text block as a fallback.")
34   Ветка ESubtitleType::Subtitle
36     Записывает в TextToModify значение DialogSubtitleBlock
37     Записывает в BorderToModify значение DialogBorder
38     Выходит из ближайшего цикла или switch — break;
41   Ветка ESubtitleType::ClosedCaption
43     Записывает в TextToModify значение CaptionSubtitleBlock
44     Записывает в BorderToModify значение CaptionBorder
45     Выходит из ближайшего цикла или switch — break;
48   Ветка ESubtitleType::AudioDescription
50     Записывает в TextToModify значение DescriptionSubtitleBlock
51     Записывает в BorderToModify значение DescriptionBorder
52     Выходит из ближайшего цикла или switch — break;
58 Если (IsValid(TextToModify))
60   Вызывает TextToModify->SetText(Subtitle.Text)
61   Вызывает TextToModify->SetVisibility(ESlateVisibility::HitTestInvisible)
64   Если (IsValid(BorderToModify))
66     Вызывает BorderToModify->SetVisibility(ESlateVisibility::HitTestInvisible)
70   Записывает в CurrentlyDisplayedSubtitles[SubtitleType] значение Subtitle
```

<a id="sym-813480"></a>

## USubtitleWidget::StopDisplayingSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitleWidget.cpp, строка 74 · function

```
void USubtitleWidget::StopDisplayingSubtitle(const FSubtitleAssetData & Subtitle)
```

AST · строки 74–119

```
76 Объявляет — UTextBlock* TextToModify = nullptr;
77 Объявляет — UBorder* BorderToModify = nullptr;
80 Объявляет — const ESubtitleType SubtitleType = Subtitle.SubtitleType;
81 Если (CurrentlyDisplayedSubtitles[SubtitleType].IsSet() && CurrentlyDisplayedSubtitles[SubtitleType] == Subtitle)
83   Выбор ветви — switch (SubtitleType)
85     Ветка default
86     Ветка ESubtitleType::Subtitle
88       Записывает в TextToModify значение DialogSubtitleBlock
89       Записывает в BorderToModify значение DialogBorder
90       Выходит из ближайшего цикла или switch — break;
93     Ветка ESubtitleType::ClosedCaption
95       Записывает в TextToModify значение CaptionSubtitleBlock
96       Записывает в BorderToModify значение CaptionBorder
97       Выходит из ближайшего цикла или switch — break;
100     Ветка ESubtitleType::AudioDescription
102       Записывает в TextToModify значение DescriptionSubtitleBlock
103       Записывает в BorderToModify значение DescriptionBorder
104       Выходит из ближайшего цикла или switch — break;
109   Если (IsValid(TextToModify))
111     Вызывает TextToModify->SetVisibility(ESlateVisibility::Collapsed)
113     Если (IsValid(BorderToModify))
115       Вызывает BorderToModify->SetVisibility(ESlateVisibility::Collapsed)
```

<a id="sym-813481"></a>

## USubtitleWidget::StopDisplayingAllSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitleWidget.cpp, строка 121 · function

```
void USubtitleWidget::StopDisplayingAllSubtitles()
```

AST · строки 121–152

```
124 Если (IsValid(DialogSubtitleBlock))
126   Вызывает DialogSubtitleBlock->SetVisibility(ESlateVisibility::Collapsed)
129 Если (IsValid(CaptionSubtitleBlock))
131   Вызывает CaptionSubtitleBlock->SetVisibility(ESlateVisibility::Collapsed)
134 Если (IsValid(DescriptionSubtitleBlock))
136   Вызывает DescriptionSubtitleBlock->SetVisibility(ESlateVisibility::Collapsed)
140 Если (IsValid(DialogBorder))
142   Вызывает DialogBorder->SetVisibility(ESlateVisibility::Collapsed)
144 Если (IsValid(CaptionBorder))
146   Вызывает CaptionBorder->SetVisibility(ESlateVisibility::Collapsed)
148 Если (IsValid(DescriptionBorder))
150   Вызывает DescriptionBorder->SetVisibility(ESlateVisibility::Collapsed)
```

<a id="sym-813482"></a>

## USubtitleWidget::USubtitleWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitleWidget.cpp, строка 154 · function

```
USubtitleWidget::USubtitleWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 154–161

```
155 Инициализирует — : UUserWidget(ObjectInitializer)
158 Вызывает CurrentlyDisplayedSubtitles.Add({ ESubtitleType::Subtitle, TOptional<FSubtitleAssetData>() })
159 Вызывает CurrentlyDisplayedSubtitles.Add({ ESubtitleType::AudioDescription, TOptional<FSubtitleAssetData>() })
160 Вызывает CurrentlyDisplayedSubtitles.Add({ ESubtitleType::ClosedCaption, TOptional<FSubtitleAssetData>() })
```

<a id="sym-813483"></a>

## DEFINE_LOG_CATEGORY

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAndClosedCaptionsModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogSubtitlesAndClosedCaptions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-813484"></a>

## FSubtitlesAndClosedCaptionsModule::StartupModule

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAndClosedCaptionsModule.cpp, строка 11 · function

```
void FSubtitlesAndClosedCaptionsModule::StartupModule()
```

AST · строки 11–14

```
13 Вызывает IModularFeatures::Get().RegisterModularFeature(ISubtitlesAndClosedCaptionsModule::GetModularFeatureName(), this)
```

<a id="sym-813485"></a>

## FSubtitlesAndClosedCaptionsModule::ShutdownModule

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAndClosedCaptionsModule.cpp, строка 16 · function

```
void FSubtitlesAndClosedCaptionsModule::ShutdownModule()
```

AST · строки 16–19

```
18 Вызывает IModularFeatures::Get().UnregisterModularFeature(ISubtitlesAndClosedCaptionsModule::GetModularFeatureName(), this)
```

<a id="sym-813486"></a>

## FSubtitlesAndClosedCaptionsModule::GetAssetUserDataClass

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAndClosedCaptionsModule.cpp, строка 21 · function

```
TSubclassOf<UAssetUserData> FSubtitlesAndClosedCaptionsModule::GetAssetUserDataClass() const
```

Возвращает результат USubtitleAssetUserData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает USubtitleAssetUserData::StaticClass()
```

<a id="sym-813487"></a>

## IMPLEMENT_MODULE

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAndClosedCaptionsModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FSubtitlesAndClosedCaptionsModule,SubtitlesAndClosedCaptions)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-813488"></a>

## USubtitlesAudioSubsystem::Initialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 13 · function

```
void USubtitlesAudioSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 13–17

```
15 Вызывает Super::Initialize(Collection)
16 Вызывает USoundNodeDialoguePlayer::OnDialogueSoundWaveProxyParsed.AddUObject(this, &USubtitlesAudioSubsystem::OnDialogueSoundWaveProxyParsed)
```

<a id="sym-813489"></a>

## USubtitlesAudioSubsystem::Deinitialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 19 · function

```
void USubtitlesAudioSubsystem::Deinitialize()
```

AST · строки 19–23

```
21 Вызывает USoundNodeDialoguePlayer::OnDialogueSoundWaveProxyParsed.RemoveAll(this)
22 Вызывает Super::Deinitialize()
```

<a id="sym-813490"></a>

## USubtitlesAudioSubsystem::NotifyActiveSoundCreated

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 25 · function

```
void USubtitlesAudioSubsystem::NotifyActiveSoundCreated(FActiveSound & ActiveSound)
```

AST · строки 25–54

```
27 Объявляет — USoundBase* Sound = ActiveSound.GetSound();
29 Если (IsValid(Sound))
31   Если (Sound->HasAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()))
33     Объявляет — const USubtitleAssetUserData* SubtitleAsset = CastChecked<USubtitleAssetUserData>(Sound->GetAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()));
34     Перебор — for (const FSubtitleAssetData& Subtitle : SubtitleAsset->Subtitles)
36       Объявляет — const bool bUseDurationProperty = (Subtitle.SubtitleDurationType == ESubtitleDurationType::UseDurationProperty);
37       Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(FQueueSubtitleParameters{ Subtitle }, bUseDurationProperty ? ESubtitleTiming::InternallyTimed : ESubtitleTiming::ExternallyTimed)
43   Объявляет — static const IConsoleVariable* CVarUseNewSubtitles = IConsoleManager::Get().FindConsoleVariable(TEXT("au.UseNewSubtitles"));
45   Если (CVarUseNewSubtitles && CVarUseNewSubtitles->GetBool() && ActiveSound.bHandleSubtitles)
47     Объявляет — const UDialogueSoundWaveProxy* DialogueWave = Cast<UDialogueSoundWaveProxy>(Sound);
48     Если (IsValid(DialogueWave))
50       Вызывает QueueSubtitleFromDialogueWaveProxy(DialogueWave, ActiveSound)
```

<a id="sym-813491"></a>

## USubtitlesAudioSubsystem::NotifyActiveSoundDeleting

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 56 · function

```
void USubtitlesAudioSubsystem::NotifyActiveSoundDeleting(const FActiveSound & ActiveSound)
```

AST · строки 56–98

```
58 Объявляет — USoundBase* Sound = ActiveSound.GetSound();
60 Если (IsValid(Sound))
62   Если (Sound->HasAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()))
64     Объявляет — const USubtitleAssetUserData* SubtitleAsset = CastChecked<USubtitleAssetUserData>(Sound->GetAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()));
65     Перебор — for (const FSubtitleAssetData& Subtitle : SubtitleAsset->Subtitles)
67       Объявляет — const bool bUseDurationProperty = (Subtitle.SubtitleDurationType == ESubtitleDurationType::UseDurationProperty);
72       Если (!bUseDurationProperty)
74         Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.ExecuteIfBound(Subtitle)
79   Объявляет — static const IConsoleVariable* CVarUseNewSubtitles = IConsoleManager::Get().FindConsoleVariable(TEXT("au.UseNewSubtitles"));
81   Если (CVarUseNewSubtitles && CVarUseNewSubtitles->GetBool() && ActiveSound.bHandleSubtitles)
83     Объявляет — const UDialogueSoundWaveProxy* DialogueWave = Cast<UDialogueSoundWaveProxy>(Sound);
84     Если (IsValid(DialogueWave))
86       Вызывает StopSubtitleFromDialogueWaveProxy(DialogueWave, ActiveSound)
88     Иначе
88       Если (TArray<FSubtitleAssetData>* Subtitles = QueuedSubtitlesByPlayOrder.Find(ActiveSound.GetPlayOrder()))
90         Перебор — for (const FSubtitleAssetData& Subtitle : *Subtitles)
92           Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.ExecuteIfBound(Subtitle)
94         Вызывает QueuedSubtitlesByPlayOrder.Remove(ActiveSound.GetPlayOrder())
```

<a id="sym-813492"></a>

## USubtitlesAudioSubsystem::OnDialogueSoundWaveProxyParsed

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 100 · function

```
void USubtitlesAudioSubsystem::OnDialogueSoundWaveProxyParsed(const FActiveSound & ActiveSound,const UDialogueSoundWaveProxy * Proxy)
```

AST · строки 100–118

```
102 Если (ActiveSound.bHandleSubtitles)
104   Вызывает ExecuteOnGameThread( TEXT("USubtitlesAudioSubsystem::QueueSubtitleFromParsedSoundWaveProxy"), [WeakThis = TWeakObjectPtr<USubtitlesAudioSubsystem>(this), Text = Proxy->GetSubtitleText(), Priority = ActiveSound.SubtitlePriority, Duration = Proxy->GetDuration(), StartOffset = ActiveSound.RequestedStartTime, PlayOrder = ActiveSound.GetPlayOrder()]() { if (TStrongObjectPtr<USubtitlesAudioSubsystem> ThisPin = WeakThis.Pin()) { ThisPin->QueueSubtitleFromParsedSoundWaveProxy(Text, Priority, Duration, StartOffset, PlayOrder); } } )
```

<a id="sym-813493"></a>

## USubtitlesAudioSubsystem::OnDialogueSoundWaveProxyParsed::__anon93c5e3a90102

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 110 · function

```
USubtitlesAudioSubsystem::OnDialogueSoundWaveProxyParsed::__anon93c5e3a90102()
```

Лямбда AST · строки 110–115

```
107 Захват лямбды — [WeakThis = TWeakObjectPtr<USubtitlesAudioSubsystem>(this), Text = Proxy->GetSubtitleText(), Priority = ActiveSound.SubtitlePriority, Duration = Proxy->GetDuration(), StartOffset = ActiveSound.RequestedStartTime, PlayOrder = ActiveSound.GetPlayOrder()]
111 Если (TStrongObjectPtr<USubtitlesAudioSubsystem> ThisPin = WeakThis.Pin())
113   Вызывает ThisPin->QueueSubtitleFromParsedSoundWaveProxy(Text, Priority, Duration, StartOffset, PlayOrder)
```

<a id="sym-813494"></a>

## USubtitlesAudioSubsystem::QueueSubtitleFromParsedSoundWaveProxy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 120 · function

```
void USubtitlesAudioSubsystem::QueueSubtitleFromParsedSoundWaveProxy(const FText Text,const float Priority,const float Duration,const float StartOffset,const uint32 PlayOrder)
```

AST · строки 120–139

```
123 Объявляет — static const IConsoleVariable* CVarUseNewSubtitles = IConsoleManager::Get().FindConsoleVariable(TEXT("au.UseNewSubtitles"));
125 Если (!CVarUseNewSubtitles || !CVarUseNewSubtitles->GetBool())
127   Завершает вызов без значения
130 Объявляет — FSubtitleAssetData SubtitleCue;
131 Записывает в SubtitleCue.Text значение Text
132 Записывает в SubtitleCue.Priority значение Priority
133 Записывает в SubtitleCue.Duration значение Duration
134 Записывает в SubtitleCue.StartOffset значение StartOffset
136 Вызывает QueuedSubtitlesByPlayOrder.FindOrAdd(PlayOrder).Add(SubtitleCue)
138 Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(FQueueSubtitleParameters{ SubtitleCue }, ESubtitleTiming::InternallyTimed)
```

<a id="sym-813495"></a>

## USubtitlesAudioSubsystem::QueueSubtitleFromDialogueWaveProxy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 141 · function

```
void USubtitlesAudioSubsystem::QueueSubtitleFromDialogueWaveProxy(const UDialogueSoundWaveProxy * DialogueWaveProxy,const FActiveSound & ActiveSound)
```

AST · строки 141–151

```
143 Вызывает check(ActiveSound.bHandleSubtitles)
144 Объявляет — FSubtitleAssetData SubtitleCue;
145 Записывает в SubtitleCue.Text значение DialogueWaveProxy->GetSubtitleText()
146 Записывает в SubtitleCue.Priority значение ActiveSound.SubtitlePriority
147 Записывает в SubtitleCue.Duration значение DialogueWaveProxy->GetDuration()
148 Записывает в SubtitleCue.StartOffset значение ActiveSound.RequestedStartTime
150 Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(FQueueSubtitleParameters{ SubtitleCue }, ESubtitleTiming::InternallyTimed)
```

<a id="sym-813496"></a>

## USubtitlesAudioSubsystem::StopSubtitleFromDialogueWaveProxy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesAudioSubsystem.cpp, строка 153 · function

```
void USubtitlesAudioSubsystem::StopSubtitleFromDialogueWaveProxy(const UDialogueSoundWaveProxy * DialogueWaveProxy,const FActiveSound & ActiveSound)
```

AST · строки 153–163

```
155 Вызывает check(ActiveSound.bHandleSubtitles)
156 Объявляет — FSubtitleAssetData SubtitleCue;
157 Записывает в SubtitleCue.Text значение DialogueWaveProxy->GetSubtitleText()
158 Записывает в SubtitleCue.Priority значение ActiveSound.SubtitlePriority
159 Записывает в SubtitleCue.Duration значение DialogueWaveProxy->GetDuration()
160 Записывает в SubtitleCue.StartOffset значение ActiveSound.RequestedStartTime
162 Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.ExecuteIfBound(SubtitleCue)
```

<a id="sym-813497"></a>

## USubtitlesBlueprintFunctionLibrary::QueueSubtitlesFromAsset

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 12 · function

```
void USubtitlesBlueprintFunctionLibrary::QueueSubtitlesFromAsset(TSoftObjectPtr<USubtitleAssetUserData> SubtitleAsset)
```

AST · строки 12–25

```
14 Если (SubtitleAsset.IsValid())
16   Перебор — for (const FSubtitleAssetData& Subtitle : SubtitleAsset->Subtitles)
18     Объявляет — FQueueSubtitleParameters Params{ Subtitle };
22     Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(Params, ESubtitleTiming::InternallyTimed)
```

<a id="sym-813498"></a>

## USubtitlesBlueprintFunctionLibrary::StopSubtitlesInAsset

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 27 · function

```
void USubtitlesBlueprintFunctionLibrary::StopSubtitlesInAsset(TSoftObjectPtr<USubtitleAssetUserData> SubtitleAsset)
```

AST · строки 27–36

```
29 Если (SubtitleAsset.IsValid())
31   Перебор — for (const FSubtitleAssetData& Subtitle : SubtitleAsset->Subtitles)
33     Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.ExecuteIfBound(Subtitle)
```

<a id="sym-813499"></a>

## USubtitlesBlueprintFunctionLibrary::QueueSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 39 · function

```
void USubtitlesBlueprintFunctionLibrary::QueueSubtitle(const FSubtitleAssetData & Subtitle,const ESubtitleTiming Timing)
```

AST · строки 39–43

```
41 Объявляет — FQueueSubtitleParameters Params{ Subtitle };
42 Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(Params, Timing)
```

<a id="sym-813500"></a>

## USubtitlesBlueprintFunctionLibrary::QueueSingleSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 45 · function

```
void USubtitlesBlueprintFunctionLibrary::QueueSingleSubtitle(const FText Text,const float Duration,const float StartOffset,const float Priority,const ESubtitleType SubtitleType,const ESubtitleTiming Timing)
```

AST · строки 45–58

```
48 Объявляет — FSubtitleAssetData Subtitle{ .Text = Text, .SubtitleDurationType = ESubtitleDurationType::UseDurationProperty, // There is no sound to synchronize to, so use the provided duration. .Duration = Duration, .StartOffset = StartOffset, .Priority = Priority, .SubtitleType = SubtitleType, };
56 Объявляет — FQueueSubtitleParameters Params{ Subtitle };
57 Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(Params, Timing)
```

<a id="sym-813501"></a>

## USubtitlesBlueprintFunctionLibrary::IsSubtitleActive

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 60 · function

```
bool USubtitlesBlueprintFunctionLibrary::IsSubtitleActive(const FSubtitleAssetData & Subtitle)
```

AST · строки 60–67

```
62 Если (!FSubtitlesAndClosedCaptionsDelegates::IsSubtitleActive.IsBound())
64   Возвращает false
66 Возвращает FSubtitlesAndClosedCaptionsDelegates::IsSubtitleActive.Execute(Subtitle)
```

<a id="sym-813502"></a>

## USubtitlesBlueprintFunctionLibrary::StopSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 69 · function

```
void USubtitlesBlueprintFunctionLibrary::StopSubtitle(const FSubtitleAssetData & Subtitle)
```

Передаёт управление FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.ExecuteIfBound с аргументами Subtitle. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.ExecuteIfBound(Subtitle)
```

<a id="sym-813503"></a>

## USubtitlesBlueprintFunctionLibrary::StopAllSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 74 · function

```
void USubtitlesBlueprintFunctionLibrary::StopAllSubtitles()
```

Передаёт управление FSubtitlesAndClosedCaptionsDelegates::StopAllSubtitles.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FSubtitlesAndClosedCaptionsDelegates::StopAllSubtitles.ExecuteIfBound()
```

<a id="sym-813504"></a>

## USubtitlesBlueprintFunctionLibrary::ReplaceSubtitleWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesBlueprintFunctionLibrary.cpp, строка 79 · function

```
void USubtitlesBlueprintFunctionLibrary::ReplaceSubtitleWidget(const TSoftClassPtr<USubtitleWidget> & NewWidgetAsset)
```

AST · строки 79–105

```
82 Если (GEngine == nullptr)
84   Завершает вызов без значения
88 Если (const UGameViewportClient* Viewport = GEngine->GameViewport)
90   Объявляет — const FWorldContext& WorldContext = GEngine->GetWorldContextFromGameViewportChecked(Viewport);
91   Объявляет — UWorld* World = WorldContext.World();
93   Если (IsValid(World))
96     Объявляет — UWorldSubsystem* WorldSubsystem = USubsystemBlueprintLibrary::GetWorldSubsystem(World, USubtitlesSubsystem::StaticClass());
97     Объявляет — USubtitlesSubsystem* SubtitlesSubsystem = Cast<USubtitlesSubsystem>(WorldSubsystem);
99     Если (IsValid(SubtitlesSubsystem))
101       Вызывает SubtitlesSubsystem->ReplaceWidget(NewWidgetAsset)
```

<a id="sym-813505"></a>

## USubtitlesSettings::USubtitlesSettings

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSettings.cpp, строка 8 · function

```
USubtitlesSettings::USubtitlesSettings()
```

AST · строки 8–12

```
10 Записывает в WidgetToUseAsSubclass значение SubtitleWidgetToUse.Get()
11 Записывает в DefaultWidgetToUseAsSubclass значение SubtitleWidgetToUseDefault.Get()
```

<a id="sym-813506"></a>

## USubtitlesSubsystem::Initialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 35 · function

```
void USubtitlesSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 35–41

```
37 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
38 Записывает в AssetRegistry значение &AssetRegistryModule.Get()
40 Вызывает BindDelegates()
```

<a id="sym-813507"></a>

## USubtitlesSubsystem::Deinitialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 43 · function

```
void USubtitlesSubsystem::Deinitialize()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает UnbindDelegates()
```

<a id="sym-813508"></a>

## USubtitlesSubsystem::BindDelegates

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 48 · function

```
void USubtitlesSubsystem::BindDelegates()
```

AST · строки 48–58

```
50 Если (TryCreateUMGWidget())
52   Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.BindUObject(this, &USubtitlesSubsystem::QueueSubtitle)
53   Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitleFromSoundWaveName.BindUObject(this, &USubtitlesSubsystem::QueueSubtitleFromSoundWaveName)
54   Вызывает FSubtitlesAndClosedCaptionsDelegates::IsSubtitleActive.BindUObject(this, &USubtitlesSubsystem::IsSubtitleActive)
55   Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.BindUObject(this, &USubtitlesSubsystem::StopSubtitle)
56   Вызывает FSubtitlesAndClosedCaptionsDelegates::StopAllSubtitles.BindUObject(this, &USubtitlesSubsystem::StopAllSubtitles)
```

<a id="sym-813509"></a>

## USubtitlesSubsystem::UnbindDelegates

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 60 · function

```
void USubtitlesSubsystem::UnbindDelegates()
```

AST · строки 60–67

```
62 Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.Unbind()
63 Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitleFromSoundWaveName.Unbind()
64 Вызывает FSubtitlesAndClosedCaptionsDelegates::IsSubtitleActive.Unbind()
65 Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.Unbind()
66 Вызывает FSubtitlesAndClosedCaptionsDelegates::StopAllSubtitles.Unbind()
```

<a id="sym-813510"></a>

## USubtitlesSubsystem::QueueSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 69 · function

```
void USubtitlesSubsystem::QueueSubtitle(FQueueSubtitleParameters Params,const ESubtitleTiming Timing)
```

AST · строки 69–111

```
72 Если (GEngine == nullptr)
74   Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Couldn't check if subtitles are enabled, because GEngine nullptr.")
75   Завершает вызов без значения
77 Если (!GEngine->bSubtitlesEnabled || GEngine->bSubtitlesForcedOff)
79   Завершает вызов без значения
82 Объявляет — const FSubtitleAssetData& Subtitle = Params.Subtitle;
83 Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Display, "QueueSubtitle: {Name}", Subtitle.Text.ToString())
86 Объявляет — float Duration = InfiniteDuration;
87 Если (Timing == ESubtitleTiming::InternallyTimed)
89   Записывает в Duration значение Params.Duration.IsSet() ? Params.Duration.GetValue() : Subtitle.Duration
92 Объявляет — const float StartOffset = Params.StartOffset.IsSet() ? Params.StartOffset.GetValue() : Subtitle.StartOffset;
94 Если (IsInGameThread())
96   Вызывает AddActiveSubtitle(Subtitle, Duration, StartOffset, Timing)
98 Иначе
100   Вызывает ExecuteOnGameThread( TEXT("USubtitlesSubsystem::HandleQueueSubtitle"), [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), Subtitle, Duration, StartOffset, Timing]() { if (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin()) { ThisPin->AddActiveSubtitle(Subtitle, Duration, StartOffset, Timing); } } )
```

<a id="sym-813511"></a>

## USubtitlesSubsystem::QueueSubtitle::__anonaefc43970102

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 103 · function

```
USubtitlesSubsystem::QueueSubtitle::__anonaefc43970102()
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), Subtitle, Duration, StartOffset, Timing]
104 Если (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin())
106   Вызывает ThisPin->AddActiveSubtitle(Subtitle, Duration, StartOffset, Timing)
```

<a id="sym-813512"></a>

## USubtitlesSubsystem::QueueSubtitleFromSoundWaveName

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 113 · function

```
void USubtitlesSubsystem::QueueSubtitleFromSoundWaveName(const FName & SoundName,const FName & PackageName,const float Duration)
```

AST · строки 113–133

```
116 Если (IsInGameThread())
118   Вызывает FindAndQueueSubtitleFromSoundName(SoundName, PackageName, Duration)
120 Иначе
122   Вызывает ExecuteOnGameThread( TEXT("USubtitlesSubsystem::FindAndQueueSubtitleFromSoundName"), [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), SoundName, PackageName, Duration]() { if (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin()) { ThisPin->FindAndQueueSubtitleFromSoundName(SoundName, PackageName, Duration); } } )
```

<a id="sym-813513"></a>

## USubtitlesSubsystem::QueueSubtitleFromSoundWaveName::__anonaefc43970202

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 125 · function

```
USubtitlesSubsystem::QueueSubtitleFromSoundWaveName::__anonaefc43970202()
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), SoundName, PackageName, Duration]
126 Если (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin())
128   Вызывает ThisPin->FindAndQueueSubtitleFromSoundName(SoundName, PackageName, Duration)
```

<a id="sym-813514"></a>

## USubtitlesSubsystem::AddActiveSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 135 · function

```
void USubtitlesSubsystem::AddActiveSubtitle(const FSubtitleAssetData & Subtitle,float Duration,const float StartOffset,const ESubtitleTiming Timing)
```

AST · строки 135–177

```
137 Если (!ensureMsgf(IsInGameThread(), TEXT("AddActiveSubtitle must be run on the GameThread. This should be done automatically through public functions like QueueSubtitle.")))
139   Завершает вызов без значения
143 Объявляет — const FActiveSubtitleAssetData* FoundActiveSubtitle = ActiveSubtitles.FindByPredicate( [&Subtitle](const FActiveSubtitleAssetData& ActiveSubtitle) { return ActiveSubtitle.Subtitle == Subtitle; });
145 Если (FoundActiveSubtitle != nullptr)
147   Вызывает RemoveActiveSubtitle(Subtitle)
150 Объявляет — FActiveSubtitleAssetData NewActiveSubtitle{ Subtitle };
153 Если (StartOffset > 0.f)
157   Объявляет — FTimerDelegate Delegate;
158   Вызывает Delegate.BindUFunction(this, FName(TEXT("MakeDelayedSubtitleActive")), NewActiveSubtitle.Subtitle, Timing)
159   Вызывает GetWorldRef().GetTimerManager().SetTimer(NewActiveSubtitle.DurationTimerHandle, MoveTemp(Delegate), StartOffset, /*bLoop=*/false)
161   Вызывает DelayedSubtitles.Add(MoveTemp(NewActiveSubtitle))
163 Иначе
165   Если (Timing == ESubtitleTiming::InternallyTimed)
169     Объявляет — FTimerDelegate Delegate;
170     Вызывает Delegate.BindUFunction(this, FName(TEXT("RemoveActiveSubtitle")), NewActiveSubtitle.Subtitle)
171     Записывает в Duration значение FMath::Max(Duration, SubtitleMinDuration)
172     Вызывает GetWorldRef().GetTimerManager().SetTimer(NewActiveSubtitle.DurationTimerHandle, MoveTemp(Delegate), Duration, /*bLoop=*/false)
175   Вызывает AddAndDisplaySubtitle(NewActiveSubtitle)
```

<a id="sym-813515"></a>

## USubtitlesSubsystem::AddActiveSubtitle::__anonaefc43970302

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 144 · function

```
USubtitlesSubsystem::AddActiveSubtitle::__anonaefc43970302(const FActiveSubtitleAssetData& ActiveSubtitle)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [&Subtitle]
144 Возвращает ActiveSubtitle.Subtitle == Subtitle
```

<a id="sym-813516"></a>

## USubtitlesSubsystem::FindAndQueueSubtitleFromSoundName

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 179 · function

```
void USubtitlesSubsystem::FindAndQueueSubtitleFromSoundName(const FName & SoundName,const FName & PackageName,const float Duration)
```

AST · строки 179–211

```
181 Если (GEngine == nullptr || !GEngine->bSubtitlesEnabled || GEngine->bSubtitlesForcedOff)
183   Завершает вызов без значения
186 Если (!ensure(AssetRegistry))
188   Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Error, "Couldn't queue subtitles from {SoundName}; the AssetRegistry module wasn't loaded.", SoundName)
189   Завершает вызов без значения
192 Объявляет — const FAssetData AssetData = AssetRegistry->GetAssetByObjectPath(FSoftObjectPath(FTopLevelAssetPath(PackageName, SoundName)));
197 Объявляет — UObject* SoundWaveAsset = AssetData.FastGetAsset(/* bLoad = false */);
198 Объявляет — USoundWave* AsSoundWave = Cast<USoundWave>(SoundWaveAsset);
200 Если (IsValid(AsSoundWave) && AsSoundWave->HasAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()))
203   Объявляет — const UAssetUserData* UserData = AsSoundWave->GetAssetUserDataOfClass(USubtitleAssetUserData::StaticClass());
204   Объявляет — const USubtitleAssetUserData* SubtitleUserData = CastChecked<USubtitleAssetUserData>(UserData);
206   Перебор — for (const FSubtitleAssetData& Subtitle : SubtitleUserData->Subtitles)
208     Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(FQueueSubtitleParameters{ Subtitle, Duration }, ESubtitleTiming::InternallyTimed)
```

<a id="sym-813517"></a>

## USubtitlesSubsystem::MakeDelayedSubtitleActive

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 213 · function

```
void USubtitlesSubsystem::MakeDelayedSubtitleActive(const FSubtitleAssetData & Subtitle,const ESubtitleTiming Timing)
```

AST · строки 213–237

```
215 Объявляет — FActiveSubtitleAssetData* DelayedSubtitle = Algo::FindByPredicate(DelayedSubtitles, [&Subtitle](const FActiveSubtitleAssetData& DelayedSubtitle) {return DelayedSubtitle.Subtitle == Subtitle; });
217 Если (DelayedSubtitle != nullptr)
219   Объявляет — const FSubtitleAssetData& SubtitleAsset = DelayedSubtitle->Subtitle;
220   Объявляет — const float Duration = FMath::Max(SubtitleAsset.Duration, SubtitleMinDuration);
222   Если (Timing == ESubtitleTiming::InternallyTimed)
225     Объявляет — FTimerDelegate Delegate;
226     Вызывает Delegate.BindUFunction(this, FName(TEXT("RemoveActiveSubtitle")), DelayedSubtitle->Subtitle)
227     Вызывает GetWorldRef().GetTimerManager().SetTimer(DelayedSubtitle->DurationTimerHandle, MoveTemp(Delegate), Duration, /*bLoop=*/false)
231   Вызывает AddAndDisplaySubtitle(*DelayedSubtitle)
234   Объявляет — const int32 FirstRemovedIndex = Algo::RemoveIf(DelayedSubtitles, [&Subtitle](const FActiveSubtitleAssetData& DelayedSubtitle) {return DelayedSubtitle.Subtitle == Subtitle; });
235   Вызывает DelayedSubtitles.SetNum(FirstRemovedIndex)
```

<a id="sym-813518"></a>

## USubtitlesSubsystem::MakeDelayedSubtitleActive::__anonaefc43970402

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 215 · function

```
USubtitlesSubsystem::MakeDelayedSubtitleActive::__anonaefc43970402(const FActiveSubtitleAssetData& DelayedSubtitle)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [&Subtitle]
215 Возвращает DelayedSubtitle.Subtitle == Subtitle
```

<a id="sym-813519"></a>

## USubtitlesSubsystem::MakeDelayedSubtitleActive::__anonaefc43970502

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 234 · function

```
USubtitlesSubsystem::MakeDelayedSubtitleActive::__anonaefc43970502(const FActiveSubtitleAssetData& DelayedSubtitle)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [&Subtitle]
234 Возвращает DelayedSubtitle.Subtitle == Subtitle
```

<a id="sym-813520"></a>

## USubtitlesSubsystem::AddAndDisplaySubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 239 · function

```
void USubtitlesSubsystem::AddAndDisplaySubtitle(FActiveSubtitleAssetData & NewActiveSubtitle)
```

AST · строки 239–281

```
241 Объявляет — const FSubtitleAssetData& NewSubtitle = NewActiveSubtitle.Subtitle;
242 Объявляет — const float NewPriority = NewSubtitle.Priority;
243 Объявляет — const ESubtitleType Category = NewSubtitle.SubtitleType;
245 Объявляет — bool ShouldAddSubtitle = true;
247 Перебор — for (const FActiveSubtitleAssetData& PreQueuedSubtitle : ActiveSubtitles)
249   Объявляет — const FSubtitleAssetData& PreQueuedSubtitleData = PreQueuedSubtitle.Subtitle;
250   Если (PreQueuedSubtitleData.SubtitleType == Category && (PreQueuedSubtitleData.Priority > NewPriority))
252     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Display, "Subtitle {Name} won't display: its priority is lower than the currently-playing subtitle in that category.", NewSubtitle.Text.ToString())
253     Записывает в ShouldAddSubtitle значение false
254     Выходит из ближайшего цикла или switch — break;
259 Объявляет — FTimerManager& TimerManager = GetWorldRef().GetTimerManager();
261 Объявляет — const int32 FirstRemovedIndex = Algo::StableRemoveIf(ActiveSubtitles, [NewPriority, Category](const FActiveSubtitleAssetData& RemovalCandidate) {return (RemovalCandidate.Subtitle.Priority < NewPriority) && RemovalCandidate.Subtitle.SubtitleType == Category; } );
264 Цикл — for (int32 Index = FirstRemovedIndex; Index < ActiveSubtitles.Num(); ++Index)
266   Вызывает TimerManager.ClearTimer(ActiveSubtitles[Index].DurationTimerHandle)
269 Вызывает ActiveSubtitles.SetNum(FirstRemovedIndex)
271 Если (ShouldAddSubtitle)
273   Вызывает ActiveSubtitles.Add(MoveTemp(NewActiveSubtitle))
276   Вызывает ActiveSubtitles.StableSort([](const FActiveSubtitleAssetData& Lhs, const FActiveSubtitleAssetData& Rhs) { return (Lhs.Subtitle.Priority > Rhs.Subtitle.Priority) || (Lhs.Subtitle.StartOffset > 0 && (Lhs.Subtitle.Priority == Rhs.Subtitle.Priority)); })
279   Вызывает UpdateWidgetData()
```

<a id="sym-813521"></a>

## USubtitlesSubsystem::AddAndDisplaySubtitle::__anonaefc43970602

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 262 · function

```
USubtitlesSubsystem::AddAndDisplaySubtitle::__anonaefc43970602(const FActiveSubtitleAssetData& RemovalCandidate)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [NewPriority, Category]
262 Возвращает (RemovalCandidate.Subtitle.Priority < NewPriority) && RemovalCandidate.Subtitle.SubtitleType == Category
```

<a id="sym-813522"></a>

## USubtitlesSubsystem::AddAndDisplaySubtitle::__anonaefc43970702

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 277 · function

```
USubtitlesSubsystem::AddAndDisplaySubtitle::__anonaefc43970702(const FActiveSubtitleAssetData& Lhs, const FActiveSubtitleAssetData& Rhs)
```

Лямбда AST · строки 277–277

```
276 Захват лямбды — []
277 Возвращает (Lhs.Subtitle.Priority > Rhs.Subtitle.Priority) || (Lhs.Subtitle.StartOffset > 0 && (Lhs.Subtitle.Priority == Rhs.Subtitle.Priority))
```

<a id="sym-813523"></a>

## USubtitlesSubsystem::IsSubtitleActive

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 283 · function

```
bool USubtitlesSubsystem::IsSubtitleActive(FSubtitleAssetData Data) const
```

AST · строки 283–296

```
287 Если (!ensureMsgf(IsInGameThread(), TEXT("IsSubtitleActive must currently be run on the GameThread - ActiveSubtitles vector is not locked")))
289   Возвращает false
292 Объявляет — const FActiveSubtitleAssetData* FoundActiveSubtitle = ActiveSubtitles.FindByPredicate( [Data](const FActiveSubtitleAssetData& ActiveSubtitle) { return ActiveSubtitle.Subtitle == Data; });
295 Возвращает FoundActiveSubtitle != nullptr
```

<a id="sym-813524"></a>

## USubtitlesSubsystem::IsSubtitleActive::__anonaefc43970802

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 293 · function

```
USubtitlesSubsystem::IsSubtitleActive::__anonaefc43970802(const FActiveSubtitleAssetData& ActiveSubtitle)
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — [Data]
293 Возвращает ActiveSubtitle.Subtitle == Data
```

<a id="sym-813525"></a>

## USubtitlesSubsystem::StopSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 298 · function

```
void USubtitlesSubsystem::StopSubtitle(FSubtitleAssetData Data)
```

AST · строки 298–319

```
302 Если (IsInGameThread())
304   Вызывает RemoveActiveSubtitle(Data)
306 Иначе
308   Вызывает ExecuteOnGameThread( TEXT("USubtitlesSubsystem::StopSubtitle"), [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), Data]() { if (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin()) { ThisPin->RemoveActiveSubtitle(Data); } } )
```

<a id="sym-813526"></a>

## USubtitlesSubsystem::StopSubtitle::__anonaefc43970902

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 311 · function

```
USubtitlesSubsystem::StopSubtitle::__anonaefc43970902()
```

Лямбда AST · строки 311–316

```
310 Захват лямбды — [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), Data]
312 Если (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin())
314   Вызывает ThisPin->RemoveActiveSubtitle(Data)
```

<a id="sym-813527"></a>

## USubtitlesSubsystem::StopAllSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 321 · function

```
void USubtitlesSubsystem::StopAllSubtitles()
```

AST · строки 321–370

```
323 Если (!IsInGameThread())
325   Вызывает ExecuteOnGameThread( TEXT("USubtitlesSubsystem::StopAllSubtitles"), [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this)]() { if (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin()) { ThisPin->StopAllSubtitles(); } } )
335   Завершает вызов без значения
339 Объявляет — FTimerManager& TimerManager = GetWorldRef().GetTimerManager();
340 Перебор — for (FActiveSubtitleAssetData& ActiveSubtitle : ActiveSubtitles)
342   Вызывает TimerManager.ClearTimer(ActiveSubtitle.DurationTimerHandle)
344 Вызывает ActiveSubtitles.Empty()
347 Перебор — for (FActiveSubtitleAssetData& DelayedSubtitle : DelayedSubtitles)
349   Вызывает TimerManager.ClearTimer(DelayedSubtitle.DurationTimerHandle)
351 Вызывает DelayedSubtitles.Empty()
354 Если (IsValid(ViewportWidget))
356   Объявляет — TWeakObjectPtr<USubtitleWidget> SubtitleWidget = GetActiveSubtitleWidget();
357   Если (SubtitleWidget.IsValid())
359     Вызывает SubtitleWidget->StopDisplayingAllSubtitles()
361   Иначе
363     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't remove subtitles because there isn't a valid UMG widget.")
366 Иначе
368   Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't remove subtitles because the Viewport Widget couldn't be initialized.")
```

<a id="sym-813528"></a>

## USubtitlesSubsystem::StopAllSubtitles::__anonaefc43970a02

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 328 · function

```
USubtitlesSubsystem::StopAllSubtitles::__anonaefc43970a02()
```

Лямбда AST · строки 328–333

```
327 Захват лямбды — [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this)]
329 Если (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin())
331   Вызывает ThisPin->StopAllSubtitles()
```

<a id="sym-813529"></a>

## USubtitlesSubsystem::ReplaceWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 372 · function

```
void USubtitlesSubsystem::ReplaceWidget(const TSoftClassPtr<USubtitleWidget> & NewWidgetAsset)
```

AST · строки 372–399

```
374 Если (!IsInGameThread())
376   Вызывает ExecuteOnGameThread( TEXT("USubtitlesSubsystem::ReplaceWidget"), [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), NewWidgetAsset]() { if (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin()) { ThisPin->ReplaceWidget(NewWidgetAsset); } } )
386   Завершает вызов без значения
389 Если (!ActiveSubtitles.IsEmpty() || !DelayedSubtitles.IsEmpty())
391   Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Error, "Can't replace the subtitle widget: there are still subtitles queued or displaying. Use StopAllSubtitles() first.")
392   Завершает вызов без значения
395 Если (!TryCreateUMGWidgetFromAsset(NewWidgetAsset))
397   Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't replace the subtitle widget; was a valid asset provided?")
```

<a id="sym-813530"></a>

## USubtitlesSubsystem::ReplaceWidget::__anonaefc43970b02

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 379 · function

```
USubtitlesSubsystem::ReplaceWidget::__anonaefc43970b02()
```

Лямбда AST · строки 379–384

```
378 Захват лямбды — [WeakThis = TWeakObjectPtr<USubtitlesSubsystem>(this), NewWidgetAsset]
380 Если (TStrongObjectPtr<USubtitlesSubsystem> ThisPin = WeakThis.Pin())
382   Вызывает ThisPin->ReplaceWidget(NewWidgetAsset)
```

<a id="sym-813531"></a>

## USubtitlesSubsystem::RemoveActiveSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 401 · function

```
void USubtitlesSubsystem::RemoveActiveSubtitle(const FSubtitleAssetData & Subtitle)
```

AST · строки 401–458

```
403 Если (!ensureMsgf(IsInGameThread(), TEXT("RemoveActiveSubtitle must be run on the GameThread - ActiveSubtitles vector is not locked")))
405   Завершает вызов без значения
408 Объявляет — bool bSuccessfullyRemoved = false;
410 Объявляет — FTimerManager& TimerManager = GetWorldRef().GetTimerManager();
413 Объявляет — const int32 FirstRemovedIndex = Algo::StableRemoveIf(ActiveSubtitles, [&Subtitle](const FActiveSubtitleAssetData& ActiveSubtitle) {return ActiveSubtitle.Subtitle == Subtitle; } );
416 Цикл — for (int32 Index = FirstRemovedIndex; Index < ActiveSubtitles.Num(); ++Index)
418   Вызывает TimerManager.ClearTimer(ActiveSubtitles[Index].DurationTimerHandle)
419   Записывает в bSuccessfullyRemoved значение true
422 Вызывает ActiveSubtitles.SetNum(FirstRemovedIndex)
425 Если (bSuccessfullyRemoved && IsValid(ViewportWidget))
427   Объявляет — TWeakObjectPtr<USubtitleWidget> SubtitleWidget = GetActiveSubtitleWidget();
428   Если (SubtitleWidget.IsValid())
430     Вызывает SubtitleWidget->StopDisplayingSubtitle(Subtitle)
432     Если (!ActiveSubtitles.IsEmpty())
434       Объявляет — const FSubtitleAssetData& HighestPrioritySubtitle = ActiveSubtitles[0].Subtitle;
435       Вызывает SubtitleWidget->StartDisplayingSubtitle(HighestPrioritySubtitle)
438   Иначе
440     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't remove the next subtitle because there isn't a valid UMG widget.")
443 Иначе
443   Если (!IsValid(ViewportWidget))
445     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't remove subtitles because the Viewport Widget couldn't be initialized.")
449 Объявляет — const int32 FirstRemovedActiveIndex = Algo::RemoveIf(DelayedSubtitles, [&Subtitle](const FActiveSubtitleAssetData& DelayedSubtitle) {return DelayedSubtitle.Subtitle == Subtitle; } );
453 Цикл — for (int32 Index = FirstRemovedActiveIndex; Index < DelayedSubtitles.Num(); ++Index)
455   Вызывает TimerManager.ClearTimer(DelayedSubtitles[Index].DurationTimerHandle)
457 Вызывает DelayedSubtitles.SetNum(FirstRemovedActiveIndex)
```

<a id="sym-813532"></a>

## USubtitlesSubsystem::RemoveActiveSubtitle::__anonaefc43970c02

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 414 · function

```
USubtitlesSubsystem::RemoveActiveSubtitle::__anonaefc43970c02(const FActiveSubtitleAssetData& ActiveSubtitle)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — [&Subtitle]
414 Возвращает ActiveSubtitle.Subtitle == Subtitle
```

<a id="sym-813533"></a>

## USubtitlesSubsystem::RemoveActiveSubtitle::__anonaefc43970d02

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 450 · function

```
USubtitlesSubsystem::RemoveActiveSubtitle::__anonaefc43970d02(const FActiveSubtitleAssetData& DelayedSubtitle)
```

Лямбда AST · строки 450–450

```
450 Захват лямбды — [&Subtitle]
450 Возвращает DelayedSubtitle.Subtitle == Subtitle
```

<a id="sym-813534"></a>

## USubtitlesSubsystem::GetActiveSubtitleWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 460 · function

```
TWeakObjectPtr<USubtitleWidget> USubtitlesSubsystem::GetActiveSubtitleWidget() const
```

AST · строки 460–467

```
462 Если (IsValid(ViewportWidget))
464   Возвращает Cast<USubtitleWidget>(ViewportWidget->GetWidget())
466 Возвращает nullptr
```

<a id="sym-813535"></a>

## USubtitlesSubsystem::TryCreateUMGWidgetFromAsset

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 469 · function

```
bool USubtitlesSubsystem::TryCreateUMGWidgetFromAsset(const TSoftClassPtr<USubtitleWidget> & WidgetToUse)
```

AST · строки 469–484

```
471 Если (IsValid(ViewportWidget))
475   Вызывает WidgetToUse.LoadSynchronous()
476   Если (WidgetToUse.IsValid())
478     Вызывает ViewportWidget->SetWidgetClass(WidgetToUse.Get())
479     Записывает в bInitializedWidget значение false
480     Возвращает true
483 Возвращает false
```

<a id="sym-813536"></a>

## USubtitlesSubsystem::TryCreateUMGWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 486 · function

```
bool USubtitlesSubsystem::TryCreateUMGWidget()
```

AST · строки 486–523

```
489 Объявляет — const USubtitlesSettings* Settings = GetDefault<USubtitlesSettings>();
490 Вызывает check(Settings != nullptr)
491 Объявляет — const TSoftClassPtr<USubtitleWidget>& WidgetToUse = Settings->GetWidgetSoftClassPtr();
493 Если (!IsValid(ViewportWidget))
495   Записывает в ViewportWidget значение NewObject<UViewportWidgetOverlay>(this)
496   Если (!IsValid(ViewportWidget))
498     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Error, "Couldn't initialize the Subtitles Viewport Widget. Subtitles won't be displayed.")
499     Возвращает false
502   Вызывает ViewportWidget->SetDisplayTypes(EViewportWidgetOverlay_DisplayType::Viewport, EViewportWidgetOverlay_DisplayType::Viewport, EViewportWidgetOverlay_DisplayType::Viewport)
505 Если (!TryCreateUMGWidgetFromAsset(WidgetToUse))
508   Объявляет — const TSoftClassPtr<USubtitleWidget>& WidgetToUseDefault = Settings->GetWidgetDefaultSoftClassPtr();
509   Если (WidgetToUseDefault.IsValid())
511     Вызывает ViewportWidget->SetWidgetClass(WidgetToUseDefault.Get())
513     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "A valid Subtitle Widget wasn't provided. The plugin's default widget will be used as a fallback.")
515   Иначе
517     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Error, "The default Subtitle Widget asset isn't valid. Subtitles won't be displayed.")
521 Записывает в bInitializedWidget значение false
522 Возвращает IsValid(ViewportWidget)
```

<a id="sym-813537"></a>

## USubtitlesSubsystem::UpdateWidgetData

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Private/SubtitlesSubsystem.cpp, строка 525 · function

```
void USubtitlesSubsystem::UpdateWidgetData()
```

AST · строки 525–552

```
528 Если (IsValid(ViewportWidget) || (bInitializedWidget && TryCreateUMGWidget() && IsValid(ViewportWidget)))
530   Если (!bInitializedWidget)
532     Вызывает ViewportWidget->Display(GetWorld())
533     Записывает в bInitializedWidget значение true
536   Объявляет — TWeakObjectPtr<USubtitleWidget> SubtitleWidget = GetActiveSubtitleWidget();
537   Если (SubtitleWidget.IsValid())
539     Вызывает check(SubtitleWidget->GetFlags() & RF_Transient)
540     Объявляет — const FSubtitleAssetData& NewHighestPrioritySubtitle = ActiveSubtitles[0].Subtitle;
541     Вызывает SubtitleWidget->StartDisplayingSubtitle(NewHighestPrioritySubtitle)
543   Иначе
545     Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't display subtitles, because there isn't a valid UMG Widget to display it to (check the Subtitle Widget and defaults in your project settings).")
548 Иначе
550   Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't display subtitles because there isn't a valid Viewport Widget to display it to.")
```

<a id="sym-813538"></a>

## FMovieSceneSubtitleComponentTypes::Get

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleComponentTypes.h, строка 18 · prototype

```
FMovieSceneSubtitleComponentTypes * FMovieSceneSubtitleComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0814.md#sym-813454)

<a id="sym-813539"></a>

## FMovieSceneSubtitleComponentTypes::Destroy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleComponentTypes.h, строка 19 · prototype

```
void FMovieSceneSubtitleComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0814.md#sym-813455)

<a id="sym-813540"></a>

## FMovieSceneSubtitleComponentTypes::FMovieSceneSubtitleComponentTypes

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleComponentTypes.h, строка 22 · prototype

```
FMovieSceneSubtitleComponentTypes::FMovieSceneSubtitleComponentTypes()
```

[Разбор связанной реализации](symbols-0814.md#sym-813456)

<a id="sym-813541"></a>

## UMovieSceneSubtitleSection::GetSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleSection.h, строка 25 · function

```
TObjectPtr<const USubtitleAssetUserData> UMovieSceneSubtitleSection::GetSubtitle() const
```

AST · строки 25–28

```
27 Возвращает Subtitle
```

<a id="sym-813542"></a>

## UMovieSceneSubtitleSection::SetSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleSection.h, строка 30 · function

```
void UMovieSceneSubtitleSection::SetSubtitle(const USubtitleAssetUserData & InSubtitle)
```

AST · строки 30–33

```
32 Записывает в Subtitle значение &InSubtitle
```

<a id="sym-813543"></a>

## UMovieSceneSubtitleSection::GetAutoSizeRange

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleSection.h, строка 36 · prototype

```
TOptional<TRange<FFrameNumber>> UMovieSceneSubtitleSection::GetAutoSizeRange() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813458)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-813544"></a>

## UMovieSceneSubtitleSection::PopulateEvaluationFieldImpl

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleSection.h, строка 39 · prototype

```
bool UMovieSceneSubtitleSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-0814.md#sym-813459)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-813545"></a>

## UMovieSceneSubtitleSection::ImportEntityImpl

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitleSection.h, строка 40 · prototype

```
void UMovieSceneSubtitleSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0814.md#sym-813460)

<a id="sym-813546"></a>

## FEvaluateSubtitles::FEvaluateSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesSystem.h, строка 24 · function

```
FEvaluateSubtitles::FEvaluateSubtitles(const UE::MovieScene::FInstanceRegistry & InInstanceRegistry)
```

AST · строки 24–27

```
25 Инициализирует — : InstanceRegistry(InInstanceRegistry)
26 Пустое тело функции.
```

<a id="sym-813547"></a>

## FEvaluateSubtitles::ForEachAllocation

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesSystem.h, строка 29 · function

```
void FEvaluateSubtitles::ForEachAllocation(const UE::MovieScene::FEntityAllocation * Allocation,UE::MovieScene::TRead<UE::MovieScene::FInstanceHandle> SequenceInstanceHandles,UE::MovieScene::TWrite<FSubtitleDataComponent> SubtitleData) const
```

AST · строки 29–49

```
34 Объявляет — const UE::MovieScene::FBuiltInComponentTypes* BuiltInComponents = UE::MovieScene::FBuiltInComponentTypes::Get();
36 Объявляет — const int32 Num = Allocation->Num();
37 Цикл — for (int32 Index = 0; Index < Num; ++Index)
39   Объявляет — const UE::MovieScene::FInstanceHandle& SequenceInstanceHandle = SequenceInstanceHandles[Index];
40   Объявляет — const UE::MovieScene::FSequenceInstance& SequenceInstance = InstanceRegistry.GetInstance(SequenceInstanceHandle);
43   Вызывает Evaluate(SequenceInstance, SubtitleData[Index], SubtitleData[Index].LastSequenceInstanceStatus)
47   Записывает в SubtitleData[Index].LastSequenceInstanceStatus значение SequenceInstance.GetContext().GetStatus()
```

<a id="sym-813548"></a>

## FEvaluateSubtitles::Evaluate

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesSystem.h, строка 51 · function

```
void FEvaluateSubtitles::Evaluate(const UE::MovieScene::FSequenceInstance & SequenceInstance,const FSubtitleDataComponent & SubtitleData,EMovieScenePlayerStatus::Type LastStatus) const
```

AST · строки 51–132

```
53 Объявляет — const FMovieSceneContext& Context = SequenceInstance.GetContext();
55 Объявляет — const UMovieSceneSubtitleSection* SubtitleSection = SubtitleData.SubtitleSection;
56 Если (!ensureMsgf(SubtitleSection, TEXT("No valid subtitle section found in subtitles data!")))
58   Завершает вызов без значения
61 Объявляет — const USubtitleAssetUserData* SubtitleAsset = SubtitleData.SubtitleSection->GetSubtitle();
62 Если (!ensureMsgf(SubtitleAsset, TEXT("No valid subtitle found in subtitle section!")))
64   Завершает вызов без значения
67 Объявляет — const EMovieScenePlayerStatus::Type Status = Context.GetStatus();
68 Ветка препроцессора — #if !NO_LOGGING
69   Если (const UEnum* Enum = StaticEnum<EMovieScenePlayerStatus::Type>())
81 Объявляет — const bool bHasStarted{ (Status == EMovieScenePlayerStatus::Type::Playing || Status == EMovieScenePlayerStatus::Type::Scrubbing) && (LastStatus == EMovieScenePlayerStatus::Type::Stopped || LastStatus == EMovieScenePlayerStatus::Type::Paused || LastStatus == EMovieScenePlayerStatus::Type::Stepping) };
83 Если (bHasStarted || Context.HasJumped())
85   Вызывает FSubtitlesAndClosedCaptionsDelegates::StopAllSubtitles.ExecuteIfBound()
88 Если (FSubtitlesAndClosedCaptionsDelegates::IsSubtitleActive.IsBound())
90   Объявляет — const FFrameNumber LastSubtitleFrame = SubtitleSection->GetRange().GetUpperBoundValue();
91   Объявляет — const FFrameNumber FirstSubtitleFrame = SubtitleSection->GetRange().GetLowerBoundValue();
92   Объявляет — const FFrameNumber LastEvaluatedFrame = Context.GetFrameNumberRange().GetUpperBoundValue();
95   Если (LastEvaluatedFrame >= FirstSubtitleFrame && LastEvaluatedFrame < LastSubtitleFrame)
97     Объявляет — const FFrameRate FrameRate = Context.GetFrameRate();
98     Перебор — for (const FSubtitleAssetData& Entry : SubtitleAsset->Subtitles)
102       Объявляет — const FFrameTime StartOffset = Entry.StartOffset * FrameRate;
103       Объявляет — const FFrameNumber FirstOffsetSubtitleFrame = FirstSubtitleFrame + StartOffset.FrameNumber;
105       Объявляет — const FFrameTime LastFrameTime = Entry.Duration * FrameRate;
106       Объявляет — const FFrameNumber LastOffsetSubtitleFrame = FirstOffsetSubtitleFrame + LastFrameTime.FrameNumber;
108       Если (LastEvaluatedFrame >= FirstOffsetSubtitleFrame && LastEvaluatedFrame < LastOffsetSubtitleFrame)
112         Объявляет — FQueueSubtitleParameters Params{ Entry };
113         Записывает в Params.Duration значение 0.1f
114         Записывает в Params.StartOffset значение 0.f
116         Вызывает FSubtitlesAndClosedCaptionsDelegates::QueueSubtitle.ExecuteIfBound(Params, ESubtitleTiming::InternallyTimed)
120   Иначе
120     Если (LastSubtitleFrame <= LastEvaluatedFrame)
122       Перебор — for (const FSubtitleAssetData& Entry : SubtitleAsset->Subtitles)
124         Если (FSubtitlesAndClosedCaptionsDelegates::IsSubtitleActive.Execute(Entry))
127           Вызывает FSubtitlesAndClosedCaptionsDelegates::StopSubtitle.ExecuteIfBound(Entry)
```

<a id="sym-813549"></a>

## UMovieSceneSubtitlesSystem::UMovieSceneSubtitlesSystem

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesSystem.h, строка 145 · prototype

```
UMovieSceneSubtitlesSystem::UMovieSceneSubtitlesSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0814.md#sym-813461)

<a id="sym-813550"></a>

## UMovieSceneSubtitlesSystem::~UMovieSceneSubtitlesSystem

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesSystem.h, строка 146 · prototype

```
UMovieSceneSubtitlesSystem::~UMovieSceneSubtitlesSystem()
```

[Разбор связанной реализации](symbols-0814.md#sym-813462)

<a id="sym-813551"></a>

## UMovieSceneSubtitlesSystem::OnSchedulePersistentTasks

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesSystem.h, строка 149 · prototype

```
void UMovieSceneSubtitlesSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0814.md#sym-813463)

Комментарий исходника

```
~ UMovieSceneEntitySystem members
```

<a id="sym-813552"></a>

## UMovieSceneSubtitlesSystem::OnRun

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesSystem.h, строка 150 · prototype

```
void UMovieSceneSubtitlesSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0814.md#sym-813464)

<a id="sym-813553"></a>

## UMovieSceneSubtitlesTrack::AddNewSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 20 · prototype

```
UMovieSceneSection * UMovieSceneSubtitlesTrack::AddNewSubtitle(const USubtitleAssetUserData & Subtitle,FFrameNumber InStartTime)
```

[Разбор связанной реализации](symbols-0814.md#sym-813466)

<a id="sym-813554"></a>

## UMovieSceneSubtitlesTrack::AddNewSubtitleOnRow

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 21 · prototype

```
UMovieSceneSection * UMovieSceneSubtitlesTrack::AddNewSubtitleOnRow(const USubtitleAssetUserData & Subtitle,FFrameNumber InStartTime,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-0814.md#sym-813467)

<a id="sym-813555"></a>

## UMovieSceneSubtitlesTrack::SupportsType

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 26 · prototype

```
bool UMovieSceneSubtitlesTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813468)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-813556"></a>

## UMovieSceneSubtitlesTrack::RemoveAllAnimationData

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 27 · prototype

```
void UMovieSceneSubtitlesTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0814.md#sym-813469)

<a id="sym-813557"></a>

## UMovieSceneSubtitlesTrack::HasSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 28 · prototype

```
bool UMovieSceneSubtitlesTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813470)

<a id="sym-813558"></a>

## UMovieSceneSubtitlesTrack::AddSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 29 · prototype

```
void UMovieSceneSubtitlesTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0814.md#sym-813471)

<a id="sym-813559"></a>

## UMovieSceneSubtitlesTrack::RemoveSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 30 · prototype

```
void UMovieSceneSubtitlesTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0814.md#sym-813472)

<a id="sym-813560"></a>

## UMovieSceneSubtitlesTrack::RemoveSectionAt

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 31 · prototype

```
void UMovieSceneSubtitlesTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0814.md#sym-813473)

<a id="sym-813561"></a>

## UMovieSceneSubtitlesTrack::IsEmpty

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 32 · prototype

```
bool UMovieSceneSubtitlesTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813474)

<a id="sym-813562"></a>

## UMovieSceneSubtitlesTrack::GetAllSections

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 33 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneSubtitlesTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813475)

<a id="sym-813563"></a>

## UMovieSceneSubtitlesTrack::SupportsMultipleRows

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 34 · prototype

```
bool UMovieSceneSubtitlesTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813476)

<a id="sym-813564"></a>

## UMovieSceneSubtitlesTrack::CreateNewSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/MovieSceneSubtitlesTrack.h, строка 35 · prototype

```
UMovieSceneSection * UMovieSceneSubtitlesTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0814.md#sym-813477)

<a id="sym-813565"></a>

## USubtitleWidget::NativeConstruct

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitleWidget.h, строка 23 · prototype

```
UE_API void USubtitleWidget::NativeConstruct()
```

[Разбор связанной реализации](symbols-0814.md#sym-813478)

<a id="sym-813566"></a>

## USubtitleWidget::StartDisplayingSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitleWidget.h, строка 45 · prototype

```
void USubtitleWidget::StartDisplayingSubtitle(const FSubtitleAssetData & Subtitle)
```

[Разбор связанной реализации](symbols-0814.md#sym-813479)

<a id="sym-813567"></a>

## USubtitleWidget::StopDisplayingSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitleWidget.h, строка 46 · prototype

```
void USubtitleWidget::StopDisplayingSubtitle(const FSubtitleAssetData & Subtitle)
```

[Разбор связанной реализации](symbols-0814.md#sym-813480)

<a id="sym-813568"></a>

## USubtitleWidget::StopDisplayingAllSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitleWidget.h, строка 47 · prototype

```
void USubtitleWidget::StopDisplayingAllSubtitles()
```

[Разбор связанной реализации](symbols-0814.md#sym-813481)

<a id="sym-813569"></a>

## USubtitleWidget::USubtitleWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitleWidget.h, строка 49 · prototype

```
UE_API USubtitleWidget::USubtitleWidget(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0814.md#sym-813482)

<a id="sym-813570"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAndClosedCaptionsModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubtitlesAndClosedCaptions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-813571"></a>

## FSubtitlesAndClosedCaptionsModule::StartupModule

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAndClosedCaptionsModule.h, строка 16 · prototype

```
void FSubtitlesAndClosedCaptionsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0814.md#sym-813484)

<a id="sym-813572"></a>

## FSubtitlesAndClosedCaptionsModule::ShutdownModule

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAndClosedCaptionsModule.h, строка 17 · prototype

```
void FSubtitlesAndClosedCaptionsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0814.md#sym-813485)

<a id="sym-813573"></a>

## FSubtitlesAndClosedCaptionsModule::GetAssetUserDataClass

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAndClosedCaptionsModule.h, строка 18 · prototype

```
TSubclassOf<UAssetUserData> FSubtitlesAndClosedCaptionsModule::GetAssetUserDataClass() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813486)

<a id="sym-813574"></a>

## USubtitlesAudioSubsystem::USubtitlesAudioSubsystem

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 25 · prototype

```
USubtitlesAudioSubsystem::USubtitlesAudioSubsystem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-813575"></a>

## USubtitlesAudioSubsystem::Initialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 28 · prototype

```
void USubtitlesAudioSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0814.md#sym-813488)

Комментарий исходника

```
~ Begin USubsystem Interface
```

<a id="sym-813576"></a>

## USubtitlesAudioSubsystem::Deinitialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 29 · prototype

```
void USubtitlesAudioSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0814.md#sym-813489)

<a id="sym-813577"></a>

## USubtitlesAudioSubsystem::NotifyActiveSoundCreated

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 33 · prototype

```
void USubtitlesAudioSubsystem::NotifyActiveSoundCreated(FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0814.md#sym-813490)

Комментарий исходника

```
~ Begin IActiveSoundUpdateInterface
```

<a id="sym-813578"></a>

## USubtitlesAudioSubsystem::NotifyActiveSoundDeleting

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 34 · prototype

```
void USubtitlesAudioSubsystem::NotifyActiveSoundDeleting(const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0814.md#sym-813491)

<a id="sym-813579"></a>

## USubtitlesAudioSubsystem::OnDialogueSoundWaveProxyParsed

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 39 · prototype

```
void USubtitlesAudioSubsystem::OnDialogueSoundWaveProxyParsed(const FActiveSound & ActiveSound,const UDialogueSoundWaveProxy * Proxy)
```

[Разбор связанной реализации](symbols-0814.md#sym-813492)

Комментарий исходника

```
Called on the audio thread when a SoundNodeDialoguePlayer first resolves its proxy for a given active sound.
```

<a id="sym-813580"></a>

## USubtitlesAudioSubsystem::QueueSubtitleFromParsedSoundWaveProxy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 42 · prototype

```
void USubtitlesAudioSubsystem::QueueSubtitleFromParsedSoundWaveProxy(const FText Text,const float Priority,const float Duration,const float StartOffset,const uint32 PlayOrder)
```

[Разбор связанной реализации](symbols-0814.md#sym-813494)

Комментарий исходника

```
Game-thread side of the same function
```

<a id="sym-813581"></a>

## USubtitlesAudioSubsystem::QueueSubtitleFromDialogueWaveProxy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 44 · prototype

```
void USubtitlesAudioSubsystem::QueueSubtitleFromDialogueWaveProxy(const UDialogueSoundWaveProxy * DialogueWaveProxy,const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0814.md#sym-813495)

<a id="sym-813582"></a>

## USubtitlesAudioSubsystem::StopSubtitleFromDialogueWaveProxy

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesAudioSubsystem.h, строка 45 · prototype

```
void USubtitlesAudioSubsystem::StopSubtitleFromDialogueWaveProxy(const UDialogueSoundWaveProxy * DialogueWaveProxy,const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0814.md#sym-813496)

<a id="sym-813583"></a>

## USubtitlesBlueprintFunctionLibrary::QueueSubtitlesFromAsset

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 25 · prototype

```
UE_API void USubtitlesBlueprintFunctionLibrary::QueueSubtitlesFromAsset(TSoftObjectPtr<USubtitleAssetUserData> SubtitleAsset)
```

[Разбор связанной реализации](symbols-0814.md#sym-813497)

Комментарий исходника

```
Queues all of the subtitles in a Subtitle asset, accounting for any delayed start offsets set for each. Subtitles queued through this function are internally-timed.
```

<a id="sym-813584"></a>

## USubtitlesBlueprintFunctionLibrary::StopSubtitlesInAsset

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 29 · prototype

```
UE_API void USubtitlesBlueprintFunctionLibrary::StopSubtitlesInAsset(TSoftObjectPtr<USubtitleAssetUserData> SubtitleAsset)
```

[Разбор связанной реализации](symbols-0814.md#sym-813498)

Комментарий исходника

```
Stops all subtitles in a subtitle asset, regardless of whether they're already queued or if they have a delayed start.
```

<a id="sym-813585"></a>

## USubtitlesBlueprintFunctionLibrary::QueueSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 34 · prototype

```
UE_API void USubtitlesBlueprintFunctionLibrary::QueueSubtitle(const FSubtitleAssetData & Subtitle,const ESubtitleTiming Timing=ESubtitleTiming::InternallyTimed)
```

[Разбор связанной реализации](symbols-0814.md#sym-813499)

Комментарий исходника

```
Queues an individual subtitle from a struct, or a single entry in a Subtitle asset's array.
```

<a id="sym-813586"></a>

## USubtitlesBlueprintFunctionLibrary::QueueSingleSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 39 · prototype

```
UE_API void USubtitlesBlueprintFunctionLibrary::QueueSingleSubtitle(const FText Text,const float Duration,const float StartOffset,const float Priority,const ESubtitleType SubtitleType,const ESubtitleTiming Timing=ESubtitleTiming::InternallyTimed)
```

[Разбор связанной реализации](symbols-0814.md#sym-813500)

Комментарий исходника

```
Queues an individual subtitle.
Parameters form an FSubtitleAssetData (see SubtitlesAndClosedCaptionsDelegates.h), but the Duration Type is removed as it is irrelevant for queueing this way.
```

<a id="sym-813587"></a>

## USubtitlesBlueprintFunctionLibrary::IsSubtitleActive

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 44 · prototype

```
UE_API bool USubtitlesBlueprintFunctionLibrary::IsSubtitleActive(const FSubtitleAssetData & Subtitle)
```

[Разбор связанной реализации](symbols-0814.md#sym-813501)

<a id="sym-813588"></a>

## USubtitlesBlueprintFunctionLibrary::StopSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 47 · prototype

```
UE_API void USubtitlesBlueprintFunctionLibrary::StopSubtitle(const FSubtitleAssetData & Subtitle)
```

[Разбор связанной реализации](symbols-0814.md#sym-813502)

<a id="sym-813589"></a>

## USubtitlesBlueprintFunctionLibrary::StopAllSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 50 · prototype

```
UE_API void USubtitlesBlueprintFunctionLibrary::StopAllSubtitles()
```

[Разбор связанной реализации](symbols-0814.md#sym-813503)

<a id="sym-813590"></a>

## USubtitlesBlueprintFunctionLibrary::ReplaceSubtitleWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesBlueprintFunctionLibrary.h, строка 53 · prototype

```
UE_API void USubtitlesBlueprintFunctionLibrary::ReplaceSubtitleWidget(const TSoftClassPtr<USubtitleWidget> & NewWidgetAsset)
```

[Разбор связанной реализации](symbols-0814.md#sym-813504)

<a id="sym-813591"></a>

## USubtitlesSettings::USubtitlesSettings

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSettings.h, строка 17 · prototype

```
USubtitlesSettings::USubtitlesSettings()
```

[Разбор связанной реализации](symbols-0814.md#sym-813505)

<a id="sym-813592"></a>

## USubtitlesSettings::GetWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSettings.h, строка 21 · function

```
const TSubclassOf<USubtitleWidget> & USubtitlesSettings::GetWidget() const
```

Границы Ctags · строки 21–21

```
21 Возвращает WidgetToUseAsSubclass
```

<a id="sym-813593"></a>

## USubtitlesSettings::GetWidgetDefault

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSettings.h, строка 22 · function

```
const TSubclassOf<USubtitleWidget> & USubtitlesSettings::GetWidgetDefault() const
```

Границы Ctags · строки 22–22

```
22 Возвращает DefaultWidgetToUseAsSubclass
```

<a id="sym-813594"></a>

## USubtitlesSettings::GetWidgetSoftClassPtr

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSettings.h, строка 28 · function

```
const TSoftClassPtr<USubtitleWidget> & USubtitlesSettings::GetWidgetSoftClassPtr() const
```

Границы Ctags · строки 28–28

```
28 Возвращает SubtitleWidgetToUse
```

<a id="sym-813595"></a>

## USubtitlesSettings::GetWidgetDefaultSoftClassPtr

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSettings.h, строка 29 · function

```
const TSoftClassPtr<USubtitleWidget> & USubtitlesSettings::GetWidgetDefaultSoftClassPtr() const
```

Границы Ctags · строки 29–29

```
29 Возвращает SubtitleWidgetToUseDefault
```

<a id="sym-813596"></a>

## USubtitlesSubsystem::USubtitlesSubsystem

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 45 · prototype

```
USubtitlesSubsystem::USubtitlesSubsystem()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-813597"></a>

## USubtitlesSubsystem::QueueSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 53 · prototype

```
UE_API void USubtitlesSubsystem::QueueSubtitle(FQueueSubtitleParameters Params,const ESubtitleTiming Timing=ESubtitleTiming::InternallyTimed)
```

[Разбор связанной реализации](symbols-0814.md#sym-813510)

Комментарий исходника

```
Adds a subtitle to the queue: Params contains the subtitle asset and an optional duration. The highest-priority subtitle in the queue will be displayed.
If Timing is ExternallyTimed, the queued subtitle will remain in the queue until manually removed.
If the subtitle asset has a non-zero StartOffset, it will sit in a delayed-start queue instead of being queued for display.
```

<a id="sym-813598"></a>

## USubtitlesSubsystem::QueueSubtitleFromSoundWaveName

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 56 · prototype

```
UE_API void USubtitlesSubsystem::QueueSubtitleFromSoundWaveName(const FName & SoundName,const FName & PackageName,const float Duration)
```

[Разбор связанной реализации](symbols-0814.md#sym-813512)

Комментарий исходника

```
Metasounds may reference a soundwave, but can only really provide the sound's name from the audio thread.
```

<a id="sym-813599"></a>

## USubtitlesSubsystem::IsSubtitleActive

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 59 · prototype

```
UE_API bool USubtitlesSubsystem::IsSubtitleActive(FSubtitleAssetData Data) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813523)

Комментарий исходника

```
Returns true if the given subtitle asset is being displayed.
```

<a id="sym-813600"></a>

## USubtitlesSubsystem::StopSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 62 · prototype

```
UE_API void USubtitlesSubsystem::StopSubtitle(FSubtitleAssetData Data)
```

[Разбор связанной реализации](symbols-0814.md#sym-813525)

Комментарий исходника

```
Stops the given subtitle asset being displayed.  This includes subtitles not yet being displayed due to their StartOffset
```

<a id="sym-813601"></a>

## USubtitlesSubsystem::StopAllSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 65 · prototype

```
UE_API void USubtitlesSubsystem::StopAllSubtitles()
```

[Разбор связанной реализации](symbols-0814.md#sym-813527)

Комментарий исходника

```
Stops all queued subtitles from being displayed.  This includes subtitles not yet being displayed due to their StartOffset.
```

<a id="sym-813602"></a>

## USubtitlesSubsystem::ReplaceWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 68 · prototype

```
UE_API void USubtitlesSubsystem::ReplaceWidget(const TSoftClassPtr<USubtitleWidget> & NewWidgetAsset)
```

[Разбор связанной реализации](symbols-0814.md#sym-813529)

Комментарий исходника

```
Replaces the Subtitle Widget with a new asset subclassed from the base USubtitleWidget. Used by the Replace Subtitle Widget BP function.
```

<a id="sym-813603"></a>

## USubtitlesSubsystem::Initialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 72 · prototype

```
UE_API void USubtitlesSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0814.md#sym-813506)

<a id="sym-813604"></a>

## USubtitlesSubsystem::Deinitialize

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 73 · prototype

```
UE_API void USubtitlesSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0814.md#sym-813507)

<a id="sym-813605"></a>

## USubtitlesSubsystem::BindDelegates

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 74 · prototype

```
UE_API void USubtitlesSubsystem::BindDelegates()
```

[Разбор связанной реализации](symbols-0814.md#sym-813508)

<a id="sym-813606"></a>

## USubtitlesSubsystem::UnbindDelegates

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 75 · prototype

```
UE_API void USubtitlesSubsystem::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0814.md#sym-813509)

<a id="sym-813607"></a>

## USubtitlesSubsystem::AddActiveSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 89 · prototype

```
UE_API void USubtitlesSubsystem::AddActiveSubtitle(const FSubtitleAssetData & Subtitle,float Duration,const float StartOffset,const ESubtitleTiming Timing)
```

[Разбор связанной реализации](symbols-0814.md#sym-813514)

<a id="sym-813608"></a>

## USubtitlesSubsystem::FindAndQueueSubtitleFromSoundName

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 91 · prototype

```
UE_API void USubtitlesSubsystem::FindAndQueueSubtitleFromSoundName(const FName & SoundName,const FName & PackageName,const float Duration)
```

[Разбор связанной реализации](symbols-0814.md#sym-813516)

<a id="sym-813609"></a>

## USubtitlesSubsystem::MakeDelayedSubtitleActive

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 95 · prototype

```
UE_API void USubtitlesSubsystem::MakeDelayedSubtitleActive(const FSubtitleAssetData & Subtitle,const ESubtitleTiming Timing)
```

[Разбор связанной реализации](symbols-0814.md#sym-813517)

Комментарий исходника

```
These need to be UFUNCTIONs for the Timer Delegate bindings.
```

<a id="sym-813610"></a>

## USubtitlesSubsystem::RemoveActiveSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 98 · prototype

```
UE_API void USubtitlesSubsystem::RemoveActiveSubtitle(const FSubtitleAssetData & Subtitle)
```

[Разбор связанной реализации](symbols-0814.md#sym-813531)

<a id="sym-813611"></a>

## USubtitlesSubsystem::AddAndDisplaySubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 101 · prototype

```
UE_API void USubtitlesSubsystem::AddAndDisplaySubtitle(FActiveSubtitleAssetData & NewActiveSubtitle)
```

[Разбор связанной реализации](symbols-0814.md#sym-813520)

<a id="sym-813612"></a>

## USubtitlesSubsystem::GetActiveSubtitleWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 104 · prototype

```
UE_API TWeakObjectPtr<USubtitleWidget> USubtitlesSubsystem::GetActiveSubtitleWidget() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813534)

<a id="sym-813613"></a>

## USubtitlesSubsystem::GetActiveSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 108 · function

```
const TArray<FActiveSubtitleAssetData> & USubtitlesSubsystem::GetActiveSubtitles() const
```

Границы Ctags · строки 108–111

```
110 Возвращает ActiveSubtitles
```

<a id="sym-813614"></a>

## USubtitlesSubsystem::TryCreateUMGWidgetFromAsset

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 119 · prototype

```
UE_API bool USubtitlesSubsystem::TryCreateUMGWidgetFromAsset(const TSoftClassPtr<USubtitleWidget> & WidgetToUse)
```

[Разбор связанной реализации](symbols-0814.md#sym-813535)

<a id="sym-813615"></a>

## USubtitlesSubsystem::TryCreateUMGWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 120 · prototype

```
UE_API bool USubtitlesSubsystem::TryCreateUMGWidget()
```

[Разбор связанной реализации](symbols-0814.md#sym-813536)

<a id="sym-813616"></a>

## USubtitlesSubsystem::UpdateWidgetData

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/Public/SubtitlesSubsystem.h, строка 121 · prototype

```
UE_API void USubtitlesSubsystem::UpdateWidgetData()
```

[Разбор связанной реализации](symbols-0814.md#sym-813537)

<a id="sym-813617"></a>

## USubtitleAssetActionUtility::USubtitleAssetActionUtility

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleAssetActionUtility.cpp, строка 11 · function

```
USubtitleAssetActionUtility::USubtitleAssetActionUtility()
```

AST · строки 11–14

```
13 Вызывает SupportedClasses.Add(UBasicOverlays::StaticClass())
```

<a id="sym-813618"></a>

## USubtitleAssetActionUtility::ConvertBasicOverlaysToSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleAssetActionUtility.cpp, строка 18 · function

```
void USubtitleAssetActionUtility::ConvertBasicOverlaysToSubtitles()
```

AST · строки 18–56

```
20 Объявляет — TArray<UObject*> SelectedAssets = UEditorUtilityLibrary::GetSelectedAssets();
22 Перебор — for (UObject* Asset : SelectedAssets)
24   Объявляет — UBasicOverlays* OverlayAsset = Cast<UBasicOverlays>(Asset);
25   Если (IsValid(OverlayAsset))
27     Объявляет — const FString NameSuffix = TEXT("Subtitle");
28     Объявляет — const FString AssetPath = FPaths::ProjectContentDir();
29     Объявляет — FString AssetName = OverlayAsset->GetName() + NameSuffix;
30     Объявляет — FString PackagePath = OverlayAsset->GetPackage()->GetPathName() + NameSuffix;
32     Объявляет — UPackage* Package = CreatePackage(*PackagePath);
33     Объявляет — USubtitleAssetUserData* NewSubtitleAsset = NewObject<USubtitleAssetUserData>( Package, *AssetName, EObjectFlags::RF_Public | EObjectFlags::RF_Standalone );
38     Перебор — for (const FOverlayItem& Overlay : OverlayAsset->GetAllOverlays())
40       Объявляет — FSubtitleAssetData Subtitle;
41       Записывает в Subtitle.Text значение FText::FromString(Overlay.Text)
44       Записывает в Subtitle.StartOffset значение Overlay.StartTime.GetTotalSeconds()
45       Записывает в Subtitle.Duration значение Overlay.EndTime.GetTotalSeconds() - Overlay.StartTime.GetTotalSeconds()
46       Записывает в Subtitle.SubtitleDurationType значение ESubtitleDurationType::UseDurationProperty
49       Вызывает NewSubtitleAsset->Subtitles.Add(Subtitle)
52     Вызывает FAssetRegistryModule::AssetCreated(NewSubtitleAsset)
53     Вызывает NewSubtitleAsset->MarkPackageDirty()
```

<a id="sym-813619"></a>

## USubtitleAssetDefinitions::GetAssetDisplayName

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleAssetDefinitions.h, строка 18 · function

```
FText USubtitleAssetDefinitions::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Subtitle", "Subtitle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Subtitle", "Subtitle")
```

<a id="sym-813620"></a>

## USubtitleAssetDefinitions::GetAssetColor

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleAssetDefinitions.h, строка 19 · function

```
FLinearColor USubtitleAssetDefinitions::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(97, 85, 212))
```

<a id="sym-813621"></a>

## USubtitleAssetDefinitions::GetAssetClass

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleAssetDefinitions.h, строка 20 · function

```
TSoftClassPtr<UObject> USubtitleAssetDefinitions::GetAssetClass() const
```

Возвращает результат USubtitleAssetUserData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает USubtitleAssetUserData::StaticClass()
```

<a id="sym-813622"></a>

## USubtitleAssetDefinitions::GetAssetCategories

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleAssetDefinitions.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> USubtitleAssetDefinitions::GetAssetCategories() const
```

AST · строки 21–28

```
23 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "AssetDefinition_SubtitleSubMenu", "Subtitles"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-813623"></a>

## USubtitleFactory::USubtitleFactory

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleFactory.cpp, строка 8 · function

```
USubtitleFactory::USubtitleFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–15

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bCreateNew значение true
12 Записывает в bEditorImport значение false
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение USubtitleAssetUserData::StaticClass()
```

<a id="sym-813624"></a>

## USubtitleFactory::FactoryCreateNew

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleFactory.cpp, строка 17 · function

```
UObject * USubtitleFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

AST · строки 17–20

```
19 Возвращает NewObject<USubtitleAssetUserData>(InParent, InClass, InName, InFlags)
```

<a id="sym-813625"></a>

## USubtitleFactory::FactoryCreateNew

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleFactory.h, строка 16 · prototype

```
UObject * USubtitleFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

[Разбор связанной реализации](symbols-0814.md#sym-813624)

Комментарий исходника

```
UFactory Begin
```

<a id="sym-813626"></a>

## USubtitleMigrationUtility::USubtitleMigrationUtility

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleMigrationUtility.cpp, строка 14 · function

```
USubtitleMigrationUtility::USubtitleMigrationUtility()
```

AST · строки 14–17

```
16 Вызывает SupportedClasses.Add(USoundBase::StaticClass())
```

<a id="sym-813627"></a>

## USubtitleMigrationUtility::AddBlankSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleMigrationUtility.cpp, строка 19 · function

```
void USubtitleMigrationUtility::AddBlankSubtitle()
```

AST · строки 19–58

```
21 Ветка препроцессора — #if WITH_EDITOR
22   Если (GEngine)
25     Объявляет — const static FText Description = FText::FromString(TEXT("Add Blank Subtitle"));
26     Вызывает GEngine->BeginTransaction(*UndoContext, Description, nullptr)
28     Объявляет — const TArray<UObject*> SelectedAssets = UEditorUtilityLibrary::GetSelectedAssetsOfClass(USoundBase::StaticClass());
29     Перебор — for (UObject* SelectedObject : SelectedAssets)
31       Если (!IsValid(SelectedObject))
33         Переходит к следующей итерации — continue;
37       Объявляет — USoundBase* SelectedSound = CastChecked<USoundBase>(SelectedObject);
40       Если (!SelectedSound->HasAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()))
42         Вызывает SelectedSound->AddAssetUserDataOfClass(USubtitleAssetUserData::StaticClass())
45       Объявляет — UAssetUserData* UserData = SelectedSound->GetAssetUserDataOfClass(USubtitleAssetUserData::StaticClass());
46       Объявляет — USubtitleAssetUserData* SubtitleData = CastChecked<USubtitleAssetUserData>(UserData);
49       Вызывает SubtitleData->Modify()
51       Вызывает SubtitleData->Subtitles.Add(FSubtitleAssetData())
55     Вызывает GEngine->EndTransaction()
```

<a id="sym-813628"></a>

## USubtitleMigrationUtility::RemoveLegacySubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleMigrationUtility.cpp, строка 60 · function

```
void USubtitleMigrationUtility::RemoveLegacySubtitles()
```

AST · строки 60–102

```
62 Ветка препроцессора — #if WITH_EDITOR
63   Если (GEngine)
66     Объявляет — const static FText Description = FText::FromString(TEXT("Remove legacy subtitles from SoundWaves."));
67     Вызывает GEngine->BeginTransaction(*UndoContext, Description, nullptr)
69     Объявляет — const TArray<UObject*> SelectedAssets = UEditorUtilityLibrary::GetSelectedAssetsOfClass(USoundWave::StaticClass());
70     Перебор — for (UObject* SelectedObject : SelectedAssets)
72       Если (!IsValid(SelectedObject))
74         Переходит к следующей итерации — continue;
78       Объявляет — USoundWave* SelectedSound = Cast<USoundWave>(SelectedObject);
81       Если (IsValid(SelectedSound))
83         Если (SelectedSound->HasAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()))
85           Вызывает SelectedSound->Modify()
86           Вызывает SelectedSound->Subtitles.Empty()
88         Иначе
90           Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Can't remove legacy subtitles: migrate them to the new system first with Convert Legacy Subtitles.")
93       Иначе
95         Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Remove Legacy Subtitles can only be used on SoundWave assets.")
99     Вызывает GEngine->EndTransaction()
```

<a id="sym-813629"></a>

## USubtitleMigrationUtility::ConvertLegacySubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleMigrationUtility.cpp, строка 104 · function

```
void USubtitleMigrationUtility::ConvertLegacySubtitles()
```

AST · строки 104–159

```
106 Ветка препроцессора — #if WITH_EDITOR
107   Если (GEngine)
110     Объявляет — const static FText Description = FText::FromString(TEXT("Make Asset UserData from Legacy Subtitles"));
111     Вызывает GEngine->BeginTransaction(*UndoContext, Description, nullptr)
113     Объявляет — const TArray<UObject*> SelectedAssets = UEditorUtilityLibrary::GetSelectedAssetsOfClass(USoundWave::StaticClass());
114     Перебор — for (UObject* SelectedObject : SelectedAssets)
116       Если (!IsValid(SelectedObject))
118         Переходит к следующей итерации — continue;
122       Объявляет — USoundWave* SelectedSound = Cast<USoundWave>(SelectedObject);
124       Если (IsValid(SelectedSound))
127         Если (!SelectedSound->HasAssetUserDataOfClass(USubtitleAssetUserData::StaticClass()))
129           Вызывает SelectedSound->AddAssetUserDataOfClass(USubtitleAssetUserData::StaticClass())
132         Объявляет — UAssetUserData* UserData = SelectedSound->GetAssetUserDataOfClass(USubtitleAssetUserData::StaticClass());
133         Объявляет — USubtitleAssetUserData* SubtitleData = CastChecked<USubtitleAssetUserData>(UserData);
136         Перебор — for (const FSubtitleCue& Cue : SelectedSound->Subtitles)
138           Объявляет — FSubtitleAssetData Data;
139           Записывает в Data.SubtitleType значение ESubtitleType::Subtitle
140           Записывает в Data.SubtitleDurationType значение ESubtitleDurationType::UseSoundDuration
142           Записывает в Data.Priority значение SelectedSound->SubtitlePriority
143           Записывает в Data.Text значение Cue.Text
144           Записывает в Data.StartOffset значение Cue.Time
145           Записывает в Data.Comment значение SelectedSound->Comment
146           Вызывает SubtitleData->Modify()
147           Вызывает SubtitleData->Subtitles.Add(Data)
150       Иначе
152         Вызывает UE_LOGFMT(LogSubtitlesAndClosedCaptions, Warning, "Convert Legacy Subtitles can only be used on SoundWave assets.")
156     Вызывает GEngine->EndTransaction()
```

<a id="sym-813630"></a>

## FSubtitleSequencerSection::GetSectionTitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleSequencerSection.cpp, строка 10 · function

```
FText FSubtitleSequencerSection::GetSectionTitle() const
```

AST · строки 10–30

```
12 Если (TStrongObjectPtr<const UMovieSceneSection> SectionPin = WeakSection.Pin())
14   Объявляет — const UMovieSceneSubtitleSection& SubtitlesSection = *CastChecked<const UMovieSceneSubtitleSection>(SectionPin.Get());
15   Если (const USubtitleAssetUserData* SubtitleAsset = SubtitlesSection.GetSubtitle())
17     Объявляет — const TArray<FSubtitleAssetData>& Subtitles = SubtitleAsset->Subtitles;
18     Если (!Subtitles.IsEmpty())
20       Возвращает Subtitles[0].Text
22     Иначе
24       Возвращает NSLOCTEXT("FSubtitlesSequencerSection", "EmptySubtitleAsset", "Empty Subtitle")
29 Возвращает NSLOCTEXT("FSubtitlesSequencerSection", "NoSubtitleName", "No Subtitle")
```

<a id="sym-813631"></a>

## FSubtitleSequencerSection::OnPaintSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleSequencerSection.cpp, строка 32 · function

```
int32 FSubtitleSequencerSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 32–36

```
34 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
35 Возвращает LayerId
```

<a id="sym-813632"></a>

## FSubtitleSequencerSection::FSubtitleSequencerSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleSequencerSection.h, строка 14 · function

```
FSubtitleSequencerSection::FSubtitleSequencerSection(UMovieSceneSection & InSection)
```

AST · строки 14–16

```
15 Инициализирует — : FSequencerSection(InSection)
16 Пустое тело функции.
```

<a id="sym-813633"></a>

## FSubtitleSequencerSection::GetSectionTitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleSequencerSection.h, строка 19 · prototype

```
FText FSubtitleSequencerSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813630)

Комментарий исходника

```
ISequencerSection interface
```

<a id="sym-813634"></a>

## FSubtitleSequencerSection::OnPaintSection

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitleSequencerSection.h, строка 20 · prototype

```
int32 FSubtitleSequencerSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813631)

<a id="sym-813635"></a>

## FSubtitlesAndClosedCaptionsEditorModule::StartupModule

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesAndClosedCaptionsEditorModule.cpp, строка 18 · function

```
void FSubtitlesAndClosedCaptionsEditorModule::StartupModule()
```

AST · строки 18–25

```
20 Вызывает FModuleManager::Get().LoadModuleChecked("SubtitlesAndClosedCaptions")
22 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
23 Записывает в CreateTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FSubtitlesTrackEditor::CreateTrackEditor))
```

<a id="sym-813636"></a>

## FSubtitlesAndClosedCaptionsEditorModule::ShutdownModule

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesAndClosedCaptionsEditorModule.cpp, строка 27 · function

```
void FSubtitlesAndClosedCaptionsEditorModule::ShutdownModule()
```

AST · строки 27–34

```
29 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
30 Если (SequencerModule != nullptr)
32   Вызывает SequencerModule->UnRegisterTrackEditor(CreateTrackEditorHandle)
```

<a id="sym-813637"></a>

## IMPLEMENT_MODULE

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesAndClosedCaptionsEditorModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(FSubtitlesAndClosedCaptionsEditorModule,SubtitlesAndClosedCaptionsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-813638"></a>

## FSubtitlesTrackEditor::FSubtitlesTrackEditor

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 22 · function

```
FSubtitlesTrackEditor::FSubtitlesTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 22–25

```
23 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
24 Пустое тело функции.
```

<a id="sym-813639"></a>

## FSubtitlesTrackEditor::CreateTrackEditor

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 27 · function

```
TSharedRef<ISequencerTrackEditor> FSubtitlesTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 27–30

```
29 Возвращает MakeShareable(new FSubtitlesTrackEditor(OwningSequencer))
```

<a id="sym-813640"></a>

## FSubtitlesTrackEditor::GetDisplayName

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 32 · function

```
FText FSubtitlesTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SubtitilesTrackEditor_DisplayName", "Subtitles". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("SubtitilesTrackEditor_DisplayName", "Subtitles")
```

<a id="sym-813641"></a>

## FSubtitlesTrackEditor::BuildAddTrackMenu

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 37 · function

```
void FSubtitlesTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 37–47

```
39 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddTrack", "Subtitles Track"), LOCTEXT("AddTooltip", "Adds a new subtitles track that can display subtitles and closed captions."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Audio"), // #SUBTITLES_PRD_TODO - Add a subtitles track icon FUIAction( FExecuteAction::CreateRaw(this, &FSubtitlesTrackEditor::HandleAddMenuEntryExecute) ) )
```

<a id="sym-813642"></a>

## FSubtitlesTrackEditor::HandleAddMenuEntryExecute

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 49 · function

```
void FSubtitlesTrackEditor::HandleAddMenuEntryExecute()
```

AST · строки 49–76

```
51 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
53 Если (FocusedMovieScene == nullptr)
55   Завершает вызов без значения
58 Если (FocusedMovieScene->IsReadOnly())
60   Завершает вызов без значения
63 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddSubtitlesTrack_Transaction", "Add Subtitles Track"));
64 Вызывает FocusedMovieScene->Modify()
66 Объявляет — UMovieSceneSubtitlesTrack* NewTrack = FocusedMovieScene->AddTrack<UMovieSceneSubtitlesTrack>();
67 Если (IsValid(NewTrack))
69   Вызывает NewTrack->SetDisplayName(LOCTEXT("SubtitlesTrackName", "Subtitles"))
71   Если (GetSequencer().IsValid())
73     Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-813643"></a>

## FSubtitlesTrackEditor::IsDragDropValid

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 78 · function

```
bool FSubtitlesTrackEditor::IsDragDropValid(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams,DragDropValidInfo & OutDragDropInfo)
```

AST · строки 78–102

```
80 Если (!DragDropParams.Track.IsValid() || !DragDropParams.Track.Get()->IsA(UMovieSceneSubtitlesTrack::StaticClass()))
82   Возвращает false
84 Записывает в OutDragDropInfo.Operation значение DragDropEvent.GetOperation()
85 Если (!OutDragDropInfo.Operation.IsValid() || !OutDragDropInfo.Operation->IsOfType<FAssetDragDropOp>())
87   Возвращает false
89 Записывает в OutDragDropInfo.SequencerPtr значение GetSequencer()
90 Если (!OutDragDropInfo.SequencerPtr)
92   Возвращает false
94 Записывает в OutDragDropInfo.FocusedSequence значение OutDragDropInfo.SequencerPtr->GetFocusedMovieSceneSequence()
95 Если (!OutDragDropInfo.FocusedSequence)
97   Возвращает false
99 Записывает в OutDragDropInfo.DragDropOp значение StaticCastSharedPtr<FAssetDragDropOp>(OutDragDropInfo.Operation)
101 Возвращает true
```

<a id="sym-813644"></a>

## FSubtitlesTrackEditor::BuildOutlinerEditWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 104 · function

```
TSharedPtr<SWidget> FSubtitlesTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 104–112

```
106 Объявляет — TDelegate OnAssetSelected = FOnAssetSelected::CreateRaw(this, &FSubtitlesTrackEditor::OnAssetSelected, Track);
107 Объявляет — TDelegate OnAssetEnterPressed = FOnAssetEnterPressed::CreateRaw(this, &FSubtitlesTrackEditor::OnAssetEnterPressed, Track);
108 Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("SubtitleText", "Subtitle") , FOnGetContent::CreateSP(this, &FSubtitlesTrackEditor::BuildSubMenu, MoveTemp(OnAssetSelected), MoveTemp(OnAssetEnterPressed)) , Params.ViewModel)
```

<a id="sym-813645"></a>

## FSubtitlesTrackEditor::HandleAssetAdded

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 114 · function

```
bool FSubtitlesTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 114–141

```
116 Если (Asset->IsA<USubtitleAssetUserData>())
118   Объявляет — auto Subtitle = Cast<USubtitleAssetUserData>(Asset);
119   Объявляет — UMovieSceneSubtitlesTrack* DummyTrack = nullptr;
120   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSubtitle_Transaction", "Add Subtitle"));
121   Если (TargetObjectGuid.IsValid())
123     Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
124     Перебор — for (TWeakObjectPtr<> Object : GetSequencer()->FindObjectsInCurrentSequence(TargetObjectGuid))
126       Если (Object.IsValid())
128         Вызывает OutObjects.Add(Object)
131     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FSubtitlesTrackEditor::AddNewAttachedSubtitle, Subtitle, DummyTrack, OutObjects))
133   Иначе
135     Объявляет — int32 RowIndex = INDEX_NONE;
136     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FSubtitlesTrackEditor::AddNewSubtitle, Subtitle, DummyTrack, RowIndex))
138   Возвращает true
140 Возвращает false
```

<a id="sym-813646"></a>

## FSubtitlesTrackEditor::BuildSubMenu

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 143 · function

```
TSharedRef<SWidget> FSubtitlesTrackEditor::BuildSubMenu(FOnAssetSelected OnAssetSelected,FOnAssetEnterPressed OnAssetEnterPressed)
```

AST · строки 143–187

```
145 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
146 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
148 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
149 Объявляет — TArray<FTopLevelAssetPath> ClassNames;
150 Вызывает ClassNames.Add(USubtitleAssetUserData::StaticClass()->GetClassPathName())
151 Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
152 Вызывает AssetRegistryModule.Get().GetDerivedClassNames(ClassNames, TSet<FTopLevelAssetPath>(), DerivedClassNames)
154 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
156 Объявляет — FAssetPickerConfig AssetPickerConfig;
158 Записывает в AssetPickerConfig.OnAssetSelected значение OnAssetSelected
159 Записывает в AssetPickerConfig.OnAssetEnterPressed значение OnAssetEnterPressed
160 Записывает в AssetPickerConfig.bAllowNullSelection значение false
161 Записывает в AssetPickerConfig.bAddFilterUI значение true
162 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
163 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
164 Перебор — for (FTopLevelAssetPath ClassName : DerivedClassNames)
166   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(ClassName)
168 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
169 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
172 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
174 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
175 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
177 Объявляет — TSharedPtr<SBox> MenuEntry = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
184 Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
186 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-813647"></a>

## FSubtitlesTrackEditor::OnAssetSelected

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 189 · function

```
void FSubtitlesTrackEditor::OnAssetSelected(const FAssetData & AssetData,UMovieSceneTrack * Track)
```

AST · строки 189–220

```
191 Вызывает FSlateApplication::Get().DismissAllMenus()
193 Объявляет — const UObject* SelectedObject = AssetData.GetAsset();
194 Если (!SelectedObject)
196   Завершает вызов без значения
199 Объявляет — const USubtitleAssetUserData* NewAsset = CastChecked<const USubtitleAssetUserData>(AssetData.GetAsset());
200 Если (!NewAsset)
202   Завершает вызов без значения
204 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddSubtitle_Transaction", "Add Subtitle"));
206 Объявляет — UMovieSceneSubtitlesTrack* SubtitlesTrack = Cast<UMovieSceneSubtitlesTrack>(Track);
207 Вызывает check(SubtitlesTrack)
208 Вызывает SubtitlesTrack->Modify()
210 Если (TSharedPtr<ISequencer> SequencerPin = GetSequencer())
212   Объявляет — UMovieSceneSection* NewSection = SubtitlesTrack->AddNewSubtitle(*NewAsset, SequencerPin->GetLocalTime().Time.FrameNumber);
214   Вызывает SequencerPin->EmptySelection()
215   Вызывает SequencerPin->SelectSection(NewSection)
216   Вызывает SequencerPin->ThrobSectionSelection()
218   Вызывает SequencerPin->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-813648"></a>

## FSubtitlesTrackEditor::OnAssetEnterPressed

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 222 · function

```
void FSubtitlesTrackEditor::OnAssetEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneTrack * Track)
```

AST · строки 222–228

```
224 Если (!AssetData.IsEmpty())
226   Вызывает OnAssetSelected(AssetData[0].GetAsset(), Track)
```

<a id="sym-813649"></a>

## FSubtitlesTrackEditor::MakeSectionInterface

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 230 · function

```
TSharedRef<ISequencerSection> FSubtitlesTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 230–234

```
232 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
233 Возвращает MakeShareable(new FSubtitleSequencerSection(SectionObject))
```

<a id="sym-813650"></a>

## FSubtitlesTrackEditor::SupportsType

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 236 · function

```
bool FSubtitlesTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 236–239

```
238 Возвращает Type == UMovieSceneSubtitlesTrack::StaticClass()
```

<a id="sym-813651"></a>

## FSubtitlesTrackEditor::SupportsSequence

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 241 · function

```
bool FSubtitlesTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 241–251

```
243 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneSubtitlesTrack::StaticClass()) : ETrackSupport::Default;
245 Если (TrackSupported == ETrackSupport::NotSupported)
247   Возвращает false
250 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-813652"></a>

## FSubtitlesTrackEditor::OnAllowDrop

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 253 · function

```
bool FSubtitlesTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

AST · строки 253–275

```
255 Объявляет — DragDropValidInfo DragDropInfo;
256 Если (!IsDragDropValid(DragDropEvent, DragDropParams, DragDropInfo))
258   Возвращает false
260 Перебор — for (const FAssetData& AssetData : DragDropInfo.DragDropOp->GetAssets())
262   Если (!MovieSceneToolHelpers::IsValidAsset(DragDropInfo.FocusedSequence, AssetData))
264     Переходит к следующей итерации — continue;
266   Если (USubtitleAssetUserData* SubtitleAsset = Cast<USubtitleAssetUserData>(AssetData.GetAsset()))
268     Объявляет — FFrameRate TickResolution = DragDropInfo.SequencerPtr->GetFocusedTickResolution();
269     Объявляет — FFrameNumber LengthInFrames = TickResolution.AsFrameNumber(SubtitleAsset->GetMaximumDuration());
270     Записывает в DragDropParams.FrameRange значение TRange<FFrameNumber>(DragDropParams.FrameNumber, DragDropParams.FrameNumber + LengthInFrames)
271     Возвращает true
274 Возвращает false
```

<a id="sym-813653"></a>

## FSubtitlesTrackEditor::OnDrop

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 277 · function

```
FReply FSubtitlesTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

AST · строки 277–325

```
279 Объявляет — DragDropValidInfo DragDropInfo;
280 Если (!IsDragDropValid(DragDropEvent, DragDropParams, DragDropInfo))
282   Возвращает FReply::Unhandled()
285 Объявляет — UMovieSceneSubtitlesTrack* SubtitlesTrack = Cast<UMovieSceneSubtitlesTrack>(DragDropParams.Track);
287 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAssets", "Drop Assets"));
289 Вызывает FMovieSceneTrackEditor::BeginKeying(DragDropParams.FrameNumber)
291 Объявляет — bool bAnyDropped = false;
292 Перебор — for (const FAssetData& AssetData : DragDropInfo.DragDropOp->GetAssets())
294   Если (!MovieSceneToolHelpers::IsValidAsset(DragDropInfo.FocusedSequence, AssetData))
296     Переходит к следующей итерации — continue;
299   Объявляет — USubtitleAssetUserData* SubtitleAsset = Cast<USubtitleAssetUserData>(AssetData.GetAsset());
301   Если (SubtitleAsset)
303     Если (DragDropParams.TargetObjectGuid.IsValid())
305       Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
306       Перебор — for (TWeakObjectPtr<> Object : DragDropInfo.SequencerPtr->FindObjectsInCurrentSequence(DragDropParams.TargetObjectGuid))
308         Вызывает OutObjects.Add(Object)
311       Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FSubtitlesTrackEditor::AddNewAttachedSubtitle, SubtitleAsset, SubtitlesTrack, OutObjects))
313     Иначе
315       Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FSubtitlesTrackEditor::AddNewSubtitle, SubtitleAsset, SubtitlesTrack, DragDropParams.RowIndex))
318     Записывает в bAnyDropped значение true
322 Вызывает FMovieSceneTrackEditor::EndKeying()
324 Возвращает bAnyDropped ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-813654"></a>

## FSubtitlesTrackEditor::AddNewSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 328 · function

```
FKeyPropertyResult FSubtitlesTrackEditor::AddNewSubtitle(FFrameNumber KeyTime,USubtitleAssetUserData * Subtitle,UMovieSceneSubtitlesTrack * InDestinationTrack,int32 RowIndex)
```

AST · строки 328–374

```
330 Объявляет — FKeyPropertyResult KeyPropertyResult;
332 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
333 Если (FocusedMovieScene->IsReadOnly())
335   Возвращает KeyPropertyResult
339 Вызывает FocusedMovieScene->Modify()
341 Объявляет — FFindOrCreateRootTrackResult<UMovieSceneSubtitlesTrack> TrackResult;
342 Записывает в TrackResult.Track значение InDestinationTrack
346 Если (!InDestinationTrack)
348   Записывает в TrackResult значение FindOrCreateRootTrack<UMovieSceneSubtitlesTrack>()
349   Записывает в InDestinationTrack значение TrackResult.Track
352 Если (ensure(InDestinationTrack))
354   Вызывает InDestinationTrack->Modify()
356   Объявляет — UMovieSceneSection* NewSection = InDestinationTrack->AddNewSubtitleOnRow(*Subtitle, KeyTime, RowIndex);
359   Если (TrackResult.bWasCreated)
361     Вызывает InDestinationTrack->SetDisplayName(LOCTEXT("SubtitleTrackName", "Subtitle"))
363     Если (GetSequencer().IsValid())
365       Вызывает GetSequencer()->OnAddTrack(InDestinationTrack, FGuid())
369   Записывает в KeyPropertyResult.bTrackModified значение true
370   Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
373 Возвращает KeyPropertyResult
```

<a id="sym-813655"></a>

## FSubtitlesTrackEditor::AddNewAttachedSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.cpp, строка 377 · function

```
FKeyPropertyResult FSubtitlesTrackEditor::AddNewAttachedSubtitle(FFrameNumber KeyTime,class USubtitleAssetUserData * Subtitle,UMovieSceneSubtitlesTrack * InDestinationTrack,TArray<TWeakObjectPtr<UObject>> ObjectsToAttachTo)
```

AST · строки 377–421

```
379 Объявляет — FKeyPropertyResult KeyPropertyResult;
381 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectsToAttachTo.Num(); ++ObjectIndex)
383   Объявляет — UObject* Object = ObjectsToAttachTo[ObjectIndex].Get();
385   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
386   Объявляет — FGuid ObjectHandle = HandleResult.Handle;
387   Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
389   Если (ObjectHandle.IsValid())
391     Объявляет — FFindOrCreateTrackResult TrackResult;
392     Записывает в TrackResult.Track значение InDestinationTrack
396     Если (!InDestinationTrack)
398       Записывает в TrackResult значение FindOrCreateTrackForObject(ObjectHandle, UMovieSceneSubtitlesTrack::StaticClass())
399       Записывает в InDestinationTrack значение Cast<UMovieSceneSubtitlesTrack>(TrackResult.Track)
402     Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
404     Если (ensure(InDestinationTrack))
406       Вызывает InDestinationTrack->Modify()
408       Объявляет — UMovieSceneSection* NewSection = InDestinationTrack->AddNewSubtitle(*Subtitle, KeyTime);
409       Вызывает InDestinationTrack->SetDisplayName(LOCTEXT("SubtitleTrackName", "Subtitle"))
410       Записывает в KeyPropertyResult.bTrackModified значение true
411       Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
413       Вызывает GetSequencer()->EmptySelection()
414       Вызывает GetSequencer()->SelectSection(NewSection)
415       Вызывает GetSequencer()->ThrobSectionSelection()
420 Возвращает KeyPropertyResult
```

<a id="sym-813656"></a>

## FSubtitlesTrackEditor::FSubtitlesTrackEditor

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 37 · prototype

```
FSubtitlesTrackEditor::FSubtitlesTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0814.md#sym-813638)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-813657"></a>

## FSubtitlesTrackEditor::CreateTrackEditor

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 45 · prototype

```
TSharedRef<ISequencerTrackEditor> FSubtitlesTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0814.md#sym-813639)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-813658"></a>

## FSubtitlesTrackEditor::GetDisplayName

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 50 · prototype

```
FText FSubtitlesTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0814.md#sym-813640)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-813659"></a>

## FSubtitlesTrackEditor::BuildAddTrackMenu

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 51 · prototype

```
void FSubtitlesTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0814.md#sym-813641)

<a id="sym-813660"></a>

## FSubtitlesTrackEditor::BuildOutlinerEditWidget

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 52 · prototype

```
TSharedPtr<SWidget> FSubtitlesTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0814.md#sym-813644)

<a id="sym-813661"></a>

## FSubtitlesTrackEditor::HandleAssetAdded

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 53 · prototype

```
bool FSubtitlesTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0814.md#sym-813645)

<a id="sym-813662"></a>

## FSubtitlesTrackEditor::MakeSectionInterface

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 54 · prototype

```
TSharedRef<ISequencerSection> FSubtitlesTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0814.md#sym-813649)

<a id="sym-813663"></a>

## FSubtitlesTrackEditor::SupportsType

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 55 · prototype

```
bool FSubtitlesTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813650)

<a id="sym-813664"></a>

## FSubtitlesTrackEditor::SupportsSequence

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 56 · prototype

```
bool FSubtitlesTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0814.md#sym-813651)

<a id="sym-813665"></a>

## FSubtitlesTrackEditor::OnAllowDrop

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 57 · prototype

```
bool FSubtitlesTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-0814.md#sym-813652)

<a id="sym-813666"></a>

## FSubtitlesTrackEditor::OnDrop

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 58 · prototype

```
FReply FSubtitlesTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-0814.md#sym-813653)

<a id="sym-813667"></a>

## FSubtitlesTrackEditor::AddNewSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 62 · prototype

```
FKeyPropertyResult FSubtitlesTrackEditor::AddNewSubtitle(FFrameNumber KeyTime,class USubtitleAssetUserData * Subtitle,UMovieSceneSubtitlesTrack * InDestinationTrack,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0814.md#sym-813654)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in HandleAssetAdded for subtitles
```

<a id="sym-813668"></a>

## FSubtitlesTrackEditor::AddNewAttachedSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 64 · prototype

```
FKeyPropertyResult FSubtitlesTrackEditor::AddNewAttachedSubtitle(FFrameNumber KeyTime,class USubtitleAssetUserData * Subtitle,UMovieSceneSubtitlesTrack * InDestinationTrack,TArray<TWeakObjectPtr<UObject>> ObjectsToAttachTo)
```

[Разбор связанной реализации](symbols-0814.md#sym-813655)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in HandleAssetAdded for attached subtitles
```

<a id="sym-813669"></a>

## FSubtitlesTrackEditor::BuildSubMenu

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 69 · prototype

```
TSharedRef<SWidget> FSubtitlesTrackEditor::BuildSubMenu(FOnAssetSelected OnAssetSelected,FOnAssetEnterPressed OnAssetEnterPressed)
```

[Разбор связанной реализации](symbols-0814.md#sym-813646)

<a id="sym-813670"></a>

## FSubtitlesTrackEditor::OnAssetSelected

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 70 · prototype

```
void FSubtitlesTrackEditor::OnAssetSelected(const FAssetData & AssetData,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0814.md#sym-813647)

<a id="sym-813671"></a>

## FSubtitlesTrackEditor::OnAssetEnterPressed

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 71 · prototype

```
void FSubtitlesTrackEditor::OnAssetEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0814.md#sym-813648)

<a id="sym-813672"></a>

## FSubtitlesTrackEditor::HandleAddMenuEntryExecute

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 72 · prototype

```
void FSubtitlesTrackEditor::HandleAddMenuEntryExecute()
```

[Разбор связанной реализации](symbols-0814.md#sym-813642)

<a id="sym-813673"></a>

## FSubtitlesTrackEditor::IsDragDropValid

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Private/SubtitlesTrackEditor.h, строка 75 · prototype

```
bool FSubtitlesTrackEditor::IsDragDropValid(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams,DragDropValidInfo & OutDragDropInfo)
```

[Разбор связанной реализации](symbols-0814.md#sym-813643)

Комментарий исходника

```
Helper function: packages up and null-checks common info used by OnAllowDrop and OnDrop
```

<a id="sym-813674"></a>

## USubtitleAssetActionUtility::USubtitleAssetActionUtility

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Public/SubtitleAssetActionUtility.h, строка 16 · prototype

```
USubtitleAssetActionUtility::USubtitleAssetActionUtility()
```

[Разбор связанной реализации](symbols-0814.md#sym-813617)

<a id="sym-813675"></a>

## USubtitleAssetActionUtility::ConvertBasicOverlaysToSubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Public/SubtitleAssetActionUtility.h, строка 19 · prototype

```
void USubtitleAssetActionUtility::ConvertBasicOverlaysToSubtitles()
```

[Разбор связанной реализации](symbols-0814.md#sym-813618)

<a id="sym-813676"></a>

## USubtitleMigrationUtility::USubtitleMigrationUtility

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Public/SubtitleMigrationUtility.h, строка 20 · prototype

```
USubtitleMigrationUtility::USubtitleMigrationUtility()
```

[Разбор связанной реализации](symbols-0814.md#sym-813626)

<a id="sym-813677"></a>

## USubtitleMigrationUtility::AddBlankSubtitle

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Public/SubtitleMigrationUtility.h, строка 23 · prototype

```
void USubtitleMigrationUtility::AddBlankSubtitle()
```

[Разбор связанной реализации](symbols-0814.md#sym-813627)

<a id="sym-813678"></a>

## USubtitleMigrationUtility::RemoveLegacySubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Public/SubtitleMigrationUtility.h, строка 26 · prototype

```
void USubtitleMigrationUtility::RemoveLegacySubtitles()
```

[Разбор связанной реализации](symbols-0814.md#sym-813628)

<a id="sym-813679"></a>

## USubtitleMigrationUtility::ConvertLegacySubtitles

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Public/SubtitleMigrationUtility.h, строка 29 · prototype

```
void USubtitleMigrationUtility::ConvertLegacySubtitles()
```

[Разбор связанной реализации](symbols-0814.md#sym-813629)

<a id="sym-813680"></a>

## ISubtitlesAndClosedCaptionsEditorModule::GetAssetTypeCategory

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/Public/SubtitlesAndClosedCaptionsEditorModule.h, строка 11 · function

```
FText ISubtitlesAndClosedCaptionsEditorModule::GetAssetTypeCategory()
```

AST · строки 11–14

```
13 Возвращает AssetTypeCategory
```

<a id="sym-813681"></a>

## AddStepRange

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 15 · function

```
void AddStepRange(int Num)
```

AST · строки 15–29

```
18 Объявляет — TArray<int> Range;
19 Цикл — for (int i = 0; i < Num; ++i)
21   Вызывает Range.Add(i)
24 Вызывает Algo::RandomShuffle(Range)
25 Перебор — for (int i : Range)
27   Вызывает Tester->AddStep(i)
```

<a id="sym-813682"></a>

## BEFORE_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 31 · function

```
BEFORE_EACH()
```

AST · строки 31–34

```
33 Записывает в Tester значение IAudioRenderSchedulerTester::Create()
```

<a id="sym-813683"></a>

## AFTER_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 36 · function

```
AFTER_EACH()
```

AST · строки 36–40

```
38 Вызывает Tester.Reset()
39 Вызывает Results.Empty()
```

<a id="sym-813684"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 42 · function

```
TEST_METHOD(EmptyTest)
```

AST · строки 42–49

```
44 Вызывает TestCommandBuilder.Do([this]() { Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 0)); })
```

<a id="sym-813685"></a>

## TEST_METHOD::__anon188341270102

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 45 · function

```
TEST_METHOD::__anon188341270102()
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [this]
46 Записывает в Results значение Tester->Run()
47 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 0))
```

<a id="sym-813686"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 51 · function

```
TEST_METHOD(OneStep)
```

AST · строки 51–62

```
53 Вызывает TestCommandBuilder.Do([this]() { Tester->AddStep(7); Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 1)); ASSERT_THAT(AreEqual(Results[0], 7)); })
```

<a id="sym-813687"></a>

## TEST_METHOD::__anon188341270202

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 54 · function

```
TEST_METHOD::__anon188341270202()
```

Лямбда AST · строки 54–61

```
53 Захват лямбды — [this]
55 Вызывает Tester->AddStep(7)
57 Записывает в Results значение Tester->Run()
59 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 1))
60 Вызывает ASSERT_THAT(AreEqual(Results[0], 7))
```

<a id="sym-813688"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 64 · function

```
TEST_METHOD(TwoSteps)
```

AST · строки 64–77

```
66 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(2); Tester->AddDependency(0, 1); Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 2)); ASSERT_THAT(AreEqual(Results[0], 0)); ASSERT_THAT(AreEqual(Results[1], 1)); })
```

<a id="sym-813689"></a>

## TEST_METHOD::__anon188341270302

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 67 · function

```
TEST_METHOD::__anon188341270302()
```

Лямбда AST · строки 67–76

```
66 Захват лямбды — [this]
68 Вызывает AddStepRange(2)
69 Вызывает Tester->AddDependency(0, 1)
71 Записывает в Results значение Tester->Run()
73 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 2))
74 Вызывает ASSERT_THAT(AreEqual(Results[0], 0))
75 Вызывает ASSERT_THAT(AreEqual(Results[1], 1))
```

<a id="sym-813690"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 79 · function

```
TEST_METHOD(UnconnectedSteps)
```

AST · строки 79–93

```
81 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(10); Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 10)); for (int i = 0; i < 10; ++i) { ASSERT_THAT(IsTrue(Results.Contains(i))); } })
```

<a id="sym-813691"></a>

## TEST_METHOD::__anon188341270402

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 82 · function

```
TEST_METHOD::__anon188341270402()
```

Лямбда AST · строки 82–92

```
81 Захват лямбды — [this]
83 Вызывает AddStepRange(10)
85 Записывает в Results значение Tester->Run()
87 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 10))
88 Цикл — for (int i = 0; i < 10; ++i)
90   Вызывает ASSERT_THAT(IsTrue(Results.Contains(i)))
```

<a id="sym-813692"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 95 · function

```
TEST_METHOD(SinglePrereq)
```

AST · строки 95–114

```
97 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(10); for (int i = 1; i < 10; ++i) { Tester->AddDependency(0, i); } Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 10)); for (int i = 0; i < 10; ++i) { ASSERT_THAT(IsTrue(Results.Contains(i))); } ASSERT_THAT(AreEqual(Results[0], 0)); })
```

<a id="sym-813693"></a>

## TEST_METHOD::__anon188341270502

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 98 · function

```
TEST_METHOD::__anon188341270502()
```

Лямбда AST · строки 98–113

```
97 Захват лямбды — [this]
99 Вызывает AddStepRange(10)
100 Цикл — for (int i = 1; i < 10; ++i)
102   Вызывает Tester->AddDependency(0, i)
105 Записывает в Results значение Tester->Run()
107 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 10))
108 Цикл — for (int i = 0; i < 10; ++i)
110   Вызывает ASSERT_THAT(IsTrue(Results.Contains(i)))
112 Вызывает ASSERT_THAT(AreEqual(Results[0], 0))
```

<a id="sym-813694"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 116 · function

```
TEST_METHOD(SinglePrereqDoubled)
```

AST · строки 116–137

```
118 Вызывает TestCommandBuilder.Do([this]() { // Make sure that multiple redundant dependencies work just as well as single dependencies AddStepRange(10); for (int i = 1; i < 10; ++i) { Tester->AddDependency(0, i); Tester->AddDependency(0, i); } Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 10)); for (int i = 0; i < 10; ++i) { ASSERT_THAT(IsTrue(Results.Contains(i))); } ASSERT_THAT(AreEqual(Results[0], 0)); })
```

<a id="sym-813695"></a>

## TEST_METHOD::__anon188341270602

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 119 · function

```
TEST_METHOD::__anon188341270602()
```

Лямбда AST · строки 119–136

```
118 Захват лямбды — [this]
121 Вызывает AddStepRange(10)
122 Цикл — for (int i = 1; i < 10; ++i)
124   Вызывает Tester->AddDependency(0, i)
125   Вызывает Tester->AddDependency(0, i)
128 Записывает в Results значение Tester->Run()
130 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 10))
131 Цикл — for (int i = 0; i < 10; ++i)
133   Вызывает ASSERT_THAT(IsTrue(Results.Contains(i)))
135 Вызывает ASSERT_THAT(AreEqual(Results[0], 0))
```

<a id="sym-813696"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 139 · function

```
TEST_METHOD(SinglePostreq)
```

AST · строки 139–158

```
141 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(10); for (int i = 1; i < 10; ++i) { Tester->AddDependency(i, 0); } Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 10)); for (int i = 0; i < 10; ++i) { ASSERT_THAT(IsTrue(Results.Contains(i))); } ASSERT_THAT(AreEqual(Results[9], 0)); })
```

<a id="sym-813697"></a>

## TEST_METHOD::__anon188341270702

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 142 · function

```
TEST_METHOD::__anon188341270702()
```

Лямбда AST · строки 142–157

```
141 Захват лямбды — [this]
143 Вызывает AddStepRange(10)
144 Цикл — for (int i = 1; i < 10; ++i)
146   Вызывает Tester->AddDependency(i, 0)
149 Записывает в Results значение Tester->Run()
151 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 10))
152 Цикл — for (int i = 0; i < 10; ++i)
154   Вызывает ASSERT_THAT(IsTrue(Results.Contains(i)))
156 Вызывает ASSERT_THAT(AreEqual(Results[9], 0))
```

<a id="sym-813698"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 160 · function

```
TEST_METHOD(BasicCylce)
```

AST · строки 160–177

```
162 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(3); Tester->AddDependency(0, 1); Tester->AddDependency(1, 2); Tester->AddDependency(2, 0); Results = Tester->Run(); // One link of the cycle should be broken, but we don't know exactly where. // Results should be some cyclic permutation of [0, 1, 2]. ASSERT_THAT(AreEqual(Results.Num(), 3)); ASSERT_THAT(AreEqual(Results[1], (Results[0] + 1) % 3)); ASSERT_THAT(AreEqual(Results[2], (Results[1] + 1) % 3)); })
```

<a id="sym-813699"></a>

## TEST_METHOD::__anon188341270802

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 163 · function

```
TEST_METHOD::__anon188341270802()
```

Лямбда AST · строки 163–176

```
162 Захват лямбды — [this]
164 Вызывает AddStepRange(3)
165 Вызывает Tester->AddDependency(0, 1)
166 Вызывает Tester->AddDependency(1, 2)
167 Вызывает Tester->AddDependency(2, 0)
169 Записывает в Results значение Tester->Run()
173 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 3))
174 Вызывает ASSERT_THAT(AreEqual(Results[1], (Results[0] + 1) % 3))
175 Вызывает ASSERT_THAT(AreEqual(Results[2], (Results[1] + 1) % 3))
```

<a id="sym-813700"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 179 · function

```
TEST_METHOD(MiddleCycle)
```

AST · строки 179–202

```
181 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(5); Tester->AddDependency(0, 1); Tester->AddDependency(1, 2); Tester->AddDependency(2, 3); Tester->AddDependency(3, 1); Tester->AddDependency(1, 4); Tester->AddDependency(2, 4); Tester->AddDependency(3, 4); Results = Tester->Run(); // Should be 0, then a cyclic permutation of [1,2,3], then 4. ASSERT_THAT(AreEqual(Results.Num(), 5)); ASSERT_THAT(AreEqual(Results[0], 0)); ASSERT_THAT(AreEqual(Results[4], 4)); ASSERT_THAT(IsTrue(Results.Contains(1) && Results.Contains(2) && Results.Contains(3))); ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[3] - Results[2] - 1) % 3, 0)); })
```

<a id="sym-813701"></a>

## TEST_METHOD::__anon188341270902

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 182 · function

```
TEST_METHOD::__anon188341270902()
```

Лямбда AST · строки 182–201

```
181 Захват лямбды — [this]
183 Вызывает AddStepRange(5)
184 Вызывает Tester->AddDependency(0, 1)
185 Вызывает Tester->AddDependency(1, 2)
186 Вызывает Tester->AddDependency(2, 3)
187 Вызывает Tester->AddDependency(3, 1)
188 Вызывает Tester->AddDependency(1, 4)
189 Вызывает Tester->AddDependency(2, 4)
190 Вызывает Tester->AddDependency(3, 4)
192 Записывает в Results значение Tester->Run()
195 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 5))
196 Вызывает ASSERT_THAT(AreEqual(Results[0], 0))
197 Вызывает ASSERT_THAT(AreEqual(Results[4], 4))
198 Вызывает ASSERT_THAT(IsTrue(Results.Contains(1) && Results.Contains(2) && Results.Contains(3)))
199 Вызывает ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0))
200 Вызывает ASSERT_THAT(AreEqual((Results[3] - Results[2] - 1) % 3, 0))
```

<a id="sym-813702"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 204 · function

```
TEST_METHOD(TwoCycles)
```

AST · строки 204–235

```
206 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(7); Tester->AddDependency(0, 1); Tester->AddDependency(1, 2); Tester->AddDependency(2, 0); Tester->AddDependency(0, 3); Tester->AddDependency(1, 3); Tester->AddDependency(2, 3); Tester->AddDependency(3, 4); Tester->AddDependency(3, 5); Tester->AddDependency(3, 6); Tester->AddDependency(4, 5); Tester->AddDependency(5, 6); Tester->AddDependency(6, 4); Results = Tester->Run(); // Should be a cyclic permutation of [0,1,2], then 3, then a cyclic permutation of [4,5,6]. ASSERT_THAT(AreEqual(Results.Num(), 7)); ASSERT_THAT(AreEqual((Results[1] - Results[0] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0)); ASSERT_THAT(AreEqual(Results[3], 3)); ASSERT_THAT(AreEqual((Results[5] - Results[4] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[6] - Results[5] - 1) % 3, 0)); })
```

<a id="sym-813703"></a>

## TEST_METHOD::__anon188341270a02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 207 · function

```
TEST_METHOD::__anon188341270a02()
```

Лямбда AST · строки 207–234

```
206 Захват лямбды — [this]
208 Вызывает AddStepRange(7)
209 Вызывает Tester->AddDependency(0, 1)
210 Вызывает Tester->AddDependency(1, 2)
211 Вызывает Tester->AddDependency(2, 0)
213 Вызывает Tester->AddDependency(0, 3)
214 Вызывает Tester->AddDependency(1, 3)
215 Вызывает Tester->AddDependency(2, 3)
217 Вызывает Tester->AddDependency(3, 4)
218 Вызывает Tester->AddDependency(3, 5)
219 Вызывает Tester->AddDependency(3, 6)
221 Вызывает Tester->AddDependency(4, 5)
222 Вызывает Tester->AddDependency(5, 6)
223 Вызывает Tester->AddDependency(6, 4)
225 Записывает в Results значение Tester->Run()
228 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 7))
229 Вызывает ASSERT_THAT(AreEqual((Results[1] - Results[0] - 1) % 3, 0))
230 Вызывает ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0))
231 Вызывает ASSERT_THAT(AreEqual(Results[3], 3))
232 Вызывает ASSERT_THAT(AreEqual((Results[5] - Results[4] - 1) % 3, 0))
233 Вызывает ASSERT_THAT(AreEqual((Results[6] - Results[5] - 1) % 3, 0))
```

<a id="sym-813704"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 237 · function

```
TEST_METHOD(OnlyPhantomSteps)
```

AST · строки 237–248

```
239 Вызывает TestCommandBuilder.Do([this]() { // In this test we register a dependency, but not the actual steps involved. Tester->AddDependency(0, 1); Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 0)); })
```

<a id="sym-813705"></a>

## TEST_METHOD::__anon188341270b02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 240 · function

```
TEST_METHOD::__anon188341270b02()
```

Лямбда AST · строки 240–247

```
239 Захват лямбды — [this]
242 Вызывает Tester->AddDependency(0, 1)
244 Записывает в Results значение Tester->Run()
246 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 0))
```

<a id="sym-813706"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 250 · function

```
TEST_METHOD(MiddlePhantomSteps)
```

AST · строки 250–265

```
252 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(2); Tester->AddDependency(1, 2); Tester->AddDependency(2, 3); Tester->AddDependency(3, 0); Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 2)); ASSERT_THAT(AreEqual(Results[0], 1)); ASSERT_THAT(AreEqual(Results[1], 0)); })
```

<a id="sym-813707"></a>

## TEST_METHOD::__anon188341270c02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 253 · function

```
TEST_METHOD::__anon188341270c02()
```

Лямбда AST · строки 253–264

```
252 Захват лямбды — [this]
254 Вызывает AddStepRange(2)
255 Вызывает Tester->AddDependency(1, 2)
256 Вызывает Tester->AddDependency(2, 3)
257 Вызывает Tester->AddDependency(3, 0)
259 Записывает в Results значение Tester->Run()
261 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 2))
262 Вызывает ASSERT_THAT(AreEqual(Results[0], 1))
263 Вызывает ASSERT_THAT(AreEqual(Results[1], 0))
```

<a id="sym-813708"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 267 · function

```
TEST_METHOD(DenseGraph)
```

AST · строки 267–288

```
269 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(10); for (int i = 0; i < 10; ++i) { for (int j = i; j < 10; ++j) { Tester->AddDependency(i, j); } } Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 10)); for (int i = 0; i < 10; ++i) { ASSERT_THAT(AreEqual(Results[i], i)); } })
```

<a id="sym-813709"></a>

## TEST_METHOD::__anon188341270d02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 270 · function

```
TEST_METHOD::__anon188341270d02()
```

Лямбда AST · строки 270–287

```
269 Захват лямбды — [this]
271 Вызывает AddStepRange(10)
272 Цикл — for (int i = 0; i < 10; ++i)
274   Цикл — for (int j = i; j < 10; ++j)
276     Вызывает Tester->AddDependency(i, j)
280 Записывает в Results значение Tester->Run()
282 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 10))
283 Цикл — for (int i = 0; i < 10; ++i)
285   Вызывает ASSERT_THAT(AreEqual(Results[i], i))
```

<a id="sym-813710"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 290 · function

```
TEST_METHOD(DenseGraphWithCycles)
```

AST · строки 290–313

```
292 Вызывает TestCommandBuilder.Do([this]() { AddStepRange(10); for (int i = 0; i < 10; ++i) { for (int j = 0; j < 10; ++j) { Tester->AddDependency(i, j); } } Results = Tester->Run(); // The order is completely arbitrary here, but we check that the scheduler managed to chew through all the cycles // and schedule every step. ASSERT_THAT(AreEqual(Results.Num(), 10)); for (int i = 0; i < 10; ++i) { ASSERT_THAT(IsTrue(Results.Contains(i))); } })
```

<a id="sym-813711"></a>

## TEST_METHOD::__anon188341270e02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 293 · function

```
TEST_METHOD::__anon188341270e02()
```

Лямбда AST · строки 293–312

```
292 Захват лямбды — [this]
294 Вызывает AddStepRange(10)
295 Цикл — for (int i = 0; i < 10; ++i)
297   Цикл — for (int j = 0; j < 10; ++j)
299     Вызывает Tester->AddDependency(i, j)
303 Записывает в Results значение Tester->Run()
307 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 10))
308 Цикл — for (int i = 0; i < 10; ++i)
310   Вызывает ASSERT_THAT(IsTrue(Results.Contains(i)))
```

<a id="sym-813712"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 315 · function

```
TEST_METHOD(TwoCyclesRepeated)
```

AST · строки 315–374

```
317 Вызывает TestCommandBuilder.Do([this]() { // 0-1-2 form a cycle, then 3, then 4-5-6 in a cycle AddStepRange(7); Tester->AddDependency(0, 1); Tester->AddDependency(1, 2); Tester->AddDependency(2, 0); Tester->AddDependency(0, 3); Tester->AddDependency(1, 3); Tester->AddDependency(2, 3); Tester->AddDependency(3, 4); Tester->AddDependency(3, 5); Tester->AddDependency(3, 6); Tester->AddDependency(4, 5); Tester->AddDependency(5, 6); Tester->AddDependency(6, 4); Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 7)); ASSERT_THAT(AreEqual((Results[1] - Results[0] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0)); ASSERT_THAT(AreEqual(Results[3], 3)); ASSERT_THAT(AreEqual((Results[5] - Results[4] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[6] - Results[5] - 1) % 3, 0)); // Check that running without changing anything gets the same results Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 7)); ASSERT_THAT(AreEqual((Results[1] - Results[0] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0)); ASSERT_THAT(AreEqual(Results[3], 3)); ASSERT_THAT(AreEqual((Results[5] - Results[4] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[6] - Results[5] - 1) % 3, 0)); // Now rearrange a bit and check that the results update correctly. Tester->RemoveDependency(3, 4); Tester->RemoveDependency(4, 5); Tester->RemoveDependency(6, 4); Tester->AddDependency(4, 0); Tester->AddDependency(4, 1); Tester->AddDependency(4, 2); Results = Tester->Run(); ASSERT_THAT(AreEqual(Results.Num(), 7)); ASSERT_THAT(AreEqual(Results[0], 4)); ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0)); ASSERT_THAT(AreEqual((Results[3] - Results[2] - 1) % 3, 0)); ASSERT_THAT(AreEqual(Results[4], 3)); ASSERT_THAT(AreEqual(Results[5], 5)); ASSERT_THAT(AreEqual(Results[6], 6)); })
```

<a id="sym-813713"></a>

## TEST_METHOD::__anon188341270f02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/AudioRenderSchedulerTests.cpp, строка 318 · function

```
TEST_METHOD::__anon188341270f02()
```

Лямбда AST · строки 318–373

```
317 Захват лямбды — [this]
320 Вызывает AddStepRange(7)
321 Вызывает Tester->AddDependency(0, 1)
322 Вызывает Tester->AddDependency(1, 2)
323 Вызывает Tester->AddDependency(2, 0)
325 Вызывает Tester->AddDependency(0, 3)
326 Вызывает Tester->AddDependency(1, 3)
327 Вызывает Tester->AddDependency(2, 3)
329 Вызывает Tester->AddDependency(3, 4)
330 Вызывает Tester->AddDependency(3, 5)
331 Вызывает Tester->AddDependency(3, 6)
333 Вызывает Tester->AddDependency(4, 5)
334 Вызывает Tester->AddDependency(5, 6)
335 Вызывает Tester->AddDependency(6, 4)
337 Записывает в Results значение Tester->Run()
339 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 7))
340 Вызывает ASSERT_THAT(AreEqual((Results[1] - Results[0] - 1) % 3, 0))
341 Вызывает ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0))
342 Вызывает ASSERT_THAT(AreEqual(Results[3], 3))
343 Вызывает ASSERT_THAT(AreEqual((Results[5] - Results[4] - 1) % 3, 0))
344 Вызывает ASSERT_THAT(AreEqual((Results[6] - Results[5] - 1) % 3, 0))
347 Записывает в Results значение Tester->Run()
349 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 7))
350 Вызывает ASSERT_THAT(AreEqual((Results[1] - Results[0] - 1) % 3, 0))
351 Вызывает ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0))
352 Вызывает ASSERT_THAT(AreEqual(Results[3], 3))
353 Вызывает ASSERT_THAT(AreEqual((Results[5] - Results[4] - 1) % 3, 0))
354 Вызывает ASSERT_THAT(AreEqual((Results[6] - Results[5] - 1) % 3, 0))
357 Вызывает Tester->RemoveDependency(3, 4)
358 Вызывает Tester->RemoveDependency(4, 5)
359 Вызывает Tester->RemoveDependency(6, 4)
360 Вызывает Tester->AddDependency(4, 0)
361 Вызывает Tester->AddDependency(4, 1)
362 Вызывает Tester->AddDependency(4, 2)
364 Записывает в Results значение Tester->Run()
366 Вызывает ASSERT_THAT(AreEqual(Results.Num(), 7))
367 Вызывает ASSERT_THAT(AreEqual(Results[0], 4))
368 Вызывает ASSERT_THAT(AreEqual((Results[2] - Results[1] - 1) % 3, 0))
369 Вызывает ASSERT_THAT(AreEqual((Results[3] - Results[2] - 1) % 3, 0))
370 Вызывает ASSERT_THAT(AreEqual(Results[4], 3))
371 Вызывает ASSERT_THAT(AreEqual(Results[5], 5))
372 Вызывает ASSERT_THAT(AreEqual(Results[6], 6))
```

<a id="sym-813714"></a>

## FCQTestPoller::FCQTestPoller

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 26 · function

```
FCQTestPoller::FCQTestPoller(FAudioDevice * InAudioDevice,USoundSubmix * InSubmix,int32 InFrameCount,int32 InChannelCount,int32 InSampleRate)
```

AST · строки 26–38

```
27 Инициализирует — : Pipe(TEXT("CQTestPoller")) , AudioDevice(InAudioDevice) , Submix(InSubmix) , FrameCount(InFrameCount) , ChannelCount(InChannelCount) , SampleRate(InSampleRate)
34 Объявляет — const FString VoiceChatSimName(TEXT("VoiceChatSimTest"));
35 Записывает в Listener значение MakeShared<FDownmixedBufferedSubmixListener>(InChannelCount, InSampleRate, &VoiceChatSimName)
36 Вызывает Listener->OnSubmixBufferWritten.BindRaw(this, &FCQTestPoller::HandleOnSubmixBufferWritten)
37 Вызывает TestBuffer.Reserve(InFrameCount * InChannelCount)
```

<a id="sym-813715"></a>

## FCQTestPoller::Start

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 41 · function

```
void FCQTestPoller::Start()
```

AST · строки 41–60

```
43 Записывает в bStop значение false
45 Если (AudioDevice && Listener.IsValid())
47   Вызывает Listener->Start(AudioDevice, Submix)
51 Записывает в PollTask значение Pipe.Launch(TEXT("CQTestPoller::Run"), [this]() { while (!bStop) { // Sleep ~10ms to simulate input audio driver task scheduling FPlatformProcess::Sleep(0.01f); // 10ms PollListenerQueue(); } })
```

<a id="sym-813716"></a>

## FCQTestPoller::Start::__anon4b510c970102

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 52 · function

```
FCQTestPoller::Start::__anon4b510c970102()
```

Лямбда AST · строки 52–59

```
51 Захват лямбды — [this]
53 Цикл с условием — while (!bStop)
56   Вызывает FPlatformProcess::Sleep(0.01f)
57   Вызывает PollListenerQueue()
```

<a id="sym-813717"></a>

## FCQTestPoller::Stop

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 63 · function

```
void FCQTestPoller::Stop()
```

AST · строки 63–82

```
65 Записывает в bStop значение true
67 Если (Listener.IsValid())
69   Если (AudioDevice)
71     Вызывает Listener->Stop(AudioDevice)
74   Вызывает Listener->OnSubmixBufferWritten.Unbind()
75   Вызывает Listener.Reset()
78 Записывает в AudioDevice значение nullptr
80 Вызывает PollTask.Wait()
81 Вызывает Pipe.WaitUntilEmpty()
```

<a id="sym-813718"></a>

## FCQTestPoller::HandleOnSubmixBufferWritten

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 86 · function

```
void FCQTestPoller::HandleOnSubmixBufferWritten(const float * SampleBuffer,int32 InFrameCount,int32 InNumChannels)
```

AST · строки 86–103

```
88 Операция — BuffersReceived++
90 Объявляет — TArrayView<const float>ViewBuffer{ SampleBuffer, InFrameCount * InNumChannels };
93 Объявляет — double SumSquares = 0.0;
94 Цикл — for (int32 Sample = 0; Sample < InFrameCount * InNumChannels; Sample++)
96   Объявляет — const double SampleValue = static_cast<double>(SampleBuffer[Sample]);
97   Обновляет SumSquares операцией += с SampleValue * SampleValue
99 Объявляет — const double MeanSquare = (InFrameCount * InNumChannels > 0) ? (SumSquares / static_cast<double>(InFrameCount * InNumChannels)) : 0.0;
100 Объявляет — const float Rms = static_cast<float>(FMath::Sqrt(MeanSquare));
102 Вызывает LatestRMS.store(Rms)
```

<a id="sym-813719"></a>

## FCQTestPoller::SetOutputFormat

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 106 · function

```
void FCQTestPoller::SetOutputFormat(int32 InChannelCount,int32 InSampleRate)
```

AST · строки 106–118

```
108 Если (Listener.IsValid())
110   Вызывает Listener->SetOutputFormat(InChannelCount, InSampleRate)
113 Объявляет — const int32 NewFrameCount = InSampleRate / 100;
114 Вызывает FrameCount.store(NewFrameCount)
115 Вызывает ChannelCount.store(InChannelCount)
116 Вызывает SampleRate.store(InSampleRate)
117 Вызывает TestBuffer.SetNumUninitialized(NewFrameCount * InChannelCount)
```

<a id="sym-813720"></a>

## FCQTestPoller::SetTestSineFrequency

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 121 · function

```
void FCQTestPoller::SetTestSineFrequency(float ExpectedFreq)
```

Выполняет присваивание ExpectedSineFreq из ExpectedFreq. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в ExpectedSineFreq значение ExpectedFreq
```

<a id="sym-813721"></a>

## FCQTestPoller::GetBuffersReceived

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 122 · function

```
int32 FCQTestPoller::GetBuffersReceived()
```

Возвращает результат BuffersReceived.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает BuffersReceived.load()
```

<a id="sym-813722"></a>

## FCQTestPoller::GetLatestRMS

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 123 · function

```
float FCQTestPoller::GetLatestRMS()
```

Возвращает результат LatestRMS.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает LatestRMS.load()
```

<a id="sym-813723"></a>

## FCQTestPoller::GetSuccessfulTestCount

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 124 · function

```
int32 FCQTestPoller::GetSuccessfulTestCount()
```

Возвращает результат SuccessfulTests.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает SuccessfulTests.load()
```

<a id="sym-813724"></a>

## FCQTestPoller::GetFailedTestCount

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 125 · function

```
int32 FCQTestPoller::GetFailedTestCount()
```

Возвращает результат FailedTests.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает FailedTests.load()
```

<a id="sym-813725"></a>

## FCQTestPoller::ClearSetupValues

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 126 · function

```
void FCQTestPoller::ClearSetupValues()
```

AST · строки 126–126

```
126 Вызывает BuffersReceived.store(0)
126 Вызывает LatestRMS.store(0.0f)
```

<a id="sym-813726"></a>

## FCQTestPoller::ClearTestValues

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 127 · function

```
void FCQTestPoller::ClearTestValues()
```

AST · строки 127–127

```
127 Вызывает SuccessfulTests.store(0)
127 Вызывает FailedTests.store(0)
```

<a id="sym-813727"></a>

## FCQTestPoller::PollListenerQueue

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 132 · function

```
void FCQTestPoller::PollListenerQueue()
```

AST · строки 132–164

```
134 Объявляет — const int32 CurrentFrameCount = FrameCount.load();
135 Объявляет — const int32 CurrentChannelCount = ChannelCount.load();
136 Объявляет — const int32 CurrentSampleRate = SampleRate.load();
137 Объявляет — const int32 RequiredSamples = CurrentFrameCount * CurrentChannelCount;
139 Если (Listener.IsValid() && Listener->GetNumAvailableSamples() >= RequiredSamples)
141   Вызывает TestBuffer.SetNumUninitialized(RequiredSamples)
142   Объявляет — float* FilledBuffer = TestBuffer.GetData();
143   Объявляет — int32 SamplesPopped = 0;
144   Вызывает Listener->GetBuffer(FilledBuffer, RequiredSamples, SamplesPopped)
146   Объявляет — bool TestPasses = CurrentChannelCount > 0;
148   Цикл — for (int32 Channel = 0; Channel < CurrentChannelCount; Channel++)
150     Объявляет — float Amplitude = 0.0f;
151     Объявляет — float Phase = 0.0f;
152     Обновляет TestPasses операцией &= с IsSineAtFrequency(FilledBuffer, SamplesPopped / CurrentChannelCount, CurrentSampleRate, CurrentChannelCount, Channel, ExpectedSineFreq, Amplitude, Phase)
155   Если (TestPasses)
157     Операция — SuccessfulTests++
159   Иначе
161     Операция — FailedTests++
```

<a id="sym-813728"></a>

## FCQTestPoller::IsSineAtFrequency

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 168 · function

```
bool FCQTestPoller::IsSineAtFrequency(const float * Buffer,int32 InNumFrames,float InSampleRate,int32 InNumChannels,int32 ChannelIdx,float ExpectedFreq,float & OutAmplitude,float & OutPhase,float RMSErrorTolerance=0.005f)
```

AST · строки 168–226

```
171 Если (!Buffer || InNumFrames <= 0 || InSampleRate <= 0.f || ExpectedFreq <= 0.f || InNumChannels <= 0 || ChannelIdx >= InNumChannels)
173   Возвращает false
176 Объявляет — const float TwoPi = UE_TWO_PI;
177 Объявляет — const float Omega = TwoPi * ExpectedFreq / InSampleRate;
180 Объявляет — double SumCos = 0.0;
181 Объявляет — double SumSin = 0.0;
182 Объявляет — double Energy = 0.0;
184 Цикл — for (int32 Sample = 0; Sample < InNumFrames; ++Sample)
186   Объявляет — const float SampleVal = Buffer[Sample * InNumChannels + ChannelIdx];
187   Обновляет Energy операцией += с SampleVal * SampleVal
189   Объявляет — const float CosVal = FMath::Cos(Omega * Sample);
190   Объявляет — const float SinVal = FMath::Sin(Omega * Sample);
192   Обновляет SumCos операцией += с SampleVal * CosVal
193   Обновляет SumSin операцией += с SampleVal * SinVal
199 Объявляет — const double Norm = 2.0 / double(InNumFrames);
200 Объявляет — const double A_cosphi = Norm * SumSin;
201 Объявляет — const double A_sinphi = Norm * SumCos;
203 Записывает в OutAmplitude значение float(FMath::Sqrt(A_cosphi * A_cosphi + A_sinphi * A_sinphi))
204 Записывает в OutPhase значение (UE_PI / 2.0) - float(FMath::Atan2(A_cosphi, A_sinphi))
207 Если (OutAmplitude < RMSErrorTolerance)
209   Возвращает false
213 Объявляет — double SumSquaredError = 0.0;
214 Цикл — for (int32 Sample = 0; Sample < InNumFrames; ++Sample)
216   Объявляет — const float SineVal = OutAmplitude * FMath::Sin(Omega * Sample + OutPhase);
217   Объявляет — const double Error = double(Buffer[Sample * InNumChannels + ChannelIdx]) - double(SineVal);
218   Обновляет SumSquaredError операцией += с Error * Error
221 Объявляет — const double RMSError = FMath::Sqrt(SumSquaredError / double(InNumFrames));
225 Возвращает RMSError <= RMSErrorTolerance
```

<a id="sym-813729"></a>

## BEFORE_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 276 · function

```
BEFORE_EACH()
```

AST · строки 276–325

```
279 Записывает в AudioDevice значение GEngine ? GEngine->GetMainAudioDeviceRaw() : nullptr
280 Вызывает ASSERT_THAT(IsNotNull(AudioDevice))
283 Записывает в TestSubmix значение TStrongObjectPtr<USoundSubmix>(NewObject<USoundSubmix>())
284 Если (AudioDevice)
286   Вызывает AudioDevice->RegisterSoundSubmix(TestSubmix.Get(), true)
288 Вызывает ASSERT_THAT(IsNotNull(TestSubmix.Get()))
291 Записывает в SineGenerator значение TStrongObjectPtr<UTestSineSynthComponent>(NewObject<UTestSineSynthComponent>())
292 Записывает в SineGenerator->FrequencyHz значение FrequencyHz
293 Записывает в SineGenerator->bAutoActivate значение false
294 Записывает в SineGenerator->bIsUISound значение true
295 Записывает в SineGenerator->bAllowSpatialization значение false
296 Вызывает SineGenerator->CreateAudioComponent()
297 Вызывает SineGenerator->SetSubmixSend(TestSubmix.Get(), TargetSendLevel)
300 Вызывает SineGenerator->Start()
303 Записывает в InterferenceTone значение TStrongObjectPtr<UTestSineSynthComponent>(NewObject<UTestSineSynthComponent>())
304 Записывает в InterferenceTone->FrequencyHz значение FrequencyHz * 0.707f
305 Записывает в InterferenceTone->bAutoActivate значение false
306 Записывает в InterferenceTone->bIsUISound значение true
307 Записывает в InterferenceTone->bAllowSpatialization значение false
308 Вызывает InterferenceTone->CreateAudioComponent()
310 Если (AudioDevice)
312   Вызывает InterferenceTone->SetSubmixSend(&AudioDevice->GetMainSubmixObject(), TargetSendLevel)
316 Вызывает InterferenceTone->Start()
319 Записывает в VoiceChatSim значение MakeUnique<FCQTestPoller>(AudioDevice, TestSubmix.Get(), FrameCount, ChannelCount, SampleRate)
322 Вызывает VoiceChatSim->ClearSetupValues()
323 Вызывает VoiceChatSim->SetTestSineFrequency(FrequencyHz)
324 Вызывает VoiceChatSim->Start()
```

<a id="sym-813730"></a>

## AFTER_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 327 · function

```
AFTER_EACH()
```

AST · строки 327–350

```
329 Вызывает VoiceChatSim->Stop()
330 Вызывает VoiceChatSim.Reset()
332 Если (SineGenerator)
334   Вызывает SineGenerator->Stop()
335   Записывает в SineGenerator значение nullptr
338 Если (InterferenceTone)
340   Вызывает InterferenceTone->Stop()
341   Записывает в InterferenceTone значение nullptr
344 Если (AudioDevice)
346   Вызывает AudioDevice->UnregisterSoundSubmix(TestSubmix.Get(), false)
349 Записывает в TestSubmix значение nullptr
```

<a id="sym-813731"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 354 · function

```
TEST_METHOD(PlaysSineToSubmixAndIsObservedInBuffer)
```

AST · строки 354–383

```
357 Вызывает TestCommandBuilder .WaitDelay(FTimespan::FromMilliseconds(1000)) // Wait until the RMS indicates audible signal present .Until(TEXT("Wait for non-zero RMS"), [this]() { FirstTestBuffer = VoiceChatSim->GetBuffersReceived(); VoiceChatSim->ClearTestValues(); return VoiceChatSim->GetLatestRMS() > MinDetectableRMSForSignal; }) // Run the test for a number of received buffers .Until(TEXT("Wait for submix listener to receive buffers"), [this]() { return VoiceChatSim->GetBuffersReceived() > FirstTestBuffer + 10; }) .Then([this]() { // Final assert: we observed a valid sine wave for every buffer const int32 SuccessfulSineTest = VoiceChatSim->GetSuccessfulTestCount(); const int32 FailedSineTest = VoiceChatSim->GetFailedTestCount(); ASSERT_THAT(IsTrue(SuccessfulSineTest > 0 && FailedSineTest == 0)); })
```

<a id="sym-813732"></a>

## TEST_METHOD::__anon4b510c970202

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 363 · function

```
TEST_METHOD::__anon4b510c970202()
```

Лямбда AST · строки 363–367

```
362 Захват лямбды — [this]
364 Записывает в FirstTestBuffer значение VoiceChatSim->GetBuffersReceived()
365 Вызывает VoiceChatSim->ClearTestValues()
366 Возвращает VoiceChatSim->GetLatestRMS() > MinDetectableRMSForSignal
```

<a id="sym-813733"></a>

## TEST_METHOD::__anon4b510c970302

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 372 · function

```
TEST_METHOD::__anon4b510c970302()
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [this]
373 Возвращает VoiceChatSim->GetBuffersReceived() > FirstTestBuffer + 10
```

<a id="sym-813734"></a>

## TEST_METHOD::__anon4b510c970402

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 377 · function

```
TEST_METHOD::__anon4b510c970402()
```

Лямбда AST · строки 377–382

```
376 Захват лямбды — [this]
379 Объявляет — const int32 SuccessfulSineTest = VoiceChatSim->GetSuccessfulTestCount();
380 Объявляет — const int32 FailedSineTest = VoiceChatSim->GetFailedTestCount();
381 Вызывает ASSERT_THAT(IsTrue(SuccessfulSineTest > 0 && FailedSineTest == 0))
```

<a id="sym-813735"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 387 · function

```
TEST_METHOD(ChangeOutputFormatWhileRunning)
```

AST · строки 387–449

```
389 Объявляет — static constexpr int32 NewChannelCount = 1;
390 Объявляет — static constexpr uint32 NewSampleRate = 24000;
392 Вызывает TestCommandBuilder .WaitDelay(FTimespan::FromMilliseconds(1000)) // Phase 1: Wait for valid signal at the original format (stereo 48kHz) .Until(TEXT("Wait for non-zero RMS at original format"), [this]() { FirstTestBuffer = VoiceChatSim->GetBuffersReceived(); VoiceChatSim->ClearTestValues(); return VoiceChatSim->GetLatestRMS() > MinDetectableRMSForSignal; }) .Until(TEXT("Validate sine at original format"), [this]() { return VoiceChatSim->GetBuffersReceived() > FirstTestBuffer + 10; }) .Then([this]() { // Confirm original format works const int32 SuccessfulSineTest = VoiceChatSim->GetSuccessfulTestCount(); const int32 FailedSineTest = VoiceChatSim->GetFailedTestCount(); ASSERT_THAT(IsTrue(SuccessfulSineTest > 0 && FailedSineTest == 0)); }) // Phase 2: Switch to mono 24kHz and validate .Then([this]() { VoiceChatSim->SetOutputFormat(NewChannelCount, NewSampleRate); VoiceChatSim->ClearSetupValues(); VoiceChatSim->ClearTestValues(); }) .WaitDelay(FTimespan::FromMilliseconds(500)) .Until(TEXT("Wait for non-zero RMS at new format"), [this]() { FirstTestBuffer = VoiceChatSim->GetBuffersReceived(); VoiceChatSim->ClearTestValues(); return VoiceChatSim->GetLatestRMS() > MinDetectableRMSForSignal; }) .Until(TEXT("Validate sine at new format"), [this]() { return VoiceChatSim->GetBuffersReceived() > FirstTestBuffer + 10; }) .Then([this]() { // Confirm new format produces valid sine data const int32 SuccessfulSineTest = VoiceChatSim->GetSuccessfulTestCount(); const int32 FailedSineTest = VoiceChatSim->GetFailedTestCount(); ASSERT_THAT(IsTrue(SuccessfulSineTest > 0 && FailedSineTest == 0)); })
```

<a id="sym-813736"></a>

## TEST_METHOD::__anon4b510c970502

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 398 · function

```
TEST_METHOD::__anon4b510c970502()
```

Лямбда AST · строки 398–402

```
397 Захват лямбды — [this]
399 Записывает в FirstTestBuffer значение VoiceChatSim->GetBuffersReceived()
400 Вызывает VoiceChatSim->ClearTestValues()
401 Возвращает VoiceChatSim->GetLatestRMS() > MinDetectableRMSForSignal
```

<a id="sym-813737"></a>

## TEST_METHOD::__anon4b510c970602

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 406 · function

```
TEST_METHOD::__anon4b510c970602()
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [this]
407 Возвращает VoiceChatSim->GetBuffersReceived() > FirstTestBuffer + 10
```

<a id="sym-813738"></a>

## TEST_METHOD::__anon4b510c970702

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 411 · function

```
TEST_METHOD::__anon4b510c970702()
```

Лямбда AST · строки 411–416

```
410 Захват лямбды — [this]
413 Объявляет — const int32 SuccessfulSineTest = VoiceChatSim->GetSuccessfulTestCount();
414 Объявляет — const int32 FailedSineTest = VoiceChatSim->GetFailedTestCount();
415 Вызывает ASSERT_THAT(IsTrue(SuccessfulSineTest > 0 && FailedSineTest == 0))
```

<a id="sym-813739"></a>

## TEST_METHOD::__anon4b510c970802

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 420 · function

```
TEST_METHOD::__anon4b510c970802()
```

Лямбда AST · строки 420–424

```
419 Захват лямбды — [this]
421 Вызывает VoiceChatSim->SetOutputFormat(NewChannelCount, NewSampleRate)
422 Вызывает VoiceChatSim->ClearSetupValues()
423 Вызывает VoiceChatSim->ClearTestValues()
```

<a id="sym-813740"></a>

## TEST_METHOD::__anon4b510c970902

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 430 · function

```
TEST_METHOD::__anon4b510c970902()
```

Лямбда AST · строки 430–434

```
429 Захват лямбды — [this]
431 Записывает в FirstTestBuffer значение VoiceChatSim->GetBuffersReceived()
432 Вызывает VoiceChatSim->ClearTestValues()
433 Возвращает VoiceChatSim->GetLatestRMS() > MinDetectableRMSForSignal
```

<a id="sym-813741"></a>

## TEST_METHOD::__anon4b510c970a02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 438 · function

```
TEST_METHOD::__anon4b510c970a02()
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — [this]
439 Возвращает VoiceChatSim->GetBuffersReceived() > FirstTestBuffer + 10
```

<a id="sym-813742"></a>

## TEST_METHOD::__anon4b510c970b02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/BufferedSubmixListenerTests.cpp, строка 443 · function

```
TEST_METHOD::__anon4b510c970b02()
```

Лямбда AST · строки 443–448

```
442 Захват лямбды — [this]
445 Объявляет — const int32 SuccessfulSineTest = VoiceChatSim->GetSuccessfulTestCount();
446 Объявляет — const int32 FailedSineTest = VoiceChatSim->GetFailedTestCount();
447 Вызывает ASSERT_THAT(IsTrue(SuccessfulSineTest > 0 && FailedSineTest == 0))
```

<a id="sym-813743"></a>

## SoundFieldTestHelpers::MakeStereoPositions

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 19 · function

```
TArray<Audio::FChannelPositionInfo> SoundFieldTestHelpers::MakeStereoPositions()
```

AST · строки 19–25

```
21 Объявляет — TArray<Audio::FChannelPositionInfo> Positions;
22 Вызывает Positions.Add({EAudioMixerChannel::FrontLeft, -30.f, 0.f})
23 Вызывает Positions.Add({EAudioMixerChannel::FrontRight, 30.f, 0.f})
24 Возвращает Positions
```

<a id="sym-813744"></a>

## SoundFieldTestHelpers::MakeQuadPositions

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 28 · function

```
TArray<Audio::FChannelPositionInfo> SoundFieldTestHelpers::MakeQuadPositions()
```

AST · строки 28–36

```
30 Объявляет — TArray<Audio::FChannelPositionInfo> Positions;
31 Вызывает Positions.Add({EAudioMixerChannel::FrontLeft, -30.f, 0.f})
32 Вызывает Positions.Add({EAudioMixerChannel::FrontRight, 30.f, 0.f})
33 Вызывает Positions.Add({EAudioMixerChannel::BackLeft, -150.f, 0.f})
34 Вызывает Positions.Add({EAudioMixerChannel::BackRight, 150.f, 0.f})
35 Возвращает Positions
```

<a id="sym-813745"></a>

## SoundFieldTestHelpers::MakeCircularPositions

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 40 · function

```
TArray<Audio::FChannelPositionInfo> SoundFieldTestHelpers::MakeCircularPositions(int32 N)
```

AST · строки 40–75

```
43 Объявляет — static const EAudioMixerChannel::Type CircularChannels[] = { EAudioMixerChannel::FrontLeft, // index 0 EAudioMixerChannel::FrontRight, // index 1 EAudioMixerChannel::BackLeft, // index 2 EAudioMixerChannel::BackRight, // index 3 EAudioMixerChannel::FrontLeftOfCenter, // index 4 EAudioMixerChannel::FrontRightOfCenter,// index 5 EAudioMixerChannel::BackCenter, // index 6 EAudioMixerChannel::SideLeft, // index 7 EAudioMixerChannel::SideRight, // index 8 EAudioMixerChannel::TopCenter, // index 9 EAudioMixerChannel::TopFrontLeft, // index 10 EAudioMixerChannel::TopFrontCenter, // index 11 };
57 Объявляет — static const int32 MaxCircularSpeakers = UE_ARRAY_COUNT(CircularChannels);
58 Вызывает check(N > 0 && N <= MaxCircularSpeakers)
60 Объявляет — TArray<Audio::FChannelPositionInfo> Positions;
61 Вызывает Positions.Reserve(N)
63 Объявляет — const float StepDeg = 360.f / static_cast<float>(N);
64 Цикл — for (int32 i = 0; i < N; ++i)
66   Объявляет — float Azimuth = i * StepDeg;
68   Если (Azimuth > 180.f)
70     Обновляет Azimuth операцией -= с 360.f
72   Вызывает Positions.Add({CircularChannels[i], Azimuth, 0.f})
74 Возвращает Positions
```

<a id="sym-813746"></a>

## SoundFieldTestHelpers::ComputeRMS

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 78 · function

```
float SoundFieldTestHelpers::ComputeRMS(TArrayView<const float> Buffer)
```

AST · строки 78–87

```
80 Если (Buffer.Num() == 0)
82   Возвращает 0.f
84 Объявляет — float MeanSquared = 0.f;
85 Вызывает Audio::ArrayMeanSquared(Buffer, MeanSquared)
86 Возвращает FMath::Sqrt(MeanSquared)
```

<a id="sym-813747"></a>

## SoundFieldTestHelpers::IsBufferSilent

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 90 · function

```
bool SoundFieldTestHelpers::IsBufferSilent(TArrayView<const float> Buffer,float Threshold=1e-6f)
```

AST · строки 90–94

```
92 Объявляет — float Magnitude = Audio::ArrayGetMagnitude(Buffer);
93 Возвращает Magnitude < Threshold
```

<a id="sym-813748"></a>

## SoundFieldTestHelpers::ComputePerChannelRMS

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 97 · function

```
TArray<float> SoundFieldTestHelpers::ComputePerChannelRMS(TArrayView<const float> Buffer,int32 NumChannels)
```

AST · строки 97–114

```
99 Объявляет — const int32 NumFrames = Buffer.Num() / NumChannels;
100 Объявляет — TArray<float> ChannelRMS;
101 Вызывает ChannelRMS.SetNumZeroed(NumChannels)
103 Цикл — for (int32 Ch = 0; Ch < NumChannels; ++Ch)
105   Объявляет — float Sum = 0.0;
106   Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
108     Объявляет — const float Val = Buffer[Frame * NumChannels + Ch];
109     Обновляет Sum операцией += с Val * Val
111   Записывает в ChannelRMS[Ch] значение FMath::Sqrt(Sum / NumFrames)
113 Возвращает ChannelRMS
```

<a id="sym-813749"></a>

## SoundFieldTestHelpers::FillFoaOmni

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 118 · function

```
void SoundFieldTestHelpers::FillFoaOmni(FAmbisonicsSoundfieldBuffer & Buffer,int32 NumFrames,float Amplitude)
```

AST · строки 118–132

```
120 Объявляет — const int32 NumChannels = 4;
121 Записывает в Buffer.NumChannels значение NumChannels
122 Вызывает Buffer.AudioBuffer.Reset()
123 Вызывает Buffer.AudioBuffer.AddZeroed(NumFrames * NumChannels)
124 Записывает в Buffer.Rotation значение FQuat::Identity
125 Записывает в Buffer.PreviousRotation значение FQuat::Identity
127 Объявляет — float* Data = Buffer.AudioBuffer.GetData();
128 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
130   Записывает в Data[Frame * NumChannels] значение Amplitude
```

<a id="sym-813750"></a>

## SoundFieldTestHelpers::EncodeFromSpeakers

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 137 · function

```
void SoundFieldTestHelpers::EncodeFromSpeakers(FSoundFieldEncoder & Encoder,int32 Order,int32 NumFrames,float Frequency,float SampleRate,TArray<Audio::FChannelPositionInfo> & Positions,const TArray<float> & ChannelAmplitudes,FAmbisonicsSoundfieldBuffer & OutAmbi)
```

AST · строки 137–163

```
140 Объявляет — const int32 NumChannels = Positions.Num();
141 Объявляет — Audio::FAlignedFloatBuffer InputData;
142 Вызывает InputData.AddZeroed(NumFrames * NumChannels)
143 Объявляет — float* Data = InputData.GetData();
144 Объявляет — const float Omega = UE_TWO_PI * Frequency / SampleRate;
146 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
148   Объявляет — const float Signal = FMath::Sin(Omega * Frame);
149   Цикл — for (int32 Ch = 0; Ch < NumChannels; ++Ch)
151     Записывает в Data[Frame * NumChannels + Ch] значение Signal * ChannelAmplitudes[Ch]
155 Объявляет — FSoundfieldSpeakerPositionalData EncodePos;
156 Записывает в EncodePos.NumChannels значение NumChannels
157 Записывает в EncodePos.ChannelPositions значение &Positions
159 Объявляет — FAmbisonicsSoundfieldSettings Settings;
160 Записывает в Settings.Order значение Order
162 Вызывает Encoder.EncodeAudioDirectlyFromOutputPositions(InputData, EncodePos, Settings, OutAmbi)
```

<a id="sym-813751"></a>

## SoundFieldTestHelpers::EncodeLeftOnly

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 166 · function

```
void SoundFieldTestHelpers::EncodeLeftOnly(FSoundFieldEncoder & Encoder,int32 Order,int32 NumFrames,float Frequency,float SampleRate,FAmbisonicsSoundfieldBuffer & OutAmbi)
```

AST · строки 166–171

```
168 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = MakeStereoPositions();
169 Объявляет — TArray<float> Amplitudes = { 1.0f, 0.0f };
170 Вызывает EncodeFromSpeakers(Encoder, Order, NumFrames, Frequency, SampleRate, Positions, Amplitudes, OutAmbi)
```

<a id="sym-813752"></a>

## SoundFieldTestHelpers::EncodeRightOnly

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 174 · function

```
void SoundFieldTestHelpers::EncodeRightOnly(FSoundFieldEncoder & Encoder,int32 Order,int32 NumFrames,float Frequency,float SampleRate,FAmbisonicsSoundfieldBuffer & OutAmbi)
```

AST · строки 174–179

```
176 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = MakeStereoPositions();
177 Объявляет — TArray<float> Amplitudes = { 0.0f, 1.0f };
178 Вызывает EncodeFromSpeakers(Encoder, Order, NumFrames, Frequency, SampleRate, Positions, Amplitudes, OutAmbi)
```

<a id="sym-813753"></a>

## SoundFieldTestHelpers::EncodeFrontOnly

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 182 · function

```
void SoundFieldTestHelpers::EncodeFrontOnly(FSoundFieldEncoder & Encoder,int32 Order,int32 NumFrames,float Frequency,float SampleRate,FAmbisonicsSoundfieldBuffer & OutAmbi)
```

AST · строки 182–187

```
184 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = MakeQuadPositions();
185 Объявляет — TArray<float> Amplitudes = { 1.0f, 1.0f, 0.0f, 0.0f };
186 Вызывает EncodeFromSpeakers(Encoder, Order, NumFrames, Frequency, SampleRate, Positions, Amplitudes, OutAmbi)
```

<a id="sym-813754"></a>

## SoundFieldTestHelpers::EncodeRearOnly

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 190 · function

```
void SoundFieldTestHelpers::EncodeRearOnly(FSoundFieldEncoder & Encoder,int32 Order,int32 NumFrames,float Frequency,float SampleRate,FAmbisonicsSoundfieldBuffer & OutAmbi)
```

AST · строки 190–195

```
192 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = MakeQuadPositions();
193 Объявляет — TArray<float> Amplitudes = { 0.0f, 0.0f, 1.0f, 1.0f };
194 Вызывает EncodeFromSpeakers(Encoder, Order, NumFrames, Frequency, SampleRate, Positions, Amplitudes, OutAmbi)
```

<a id="sym-813755"></a>

## SoundFieldTestHelpers::EncodeMonoAt

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 199 · function

```
void SoundFieldTestHelpers::EncodeMonoAt(FSoundFieldEncoder & Encoder,int32 Order,int32 NumFrames,float Frequency,float SampleRate,float AzimuthDeg,FAmbisonicsSoundfieldBuffer & OutAmbi)
```

AST · строки 199–205

```
201 Объявляет — TArray<Audio::FChannelPositionInfo> Positions;
202 Вызывает Positions.Add({EAudioMixerChannel::FrontLeft, AzimuthDeg, 0.f})
203 Объявляет — TArray<float> Amplitudes = { 1.0f };
204 Вызывает EncodeFromSpeakers(Encoder, Order, NumFrames, Frequency, SampleRate, Positions, Amplitudes, OutAmbi)
```

<a id="sym-813756"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 214 · function

```
TEST_METHOD(DefaultConstruction_HasZeroChannelsAndIdentityRotation)
```

AST · строки 214–224

```
216 Вызывает TestCommandBuilder.Do([this]() { FAmbisonicsSoundfieldBuffer Buffer; ASSERT_THAT(AreEqual(Buffer.NumChannels, 0)); ASSERT_THAT(AreEqual(Buffer.AudioBuffer.Num(), 0)); ASSERT_THAT(IsTrue(Buffer.Rotation.Equals(FQuat::Identity))); ASSERT_THAT(IsTrue(Buffer.PreviousRotation.Equals(FQuat::Identity))); })
```

<a id="sym-813757"></a>

## TEST_METHOD::__anon2a8ac3590102

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 217 · function

```
TEST_METHOD::__anon2a8ac3590102()
```

Лямбда AST · строки 217–223

```
216 Захват лямбды — [this]
218 Объявляет — FAmbisonicsSoundfieldBuffer Buffer;
219 Вызывает ASSERT_THAT(AreEqual(Buffer.NumChannels, 0))
220 Вызывает ASSERT_THAT(AreEqual(Buffer.AudioBuffer.Num(), 0))
221 Вызывает ASSERT_THAT(IsTrue(Buffer.Rotation.Equals(FQuat::Identity)))
222 Вызывает ASSERT_THAT(IsTrue(Buffer.PreviousRotation.Equals(FQuat::Identity)))
```

<a id="sym-813758"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 226 · function

```
TEST_METHOD(Reset_ClearsBufferAndChannelCount)
```

AST · строки 226–241

```
228 Вызывает TestCommandBuilder.Do([this]() { FAmbisonicsSoundfieldBuffer Buffer; SoundFieldTestHelpers::FillFoaOmni(Buffer, 128, 1.0f); ASSERT_THAT(AreEqual(Buffer.NumChannels, 4)); ASSERT_THAT(AreEqual(Buffer.AudioBuffer.Num(), 512)); Buffer.Reset(); ASSERT_THAT(AreEqual(Buffer.NumChannels, 0)); ASSERT_THAT(AreEqual(Buffer.AudioBuffer.Num(), 0)); })
```

<a id="sym-813759"></a>

## TEST_METHOD::__anon2a8ac3590202

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 229 · function

```
TEST_METHOD::__anon2a8ac3590202()
```

Лямбда AST · строки 229–240

```
228 Захват лямбды — [this]
230 Объявляет — FAmbisonicsSoundfieldBuffer Buffer;
231 Вызывает SoundFieldTestHelpers::FillFoaOmni(Buffer, 128, 1.0f)
233 Вызывает ASSERT_THAT(AreEqual(Buffer.NumChannels, 4))
234 Вызывает ASSERT_THAT(AreEqual(Buffer.AudioBuffer.Num(), 512))
236 Вызывает Buffer.Reset()
238 Вызывает ASSERT_THAT(AreEqual(Buffer.NumChannels, 0))
239 Вызывает ASSERT_THAT(AreEqual(Buffer.AudioBuffer.Num(), 0))
```

<a id="sym-813760"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 243 · function

```
TEST_METHOD(Duplicate_CreatesIndependentCopy)
```

AST · строки 243–264

```
245 Вызывает TestCommandBuilder.Do([this]() { FAmbisonicsSoundfieldBuffer Original; SoundFieldTestHelpers::FillFoaOmni(Original, 64, 0.5f); Original.Rotation = FQuat(FVector::UpVector, PI / 4.0); TUniquePtr<ISoundfieldAudioPacket> DuplicatePacket = Original.Duplicate(); FAmbisonicsSoundfieldBuffer* Duplicate = static_cast<FAmbisonicsSoundfieldBuffer*>(DuplicatePacket.Get()); ASSERT_THAT(IsNotNull(Duplicate)); ASSERT_THAT(AreEqual(Duplicate->NumChannels, Original.NumChannels)); ASSERT_THAT(AreEqual(Duplicate->AudioBuffer.Num(), Original.AudioBuffer.Num())); ASSERT_THAT(IsTrue(Duplicate->Rotation.Equals(Original.Rotation))); // Verify independence: modify original, check duplicate unchanged const float DuplicateFirstSample = Duplicate->AudioBuffer[0]; Original.AudioBuffer[0] = 999.f; ASSERT_THAT(IsNear(Duplicate->AudioBuffer[0], DuplicateFirstSample, 1e-6f)); })
```

<a id="sym-813761"></a>

## TEST_METHOD::__anon2a8ac3590302

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 246 · function

```
TEST_METHOD::__anon2a8ac3590302()
```

Лямбда AST · строки 246–263

```
245 Захват лямбды — [this]
247 Объявляет — FAmbisonicsSoundfieldBuffer Original;
248 Вызывает SoundFieldTestHelpers::FillFoaOmni(Original, 64, 0.5f)
249 Записывает в Original.Rotation значение FQuat(FVector::UpVector, PI / 4.0)
251 Объявляет — TUniquePtr<ISoundfieldAudioPacket> DuplicatePacket = Original.Duplicate();
252 Объявляет — FAmbisonicsSoundfieldBuffer* Duplicate = static_cast<FAmbisonicsSoundfieldBuffer*>(DuplicatePacket.Get());
254 Вызывает ASSERT_THAT(IsNotNull(Duplicate))
255 Вызывает ASSERT_THAT(AreEqual(Duplicate->NumChannels, Original.NumChannels))
256 Вызывает ASSERT_THAT(AreEqual(Duplicate->AudioBuffer.Num(), Original.AudioBuffer.Num()))
257 Вызывает ASSERT_THAT(IsTrue(Duplicate->Rotation.Equals(Original.Rotation)))
260 Объявляет — const float DuplicateFirstSample = Duplicate->AudioBuffer[0];
261 Записывает в Original.AudioBuffer[0] значение 999.f
262 Вызывает ASSERT_THAT(IsNear(Duplicate->AudioBuffer[0], DuplicateFirstSample, 1e-6f))
```

<a id="sym-813762"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 273 · function

```
TEST_METHOD(GetUniqueId_ReturnsOrder)
```

AST · строки 273–284

```
275 Вызывает TestCommandBuilder.Do([this]() { FAmbisonicsSoundfieldSettings Settings; Settings.Order = 3; ASSERT_THAT(AreEqual(Settings.GetUniqueId(), 3u)); Settings.Order = 1; ASSERT_THAT(AreEqual(Settings.GetUniqueId(), 1u)); })
```

<a id="sym-813763"></a>

## TEST_METHOD::__anon2a8ac3590402

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 276 · function

```
TEST_METHOD::__anon2a8ac3590402()
```

Лямбда AST · строки 276–283

```
275 Захват лямбды — [this]
277 Объявляет — FAmbisonicsSoundfieldSettings Settings;
278 Записывает в Settings.Order значение 3
279 Вызывает ASSERT_THAT(AreEqual(Settings.GetUniqueId(), 3u))
281 Записывает в Settings.Order значение 1
282 Вызывает ASSERT_THAT(AreEqual(Settings.GetUniqueId(), 1u))
```

<a id="sym-813764"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 286 · function

```
TEST_METHOD(Duplicate_CopiesOrder)
```

AST · строки 286–299

```
288 Вызывает TestCommandBuilder.Do([this]() { FAmbisonicsSoundfieldSettings Original; Original.Order = 5; TUniquePtr<ISoundfieldEncodingSettingsProxy> DuplicateProxy = Original.Duplicate(); FAmbisonicsSoundfieldSettings* Duplicate = static_cast<FAmbisonicsSoundfieldSettings*>(DuplicateProxy.Get()); ASSERT_THAT(IsNotNull(Duplicate)); ASSERT_THAT(AreEqual(Duplicate->Order, 5)); })
```

<a id="sym-813765"></a>

## TEST_METHOD::__anon2a8ac3590502

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 289 · function

```
TEST_METHOD::__anon2a8ac3590502()
```

Лямбда AST · строки 289–298

```
288 Захват лямбды — [this]
290 Объявляет — FAmbisonicsSoundfieldSettings Original;
291 Записывает в Original.Order значение 5
293 Объявляет — TUniquePtr<ISoundfieldEncodingSettingsProxy> DuplicateProxy = Original.Duplicate();
294 Объявляет — FAmbisonicsSoundfieldSettings* Duplicate = static_cast<FAmbisonicsSoundfieldSettings*>(DuplicateProxy.Get());
296 Вызывает ASSERT_THAT(IsNotNull(Duplicate))
297 Вызывает ASSERT_THAT(AreEqual(Duplicate->Order, 5))
```

<a id="sym-813766"></a>

## BEFORE_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 311 · function

```
BEFORE_EACH()
```

AST · строки 311–315

```
313 Записывает в Decoder значение MakeUnique<FSoundFieldDecoder>()
314 Записывает в Encoder значение MakeUnique<FSoundFieldEncoder>()
```

<a id="sym-813767"></a>

## AFTER_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 317 · function

```
AFTER_EACH()
```

AST · строки 317–321

```
319 Вызывает Decoder.Reset()
320 Вызывает Encoder.Reset()
```

<a id="sym-813768"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 323 · function

```
TEST_METHOD(EmptyInput_ProducesSilence)
```

AST · строки 323–345

```
325 Вызывает TestCommandBuilder.Do([this]() { FAmbisonicsSoundfieldBuffer Input; Input.NumChannels = 0; TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 2; OutputPositions.ChannelPositions = &Positions; const int32 NumFrames = 128; Audio::FAlignedFloatBuffer OutputData; OutputData.AddZeroed(NumFrames * 2); // Put non-zero data to verify it gets zeroed OutputData[0] = 1.0f; Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData); ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(OutputData))); })
```

<a id="sym-813769"></a>

## TEST_METHOD::__anon2a8ac3590602

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 326 · function

```
TEST_METHOD::__anon2a8ac3590602()
```

Лямбда AST · строки 326–344

```
325 Захват лямбды — [this]
327 Объявляет — FAmbisonicsSoundfieldBuffer Input;
328 Записывает в Input.NumChannels значение 0
330 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions();
331 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
332 Записывает в OutputPositions.NumChannels значение 2
333 Записывает в OutputPositions.ChannelPositions значение &Positions
335 Объявляет — const int32 NumFrames = 128;
336 Объявляет — Audio::FAlignedFloatBuffer OutputData;
337 Вызывает OutputData.AddZeroed(NumFrames * 2)
339 Записывает в OutputData[0] значение 1.0f
341 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData)
343 Вызывает ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(OutputData)))
```

<a id="sym-813770"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 347 · function

```
TEST_METHOD(FoaOmniInput_ProducesNonZeroOutputOnAllSpeakers)
```

AST · строки 347–373

```
349 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer Input; SoundFieldTestHelpers::FillFoaOmni(Input, NumFrames, 1.0f); TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 2; OutputPositions.ChannelPositions = &Positions; Audio::FAlignedFloatBuffer OutputData; OutputData.AddZeroed(NumFrames * 2); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData); // An omnidirectional source should produce energy in both speakers TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 2); ASSERT_THAT(IsTrue(ChannelRMS[0] > 0.01f)); ASSERT_THAT(IsTrue(ChannelRMS[1] > 0.01f)); // For an omni source (symmetric W-only), both speakers should have similar energy ASSERT_THAT(IsNear(ChannelRMS[0], ChannelRMS[1], 0.05f)); })
```

<a id="sym-813771"></a>

## TEST_METHOD::__anon2a8ac3590702

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 350 · function

```
TEST_METHOD::__anon2a8ac3590702()
```

Лямбда AST · строки 350–372

```
349 Захват лямбды — [this]
351 Объявляет — const int32 NumFrames = 256;
352 Объявляет — FAmbisonicsSoundfieldBuffer Input;
353 Вызывает SoundFieldTestHelpers::FillFoaOmni(Input, NumFrames, 1.0f)
355 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions();
356 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
357 Записывает в OutputPositions.NumChannels значение 2
358 Записывает в OutputPositions.ChannelPositions значение &Positions
360 Объявляет — Audio::FAlignedFloatBuffer OutputData;
361 Вызывает OutputData.AddZeroed(NumFrames * 2)
363 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData)
366 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 2);
367 Вызывает ASSERT_THAT(IsTrue(ChannelRMS[0] > 0.01f))
368 Вызывает ASSERT_THAT(IsTrue(ChannelRMS[1] > 0.01f))
371 Вызывает ASSERT_THAT(IsNear(ChannelRMS[0], ChannelRMS[1], 0.05f))
```

<a id="sym-813772"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 375 · function

```
TEST_METHOD(FoaOmniInput_QuadDecode_ProducesSymmetricOutput)
```

AST · строки 375–404

```
377 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer Input; SoundFieldTestHelpers::FillFoaOmni(Input, NumFrames, 1.0f); TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 4; OutputPositions.ChannelPositions = &Positions; Audio::FAlignedFloatBuffer OutputData; OutputData.AddZeroed(NumFrames * 4); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData); // All 4 speakers should have similar energy for an omnidirectional source TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 4); for (int32 Ch = 0; Ch < 4; ++Ch) { ASSERT_THAT(IsTrue(ChannelRMS[Ch] > 0.01f)); } // Front L/R should be similar, Back L/R should be similar ASSERT_THAT(IsNear(ChannelRMS[0], ChannelRMS[1], 0.05f)); ASSERT_THAT(IsNear(ChannelRMS[2], ChannelRMS[3], 0.05f)); })
```

<a id="sym-813773"></a>

## TEST_METHOD::__anon2a8ac3590802

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 378 · function

```
TEST_METHOD::__anon2a8ac3590802()
```

Лямбда AST · строки 378–403

```
377 Захват лямбды — [this]
379 Объявляет — const int32 NumFrames = 256;
380 Объявляет — FAmbisonicsSoundfieldBuffer Input;
381 Вызывает SoundFieldTestHelpers::FillFoaOmni(Input, NumFrames, 1.0f)
383 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions();
384 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
385 Записывает в OutputPositions.NumChannels значение 4
386 Записывает в OutputPositions.ChannelPositions значение &Positions
388 Объявляет — Audio::FAlignedFloatBuffer OutputData;
389 Вызывает OutputData.AddZeroed(NumFrames * 4)
391 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData)
394 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 4);
395 Цикл — for (int32 Ch = 0; Ch < 4; ++Ch)
397   Вызывает ASSERT_THAT(IsTrue(ChannelRMS[Ch] > 0.01f))
401 Вызывает ASSERT_THAT(IsNear(ChannelRMS[0], ChannelRMS[1], 0.05f))
402 Вызывает ASSERT_THAT(IsNear(ChannelRMS[2], ChannelRMS[3], 0.05f))
```

<a id="sym-813774"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 406 · function

```
TEST_METHOD(FoaDirectionalFront_QuadDecode_FrontSpeakersLouder)
```

AST · строки 406–433

```
408 Вызывает TestCommandBuilder.Do([this]() { // Encode a front-only source through the engine's encoder so that the // ambisonics buffer uses the same coordinate conventions as the decoder. const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer Input; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input); TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 4; OutputPositions.ChannelPositions = &Positions; Audio::FAlignedFloatBuffer OutputData; OutputData.AddZeroed(NumFrames * 4); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData); TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 4); const float FrontEnergy = ChannelRMS[0] + ChannelRMS[1]; const float BackEnergy = ChannelRMS[2] + ChannelRMS[3]; // Front speakers should receive more energy for a front-facing source ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy)); })
```

<a id="sym-813775"></a>

## TEST_METHOD::__anon2a8ac3590902

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 409 · function

```
TEST_METHOD::__anon2a8ac3590902()
```

Лямбда AST · строки 409–432

```
408 Захват лямбды — [this]
412 Объявляет — const int32 NumFrames = 256;
413 Объявляет — FAmbisonicsSoundfieldBuffer Input;
414 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input)
416 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions();
417 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
418 Записывает в OutputPositions.NumChannels значение 4
419 Записывает в OutputPositions.ChannelPositions значение &Positions
421 Объявляет — Audio::FAlignedFloatBuffer OutputData;
422 Вызывает OutputData.AddZeroed(NumFrames * 4)
424 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData)
426 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 4);
427 Объявляет — const float FrontEnergy = ChannelRMS[0] + ChannelRMS[1];
428 Объявляет — const float BackEnergy = ChannelRMS[2] + ChannelRMS[3];
431 Вызывает ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy))
```

<a id="sym-813776"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 435 · function

```
TEST_METHOD(FoaDirectionalLeft_StereoDecode_LeftSpeakerLouder)
```

AST · строки 435–460

```
437 Вызывает TestCommandBuilder.Do([this]() { // Encode a left-only stereo signal so the ambisonics buffer // correctly represents a source at the left speaker position. const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer Input; SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input); TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 2; OutputPositions.ChannelPositions = &Positions; Audio::FAlignedFloatBuffer OutputData; OutputData.AddZeroed(NumFrames * 2); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData); TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 2); // Left speaker (index 0) should be louder for a left-side source ASSERT_THAT(IsTrue(ChannelRMS[0] > ChannelRMS[1])); })
```

<a id="sym-813777"></a>

## TEST_METHOD::__anon2a8ac3590a02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 438 · function

```
TEST_METHOD::__anon2a8ac3590a02()
```

Лямбда AST · строки 438–459

```
437 Захват лямбды — [this]
441 Объявляет — const int32 NumFrames = 256;
442 Объявляет — FAmbisonicsSoundfieldBuffer Input;
443 Вызывает SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input)
445 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions();
446 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
447 Записывает в OutputPositions.NumChannels значение 2
448 Записывает в OutputPositions.ChannelPositions значение &Positions
450 Объявляет — Audio::FAlignedFloatBuffer OutputData;
451 Вызывает OutputData.AddZeroed(NumFrames * 2)
453 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData)
455 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 2);
458 Вызывает ASSERT_THAT(IsTrue(ChannelRMS[0] > ChannelRMS[1]))
```

<a id="sym-813778"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 462 · function

```
TEST_METHOD(FoaDirectionalRight_StereoDecode_RightSpeakerLouder)
```

AST · строки 462–487

```
464 Вызывает TestCommandBuilder.Do([this]() { // Encode a right-only stereo signal so the ambisonics buffer // correctly represents a source at the right speaker position. const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer Input; SoundFieldTestHelpers::EncodeRightOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input); TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 2; OutputPositions.ChannelPositions = &Positions; Audio::FAlignedFloatBuffer OutputData; OutputData.AddZeroed(NumFrames * 2); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData); TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 2); // Right speaker (index 1) should be louder for a right-side source ASSERT_THAT(IsTrue(ChannelRMS[1] > ChannelRMS[0])); })
```

<a id="sym-813779"></a>

## TEST_METHOD::__anon2a8ac3590b02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 465 · function

```
TEST_METHOD::__anon2a8ac3590b02()
```

Лямбда AST · строки 465–486

```
464 Захват лямбды — [this]
468 Объявляет — const int32 NumFrames = 256;
469 Объявляет — FAmbisonicsSoundfieldBuffer Input;
470 Вызывает SoundFieldTestHelpers::EncodeRightOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input)
472 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions();
473 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
474 Записывает в OutputPositions.NumChannels значение 2
475 Записывает в OutputPositions.ChannelPositions значение &Positions
477 Объявляет — Audio::FAlignedFloatBuffer OutputData;
478 Вызывает OutputData.AddZeroed(NumFrames * 2)
480 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData)
482 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 2);
485 Вызывает ASSERT_THAT(IsTrue(ChannelRMS[1] > ChannelRMS[0]))
```

<a id="sym-813780"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 489 · function

```
TEST_METHOD(FoaDirectionalRear_QuadDecode_BackSpeakersLouder)
```

AST · строки 489–515

```
491 Вызывает TestCommandBuilder.Do([this]() { // Encode a rear-only source through the engine's encoder. const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer Input; SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input); TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 4; OutputPositions.ChannelPositions = &Positions; Audio::FAlignedFloatBuffer OutputData; OutputData.AddZeroed(NumFrames * 4); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData); TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 4); const float FrontEnergy = ChannelRMS[0] + ChannelRMS[1]; const float BackEnergy = ChannelRMS[2] + ChannelRMS[3]; // Rear speakers should receive more energy for a rear source ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy)); })
```

<a id="sym-813781"></a>

## TEST_METHOD::__anon2a8ac3590c02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 492 · function

```
TEST_METHOD::__anon2a8ac3590c02()
```

Лямбда AST · строки 492–514

```
491 Захват лямбды — [this]
494 Объявляет — const int32 NumFrames = 256;
495 Объявляет — FAmbisonicsSoundfieldBuffer Input;
496 Вызывает SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 1, NumFrames, 440.f, 48000.f, Input)
498 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions();
499 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
500 Записывает в OutputPositions.NumChannels значение 4
501 Записывает в OutputPositions.ChannelPositions значение &Positions
503 Объявляет — Audio::FAlignedFloatBuffer OutputData;
504 Вызывает OutputData.AddZeroed(NumFrames * 4)
506 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OutputData)
508 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OutputData, 4);
509 Объявляет — const float FrontEnergy = ChannelRMS[0] + ChannelRMS[1];
510 Объявляет — const float BackEnergy = ChannelRMS[2] + ChannelRMS[3];
513 Вызывает ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy))
```

<a id="sym-813782"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 524 · function

```
TEST_METHOD(FoaRotationInPlace_PreservesTotalEnergy)
```

AST · строки 524–554

```
526 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; const int32 NumChannels = 4; // FOA Audio::FAlignedFloatBuffer Buffer; Buffer.AddZeroed(NumFrames * NumChannels); float* Data = Buffer.GetData(); // Fill with a known FOA signal: W=1, Y=0.5, Z=0.3, X=0.7 for (int32 Frame = 0; Frame < NumFrames; ++Frame) { Data[Frame * 4 + 0] = 1.0f; Data[Frame * 4 + 1] = 0.5f; Data[Frame * 4 + 2] = 0.3f; Data[Frame * 4 + 3] = 0.7f; } const float EnergyBefore = SoundFieldTestHelpers::ComputeRMS(Buffer); // Apply a 90-degree yaw rotation FSoundFieldDecoder::FoaRotationInPlace(Buffer, 0.f, 0.f, 90.f); const float EnergyAfter = SoundFieldTestHelpers::ComputeRMS(Buffer); // Rotation should preserve total energy (within tolerance for floating point) ASSERT_THAT(IsNear(EnergyBefore, EnergyAfter, 0.01f)); })
```

<a id="sym-813783"></a>

## TEST_METHOD::__anon2a8ac3590d02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 527 · function

```
TEST_METHOD::__anon2a8ac3590d02()
```

Лямбда AST · строки 527–553

```
526 Захват лямбды — [this]
528 Объявляет — const int32 NumFrames = 128;
529 Объявляет — const int32 NumChannels = 4;
531 Объявляет — Audio::FAlignedFloatBuffer Buffer;
532 Вызывает Buffer.AddZeroed(NumFrames * NumChannels)
533 Объявляет — float* Data = Buffer.GetData();
536 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
538   Записывает в Data[Frame * 4 + 0] значение 1.0f
539   Записывает в Data[Frame * 4 + 1] значение 0.5f
540   Записывает в Data[Frame * 4 + 2] значение 0.3f
541   Записывает в Data[Frame * 4 + 3] значение 0.7f
544 Объявляет — const float EnergyBefore = SoundFieldTestHelpers::ComputeRMS(Buffer);
547 Вызывает FSoundFieldDecoder::FoaRotationInPlace(Buffer, 0.f, 0.f, 90.f)
549 Объявляет — const float EnergyAfter = SoundFieldTestHelpers::ComputeRMS(Buffer);
552 Вызывает ASSERT_THAT(IsNear(EnergyBefore, EnergyAfter, 0.01f))
```

<a id="sym-813784"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 556 · function

```
TEST_METHOD(FoaRotationInPlace_WChannelPreservedUnderRotation)
```

AST · строки 556–584

```
558 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; const int32 NumChannels = 4; Audio::FAlignedFloatBuffer Buffer; Buffer.AddZeroed(NumFrames * NumChannels); float* Data = Buffer.GetData(); // W-only signal (omnidirectional). Under any rotation, the W channel // of a proper FOA rotation matrix should remain unchanged (it's the // zeroth-order spherical harmonic which is rotation-invariant). for (int32 Frame = 0; Frame < NumFrames; ++Frame) { Data[Frame * 4 + 0] = 0.75f; // W } FSoundFieldDecoder::FoaRotationInPlace(Buffer, 45.f, 30.f, 60.f); // W channel should be preserved const float* RotatedData = Buffer.GetData(); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { ASSERT_THAT(IsNear(RotatedData[Frame * 4 + 0], 0.75f, 0.01f)); } })
```

<a id="sym-813785"></a>

## TEST_METHOD::__anon2a8ac3590e02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 559 · function

```
TEST_METHOD::__anon2a8ac3590e02()
```

Лямбда AST · строки 559–583

```
558 Захват лямбды — [this]
560 Объявляет — const int32 NumFrames = 128;
561 Объявляет — const int32 NumChannels = 4;
563 Объявляет — Audio::FAlignedFloatBuffer Buffer;
564 Вызывает Buffer.AddZeroed(NumFrames * NumChannels)
565 Объявляет — float* Data = Buffer.GetData();
570 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
572   Записывает в Data[Frame * 4 + 0] значение 0.75f
575 Вызывает FSoundFieldDecoder::FoaRotationInPlace(Buffer, 45.f, 30.f, 60.f)
578 Объявляет — const float* RotatedData = Buffer.GetData();
579 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
581   Вызывает ASSERT_THAT(IsNear(RotatedData[Frame * 4 + 0], 0.75f, 0.01f))
```

<a id="sym-813786"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 586 · function

```
TEST_METHOD(FoaRotationInPlace_DirectionalSignal_ShiftsYXChannels)
```

AST · строки 586–637

```
588 Вызывает TestCommandBuilder.Do([this]() { // A pure X-channel signal (front-facing) rotated 90 degrees yaw // should shift energy from X into Y (or vice versa). const int32 NumFrames = 128; const int32 NumChannels = 4; Audio::FAlignedFloatBuffer Buffer; Buffer.AddZeroed(NumFrames * NumChannels); float* Data = Buffer.GetData(); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { Data[Frame * 4 + 0] = 0.f; // W Data[Frame * 4 + 1] = 0.f; // Y Data[Frame * 4 + 2] = 0.f; // Z Data[Frame * 4 + 3] = 1.0f; // X (front) } // Extract X-channel RMS before rotation Audio::FAlignedFloatBuffer XChannelBefore; XChannelBefore.SetNumUninitialized(NumFrames); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { XChannelBefore[Frame] = Data[Frame * 4 + 3]; } float XRmsBefore = SoundFieldTestHelpers::ComputeRMS(XChannelBefore); FSoundFieldDecoder::FoaRotationInPlace(Buffer, 0.f, 0.f, 90.f); // After rotation, the X channel should have less energy (it moved) Audio::FAlignedFloatBuffer XChannelAfter; XChannelAfter.SetNumUninitialized(NumFrames); Audio::FAlignedFloatBuffer YChannelAfter; YChannelAfter.SetNumUninitialized(NumFrames); const float* RotatedData = Buffer.GetData(); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { YChannelAfter[Frame] = RotatedData[Frame * 4 + 1]; XChannelAfter[Frame] = RotatedData[Frame * 4 + 3]; } float XRmsAfter = SoundFieldTestHelpers::ComputeRMS(XChannelAfter); float YRmsAfter = SoundFieldTestHelpers::ComputeRMS(YChannelAfter); // Energy should have transferred from X to Y ASSERT_THAT(IsTrue(XRmsAfter < XRmsBefore)); ASSERT_THAT(IsTrue(YRmsAfter > 0.1f)); })
```

<a id="sym-813787"></a>

## TEST_METHOD::__anon2a8ac3590f02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 589 · function

```
TEST_METHOD::__anon2a8ac3590f02()
```

Лямбда AST · строки 589–636

```
588 Захват лямбды — [this]
592 Объявляет — const int32 NumFrames = 128;
593 Объявляет — const int32 NumChannels = 4;
595 Объявляет — Audio::FAlignedFloatBuffer Buffer;
596 Вызывает Buffer.AddZeroed(NumFrames * NumChannels)
597 Объявляет — float* Data = Buffer.GetData();
599 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
601   Записывает в Data[Frame * 4 + 0] значение 0.f
602   Записывает в Data[Frame * 4 + 1] значение 0.f
603   Записывает в Data[Frame * 4 + 2] значение 0.f
604   Записывает в Data[Frame * 4 + 3] значение 1.0f
608 Объявляет — Audio::FAlignedFloatBuffer XChannelBefore;
609 Вызывает XChannelBefore.SetNumUninitialized(NumFrames)
610 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
612   Записывает в XChannelBefore[Frame] значение Data[Frame * 4 + 3]
614 Объявляет — float XRmsBefore = SoundFieldTestHelpers::ComputeRMS(XChannelBefore);
616 Вызывает FSoundFieldDecoder::FoaRotationInPlace(Buffer, 0.f, 0.f, 90.f)
619 Объявляет — Audio::FAlignedFloatBuffer XChannelAfter;
620 Вызывает XChannelAfter.SetNumUninitialized(NumFrames)
621 Объявляет — Audio::FAlignedFloatBuffer YChannelAfter;
622 Вызывает YChannelAfter.SetNumUninitialized(NumFrames)
623 Объявляет — const float* RotatedData = Buffer.GetData();
624 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
626   Записывает в YChannelAfter[Frame] значение RotatedData[Frame * 4 + 1]
627   Записывает в XChannelAfter[Frame] значение RotatedData[Frame * 4 + 3]
630 Объявляет — float XRmsAfter = SoundFieldTestHelpers::ComputeRMS(XChannelAfter);
631 Объявляет — float YRmsAfter = SoundFieldTestHelpers::ComputeRMS(YChannelAfter);
634 Вызывает ASSERT_THAT(IsTrue(XRmsAfter < XRmsBefore))
635 Вызывает ASSERT_THAT(IsTrue(YRmsAfter > 0.1f))
```

<a id="sym-813788"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 639 · function

```
TEST_METHOD(RotateFirstOrderAmbisonicsBed_PreservesEnergy)
```

AST · строки 639–673

```
641 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; FAmbisonicsSoundfieldBuffer Input; Input.NumChannels = 4; Input.AudioBuffer.AddZeroed(NumFrames * 4); Input.Rotation = FQuat::Identity; Input.PreviousRotation = FQuat::Identity; float* InData = Input.AudioBuffer.GetData(); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { InData[Frame * 4 + 0] = 1.0f; // W InData[Frame * 4 + 1] = 0.5f; // Y InData[Frame * 4 + 2] = 0.0f; // Z InData[Frame * 4 + 3] = 0.5f; // X } FAmbisonicsSoundfieldBuffer Output; Output.NumChannels = 4; Output.AudioBuffer.AddZeroed(NumFrames * 4); const float EnergyBefore = SoundFieldTestHelpers::ComputeRMS(Input.AudioBuffer); // Rotate by 45 degrees yaw (same rotation for prev and dest = no interpolation) FQuat Rotation = FQuat(FVector::UpVector, FMath::DegreesToRadians(45.f)); FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(Input, Output, Rotation, Rotation); const float EnergyAfter = SoundFieldTestHelpers::ComputeRMS(Output.AudioBuffer); ASSERT_THAT(IsNear(EnergyBefore, EnergyAfter, 0.02f)); })
```

<a id="sym-813789"></a>

## TEST_METHOD::__anon2a8ac3591002

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 642 · function

```
TEST_METHOD::__anon2a8ac3591002()
```

Лямбда AST · строки 642–672

```
641 Захват лямбды — [this]
643 Объявляет — const int32 NumFrames = 128;
644 Объявляет — FAmbisonicsSoundfieldBuffer Input;
645 Записывает в Input.NumChannels значение 4
646 Вызывает Input.AudioBuffer.AddZeroed(NumFrames * 4)
647 Записывает в Input.Rotation значение FQuat::Identity
648 Записывает в Input.PreviousRotation значение FQuat::Identity
650 Объявляет — float* InData = Input.AudioBuffer.GetData();
651 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
653   Записывает в InData[Frame * 4 + 0] значение 1.0f
654   Записывает в InData[Frame * 4 + 1] значение 0.5f
655   Записывает в InData[Frame * 4 + 2] значение 0.0f
656   Записывает в InData[Frame * 4 + 3] значение 0.5f
659 Объявляет — FAmbisonicsSoundfieldBuffer Output;
660 Записывает в Output.NumChannels значение 4
661 Вызывает Output.AudioBuffer.AddZeroed(NumFrames * 4)
663 Объявляет — const float EnergyBefore = SoundFieldTestHelpers::ComputeRMS(Input.AudioBuffer);
666 Объявляет — FQuat Rotation = FQuat(FVector::UpVector, FMath::DegreesToRadians(45.f));
667 Вызывает FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(Input, Output, Rotation, Rotation)
669 Объявляет — const float EnergyAfter = SoundFieldTestHelpers::ComputeRMS(Output.AudioBuffer);
671 Вызывает ASSERT_THAT(IsNear(EnergyBefore, EnergyAfter, 0.02f))
```

<a id="sym-813790"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 675 · function

```
TEST_METHOD(RotateFirstOrderAmbisonicsBed_IdentityRotation_PreservesSignal)
```

AST · строки 675–709

```
677 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 64; FAmbisonicsSoundfieldBuffer Input; Input.NumChannels = 4; Input.AudioBuffer.AddZeroed(NumFrames * 4); float* InData = Input.AudioBuffer.GetData(); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { InData[Frame * 4 + 0] = 1.0f; InData[Frame * 4 + 1] = 0.3f; InData[Frame * 4 + 2] = 0.2f; InData[Frame * 4 + 3] = 0.8f; } FAmbisonicsSoundfieldBuffer Output; Output.NumChannels = 4; Output.AudioBuffer.AddZeroed(NumFrames * 4); // Identity rotation should preserve the signal exactly FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(Input, Output, FQuat::Identity, FQuat::Identity); const float* OutData = Output.AudioBuffer.GetData(); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { ASSERT_THAT(IsNear(OutData[Frame * 4 + 0], InData[Frame * 4 + 0], 0.01f)); ASSERT_THAT(IsNear(OutData[Frame * 4 + 1], InData[Frame * 4 + 1], 0.01f)); ASSERT_THAT(IsNear(OutData[Frame * 4 + 2], InData[Frame * 4 + 2], 0.01f)); ASSERT_THAT(IsNear(OutData[Frame * 4 + 3], InData[Frame * 4 + 3], 0.01f)); } })
```

<a id="sym-813791"></a>

## TEST_METHOD::__anon2a8ac3591102

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 678 · function

```
TEST_METHOD::__anon2a8ac3591102()
```

Лямбда AST · строки 678–708

```
677 Захват лямбды — [this]
679 Объявляет — const int32 NumFrames = 64;
680 Объявляет — FAmbisonicsSoundfieldBuffer Input;
681 Записывает в Input.NumChannels значение 4
682 Вызывает Input.AudioBuffer.AddZeroed(NumFrames * 4)
684 Объявляет — float* InData = Input.AudioBuffer.GetData();
685 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
687   Записывает в InData[Frame * 4 + 0] значение 1.0f
688   Записывает в InData[Frame * 4 + 1] значение 0.3f
689   Записывает в InData[Frame * 4 + 2] значение 0.2f
690   Записывает в InData[Frame * 4 + 3] значение 0.8f
693 Объявляет — FAmbisonicsSoundfieldBuffer Output;
694 Записывает в Output.NumChannels значение 4
695 Вызывает Output.AudioBuffer.AddZeroed(NumFrames * 4)
698 Вызывает FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(Input, Output, FQuat::Identity, FQuat::Identity)
700 Объявляет — const float* OutData = Output.AudioBuffer.GetData();
701 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
703   Вызывает ASSERT_THAT(IsNear(OutData[Frame * 4 + 0], InData[Frame * 4 + 0], 0.01f))
704   Вызывает ASSERT_THAT(IsNear(OutData[Frame * 4 + 1], InData[Frame * 4 + 1], 0.01f))
705   Вызывает ASSERT_THAT(IsNear(OutData[Frame * 4 + 2], InData[Frame * 4 + 2], 0.01f))
706   Вызывает ASSERT_THAT(IsNear(OutData[Frame * 4 + 3], InData[Frame * 4 + 3], 0.01f))
```

<a id="sym-813792"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 711 · function

```
TEST_METHOD(RotateFirstOrderAmbisonicsBed_DirectionalSource_RotationShiftsDecodeBalance)
```

AST · строки 711–761

```
713 Вызывает TestCommandBuilder.Do([this]() { // Encode a front source using the engine's encoder, rotate the bed // 180 degrees, then decode. The energy should shift from front to rear. const int32 NumFrames = 256; // Use encoder to create a properly-encoded front source FSoundFieldEncoder LocalEncoder; FAmbisonicsSoundfieldBuffer Input; SoundFieldTestHelpers::EncodeFrontOnly(LocalEncoder, 1, NumFrames, 440.f, 48000.f, Input); // Rotate 180 degrees (should flip front to back) FAmbisonicsSoundfieldBuffer Rotated; Rotated.NumChannels = 4; Rotated.AudioBuffer.AddZeroed(NumFrames * 4); FQuat Rotation180 = FQuat(FVector::UpVector, FMath::DegreesToRadians(180.f)); FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(Input, Rotated, Rotation180, Rotation180); // Decode both original and rotated to quad FSoundFieldDecoder DecoderA; FSoundFieldDecoder DecoderB; TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions(); FSoundfieldSpeakerPositionalData OutputPositions; OutputPositions.NumChannels = 4; OutputPositions.ChannelPositions = &Positions; Audio::FAlignedFloatBuffer OriginalOutput; OriginalOutput.AddZeroed(NumFrames * 4); DecoderA.DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OriginalOutput); Audio::FAlignedFloatBuffer RotatedOutput; RotatedOutput.AddZeroed(NumFrames * 4); DecoderB.DecodeAudioDirectlyToDeviceOutputPositions(Rotated, OutputPositions, RotatedOutput); TArray<float> OrigRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OriginalOutput, 4); TArray<float> RotRMS = SoundFieldTestHelpers::ComputePerChannelRMS(RotatedOutput, 4); const float OrigFront = OrigRMS[0] + OrigRMS[1]; const float OrigBack = OrigRMS[2] + OrigRMS[3]; const float RotFront = RotRMS[0] + RotRMS[1]; const float RotBack = RotRMS[2] + RotRMS[3]; // Original: front > back. After 180 rotation: back > front ASSERT_THAT(IsTrue(OrigFront > OrigBack)); ASSERT_THAT(IsTrue(RotBack > RotFront)); })
```

<a id="sym-813793"></a>

## TEST_METHOD::__anon2a8ac3591202

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 714 · function

```
TEST_METHOD::__anon2a8ac3591202()
```

Лямбда AST · строки 714–760

```
713 Захват лямбды — [this]
717 Объявляет — const int32 NumFrames = 256;
720 Объявляет — FSoundFieldEncoder LocalEncoder;
721 Объявляет — FAmbisonicsSoundfieldBuffer Input;
722 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(LocalEncoder, 1, NumFrames, 440.f, 48000.f, Input)
725 Объявляет — FAmbisonicsSoundfieldBuffer Rotated;
726 Записывает в Rotated.NumChannels значение 4
727 Вызывает Rotated.AudioBuffer.AddZeroed(NumFrames * 4)
729 Объявляет — FQuat Rotation180 = FQuat(FVector::UpVector, FMath::DegreesToRadians(180.f));
730 Вызывает FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(Input, Rotated, Rotation180, Rotation180)
733 Объявляет — FSoundFieldDecoder DecoderA;
734 Объявляет — FSoundFieldDecoder DecoderB;
736 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions();
737 Объявляет — FSoundfieldSpeakerPositionalData OutputPositions;
738 Записывает в OutputPositions.NumChannels значение 4
739 Записывает в OutputPositions.ChannelPositions значение &Positions
741 Объявляет — Audio::FAlignedFloatBuffer OriginalOutput;
742 Вызывает OriginalOutput.AddZeroed(NumFrames * 4)
743 Вызывает DecoderA.DecodeAudioDirectlyToDeviceOutputPositions(Input, OutputPositions, OriginalOutput)
745 Объявляет — Audio::FAlignedFloatBuffer RotatedOutput;
746 Вызывает RotatedOutput.AddZeroed(NumFrames * 4)
747 Вызывает DecoderB.DecodeAudioDirectlyToDeviceOutputPositions(Rotated, OutputPositions, RotatedOutput)
749 Объявляет — TArray<float> OrigRMS = SoundFieldTestHelpers::ComputePerChannelRMS(OriginalOutput, 4);
750 Объявляет — TArray<float> RotRMS = SoundFieldTestHelpers::ComputePerChannelRMS(RotatedOutput, 4);
752 Объявляет — const float OrigFront = OrigRMS[0] + OrigRMS[1];
753 Объявляет — const float OrigBack = OrigRMS[2] + OrigRMS[3];
754 Объявляет — const float RotFront = RotRMS[0] + RotRMS[1];
755 Объявляет — const float RotBack = RotRMS[2] + RotRMS[3];
758 Вызывает ASSERT_THAT(IsTrue(OrigFront > OrigBack))
759 Вызывает ASSERT_THAT(IsTrue(RotBack > RotFront))
```

<a id="sym-813794"></a>

## BEFORE_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 772 · function

```
BEFORE_EACH()
```

AST · строки 772–775

```
774 Записывает в Encoder значение MakeUnique<FSoundFieldEncoder>()
```

<a id="sym-813795"></a>

## AFTER_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 777 · function

```
AFTER_EACH()
```

Передаёт управление Encoder.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 777–780

```
779 Вызывает Encoder.Reset()
```

<a id="sym-813796"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 782 · function

```
TEST_METHOD(EncodeMono_ProducesCorrectChannelCount)
```

AST · строки 782–814

```
784 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames); // Fill with a constant signal float* Data = InputData.GetData(); for (int32 i = 0; i < NumFrames; ++i) { Data[i] = 0.5f; } TArray<Audio::FChannelPositionInfo> Positions; Positions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f}); FSoundfieldSpeakerPositionalData InputPositions; InputPositions.NumChannels = 1; InputPositions.ChannelPositions = &Positions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 1; FAmbisonicsSoundfieldBuffer Output; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output); // FOA = (1+1)^2 = 4 channels ASSERT_THAT(AreEqual(Output.NumChannels, 4)); ASSERT_THAT(AreEqual(Output.AudioBuffer.Num(), NumFrames * 4)); })
```

<a id="sym-813797"></a>

## TEST_METHOD::__anon2a8ac3591302

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 785 · function

```
TEST_METHOD::__anon2a8ac3591302()
```

Лямбда AST · строки 785–813

```
784 Захват лямбды — [this]
786 Объявляет — const int32 NumFrames = 128;
787 Объявляет — Audio::FAlignedFloatBuffer InputData;
788 Вызывает InputData.AddZeroed(NumFrames)
791 Объявляет — float* Data = InputData.GetData();
792 Цикл — for (int32 i = 0; i < NumFrames; ++i)
794   Записывает в Data[i] значение 0.5f
797 Объявляет — TArray<Audio::FChannelPositionInfo> Positions;
798 Вызывает Positions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f})
800 Объявляет — FSoundfieldSpeakerPositionalData InputPositions;
801 Записывает в InputPositions.NumChannels значение 1
802 Записывает в InputPositions.ChannelPositions значение &Positions
804 Объявляет — FAmbisonicsSoundfieldSettings Settings;
805 Записывает в Settings.Order значение 1
807 Объявляет — FAmbisonicsSoundfieldBuffer Output;
808 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output)
811 Вызывает ASSERT_THAT(AreEqual(Output.NumChannels, 4))
812 Вызывает ASSERT_THAT(AreEqual(Output.AudioBuffer.Num(), NumFrames * 4))
```

<a id="sym-813798"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 816 · function

```
TEST_METHOD(EncodeMono_SecondOrder_ProducesNineChannels)
```

AST · строки 816–846

```
818 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 64; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames); float* Data = InputData.GetData(); for (int32 i = 0; i < NumFrames; ++i) { Data[i] = 1.0f; } TArray<Audio::FChannelPositionInfo> Positions; Positions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f}); FSoundfieldSpeakerPositionalData InputPositions; InputPositions.NumChannels = 1; InputPositions.ChannelPositions = &Positions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 2; FAmbisonicsSoundfieldBuffer Output; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output); // Second order = (2+1)^2 = 9 channels ASSERT_THAT(AreEqual(Output.NumChannels, 9)); ASSERT_THAT(AreEqual(Output.AudioBuffer.Num(), NumFrames * 9)); })
```

<a id="sym-813799"></a>

## TEST_METHOD::__anon2a8ac3591402

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 819 · function

```
TEST_METHOD::__anon2a8ac3591402()
```

Лямбда AST · строки 819–845

```
818 Захват лямбды — [this]
820 Объявляет — const int32 NumFrames = 64;
821 Объявляет — Audio::FAlignedFloatBuffer InputData;
822 Вызывает InputData.AddZeroed(NumFrames)
823 Объявляет — float* Data = InputData.GetData();
824 Цикл — for (int32 i = 0; i < NumFrames; ++i)
826   Записывает в Data[i] значение 1.0f
829 Объявляет — TArray<Audio::FChannelPositionInfo> Positions;
830 Вызывает Positions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f})
832 Объявляет — FSoundfieldSpeakerPositionalData InputPositions;
833 Записывает в InputPositions.NumChannels значение 1
834 Записывает в InputPositions.ChannelPositions значение &Positions
836 Объявляет — FAmbisonicsSoundfieldSettings Settings;
837 Записывает в Settings.Order значение 2
839 Объявляет — FAmbisonicsSoundfieldBuffer Output;
840 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output)
843 Вызывает ASSERT_THAT(AreEqual(Output.NumChannels, 9))
844 Вызывает ASSERT_THAT(AreEqual(Output.AudioBuffer.Num(), NumFrames * 9))
```

<a id="sym-813800"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 848 · function

```
TEST_METHOD(EncodeMono_ProducesNonZeroOutput)
```

AST · строки 848–877

```
850 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames); float* Data = InputData.GetData(); for (int32 i = 0; i < NumFrames; ++i) { Data[i] = 1.0f; } TArray<Audio::FChannelPositionInfo> Positions; Positions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f}); FSoundfieldSpeakerPositionalData InputPositions; InputPositions.NumChannels = 1; InputPositions.ChannelPositions = &Positions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 1; FAmbisonicsSoundfieldBuffer Output; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output); float RMS = SoundFieldTestHelpers::ComputeRMS(Output.AudioBuffer); ASSERT_THAT(IsTrue(RMS > 0.01f)); })
```

<a id="sym-813801"></a>

## TEST_METHOD::__anon2a8ac3591502

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 851 · function

```
TEST_METHOD::__anon2a8ac3591502()
```

Лямбда AST · строки 851–876

```
850 Захват лямбды — [this]
852 Объявляет — const int32 NumFrames = 128;
853 Объявляет — Audio::FAlignedFloatBuffer InputData;
854 Вызывает InputData.AddZeroed(NumFrames)
855 Объявляет — float* Data = InputData.GetData();
856 Цикл — for (int32 i = 0; i < NumFrames; ++i)
858   Записывает в Data[i] значение 1.0f
861 Объявляет — TArray<Audio::FChannelPositionInfo> Positions;
862 Вызывает Positions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f})
864 Объявляет — FSoundfieldSpeakerPositionalData InputPositions;
865 Записывает в InputPositions.NumChannels значение 1
866 Записывает в InputPositions.ChannelPositions значение &Positions
868 Объявляет — FAmbisonicsSoundfieldSettings Settings;
869 Записывает в Settings.Order значение 1
871 Объявляет — FAmbisonicsSoundfieldBuffer Output;
872 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output)
874 Объявляет — float RMS = SoundFieldTestHelpers::ComputeRMS(Output.AudioBuffer);
875 Вызывает ASSERT_THAT(IsTrue(RMS > 0.01f))
```

<a id="sym-813802"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 879 · function

```
TEST_METHOD(EncodeStereo_ProducesNonZeroOutput)
```

AST · строки 879–913

```
881 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; const int32 NumInputChannels = 2; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames * NumInputChannels); float* Data = InputData.GetData(); // Stereo sine: L=sin, R=cos for (int32 Frame = 0; Frame < NumFrames; ++Frame) { const float Phase = UE_TWO_PI * 440.f * Frame / 48000.f; Data[Frame * 2 + 0] = FMath::Sin(Phase); Data[Frame * 2 + 1] = FMath::Cos(Phase); } TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData InputPositions; InputPositions.NumChannels = NumInputChannels; InputPositions.ChannelPositions = &Positions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 1; FAmbisonicsSoundfieldBuffer Output; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output); ASSERT_THAT(AreEqual(Output.NumChannels, 4)); float RMS = SoundFieldTestHelpers::ComputeRMS(Output.AudioBuffer); ASSERT_THAT(IsTrue(RMS > 0.01f)); })
```

<a id="sym-813803"></a>

## TEST_METHOD::__anon2a8ac3591602

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 882 · function

```
TEST_METHOD::__anon2a8ac3591602()
```

Лямбда AST · строки 882–912

```
881 Захват лямбды — [this]
883 Объявляет — const int32 NumFrames = 128;
884 Объявляет — const int32 NumInputChannels = 2;
885 Объявляет — Audio::FAlignedFloatBuffer InputData;
886 Вызывает InputData.AddZeroed(NumFrames * NumInputChannels)
887 Объявляет — float* Data = InputData.GetData();
890 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
892   Объявляет — const float Phase = UE_TWO_PI * 440.f * Frame / 48000.f;
893   Записывает в Data[Frame * 2 + 0] значение FMath::Sin(Phase)
894   Записывает в Data[Frame * 2 + 1] значение FMath::Cos(Phase)
897 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions();
899 Объявляет — FSoundfieldSpeakerPositionalData InputPositions;
900 Записывает в InputPositions.NumChannels значение NumInputChannels
901 Записывает в InputPositions.ChannelPositions значение &Positions
903 Объявляет — FAmbisonicsSoundfieldSettings Settings;
904 Записывает в Settings.Order значение 1
906 Объявляет — FAmbisonicsSoundfieldBuffer Output;
907 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output)
909 Вызывает ASSERT_THAT(AreEqual(Output.NumChannels, 4))
910 Объявляет — float RMS = SoundFieldTestHelpers::ComputeRMS(Output.AudioBuffer);
911 Вызывает ASSERT_THAT(IsTrue(RMS > 0.01f))
```

<a id="sym-813804"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 915 · function

```
TEST_METHOD(EncodeStereo_ProducesDirectionalContent)
```

AST · строки 915–955

```
917 Вызывает TestCommandBuilder.Do([this]() { // Encode a left-only stereo signal and verify the ambisonics output // has both omnidirectional and directional content. const int32 NumFrames = 256; const int32 NumInputChannels = 2; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames * NumInputChannels); float* Data = InputData.GetData(); // Left channel only for (int32 Frame = 0; Frame < NumFrames; ++Frame) { Data[Frame * 2 + 0] = 1.0f; // Left Data[Frame * 2 + 1] = 0.0f; // Right (silent) } TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData InputPositions; InputPositions.NumChannels = NumInputChannels; InputPositions.ChannelPositions = &Positions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 1; FAmbisonicsSoundfieldBuffer Output; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output); // Extract per-ambi-channel energy TArray<float> AmbiRMS = SoundFieldTestHelpers::ComputePerChannelRMS(Output.AudioBuffer, 4); // W should have energy (omnidirectional component) ASSERT_THAT(IsTrue(AmbiRMS[0] > 0.01f)); // Non-W channels should have directional energy (avoid assuming which // specific SH channels carry L/R due to coordinate transform conventions) const float DirectionalEnergy = AmbiRMS[1] + AmbiRMS[2] + AmbiRMS[3]; ASSERT_THAT(IsTrue(DirectionalEnergy > 0.01f)); })
```

<a id="sym-813805"></a>

## TEST_METHOD::__anon2a8ac3591702

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 918 · function

```
TEST_METHOD::__anon2a8ac3591702()
```

Лямбда AST · строки 918–954

```
917 Захват лямбды — [this]
921 Объявляет — const int32 NumFrames = 256;
922 Объявляет — const int32 NumInputChannels = 2;
923 Объявляет — Audio::FAlignedFloatBuffer InputData;
924 Вызывает InputData.AddZeroed(NumFrames * NumInputChannels)
925 Объявляет — float* Data = InputData.GetData();
928 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
930   Записывает в Data[Frame * 2 + 0] значение 1.0f
931   Записывает в Data[Frame * 2 + 1] значение 0.0f
934 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions();
935 Объявляет — FSoundfieldSpeakerPositionalData InputPositions;
936 Записывает в InputPositions.NumChannels значение NumInputChannels
937 Записывает в InputPositions.ChannelPositions значение &Positions
939 Объявляет — FAmbisonicsSoundfieldSettings Settings;
940 Записывает в Settings.Order значение 1
942 Объявляет — FAmbisonicsSoundfieldBuffer Output;
943 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, InputPositions, Settings, Output)
946 Объявляет — TArray<float> AmbiRMS = SoundFieldTestHelpers::ComputePerChannelRMS(Output.AudioBuffer, 4);
949 Вызывает ASSERT_THAT(IsTrue(AmbiRMS[0] > 0.01f))
952 Объявляет — const float DirectionalEnergy = AmbiRMS[1] + AmbiRMS[2] + AmbiRMS[3];
953 Вызывает ASSERT_THAT(IsTrue(DirectionalEnergy > 0.01f))
```

<a id="sym-813806"></a>

## BEFORE_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 967 · function

```
BEFORE_EACH()
```

AST · строки 967–971

```
969 Записывает в Encoder значение MakeUnique<FSoundFieldEncoder>()
970 Записывает в Decoder значение MakeUnique<FSoundFieldDecoder>()
```

<a id="sym-813807"></a>

## AFTER_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 973 · function

```
AFTER_EACH()
```

AST · строки 973–977

```
975 Вызывает Encoder.Reset()
976 Вызывает Decoder.Reset()
```

<a id="sym-813808"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 979 · function

```
TEST_METHOD(MonoEncodeDecode_PreservesSignalEnergy)
```

AST · строки 979–1028

```
981 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames); float* Data = InputData.GetData(); // Mono sine wave for (int32 i = 0; i < NumFrames; ++i) { Data[i] = FMath::Sin(UE_TWO_PI * 440.f * i / 48000.f); } // Encode: mono -> FOA TArray<Audio::FChannelPositionInfo> MonoPositions; MonoPositions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f}); FSoundfieldSpeakerPositionalData EncodePositions; EncodePositions.NumChannels = 1; EncodePositions.ChannelPositions = &MonoPositions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 1; FAmbisonicsSoundfieldBuffer AmbiBuffer; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, EncodePositions, Settings, AmbiBuffer); // Decode: FOA -> stereo TArray<Audio::FChannelPositionInfo> StereoPositions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData DecodePositions; DecodePositions.NumChannels = 2; DecodePositions.ChannelPositions = &StereoPositions; Audio::FAlignedFloatBuffer DecodedData; DecodedData.AddZeroed(NumFrames * 2); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePositions, DecodedData); // The decoded signal should have meaningful energy const float DecodedRMS = SoundFieldTestHelpers::ComputeRMS(DecodedData); ASSERT_THAT(IsTrue(DecodedRMS > 0.01f)); // Both stereo channels should have energy (mono source encoded omni-like) TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(DecodedData, 2); ASSERT_THAT(IsTrue(ChannelRMS[0] > 0.01f)); ASSERT_THAT(IsTrue(ChannelRMS[1] > 0.01f)); })
```

<a id="sym-813809"></a>

## TEST_METHOD::__anon2a8ac3591802

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 982 · function

```
TEST_METHOD::__anon2a8ac3591802()
```

Лямбда AST · строки 982–1027

```
981 Захват лямбды — [this]
983 Объявляет — const int32 NumFrames = 256;
984 Объявляет — Audio::FAlignedFloatBuffer InputData;
985 Вызывает InputData.AddZeroed(NumFrames)
986 Объявляет — float* Data = InputData.GetData();
989 Цикл — for (int32 i = 0; i < NumFrames; ++i)
991   Записывает в Data[i] значение FMath::Sin(UE_TWO_PI * 440.f * i / 48000.f)
995 Объявляет — TArray<Audio::FChannelPositionInfo> MonoPositions;
996 Вызывает MonoPositions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f})
998 Объявляет — FSoundfieldSpeakerPositionalData EncodePositions;
999 Записывает в EncodePositions.NumChannels значение 1
1000 Записывает в EncodePositions.ChannelPositions значение &MonoPositions
1002 Объявляет — FAmbisonicsSoundfieldSettings Settings;
1003 Записывает в Settings.Order значение 1
1005 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1006 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, EncodePositions, Settings, AmbiBuffer)
1009 Объявляет — TArray<Audio::FChannelPositionInfo> StereoPositions = SoundFieldTestHelpers::MakeStereoPositions();
1010 Объявляет — FSoundfieldSpeakerPositionalData DecodePositions;
1011 Записывает в DecodePositions.NumChannels значение 2
1012 Записывает в DecodePositions.ChannelPositions значение &StereoPositions
1014 Объявляет — Audio::FAlignedFloatBuffer DecodedData;
1015 Вызывает DecodedData.AddZeroed(NumFrames * 2)
1017 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePositions, DecodedData)
1020 Объявляет — const float DecodedRMS = SoundFieldTestHelpers::ComputeRMS(DecodedData);
1021 Вызывает ASSERT_THAT(IsTrue(DecodedRMS > 0.01f))
1024 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(DecodedData, 2);
1025 Вызывает ASSERT_THAT(IsTrue(ChannelRMS[0] > 0.01f))
1026 Вызывает ASSERT_THAT(IsTrue(ChannelRMS[1] > 0.01f))
```

<a id="sym-813810"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1030 · function

```
TEST_METHOD(StereoLeftOnly_RoundtripsWithLeftBias)
```

AST · строки 1030–1075

```
1032 Вызывает TestCommandBuilder.Do([this]() { // Encode a left-only stereo signal through ambisonics and decode // back to stereo. The left channel should retain more energy. const int32 NumFrames = 256; const int32 NumInputChannels = 2; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames * NumInputChannels); float* Data = InputData.GetData(); for (int32 Frame = 0; Frame < NumFrames; ++Frame) { Data[Frame * 2 + 0] = FMath::Sin(UE_TWO_PI * 440.f * Frame / 48000.f); // Left Data[Frame * 2 + 1] = 0.f; // Right silent } // Encode TArray<Audio::FChannelPositionInfo> StereoPositions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData EncodePositions; EncodePositions.NumChannels = NumInputChannels; EncodePositions.ChannelPositions = &StereoPositions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 1; FAmbisonicsSoundfieldBuffer AmbiBuffer; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, EncodePositions, Settings, AmbiBuffer); // Decode back to stereo FSoundfieldSpeakerPositionalData DecodePositions; DecodePositions.NumChannels = 2; DecodePositions.ChannelPositions = &StereoPositions; Audio::FAlignedFloatBuffer DecodedData; DecodedData.AddZeroed(NumFrames * 2); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePositions, DecodedData); TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(DecodedData, 2); // Left channel should be louder after roundtrip ASSERT_THAT(IsTrue(ChannelRMS[0] > ChannelRMS[1])); })
```

<a id="sym-813811"></a>

## TEST_METHOD::__anon2a8ac3591902

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1033 · function

```
TEST_METHOD::__anon2a8ac3591902()
```

Лямбда AST · строки 1033–1074

```
1032 Захват лямбды — [this]
1036 Объявляет — const int32 NumFrames = 256;
1037 Объявляет — const int32 NumInputChannels = 2;
1038 Объявляет — Audio::FAlignedFloatBuffer InputData;
1039 Вызывает InputData.AddZeroed(NumFrames * NumInputChannels)
1040 Объявляет — float* Data = InputData.GetData();
1042 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
1044   Записывает в Data[Frame * 2 + 0] значение FMath::Sin(UE_TWO_PI * 440.f * Frame / 48000.f)
1045   Записывает в Data[Frame * 2 + 1] значение 0.f
1049 Объявляет — TArray<Audio::FChannelPositionInfo> StereoPositions = SoundFieldTestHelpers::MakeStereoPositions();
1050 Объявляет — FSoundfieldSpeakerPositionalData EncodePositions;
1051 Записывает в EncodePositions.NumChannels значение NumInputChannels
1052 Записывает в EncodePositions.ChannelPositions значение &StereoPositions
1054 Объявляет — FAmbisonicsSoundfieldSettings Settings;
1055 Записывает в Settings.Order значение 1
1057 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1058 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, EncodePositions, Settings, AmbiBuffer)
1061 Объявляет — FSoundfieldSpeakerPositionalData DecodePositions;
1062 Записывает в DecodePositions.NumChannels значение 2
1063 Записывает в DecodePositions.ChannelPositions значение &StereoPositions
1065 Объявляет — Audio::FAlignedFloatBuffer DecodedData;
1066 Вызывает DecodedData.AddZeroed(NumFrames * 2)
1068 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePositions, DecodedData)
1070 Объявляет — TArray<float> ChannelRMS = SoundFieldTestHelpers::ComputePerChannelRMS(DecodedData, 2);
1073 Вызывает ASSERT_THAT(IsTrue(ChannelRMS[0] > ChannelRMS[1]))
```

<a id="sym-813812"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1077 · function

```
TEST_METHOD(SilentInput_RoundtripsToSilence)
```

AST · строки 1077–1111

```
1079 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; Audio::FAlignedFloatBuffer InputData; InputData.AddZeroed(NumFrames); // All zeros TArray<Audio::FChannelPositionInfo> MonoPositions; MonoPositions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f}); FSoundfieldSpeakerPositionalData EncodePositions; EncodePositions.NumChannels = 1; EncodePositions.ChannelPositions = &MonoPositions; FAmbisonicsSoundfieldSettings Settings; Settings.Order = 1; FAmbisonicsSoundfieldBuffer AmbiBuffer; Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, EncodePositions, Settings, AmbiBuffer); // Decode TArray<Audio::FChannelPositionInfo> StereoPositions = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData DecodePositions; DecodePositions.NumChannels = 2; DecodePositions.ChannelPositions = &StereoPositions; Audio::FAlignedFloatBuffer DecodedData; DecodedData.AddZeroed(NumFrames * 2); Decoder->DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePositions, DecodedData); ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(DecodedData))); })
```

<a id="sym-813813"></a>

## TEST_METHOD::__anon2a8ac3591a02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1080 · function

```
TEST_METHOD::__anon2a8ac3591a02()
```

Лямбда AST · строки 1080–1110

```
1079 Захват лямбды — [this]
1081 Объявляет — const int32 NumFrames = 128;
1082 Объявляет — Audio::FAlignedFloatBuffer InputData;
1083 Вызывает InputData.AddZeroed(NumFrames)
1085 Объявляет — TArray<Audio::FChannelPositionInfo> MonoPositions;
1086 Вызывает MonoPositions.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f})
1088 Объявляет — FSoundfieldSpeakerPositionalData EncodePositions;
1089 Записывает в EncodePositions.NumChannels значение 1
1090 Записывает в EncodePositions.ChannelPositions значение &MonoPositions
1092 Объявляет — FAmbisonicsSoundfieldSettings Settings;
1093 Записывает в Settings.Order значение 1
1095 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1096 Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(InputData, EncodePositions, Settings, AmbiBuffer)
1099 Объявляет — TArray<Audio::FChannelPositionInfo> StereoPositions = SoundFieldTestHelpers::MakeStereoPositions();
1100 Объявляет — FSoundfieldSpeakerPositionalData DecodePositions;
1101 Записывает в DecodePositions.NumChannels значение 2
1102 Записывает в DecodePositions.ChannelPositions значение &StereoPositions
1104 Объявляет — Audio::FAlignedFloatBuffer DecodedData;
1105 Вызывает DecodedData.AddZeroed(NumFrames * 2)
1107 Вызывает Decoder->DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePositions, DecodedData)
1109 Вызывает ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(DecodedData)))
```

<a id="sym-813814"></a>

## BEFORE_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1122 · function

```
BEFORE_EACH()
```

AST · строки 1122–1125

```
1124 Записывает в Encoder значение MakeUnique<FSoundFieldEncoder>()
```

<a id="sym-813815"></a>

## AFTER_EACH

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1127 · function

```
AFTER_EACH()
```

Передаёт управление Encoder.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1127–1130

```
1129 Вызывает Encoder.Reset()
```

<a id="sym-813816"></a>

## DecodeToQuadRMS

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1133 · function

```
TArray<float> DecodeToQuadRMS(FAmbisonicsSoundfieldBuffer & AmbiBuffer,int32 NumFrames)
```

AST · строки 1133–1146

```
1135 Объявляет — FSoundFieldDecoder Dec;
1136 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeQuadPositions();
1137 Объявляет — FSoundfieldSpeakerPositionalData DecodePos;
1138 Записывает в DecodePos.NumChannels значение 4
1139 Записывает в DecodePos.ChannelPositions значение &Positions
1141 Объявляет — Audio::FAlignedFloatBuffer DecodedData;
1142 Вызывает DecodedData.AddZeroed(NumFrames * 4)
1144 Вызывает Dec.DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePos, DecodedData)
1145 Возвращает SoundFieldTestHelpers::ComputePerChannelRMS(DecodedData, 4)
```

<a id="sym-813817"></a>

## DecodeToStereoRMS

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1149 · function

```
TArray<float> DecodeToStereoRMS(FAmbisonicsSoundfieldBuffer & AmbiBuffer,int32 NumFrames)
```

AST · строки 1149–1162

```
1151 Объявляет — FSoundFieldDecoder Dec;
1152 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeStereoPositions();
1153 Объявляет — FSoundfieldSpeakerPositionalData DecodePos;
1154 Записывает в DecodePos.NumChannels значение 2
1155 Записывает в DecodePos.ChannelPositions значение &Positions
1157 Объявляет — Audio::FAlignedFloatBuffer DecodedData;
1158 Вызывает DecodedData.AddZeroed(NumFrames * 2)
1160 Вызывает Dec.DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePos, DecodedData)
1161 Возвращает SoundFieldTestHelpers::ComputePerChannelRMS(DecodedData, 2)
```

<a id="sym-813818"></a>

## DecodeToCircularRMS

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1166 · function

```
TArray<float> DecodeToCircularRMS(FAmbisonicsSoundfieldBuffer & AmbiBuffer,int32 NumFrames,int32 NumSpeakers)
```

AST · строки 1166–1179

```
1168 Объявляет — FSoundFieldDecoder Dec;
1169 Объявляет — TArray<Audio::FChannelPositionInfo> Positions = SoundFieldTestHelpers::MakeCircularPositions(NumSpeakers);
1170 Объявляет — FSoundfieldSpeakerPositionalData DecodePos;
1171 Записывает в DecodePos.NumChannels значение NumSpeakers
1172 Записывает в DecodePos.ChannelPositions значение &Positions
1174 Объявляет — Audio::FAlignedFloatBuffer DecodedData;
1175 Вызывает DecodedData.AddZeroed(NumFrames * NumSpeakers)
1177 Вызывает Dec.DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePos, DecodedData)
1178 Возвращает SoundFieldTestHelpers::ComputePerChannelRMS(DecodedData, NumSpeakers)
```

<a id="sym-813819"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1185 · function

```
TEST_METHOD(EncodeAllOrders_ProducesCorrectChannelCounts)
```

AST · строки 1185–1202

```
1187 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; const int32 ExpectedChannels[] = { 4, 9, 16, 25, 36 }; for (int32 Order = 1; Order <= 5; ++Order) { FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, Order, NumFrames, 440.f, 48000.f, AmbiBuffer); const int32 Expected = ExpectedChannels[Order - 1]; ASSERT_THAT(AreEqual(AmbiBuffer.NumChannels, Expected)); ASSERT_THAT(AreEqual(AmbiBuffer.AudioBuffer.Num(), NumFrames * Expected)); } })
```

<a id="sym-813820"></a>

## TEST_METHOD::__anon2a8ac3591b02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1188 · function

```
TEST_METHOD::__anon2a8ac3591b02()
```

Лямбда AST · строки 1188–1201

```
1187 Захват лямбды — [this]
1189 Объявляет — const int32 NumFrames = 128;
1190 Объявляет — const int32 ExpectedChannels[] = { 4, 9, 16, 25, 36 };
1192 Цикл — for (int32 Order = 1; Order <= 5; ++Order)
1194   Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1195   Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, Order, NumFrames, 440.f, 48000.f, AmbiBuffer)
1197   Объявляет — const int32 Expected = ExpectedChannels[Order - 1];
1198   Вызывает ASSERT_THAT(AreEqual(AmbiBuffer.NumChannels, Expected))
1199   Вызывает ASSERT_THAT(AreEqual(AmbiBuffer.AudioBuffer.Num(), NumFrames * Expected))
```

<a id="sym-813821"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1208 · function

```
TEST_METHOD(Order2_FrontSource_QuadDecode_FrontSpeakersLouder)
```

AST · строки 1208–1222

```
1210 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy)); })
```

<a id="sym-813822"></a>

## TEST_METHOD::__anon2a8ac3591c02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1211 · function

```
TEST_METHOD::__anon2a8ac3591c02()
```

Лямбда AST · строки 1211–1221

```
1210 Захват лямбды — [this]
1212 Объявляет — const int32 NumFrames = 256;
1213 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1214 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer)
1216 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1217 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1218 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1220 Вызывает ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy))
```

<a id="sym-813823"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1224 · function

```
TEST_METHOD(Order2_LeftSource_StereoDecode_LeftLouder)
```

AST · строки 1224–1236

```
1226 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames); ASSERT_THAT(IsTrue(RMS[0] > RMS[1])); })
```

<a id="sym-813824"></a>

## TEST_METHOD::__anon2a8ac3591d02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1227 · function

```
TEST_METHOD::__anon2a8ac3591d02()
```

Лямбда AST · строки 1227–1235

```
1226 Захват лямбды — [this]
1228 Объявляет — const int32 NumFrames = 256;
1229 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1230 Вызывает SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer)
1232 Объявляет — TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames);
1234 Вызывает ASSERT_THAT(IsTrue(RMS[0] > RMS[1]))
```

<a id="sym-813825"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1238 · function

```
TEST_METHOD(Order2_RearSource_QuadDecode_BackSpeakersLouder)
```

AST · строки 1238–1252

```
1240 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy)); })
```

<a id="sym-813826"></a>

## TEST_METHOD::__anon2a8ac3591e02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1241 · function

```
TEST_METHOD::__anon2a8ac3591e02()
```

Лямбда AST · строки 1241–1251

```
1240 Захват лямбды — [this]
1242 Объявляет — const int32 NumFrames = 256;
1243 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1244 Вызывает SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer)
1246 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1247 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1248 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1250 Вызывает ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy))
```

<a id="sym-813827"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1254 · function

```
TEST_METHOD(Order2_RoundtripEnergy_IsPreserved)
```

AST · строки 1254–1273

```
1256 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer); // Encoded ambisonics should have energy const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer); ASSERT_THAT(IsTrue(AmbiRMS > 0.01f)); // Decoded output should have energy TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); for (int32 Ch = 0; Ch < 4; ++Ch) { ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f)); } })
```

<a id="sym-813828"></a>

## TEST_METHOD::__anon2a8ac3591f02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1257 · function

```
TEST_METHOD::__anon2a8ac3591f02()
```

Лямбда AST · строки 1257–1272

```
1256 Захват лямбды — [this]
1258 Объявляет — const int32 NumFrames = 256;
1259 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1260 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 2, NumFrames, 440.f, 48000.f, AmbiBuffer)
1263 Объявляет — const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer);
1264 Вызывает ASSERT_THAT(IsTrue(AmbiRMS > 0.01f))
1267 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1268 Цикл — for (int32 Ch = 0; Ch < 4; ++Ch)
1270   Вызывает ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f))
```

<a id="sym-813829"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1279 · function

```
TEST_METHOD(Order3_FrontSource_QuadDecode_FrontSpeakersLouder)
```

AST · строки 1279–1293

```
1281 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy)); })
```

<a id="sym-813830"></a>

## TEST_METHOD::__anon2a8ac3592002

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1282 · function

```
TEST_METHOD::__anon2a8ac3592002()
```

Лямбда AST · строки 1282–1292

```
1281 Захват лямбды — [this]
1283 Объявляет — const int32 NumFrames = 256;
1284 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1285 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer)
1287 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1288 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1289 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1291 Вызывает ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy))
```

<a id="sym-813831"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1295 · function

```
TEST_METHOD(Order3_LeftSource_StereoDecode_LeftLouder)
```

AST · строки 1295–1307

```
1297 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames); ASSERT_THAT(IsTrue(RMS[0] > RMS[1])); })
```

<a id="sym-813832"></a>

## TEST_METHOD::__anon2a8ac3592102

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1298 · function

```
TEST_METHOD::__anon2a8ac3592102()
```

Лямбда AST · строки 1298–1306

```
1297 Захват лямбды — [this]
1299 Объявляет — const int32 NumFrames = 256;
1300 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1301 Вызывает SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer)
1303 Объявляет — TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames);
1305 Вызывает ASSERT_THAT(IsTrue(RMS[0] > RMS[1]))
```

<a id="sym-813833"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1309 · function

```
TEST_METHOD(Order3_RearSource_QuadDecode_BackSpeakersLouder)
```

AST · строки 1309–1323

```
1311 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy)); })
```

<a id="sym-813834"></a>

## TEST_METHOD::__anon2a8ac3592202

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1312 · function

```
TEST_METHOD::__anon2a8ac3592202()
```

Лямбда AST · строки 1312–1322

```
1311 Захват лямбды — [this]
1313 Объявляет — const int32 NumFrames = 256;
1314 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1315 Вызывает SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer)
1317 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1318 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1319 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1321 Вызывает ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy))
```

<a id="sym-813835"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1325 · function

```
TEST_METHOD(Order3_RoundtripEnergy_IsPreserved)
```

AST · строки 1325–1342

```
1327 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer); const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer); ASSERT_THAT(IsTrue(AmbiRMS > 0.01f)); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); for (int32 Ch = 0; Ch < 4; ++Ch) { ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f)); } })
```

<a id="sym-813836"></a>

## TEST_METHOD::__anon2a8ac3592302

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1328 · function

```
TEST_METHOD::__anon2a8ac3592302()
```

Лямбда AST · строки 1328–1341

```
1327 Захват лямбды — [this]
1329 Объявляет — const int32 NumFrames = 256;
1330 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1331 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 3, NumFrames, 440.f, 48000.f, AmbiBuffer)
1333 Объявляет — const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer);
1334 Вызывает ASSERT_THAT(IsTrue(AmbiRMS > 0.01f))
1336 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1337 Цикл — for (int32 Ch = 0; Ch < 4; ++Ch)
1339   Вызывает ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f))
```

<a id="sym-813837"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1348 · function

```
TEST_METHOD(Order4_FrontSource_QuadDecode_FrontSpeakersLouder)
```

AST · строки 1348–1362

```
1350 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy)); })
```

<a id="sym-813838"></a>

## TEST_METHOD::__anon2a8ac3592402

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1351 · function

```
TEST_METHOD::__anon2a8ac3592402()
```

Лямбда AST · строки 1351–1361

```
1350 Захват лямбды — [this]
1352 Объявляет — const int32 NumFrames = 256;
1353 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1354 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer)
1356 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1357 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1358 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1360 Вызывает ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy))
```

<a id="sym-813839"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1364 · function

```
TEST_METHOD(Order4_LeftSource_StereoDecode_LeftLouder)
```

AST · строки 1364–1376

```
1366 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames); ASSERT_THAT(IsTrue(RMS[0] > RMS[1])); })
```

<a id="sym-813840"></a>

## TEST_METHOD::__anon2a8ac3592502

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1367 · function

```
TEST_METHOD::__anon2a8ac3592502()
```

Лямбда AST · строки 1367–1375

```
1366 Захват лямбды — [this]
1368 Объявляет — const int32 NumFrames = 256;
1369 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1370 Вызывает SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer)
1372 Объявляет — TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames);
1374 Вызывает ASSERT_THAT(IsTrue(RMS[0] > RMS[1]))
```

<a id="sym-813841"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1378 · function

```
TEST_METHOD(Order4_RearSource_QuadDecode_BackSpeakersLouder)
```

AST · строки 1378–1392

```
1380 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy)); })
```

<a id="sym-813842"></a>

## TEST_METHOD::__anon2a8ac3592602

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1381 · function

```
TEST_METHOD::__anon2a8ac3592602()
```

Лямбда AST · строки 1381–1391

```
1380 Захват лямбды — [this]
1382 Объявляет — const int32 NumFrames = 256;
1383 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1384 Вызывает SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer)
1386 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1387 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1388 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1390 Вызывает ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy))
```

<a id="sym-813843"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1394 · function

```
TEST_METHOD(Order4_RoundtripEnergy_IsPreserved)
```

AST · строки 1394–1411

```
1396 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer); const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer); ASSERT_THAT(IsTrue(AmbiRMS > 0.01f)); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); for (int32 Ch = 0; Ch < 4; ++Ch) { ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f)); } })
```

<a id="sym-813844"></a>

## TEST_METHOD::__anon2a8ac3592702

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1397 · function

```
TEST_METHOD::__anon2a8ac3592702()
```

Лямбда AST · строки 1397–1410

```
1396 Захват лямбды — [this]
1398 Объявляет — const int32 NumFrames = 256;
1399 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1400 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 4, NumFrames, 440.f, 48000.f, AmbiBuffer)
1402 Объявляет — const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer);
1403 Вызывает ASSERT_THAT(IsTrue(AmbiRMS > 0.01f))
1405 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1406 Цикл — for (int32 Ch = 0; Ch < 4; ++Ch)
1408   Вызывает ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f))
```

<a id="sym-813845"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1417 · function

```
TEST_METHOD(Order5_FrontSource_QuadDecode_FrontSpeakersLouder)
```

AST · строки 1417–1431

```
1419 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy)); })
```

<a id="sym-813846"></a>

## TEST_METHOD::__anon2a8ac3592802

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1420 · function

```
TEST_METHOD::__anon2a8ac3592802()
```

Лямбда AST · строки 1420–1430

```
1419 Захват лямбды — [this]
1421 Объявляет — const int32 NumFrames = 256;
1422 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1423 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer)
1425 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1426 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1427 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1429 Вызывает ASSERT_THAT(IsTrue(FrontEnergy > BackEnergy))
```

<a id="sym-813847"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1433 · function

```
TEST_METHOD(Order5_LeftSource_StereoDecode_LeftLouder)
```

AST · строки 1433–1445

```
1435 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames); ASSERT_THAT(IsTrue(RMS[0] > RMS[1])); })
```

<a id="sym-813848"></a>

## TEST_METHOD::__anon2a8ac3592902

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1436 · function

```
TEST_METHOD::__anon2a8ac3592902()
```

Лямбда AST · строки 1436–1444

```
1435 Захват лямбды — [this]
1437 Объявляет — const int32 NumFrames = 256;
1438 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1439 Вызывает SoundFieldTestHelpers::EncodeLeftOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer)
1441 Объявляет — TArray<float> RMS = DecodeToStereoRMS(AmbiBuffer, NumFrames);
1443 Вызывает ASSERT_THAT(IsTrue(RMS[0] > RMS[1]))
```

<a id="sym-813849"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1447 · function

```
TEST_METHOD(Order5_RearSource_QuadDecode_BackSpeakersLouder)
```

AST · строки 1447–1461

```
1449 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); const float FrontEnergy = RMS[0] + RMS[1]; const float BackEnergy = RMS[2] + RMS[3]; ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy)); })
```

<a id="sym-813850"></a>

## TEST_METHOD::__anon2a8ac3592a02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1450 · function

```
TEST_METHOD::__anon2a8ac3592a02()
```

Лямбда AST · строки 1450–1460

```
1449 Захват лямбды — [this]
1451 Объявляет — const int32 NumFrames = 256;
1452 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1453 Вызывает SoundFieldTestHelpers::EncodeRearOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer)
1455 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1456 Объявляет — const float FrontEnergy = RMS[0] + RMS[1];
1457 Объявляет — const float BackEnergy = RMS[2] + RMS[3];
1459 Вызывает ASSERT_THAT(IsTrue(BackEnergy > FrontEnergy))
```

<a id="sym-813851"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1463 · function

```
TEST_METHOD(Order5_RoundtripEnergy_IsPreserved)
```

AST · строки 1463–1480

```
1465 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer); const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer); ASSERT_THAT(IsTrue(AmbiRMS > 0.01f)); TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); for (int32 Ch = 0; Ch < 4; ++Ch) { ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f)); } })
```

<a id="sym-813852"></a>

## TEST_METHOD::__anon2a8ac3592b02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1466 · function

```
TEST_METHOD::__anon2a8ac3592b02()
```

Лямбда AST · строки 1466–1479

```
1465 Захват лямбды — [this]
1467 Объявляет — const int32 NumFrames = 256;
1468 Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1469 Вызывает SoundFieldTestHelpers::EncodeFrontOnly(*Encoder, 5, NumFrames, 440.f, 48000.f, AmbiBuffer)
1471 Объявляет — const float AmbiRMS = SoundFieldTestHelpers::ComputeRMS(AmbiBuffer.AudioBuffer);
1472 Вызывает ASSERT_THAT(IsTrue(AmbiRMS > 0.01f))
1474 Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1475 Цикл — for (int32 Ch = 0; Ch < 4; ++Ch)
1477   Вызывает ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f))
```

<a id="sym-813853"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1486 · function

```
TEST_METHOD(AllOrders_SilentInput_RoundtripsToSilence)
```

AST · строки 1486–1527

```
1488 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 128; for (int32 Order = 1; Order <= 5; ++Order) { Audio::FAlignedFloatBuffer SilentInput; SilentInput.AddZeroed(NumFrames); TArray<Audio::FChannelPositionInfo> MonoPos; MonoPos.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f}); FSoundfieldSpeakerPositionalData EncodePos; EncodePos.NumChannels = 1; EncodePos.ChannelPositions = &MonoPos; FAmbisonicsSoundfieldSettings Settings; Settings.Order = Order; FAmbisonicsSoundfieldBuffer AmbiBuffer; Encoder->EncodeAudioDirectlyFromOutputPositions(SilentInput, EncodePos, Settings, AmbiBuffer); // Ambisonics buffer should be silent ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(AmbiBuffer.AudioBuffer))); // Decoded output should also be silent FSoundFieldDecoder Dec; TArray<Audio::FChannelPositionInfo> StereoPos = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData DecodePos; DecodePos.NumChannels = 2; DecodePos.ChannelPositions = &StereoPos; Audio::FAlignedFloatBuffer DecodedData; DecodedData.AddZeroed(NumFrames * 2); Dec.DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePos, DecodedData); ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(DecodedData))); } })
```

<a id="sym-813854"></a>

## TEST_METHOD::__anon2a8ac3592c02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1489 · function

```
TEST_METHOD::__anon2a8ac3592c02()
```

Лямбда AST · строки 1489–1526

```
1488 Захват лямбды — [this]
1490 Объявляет — const int32 NumFrames = 128;
1492 Цикл — for (int32 Order = 1; Order <= 5; ++Order)
1494   Объявляет — Audio::FAlignedFloatBuffer SilentInput;
1495   Вызывает SilentInput.AddZeroed(NumFrames)
1497   Объявляет — TArray<Audio::FChannelPositionInfo> MonoPos;
1498   Вызывает MonoPos.Add({EAudioMixerChannel::FrontCenter, 0.f, 0.f})
1500   Объявляет — FSoundfieldSpeakerPositionalData EncodePos;
1501   Записывает в EncodePos.NumChannels значение 1
1502   Записывает в EncodePos.ChannelPositions значение &MonoPos
1504   Объявляет — FAmbisonicsSoundfieldSettings Settings;
1505   Записывает в Settings.Order значение Order
1507   Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1508   Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(SilentInput, EncodePos, Settings, AmbiBuffer)
1511   Вызывает ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(AmbiBuffer.AudioBuffer)))
1514   Объявляет — FSoundFieldDecoder Dec;
1515   Объявляет — TArray<Audio::FChannelPositionInfo> StereoPos = SoundFieldTestHelpers::MakeStereoPositions();
1516   Объявляет — FSoundfieldSpeakerPositionalData DecodePos;
1517   Записывает в DecodePos.NumChannels значение 2
1518   Записывает в DecodePos.ChannelPositions значение &StereoPos
1520   Объявляет — Audio::FAlignedFloatBuffer DecodedData;
1521   Вызывает DecodedData.AddZeroed(NumFrames * 2)
1523   Вызывает Dec.DecodeAudioDirectlyToDeviceOutputPositions(AmbiBuffer, DecodePos, DecodedData)
1524   Вызывает ASSERT_THAT(IsTrue(SoundFieldTestHelpers::IsBufferSilent(DecodedData)))
```

<a id="sym-813855"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1534 · function

```
TEST_METHOD(HigherOrders_ProduceGreaterSpatialContrast)
```

AST · строки 1534–1582

```
1536 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; // Encode a single mono source at 0° (front) at each order, decode to // a 12-speaker circular array, and compare the gain at index 0 (0°, on-axis) // vs index 1 (30°, the nearest adjacent speaker). // // UE uses ACN/N3D spherical harmonic normalization. With that convention // the on-axis decoded amplitude equals ||E||² = 4, 9, 26.5, 35.5, 46.5 for // orders 1-5 (strictly increasing). At 30° the cos(3θ) term vanishes // (cos 90°=0) and the cos(4θ), cos(5θ) terms subtract, so the adjacent // amplitude grows more slowly: ≈3.60, 6.72, 13.29, 13.50, 11.04. The // on-axis/adjacent ratio is therefore strictly monotone increasing: // order 1: ≈1.11, order 2: ≈1.34, order 3: ≈1.99, // order 4: ≈2.63, order 5: ≈4.21 // // 12 speakers at 30° intervals satisfies the 2D Nyquist criterion // (2N+1 speakers needed for order N) for all orders 1-5. static const int32 NumSpeakers = 12; float PreviousRatio = 0.f; for (int32 Order = 1; Order <= 5; ++Order) { FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeMonoAt(*Encoder, Order, NumFrames, 440.f, 48000.f, 0.f, AmbiBuffer); TArray<float> RMS = DecodeToCircularRMS(AmbiBuffer, NumFrames, NumSpeakers); const float FrontEnergy = RMS[0]; // speaker at 0° (on-axis with source) const float AdjacentEnergy = RMS[1]; // speaker at 30° (nearest neighbour) // On-axis speaker should always receive more energy than the adjacent one ASSERT_THAT(IsTrue(FrontEnergy > AdjacentEnergy)); // Ratio on-axis/adjacent is strictly increasing with order (see comment above) const float Ratio = (AdjacentEnergy > 1e-8f) ? (FrontEnergy / AdjacentEnergy) : FrontEnergy; // Each successive order should produce at least as much contrast if (Order > 1) { ASSERT_THAT(IsTrue(Ratio >= PreviousRatio * 0.95f)); } PreviousRatio = Ratio; } })
```

<a id="sym-813856"></a>

## TEST_METHOD::__anon2a8ac3592d02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1537 · function

```
TEST_METHOD::__anon2a8ac3592d02()
```

Лямбда AST · строки 1537–1581

```
1536 Захват лямбды — [this]
1538 Объявляет — const int32 NumFrames = 256;
1555 Объявляет — static const int32 NumSpeakers = 12;
1556 Объявляет — float PreviousRatio = 0.f;
1558 Цикл — for (int32 Order = 1; Order <= 5; ++Order)
1560   Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1561   Вызывает SoundFieldTestHelpers::EncodeMonoAt(*Encoder, Order, NumFrames, 440.f, 48000.f, 0.f, AmbiBuffer)
1563   Объявляет — TArray<float> RMS = DecodeToCircularRMS(AmbiBuffer, NumFrames, NumSpeakers);
1564   Объявляет — const float FrontEnergy = RMS[0];
1565   Объявляет — const float AdjacentEnergy = RMS[1];
1568   Вызывает ASSERT_THAT(IsTrue(FrontEnergy > AdjacentEnergy))
1571   Объявляет — const float Ratio = (AdjacentEnergy > 1e-8f) ? (FrontEnergy / AdjacentEnergy) : FrontEnergy;
1574   Если (Order > 1)
1576     Вызывает ASSERT_THAT(IsTrue(Ratio >= PreviousRatio * 0.95f))
1579   Записывает в PreviousRatio значение Ratio
```

<a id="sym-813857"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1588 · function

```
TEST_METHOD(HigherOrders_ProduceGreaterLeftRightSeparation)
```

AST · строки 1588–1628

```
1590 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; // Encode a single mono source at -90° (left side) at each order, decode // to a 12-speaker circular array, and compare the gain at index 9 (-90°, // on-axis) vs index 10 (-60°, the nearest adjacent speaker, 30° away). // // By the rotational symmetry of the SH response the on-axis/adjacent // ratio at 30° separation is identical to the front/back test above: // order 1: ≈1.11, order 2: ≈1.34, order 3: ≈1.99, // order 4: ≈2.63, order 5: ≈4.21 — strictly monotone increasing. static const int32 NumSpeakers = 12; float PreviousRatio = 0.f; for (int32 Order = 1; Order <= 5; ++Order) { FAmbisonicsSoundfieldBuffer AmbiBuffer; SoundFieldTestHelpers::EncodeMonoAt(*Encoder, Order, NumFrames, 440.f, 48000.f, -90.f, AmbiBuffer); TArray<float> RMS = DecodeToCircularRMS(AmbiBuffer, NumFrames, NumSpeakers); const float LeftEnergy = RMS[9]; // speaker at -90° (on-axis with source) const float AdjacentEnergy = RMS[10]; // speaker at -60° (nearest neighbour, 30° away) // On-axis speaker should always receive more energy than the adjacent one ASSERT_THAT(IsTrue(LeftEnergy > AdjacentEnergy)); // Ratio on-axis/adjacent is strictly increasing with order (see comment above) const float Ratio = (AdjacentEnergy > 1e-8f) ? (LeftEnergy / AdjacentEnergy) : LeftEnergy; if (Order > 1) { ASSERT_THAT(IsTrue(Ratio >= PreviousRatio * 0.95f)); } PreviousRatio = Ratio; } })
```

<a id="sym-813858"></a>

## TEST_METHOD::__anon2a8ac3592e02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1591 · function

```
TEST_METHOD::__anon2a8ac3592e02()
```

Лямбда AST · строки 1591–1627

```
1590 Захват лямбды — [this]
1592 Объявляет — const int32 NumFrames = 256;
1602 Объявляет — static const int32 NumSpeakers = 12;
1603 Объявляет — float PreviousRatio = 0.f;
1605 Цикл — for (int32 Order = 1; Order <= 5; ++Order)
1607   Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1608   Вызывает SoundFieldTestHelpers::EncodeMonoAt(*Encoder, Order, NumFrames, 440.f, 48000.f, -90.f, AmbiBuffer)
1610   Объявляет — TArray<float> RMS = DecodeToCircularRMS(AmbiBuffer, NumFrames, NumSpeakers);
1611   Объявляет — const float LeftEnergy = RMS[9];
1612   Объявляет — const float AdjacentEnergy = RMS[10];
1615   Вызывает ASSERT_THAT(IsTrue(LeftEnergy > AdjacentEnergy))
1618   Объявляет — const float Ratio = (AdjacentEnergy > 1e-8f) ? (LeftEnergy / AdjacentEnergy) : LeftEnergy;
1620   Если (Order > 1)
1622     Вызывает ASSERT_THAT(IsTrue(Ratio >= PreviousRatio * 0.95f))
1625   Записывает в PreviousRatio значение Ratio
```

<a id="sym-813859"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1634 · function

```
TEST_METHOD(AllOrders_OmniSource_QuadDecode_SymmetricOutput)
```

AST · строки 1634–1680

```
1636 Вызывает TestCommandBuilder.Do([this]() { const int32 NumFrames = 256; for (int32 Order = 1; Order <= 5; ++Order) { // Encode identical L+R from symmetric stereo positions // to produce a centered field const int32 NumInputChannels = 2; Audio::FAlignedFloatBuffer StereoInput; StereoInput.AddZeroed(NumFrames * NumInputChannels); float* StereoData = StereoInput.GetData(); const float Omega = UE_TWO_PI * 440.f / 48000.f; for (int32 Frame = 0; Frame < NumFrames; ++Frame) { const float Sig = FMath::Sin(Omega * Frame); StereoData[Frame * 2 + 0] = Sig; // Left StereoData[Frame * 2 + 1] = Sig; // Right (same signal = centered) } TArray<Audio::FChannelPositionInfo> StereoPos = SoundFieldTestHelpers::MakeStereoPositions(); FSoundfieldSpeakerPositionalData EncodePos; EncodePos.NumChannels = NumInputChannels; EncodePos.ChannelPositions = &StereoPos; FAmbisonicsSoundfieldSettings Settings; Settings.Order = Order; FAmbisonicsSoundfieldBuffer AmbiBuffer; Encoder->EncodeAudioDirectlyFromOutputPositions(StereoInput, EncodePos, Settings, AmbiBuffer); // Decode to quad TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames); // All speakers should have energy for (int32 Ch = 0; Ch < 4; ++Ch) { ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f)); } // Front L/R should be symmetric (centered stereo guarantees this) ASSERT_THAT(IsNear(RMS[0], RMS[1], 0.05f)); } })
```

<a id="sym-813860"></a>

## TEST_METHOD::__anon2a8ac3592f02

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1637 · function

```
TEST_METHOD::__anon2a8ac3592f02()
```

Лямбда AST · строки 1637–1679

```
1636 Захват лямбды — [this]
1638 Объявляет — const int32 NumFrames = 256;
1640 Цикл — for (int32 Order = 1; Order <= 5; ++Order)
1644   Объявляет — const int32 NumInputChannels = 2;
1645   Объявляет — Audio::FAlignedFloatBuffer StereoInput;
1646   Вызывает StereoInput.AddZeroed(NumFrames * NumInputChannels)
1647   Объявляет — float* StereoData = StereoInput.GetData();
1648   Объявляет — const float Omega = UE_TWO_PI * 440.f / 48000.f;
1649   Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
1651     Объявляет — const float Sig = FMath::Sin(Omega * Frame);
1652     Записывает в StereoData[Frame * 2 + 0] значение Sig
1653     Записывает в StereoData[Frame * 2 + 1] значение Sig
1656   Объявляет — TArray<Audio::FChannelPositionInfo> StereoPos = SoundFieldTestHelpers::MakeStereoPositions();
1657   Объявляет — FSoundfieldSpeakerPositionalData EncodePos;
1658   Записывает в EncodePos.NumChannels значение NumInputChannels
1659   Записывает в EncodePos.ChannelPositions значение &StereoPos
1661   Объявляет — FAmbisonicsSoundfieldSettings Settings;
1662   Записывает в Settings.Order значение Order
1664   Объявляет — FAmbisonicsSoundfieldBuffer AmbiBuffer;
1665   Вызывает Encoder->EncodeAudioDirectlyFromOutputPositions(StereoInput, EncodePos, Settings, AmbiBuffer)
1668   Объявляет — TArray<float> RMS = DecodeToQuadRMS(AmbiBuffer, NumFrames);
1671   Цикл — for (int32 Ch = 0; Ch < 4; ++Ch)
1673     Вызывает ASSERT_THAT(IsTrue(RMS[Ch] > 0.001f))
1677   Вызывает ASSERT_THAT(IsNear(RMS[0], RMS[1], 0.05f))
```

<a id="sym-813861"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1689 · function

```
TEST_METHOD(GetUnrealAmbisonicsFormatName_ReturnsExpectedName)
```

AST · строки 1689–1696

```
1691 Вызывает TestCommandBuilder.Do([this]() { FName FormatName = GetUnrealAmbisonicsFormatName(); ASSERT_THAT(AreEqual(FormatName, FName("Unreal Ambisonics"))); })
```

<a id="sym-813862"></a>

## TEST_METHOD::__anon2a8ac3593002

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1692 · function

```
TEST_METHOD::__anon2a8ac3593002()
```

Лямбда AST · строки 1692–1695

```
1691 Захват лямбды — [this]
1693 Объявляет — FName FormatName = GetUnrealAmbisonicsFormatName();
1694 Вызывает ASSERT_THAT(AreEqual(FormatName, FName("Unreal Ambisonics")))
```

<a id="sym-813863"></a>

## TEST_METHOD

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1698 · function

```
TEST_METHOD(GetAmbisonicsSourceDefaultSettings_ReturnsFirstOrder)
```

AST · строки 1698–1706

```
1700 Вызывает TestCommandBuilder.Do([this]() { ISoundfieldEncodingSettingsProxy& DefaultSettings = GetAmbisonicsSourceDefaultSettings(); // Default should be first order (UniqueId == 1) ASSERT_THAT(AreEqual(DefaultSettings.GetUniqueId(), 1u)); })
```

<a id="sym-813864"></a>

## TEST_METHOD::__anon2a8ac3593102

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/SoundFieldDecoderTests.cpp, строка 1701 · function

```
TEST_METHOD::__anon2a8ac3593102()
```

Лямбда AST · строки 1701–1705

```
1700 Захват лямбды — [this]
1702 Объявляет — ISoundfieldEncodingSettingsProxy& DefaultSettings = GetAmbisonicsSourceDefaultSettings();
1704 Вызывает ASSERT_THAT(AreEqual(DefaultSettings.GetUniqueId(), 1u))
```

<a id="sym-813865"></a>

## UTestSineSynthComponent::Init

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/TestSineSynthComponent.h, строка 25 · function

```
bool UTestSineSynthComponent::Init(int32 & SampleRate)
```

AST · строки 25–31

```
28 Вызывает Osc.Init((float)SampleRate, FrequencyHz)
29 Записывает в NumChannels значение 1
30 Возвращает true
```

<a id="sym-813866"></a>

## UTestSineSynthComponent::OnGenerateAudio

Plugins/Tests/AudioCQTests/Source/AudioCQTests/Private/TestSineSynthComponent.h, строка 34 · function

```
int32 UTestSineSynthComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 34–50

```
38 Объявляет — const int32 NumFrames = NumSamples / NumChannels;
40 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
43   Объявляет — const float Sample = Osc.ProcessAudio() * Amplitude;
44   Цикл — for (int32 Ch = 0; Ch < NumChannels; ++Ch)
46     Записывает в OutAudio[Frame * NumChannels + Ch] значение Sample
49 Возвращает NumSamples
```

<a id="sym-813867"></a>

## END_DEFINE_SPEC

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 33 · function

```
END_DEFINE_SPEC(FAutomationDriverSpec)
```

Границы Ctags с фрагментами · строки 33–2046

```
36 Вызывает BeforeEach([this]() { if (IAutomationDriverModule::Get().IsEnabled()) { IAutomationDriverModule::Get().Disable(); } IAutomationDriverModule::Get().Enable(); if (!SuiteViewModel.IsValid()) { SuiteViewModel = FSpecSuiteViewModelFactory::Create(); } if (!SuiteWidget.IsValid()) { SuiteWidget = SNew(SAutomationDriverSpecSuite, SuiteViewModel.ToSharedRef()); } if (!SuiteWindow.IsValid()) { SuiteWindow = FSlateApplication::Get().AddWindow( SNew(SWindow) .Title(FText::FromString(TEXT("Automation Driver Spec Suite"))) .HasCloseButton(true) .SupportsMaximize(true) .SupportsMinimize(true) .ClientSize(FVector2D(600, 540)) [ SuiteWidget.ToSharedRef() ]); // Clean up Share pointer if the window is closed. Because if the window is closed, it can not be brought back to front. SuiteWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([this](const TSharedRef<SWindow>& Window){ SuiteWindow.Reset(); })); } SuiteWidget->RestoreContents(); SuiteWindow->BringToFront(true); FSlateApplication::Get().SetKeyboardFocus(SuiteWindow, EFocusCause::SetDirectly); SuiteViewModel->Reset(); Driver = IAutomationDriverModule::Get().CreateDriver(); })
78 Вызывает Describe("FindElement", [this]() { It("should fail to locate a element when more than one element is located", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("Duplicate"))->Exists()); }); It("should fail to locate a SWidget if none exist with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->Exists()); }); Describe("By::Id", [this]() { It("should locate a SWidget with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("KeyA"))->Exists()); }); }); Describe("By::Path", [this]() { It("should be capable of locating a SWidget by its Tag", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Keyboard"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Tiles"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Tags", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Documents//List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Documents//Tiles"))->Exists()); }); It("should be capable of locating a SWidget by its Id", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Piano"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#KeyA"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano//#KeyA"))->Exists()); }); It("should be capable of locating a SWidget by its Type", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("<SAutomationDriverSpecSuite>"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Types", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->Exists()); }); It("should be capable of locating a SWidget by a mixed hierarchy of Ids and Types", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyB/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyD/<STextBlock>"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Documents//List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Documents//Tiles"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#C1"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Types and Tags", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1//<SEditableText>"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Types, Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//<SVerticalBox>//#KeyE/<STextBlock>"))->Exists()); }); It("should be capable of locating direct SWidget child descendants", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#KeyE/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("<SWindow>/<SOverlay>/<SVerticalBox>/<SVerticalBox>/<SAutomationDriverSpecSuite>"))->Exists()); }); It("should be capable of locating indirect SWidget child descendants", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists()); }); }); })
179 Вызывает Describe("FindElements", [this]() { It("should fail to locate any elements if none exist with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Id("NotDefined"))->GetElements().Num(), 0); }); Describe("By::Id", [this]() { It("should locate SWidgets with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Id("KeyD"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Id("DuplicateId"))->GetElements().Num(), 2); }); }); Describe("By::Path", [this]() { It("should be capable of locating SWidgets by Tag", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Keyboard"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Key"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("TextBox"))->GetElements().Num(), 7); }); It("should be capable of locating SWidgets by a hierarchy of Tags", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Keyboard//Key"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("Form//TextBox"))->GetElements().Num(), 7); }); It("should be capable of locating SWidgets by Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Suite"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Piano"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#KeyA"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a hierarchy of Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#KeyA"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano//#KeyA"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by Type", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a hierarchy of Types", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>/<SVerticalBox>"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a mixed hierarchy of Ids and Types", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Piano//<STextBlock>"))->GetElements().Num(), 14); TEST_EQUAL(Driver->FindElements(By::Path("#Piano//#KeyD/<STextBlock>"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a hierarchy of Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Documents//List"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows"))->GetElements().Num(), 3); }); It("should be capable of locating SWidgets by a hierarchy of Types and Tags", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//<SEditableText>"))->GetElements().Num(), 6); }); It("should be capable of locating SWidgets by a hierarchy of Types, Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Documents//<SScrollBox>//Document"))->GetElements().Num(), 200); TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows//<SEditableText>"))->GetElements().Num(), 6); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//<SVerticalBox>//Key/<STextBlock>"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->GetElements().Num(), 1); }); It("should be capable of locating only descendants of a specific set of elements", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef UserForm = Driver->FindElement(By::Id("UserForm")); TEST_TRUE(UserForm->Exists()); TEST_EQUAL(Driver->FindElements(By::Path(UserForm, "Rows"))->GetElements().Num(), 3); }); }); })
272 Вызывает Describe("By::TextFilter", [this]() { Describe("Equals", [this]() { static const FString ElementText = "Bb/A#"; static const FString ElementSubstringText = ElementText.LeftChop(1); static const FString ElementWrongCaseText = ElementText.ToLower(); It("should fail to locate an element if none exist with the specified text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists()); }); It("should fail to locate an element containing the specified substring in the text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists()); }); Describe("IgnoreCase", [this]() { It("should locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::IgnoreCase))->Exists()); }); It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::IgnoreCase))->Exists()); }); }); Describe("CaseSensitive", [this]() { It("should fail to locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::CaseSensitive))->Exists()); }); It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::CaseSensitive))->Exists()); }); }); Describe("Default", [this]() { It("should use case sensitive comparison by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText))->Exists()); TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText))->Exists()); }); }); It("should be capable of locating multiple elements", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::TextFilter::Equals(By::Path("Documents//<SButton>"), "Document 1", ESearchCase::CaseSensitive))->GetElements().Num(), 3); }); }); Describe("Contains", [this]() { static const FString ElementText = "Bb/A#"; static const FString ElementSubstringText = ElementText.LeftChop(1); static const FString ElementWrongCaseSubstringText = ElementSubstringText.ToLower(); static const FString ElementLeftSubstringText = ElementText.LeftChop(1); static const FString ElementRightSubstringText = ElementText.RightChop(1); static const FString ElementCenterSubstringText = ElementText.LeftChop(1).RightChop(1); It("should fail to locate an element if none exist with the specified text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists()); }); It("should locate an element containing the specified substring at any position in the text", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementCenterSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText))->Exists()); }); Describe("IgnoreCase", [this]() { It("should locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::IgnoreCase))->Exists()); }); It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::IgnoreCase))->Exists()); }); }); Describe("CaseSensitive", [this]() { It("should fail to locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::CaseSensitive))->Exists()); }); It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::CaseSensitive))->Exists()); }); }); Describe("SearchDir", [this]() { It("should locate an element containing the specified substring by searching in both directions", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); }); }); Describe("Default", [this]() { It("should ignore case by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText))->Exists()); }); }); It("should be capable of locating multiple elements", EAsyncExecution::ThreadPool, [this]() { const FString ElementsSubstringText = "ocument 2"; const int32 ElementsNum = 12; // "Document 2", "Document 20", ..., "Document 29", "Document 200" TEST_EQUAL(Driver->FindElements(By::TextFilter::Contains(By::Path("#Documents//<SScrollBox>//<SButton>"), ElementsSubstringText, ESearchCase::CaseSensitive))->GetElements().Num(), ElementsNum); }); }); })
408 Вызывает Describe("Element", [this]() { Describe("Hover", [this]() { It("should move the cursor over the element", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("KeyE"))->Hover()); }); Describe("attempt to scroll the element into view (Scrolling Down) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150"))->Hover()); }); }); Describe("attempt to scroll the element into view (Scrolling Up) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50"))->Hover()); }); }); }); Describe("IsHovered", [this]() { It("should return true if the element is a SWidget currently under the cursor", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyC"))->Hover(); TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsHovered()); }); It("should return false if the element is a SWidget not currently under the cursor", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyB"))->Hover(); TEST_FALSE(Driver->FindElement(By::Id("KeyC"))->IsHovered()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsHovered()); }); }); Describe("Click", [this]() { It("should simulate a cursor move and click on a valid tagged widget", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyG"))->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G")); }); It("should simulate a cursor move and click on multiple valid tagged widgets", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyA"))->Click(); Driver->FindElement(By::Id("KeyB"))->Click(); Driver->FindElement(By::Id("KeyC"))->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABC")); }); It("should simulate a cursor move and click on multiple valid tagged widgets, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyC")) .Click(KeyB) .Click(KeyA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CBA")); }); It("should simulate a cursor move and click and wait for the element to become interactable", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE")); SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5)); KeyE->Click(); Driver->Wait(FTimespan::FromSeconds(2)); KeyE->Click(); SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE")); }); It("should simulate a cursor move and click and wait for the element to become visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } ); KeyC->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("C")); }); }); Describe("DoubleClick", [this]() { It("should simulate a cursor move and double click on a valid tagged widget", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyB"))->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB")); }); It("should simulate a cursor move and click on multiple valid tagged widgets", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyA"))->DoubleClick(); Driver->FindElement(By::Id("KeyB"))->DoubleClick(); Driver->FindElement(By::Id("KeyC"))->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("AABBCC")); }); It("should simulate a cursor move and click on multiple valid tagged widgets, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(By::Id("KeyC")) .DoubleClick(KeyB) .DoubleClick(KeyA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CCBBAA")); }); It("should simulate a cursor move and click and wait for the element to become interactable", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE")); SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5)); KeyE->DoubleClick(); KeyE->DoubleClick(); SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE")); }); It("should simulate a cursor move and click and wait for the element to become visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } ); KeyC->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CC")); }); }); Describe("ScrollBy", [this]() { Describe("should simulate a mouse wheel event at the current cursor position by the specified negative delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollBy(-1)); TEST_FALSE(Element->IsScrolledToBeginning()); }); }); Describe("should simulate a mouse wheel event at the current cursor position by the specified positive delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollBy(1)); TEST_FALSE(Element->IsScrolledToEnd()); }); }); }); Describe("ScrollToBeginning", [this]() { Describe("should move the cursor over the element and simulate a positive delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning(1)); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); Describe("should move the cursor over the element and simulate positive delta mouse wheel events until the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning()); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); }); Describe("ScrollToBeginningUntil", [this]() { Describe("should move the cursor over the element and simulate positive mouse wheel events until the specified sub-element is visible or the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document150")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToBeginningUntil(Document)); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the beginning and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToBeginningUntil(Document)); }); }); }); Describe("ScrollToEnd", [this]() { Describe("should move the cursor over the element and simulate a negative delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd(1)); TEST_TRUE(Element->IsScrolledToEnd()); }); }); Describe("should move the cursor over the element and simulate negative delta mouse wheel events until the end is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd()); TEST_TRUE(Element->IsScrolledToEnd()); }); }); }); Describe("ScrollToEndUntil", [this]() { Describe("should move the cursor over the element and simulate a mouse wheel events until the specified sub-element is visible", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document50")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToEndUntil(Document)); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the end and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToEndUntil(Document)); }); }); }); Describe("Type", [this]() { It("should focus the element and type the characters of the specified string", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("A1")); Element->Type(TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); }); It("should focus the element and type the specified FKey", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("A2")); Element->Type(EKeys::Z); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("Z")); }); It("should focus the element and type the specified array of FKeys", EAsyncExecution::ThreadPool, [this]() { TArray<FKey> Keys; Keys.Add(EKeys::Z); Keys.Add(EKeys::Y); Keys.Add(EKeys::X); Keys.Add(EKeys::W); Keys.Add(EKeys::V); Keys.Add(EKeys::U); Keys.Add(EKeys::T); Keys.Add(EKeys::S); Keys.Add(EKeys::R); Keys.Add(EKeys::Q); Keys.Add(EKeys::P); Keys.Add(EKeys::O); Keys.Add(EKeys::N); Keys.Add(EKeys::M); Keys.Add(EKeys::L); Keys.Add(EKeys::K); Keys.Add(EKeys::J); Keys.Add(EKeys::I); Keys.Add(EKeys::H); Keys.Add(EKeys::G); Keys.Add(EKeys::F); Keys.Add(EKeys::E); Keys.Add(EKeys::D); Keys.Add(EKeys::C); Keys.Add(EKeys::B); Keys.Add(EKeys::A); Driver->FindElement(By::Id("B1"))->Type(Keys); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("ZYXWVUTSRQPONMLKJIHGFEDCBA")); }); It("should focus the element and type the characters of the specified string including tabs", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("A1"))->Type(TEXT("ABCD\tEFGH\tIJKL\tMNOP\tQRST\tUVWXYZ")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCD")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("EFGH")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("IJKL")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B2), TEXT("MNOP")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C1), TEXT("QRST")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("UVWXYZ")); }); }); Describe("Press", [this]() { It("should focus the element and simulate a key down event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("B1")); Element->Press(EKeys::LeftShift); Element->Press(EKeys::LeftControl); Element->Press(EKeys::LeftAlt); Element->Press(EKeys::RightShift); Element->Press(EKeys::RightControl); Element->Press(EKeys::RightAlt); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_TRUE(ModifierKeys.IsLeftShiftDown()); TEST_TRUE(ModifierKeys.IsLeftControlDown()); TEST_TRUE(ModifierKeys.IsLeftAltDown()); TEST_TRUE(ModifierKeys.IsRightShiftDown()); TEST_TRUE(ModifierKeys.IsRightControlDown()); TEST_TRUE(ModifierKeys.IsRightAltDown()); TEST_TRUE(Element->HasFocusedDescendants()); }); It("should focus the element and cause pressed modifier keys to affect subsequent keys", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef D1 = Driver->FindElement(By::Id("D1")); D1->Type(TEXT("12aBc34")); D1->Type(EKeys::Home); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Press(EKeys::LeftShift); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Release(EKeys::LeftShift); D1->TypeChord(EKeys::LeftControl, EKeys::X); TEST_TRUE(D1->HasFocusedDescendants()); D1->TypeChord(EKeys::LeftShift, EKeys::Tab); FDriverElementRef C2 = Driver->FindElement(By::Id("C2")); C2->TypeChord(EKeys::LeftControl, EKeys::V); TEST_TRUE(C2->HasFocusedDescendants()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("1234")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("aBc")); TEST_TRUE(C2->HasFocusedDescendants()); }); It("should focus the element and also simulate a new character event when provided a key that maps to a char", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Press(EKeys::A); Element->Release(EKeys::A); Element->Press(EKeys::One); Element->Release(EKeys::One); Element->Press(TEXT('\x00E6')); Element->Release(TEXT('\x00E6')); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); }); It("should focus the element and also simulate a mouse down at the cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Press(EMouseButtons::Left); Element->Release(EMouseButtons::Left); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D")); }); }); Describe("Release", [this]() { It("should focus the element and simulate a key up event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Press(EKeys::LeftShift); Element->Press(EKeys::LeftControl); Element->Press(EKeys::LeftAlt); Element->Press(EKeys::RightShift); Element->Press(EKeys::RightControl); Element->Press(EKeys::RightAlt); Element->Release(EKeys::LeftShift); Element->Release(EKeys::LeftControl); Element->Release(EKeys::LeftAlt); Element->Release(EKeys::RightShift); Element->Release(EKeys::RightControl); Element->Release(EKeys::RightAlt); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_FALSE(ModifierKeys.IsLeftShiftDown()); TEST_FALSE(ModifierKeys.IsLeftControlDown()); TEST_FALSE(ModifierKeys.IsLeftAltDown()); TEST_FALSE(ModifierKeys.IsRightShiftDown()); TEST_FALSE(ModifierKeys.IsRightControlDown()); TEST_FALSE(ModifierKeys.IsRightAltDown()); Element->Press(EKeys::A); Element->Release(EKeys::A); Element->Press(EKeys::One); Element->Release(EKeys::One); Element->Press(TEXT('\x00E6')); Element->Release(TEXT('\x00E6')); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); }); It("should focus the element and also simulate a mouse up at the cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Press(EMouseButtons::Left); Element->Release(EMouseButtons::Left); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D")); }); }); Describe("Focus", [this]() { It("should change the default user focus to the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Focus(); TEST_TRUE(Element->IsFocused()); }); }); Describe("CanFocus", [this]() { It("should return true if the element is a SWidget that can be focused", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("C2"))->CanFocus()); }); It("should return false if the element is a SWidget that can not be focused", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("Suite"))->CanFocus()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->CanFocus()); }); }); Describe("IsFocused", [this]() { It("should return true if the element is a SWidget that is currently the users focus", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyC"))->Focus(); TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsFocused()); }); It("should return false if the element is a SWidget that is not currently the users focus", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("C2"))->Focus(); TEST_FALSE(Driver->FindElement(By::Id("Suite"))->IsFocused()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsFocused()); }); }); Describe("Exists", [this]() { It("should return true if the element can locate a matching SWidget", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("Piano"))->Exists()); }); It("should return false if the element can not locate a matching SWidget", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->Exists()); }); }); Describe("IsVisible", [this]() { It("should return true if the element is currently visible in the SWidget DOM being displayed", EAsyncExecution::ThreadPool, [this]() { Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_TRUE(Driver->FindElement(By::Id("Piano"))->IsVisible()); }); It("should return false if the element is not currently visible in the SWidget DOM being displayed", EAsyncExecution::ThreadPool, [this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Hidden); Driver->Wait(Until::ElementIsHidden(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_FALSE(Driver->FindElement(By::Id("Piano"))->IsVisible()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsVisible()); }); }); Describe("IsInteractable", [this]() { It("should return true if the element is a currently enabled SWidget", EAsyncExecution::ThreadPool, [this]() { Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_TRUE(Driver->FindElement(By::Id("KeyB"))->IsInteractable()); }); It("should return false if the element is a currently not enabled SWidget", EAsyncExecution::ThreadPool, [this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5)); Driver->FindElement(By::Id("KeyB"))->Click(); TEST_FALSE(Driver->FindElement(By::Id("KeyB"))->IsInteractable()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsInteractable()); }); }); Describe("GetAbsolutePosition", [this]() { LatentIt("should return the absolute screen space position of the SWidget element", EAsyncExecution::ThreadPool, [this](const FDoneDelegate& Done) { FVector2D ElementPosition = Driver->FindElement(By::Id("KeyF"))->GetAbsolutePosition(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementPosition, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementPosition, FVector2D(WidgetPath.Widgets.Last().Geometry.LocalToAbsolute(FVector2f::ZeroVector))); } Done.Execute(); } ); }); It("should return a ZeroVector if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetAbsolutePosition(), FVector2D::ZeroVector); }); }); Describe("GetSize", [this]() { LatentIt("should return the screen space size of the SWidget element", EAsyncExecution::ThreadPool, [this](const FDoneDelegate& Done) { FVector2D ElementSize = Driver->FindElement(By::Id("KeyF"))->GetSize(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementSize, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementSize, FVector2D(WidgetPath.Widgets.Last().Geometry.GetLocalSize())); } Done.Execute(); } ); }); It("should return a ZeroVector if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetSize(), FVector2D::ZeroVector); }); }); Describe("GetText", [this]() { It("should return the text displayed by a specified STextBlock element", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyG")) .Click(By::Id("KeyF")) .Click(By::Id("KeyE")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->FindElement(By::Id("KeySequence"))->GetText().ToString(), TEXT("GFE")) }); It("should return the text displayed by a specified SMultiLineEditableTextBox element", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\r\ndef\r\nghi")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->FindElement(By::Id("D1"))->GetText().ToString(), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi"))) }); It("should return a empty text if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetText().ToString(), FString()); }); It("should return all text values if the element displays multiple pieces of text", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("Piano"))->GetText().ToString(), *(FString(TEXT("Ab/G#")) + LINE_TERMINATOR + TEXT("Gb/F#") + LINE_TERMINATOR + TEXT("Fb/E#") + LINE_TERMINATOR + TEXT("Eb/D#") + LINE_TERMINATOR + TEXT("Db/C#") + LINE_TERMINATOR + TEXT("Cb/B#") + LINE_TERMINATOR + TEXT("Bb/A#") + LINE_TERMINATOR + TEXT("G") + LINE_TERMINATOR + TEXT("F") + LINE_TERMINATOR + TEXT("E") + LINE_TERMINATOR + TEXT("D") + LINE_TERMINATOR + TEXT("C") + LINE_TERMINATOR + TEXT("B") + LINE_TERMINATOR + TEXT("A"))); }); It("should return the text value of the single child text SWidget of the specified element", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("KeyA"))->GetText().ToString(), TEXT("A")); }); }); })
1201 Вызывает Describe("Sequence", [this]() { It("should be able to perform actions across multiple windows", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyModifierA#")) .Click(By::Id("KeyA#")) .Click(By::Id("KeyModifierEb")) .Click(By::Id("KeyEb")) .Click(By::Id("KeyModifierB#")) .Click(By::Id("KeyB#")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("A#EbB#")); }); It("should be performable multiple times", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); FDriverElementRef ElementA = Driver->FindElement(By::Id("A1")); FDriverElementRef ElementB = Driver->FindElement(By::Id("B1")); FDriverElementRef ElementC = Driver->FindElement(By::Id("C1")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(KeyA) .Click(KeyB) .Click(KeyC) .Type(ElementA, TEXT("A")) .Type(ElementB, TEXT("B")) .Type(ElementC, TEXT("C")); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABCABC")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("AA")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("BB")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C1), TEXT("CC")); }); It("should be able to perform multiple types of actions in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef TextBox = Driver->FindElement(By::Id("C2")); FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(TextBox) .Type(TEXT("1234567890")) .Click(KeyA) .Focus(TextBox) .Type(EKeys::Home) .Press(EKeys::LeftShift) .Type(EKeys::Right) .Type(EKeys::Right) .Type(EKeys::Right) .Release(EKeys::LeftShift) .Type(EKeys::Delete) .Type(EKeys::End) .Type(EKeys::Left) .Type(EKeys::Left) .Type(TEXT("ABC")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("A")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("45678ABC90")); TEST_TRUE(TextBox->HasFocusedDescendants()); }); Describe("Wait", [this]() { Describe("Until::ElementExists", [this]() { It("should pause sequence execution until the specified element exists", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { SuiteWidget->RemoveContents(); FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteWidget->RestoreContents(); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); Async(EAsyncExecution::TaskGraphMainThread, [this]() { // Note that we have to call this method in GameThread to avoid assertions SuiteWidget->RemoveContents(); }).Get(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteWidget->RestoreContents(); }); }); }); Describe("Until::ElementIsVisible", [this]() { It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); }); }); }); Describe("Until::ElementIsInteractable", [this]() { It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(2)); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementB); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementB->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { BeforeEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5.0)); }); It("", EAsyncExecution::ThreadPool, [this]() { Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementB); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementB->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(0.0)); }); }); }); }); Describe("MoveToElement", [this]() { It("should simulate a cursor move over the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyG")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); It("should simulate a cursor move over the elements, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementC = Driver->FindElement(By::Id("KeyC")); FDriverElementRef ElementD = Driver->FindElement(By::Id("KeyD")); FDriverElementRef ElementE = Driver->FindElement(By::Id("KeyE")); FDriverElementRef ElementF = Driver->FindElement(By::Id("KeyF")); FDriverElementRef ElementG = Driver->FindElement(By::Id("KeyG")); SuiteViewModel->SetRecordKeyHoverSequence(true); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(ElementA) .MoveToElement(ElementB) .MoveToElement(ElementC) .MoveToElement(ElementD) .MoveToElement(ElementE) .MoveToElement(ElementF) .MoveToElement(ElementG) .MoveToElement(ElementF) .MoveToElement(ElementE) .MoveToElement(ElementD) .MoveToElement(ElementC) .MoveToElement(ElementB) .MoveToElement(ElementA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABCDEFGFEDCBA")); }); Describe("attempt to scroll the element into view (Scrolling Down) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); }); Describe("attempt to scroll the element into view (Scrolling Up) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); }); }); Describe("MoveByOffset", [this]() { It("should simulate a cursor move which is an offset of the current cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Hover(); const FVector2D CursorPosition = Driver->GetCursorPosition(); const FVector2D ExpectedPosition(CursorPosition.X + 15, CursorPosition.Y + 15); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveByOffset(0, 10) .MoveByOffset(10, 0) .MoveByOffset(5, 5); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->GetCursorPosition(), ExpectedPosition); }); }); Describe("ScrollBy", [this]() { Describe("should simulate a mouse wheel event at the current cursor position by the specified negative delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(-1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToBeginning()); }); }); Describe("should simulate a mouse wheel event at the current cursor position by the specified positive delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToEnd()); }); }); }); Describe("ScrollToBeginning", [this]() { Describe("should move the cursor over the element and simulate a positive delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); Describe("should move the cursor over the element and simulate positive delta mouse wheel events until the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); }); Describe("ScrollToBeginningUntil", [this]() { Describe("should move the cursor over the element and simulate positive mouse wheel events until the specified sub-element is visible or the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document150")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the beginning and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_FALSE(Sequence->Perform()); }); }); }); Describe("ScrollToEnd", [this]() { Describe("should move the cursor over the element and simulate a negative delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); }); }); Describe("should move the cursor over the element and simulate negative delta mouse wheel events until the end is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); }); }); }); Describe("ScrollToEndUntil", [this]() { Describe("should move the cursor over the element and simulate a mouse wheel events until the specified sub-element is visible", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document50")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the end and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_FALSE(Sequence->Perform()); }); }); }); Describe("Click", [this]() { It("should simulate a click at the cursors current position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyG")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G")); }); It("should simulate a click at the cursors current position, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyB")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(EMouseButtons::Left) .Click(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB")); }); }); Describe("DoubleClick", [this]() { It("should simulate a double click at the cursors current position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FF")); }); It("should simulate a double click at the cursors current position, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(EMouseButtons::Left) .DoubleClick(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FFFF")); }); }); Describe("Type", [this]() { It("should type the characters of the specified string into the current focus", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Focus(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(TEXT("abcdefghijklmnopqrstuvwxyz")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("abcdefghijklmnopqrstuvwxyz")); }); It("should type the characters of the specified string even without a valid keyboard focus", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(TEXT("\tABCDEFGHIJKLMNOPQRSTUVWXYZ")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); }); It("should properly handle encoded New Line characters", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\ndef\r\nghi")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi"))); }); }); Describe("Press", [this]() { It("should simulate a key down event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt); TEST_TRUE(Sequence->Perform()); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_TRUE(ModifierKeys.IsLeftShiftDown()); TEST_TRUE(ModifierKeys.IsLeftControlDown()); TEST_TRUE(ModifierKeys.IsLeftAltDown()); TEST_TRUE(ModifierKeys.IsRightShiftDown()); TEST_TRUE(ModifierKeys.IsRightControlDown()); TEST_TRUE(ModifierKeys.IsRightAltDown()); }); It("should cause pressed modifier keys to affect subsequent keys", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("C2")) .Type(TEXT("12aBc34")) .Type(EKeys::Home) .Type(EKeys::Right) .Type(EKeys::Right) .Press(EKeys::LeftShift) .Type(EKeys::Right) .Type(EKeys::Right) .Type(EKeys::Right) .Release(EKeys::LeftShift) .TypeChord(EKeys::LeftControl, EKeys::X) .Type(EKeys::Tab) .TypeChord(EKeys::LeftControl, EKeys::V); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("1234")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("aBc")); }); It("should also simulate a new character event when provided a key that maps to a char", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Focus(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(EKeys::A) .Type(EKeys::One) .Type(TEXT('\x00E6')); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); }); }); Describe("Release", [this]() { It("should simulate a key up event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef PressSequence = Driver->CreateSequence(); PressSequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt); TEST_TRUE(PressSequence->Perform()); FDriverSequenceRef ReleaseSequence = Driver->CreateSequence(); ReleaseSequence->Actions() .Release(EKeys::LeftShift) .Release(EKeys::LeftControl) .Release(EKeys::LeftAlt) .Release(EKeys::RightShift) .Release(EKeys::RightControl) .Release(EKeys::RightAlt); TEST_TRUE(ReleaseSequence->Perform()); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_FALSE(ModifierKeys.IsLeftShiftDown()); TEST_FALSE(ModifierKeys.IsLeftControlDown()); TEST_FALSE(ModifierKeys.IsLeftAltDown()); TEST_FALSE(ModifierKeys.IsRightShiftDown()); TEST_FALSE(ModifierKeys.IsRightControlDown()); TEST_FALSE(ModifierKeys.IsRightAltDown()); }); }); Describe("Focus", [this]() { It("should change the default user focus to the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsFocused()); }); }); })
2042 Вызывает AfterEach([this]() { Driver.Reset(); IAutomationDriverModule::Get().Disable(); })
```

<a id="sym-813868"></a>

## END_DEFINE_SPEC::__anon059a48170102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 36 · function

```
END_DEFINE_SPEC::__anon059a48170102()
```

Лямбда AST · строки 36–76

```
36 Захват лямбды — [this]
37 Если (IAutomationDriverModule::Get().IsEnabled())
39   Вызывает IAutomationDriverModule::Get().Disable()
42 Вызывает IAutomationDriverModule::Get().Enable()
44 Если (!SuiteViewModel.IsValid())
46   Записывает в SuiteViewModel значение FSpecSuiteViewModelFactory::Create()
49 Если (!SuiteWidget.IsValid())
51   Записывает в SuiteWidget значение SNew(SAutomationDriverSpecSuite, SuiteViewModel.ToSharedRef())
54 Если (!SuiteWindow.IsValid())
56   Записывает в SuiteWindow значение FSlateApplication::Get().AddWindow( SNew(SWindow) .Title(FText::FromString(TEXT("Automation Driver Spec Suite"))) .HasCloseButton(true) .SupportsMaximize(true) .SupportsMinimize(true) .ClientSize(FVector2D(600, 540)) [ SuiteWidget.ToSharedRef() ])
67   Вызывает SuiteWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([this](const TSharedRef<SWindow>& Window){ SuiteWindow.Reset(); }))
70 Вызывает SuiteWidget->RestoreContents()
71 Вызывает SuiteWindow->BringToFront(true)
72 Вызывает FSlateApplication::Get().SetKeyboardFocus(SuiteWindow, EFocusCause::SetDirectly)
73 Вызывает SuiteViewModel->Reset()
75 Записывает в Driver значение IAutomationDriverModule::Get().CreateDriver()
```

<a id="sym-813869"></a>

## END_DEFINE_SPEC::__anon059a48170102::__anon059a48170202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anon059a48170102::__anon059a48170202(const TSharedRef<SWindow>& Window)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Вызывает SuiteWindow.Reset()
```

<a id="sym-813870"></a>

## END_DEFINE_SPEC::__anon059a48170302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anon059a48170302()
```

Лямбда AST · строки 79–177

```
78 Захват лямбды — [this]
80 Вызывает It("should fail to locate a element when more than one element is located", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("Duplicate"))->Exists()); })
85 Вызывает It("should fail to locate a SWidget if none exist with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->Exists()); })
90 Вызывает Describe("By::Id", [this]() { It("should locate a SWidget with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("KeyA"))->Exists()); }); })
98 Вызывает Describe("By::Path", [this]() { It("should be capable of locating a SWidget by its Tag", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Keyboard"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Tiles"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Tags", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Documents//List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Documents//Tiles"))->Exists()); }); It("should be capable of locating a SWidget by its Id", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Piano"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#KeyA"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano//#KeyA"))->Exists()); }); It("should be capable of locating a SWidget by its Type", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("<SAutomationDriverSpecSuite>"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Types", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->Exists()); }); It("should be capable of locating a SWidget by a mixed hierarchy of Ids and Types", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyB/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyD/<STextBlock>"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Documents//List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Documents//Tiles"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#C1"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Types and Tags", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1//<SEditableText>"))->Exists()); }); It("should be capable of locating a SWidget by a hierarchy of Types, Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//<SVerticalBox>//#KeyE/<STextBlock>"))->Exists()); }); It("should be capable of locating direct SWidget child descendants", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#KeyE/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("<SWindow>/<SOverlay>/<SVerticalBox>/<SVerticalBox>/<SAutomationDriverSpecSuite>"))->Exists()); }); It("should be capable of locating indirect SWidget child descendants", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists()); }); })
```

<a id="sym-813871"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 81 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170402()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Вызывает TEST_FALSE(Driver->FindElement(By::Id("Duplicate"))->Exists())
```

<a id="sym-813872"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170502()
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Вызывает TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->Exists())
```

<a id="sym-813873"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 91 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170602()
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [this]
92 Вызывает It("should locate a SWidget with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("KeyA"))->Exists()); })
```

<a id="sym-813874"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170602::__anon059a48170702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 93 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170602::__anon059a48170702()
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this]
94 Вызывает TEST_TRUE(Driver->FindElement(By::Id("KeyA"))->Exists())
```

<a id="sym-813875"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 99 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802()
```

Лямбда AST · строки 99–176

```
98 Захват лямбды — [this]
100 Вызывает It("should be capable of locating a SWidget by its Tag", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Keyboard"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Tiles"))->Exists()); })
107 Вызывает It("should be capable of locating a SWidget by a hierarchy of Tags", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Documents//List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Documents//Tiles"))->Exists()); })
113 Вызывает It("should be capable of locating a SWidget by its Id", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Piano"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#KeyA"))->Exists()); })
120 Вызывает It("should be capable of locating a SWidget by a hierarchy of Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano//#KeyA"))->Exists()); })
127 Вызывает It("should be capable of locating a SWidget by its Type", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("<SAutomationDriverSpecSuite>"))->Exists()); })
132 Вызывает It("should be capable of locating a SWidget by a hierarchy of Types", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->Exists()); })
137 Вызывает It("should be capable of locating a SWidget by a mixed hierarchy of Ids and Types", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyB/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyD/<STextBlock>"))->Exists()); })
143 Вызывает It("should be capable of locating a SWidget by a hierarchy of Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Documents//List"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Documents//Tiles"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#C1"))->Exists()); })
151 Вызывает It("should be capable of locating a SWidget by a hierarchy of Types and Tags", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1//<SEditableText>"))->Exists()); })
157 Вызывает It("should be capable of locating a SWidget by a hierarchy of Types, Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//<SVerticalBox>//#KeyE/<STextBlock>"))->Exists()); })
164 Вызывает It("should be capable of locating direct SWidget child descendants", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("#KeyE/<STextBlock>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("<SWindow>/<SOverlay>/<SVerticalBox>/<SVerticalBox>/<SAutomationDriverSpecSuite>"))->Exists()); })
170 Вызывает It("should be capable of locating indirect SWidget child descendants", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists()); TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists()); })
```

<a id="sym-813876"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 101 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170902()
```

Лямбда AST · строки 101–105

```
100 Захват лямбды — [this]
102 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Keyboard"))->Exists())
103 Вызывает TEST_TRUE(Driver->FindElement(By::Path("List"))->Exists())
104 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Tiles"))->Exists())
```

<a id="sym-813877"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 108 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170a02()
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [this]
109 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Documents//List"))->Exists())
110 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Documents//Tiles"))->Exists())
```

<a id="sym-813878"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170b02()
```

Лямбда AST · строки 114–118

```
113 Захват лямбды — [this]
115 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite"))->Exists())
116 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Piano"))->Exists())
117 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#KeyA"))->Exists())
```

<a id="sym-813879"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170c02()
```

Лямбда AST · строки 121–125

```
120 Захват лямбды — [this]
122 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano"))->Exists())
123 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists())
124 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite//#Piano//#KeyA"))->Exists())
```

<a id="sym-813880"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170d02()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Вызывает TEST_TRUE(Driver->FindElement(By::Path("<SAutomationDriverSpecSuite>"))->Exists())
```

<a id="sym-813881"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 133 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170e02()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this]
134 Вызывает TEST_TRUE(Driver->FindElement(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->Exists())
```

<a id="sym-813882"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 138 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48170f02()
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — [this]
139 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyB/<STextBlock>"))->Exists())
140 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Piano//#KeyD/<STextBlock>"))->Exists())
```

<a id="sym-813883"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171002()
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [this]
145 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Documents//List"))->Exists())
146 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Documents//Tiles"))->Exists())
147 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1"))->Exists())
148 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#C1"))->Exists())
```

<a id="sym-813884"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 152 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171102()
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [this]
153 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists())
154 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Form//Rows//#A1//<SEditableText>"))->Exists())
```

<a id="sym-813885"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 158 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171202()
```

Лямбда AST · строки 158–162

```
157 Захват лямбды — [this]
159 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->Exists())
160 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->Exists())
161 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite//<SVerticalBox>//#KeyE/<STextBlock>"))->Exists())
```

<a id="sym-813886"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 165 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171302()
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — [this]
166 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#KeyE/<STextBlock>"))->Exists())
167 Вызывает TEST_TRUE(Driver->FindElement(By::Path("<SWindow>/<SOverlay>/<SVerticalBox>/<SVerticalBox>/<SAutomationDriverSpecSuite>"))->Exists())
```

<a id="sym-813887"></a>

## END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 171 · function

```
END_DEFINE_SPEC::__anon059a48170302::__anon059a48170802::__anon059a48171402()
```

Лямбда AST · строки 171–174

```
170 Захват лямбды — [this]
172 Вызывает TEST_TRUE(Driver->FindElement(By::Path("Form//<SMultiLineEditableTextBox>"))->Exists())
173 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Suite//#KeyA"))->Exists())
```

<a id="sym-813888"></a>

## END_DEFINE_SPEC::__anon059a48171502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 180 · function

```
END_DEFINE_SPEC::__anon059a48171502()
```

Лямбда AST · строки 180–270

```
179 Захват лямбды — [this]
181 Вызывает It("should fail to locate any elements if none exist with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Id("NotDefined"))->GetElements().Num(), 0); })
186 Вызывает Describe("By::Id", [this]() { It("should locate SWidgets with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Id("KeyD"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Id("DuplicateId"))->GetElements().Num(), 2); }); })
195 Вызывает Describe("By::Path", [this]() { It("should be capable of locating SWidgets by Tag", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Keyboard"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Key"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("TextBox"))->GetElements().Num(), 7); }); It("should be capable of locating SWidgets by a hierarchy of Tags", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Keyboard//Key"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("Form//TextBox"))->GetElements().Num(), 7); }); It("should be capable of locating SWidgets by Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Suite"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Piano"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#KeyA"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a hierarchy of Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#KeyA"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano//#KeyA"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by Type", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a hierarchy of Types", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>/<SVerticalBox>"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a mixed hierarchy of Ids and Types", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Piano//<STextBlock>"))->GetElements().Num(), 14); TEST_EQUAL(Driver->FindElements(By::Path("#Piano//#KeyD/<STextBlock>"))->GetElements().Num(), 1); }); It("should be capable of locating SWidgets by a hierarchy of Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Documents//List"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows"))->GetElements().Num(), 3); }); It("should be capable of locating SWidgets by a hierarchy of Types and Tags", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//<SEditableText>"))->GetElements().Num(), 6); }); It("should be capable of locating SWidgets by a hierarchy of Types, Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Documents//<SScrollBox>//Document"))->GetElements().Num(), 200); TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows//<SEditableText>"))->GetElements().Num(), 6); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//<SVerticalBox>//Key/<STextBlock>"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->GetElements().Num(), 1); }); It("should be capable of locating only descendants of a specific set of elements", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef UserForm = Driver->FindElement(By::Id("UserForm")); TEST_TRUE(UserForm->Exists()); TEST_EQUAL(Driver->FindElements(By::Path(UserForm, "Rows"))->GetElements().Num(), 3); }); })
```

<a id="sym-813889"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 182 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171602()
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [this]
183 Вызывает TEST_EQUAL(Driver->FindElements(By::Id("NotDefined"))->GetElements().Num(), 0)
```

<a id="sym-813890"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 187 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171702()
```

Лямбда AST · строки 187–193

```
186 Захват лямбды — [this]
188 Вызывает It("should locate SWidgets with the specified Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Id("KeyD"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Id("DuplicateId"))->GetElements().Num(), 2); })
```

<a id="sym-813891"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171702::__anon059a48171802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 189 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171702::__anon059a48171802()
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [this]
190 Вызывает TEST_EQUAL(Driver->FindElements(By::Id("KeyD"))->GetElements().Num(), 1)
191 Вызывает TEST_EQUAL(Driver->FindElements(By::Id("DuplicateId"))->GetElements().Num(), 2)
```

<a id="sym-813892"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 196 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902()
```

Лямбда AST · строки 196–269

```
195 Захват лямбды — [this]
197 Вызывает It("should be capable of locating SWidgets by Tag", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Keyboard"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Key"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("TextBox"))->GetElements().Num(), 7); })
204 Вызывает It("should be capable of locating SWidgets by a hierarchy of Tags", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Keyboard//Key"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("Form//TextBox"))->GetElements().Num(), 7); })
210 Вызывает It("should be capable of locating SWidgets by Id", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Suite"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Piano"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#KeyA"))->GetElements().Num(), 1); })
217 Вызывает It("should be capable of locating SWidgets by a hierarchy of Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#KeyA"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano//#KeyA"))->GetElements().Num(), 1); })
224 Вызывает It("should be capable of locating SWidgets by Type", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1); })
229 Вызывает It("should be capable of locating SWidgets by a hierarchy of Types", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>/<SVerticalBox>"))->GetElements().Num(), 1); })
235 Вызывает It("should be capable of locating SWidgets by a mixed hierarchy of Ids and Types", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Piano//<STextBlock>"))->GetElements().Num(), 14); TEST_EQUAL(Driver->FindElements(By::Path("#Piano//#KeyD/<STextBlock>"))->GetElements().Num(), 1); })
241 Вызывает It("should be capable of locating SWidgets by a hierarchy of Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Documents//List"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows"))->GetElements().Num(), 3); })
248 Вызывает It("should be capable of locating SWidgets by a hierarchy of Types and Tags", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//<SEditableText>"))->GetElements().Num(), 6); })
254 Вызывает It("should be capable of locating SWidgets by a hierarchy of Types, Tags and Ids", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::Path("#Documents//<SScrollBox>//Document"))->GetElements().Num(), 200); TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows//<SEditableText>"))->GetElements().Num(), 6); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//<SVerticalBox>//Key/<STextBlock>"))->GetElements().Num(), 7); TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->GetElements().Num(), 1); })
263 Вызывает It("should be capable of locating only descendants of a specific set of elements", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef UserForm = Driver->FindElement(By::Id("UserForm")); TEST_TRUE(UserForm->Exists()); TEST_EQUAL(Driver->FindElements(By::Path(UserForm, "Rows"))->GetElements().Num(), 3); })
```

<a id="sym-813893"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 198 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171a02()
```

Лямбда AST · строки 198–202

```
197 Захват лямбды — [this]
199 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("Keyboard"))->GetElements().Num(), 1)
200 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("Key"))->GetElements().Num(), 7)
201 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("TextBox"))->GetElements().Num(), 7)
```

<a id="sym-813894"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 205 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171b02()
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — [this]
206 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("Keyboard//Key"))->GetElements().Num(), 7)
207 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("Form//TextBox"))->GetElements().Num(), 7)
```

<a id="sym-813895"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 211 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171c02()
```

Лямбда AST · строки 211–215

```
210 Захват лямбды — [this]
212 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Suite"))->GetElements().Num(), 1)
213 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Piano"))->GetElements().Num(), 1)
214 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#KeyA"))->GetElements().Num(), 1)
```

<a id="sym-813896"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 218 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171d02()
```

Лямбда AST · строки 218–222

```
217 Захват лямбды — [this]
219 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano"))->GetElements().Num(), 1)
220 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#KeyA"))->GetElements().Num(), 1)
221 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Suite//#Piano//#KeyA"))->GetElements().Num(), 1)
```

<a id="sym-813897"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 225 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171e02()
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [this]
226 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1)
```

<a id="sym-813898"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 230 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48171f02()
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [this]
231 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("<SWindow>//<SAutomationDriverSpecSuite>"))->GetElements().Num(), 1)
232 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("<SAutomationDriverSpecSuite>/<SVerticalBox>"))->GetElements().Num(), 1)
```

<a id="sym-813899"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 236 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172002()
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — [this]
237 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Piano//<STextBlock>"))->GetElements().Num(), 14)
238 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Piano//#KeyD/<STextBlock>"))->GetElements().Num(), 1)
```

<a id="sym-813900"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172102()
```

Лямбда AST · строки 242–246

```
241 Захват лямбды — [this]
243 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Documents//List"))->GetElements().Num(), 1)
244 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1"))->GetElements().Num(), 1)
245 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows"))->GetElements().Num(), 3)
```

<a id="sym-813901"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 249 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172202()
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [this]
250 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1)
251 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("Form//Rows//<SEditableText>"))->GetElements().Num(), 6)
```

<a id="sym-813902"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 255 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172302()
```

Лямбда AST · строки 255–261

```
254 Захват лямбды — [this]
256 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Documents//<SScrollBox>//Document"))->GetElements().Num(), 200)
257 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#UserForm//Rows//<SEditableText>"))->GetElements().Num(), 6)
258 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Form//Rows//#A1//<SEditableText>"))->GetElements().Num(), 1)
259 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Suite//<SVerticalBox>//Key/<STextBlock>"))->GetElements().Num(), 7)
260 Вызывает TEST_EQUAL(Driver->FindElements(By::Path("#Suite//Keyboard//#KeyE/<STextBlock>"))->GetElements().Num(), 1)
```

<a id="sym-813903"></a>

## END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 264 · function

```
END_DEFINE_SPEC::__anon059a48171502::__anon059a48171902::__anon059a48172402()
```

Лямбда AST · строки 264–268

```
263 Захват лямбды — [this]
265 Объявляет — FDriverElementRef UserForm = Driver->FindElement(By::Id("UserForm"));
266 Вызывает TEST_TRUE(UserForm->Exists())
267 Вызывает TEST_EQUAL(Driver->FindElements(By::Path(UserForm, "Rows"))->GetElements().Num(), 3)
```

<a id="sym-813904"></a>

## END_DEFINE_SPEC::__anon059a48172502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 273 · function

```
END_DEFINE_SPEC::__anon059a48172502()
```

Лямбда AST · строки 273–406

```
272 Захват лямбды — [this]
274 Вызывает Describe("Equals", [this]() { static const FString ElementText = "Bb/A#"; static const FString ElementSubstringText = ElementText.LeftChop(1); static const FString ElementWrongCaseText = ElementText.ToLower(); It("should fail to locate an element if none exist with the specified text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists()); }); It("should fail to locate an element containing the specified substring in the text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists()); }); Describe("IgnoreCase", [this]() { It("should locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::IgnoreCase))->Exists()); }); It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::IgnoreCase))->Exists()); }); }); Describe("CaseSensitive", [this]() { It("should fail to locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::CaseSensitive))->Exists()); }); It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::CaseSensitive))->Exists()); }); }); Describe("Default", [this]() { It("should use case sensitive comparison by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText))->Exists()); TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText))->Exists()); }); }); It("should be capable of locating multiple elements", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::TextFilter::Equals(By::Path("Documents//<SButton>"), "Document 1", ESearchCase::CaseSensitive))->GetElements().Num(), 3); }); })
331 Вызывает Describe("Contains", [this]() { static const FString ElementText = "Bb/A#"; static const FString ElementSubstringText = ElementText.LeftChop(1); static const FString ElementWrongCaseSubstringText = ElementSubstringText.ToLower(); static const FString ElementLeftSubstringText = ElementText.LeftChop(1); static const FString ElementRightSubstringText = ElementText.RightChop(1); static const FString ElementCenterSubstringText = ElementText.LeftChop(1).RightChop(1); It("should fail to locate an element if none exist with the specified text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists()); }); It("should locate an element containing the specified substring at any position in the text", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementCenterSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText))->Exists()); }); Describe("IgnoreCase", [this]() { It("should locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::IgnoreCase))->Exists()); }); It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::IgnoreCase))->Exists()); }); }); Describe("CaseSensitive", [this]() { It("should fail to locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::CaseSensitive))->Exists()); }); It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::CaseSensitive))->Exists()); }); }); Describe("SearchDir", [this]() { It("should locate an element containing the specified substring by searching in both directions", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); }); }); Describe("Default", [this]() { It("should ignore case by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText))->Exists()); }); }); It("should be capable of locating multiple elements", EAsyncExecution::ThreadPool, [this]() { const FString ElementsSubstringText = "ocument 2"; const int32 ElementsNum = 12; // "Document 2", "Document 20", ..., "Document 29", "Document 200" TEST_EQUAL(Driver->FindElements(By::TextFilter::Contains(By::Path("#Documents//<SScrollBox>//<SButton>"), ElementsSubstringText, ESearchCase::CaseSensitive))->GetElements().Num(), ElementsNum); }); })
```

<a id="sym-813905"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 275 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602()
```

Лямбда AST · строки 275–329

```
274 Захват лямбды — [this]
276 Объявляет — static const FString ElementText = "Bb/A#";
277 Объявляет — static const FString ElementSubstringText = ElementText.LeftChop(1);
278 Объявляет — static const FString ElementWrongCaseText = ElementText.ToLower();
280 Вызывает It("should fail to locate an element if none exist with the specified text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists()); })
285 Вызывает It("should fail to locate an element containing the specified substring in the text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists()); })
290 Вызывает Describe("IgnoreCase", [this]() { It("should locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::IgnoreCase))->Exists()); }); It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::IgnoreCase))->Exists()); }); })
303 Вызывает Describe("CaseSensitive", [this]() { It("should fail to locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::CaseSensitive))->Exists()); }); It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::CaseSensitive))->Exists()); }); })
316 Вызывает Describe("Default", [this]() { It("should use case sensitive comparison by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText))->Exists()); TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText))->Exists()); }); })
325 Вызывает It("should be capable of locating multiple elements", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElements(By::TextFilter::Equals(By::Path("Documents//<SButton>"), "Document 1", ESearchCase::CaseSensitive))->GetElements().Num(), 3); })
```

<a id="sym-813906"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 281 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172702()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this]
282 Вызывает TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists())
```

<a id="sym-813907"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 286 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172802()
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Вызывает TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists())
```

<a id="sym-813908"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 291 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172902()
```

Лямбда AST · строки 291–301

```
290 Захват лямбды — [this]
292 Вызывает It("should locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::IgnoreCase))->Exists()); })
297 Вызывает It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::IgnoreCase))->Exists()); })
```

<a id="sym-813909"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172902::__anon059a48172a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 293 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172902::__anon059a48172a02()
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::IgnoreCase))->Exists())
```

<a id="sym-813910"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172902::__anon059a48172b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 298 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172902::__anon059a48172b02()
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [this]
299 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::IgnoreCase))->Exists())
```

<a id="sym-813911"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 304 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172c02()
```

Лямбда AST · строки 304–314

```
303 Захват лямбды — [this]
305 Вызывает It("should fail to locate an element with the specified text in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::CaseSensitive))->Exists()); })
310 Вызывает It("should locate an element with the specified text in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::CaseSensitive))->Exists()); })
```

<a id="sym-813912"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172c02::__anon059a48172d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 306 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172c02::__anon059a48172d02()
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this]
307 Вызывает TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText, ESearchCase::CaseSensitive))->Exists())
```

<a id="sym-813913"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172c02::__anon059a48172e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 311 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172c02::__anon059a48172e02()
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [this]
312 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText, ESearchCase::CaseSensitive))->Exists())
```

<a id="sym-813914"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 317 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172f02()
```

Лямбда AST · строки 317–323

```
316 Захват лямбды — [this]
318 Вызывает It("should use case sensitive comparison by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText))->Exists()); TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText))->Exists()); })
```

<a id="sym-813915"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172f02::__anon059a48173002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 319 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48172f02::__anon059a48173002()
```

Лямбда AST · строки 319–322

```
318 Захват лямбды — [this]
320 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementText))->Exists())
321 Вызывает TEST_FALSE(Driver->FindElement(By::TextFilter::Equals(By::Path("#Piano//<SButton>"), ElementWrongCaseText))->Exists())
```

<a id="sym-813916"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48173102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 326 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48172602::__anon059a48173102()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [this]
327 Вызывает TEST_EQUAL(Driver->FindElements(By::TextFilter::Equals(By::Path("Documents//<SButton>"), "Document 1", ESearchCase::CaseSensitive))->GetElements().Num(), 3)
```

<a id="sym-813917"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 332 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202()
```

Лямбда AST · строки 332–405

```
331 Захват лямбды — [this]
333 Объявляет — static const FString ElementText = "Bb/A#";
334 Объявляет — static const FString ElementSubstringText = ElementText.LeftChop(1);
335 Объявляет — static const FString ElementWrongCaseSubstringText = ElementSubstringText.ToLower();
337 Объявляет — static const FString ElementLeftSubstringText = ElementText.LeftChop(1);
338 Объявляет — static const FString ElementRightSubstringText = ElementText.RightChop(1);
339 Объявляет — static const FString ElementCenterSubstringText = ElementText.LeftChop(1).RightChop(1);
341 Вызывает It("should fail to locate an element if none exist with the specified text", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists()); })
346 Вызывает It("should locate an element containing the specified substring at any position in the text", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementCenterSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText))->Exists()); })
353 Вызывает Describe("IgnoreCase", [this]() { It("should locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::IgnoreCase))->Exists()); }); It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::IgnoreCase))->Exists()); }); })
366 Вызывает Describe("CaseSensitive", [this]() { It("should fail to locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::CaseSensitive))->Exists()); }); It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::CaseSensitive))->Exists()); }); })
379 Вызывает Describe("SearchDir", [this]() { It("should locate an element containing the specified substring by searching in both directions", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); }); })
390 Вызывает Describe("Default", [this]() { It("should ignore case by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText))->Exists()); }); })
399 Вызывает It("should be capable of locating multiple elements", EAsyncExecution::ThreadPool, [this]() { const FString ElementsSubstringText = "ocument 2"; const int32 ElementsNum = 12; // "Document 2", "Document 20", ..., "Document 29", "Document 200" TEST_EQUAL(Driver->FindElements(By::TextFilter::Contains(By::Path("#Documents//<SScrollBox>//<SButton>"), ElementsSubstringText, ESearchCase::CaseSensitive))->GetElements().Num(), ElementsNum); })
```

<a id="sym-813918"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 342 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173302()
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [this]
343 Вызывает TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), "NotDefined"))->Exists())
```

<a id="sym-813919"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 347 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173402()
```

Лямбда AST · строки 347–351

```
346 Захват лямбды — [this]
348 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText))->Exists())
349 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementCenterSubstringText))->Exists())
350 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText))->Exists())
```

<a id="sym-813920"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 354 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173502()
```

Лямбда AST · строки 354–364

```
353 Захват лямбды — [this]
355 Вызывает It("should locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::IgnoreCase))->Exists()); })
360 Вызывает It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::IgnoreCase))->Exists()); })
```

<a id="sym-813921"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173502::__anon059a48173602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 356 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173502::__anon059a48173602()
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [this]
357 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::IgnoreCase))->Exists())
```

<a id="sym-813922"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173502::__anon059a48173702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 361 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173502::__anon059a48173702()
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [this]
362 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::IgnoreCase))->Exists())
```

<a id="sym-813923"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 367 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173802()
```

Лямбда AST · строки 367–377

```
366 Захват лямбды — [this]
368 Вызывает It("should fail to locate an element containing the specified substring in a different case", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::CaseSensitive))->Exists()); })
373 Вызывает It("should locate an element containing the specified substring in the proper case", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::CaseSensitive))->Exists()); })
```

<a id="sym-813924"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173802::__anon059a48173902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 369 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173802::__anon059a48173902()
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [this]
370 Вызывает TEST_FALSE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText, ESearchCase::CaseSensitive))->Exists())
```

<a id="sym-813925"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173802::__anon059a48173a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 374 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173802::__anon059a48173a02()
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [this]
375 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText, ESearchCase::CaseSensitive))->Exists())
```

<a id="sym-813926"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 380 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173b02()
```

Лямбда AST · строки 380–388

```
379 Захват лямбды — [this]
381 Вызывает It("should locate an element containing the specified substring by searching in both directions", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists()); })
```

<a id="sym-813927"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173b02::__anon059a48173c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 382 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173b02::__anon059a48173c02()
```

Лямбда AST · строки 382–387

```
381 Захват лямбды — [this]
383 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists())
384 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementLeftSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists())
385 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromStart))->Exists())
386 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementRightSubstringText, ESearchCase::CaseSensitive, ESearchDir::FromEnd))->Exists())
```

<a id="sym-813928"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 391 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173d02()
```

Лямбда AST · строки 391–397

```
390 Захват лямбды — [this]
392 Вызывает It("should ignore case by default", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists()); TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText))->Exists()); })
```

<a id="sym-813929"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173d02::__anon059a48173e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 393 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173d02::__anon059a48173e02()
```

Лямбда AST · строки 393–396

```
392 Захват лямбды — [this]
394 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementSubstringText))->Exists())
395 Вызывает TEST_TRUE(Driver->FindElement(By::TextFilter::Contains(By::Path("#Piano//<SButton>"), ElementWrongCaseSubstringText))->Exists())
```

<a id="sym-813930"></a>

## END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 400 · function

```
END_DEFINE_SPEC::__anon059a48172502::__anon059a48173202::__anon059a48173f02()
```

Лямбда AST · строки 400–404

```
399 Захват лямбды — [this]
401 Объявляет — const FString ElementsSubstringText = "ocument 2";
402 Объявляет — const int32 ElementsNum = 12;
403 Вызывает TEST_EQUAL(Driver->FindElements(By::TextFilter::Contains(By::Path("#Documents//<SScrollBox>//<SButton>"), ElementsSubstringText, ESearchCase::CaseSensitive))->GetElements().Num(), ElementsNum)
```

<a id="sym-813931"></a>

## END_DEFINE_SPEC::__anon059a48174002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 409 · function

```
END_DEFINE_SPEC::__anon059a48174002()
```

Лямбда AST с фрагментами · строки 409–1199

```
408 Захват лямбды — [this]
410 Вызывает Describe("Hover", [this]() { It("should move the cursor over the element", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("KeyE"))->Hover()); }); Describe("attempt to scroll the element into view (Scrolling Down) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150"))->Hover()); }); }); Describe("attempt to scroll the element into view (Scrolling Up) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50"))->Hover()); }); }); })
448 Вызывает Describe("IsHovered", [this]() { It("should return true if the element is a SWidget currently under the cursor", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyC"))->Hover(); TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsHovered()); }); It("should return false if the element is a SWidget not currently under the cursor", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyB"))->Hover(); TEST_FALSE(Driver->FindElement(By::Id("KeyC"))->IsHovered()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsHovered()); }); })
468 Вызывает Describe("Click", [this]() { It("should simulate a cursor move and click on a valid tagged widget", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyG"))->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G")); }); It("should simulate a cursor move and click on multiple valid tagged widgets", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyA"))->Click(); Driver->FindElement(By::Id("KeyB"))->Click(); Driver->FindElement(By::Id("KeyC"))->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABC")); }); It("should simulate a cursor move and click on multiple valid tagged widgets, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyC")) .Click(KeyB) .Click(KeyA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CBA")); }); It("should simulate a cursor move and click and wait for the element to become interactable", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE")); SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5)); KeyE->Click(); Driver->Wait(FTimespan::FromSeconds(2)); KeyE->Click(); SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE")); }); It("should simulate a cursor move and click and wait for the element to become visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } ); KeyC->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("C")); }); })
544 Вызывает Describe("DoubleClick", [this]() { It("should simulate a cursor move and double click on a valid tagged widget", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyB"))->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB")); }); It("should simulate a cursor move and click on multiple valid tagged widgets", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyA"))->DoubleClick(); Driver->FindElement(By::Id("KeyB"))->DoubleClick(); Driver->FindElement(By::Id("KeyC"))->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("AABBCC")); }); It("should simulate a cursor move and click on multiple valid tagged widgets, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(By::Id("KeyC")) .DoubleClick(KeyB) .DoubleClick(KeyA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CCBBAA")); }); It("should simulate a cursor move and click and wait for the element to become interactable", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE")); SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5)); KeyE->DoubleClick(); KeyE->DoubleClick(); SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE")); }); It("should simulate a cursor move and click and wait for the element to become visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } ); KeyC->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CC")); }); })
618 Вызывает Describe("ScrollBy", [this]() { Describe("should simulate a mouse wheel event at the current cursor position by the specified negative delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollBy(-1)); TEST_FALSE(Element->IsScrolledToBeginning()); }); }); Describe("should simulate a mouse wheel event at the current cursor position by the specified positive delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollBy(1)); TEST_FALSE(Element->IsScrolledToEnd()); }); }); })
655 Вызывает Describe("ScrollToBeginning", [this]() { Describe("should move the cursor over the element and simulate a positive delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning(1)); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); Describe("should move the cursor over the element and simulate positive delta mouse wheel events until the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning()); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); })
692 Вызывает Describe("ScrollToBeginningUntil", [this]() { Describe("should move the cursor over the element and simulate positive mouse wheel events until the specified sub-element is visible or the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document150")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToBeginningUntil(Document)); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the beginning and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToBeginningUntil(Document)); }); }); })
732 Вызывает Describe("ScrollToEnd", [this]() { Describe("should move the cursor over the element and simulate a negative delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd(1)); TEST_TRUE(Element->IsScrolledToEnd()); }); }); Describe("should move the cursor over the element and simulate negative delta mouse wheel events until the end is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd()); TEST_TRUE(Element->IsScrolledToEnd()); }); }); })
769 Вызывает Describe("ScrollToEndUntil", [this]() { Describe("should move the cursor over the element and simulate a mouse wheel events until the specified sub-element is visible", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document50")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToEndUntil(Document)); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the end and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToEndUntil(Document)); }); }); })
808 Вызывает Describe("Type", [this]() { It("should focus the element and type the characters of the specified string", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("A1")); Element->Type(TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); }); It("should focus the element and type the specified FKey", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("A2")); Element->Type(EKeys::Z); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("Z")); }); It("should focus the element and type the specified array of FKeys", EAsyncExecution::ThreadPool, [this]() { TArray<FKey> Keys; Keys.Add(EKeys::Z); Keys.Add(EKeys::Y); Keys.Add(EKeys::X); Keys.Add(EKeys::W); Keys.Add(EKeys::V); Keys.Add(EKeys::U); Keys.Add(EKeys::T); Keys.Add(EKeys::S); Keys.Add(EKeys::R); Keys.Add(EKeys::Q); Keys.Add(EKeys::P); Keys.Add(EKeys::O); Keys.Add(EKeys::N); Keys.Add(EKeys::M); Keys.Add(EKeys::L); Keys.Add(EKeys::K); Keys.Add(EKeys::J); Keys.Add(EKeys::I); Keys.Add(EKeys::H); Keys.Add(EKeys::G); Keys.Add(EKeys::F); Keys.Add(EKeys::E); Keys.Add(EKeys::D); Keys.Add(EKeys::C); Keys.Add(EKeys::B); Keys.Add(EKeys::A); Driver->FindElement(By::Id("B1"))->Type(Keys); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("ZYXWVUTSRQPONMLKJIHGFEDCBA")); }); It("should focus the element and type the characters of the specified string including tabs", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("A1"))->Type(TEXT("ABCD\tEFGH\tIJKL\tMNOP\tQRST\tUVWXYZ")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCD")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("EFGH")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("IJKL")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B2), TEXT("MNOP")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C1), TEXT("QRST")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("UVWXYZ")); }); })
870 Вызывает Describe("Press", [this]() { It("should focus the element and simulate a key down event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("B1")); Element->Press(EKeys::LeftShift); Element->Press(EKeys::LeftControl); Element->Press(EKeys::LeftAlt); Element->Press(EKeys::RightShift); Element->Press(EKeys::RightControl); Element->Press(EKeys::RightAlt); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_TRUE(ModifierKeys.IsLeftShiftDown()); TEST_TRUE(ModifierKeys.IsLeftControlDown()); TEST_TRUE(ModifierKeys.IsLeftAltDown()); TEST_TRUE(ModifierKeys.IsRightShiftDown()); TEST_TRUE(ModifierKeys.IsRightControlDown()); TEST_TRUE(ModifierKeys.IsRightAltDown()); TEST_TRUE(Element->HasFocusedDescendants()); }); It("should focus the element and cause pressed modifier keys to affect subsequent keys", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef D1 = Driver->FindElement(By::Id("D1")); D1->Type(TEXT("12aBc34")); D1->Type(EKeys::Home); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Press(EKeys::LeftShift); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Release(EKeys::LeftShift); D1->TypeChord(EKeys::LeftControl, EKeys::X); TEST_TRUE(D1->HasFocusedDescendants()); D1->TypeChord(EKeys::LeftShift, EKeys::Tab); FDriverElementRef C2 = Driver->FindElement(By::Id("C2")); C2->TypeChord(EKeys::LeftControl, EKeys::V); TEST_TRUE(C2->HasFocusedDescendants()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("1234")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("aBc")); TEST_TRUE(C2->HasFocusedDescendants()); }); It("should focus the element and also simulate a new character event when provided a key that maps to a char", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Press(EKeys::A); Element->Release(EKeys::A); Element->Press(EKeys::One); Element->Release(EKeys::One); Element->Press(TEXT('\x00E6')); Element->Release(TEXT('\x00E6')); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); }); It("should focus the element and also simulate a mouse down at the cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Press(EMouseButtons::Left); Element->Release(EMouseButtons::Left); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D")); }); })
942 Вызывает Describe("Release", [this]() { It("should focus the element and simulate a key up event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Press(EKeys::LeftShift); Element->Press(EKeys::LeftControl); Element->Press(EKeys::LeftAlt); Element->Press(EKeys::RightShift); Element->Press(EKeys::RightControl); Element->Press(EKeys::RightAlt); Element->Release(EKeys::LeftShift); Element->Release(EKeys::LeftControl); Element->Release(EKeys::LeftAlt); Element->Release(EKeys::RightShift); Element->Release(EKeys::RightControl); Element->Release(EKeys::RightAlt); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_FALSE(ModifierKeys.IsLeftShiftDown()); TEST_FALSE(ModifierKeys.IsLeftControlDown()); TEST_FALSE(ModifierKeys.IsLeftAltDown()); TEST_FALSE(ModifierKeys.IsRightShiftDown()); TEST_FALSE(ModifierKeys.IsRightControlDown()); TEST_FALSE(ModifierKeys.IsRightAltDown()); Element->Press(EKeys::A); Element->Release(EKeys::A); Element->Press(EKeys::One); Element->Release(EKeys::One); Element->Press(TEXT('\x00E6')); Element->Release(TEXT('\x00E6')); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); }); It("should focus the element and also simulate a mouse up at the cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Press(EMouseButtons::Left); Element->Release(EMouseButtons::Left); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D")); }); })
991 Вызывает Describe("Focus", [this]() { It("should change the default user focus to the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Focus(); TEST_TRUE(Element->IsFocused()); }); })
1002 Вызывает Describe("CanFocus", [this]() { It("should return true if the element is a SWidget that can be focused", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("C2"))->CanFocus()); }); It("should return false if the element is a SWidget that can not be focused", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("Suite"))->CanFocus()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->CanFocus()); }); })
1020 Вызывает Describe("IsFocused", [this]() { It("should return true if the element is a SWidget that is currently the users focus", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyC"))->Focus(); TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsFocused()); }); It("should return false if the element is a SWidget that is not currently the users focus", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("C2"))->Focus(); TEST_FALSE(Driver->FindElement(By::Id("Suite"))->IsFocused()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsFocused()); }); })
1040 Вызывает Describe("Exists", [this]() { It("should return true if the element can locate a matching SWidget", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("Piano"))->Exists()); }); It("should return false if the element can not locate a matching SWidget", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->Exists()); }); })
1053 Вызывает Describe("IsVisible", [this]() { It("should return true if the element is currently visible in the SWidget DOM being displayed", EAsyncExecution::ThreadPool, [this]() { Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_TRUE(Driver->FindElement(By::Id("Piano"))->IsVisible()); }); It("should return false if the element is not currently visible in the SWidget DOM being displayed", EAsyncExecution::ThreadPool, [this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Hidden); Driver->Wait(Until::ElementIsHidden(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_FALSE(Driver->FindElement(By::Id("Piano"))->IsVisible()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsVisible()); }); })
1074 Вызывает Describe("IsInteractable", [this]() { It("should return true if the element is a currently enabled SWidget", EAsyncExecution::ThreadPool, [this]() { Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_TRUE(Driver->FindElement(By::Id("KeyB"))->IsInteractable()); }); It("should return false if the element is a currently not enabled SWidget", EAsyncExecution::ThreadPool, [this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5)); Driver->FindElement(By::Id("KeyB"))->Click(); TEST_FALSE(Driver->FindElement(By::Id("KeyB"))->IsInteractable()); }); It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsInteractable()); }); })
1095 Вызывает Describe("GetAbsolutePosition", [this]() { LatentIt("should return the absolute screen space position of the SWidget element", EAsyncExecution::ThreadPool, [this](const FDoneDelegate& Done) { FVector2D ElementPosition = Driver->FindElement(By::Id("KeyF"))->GetAbsolutePosition(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementPosition, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementPosition, FVector2D(WidgetPath.Widgets.Last().Geometry.LocalToAbsolute(FVector2f::ZeroVector))); } Done.Execute(); } ); }); It("should return a ZeroVector if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetAbsolutePosition(), FVector2D::ZeroVector); }); })
1127 Вызывает Describe("GetSize", [this]() { LatentIt("should return the screen space size of the SWidget element", EAsyncExecution::ThreadPool, [this](const FDoneDelegate& Done) { FVector2D ElementSize = Driver->FindElement(By::Id("KeyF"))->GetSize(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementSize, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementSize, FVector2D(WidgetPath.Widgets.Last().Geometry.GetLocalSize())); } Done.Execute(); } ); }); It("should return a ZeroVector if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetSize(), FVector2D::ZeroVector); }); })
1159 Вызывает Describe("GetText", [this]() { It("should return the text displayed by a specified STextBlock element", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyG")) .Click(By::Id("KeyF")) .Click(By::Id("KeyE")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->FindElement(By::Id("KeySequence"))->GetText().ToString(), TEXT("GFE")) }); It("should return the text displayed by a specified SMultiLineEditableTextBox element", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\r\ndef\r\nghi")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->FindElement(By::Id("D1"))->GetText().ToString(), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi"))) }); It("should return a empty text if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetText().ToString(), FString()); }); It("should return all text values if the element displays multiple pieces of text", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("Piano"))->GetText().ToString(), *(FString(TEXT("Ab/G#")) + LINE_TERMINATOR + TEXT("Gb/F#") + LINE_TERMINATOR + TEXT("Fb/E#") + LINE_TERMINATOR + TEXT("Eb/D#") + LINE_TERMINATOR + TEXT("Db/C#") + LINE_TERMINATOR + TEXT("Cb/B#") + LINE_TERMINATOR + TEXT("Bb/A#") + LINE_TERMINATOR + TEXT("G") + LINE_TERMINATOR + TEXT("F") + LINE_TERMINATOR + TEXT("E") + LINE_TERMINATOR + TEXT("D") + LINE_TERMINATOR + TEXT("C") + LINE_TERMINATOR + TEXT("B") + LINE_TERMINATOR + TEXT("A"))); }); It("should return the text value of the single child text SWidget of the specified element", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("KeyA"))->GetText().ToString(), TEXT("A")); }); })
```

<a id="sym-813932"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 411 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102()
```

Лямбда AST · строки 411–446

```
410 Захват лямбды — [this]
412 Вызывает It("should move the cursor over the element", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("KeyE"))->Hover()); })
417 Вызывает Describe("attempt to scroll the element into view (Scrolling Down) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150"))->Hover()); }); })
432 Вызывает Describe("attempt to scroll the element into view (Scrolling Up) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50"))->Hover()); }); })
```

<a id="sym-813933"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 413 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174202()
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [this]
414 Вызывает TEST_TRUE(Driver->FindElement(By::Id("KeyE"))->Hover())
```

<a id="sym-813934"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 418 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174302()
```

Лямбда AST · строки 418–430

```
417 Захват лямбды — [this]
419 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
423 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150"))->Hover()); })
```

<a id="sym-813935"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174302::__anon059a48174402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 419 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174302::__anon059a48174402()
```

Лямбда AST · строки 419–421

```
419 Захват лямбды — [this]
420 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-813936"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174302::__anon059a48174502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 424 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174302::__anon059a48174502()
```

Лямбда AST · строки 424–429

```
423 Захват лямбды — [this]
425 Объявляет — FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>"));
426 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3)))
428 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150"))->Hover())
```

<a id="sym-813937"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 433 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174602()
```

Лямбда AST · строки 433–445

```
432 Захват лямбды — [this]
434 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
438 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50"))->Hover()); })
```

<a id="sym-813938"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174602::__anon059a48174702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 434 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174602::__anon059a48174702()
```

Лямбда AST · строки 434–436

```
434 Захват лямбды — [this]
435 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-813939"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174602::__anon059a48174802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 439 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174102::__anon059a48174602::__anon059a48174802()
```

Лямбда AST · строки 439–444

```
438 Захват лямбды — [this]
440 Объявляет — FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>"));
441 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3)))
443 Вызывает TEST_TRUE(Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50"))->Hover())
```

<a id="sym-813940"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 449 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902()
```

Лямбда AST · строки 449–466

```
448 Захват лямбды — [this]
450 Вызывает It("should return true if the element is a SWidget currently under the cursor", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyC"))->Hover(); TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsHovered()); })
456 Вызывает It("should return false if the element is a SWidget not currently under the cursor", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyB"))->Hover(); TEST_FALSE(Driver->FindElement(By::Id("KeyC"))->IsHovered()); })
462 Вызывает It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsHovered()); })
```

<a id="sym-813941"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902::__anon059a48174a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 451 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902::__anon059a48174a02()
```

Лямбда AST · строки 451–454

```
450 Захват лямбды — [this]
452 Вызывает Driver->FindElement(By::Id("KeyC"))->Hover()
453 Вызывает TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsHovered())
```

<a id="sym-813942"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902::__anon059a48174b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 457 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902::__anon059a48174b02()
```

Лямбда AST · строки 457–460

```
456 Захват лямбды — [this]
458 Вызывает Driver->FindElement(By::Id("KeyB"))->Hover()
459 Вызывает TEST_FALSE(Driver->FindElement(By::Id("KeyC"))->IsHovered())
```

<a id="sym-813943"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902::__anon059a48174c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 463 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174902::__anon059a48174c02()
```

Лямбда AST · строки 463–465

```
462 Захват лямбды — [this]
464 Вызывает TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsHovered())
```

<a id="sym-813944"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 469 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02()
```

Лямбда AST · строки 469–542

```
468 Захват лямбды — [this]
470 Вызывает It("should simulate a cursor move and click on a valid tagged widget", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyG"))->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G")); })
476 Вызывает It("should simulate a cursor move and click on multiple valid tagged widgets", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyA"))->Click(); Driver->FindElement(By::Id("KeyB"))->Click(); Driver->FindElement(By::Id("KeyC"))->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABC")); })
485 Вызывает It("should simulate a cursor move and click on multiple valid tagged widgets, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyC")) .Click(KeyB) .Click(KeyA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CBA")); })
500 Вызывает It("should simulate a cursor move and click and wait for the element to become interactable", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE")); SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5)); KeyE->Click(); Driver->Wait(FTimespan::FromSeconds(2)); KeyE->Click(); SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE")); })
513 Вызывает It("should simulate a cursor move and click and wait for the element to become visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } ); KeyC->Click(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("C")); })
```

<a id="sym-813945"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48174e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 471 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48174e02()
```

Лямбда AST · строки 471–474

```
470 Захват лямбды — [this]
472 Вызывает Driver->FindElement(By::Id("KeyG"))->Click()
473 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G"))
```

<a id="sym-813946"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48174f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 477 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48174f02()
```

Лямбда AST · строки 477–483

```
476 Захват лямбды — [this]
478 Вызывает Driver->FindElement(By::Id("KeyA"))->Click()
479 Вызывает Driver->FindElement(By::Id("KeyB"))->Click()
480 Вызывает Driver->FindElement(By::Id("KeyC"))->Click()
482 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABC"))
```

<a id="sym-813947"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 486 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175002()
```

Лямбда AST · строки 486–498

```
485 Захват лямбды — [this]
487 Объявляет — FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA"));
488 Объявляет — FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB"));
490 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
491 Вызывает Sequence->Actions() .Click(By::Id("KeyC")) .Click(KeyB) .Click(KeyA)
496 Вызывает TEST_TRUE(Sequence->Perform())
497 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CBA"))
```

<a id="sym-813948"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 501 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175102()
```

Лямбда AST · строки 501–511

```
500 Захват лямбды — [this]
502 Объявляет — FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE"));
504 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5))
505 Вызывает KeyE->Click()
506 Вызывает Driver->Wait(FTimespan::FromSeconds(2))
507 Вызывает KeyE->Click()
508 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::Zero())
510 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE"))
```

<a id="sym-813949"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 514 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175202()
```

Лямбда AST · строки 514–541

```
513 Захват лямбды — [this]
515 Объявляет — FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC"));
517 Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed)
519 Объявляет — TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32);
520 Объявляет — TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker;
521 Вызывает AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } )
539 Вызывает KeyC->Click()
540 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("C"))
```

<a id="sym-813950"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175202::__anon059a48175302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 524 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175202::__anon059a48175302()
```

Лямбда AST · строки 524–537

```
523 Захват лямбды — [this, WeakExistenceChecker]
525 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin();
526 Если (ExistenceChecker.IsValid())
528   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5)
```

<a id="sym-813951"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175202::__anon059a48175302::__anon059a48175402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 528 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48174d02::__anon059a48175202::__anon059a48175302::__anon059a48175402(float Delta)
```

Лямбда AST · строки 528–535

```
528 Захват лямбды — [this, WeakExistenceChecker]
529 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin();
530 Если (TickerExistenceChecker.IsValid())
532   Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Visible)
534 Возвращает false
```

<a id="sym-813952"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 545 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502()
```

Лямбда AST · строки 545–616

```
544 Захват лямбды — [this]
546 Вызывает It("should simulate a cursor move and double click on a valid tagged widget", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyB"))->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB")); })
552 Вызывает It("should simulate a cursor move and click on multiple valid tagged widgets", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyA"))->DoubleClick(); Driver->FindElement(By::Id("KeyB"))->DoubleClick(); Driver->FindElement(By::Id("KeyC"))->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("AABBCC")); })
560 Вызывает It("should simulate a cursor move and click on multiple valid tagged widgets, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(By::Id("KeyC")) .DoubleClick(KeyB) .DoubleClick(KeyA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CCBBAA")); })
575 Вызывает It("should simulate a cursor move and click and wait for the element to become interactable", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE")); SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5)); KeyE->DoubleClick(); KeyE->DoubleClick(); SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE")); })
587 Вызывает It("should simulate a cursor move and click and wait for the element to become visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } ); KeyC->DoubleClick(); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CC")); })
```

<a id="sym-813953"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 547 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175602()
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — [this]
548 Вызывает Driver->FindElement(By::Id("KeyB"))->DoubleClick()
549 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB"))
```

<a id="sym-813954"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 553 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175702()
```

Лямбда AST · строки 553–558

```
552 Захват лямбды — [this]
554 Вызывает Driver->FindElement(By::Id("KeyA"))->DoubleClick()
555 Вызывает Driver->FindElement(By::Id("KeyB"))->DoubleClick()
556 Вызывает Driver->FindElement(By::Id("KeyC"))->DoubleClick()
557 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("AABBCC"))
```

<a id="sym-813955"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 561 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175802()
```

Лямбда AST · строки 561–573

```
560 Захват лямбды — [this]
562 Объявляет — FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA"));
563 Объявляет — FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB"));
565 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
566 Вызывает Sequence->Actions() .DoubleClick(By::Id("KeyC")) .DoubleClick(KeyB) .DoubleClick(KeyA)
571 Вызывает TEST_TRUE(Sequence->Perform())
572 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CCBBAA"))
```

<a id="sym-813956"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 576 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175902()
```

Лямбда AST · строки 576–585

```
575 Захват лямбды — [this]
577 Объявляет — FDriverElementRef KeyE = Driver->FindElement(By::Id("KeyE"));
579 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(1.5))
580 Вызывает KeyE->DoubleClick()
581 Вызывает KeyE->DoubleClick()
582 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::Zero())
584 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("EE"))
```

<a id="sym-813957"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 588 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175a02()
```

Лямбда AST · строки 588–615

```
587 Захват лямбды — [this]
589 Объявляет — FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC"));
591 Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed)
593 Объявляет — TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32);
594 Объявляет — TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker;
595 Вызывает AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5); } } )
613 Вызывает KeyC->DoubleClick()
614 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("CC"))
```

<a id="sym-813958"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175a02::__anon059a48175b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 598 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175a02::__anon059a48175b02()
```

Лямбда AST · строки 598–611

```
597 Захват лямбды — [this, WeakExistenceChecker]
599 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin();
600 Если (ExistenceChecker.IsValid())
602   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 1.5)
```

<a id="sym-813959"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175a02::__anon059a48175b02::__anon059a48175c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 602 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175502::__anon059a48175a02::__anon059a48175b02::__anon059a48175c02(float Delta)
```

Лямбда AST · строки 602–609

```
602 Захват лямбды — [this, WeakExistenceChecker]
603 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin();
604 Если (TickerExistenceChecker.IsValid())
606   Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Visible)
608 Возвращает false
```

<a id="sym-813960"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 619 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02()
```

Лямбда AST · строки 619–653

```
618 Захват лямбды — [this]
620 Вызывает Describe("should simulate a mouse wheel event at the current cursor position by the specified negative delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollBy(-1)); TEST_FALSE(Element->IsScrolledToBeginning()); }); })
637 Вызывает Describe("should simulate a mouse wheel event at the current cursor position by the specified positive delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollBy(1)); TEST_FALSE(Element->IsScrolledToEnd()); }); })
```

<a id="sym-813961"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48175e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 621 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48175e02()
```

Лямбда AST · строки 621–635

```
620 Захват лямбды — [this]
622 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
626 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollBy(-1)); TEST_FALSE(Element->IsScrolledToBeginning()); })
```

<a id="sym-813962"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48175e02::__anon059a48175f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 622 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48175e02::__anon059a48175f02()
```

Лямбда AST · строки 622–624

```
622 Захват лямбды — [this]
623 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-813963"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48175e02::__anon059a48176002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 627 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48175e02::__anon059a48176002()
```

Лямбда AST · строки 627–634

```
626 Захват лямбды — [this]
628 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
629 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
631 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
632 Вызывает TEST_TRUE(Element->ScrollBy(-1))
633 Вызывает TEST_FALSE(Element->IsScrolledToBeginning())
```

<a id="sym-813964"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48176102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 638 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48176102()
```

Лямбда AST · строки 638–652

```
637 Захват лямбды — [this]
639 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
643 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollBy(1)); TEST_FALSE(Element->IsScrolledToEnd()); })
```

<a id="sym-813965"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48176102::__anon059a48176202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 639 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48176102::__anon059a48176202()
```

Лямбда AST · строки 639–641

```
639 Захват лямбды — [this]
640 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-813966"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48176102::__anon059a48176302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 644 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48175d02::__anon059a48176102::__anon059a48176302()
```

Лямбда AST · строки 644–651

```
643 Захват лямбды — [this]
645 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
646 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
648 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
649 Вызывает TEST_TRUE(Element->ScrollBy(1))
650 Вызывает TEST_FALSE(Element->IsScrolledToEnd())
```

<a id="sym-813967"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 656 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402()
```

Лямбда AST · строки 656–690

```
655 Захват лямбды — [this]
657 Вызывает Describe("should move the cursor over the element and simulate a positive delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning(1)); TEST_TRUE(Element->IsScrolledToBeginning()); }); })
674 Вызывает Describe("should move the cursor over the element and simulate positive delta mouse wheel events until the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning()); TEST_TRUE(Element->IsScrolledToBeginning()); }); })
```

<a id="sym-813968"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 658 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176502()
```

Лямбда AST · строки 658–672

```
657 Захват лямбды — [this]
659 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
663 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning(1)); TEST_TRUE(Element->IsScrolledToBeginning()); })
```

<a id="sym-813969"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176502::__anon059a48176602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 659 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176502::__anon059a48176602()
```

Лямбда AST · строки 659–661

```
659 Захват лямбды — [this]
660 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-813970"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176502::__anon059a48176702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 664 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176502::__anon059a48176702()
```

Лямбда AST · строки 664–671

```
663 Захват лямбды — [this]
665 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
666 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
668 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
669 Вызывает TEST_TRUE(Element->ScrollToBeginning(1))
670 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
```

<a id="sym-813971"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 675 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176802()
```

Лямбда AST · строки 675–689

```
674 Захват лямбды — [this]
676 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
680 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); TEST_TRUE(Element->ScrollToBeginning()); TEST_TRUE(Element->IsScrolledToBeginning()); })
```

<a id="sym-813972"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176802::__anon059a48176902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 676 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176802::__anon059a48176902()
```

Лямбда AST · строки 676–678

```
676 Захват лямбды — [this]
677 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-813973"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176802::__anon059a48176a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 681 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176402::__anon059a48176802::__anon059a48176a02()
```

Лямбда AST · строки 681–688

```
680 Захват лямбды — [this]
682 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
683 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
685 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
686 Вызывает TEST_TRUE(Element->ScrollToBeginning())
687 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
```

<a id="sym-813974"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 693 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02()
```

Лямбда AST · строки 693–730

```
692 Захват лямбды — [this]
694 Вызывает Describe("should move the cursor over the element and simulate positive mouse wheel events until the specified sub-element is visible or the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document150")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToBeginningUntil(Document)); TEST_TRUE(Document->IsVisible()); }); })
714 Вызывает Describe("should fail if scrollable element reaches the beginning and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToBeginningUntil(Document)); }); })
```

<a id="sym-813975"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 695 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176c02()
```

Лямбда AST · строки 695–712

```
694 Захват лямбды — [this]
696 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
700 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document150")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToBeginningUntil(Document)); TEST_TRUE(Document->IsVisible()); })
```

<a id="sym-813976"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176c02::__anon059a48176d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 696 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176c02::__anon059a48176d02()
```

Лямбда AST · строки 696–698

```
696 Захват лямбды — [this]
697 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-813977"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176c02::__anon059a48176e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 701 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176c02::__anon059a48176e02()
```

Лямбда AST · строки 701–711

```
700 Захват лямбды — [this]
702 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
703 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
704 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
706 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document150"));
707 Вызывает TEST_FALSE(Document->Exists())
709 Вызывает TEST_TRUE(Element->ScrollToBeginningUntil(Document))
710 Вызывает TEST_TRUE(Document->IsVisible())
```

<a id="sym-813978"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 715 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176f02()
```

Лямбда AST · строки 715–729

```
714 Захват лямбды — [this]
716 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
720 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToBeginningUntil(Document)); })
```

<a id="sym-813979"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176f02::__anon059a48177002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 716 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176f02::__anon059a48177002()
```

Лямбда AST · строки 716–718

```
716 Захват лямбды — [this]
717 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-813980"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176f02::__anon059a48177102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 721 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48176b02::__anon059a48176f02::__anon059a48177102()
```

Лямбда AST · строки 721–728

```
720 Захват лямбды — [this]
722 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
723 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
724 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
726 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined"));
727 Вызывает TEST_FALSE(Element->ScrollToBeginningUntil(Document))
```

<a id="sym-813981"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 733 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202()
```

Лямбда AST · строки 733–767

```
732 Захват лямбды — [this]
734 Вызывает Describe("should move the cursor over the element and simulate a negative delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd(1)); TEST_TRUE(Element->IsScrolledToEnd()); }); })
751 Вызывает Describe("should move the cursor over the element and simulate negative delta mouse wheel events until the end is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd()); TEST_TRUE(Element->IsScrolledToEnd()); }); })
```

<a id="sym-813982"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 735 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177302()
```

Лямбда AST · строки 735–749

```
734 Захват лямбды — [this]
736 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
740 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd(1)); TEST_TRUE(Element->IsScrolledToEnd()); })
```

<a id="sym-813983"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177302::__anon059a48177402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 736 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177302::__anon059a48177402()
```

Лямбда AST · строки 736–738

```
736 Захват лямбды — [this]
737 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-813984"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177302::__anon059a48177502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 741 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177302::__anon059a48177502()
```

Лямбда AST · строки 741–748

```
740 Захват лямбды — [this]
742 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
743 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
745 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
746 Вызывает TEST_TRUE(Element->ScrollToEnd(1))
747 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
```

<a id="sym-813985"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 752 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177602()
```

Лямбда AST · строки 752–766

```
751 Захват лямбды — [this]
753 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
757 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); TEST_TRUE(Element->ScrollToEnd()); TEST_TRUE(Element->IsScrolledToEnd()); })
```

<a id="sym-813986"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177602::__anon059a48177702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 753 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177602::__anon059a48177702()
```

Лямбда AST · строки 753–755

```
753 Захват лямбды — [this]
754 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-813987"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177602::__anon059a48177802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 758 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177202::__anon059a48177602::__anon059a48177802()
```

Лямбда AST · строки 758–765

```
757 Захват лямбды — [this]
759 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
760 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
762 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
763 Вызывает TEST_TRUE(Element->ScrollToEnd())
764 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
```

<a id="sym-813988"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 770 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902()
```

Лямбда AST · строки 770–806

```
769 Захват лямбды — [this]
771 Вызывает Describe("should move the cursor over the element and simulate a mouse wheel events until the specified sub-element is visible", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document50")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToEndUntil(Document)); TEST_TRUE(Document->IsVisible()); }); })
790 Вызывает Describe("should fail if scrollable element reaches the end and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToEndUntil(Document)); }); })
```

<a id="sym-813989"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 772 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177a02()
```

Лямбда AST · строки 772–788

```
771 Захват лямбды — [this]
773 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
777 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document50")); TEST_FALSE(Document->Exists()); TEST_TRUE(Element->ScrollToEndUntil(Document)); TEST_TRUE(Document->IsVisible()); })
```

<a id="sym-813990"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177a02::__anon059a48177b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 773 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177a02::__anon059a48177b02()
```

Лямбда AST · строки 773–775

```
773 Захват лямбды — [this]
774 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-813991"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177a02::__anon059a48177c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 778 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177a02::__anon059a48177c02()
```

Лямбда AST · строки 778–787

```
777 Захват лямбды — [this]
779 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
780 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
781 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
783 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document50"));
784 Вызывает TEST_FALSE(Document->Exists())
785 Вызывает TEST_TRUE(Element->ScrollToEndUntil(Document))
786 Вызывает TEST_TRUE(Document->IsVisible())
```

<a id="sym-813992"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 791 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177d02()
```

Лямбда AST · строки 791–805

```
790 Захват лямбды — [this]
792 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
796 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); TEST_FALSE(Element->ScrollToEndUntil(Document)); })
```

<a id="sym-813993"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177d02::__anon059a48177e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 792 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177d02::__anon059a48177e02()
```

Лямбда AST · строки 792–794

```
792 Захват лямбды — [this]
793 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-813994"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177d02::__anon059a48177f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 797 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48177902::__anon059a48177d02::__anon059a48177f02()
```

Лямбда AST · строки 797–804

```
796 Захват лямбды — [this]
798 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
799 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
800 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
802 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined"));
803 Вызывает TEST_FALSE(Element->ScrollToEndUntil(Document))
```

<a id="sym-813995"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 809 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002()
```

Лямбда AST · строки 809–868

```
808 Захват лямбды — [this]
810 Вызывает It("should focus the element and type the characters of the specified string", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("A1")); Element->Type(TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); })
817 Вызывает It("should focus the element and type the specified FKey", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("A2")); Element->Type(EKeys::Z); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("Z")); })
824 Вызывает It("should focus the element and type the specified array of FKeys", EAsyncExecution::ThreadPool, [this]() { TArray<FKey> Keys; Keys.Add(EKeys::Z); Keys.Add(EKeys::Y); Keys.Add(EKeys::X); Keys.Add(EKeys::W); Keys.Add(EKeys::V); Keys.Add(EKeys::U); Keys.Add(EKeys::T); Keys.Add(EKeys::S); Keys.Add(EKeys::R); Keys.Add(EKeys::Q); Keys.Add(EKeys::P); Keys.Add(EKeys::O); Keys.Add(EKeys::N); Keys.Add(EKeys::M); Keys.Add(EKeys::L); Keys.Add(EKeys::K); Keys.Add(EKeys::J); Keys.Add(EKeys::I); Keys.Add(EKeys::H); Keys.Add(EKeys::G); Keys.Add(EKeys::F); Keys.Add(EKeys::E); Keys.Add(EKeys::D); Keys.Add(EKeys::C); Keys.Add(EKeys::B); Keys.Add(EKeys::A); Driver->FindElement(By::Id("B1"))->Type(Keys); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("ZYXWVUTSRQPONMLKJIHGFEDCBA")); })
858 Вызывает It("should focus the element and type the characters of the specified string including tabs", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("A1"))->Type(TEXT("ABCD\tEFGH\tIJKL\tMNOP\tQRST\tUVWXYZ")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCD")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("EFGH")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("IJKL")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B2), TEXT("MNOP")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C1), TEXT("QRST")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("UVWXYZ")); })
```

<a id="sym-813996"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 811 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178102()
```

Лямбда AST · строки 811–815

```
810 Захват лямбды — [this]
812 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("A1"));
813 Вызывает Element->Type(TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ"))
814 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ"))
```

<a id="sym-813997"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 818 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178202()
```

Лямбда AST · строки 818–822

```
817 Захват лямбды — [this]
819 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("A2"));
820 Вызывает Element->Type(EKeys::Z)
821 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("Z"))
```

<a id="sym-813998"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 825 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178302()
```

Лямбда AST · строки 825–856

```
824 Захват лямбды — [this]
826 Объявляет — TArray<FKey> Keys;
827 Вызывает Keys.Add(EKeys::Z)
828 Вызывает Keys.Add(EKeys::Y)
829 Вызывает Keys.Add(EKeys::X)
830 Вызывает Keys.Add(EKeys::W)
831 Вызывает Keys.Add(EKeys::V)
832 Вызывает Keys.Add(EKeys::U)
833 Вызывает Keys.Add(EKeys::T)
834 Вызывает Keys.Add(EKeys::S)
835 Вызывает Keys.Add(EKeys::R)
836 Вызывает Keys.Add(EKeys::Q)
837 Вызывает Keys.Add(EKeys::P)
838 Вызывает Keys.Add(EKeys::O)
839 Вызывает Keys.Add(EKeys::N)
840 Вызывает Keys.Add(EKeys::M)
841 Вызывает Keys.Add(EKeys::L)
842 Вызывает Keys.Add(EKeys::K)
843 Вызывает Keys.Add(EKeys::J)
844 Вызывает Keys.Add(EKeys::I)
845 Вызывает Keys.Add(EKeys::H)
846 Вызывает Keys.Add(EKeys::G)
847 Вызывает Keys.Add(EKeys::F)
848 Вызывает Keys.Add(EKeys::E)
849 Вызывает Keys.Add(EKeys::D)
850 Вызывает Keys.Add(EKeys::C)
851 Вызывает Keys.Add(EKeys::B)
852 Вызывает Keys.Add(EKeys::A)
854 Вызывает Driver->FindElement(By::Id("B1"))->Type(Keys)
855 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("ZYXWVUTSRQPONMLKJIHGFEDCBA"))
```

<a id="sym-813999"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 859 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178002::__anon059a48178402()
```

Лямбда AST · строки 859–867

```
858 Захват лямбды — [this]
860 Вызывает Driver->FindElement(By::Id("A1"))->Type(TEXT("ABCD\tEFGH\tIJKL\tMNOP\tQRST\tUVWXYZ"))
861 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCD"))
862 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A2), TEXT("EFGH"))
863 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("IJKL"))
864 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B2), TEXT("MNOP"))
865 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C1), TEXT("QRST"))
866 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("UVWXYZ"))
```

<a id="sym-814000"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 871 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502()
```

Лямбда AST · строки 871–940

```
870 Захват лямбды — [this]
872 Вызывает It("should focus the element and simulate a key down event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("B1")); Element->Press(EKeys::LeftShift); Element->Press(EKeys::LeftControl); Element->Press(EKeys::LeftAlt); Element->Press(EKeys::RightShift); Element->Press(EKeys::RightControl); Element->Press(EKeys::RightAlt); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_TRUE(ModifierKeys.IsLeftShiftDown()); TEST_TRUE(ModifierKeys.IsLeftControlDown()); TEST_TRUE(ModifierKeys.IsLeftAltDown()); TEST_TRUE(ModifierKeys.IsRightShiftDown()); TEST_TRUE(ModifierKeys.IsRightControlDown()); TEST_TRUE(ModifierKeys.IsRightAltDown()); TEST_TRUE(Element->HasFocusedDescendants()); })
892 Вызывает It("should focus the element and cause pressed modifier keys to affect subsequent keys", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef D1 = Driver->FindElement(By::Id("D1")); D1->Type(TEXT("12aBc34")); D1->Type(EKeys::Home); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Press(EKeys::LeftShift); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Type(EKeys::Right); D1->Release(EKeys::LeftShift); D1->TypeChord(EKeys::LeftControl, EKeys::X); TEST_TRUE(D1->HasFocusedDescendants()); D1->TypeChord(EKeys::LeftShift, EKeys::Tab); FDriverElementRef C2 = Driver->FindElement(By::Id("C2")); C2->TypeChord(EKeys::LeftControl, EKeys::V); TEST_TRUE(C2->HasFocusedDescendants()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("1234")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("aBc")); TEST_TRUE(C2->HasFocusedDescendants()); })
917 Вызывает It("should focus the element and also simulate a new character event when provided a key that maps to a char", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Press(EKeys::A); Element->Release(EKeys::A); Element->Press(EKeys::One); Element->Release(EKeys::One); Element->Press(TEXT('\x00E6')); Element->Release(TEXT('\x00E6')); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); })
932 Вызывает It("should focus the element and also simulate a mouse down at the cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Press(EMouseButtons::Left); Element->Release(EMouseButtons::Left); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D")); })
```

