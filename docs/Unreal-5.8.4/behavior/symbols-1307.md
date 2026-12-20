# Записи 1306001–1307000

[По модулям](README.md) · [Предыдущий том](symbols-1306.md) · [Следующий том](symbols-1308.md)

<a id="sym-1306001"></a>

## UKismetSystemLibrary::IsStandalone

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 310 · prototype

```
bool UKismetSystemLibrary::IsStandalone(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330662)

Комментарий исходника

```
Returns whether this game instance is stand alone (no networking).
```

<a id="sym-1306002"></a>

## UKismetSystemLibrary::IsSplitScreen

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 315 · prototype

```
bool UKismetSystemLibrary::IsSplitScreen(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330663)

Комментарий исходника

```
Returns whether we currently have more than one local player.
```

<a id="sym-1306003"></a>

## UKismetSystemLibrary::HasMultipleLocalPlayers

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 319 · prototype

```
bool UKismetSystemLibrary::HasMultipleLocalPlayers(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330664)

Комментарий исходника

```
Returns whether there are currently multiple local players in the given world
```

<a id="sym-1306004"></a>

## UKismetSystemLibrary::IsPackagedForDistribution

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 323 · prototype

```
bool UKismetSystemLibrary::IsPackagedForDistribution()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330665)

Комментарий исходника

```
Returns whether this is a build that is packaged for distribution
```

<a id="sym-1306005"></a>

## UKismetSystemLibrary::GetUniqueDeviceId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 327 · prototype

```
FString UKismetSystemLibrary::GetUniqueDeviceId()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330666)

Комментарий исходника

```
Returns the platform specific unique device id
```

<a id="sym-1306006"></a>

## UKismetSystemLibrary::GetDeviceId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 331 · prototype

```
FString UKismetSystemLibrary::GetDeviceId()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330667)

Комментарий исходника

```
Returns the platform specific unique device id
```

<a id="sym-1306007"></a>

## UKismetSystemLibrary::Conv_ObjectToClass

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 335 · prototype

```
UClass * UKismetSystemLibrary::Conv_ObjectToClass(UObject * Object,TSubclassOf<UObject> Class)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330668)

Комментарий исходника

```
Casts from an object to a class, this will only work if the object is already a class
```

<a id="sym-1306008"></a>

## UKismetSystemLibrary::Conv_InterfaceToObject

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 339 · prototype

```
UObject * UKismetSystemLibrary::Conv_InterfaceToObject(const FScriptInterface & Interface)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330669)

Комментарий исходника

```
Converts an interface instance into an object
```

<a id="sym-1306009"></a>

## UKismetSystemLibrary::IsValidInterface

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 346 · prototype

```
bool UKismetSystemLibrary::IsValidInterface(const FScriptInterface & Interface)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330670)

Комментарий исходника

```
Checks if the interface instance has a valid object for blueprint interface functions.
This will return true for both natively implemented and blueprint implemented interfaces.
```

<a id="sym-1306010"></a>

## UKismetSystemLibrary::MakeSoftObjectPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 350 · prototype

```
FSoftObjectPath UKismetSystemLibrary::MakeSoftObjectPath(const FString & PathString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330729)

Комментарий исходника

```
Builds a Soft Object Path struct from a string that contains a full /folder/packagename.object path
```

<a id="sym-1306011"></a>

## UKismetSystemLibrary::BreakSoftObjectPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 354 · prototype

```
void UKismetSystemLibrary::BreakSoftObjectPath(FSoftObjectPath InSoftObjectPath,FString & PathString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330730)

Комментарий исходника

```
Gets the path string out of a Soft Object Path
```

<a id="sym-1306012"></a>

## UKismetSystemLibrary::Conv_SoftObjPathToSoftObjRef

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 358 · prototype

```
TSoftObjectPtr<UObject> UKismetSystemLibrary::Conv_SoftObjPathToSoftObjRef(const FSoftObjectPath & SoftObjectPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330731)

Комментарий исходника

```
Converts a Soft Object Path into a base Soft Object Reference, this is not guaranteed to be resolvable
```

<a id="sym-1306013"></a>

## UKismetSystemLibrary::Conv_SoftObjRefToSoftObjPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 362 · prototype

```
FSoftObjectPath UKismetSystemLibrary::Conv_SoftObjRefToSoftObjPath(TSoftObjectPtr<UObject> SoftObjectReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330732)

Комментарий исходника

```
Converts a Soft Object Reference into a Soft Object Path
```

<a id="sym-1306014"></a>

## UKismetSystemLibrary::MakeTopLevelAssetPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 366 · prototype

```
FTopLevelAssetPath UKismetSystemLibrary::MakeTopLevelAssetPath(const FString & PackageName,const FString & AssetName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330733)

Комментарий исходника

```
Builds a TopLevelAssetPath struct from single Path string or from PackageName and AssetName string.
```

<a id="sym-1306015"></a>

## UKismetSystemLibrary::BreakTopLevelAssetPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 370 · prototype

```
void UKismetSystemLibrary::BreakTopLevelAssetPath(const FTopLevelAssetPath & TopLevelAssetPath,FString & PathString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330734)

Комментарий исходника

```
Gets the path string out of a TopLevelAssetPath
```

<a id="sym-1306016"></a>

## UKismetSystemLibrary::MakeSoftClassPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 377 · prototype

```
FSoftClassPath UKismetSystemLibrary::MakeSoftClassPath(const FString & PathString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330735)

Комментарий исходника

```
Builds a Soft Class Path struct from a string that contains a full /folder/packagename.class path.
For blueprint classes, this needs to point to the actual class (often with _C) and not the blueprint editor asset
```

<a id="sym-1306017"></a>

## UKismetSystemLibrary::BreakSoftClassPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 381 · prototype

```
void UKismetSystemLibrary::BreakSoftClassPath(FSoftClassPath InSoftClassPath,FString & PathString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330736)

Комментарий исходника

```
Gets the path string out of a Soft Class Path
```

<a id="sym-1306018"></a>

## UKismetSystemLibrary::Conv_SoftClassPathToSoftClassRef

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 385 · prototype

```
TSoftClassPtr<UObject> UKismetSystemLibrary::Conv_SoftClassPathToSoftClassRef(const FSoftClassPath & SoftClassPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330737)

Комментарий исходника

```
Converts a Soft Class Path into a base Soft Class Reference, this is not guaranteed to be resolvable
```

<a id="sym-1306019"></a>

## UKismetSystemLibrary::Conv_SoftObjRefToSoftClassPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 389 · prototype

```
FSoftClassPath UKismetSystemLibrary::Conv_SoftObjRefToSoftClassPath(TSoftClassPtr<UObject> SoftClassReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330738)

Комментарий исходника

```
Converts a Soft Class Reference into a Soft Class Path (which can be used like a Soft Object Path)
```

<a id="sym-1306020"></a>

## UKismetSystemLibrary::IsValidSoftObjectReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 393 · prototype

```
bool UKismetSystemLibrary::IsValidSoftObjectReference(const TSoftObjectPtr<UObject> & SoftObjectReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330739)

Комментарий исходника

```
Returns true if the Soft Object Reference is not null
```

<a id="sym-1306021"></a>

## UKismetSystemLibrary::Conv_SoftObjectReferenceToString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 397 · prototype

```
FString UKismetSystemLibrary::Conv_SoftObjectReferenceToString(const TSoftObjectPtr<UObject> & SoftObjectReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330740)

Комментарий исходника

```
Converts a Soft Object Reference to a path string
```

<a id="sym-1306022"></a>

## UKismetSystemLibrary::EqualEqual_SoftObjectReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 401 · prototype

```
bool UKismetSystemLibrary::EqualEqual_SoftObjectReference(const TSoftObjectPtr<UObject> & A,const TSoftObjectPtr<UObject> & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330741)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1306023"></a>

## UKismetSystemLibrary::NotEqual_SoftObjectReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 405 · prototype

```
bool UKismetSystemLibrary::NotEqual_SoftObjectReference(const TSoftObjectPtr<UObject> & A,const TSoftObjectPtr<UObject> & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330742)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1306024"></a>

## UKismetSystemLibrary::LoadAsset_Blocking

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 409 · prototype

```
UObject * UKismetSystemLibrary::LoadAsset_Blocking(TSoftObjectPtr<UObject> Asset)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330743)

Комментарий исходника

```
Resolves or loads a Soft Object Reference immediately, this will cause hitches and Async Load Asset should be used if possible
```

<a id="sym-1306025"></a>

## UKismetSystemLibrary::IsValidSoftClassReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 413 · prototype

```
bool UKismetSystemLibrary::IsValidSoftClassReference(const TSoftClassPtr<UObject> & SoftClassReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330744)

Комментарий исходника

```
Returns true if the Soft Class Reference is not null
```

<a id="sym-1306026"></a>

## UKismetSystemLibrary::GetSoftClassTopLevelAssetPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 417 · prototype

```
FTopLevelAssetPath UKismetSystemLibrary::GetSoftClassTopLevelAssetPath(TSoftClassPtr<UObject> SoftClassReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330745)

Комментарий исходника

```
Converts a Soft Class Reference to a Top Level Asset Path used by asset utilities
```

<a id="sym-1306027"></a>

## UKismetSystemLibrary::Conv_SoftClassReferenceToString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 421 · prototype

```
FString UKismetSystemLibrary::Conv_SoftClassReferenceToString(const TSoftClassPtr<UObject> & SoftClassReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330746)

Комментарий исходника

```
Converts a Soft Class Reference to a path string
```

<a id="sym-1306028"></a>

## UKismetSystemLibrary::EqualEqual_SoftClassReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 425 · prototype

```
bool UKismetSystemLibrary::EqualEqual_SoftClassReference(const TSoftClassPtr<UObject> & A,const TSoftClassPtr<UObject> & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330747)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1306029"></a>

## UKismetSystemLibrary::NotEqual_SoftClassReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 429 · prototype

```
bool UKismetSystemLibrary::NotEqual_SoftClassReference(const TSoftClassPtr<UObject> & A,const TSoftClassPtr<UObject> & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330748)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1306030"></a>

## UKismetSystemLibrary::LoadClassAsset_Blocking

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 433 · prototype

```
UClass * UKismetSystemLibrary::LoadClassAsset_Blocking(TSoftClassPtr<UObject> AssetClass)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330749)

Комментарий исходника

```
Resolves or loads a Soft Class Reference immediately, this will cause hitches and Async Load Class Asset should be used if possible
```

<a id="sym-1306031"></a>

## UKismetSystemLibrary::IsObjectOfSoftClass

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 437 · prototype

```
bool UKismetSystemLibrary::IsObjectOfSoftClass(const UObject * Object,TSoftClassPtr<UObject> SoftClass)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330750)

Комментарий исходника

```
Returns true if Object is of type SoftClass - either an instance of the class or child class, or implements the interface. Alternative to Cast - slower but without adding a hard reference.
```

<a id="sym-1306032"></a>

## UKismetSystemLibrary::Conv_SoftObjectReferenceToObject

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 442 · prototype

```
UObject * UKismetSystemLibrary::Conv_SoftObjectReferenceToObject(const TSoftObjectPtr<UObject> & SoftObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330751)

<a id="sym-1306033"></a>

## UKismetSystemLibrary::Conv_SoftClassReferenceToClass

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 445 · prototype

```
TSubclassOf<UObject> UKismetSystemLibrary::Conv_SoftClassReferenceToClass(const TSoftClassPtr<UObject> & SoftClass)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330752)

<a id="sym-1306034"></a>

## UKismetSystemLibrary::Conv_ObjectToSoftObjectReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 448 · prototype

```
TSoftObjectPtr<UObject> UKismetSystemLibrary::Conv_ObjectToSoftObjectReference(UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330753)

<a id="sym-1306035"></a>

## UKismetSystemLibrary::Conv_ClassToSoftClassReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 451 · prototype

```
TSoftClassPtr<UObject> UKismetSystemLibrary::Conv_ClassToSoftClassReference(const TSubclassOf<UObject> & Class)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330754)

<a id="sym-1306036"></a>

## UKismetSystemLibrary::Conv_ComponentReferenceToSoftComponentReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 454 · prototype

```
FSoftComponentReference UKismetSystemLibrary::Conv_ComponentReferenceToSoftComponentReference(const FComponentReference & ComponentReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330755)

<a id="sym-1306037"></a>

## UKismetSystemLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 456 · prototype

```
UKismetSystemLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam(FOnAssetLoaded,class UObject *,Loaded)
```

Явное объявление · строки 456–456

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetLoaded,class UObject *,Loaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1306038"></a>

## UKismetSystemLibrary::LoadAsset

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 459 · prototype

```
void UKismetSystemLibrary::LoadAsset(const UObject * WorldContextObject,TSoftObjectPtr<UObject> Asset,FOnAssetLoaded OnLoaded,FLatentActionInfo LatentInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1306039"></a>

## UKismetSystemLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 461 · prototype

```
UKismetSystemLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam(FOnAssetClassLoaded,TSubclassOf<UObject>,Loaded)
```

Явное объявление · строки 461–461

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetClassLoaded,TSubclassOf<UObject>,Loaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1306040"></a>

## UKismetSystemLibrary::LoadAssetClass

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 464 · prototype

```
void UKismetSystemLibrary::LoadAssetClass(const UObject * WorldContextObject,TSoftClassPtr<UObject> AssetClass,FOnAssetClassLoaded OnLoaded,FLatentActionInfo LatentInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1306041"></a>

## UKismetSystemLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 466 · prototype

```
UKismetSystemLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam(FOnAssetsLoaded,const TArray<class UObject * > &,Loaded)
```

Явное объявление · строки 466–466

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetsLoaded,const TArray<class UObject * > &,Loaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1306042"></a>

## UKismetSystemLibrary::LoadAssets

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 469 · prototype

```
void UKismetSystemLibrary::LoadAssets(const UObject * WorldContextObject,TArray<TSoftObjectPtr<UObject>> Assets,FOnAssetsLoaded OnLoaded,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330879)

<a id="sym-1306043"></a>

## UKismetSystemLibrary::MakeLiteralInt

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 477 · prototype

```
int32 UKismetSystemLibrary::MakeLiteralInt(int32 Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306268)

Комментарий исходника

```
Creates a literal integer
@param	Value	value to set the integer to
@return	The literal integer
```

<a id="sym-1306044"></a>

## UKismetSystemLibrary::MakeLiteralInt64

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 485 · prototype

```
int64 UKismetSystemLibrary::MakeLiteralInt64(int64 Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306269)

Комментарий исходника

```
Creates a literal 64-bit integer
@param	Value	value to set the 64-bit integer to
@return	The literal 64-bit integer
```

<a id="sym-1306045"></a>

## UKismetSystemLibrary::MakeLiteralFloat

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 493 · prototype

```
float UKismetSystemLibrary::MakeLiteralFloat(float Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306270)

Комментарий исходника

```
Creates a literal float
@param	Value	value to set the float to
@return	The literal float
```

<a id="sym-1306046"></a>

## UKismetSystemLibrary::MakeLiteralDouble

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 501 · prototype

```
double UKismetSystemLibrary::MakeLiteralDouble(double Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306271)

Комментарий исходника

```
Creates a literal float (double-precision)
@param	Value	value to set the float (double-precision) to
@return	The literal float (double-precision)
```

<a id="sym-1306047"></a>

## UKismetSystemLibrary::MakeLiteralBool

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 509 · prototype

```
bool UKismetSystemLibrary::MakeLiteralBool(bool Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306272)

Комментарий исходника

```
Creates a literal bool
@param	Value	value to set the bool to
@return	The literal bool
```

<a id="sym-1306048"></a>

## UKismetSystemLibrary::MakeLiteralName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 517 · prototype

```
FName UKismetSystemLibrary::MakeLiteralName(FName Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306273)

Комментарий исходника

```
Creates a literal name
@param	Value	value to set the name to
@return	The literal name
```

<a id="sym-1306049"></a>

## UKismetSystemLibrary::MakeLiteralByte

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 525 · prototype

```
uint8 UKismetSystemLibrary::MakeLiteralByte(uint8 Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306274)

Комментарий исходника

```
Creates a literal byte
@param	Value	value to set the byte to
@return	The literal byte
```

<a id="sym-1306050"></a>

## UKismetSystemLibrary::MakeLiteralString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 533 · prototype

```
FString UKismetSystemLibrary::MakeLiteralString(FString Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306275)

Комментарий исходника

```
Creates a literal string
@param	Value	value to set the string to
@return	The literal string
```

<a id="sym-1306051"></a>

## UKismetSystemLibrary::MakeLiteralText

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 541 · prototype

```
FText UKismetSystemLibrary::MakeLiteralText(FText Value)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306276)

Комментарий исходника

```
Creates a literal FText
@param	Value	value to set the FText to
@return	The literal FText
```

<a id="sym-1306052"></a>

## UKismetSystemLibrary::LogString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 551 · prototype

```
void UKismetSystemLibrary::LogString(const FString & InString=FString ("Hello"),bool bPrintToLog=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330671)

Комментарий исходника

```
Prints a string to the log
If Print To Log is true, it will be visible in the Output Log window.  Otherwise it will be logged only as 'Verbose', so it generally won't show up.

@param	InString		The string to log out
@param	bPrintToLog		Whether or not to print the output to the log
```

<a id="sym-1306053"></a>

## UKismetSystemLibrary::PrintString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 566 · prototype

```
void UKismetSystemLibrary::PrintString(const UObject * WorldContextObject,const FString & InString=FString ("Hello"),bool bPrintToScreen=true,bool bPrintToLog=true,FLinearColor TextColor=FLinearColor (0.0f,0.66f,1.0f),float Duration=2.f,const FName Key=NAME_None)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330672)

Комментарий исходника

```
Prints a string to the log, and optionally, to the screen
If Print To Log is true, it will be visible in the Output Log window.  Otherwise it will be logged only as 'Verbose', so it generally won't show up.

@param	InString		The string to log out
@param	bPrintToScreen	Whether or not to print the output to the screen
@param	bPrintToLog		Whether or not to print the output to the log
@param	bPrintToConsole	Whether or not to print the output to the console
@param	TextColor		The color of the text to display
@param	Duration		The display duration (if Print to Screen is True). Using negative number will result in loading the duration time from the config.
@param	Key				If a non-empty key is provided, the message will replace any existing on-screen messages with the same key.
```

<a id="sym-1306054"></a>

## UKismetSystemLibrary::PrintText

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 581 · prototype

```
void UKismetSystemLibrary::PrintText(const UObject * WorldContextObject,const FText InText=INVTEXT ("Hello"),bool bPrintToScreen=true,bool bPrintToLog=true,FLinearColor TextColor=FLinearColor (0.0f,0.66f,1.0f),float Duration=2.f,const FName Key=NAME_None)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330673)

Комментарий исходника

```
Prints text to the log, and optionally, to the screen
If Print To Log is true, it will be visible in the Output Log window.  Otherwise it will be logged only as 'Verbose', so it generally won't show up.

@param	InText			The text to log out
@param	bPrintToScreen	Whether or not to print the output to the screen
@param	bPrintToLog		Whether or not to print the output to the log
@param	bPrintToConsole	Whether or not to print the output to the console
@param	TextColor		The color of the text to display
@param	Duration		The display duration (if Print to Screen is True). Using negative number will result in loading the duration time from the config.
@param	Key				If a non-empty key is provided, the message will replace any existing on-screen messages with the same key.
```

<a id="sym-1306055"></a>

## UKismetSystemLibrary::PrintWarning

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 591 · prototype

```
void UKismetSystemLibrary::PrintWarning(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330674)

Комментарий исходника

```
Prints a warning string to the log and the screen. Meant to be used as a way to inform the user that they misused the node.

WARNING!! Don't change the signature of this function without fixing up all nodes using it in the compiler

@param	InString		The string to log out
```

<a id="sym-1306056"></a>

## UKismetSystemLibrary::SetWindowTitle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 595 · prototype

```
void UKismetSystemLibrary::SetWindowTitle(const FText & Title)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330675)

Комментарий исходника

```
Sets the game window title
```

<a id="sym-1306057"></a>

## UKismetSystemLibrary::ExecuteConsoleCommand

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 604 · prototype

```
void UKismetSystemLibrary::ExecuteConsoleCommand(const UObject * WorldContextObject,const FString & Command,class APlayerController * SpecificPlayer=NULL)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330676)

Комментарий исходника

```
Executes a console command, optionally on a specific controller

@param	Command			Command to send to the console
@param	SpecificPlayer	If specified, the console command will be routed through the specified player
```

<a id="sym-1306058"></a>

## UKismetSystemLibrary::GetConsoleVariableStringValue

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 613 · prototype

```
FString UKismetSystemLibrary::GetConsoleVariableStringValue(const FString & VariableName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330677)

Комментарий исходника

```
Attempts to retrieve the value of the specified string console variable, if it exists.

@param	VariableName	Name of the console variable to find.
@return	The value if found, empty string otherwise.
```

<a id="sym-1306059"></a>

## UKismetSystemLibrary::GetConsoleVariableFloatValue

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 622 · prototype

```
float UKismetSystemLibrary::GetConsoleVariableFloatValue(const FString & VariableName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330678)

Комментарий исходника

```
Attempts to retrieve the value of the specified float console variable, if it exists.

@param	VariableName	Name of the console variable to find.
@return	The value if found, 0 otherwise.
```

<a id="sym-1306060"></a>

## UKismetSystemLibrary::GetConsoleVariableIntValue

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 631 · prototype

```
int32 UKismetSystemLibrary::GetConsoleVariableIntValue(const FString & VariableName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330679)

Комментарий исходника

```
Attempts to retrieve the value of the specified integer console variable, if it exists.

@param	VariableName	Name of the console variable to find.
@return	The value if found, 0 otherwise.
```

<a id="sym-1306061"></a>

## UKismetSystemLibrary::GetConsoleVariableBoolValue

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 640 · prototype

```
bool UKismetSystemLibrary::GetConsoleVariableBoolValue(const FString & VariableName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330680)

Комментарий исходника

```
Evaluates, if it exists, whether the specified integer console variable has a non-zero value (true) or not (false).

@param	VariableName	Name of the console variable to find.
@return	True if found and has a non-zero value, false otherwise.
```

<a id="sym-1306062"></a>

## UKismetSystemLibrary::QuitGame

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 649 · prototype

```
void UKismetSystemLibrary::QuitGame(const UObject * WorldContextObject,class APlayerController * SpecificPlayer,TEnumAsByte<EQuitPreference::Type> QuitPreference,bool bIgnorePlatformRestrictions)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330681)

Комментарий исходника

```
Exit the current game 
@param	SpecificPlayer	The specific player to quit the game. If not specified, player 0 will quit.
@param	QuitPreference	Form of quitting.
@param	bIgnorePlatformRestrictions	Ignores and best-practices based on platform (e.g on some consoles, games should never quit). Non-shipping only
```

<a id="sym-1306063"></a>

## UKismetSystemLibrary::QuitEditor

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 656 · prototype

```
void UKismetSystemLibrary::QuitEditor()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330682)

Комментарий исходника

```
Exit the editor
```

<a id="sym-1306064"></a>

## UKismetSystemLibrary::Delay

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 670 · prototype

```
void UKismetSystemLibrary::Delay(const UObject * WorldContextObject,float Duration,struct FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330825)

Комментарий исходника

```
Perform a latent action with a delay (specified in seconds).  Calling again while it is counting down will be ignored.

@param WorldContext	World context.
@param Duration 		length of delay (in seconds).
@param LatentInfo 	The latent action.
```

<a id="sym-1306065"></a>

## UKismetSystemLibrary::DelayUntilNextTick

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 682 · prototype

```
void UKismetSystemLibrary::DelayUntilNextTick(const UObject * WorldContextObject,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330826)

Комментарий исходника

```
Perform a latent action with a delay of one tick.  Calling again while it is pending will be ignored.
Note that this delay is until the object's next tick, which may occur subsequently during the current engine frame.
@see DelayUntilNextFrame for a guaranteed wait until next engine frame's tick.
Enabling the CVar 'LatentActions.GuaranteeNextTickDelay' will guarantee this delay waits until next frame's tick.

@param WorldContext	World context.
@param LatentInfo 	The latent action.
```

<a id="sym-1306066"></a>

## UKismetSystemLibrary::DelayUntilNextFrame

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 690 · prototype

```
void UKismetSystemLibrary::DelayUntilNextFrame(const UObject * WorldContextObject,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330827)

Комментарий исходника

```
Perform a latent action with a delay until the next engine frame.  Calling again while it is pending will be ignored.
@param WorldContext	World context.
@param LatentInfo 	The latent action.
```

<a id="sym-1306067"></a>

## UKismetSystemLibrary::RetriggerableDelay

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 701 · prototype

```
void UKismetSystemLibrary::RetriggerableDelay(const UObject * WorldContextObject,float Duration,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330828)

Комментарий исходника

```
Perform a latent action with a retriggerable delay (specified in seconds).  Calling again while it is counting down will reset the countdown to Duration.

@param WorldContext	World context.
@param Duration 		length of delay (in seconds).
@param LatentInfo 	The latent action.
```

<a id="sym-1306068"></a>

## UKismetSystemLibrary::MoveComponentTo

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 716 · prototype

```
void UKismetSystemLibrary::MoveComponentTo(USceneComponent * Component,FVector TargetRelativeLocation,FRotator TargetRelativeRotation,bool bEaseOut,bool bEaseIn,float OverTime,bool bForceShortestRotationPath,TEnumAsByte<EMoveComponentAction::Type> MoveAction,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330829)

Комментарий исходника

```
Interpolate a component to the specified relative location and rotation over the course of OverTime seconds. 
@param Component						Component to interpolate
@param TargetRelativeLocation		Relative target location
@param TargetRelativeRotation		Relative target rotation
@param bEaseOut						if true we will ease out (ie end slowly) during interpolation
@param bEaseIn						if true we will ease in (ie start slowly) during interpolation
@param OverTime						duration of interpolation
@param bForceShortestRotationPath	if true we will always use the shortest path for rotation
@param MoveAction					required movement behavior @see EMoveComponentAction
@param LatentInfo					The latent action
```

<a id="sym-1306069"></a>

## UKismetSystemLibrary::K2_SetTimerDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 731 · prototype

```
FTimerHandle UKismetSystemLibrary::K2_SetTimerDelegate(FTimerDynamicDelegate Delegate,float Time,bool bLooping,bool bMaxOncePerFrame=false,float InitialStartDelay=0.f,float InitialStartDelayVariance=0.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330687)

Комментарий исходника

```
Set a timer to execute delegate. Setting an existing timer will reset that timer with updated parameters.
@param Event						Event. Can be a K2 function or a Custom Event.
@param Time						How long to wait before executing the delegate, in seconds. Setting a timer to <= 0 seconds will clear it if it is set.
@param bLooping					True to keep executing the delegate every Time seconds, false to execute delegate only once.
@param bMaxOncePerFrame			For looping timers, whether to execute only once when the timer would otherwise expires multiple times in the current frame.
@param InitialStartDelay			Initial delay passed to the timer manager, in seconds.
@param InitialStartDelayVariance	Use this to add some variance to when the timer starts in lieu of doing a random range on the InitialStartDelay input, in seconds. 
@return							The timer handle to pass to other timer functions to manipulate this timer.
```

<a id="sym-1306070"></a>

## UKismetSystemLibrary::K2_SetTimerForNextTickDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 739 · prototype

```
FTimerHandle UKismetSystemLibrary::K2_SetTimerForNextTickDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330688)

Комментарий исходника

```
Set a timer to execute a delegate next tick.
@param Event						Event. Can be a K2 function or a Custom Event.
@return							The timer handle to pass to other timer functions to manipulate this timer.
```

<a id="sym-1306071"></a>

## UKismetSystemLibrary::K2_ClearTimerDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 746 · prototype

```
void UKismetSystemLibrary::K2_ClearTimerDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330690)

Комментарий исходника

```
Clears a set timer.
@param Event  Can be a K2 function or a Custom Event.
```

<a id="sym-1306072"></a>

## UKismetSystemLibrary::K2_PauseTimerDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 753 · prototype

```
void UKismetSystemLibrary::K2_PauseTimerDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330694)

Комментарий исходника

```
Pauses a set timer at its current elapsed time.
@param Event  Can be a K2 function or a Custom Event.
```

<a id="sym-1306073"></a>

## UKismetSystemLibrary::K2_UnPauseTimerDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 760 · prototype

```
void UKismetSystemLibrary::K2_UnPauseTimerDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330697)

Комментарий исходника

```
Resumes a paused timer from its current elapsed time.
@param Event  Can be a K2 function or a Custom Event.
```

<a id="sym-1306074"></a>

## UKismetSystemLibrary::K2_IsTimerActiveDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 768 · prototype

```
bool UKismetSystemLibrary::K2_IsTimerActiveDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330700)

Комментарий исходника

```
Returns true if a timer exists and is active for the given delegate, false otherwise.
@param Event  Can be a K2 function or a Custom Event.
@return				True if the timer exists and is active.
```

<a id="sym-1306075"></a>

## UKismetSystemLibrary::K2_IsTimerPausedDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 776 · prototype

```
bool UKismetSystemLibrary::K2_IsTimerPausedDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330703)

Комментарий исходника

```
Returns true if a timer exists and is paused for the given delegate, false otherwise.
@param Event  Can be a K2 function or a Custom Event.
@return				True if the timer exists and is paused.
```

<a id="sym-1306076"></a>

## UKismetSystemLibrary::K2_TimerExistsDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 784 · prototype

```
bool UKismetSystemLibrary::K2_TimerExistsDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330706)

Комментарий исходника

```
Returns true is a timer for the given delegate exists, false otherwise.
@param Event  Can be a K2 function or a Custom Event.
@return				True if the timer exists.
```

<a id="sym-1306077"></a>

## UKismetSystemLibrary::K2_GetTimerElapsedTimeDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 792 · prototype

```
float UKismetSystemLibrary::K2_GetTimerElapsedTimeDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330709)

Комментарий исходника

```
Returns elapsed time for the given delegate (time since current countdown iteration began).
@param Event  Can be a K2 function or a Custom Event.
@return				How long has elapsed since the current iteration of the timer began.
```

<a id="sym-1306078"></a>

## UKismetSystemLibrary::K2_GetTimerRemainingTimeDelegate

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 800 · prototype

```
float UKismetSystemLibrary::K2_GetTimerRemainingTimeDelegate(FTimerDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330712)

Комментарий исходника

```
Returns time until the timer will next execute its delegate.
@param Event  Can be a K2 function or a Custom Event.
@return				How long is remaining in the current iteration of the timer.
```

<a id="sym-1306079"></a>

## UKismetSystemLibrary::K2_IsValidTimerHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 810 · prototype

```
bool UKismetSystemLibrary::K2_IsValidTimerHandle(FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330683)

Комментарий исходника

```
Returns whether the timer handle is valid. This does not indicate that there is an active timer that this handle references, but rather that it once referenced a valid timer.
@param Handle		The handle of the timer to check validity of.
@return				Whether the timer handle is valid.
```

<a id="sym-1306080"></a>

## UKismetSystemLibrary::K2_InvalidateTimerHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 818 · prototype

```
FTimerHandle UKismetSystemLibrary::K2_InvalidateTimerHandle(FTimerHandle & Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330684)

Комментарий исходника

```
Invalidate the supplied TimerHandle and return it.
@param Handle		The handle of the timer to invalidate.
@return				Return the invalidated timer handle for convenience.
```

<a id="sym-1306081"></a>

## UKismetSystemLibrary::K2_ClearTimerHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 825 · prototype

```
void UKismetSystemLibrary::K2_ClearTimerHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330691)

Комментарий исходника

```
Clears a set timer.
@param Handle		The handle of the timer to clear.
```

<a id="sym-1306082"></a>

## UKismetSystemLibrary::K2_ClearAndInvalidateTimerHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 832 · prototype

```
void UKismetSystemLibrary::K2_ClearAndInvalidateTimerHandle(const UObject * WorldContextObject,FTimerHandle & Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330692)

Комментарий исходника

```
Clears a set timer.
@param Handle		The handle of the timer to clear.
```

<a id="sym-1306083"></a>

## UKismetSystemLibrary::K2_PauseTimerHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 839 · prototype

```
void UKismetSystemLibrary::K2_PauseTimerHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330695)

Комментарий исходника

```
Pauses a set timer at its current elapsed time.
@param Handle		The handle of the timer to pause.
```

<a id="sym-1306084"></a>

## UKismetSystemLibrary::K2_UnPauseTimerHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 846 · prototype

```
void UKismetSystemLibrary::K2_UnPauseTimerHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330698)

Комментарий исходника

```
Resumes a paused timer from its current elapsed time.
@param Handle		The handle of the timer to unpause.
```

<a id="sym-1306085"></a>

## UKismetSystemLibrary::K2_IsTimerActiveHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 854 · prototype

```
bool UKismetSystemLibrary::K2_IsTimerActiveHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330701)

Комментарий исходника

```
Returns true if a timer exists and is active for the given handle, false otherwise.
@param Handle		The handle of the timer to check whether it is active.
@return				True if the timer exists and is active.
```

<a id="sym-1306086"></a>

## UKismetSystemLibrary::K2_IsTimerPausedHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 862 · prototype

```
bool UKismetSystemLibrary::K2_IsTimerPausedHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330704)

Комментарий исходника

```
Returns true if a timer exists and is paused for the given handle, false otherwise.
@param Handle		The handle of the timer to check whether it is paused.
@return				True if the timer exists and is paused.
```

<a id="sym-1306087"></a>

## UKismetSystemLibrary::K2_TimerExistsHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 870 · prototype

```
bool UKismetSystemLibrary::K2_TimerExistsHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330707)

Комментарий исходника

```
Returns true is a timer for the given handle exists, false otherwise.
@param Handle		The handle to check whether it exists.
@return				True if the timer exists.
```

<a id="sym-1306088"></a>

## UKismetSystemLibrary::K2_GetTimerElapsedTimeHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 878 · prototype

```
float UKismetSystemLibrary::K2_GetTimerElapsedTimeHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330710)

Комментарий исходника

```
Returns elapsed time for the given handle (time since current countdown iteration began).
@param Handle		The handle of the timer to get the elapsed time of.
@return				How long has elapsed since the current iteration of the timer began.
```

<a id="sym-1306089"></a>

## UKismetSystemLibrary::K2_GetTimerRemainingTimeHandle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 886 · prototype

```
float UKismetSystemLibrary::K2_GetTimerRemainingTimeHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330713)

Комментарий исходника

```
Returns time until the timer will next execute its handle.
@param Handle		The handle of the timer to time remaining of.
@return				How long is remaining in the current iteration of the timer.
```

<a id="sym-1306090"></a>

## UKismetSystemLibrary::K2_SetTimer

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 902 · prototype

```
FTimerHandle UKismetSystemLibrary::K2_SetTimer(UObject * Object,FString FunctionName,float Time,bool bLooping,bool bMaxOncePerFrame=false,float InitialStartDelay=0.f,float InitialStartDelayVariance=0.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330685)

Комментарий исходника

```
Set a timer to execute delegate. Setting an existing timer will reset that timer with updated parameters.
@param Object					Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName				Delegate function name. Can be a K2 function or a Custom Event.
@param Time						How long to wait before executing the delegate, in seconds. Setting a timer to <= 0 seconds will clear it if it is set.
@param bLooping					True to keep executing the delegate every Time seconds, false to execute delegate only once.
@param bMaxOncePerFrame			For looping timers, whether to execute only once when the timer would otherwise expires multiple times in the current frame.
@param InitialStartDelay			Initial delay passed to the timer manager to allow some variance in when the timer starts, in seconds.
@param InitialStartDelayVariance	Use this to add some variance to when the timer starts in lieu of doing a random range on the InitialStartDelay input, in seconds.
@return							The timer handle to pass to other timer functions to manipulate this timer.
```

<a id="sym-1306091"></a>

## UKismetSystemLibrary::K2_SetTimerForNextTick

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 911 · prototype

```
FTimerHandle UKismetSystemLibrary::K2_SetTimerForNextTick(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330686)

Комментарий исходника

```
Set a timer to execute a delegate on the next tick.
@param Object					Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName				Delegate function name. Can be a K2 function or a Custom Event.
@return							The timer handle to pass to other timer functions to manipulate this timer.
```

<a id="sym-1306092"></a>

## UKismetSystemLibrary::K2_ClearTimer

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 919 · prototype

```
void UKismetSystemLibrary::K2_ClearTimer(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330689)

Комментарий исходника

```
Clears a set timer.
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
```

<a id="sym-1306093"></a>

## UKismetSystemLibrary::K2_PauseTimer

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 927 · prototype

```
void UKismetSystemLibrary::K2_PauseTimer(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330693)

Комментарий исходника

```
Pauses a set timer at its current elapsed time.
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
```

<a id="sym-1306094"></a>

## UKismetSystemLibrary::K2_UnPauseTimer

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 935 · prototype

```
void UKismetSystemLibrary::K2_UnPauseTimer(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330696)

Комментарий исходника

```
Resumes a paused timer from its current elapsed time.
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
```

<a id="sym-1306095"></a>

## UKismetSystemLibrary::K2_IsTimerActive

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 944 · prototype

```
bool UKismetSystemLibrary::K2_IsTimerActive(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330699)

Комментарий исходника

```
Returns true if a timer exists and is active for the given delegate, false otherwise.
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
@return				True if the timer exists and is active.
```

<a id="sym-1306096"></a>

## UKismetSystemLibrary::K2_IsTimerPaused

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 953 · prototype

```
bool UKismetSystemLibrary::K2_IsTimerPaused(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330702)

Комментарий исходника

```
Returns true if a timer exists and is paused for the given delegate, false otherwise.
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
@return				True if the timer exists and is paused.
```

<a id="sym-1306097"></a>

## UKismetSystemLibrary::K2_TimerExists

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 962 · prototype

```
bool UKismetSystemLibrary::K2_TimerExists(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330705)

Комментарий исходника

```
Returns true is a timer for the given delegate exists, false otherwise.
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
@return				True if the timer exists.
```

<a id="sym-1306098"></a>

## UKismetSystemLibrary::K2_GetTimerElapsedTime

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 971 · prototype

```
float UKismetSystemLibrary::K2_GetTimerElapsedTime(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330708)

Комментарий исходника

```
Returns elapsed time for the given delegate (time since current countdown iteration began).
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
@return				How long has elapsed since the current iteration of the timer began.
```

<a id="sym-1306099"></a>

## UKismetSystemLibrary::K2_GetTimerRemainingTime

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 980 · prototype

```
float UKismetSystemLibrary::K2_GetTimerRemainingTime(UObject * Object,FString FunctionName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330711)

Комментарий исходника

```
Returns time until the timer will next execute its delegate.
@param Object		Object that implements the delegate function. Defaults to self (this blueprint)
@param FunctionName	Delegate function name. Can be a K2 function or a Custom Event.
@return				How long is remaining in the current iteration of the timer.
```

<a id="sym-1306100"></a>

## UKismetSystemLibrary::SetIntPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 987 · prototype

```
void UKismetSystemLibrary::SetIntPropertyByName(UObject * Object,FName PropertyName,int32 Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330714)

Комментарий исходника

```
Set an int32 property by name
```

<a id="sym-1306101"></a>

## UKismetSystemLibrary::SetInt64PropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 991 · prototype

```
void UKismetSystemLibrary::SetInt64PropertyByName(UObject * Object,FName PropertyName,int64 Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330715)

Комментарий исходника

```
Set an int64 property by name
```

<a id="sym-1306102"></a>

## UKismetSystemLibrary::SetBytePropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 995 · prototype

```
void UKismetSystemLibrary::SetBytePropertyByName(UObject * Object,FName PropertyName,uint8 Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330716)

Комментарий исходника

```
Set an uint8 or enum property by name
```

<a id="sym-1306103"></a>

## UKismetSystemLibrary::SetDoublePropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 999 · prototype

```
void UKismetSystemLibrary::SetDoublePropertyByName(UObject * Object,FName PropertyName,double Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330717)

Комментарий исходника

```
Set a double property by name
```

<a id="sym-1306104"></a>

## UKismetSystemLibrary::SetBoolPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1003 · prototype

```
void UKismetSystemLibrary::SetBoolPropertyByName(UObject * Object,FName PropertyName,bool Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330718)

Комментарий исходника

```
Set a bool property by name
```

<a id="sym-1306105"></a>

## UKismetSystemLibrary::SetObjectPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1007 · prototype

```
void UKismetSystemLibrary::SetObjectPropertyByName(UObject * Object,FName PropertyName,UObject * Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330719)

Комментарий исходника

```
Set an OBJECT property by name
```

<a id="sym-1306106"></a>

## UKismetSystemLibrary::SetClassPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1011 · prototype

```
void UKismetSystemLibrary::SetClassPropertyByName(UObject * Object,FName PropertyName,TSubclassOf<UObject> Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330720)

Комментарий исходника

```
Set a CLASS property by name
```

<a id="sym-1306107"></a>

## UKismetSystemLibrary::SetInterfacePropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1015 · prototype

```
void UKismetSystemLibrary::SetInterfacePropertyByName(UObject * Object,FName PropertyName,const FScriptInterface & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330721)

Комментарий исходника

```
Set an INTERFACE property by name
```

<a id="sym-1306108"></a>

## UKismetSystemLibrary::SetNamePropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1019 · prototype

```
void UKismetSystemLibrary::SetNamePropertyByName(UObject * Object,FName PropertyName,const FName & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330723)

Комментарий исходника

```
Set a NAME property by name
```

<a id="sym-1306109"></a>

## UKismetSystemLibrary::SetSoftObjectPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1023 · prototype

```
void UKismetSystemLibrary::SetSoftObjectPropertyByName(UObject * Object,FName PropertyName,const TSoftObjectPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330724)

Комментарий исходника

```
Set a SOFTOBJECT property by name
```

<a id="sym-1306110"></a>

## UKismetSystemLibrary::SetSoftClassPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1027 · prototype

```
void UKismetSystemLibrary::SetSoftClassPropertyByName(UObject * Object,FName PropertyName,const TSoftClassPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330728)

Комментарий исходника

```
Set a SOFTCLASS property by name
```

<a id="sym-1306111"></a>

## UKismetSystemLibrary::SetStringPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1031 · prototype

```
void UKismetSystemLibrary::SetStringPropertyByName(UObject * Object,FName PropertyName,const FString & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330722)

Комментарий исходника

```
Set a STRING property by name
```

<a id="sym-1306112"></a>

## UKismetSystemLibrary::SetTextPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1035 · prototype

```
void UKismetSystemLibrary::SetTextPropertyByName(UObject * Object,FName PropertyName,const FText & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330756)

Комментарий исходника

```
Set a TEXT property by name
```

<a id="sym-1306113"></a>

## UKismetSystemLibrary::SetVectorPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1039 · prototype

```
void UKismetSystemLibrary::SetVectorPropertyByName(UObject * Object,FName PropertyName,const FVector & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330757)

Комментарий исходника

```
Set a VECTOR property by name
```

<a id="sym-1306114"></a>

## UKismetSystemLibrary::SetVector3fPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1043 · prototype

```
void UKismetSystemLibrary::SetVector3fPropertyByName(UObject * Object,FName PropertyName,const FVector3f & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330758)

Комментарий исходника

```
Set a VECTOR3F property by name
```

<a id="sym-1306115"></a>

## UKismetSystemLibrary::SetRotatorPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1047 · prototype

```
void UKismetSystemLibrary::SetRotatorPropertyByName(UObject * Object,FName PropertyName,const FRotator & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330759)

Комментарий исходника

```
Set a ROTATOR property by name
```

<a id="sym-1306116"></a>

## UKismetSystemLibrary::SetLinearColorPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1051 · prototype

```
void UKismetSystemLibrary::SetLinearColorPropertyByName(UObject * Object,FName PropertyName,const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330760)

Комментарий исходника

```
Set a LINEAR COLOR property by name
```

<a id="sym-1306117"></a>

## UKismetSystemLibrary::SetColorPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1055 · prototype

```
void UKismetSystemLibrary::SetColorPropertyByName(UObject * Object,FName PropertyName,const FColor & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330761)

Комментарий исходника

```
Set a COLOR property by name
```

<a id="sym-1306118"></a>

## UKismetSystemLibrary::SetTransformPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1059 · prototype

```
void UKismetSystemLibrary::SetTransformPropertyByName(UObject * Object,FName PropertyName,const FTransform & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330762)

Комментарий исходника

```
Set a TRANSFORM property by name
```

<a id="sym-1306119"></a>

## UKismetSystemLibrary::SetCollisionProfileNameProperty

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1063 · prototype

```
void UKismetSystemLibrary::SetCollisionProfileNameProperty(UObject * Object,FName PropertyName,const FCollisionProfileName & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330763)

Комментарий исходника

```
Set a CollisionProfileName property by name
```

<a id="sym-1306120"></a>

## UKismetSystemLibrary::SetFieldPathPropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1067 · prototype

```
void UKismetSystemLibrary::SetFieldPathPropertyByName(UObject * Object,FName PropertyName,const TFieldPath<FField> & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330725)

Комментарий исходника

```
Set a SOFTOBJECT property by name
```

<a id="sym-1306121"></a>

## UKismetSystemLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1069 · prototype

```
UKismetSystemLibrary::DECLARE_FUNCTION(execSetCollisionProfileNameProperty)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1306122"></a>

## UKismetSystemLibrary::SetStructurePropertyByName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1073 · prototype

```
void UKismetSystemLibrary::SetStructurePropertyByName(UObject * Object,FName PropertyName,const FGenericStruct & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330851)

Комментарий исходника

```
Set a custom structure property by name
```

<a id="sym-1306123"></a>

## UKismetSystemLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1076 · prototype

```
UKismetSystemLibrary::DECLARE_FUNCTION(execSetStructurePropertyByName)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Based on UKismetArrayLibrary::execSetArrayPropertyByName
```

<a id="sym-1306124"></a>

## UKismetSystemLibrary::SphereOverlapActors

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1092 · prototype

```
bool UKismetSystemLibrary::SphereOverlapActors(const UObject * WorldContextObject,const FVector SpherePos,float SphereRadius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330765)

Комментарий исходника

```
Returns an array of actors that overlap the given sphere.
@param WorldContext	World context
@param SpherePos		Center of sphere.
@param SphereRadius	Size of sphere.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306125"></a>

## UKismetSystemLibrary::SphereOverlapComponents

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1106 · prototype

```
bool UKismetSystemLibrary::SphereOverlapComponents(const UObject * WorldContextObject,const FVector SpherePos,float SphereRadius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class UPrimitiveComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330766)

Комментарий исходника

```
Returns an array of components that overlap the given sphere.
@param WorldContext	World context
@param SpherePos		Center of sphere.
@param SphereRadius	Size of sphere.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306126"></a>

## UKismetSystemLibrary::BoxOverlapActors

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1121 · prototype

```
bool UKismetSystemLibrary::BoxOverlapActors(const UObject * WorldContextObject,const FVector BoxPos,FVector BoxExtent,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330767)

Комментарий исходника

```
Returns an array of actors that overlap the given axis-aligned box.
@param WorldContext	World context
@param BoxPos		Center of box.
@param BoxExtent		Extents of box.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306127"></a>

## UKismetSystemLibrary::BoxOverlapActorsWithOrientation

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1136 · prototype

```
bool UKismetSystemLibrary::BoxOverlapActorsWithOrientation(const UObject * WorldContextObject,const FVector BoxPos,FVector BoxExtent,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330768)

Комментарий исходника

```
Returns an array of actors that overlap the given axis-aligned box.
@param WorldContext	World context
@param BoxPos		Center of box.
@param BoxExtent		Extents of box.
@param Orientation	Orientation of the box.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306128"></a>

## UKismetSystemLibrary::BoxOverlapComponents

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1150 · prototype

```
bool UKismetSystemLibrary::BoxOverlapComponents(const UObject * WorldContextObject,const FVector BoxPos,FVector Extent,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class UPrimitiveComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330769)

Комментарий исходника

```
Returns an array of components that overlap the given axis-aligned box.
@param WorldContext	World context
@param BoxPos		Center of box.
@param BoxExtent		Extents of box.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306129"></a>

## UKismetSystemLibrary::BoxOverlapComponentsWithOrientation

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1165 · prototype

```
bool UKismetSystemLibrary::BoxOverlapComponentsWithOrientation(const UObject * WorldContextObject,const FVector BoxPos,FVector Extent,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class UPrimitiveComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330770)

Комментарий исходника

```
Returns an array of components that overlap the given box.
@param WorldContext	World context
@param BoxPos		Center of box.
@param Extent		Extents of box.
@param Orientation	Orientation of the box.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306130"></a>

## UKismetSystemLibrary::CapsuleOverlapActors

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1181 · prototype

```
bool UKismetSystemLibrary::CapsuleOverlapActors(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330771)

Комментарий исходника

```
Returns an array of actors that overlap the given capsule.
@param WorldContext	World context
@param CapsulePos	Center of the capsule.
@param Radius		Radius of capsule hemispheres and radius of center cylinder portion.
@param HalfHeight	Half-height of the capsule (from center of capsule to tip of hemisphere.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306131"></a>

## UKismetSystemLibrary::CapsuleOverlapActorsWithOrientation

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1197 · prototype

```
bool UKismetSystemLibrary::CapsuleOverlapActorsWithOrientation(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330772)

Комментарий исходника

```
Returns an array of actors that overlap the given capsule.
@param WorldContext	World context
@param CapsulePos	Center of the capsule.
@param Radius		Radius of capsule hemispheres and radius of center cylinder portion.
@param HalfHeight	Half-height of the capsule (from center of capsule to tip of hemisphere.
@param Orientation	Orientation of the box.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306132"></a>

## UKismetSystemLibrary::CapsuleOverlapComponents

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1212 · prototype

```
bool UKismetSystemLibrary::CapsuleOverlapComponents(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class UPrimitiveComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330773)

Комментарий исходника

```
Returns an array of components that overlap the given capsule.
@param WorldContext	World context
@param CapsulePos	Center of the capsule.
@param Radius		Radius of capsule hemispheres and radius of center cylinder portion.
@param HalfHeight	Half-height of the capsule (from center of capsule to tip of hemisphere.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306133"></a>

## UKismetSystemLibrary::CapsuleOverlapComponentsWithOrientation

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1228 · prototype

```
bool UKismetSystemLibrary::CapsuleOverlapComponentsWithOrientation(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class UPrimitiveComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330774)

Комментарий исходника

```
Returns an array of components that overlap the given capsule.
@param WorldContext	World context
@param CapsulePos	Center of the capsule.
@param Radius		Radius of capsule hemispheres and radius of center cylinder portion.
@param HalfHeight	Half-height of the capsule (from center of capsule to tip of hemisphere.
@param Orientation	Orientation of the box.
@param Filter		Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter	If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors		Returned array of actors. Unsorted.
@return				true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306134"></a>

## UKismetSystemLibrary::ComponentOverlapActors

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1241 · prototype

```
bool UKismetSystemLibrary::ComponentOverlapActors(UPrimitiveComponent * Component,const FTransform & ComponentTransform,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330775)

Комментарий исходника

```
Returns an array of actors that overlap the given component.
@param Component				Component to test with.
@param ComponentTransform	Defines where to place the component for overlap testing.
@param Filter				Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter			If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors				Returned array of actors. Unsorted.
@return						true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306135"></a>

## UKismetSystemLibrary::ComponentOverlapComponents

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1254 · prototype

```
bool UKismetSystemLibrary::ComponentOverlapComponents(UPrimitiveComponent * Component,const FTransform & ComponentTransform,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<class UPrimitiveComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330776)

Комментарий исходника

```
Returns an array of components that overlap the given component.
@param Component				Component to test with.
@param ComponentTransform	Defines where to place the component for overlap testing.
@param Filter				Option to restrict results to only static or only dynamic.  For efficiency.
@param ClassFilter			If set, will only return results of this class or subclasses of it.
@param ActorsToIgnore		Ignore these actors in the list
@param OutActors				Returned array of actors. Unsorted.
@return						true if there was an overlap that passed the filters, false otherwise.
```

<a id="sym-1306136"></a>

## UKismetSystemLibrary::LineTraceSingle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1270 · prototype

```
bool UKismetSystemLibrary::LineTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330777)

Комментарий исходника

```
Does a collision trace along the given line and returns the first blocking hit encountered.
This trace finds the objects that RESPONDS to the given TraceChannel

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param TraceChannel	
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306137"></a>

## UKismetSystemLibrary::LineTraceMulti

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1285 · prototype

```
bool UKismetSystemLibrary::LineTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330778)

Комментарий исходника

```
Does a collision trace along the given line and returns all hits encountered up to and including the first blocking hit.
This trace finds the objects that RESPOND to the given TraceChannel

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param TraceChannel	The channel to trace
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306138"></a>

## UKismetSystemLibrary::SphereTraceSingle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1300 · prototype

```
bool UKismetSystemLibrary::SphereTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330781)

Комментарий исходника

```
Sweeps a sphere along the given line and returns the first blocking hit encountered.
This trace finds the objects that RESPONDS to the given TraceChannel

@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the sphere to sweep
@param TraceChannel	
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306139"></a>

## UKismetSystemLibrary::SphereTraceMulti

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1316 · prototype

```
bool UKismetSystemLibrary::SphereTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330782)

Комментарий исходника

```
Sweeps a sphere along the given line and returns all hits encountered up to and including the first blocking hit.
This trace finds the objects that RESPOND to the given TraceChannel

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the sphere to sweep
@param TraceChannel	
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish.  The blocking hit will be the last hit, if there was one.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306140"></a>

## UKismetSystemLibrary::BoxTraceSingle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1332 · prototype

```
bool UKismetSystemLibrary::BoxTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330779)

Комментарий исходника

```
Sweeps a box along the given line and returns the first blocking hit encountered.
This trace finds the objects that RESPONDS to the given TraceChannel

@param Start			Start of line segment.
@param End			End of line segment.
@param HalfSize	    Distance from the center of box along each axis
@param Orientation	Orientation of the box
@param TraceChannel
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit			Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306141"></a>

## UKismetSystemLibrary::BoxTraceMulti

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1348 · prototype

```
bool UKismetSystemLibrary::BoxTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,FVector HalfSize,const FRotator Orientation,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330780)

Комментарий исходника

```
Sweeps a box along the given line and returns all hits encountered.
This trace finds the objects that RESPONDS to the given TraceChannel

@param Start			Start of line segment.
@param End			End of line segment.
@param HalfSize	    Distance from the center of box along each axis
@param Orientation	Orientation of the box
@param TraceChannel
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish. The blocking hit will be the last hit, if there was one.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306142"></a>

## UKismetSystemLibrary::CapsuleTraceSingle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1366 · prototype

```
bool UKismetSystemLibrary::CapsuleTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330783)

Комментарий исходника

```
Sweeps a capsule along the given line and returns the first blocking hit encountered.
This trace finds the objects that RESPOND to the given TraceChannel

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the capsule to sweep
@param HalfHeight	Distance from center of capsule to tip of hemisphere endcap.
@param TraceChannel	
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306143"></a>

## UKismetSystemLibrary::CapsuleTraceMulti

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1383 · prototype

```
bool UKismetSystemLibrary::CapsuleTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330784)

Комментарий исходника

```
Sweeps a capsule along the given line and returns all hits encountered up to and including the first blocking hit.
This trace finds the objects that RESPOND to the given TraceChannel

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the capsule to sweep
@param HalfHeight	Distance from center of capsule to tip of hemisphere endcap.
@param TraceChannel	
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish.  The blocking hit will be the last hit, if there was one.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306144"></a>

## UKismetSystemLibrary::LineTraceSingleForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1398 · prototype

```
bool UKismetSystemLibrary::LineTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330785)

Комментарий исходника

```
Does a collision trace along the given line and returns the first hit encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param ObjectTypes	Array of Object Types to trace 
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306145"></a>

## UKismetSystemLibrary::LineTraceMultiForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1413 · prototype

```
bool UKismetSystemLibrary::LineTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330786)

Комментарий исходника

```
Does a collision trace along the given line and returns all hits encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param ObjectTypes	Array of Object Types to trace 
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306146"></a>

## UKismetSystemLibrary::SphereTraceSingleForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1428 · prototype

```
bool UKismetSystemLibrary::SphereTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330787)

Комментарий исходника

```
Sweeps a sphere along the given line and returns the first hit encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the sphere to sweep
@param ObjectTypes	Array of Object Types to trace 
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306147"></a>

## UKismetSystemLibrary::SphereTraceMultiForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1444 · prototype

```
bool UKismetSystemLibrary::SphereTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330788)

Комментарий исходника

```
Sweeps a sphere along the given line and returns all hits encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the sphere to sweep
@param ObjectTypes	Array of Object Types to trace 
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish.  The blocking hit will be the last hit, if there was one.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306148"></a>

## UKismetSystemLibrary::BoxTraceSingleForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1461 · prototype

```
bool UKismetSystemLibrary::BoxTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330789)

Комментарий исходника

```
Sweeps a box along the given line and returns the first hit encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param Start			Start of line segment.
@param End			End of line segment.
@param Orientation	
@param HalfSize		Radius of the sphere to sweep
@param ObjectTypes	Array of Object Types to trace
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit			Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306149"></a>

## UKismetSystemLibrary::BoxTraceMultiForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1478 · prototype

```
bool UKismetSystemLibrary::BoxTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330790)

Комментарий исходника

```
Sweeps a box along the given line and returns all hits encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param Start			Start of line segment.
@param End			End of line segment.
@param Orientation
@param HalfSize		Radius of the sphere to sweep
@param ObjectTypes	Array of Object Types to trace
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish.  The blocking hit will be the last hit, if there was one.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306150"></a>

## UKismetSystemLibrary::CapsuleTraceSingleForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1495 · prototype

```
bool UKismetSystemLibrary::CapsuleTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330791)

Комментарий исходника

```
Sweeps a capsule along the given line and returns the first hit encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the capsule to sweep
@param HalfHeight	Distance from center of capsule to tip of hemisphere endcap.
@param ObjectTypes	Array of Object Types to trace 
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306151"></a>

## UKismetSystemLibrary::CapsuleTraceMultiForObjects

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1512 · prototype

```
bool UKismetSystemLibrary::CapsuleTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330792)

Комментарий исходника

```
Sweeps a capsule along the given line and returns all hits encountered.
This only finds objects that are of a type specified by ObjectTypes.

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the capsule to sweep
@param HalfHeight	Distance from center of capsule to tip of hemisphere endcap.
@param ObjectTypes	Array of Object Types to trace 
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish.  The blocking hit will be the last hit, if there was one.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306152"></a>

## UKismetSystemLibrary::LineTraceSingleByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1528 · prototype

```
bool UKismetSystemLibrary::LineTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330793)

Комментарий исходника

```
Trace a ray against the world using a specific profile and return the first blocking hit

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit			Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306153"></a>

## UKismetSystemLibrary::LineTraceMultiByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1544 · prototype

```
bool UKismetSystemLibrary::LineTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330794)

Комментарий исходника

```
Trace a ray against the world using a specific profile and return overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit		Properties of the trace hit.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306154"></a>

## UKismetSystemLibrary::SphereTraceSingleByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1558 · prototype

```
bool UKismetSystemLibrary::SphereTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330797)

Комментарий исходника

```
Sweep a sphere against the world and return the first blocking hit using a specific profile

@param Start			Start of line segment.
@param End			End of line segment.
@param Radius			Radius of the sphere to sweep
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit			Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306155"></a>

## UKismetSystemLibrary::SphereTraceMultiByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1575 · prototype

```
bool UKismetSystemLibrary::SphereTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330798)

Комментарий исходника

```
Sweep a sphere against the world and return all initial overlaps using a specific profile, then overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius		Radius of the sphere to sweep
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish.  The blocking hit will be the last hit, if there was one.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306156"></a>

## UKismetSystemLibrary::BoxTraceSingleByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1590 · prototype

```
bool UKismetSystemLibrary::BoxTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330795)

Комментарий исходника

```
Sweep a box against the world and return the first blocking hit using a specific profile

@param Start			Start of line segment.
@param End			End of line segment.
@param HalfSize	    Distance from the center of box along each axis
@param Orientation	Orientation of the box
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit			Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306157"></a>

## UKismetSystemLibrary::BoxTraceMultiByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1607 · prototype

```
bool UKismetSystemLibrary::BoxTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,FVector HalfSize,const FRotator Orientation,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330796)

Комментарий исходника

```
Sweep a box against the world and return all initial overlaps using a specific profile, then overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that

@param Start			Start of line segment.
@param End			End of line segment.
@param HalfSize	    Distance from the center of box along each axis
@param Orientation	Orientation of the box
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish. The blocking hit will be the last hit, if there was one.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306158"></a>

## UKismetSystemLibrary::CapsuleTraceSingleByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1624 · prototype

```
bool UKismetSystemLibrary::CapsuleTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330799)

Комментарий исходника

```
Sweep a capsule against the world and return the first blocking hit using a specific profile

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius			Radius of the capsule to sweep
@param HalfHeight		Distance from center of capsule to tip of hemisphere endcap.
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHit			Properties of the trace hit.
@return				True if there was a hit, false otherwise.
```

<a id="sym-1306159"></a>

## UKismetSystemLibrary::CapsuleTraceMultiByProfile

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1642 · prototype

```
bool UKismetSystemLibrary::CapsuleTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330800)

Комментарий исходника

```
Sweep a capsule against the world and return all initial overlaps using a specific profile, then overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that

@param WorldContext	World context
@param Start			Start of line segment.
@param End			End of line segment.
@param Radius			Radius of the capsule to sweep
@param HalfHeight		Distance from center of capsule to tip of hemisphere endcap.
@param ProfileName	The 'profile' used to determine which components to hit
@param bTraceComplex	True to test against complex collision, false to test against simplified collision.
@param OutHits		A list of hits, sorted along the trace from start to finish.  The blocking hit will be the last hit, if there was one.
@return				True if there was a blocking hit, false otherwise.
```

<a id="sym-1306160"></a>

## UKismetSystemLibrary::GetCollisionProfileNames

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1646 · prototype

```
TArray<FName> UKismetSystemLibrary::GetCollisionProfileNames()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330801)

<a id="sym-1306161"></a>

## UKismetSystemLibrary::GetActorListFromComponentList

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1657 · prototype

```
void UKismetSystemLibrary::GetActorListFromComponentList(const TArray<class UPrimitiveComponent * > & ComponentList,UClass * ActorClassFilter,TArray<class AActor * > & OutActorList)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330764)

Комментарий исходника

```
Returns an array of unique actors represented by the given list of components.
@param ComponentList		List of components.
@param ClassFilter		If set, will only return results of this class or subclasses of it.
@param OutActorList		Start of line segment.
```

<a id="sym-1306162"></a>

## UKismetSystemLibrary::DrawDebugLine

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1664 · prototype

```
void UKismetSystemLibrary::DrawDebugLine(const UObject * WorldContextObject,const FVector LineStart,const FVector LineEnd,FLinearColor LineColor,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug line
```

<a id="sym-1306163"></a>

## UKismetSystemLibrary::DrawDebugCircle

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1668 · prototype

```
void UKismetSystemLibrary::DrawDebugCircle(const UObject * WorldContextObject,FVector Center,float Radius,int32 NumSegments=12,FLinearColor LineColor=FLinearColor::White,float Duration=0.f,float Thickness=0.f,FVector YAxis=FVector (0.f,1.f,0.f),FVector ZAxis=FVector (0.f,0.f,1.f),bool bDrawAxis=false,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330803)

Комментарий исходника

```
Draw a debug circle!
```

<a id="sym-1306164"></a>

## UKismetSystemLibrary::DrawDebugPoint

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1672 · prototype

```
void UKismetSystemLibrary::DrawDebugPoint(const UObject * WorldContextObject,const FVector Position,float Size,FLinearColor PointColor,float Duration=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug point
```

<a id="sym-1306165"></a>

## UKismetSystemLibrary::DrawDebugArrow

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1676 · prototype

```
void UKismetSystemLibrary::DrawDebugArrow(const UObject * WorldContextObject,const FVector LineStart,const FVector LineEnd,float ArrowSize,FLinearColor LineColor,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw directional arrow, pointing from LineStart to LineEnd.
```

<a id="sym-1306166"></a>

## UKismetSystemLibrary::DrawDebugBox

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1680 · prototype

```
void UKismetSystemLibrary::DrawDebugBox(const UObject * WorldContextObject,const FVector Center,FVector Extent,FLinearColor LineColor,const FRotator Rotation=FRotator::ZeroRotator,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug box
```

<a id="sym-1306167"></a>

## UKismetSystemLibrary::DrawDebugCoordinateSystem

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1684 · prototype

```
void UKismetSystemLibrary::DrawDebugCoordinateSystem(const UObject * WorldContextObject,const FVector AxisLoc,const FRotator AxisRot,float Scale=1.f,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug coordinate system.
```

<a id="sym-1306168"></a>

## UKismetSystemLibrary::DrawDebugSphere

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1688 · prototype

```
void UKismetSystemLibrary::DrawDebugSphere(const UObject * WorldContextObject,const FVector Center,float Radius=100.f,int32 Segments=12,FLinearColor LineColor=FLinearColor::White,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug sphere
```

<a id="sym-1306169"></a>

## UKismetSystemLibrary::DrawDebugCylinder

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1692 · prototype

```
void UKismetSystemLibrary::DrawDebugCylinder(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius=100.f,int32 Segments=12,FLinearColor LineColor=FLinearColor::White,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug cylinder
```

<a id="sym-1306170"></a>

## UKismetSystemLibrary::DrawDebugCone

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1696 · prototype

```
void UKismetSystemLibrary::DrawDebugCone(const UObject * WorldContextObject,const FVector Origin,const FVector Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FLinearColor LineColor,float Duration=0.f,float Thickness=0.f)
```

Комментарий исходника

```
Draw a debug cone
```

<a id="sym-1306171"></a>

## UKismetSystemLibrary::DrawDebugConeInDegrees

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1703 · prototype

```
void UKismetSystemLibrary::DrawDebugConeInDegrees(const UObject * WorldContextObject,const FVector Origin,const FVector Direction,float Length=100.f,float AngleWidth=45.f,float AngleHeight=45.f,int32 NumSides=12,FLinearColor LineColor=FLinearColor::White,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug cone 
Angles are specified in degrees
```

<a id="sym-1306172"></a>

## UKismetSystemLibrary::DrawDebugCapsule

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1707 · prototype

```
void UKismetSystemLibrary::DrawDebugCapsule(const UObject * WorldContextObject,const FVector Center,float HalfHeight,float Radius,const FRotator Rotation,FLinearColor LineColor=FLinearColor::White,float Duration=0.f,float Thickness=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draw a debug capsule
```

<a id="sym-1306173"></a>

## UKismetSystemLibrary::DrawDebugString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1711 · prototype

```
void UKismetSystemLibrary::DrawDebugString(const UObject * WorldContextObject,const FVector TextLocation,const FString & Text,class AActor * TestBaseActor=NULL,FLinearColor TextColor=FLinearColor::White,float Duration=0.f)
```

Комментарий исходника

```
Draw a debug string at a 3d world location.
```

<a id="sym-1306174"></a>

## UKismetSystemLibrary::FlushDebugStrings

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1718 · prototype

```
void UKismetSystemLibrary::FlushDebugStrings(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330814)

Комментарий исходника

```
Removes all debug strings. 

@param WorldContext	World context
```

<a id="sym-1306175"></a>

## UKismetSystemLibrary::DrawDebugPlane

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1722 · prototype

```
void UKismetSystemLibrary::DrawDebugPlane(const UObject * WorldContextObject,const FPlane & PlaneCoordinates,const FVector Location,float Size,FLinearColor PlaneColor=FLinearColor::White,float Duration=0.f,EDrawDebugSceneDepthPriorityGroup DepthPriority=EDrawDebugSceneDepthPriorityGroup::World)
```

Комментарий исходника

```
Draws a debug plane.
```

<a id="sym-1306176"></a>

## UKismetSystemLibrary::FlushPersistentDebugLines

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1730 · prototype

```
void UKismetSystemLibrary::FlushPersistentDebugLines(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330816)

Комментарий исходника

```
Flush all persistent debug lines and shapes.

@param WorldContext	World context
```

<a id="sym-1306177"></a>

## UKismetSystemLibrary::DrawDebugFrustum

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1734 · prototype

```
void UKismetSystemLibrary::DrawDebugFrustum(const UObject * WorldContextObject,const FTransform & FrustumTransform,FLinearColor FrustumColor=FLinearColor::White,float Duration=0.f,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330817)

Комментарий исходника

```
Draws a debug frustum.
```

<a id="sym-1306178"></a>

## UKismetSystemLibrary::DrawDebugCamera

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1738 · prototype

```
void UKismetSystemLibrary::DrawDebugCamera(const ACameraActor * CameraActor,FLinearColor CameraColor=FLinearColor::White,float Duration=0.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330818)

Комментарий исходника

```
Draw a debug camera shape.
```

<a id="sym-1306179"></a>

## UKismetSystemLibrary::DrawDebugFloatHistoryTransform

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1742 · prototype

```
void UKismetSystemLibrary::DrawDebugFloatHistoryTransform(const UObject * WorldContextObject,const FDebugFloatHistory & FloatHistory,const FTransform & DrawTransform,FVector2D DrawSize,FLinearColor DrawColor=FLinearColor::White,float Duration=0.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330819)

Комментарий исходника

```
Draws a 2D Histogram of size 'DrawSize' based FDebugFloatHistory struct, using DrawTransform for the position in the world.
```

<a id="sym-1306180"></a>

## UKismetSystemLibrary::DrawDebugFloatHistoryLocation

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1746 · prototype

```
void UKismetSystemLibrary::DrawDebugFloatHistoryLocation(const UObject * WorldContextObject,const FDebugFloatHistory & FloatHistory,FVector DrawLocation,FVector2D DrawSize,FLinearColor DrawColor=FLinearColor::White,float Duration=0.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330820)

Комментарий исходника

```
Draws a 2D Histogram of size 'DrawSize' based FDebugFloatHistory struct, using DrawLocation for the location in the world, rotation will face camera of first player.
```

<a id="sym-1306181"></a>

## UKismetSystemLibrary::AddFloatHistorySample

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1749 · prototype

```
FDebugFloatHistory UKismetSystemLibrary::AddFloatHistorySample(float Value,const FDebugFloatHistory & FloatHistory)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330821)

<a id="sym-1306182"></a>

## UKismetSystemLibrary::CreateCopyForUndoBuffer

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1753 · prototype

```
void UKismetSystemLibrary::CreateCopyForUndoBuffer(UObject * ObjectToModify)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330822)

Комментарий исходника

```
Mark as modified.
```

<a id="sym-1306183"></a>

## UKismetSystemLibrary::GetComponentBounds

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1757 · prototype

```
void UKismetSystemLibrary::GetComponentBounds(const USceneComponent * Component,FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330823)

Комментарий исходника

```
Get bounds
```

<a id="sym-1306184"></a>

## UKismetSystemLibrary::GetActorBounds

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1760 · prototype

```
void UKismetSystemLibrary::GetActorBounds(const AActor * Actor,FVector & Origin,FVector & BoxExtent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330824)

<a id="sym-1306185"></a>

## UKismetSystemLibrary::GetRenderingDetailMode

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1770 · prototype

```
int32 UKismetSystemLibrary::GetRenderingDetailMode()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330830)

Комментарий исходника

```
Get the clamped state of r.DetailMode, see console variable help (allows for scalability, cannot be used in construction scripts)
0: low, show objects with DetailMode low
1: medium, show objects with DetailMode medium or below
2: high, show objects with DetailMode high or below
3: epic, show all objects
```

<a id="sym-1306186"></a>

## UKismetSystemLibrary::GetRenderingMaterialQualityLevel

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1779 · prototype

```
int32 UKismetSystemLibrary::GetRenderingMaterialQualityLevel()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330831)

Комментарий исходника

```
Get the clamped state of r.MaterialQualityLevel, see console variable help (allows for scalability, cannot be used in construction scripts)
0: low
1: high
2: medium
```

<a id="sym-1306187"></a>

## UKismetSystemLibrary::GetSupportedFullscreenResolutions

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1786 · prototype

```
bool UKismetSystemLibrary::GetSupportedFullscreenResolutions(TArray<FIntPoint> & Resolutions)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330832)

Комментарий исходника

```
Gets the list of support fullscreen resolutions.
@return true if successfully queried the device for available resolutions.
```

<a id="sym-1306188"></a>

## UKismetSystemLibrary::GetConvenientWindowedResolutions

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1793 · prototype

```
bool UKismetSystemLibrary::GetConvenientWindowedResolutions(TArray<FIntPoint> & Resolutions)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330833)

Комментарий исходника

```
Gets the list of windowed resolutions which are convenient for the current primary display size.
@return true if successfully queried the device for available resolutions.
```

<a id="sym-1306189"></a>

## UKismetSystemLibrary::GetMinYResolutionForUI

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1800 · prototype

```
int32 UKismetSystemLibrary::GetMinYResolutionForUI()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330834)

Комментарий исходника

```
Gets the smallest Y resolution we want to support in the UI, clamped within reasons
@return value in pixels
```

<a id="sym-1306190"></a>

## UKismetSystemLibrary::GetMinYResolutionFor3DView

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1807 · prototype

```
int32 UKismetSystemLibrary::GetMinYResolutionFor3DView()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330835)

Комментарий исходника

```
Gets the smallest Y resolution we want to support in the 3D view, clamped within reasons
@return value in pixels
```

<a id="sym-1306191"></a>

## UKismetSystemLibrary::LaunchURL

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1811 · prototype

```
void UKismetSystemLibrary::LaunchURL(const FString & URL)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330836)

Комментарий исходника

```
Opens the specified URL in the platform's web browser of choice
```

<a id="sym-1306192"></a>

## UKismetSystemLibrary::LaunchExternalUrl

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1815 · prototype

```
void UKismetSystemLibrary::LaunchExternalUrl(const TArray<FString> & InDomainStrings,const FString & URL)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330837)

Комментарий исходника

```
Opens an external URL in the platform's web browser of choice if it meets the allowlist of passed in domains
```

<a id="sym-1306193"></a>

## UKismetSystemLibrary::CanLaunchURL

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1818 · prototype

```
bool UKismetSystemLibrary::CanLaunchURL(const FString & URL)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330838)

<a id="sym-1306194"></a>

## UKismetSystemLibrary::CollectGarbage

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1823 · prototype

```
void UKismetSystemLibrary::CollectGarbage()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330839)

Комментарий исходника

```
Deletes all unreferenced objects, keeping only referenced objects (this command will be queued and happen at the end of the frame)
Note: This can be a slow operation, and should only be performed where a hitch would be acceptable
```

<a id="sym-1306195"></a>

## UKismetSystemLibrary::ShowAdBanner

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1833 · prototype

```
void UKismetSystemLibrary::ShowAdBanner(int32 AdIdIndex,bool bShowOnBottomOfScreen)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330840)

Комментарий исходника

```
Will show an ad banner (iAd on iOS, or AdMob on Android) on the top or bottom of screen, on top of the GL view (doesn't resize the view)
(iOS and Android only)

@param AdIdIndex The index of the ID to select for the ad to show
@param bShowOnBottomOfScreen If true, the iAd will be shown at the bottom of the screen, top otherwise
```

<a id="sym-1306196"></a>

## UKismetSystemLibrary::GetAdIDCount

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1839 · prototype

```
int32 UKismetSystemLibrary::GetAdIDCount()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330841)

Комментарий исходника

```
Retrieves the total number of Ad IDs that can be selected between
```

<a id="sym-1306197"></a>

## UKismetSystemLibrary::HideAdBanner

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1846 · prototype

```
void UKismetSystemLibrary::HideAdBanner()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330842)

Комментарий исходника

```
Hides the ad banner (iAd on iOS, or AdMob on Android). Will force close the ad if it's open
(iOS and Android only)
```

<a id="sym-1306198"></a>

## UKismetSystemLibrary::ForceCloseAdBanner

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1853 · prototype

```
void UKismetSystemLibrary::ForceCloseAdBanner()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330843)

Комментарий исходника

```
Forces closed any displayed ad. Can lead to loss of revenue
(iOS and Android only)
```

<a id="sym-1306199"></a>

## UKismetSystemLibrary::LoadInterstitialAd

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1862 · prototype

```
void UKismetSystemLibrary::LoadInterstitialAd(int32 AdIdIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330844)

Комментарий исходника

```
Will load a fullscreen interstitial AdMob ad. Call this before using ShowInterstitialAd
(Android only)

@param AdIdIndex The index of the ID to select for the ad to show
```

<a id="sym-1306200"></a>

## UKismetSystemLibrary::IsInterstitialAdAvailable

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1869 · prototype

```
bool UKismetSystemLibrary::IsInterstitialAdAvailable()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330845)

Комментарий исходника

```
Returns true if the requested interstitial ad is loaded and ready
(Android only)
```

<a id="sym-1306201"></a>

## UKismetSystemLibrary::IsInterstitialAdRequested

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1876 · prototype

```
bool UKismetSystemLibrary::IsInterstitialAdRequested()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330846)

Комментарий исходника

```
Returns true if the requested interstitial ad has been successfully requested (false if load request fails)
(Android only)
```

<a id="sym-1306202"></a>

## UKismetSystemLibrary::ShowInterstitialAd

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1883 · prototype

```
void UKismetSystemLibrary::ShowInterstitialAd()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330847)

Комментарий исходника

```
Shows the loaded interstitial ad (loaded with LoadInterstitialAd)
(Android only)
```

<a id="sym-1306203"></a>

## UKismetSystemLibrary::ShowPlatformSpecificLeaderboardScreen

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1889 · prototype

```
void UKismetSystemLibrary::ShowPlatformSpecificLeaderboardScreen(const FString & CategoryName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330848)

Комментарий исходника

```
Displays the built-in leaderboard GUI (iOS and Android only; this function may be renamed or moved in a future release)
```

<a id="sym-1306204"></a>

## UKismetSystemLibrary::ShowPlatformSpecificAchievementsScreen

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1897 · prototype

```
void UKismetSystemLibrary::ShowPlatformSpecificAchievementsScreen(const class APlayerController * SpecificPlayer)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330849)

Комментарий исходника

```
Displays the built-in achievements GUI (iOS and Android only; this function may be renamed or moved in a future release)

@param SpecificPlayer Specific player's achievements to show. May not be supported on all platforms. If null, defaults to the player with ControllerId 0
```

<a id="sym-1306205"></a>

## UKismetSystemLibrary::IsLoggedIn

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1905 · prototype

```
bool UKismetSystemLibrary::IsLoggedIn(const APlayerController * SpecificPlayer)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330850)

Комментарий исходника

```
Returns whether the player is logged in to the currently active online subsystem.

@param Player Specific player's login status to get. May not be supported on all platforms. If null, defaults to the player with ControllerId 0.
```

<a id="sym-1306206"></a>

## UKismetSystemLibrary::IsScreensaverEnabled

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1912 · prototype

```
bool UKismetSystemLibrary::IsScreensaverEnabled()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330852)

Комментарий исходника

```
Returns true if screen saver is enabled.
```

<a id="sym-1306207"></a>

## UKismetSystemLibrary::ControlScreensaver

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1919 · prototype

```
void UKismetSystemLibrary::ControlScreensaver(bool bAllowScreenSaver)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330853)

Комментарий исходника

```
Allows or inhibits screensaver
@param	bAllowScreenSaver		If false, don't allow screensaver if possible, otherwise allow default behavior
```

<a id="sym-1306208"></a>

## UKismetSystemLibrary::SetVolumeButtonsHandledBySystem

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1926 · prototype

```
void UKismetSystemLibrary::SetVolumeButtonsHandledBySystem(bool bEnabled)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330854)

Комментарий исходника

```
Allows or inhibits system default handling of volume up and volume down buttons (Android only)
@param	bEnabled				If true, allow Android to handle volume up and down events
```

<a id="sym-1306209"></a>

## UKismetSystemLibrary::GetVolumeButtonsHandledBySystem

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1932 · prototype

```
bool UKismetSystemLibrary::GetVolumeButtonsHandledBySystem()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330855)

Комментарий исходника

```
Returns true if system default handling of volume up and volume down buttons enabled (Android only)
```

<a id="sym-1306210"></a>

## UKismetSystemLibrary::SetGamepadsBlockDeviceFeedback

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1938 · prototype

```
void UKismetSystemLibrary::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330856)

Комментарий исходника

```
Sets whether attached gamepads will block feedback from the device itself (Mobile only).
```

<a id="sym-1306211"></a>

## UKismetSystemLibrary::ResetGamepadAssignments

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1944 · prototype

```
void UKismetSystemLibrary::ResetGamepadAssignments()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330857)

Комментарий исходника

```
Resets the gamepad to player controller id assignments (Android and iOS only)
```

<a id="sym-1306212"></a>

## UKismetSystemLibrary::ResetGamepadAssignmentToController

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1950 · prototype

```
void UKismetSystemLibrary::ResetGamepadAssignmentToController(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330858)

Комментарий исходника

```
Resets the gamepad assignment to player controller id (Android and iOS only)
```

<a id="sym-1306213"></a>

## UKismetSystemLibrary::IsControllerAssignedToGamepad

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1956 · prototype

```
bool UKismetSystemLibrary::IsControllerAssignedToGamepad(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330859)

Комментарий исходника

```
Returns true if controller id assigned to a gamepad (Android and iOS only)
```

<a id="sym-1306214"></a>

## UKismetSystemLibrary::GetGamepadControllerName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1962 · prototype

```
FString UKismetSystemLibrary::GetGamepadControllerName(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330860)

Комментарий исходника

```
Returns name of controller if assigned to a gamepad (or None if not assigned) (Android and iOS only)
```

<a id="sym-1306215"></a>

## UKismetSystemLibrary::GetGamepadButtonGlyph

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1968 · prototype

```
UTexture2D * UKismetSystemLibrary::GetGamepadButtonGlyph(const FString & ButtonKey,int32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330861)

Комментарий исходника

```
Returns glyph assigned to a gamepad button (or a null ptr if not assigned) (iOS and tvOS only)
```

<a id="sym-1306216"></a>

## UKismetSystemLibrary::SetSuppressViewportTransitionMessage

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1977 · prototype

```
void UKismetSystemLibrary::SetSuppressViewportTransitionMessage(const UObject * WorldContextObject,bool bState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330862)

Комментарий исходника

```
Sets the state of the transition message rendered by the viewport. (The blue text displayed when the game is paused and so forth.)

@param WorldContextObject	World context
@param State					set true to suppress transition message
```

<a id="sym-1306217"></a>

## UKismetSystemLibrary::GetPreferredLanguages

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1984 · prototype

```
TArray<FString> UKismetSystemLibrary::GetPreferredLanguages()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330863)

Комментарий исходника

```
Returns an array of the user's preferred languages in order of preference
@return An array of language IDs ordered from most preferred to least
```

<a id="sym-1306218"></a>

## UKismetSystemLibrary::GetDefaultLanguage

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 1996 · prototype

```
FString UKismetSystemLibrary::GetDefaultLanguage()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330864)

Комментарий исходника

```
Get the default language (for localization) used by this platform
@note This is typically the same as GetDefaultLocale unless the platform distinguishes between the two
@note This should be returned in IETF language tag form:
 - A two-letter ISO 639-1 language code (eg, "zh")
 - An optional four-letter ISO 15924 script code (eg, "Hans")
 - An optional two-letter ISO 3166-1 country code (eg, "CN")
@return The language as an IETF language tag (eg, "zh-Hans-CN")
```

<a id="sym-1306219"></a>

## UKismetSystemLibrary::GetDefaultLocale

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2007 · prototype

```
FString UKismetSystemLibrary::GetDefaultLocale()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330865)

Комментарий исходника

```
Get the default locale (for internationalization) used by this platform
@note This should be returned in IETF language tag form:
 - A two-letter ISO 639-1 language code (eg, "zh")
 - An optional four-letter ISO 15924 script code (eg, "Hans")
 - An optional two-letter ISO 3166-1 country code (eg, "CN")
@return The locale as an IETF language tag (eg, "zh-Hans-CN")
```

<a id="sym-1306220"></a>

## UKismetSystemLibrary::GetLocalCurrencyCode

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2014 · prototype

```
FString UKismetSystemLibrary::GetLocalCurrencyCode()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330866)

Комментарий исходника

```
Returns the currency code associated with the device's locale
@return the currency code associated with the device's locale
```

<a id="sym-1306221"></a>

## UKismetSystemLibrary::GetLocalCurrencySymbol

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2021 · prototype

```
FString UKismetSystemLibrary::GetLocalCurrencySymbol()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330867)

Комментарий исходника

```
Returns the currency symbol associated with the device's locale
@return the currency symbol associated with the device's locale
```

<a id="sym-1306222"></a>

## UKismetSystemLibrary::RegisterForRemoteNotifications

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2028 · prototype

```
void UKismetSystemLibrary::RegisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330885)

Комментарий исходника

```
Requests permission to send remote notifications to the user's device.
(Android and iOS only)
```

<a id="sym-1306223"></a>

## UKismetSystemLibrary::UnregisterForRemoteNotifications

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2035 · prototype

```
void UKismetSystemLibrary::UnregisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330886)

Комментарий исходника

```
Requests Requests unregistering from receiving remote notifications to the user's device.
(Android only)
```

<a id="sym-1306224"></a>

## UKismetSystemLibrary::SetUserActivity

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2041 · prototype

```
void UKismetSystemLibrary::SetUserActivity(const FUserActivity & UserActivity)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330887)

Комментарий исходника

```
Tells the engine what the user is doing for debug, analytics, etc.
```

<a id="sym-1306225"></a>

## UKismetSystemLibrary::GetCommandLine

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2047 · prototype

```
FString UKismetSystemLibrary::GetCommandLine()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330888)

Комментарий исходника

```
Returns the command line that the process was launched with.
```

<a id="sym-1306226"></a>

## UKismetSystemLibrary::ParseCommandLine

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2058 · prototype

```
void UKismetSystemLibrary::ParseCommandLine(const FString & InCmdLine,TArray<FString> & OutTokens,TArray<FString> & OutSwitches,TMap<FString,FString> & OutParams)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330889)

Комментарий исходника

```
Parses the given string into loose tokens, switches (arguments that begin with - or /) and parameters (-mySwitch=myVar)

@param	InCmdLine			The the string to parse (ie '-foo -bar=/game/baz testtoken' )
@param	OutTokens[out]		Filled with all loose tokens found in the string (ie: testToken in above example)
@param	OutSwitches[out]	Filled with all switches found in the string (ie -foo)
@param	OutParams[out]		Filled with all switches found in the string with the format key = value (ie: -bar, /game/baz)
```

<a id="sym-1306227"></a>

## UKismetSystemLibrary::ParseParam

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2065 · prototype

```
bool UKismetSystemLibrary::ParseParam(const FString & InString,const FString & InParam)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330890)

Комментарий исходника

```
Returns true if the string has -param in it (do not specify the leading -)
```

<a id="sym-1306228"></a>

## UKismetSystemLibrary::ParseParamValue

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2071 · prototype

```
bool UKismetSystemLibrary::ParseParamValue(const FString & InString,const FString & InParam,FString & OutValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330891)

Комментарий исходника

```
Returns 'value' if -option=value is in the string
```

<a id="sym-1306229"></a>

## UKismetSystemLibrary::IsUnattended

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2079 · prototype

```
bool UKismetSystemLibrary::IsUnattended()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330892)

Комментарий исходника

```
Returns true if running unattended (-unattended is on the command line)

@return	Unattended state
```

<a id="sym-1306230"></a>

## UKismetSystemLibrary::GetEditorProperty

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2094 · prototype

```
bool UKismetSystemLibrary::GetEditorProperty(UObject * Object,const FName PropertyName,int32 & PropertyValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330893)

Комментарий исходника

```
Attempts to retrieve the value of a named property from the given object.

@param Object The object you want to retrieve a property value from.
@param PropertyName The name of the object property to retrieve the value from.
@param PropertyValue The retrieved property value, if found.

@return Whether the property value was found and correctly retrieved.
```

<a id="sym-1306231"></a>

## UKismetSystemLibrary::Generic_GetEditorProperty

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2095 · prototype

```
bool UKismetSystemLibrary::Generic_GetEditorProperty(const UObject * Object,const FName PropertyName,void * ValuePtr,const FProperty * ValueProp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330894)

<a id="sym-1306232"></a>

## UKismetSystemLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2096 · prototype

```
UKismetSystemLibrary::DECLARE_FUNCTION(execGetEditorProperty)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1306233"></a>

## UKismetSystemLibrary::SetEditorProperty

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2109 · prototype

```
bool UKismetSystemLibrary::SetEditorProperty(UObject * Object,const FName PropertyName,const int32 & PropertyValue,const EPropertyAccessChangeNotifyMode ChangeNotifyMode)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330896)

Комментарий исходника

```
Attempts to set the value of a named property on the given object.

@param Object The object you want to set a property value on.
@param PropertyName The name of the object property to set the value of.
@param PropertyValue The property value to set.
@param ChangeNotifyMode When to emit property change notifications.

@return Whether the property value was found and correctly set.
```

<a id="sym-1306234"></a>

## UKismetSystemLibrary::Generic_SetEditorProperty

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2110 · prototype

```
bool UKismetSystemLibrary::Generic_SetEditorProperty(UObject * Object,const FName PropertyName,const void * ValuePtr,const FProperty * ValueProp,const EPropertyAccessChangeNotifyMode ChangeNotifyMode)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330897)

<a id="sym-1306235"></a>

## UKismetSystemLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2111 · prototype

```
UKismetSystemLibrary::DECLARE_FUNCTION(execSetEditorProperty)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1306236"></a>

## UKismetSystemLibrary::ResetEditorProperty

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2123 · prototype

```
bool UKismetSystemLibrary::ResetEditorProperty(UObject * Object,const FName PropertyName,const EPropertyAccessChangeNotifyMode ChangeNotifyMode=EPropertyAccessChangeNotifyMode::Default)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330901)

Комментарий исходника

```
Attempts to reset the value of a named property on the given object so that it matches the value of the archetype.

@param Object The object you want to reset a property value on.
@param PropertyName The name of the object property to reset the value of.
@param ChangeNotifyMode When to emit property change notifications.

@return Whether the property value was found and correctly reset.
```

<a id="sym-1306237"></a>

## UKismetSystemLibrary::IsEditorPropertyOverridden

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2134 · prototype

```
EEditorPropertyValueState UKismetSystemLibrary::IsEditorPropertyOverridden(UObject * Object,const FName PropertyName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330902)

Комментарий исходника

```
Attempts to query whether the value of a named property on the given object overrides the value of its archetype (ie, would ResetEditorProperty do anything?).

@param Object The object you want to query a property value on.
@param PropertyName The name of the object property to query the value of.

@return What state the requested property is in.
```

<a id="sym-1306238"></a>

## UKismetSystemLibrary::BeginTransaction

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2152 · prototype

```
int32 UKismetSystemLibrary::BeginTransaction(const FString & Context,FText Description,UObject * PrimaryObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330904)

Комментарий исходника

```
Begin a new undo transaction. An undo transaction is defined as all actions which take place when the user selects "undo" a single time.
@note If there is already an active transaction in progress, then this increments that transaction's action counter instead of beginning a new transaction.
@note You must call TransactObject before modifying each object that should be included in this undo transaction.
@note Only available in the editor.

@param	Context			The context for the undo session. Typically the tool/editor that caused the undo operation.
@param	Description		The description for the undo session. This is the text that will appear in the "Edit" menu next to the Undo item.
@param	PrimaryObject	The primary object that the undo session operators on (can be null, and mostly is).

@return	The number of active actions when BeginTransaction was called (values greater than 0 indicate that there was already an existing undo transaction in progress), or -1 on failure.
```

<a id="sym-1306239"></a>

## UKismetSystemLibrary::EndTransaction

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2161 · prototype

```
int32 UKismetSystemLibrary::EndTransaction()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330905)

Комментарий исходника

```
Attempt to end the current undo transaction. Only successful if the transaction's action counter is 1.
@note Only available in the editor.

@return	The number of active actions when EndTransaction was called (a value of 1 indicates that the transaction was successfully closed), or -1 on failure.
```

<a id="sym-1306240"></a>

## UKismetSystemLibrary::CancelTransaction

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2170 · prototype

```
void UKismetSystemLibrary::CancelTransaction(const int32 Index)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330906)

Комментарий исходника

```
Cancel the current transaction, and no longer capture actions to be placed in the undo buffer.
@note Only available in the editor.

@param	Index		The action counter to cancel transactions from (as returned by a call to BeginTransaction).
```

<a id="sym-1306241"></a>

## UKismetSystemLibrary::TransactObject

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2180 · prototype

```
void UKismetSystemLibrary::TransactObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330907)

Комментарий исходника

```
Notify the current transaction (if any) that this object is about to be modified and should be placed into the undo buffer.
@note Internally this calls Modify on the given object, so will also mark the owner package dirty.
@note Only available in the editor.

@param	Object		The object that is about to be modified.
```

<a id="sym-1306242"></a>

## UKismetSystemLibrary::SnapshotObject

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2190 · prototype

```
void UKismetSystemLibrary::SnapshotObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330908)

Комментарий исходника

```
Notify the current transaction (if any) that this object is about to be modified and should be snapshot for intermediate update.
@note Internally this calls SnapshotTransactionBuffer on the given object.
@note Only available in the editor.

@param	Object		The object that is about to be modified.
```

<a id="sym-1306243"></a>

## UKismetSystemLibrary::GetObjectFromPrimaryAssetId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2196 · prototype

```
UObject * UKismetSystemLibrary::GetObjectFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330909)

Комментарий исходника

```
Returns the Object associated with a Primary Asset Id, this will only return a valid object if it is in memory, it will not load it
```

<a id="sym-1306244"></a>

## UKismetSystemLibrary::GetClassFromPrimaryAssetId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2200 · prototype

```
TSubclassOf<UObject> UKismetSystemLibrary::GetClassFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330910)

Комментарий исходника

```
Returns the Blueprint Class associated with a Primary Asset Id, this will only return a valid object if it is in memory, it will not load it
```

<a id="sym-1306245"></a>

## UKismetSystemLibrary::GetSoftObjectReferenceFromPrimaryAssetId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2204 · prototype

```
TSoftObjectPtr<UObject> UKismetSystemLibrary::GetSoftObjectReferenceFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330911)

Комментарий исходника

```
Returns the Object Id associated with a Primary Asset Id, this works even if the asset is not loaded
```

<a id="sym-1306246"></a>

## UKismetSystemLibrary::GetSoftClassReferenceFromPrimaryAssetId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2208 · prototype

```
TSoftClassPtr<UObject> UKismetSystemLibrary::GetSoftClassReferenceFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330912)

Комментарий исходника

```
Returns the Blueprint Class Id associated with a Primary Asset Id, this works even if the asset is not loaded
```

<a id="sym-1306247"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromObject

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2212 · prototype

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330913)

Комментарий исходника

```
Returns the Primary Asset Id for an Object, this can return an invalid one if not registered
```

<a id="sym-1306248"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromClass

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2216 · prototype

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromClass(TSubclassOf<UObject> Class)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330914)

Комментарий исходника

```
Returns the Primary Asset Id for a Class, this can return an invalid one if not registered
```

<a id="sym-1306249"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromSoftObjectReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2220 · prototype

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromSoftObjectReference(TSoftObjectPtr<UObject> SoftObjectReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330915)

Комментарий исходника

```
Returns the Primary Asset Id for a Soft Object Reference, this can return an invalid one if not registered
```

<a id="sym-1306250"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromSoftClassReference

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2224 · prototype

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromSoftClassReference(TSoftClassPtr<UObject> SoftClassReference)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330916)

Комментарий исходника

```
Returns the Primary Asset Id for a Soft Class Reference, this can return an invalid one if not registered
```

<a id="sym-1306251"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdList

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2228 · prototype

```
void UKismetSystemLibrary::GetPrimaryAssetIdList(FPrimaryAssetType PrimaryAssetType,TArray<FPrimaryAssetId> & OutPrimaryAssetIdList)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330917)

Комментарий исходника

```
Returns list of PrimaryAssetIds for a PrimaryAssetType
```

<a id="sym-1306252"></a>

## UKismetSystemLibrary::IsValidPrimaryAssetId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2232 · prototype

```
bool UKismetSystemLibrary::IsValidPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330918)

Комментарий исходника

```
Returns true if the Primary Asset Id is valid
```

<a id="sym-1306253"></a>

## UKismetSystemLibrary::Conv_PrimaryAssetIdToString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2236 · prototype

```
FString UKismetSystemLibrary::Conv_PrimaryAssetIdToString(FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330919)

Комментарий исходника

```
Converts a Primary Asset Id to a string. The other direction is not provided because it cannot be validated
```

<a id="sym-1306254"></a>

## UKismetSystemLibrary::EqualEqual_PrimaryAssetId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2240 · prototype

```
bool UKismetSystemLibrary::EqualEqual_PrimaryAssetId(FPrimaryAssetId A,FPrimaryAssetId B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330920)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1306255"></a>

## UKismetSystemLibrary::NotEqual_PrimaryAssetId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2244 · prototype

```
bool UKismetSystemLibrary::NotEqual_PrimaryAssetId(FPrimaryAssetId A,FPrimaryAssetId B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330921)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1306256"></a>

## UKismetSystemLibrary::IsValidPrimaryAssetType

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2248 · prototype

```
bool UKismetSystemLibrary::IsValidPrimaryAssetType(FPrimaryAssetType PrimaryAssetType)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330922)

Комментарий исходника

```
Returns list of Primary Asset Ids for a PrimaryAssetType
```

<a id="sym-1306257"></a>

## UKismetSystemLibrary::Conv_PrimaryAssetTypeToString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2252 · prototype

```
FString UKismetSystemLibrary::Conv_PrimaryAssetTypeToString(FPrimaryAssetType PrimaryAssetType)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330923)

Комментарий исходника

```
Converts a Primary Asset Type to a string. The other direction is not provided because it cannot be validated
```

<a id="sym-1306258"></a>

## UKismetSystemLibrary::EqualEqual_PrimaryAssetType

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2256 · prototype

```
bool UKismetSystemLibrary::EqualEqual_PrimaryAssetType(FPrimaryAssetType A,FPrimaryAssetType B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330924)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1306259"></a>

## UKismetSystemLibrary::NotEqual_PrimaryAssetType

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2260 · prototype

```
bool UKismetSystemLibrary::NotEqual_PrimaryAssetType(FPrimaryAssetType A,FPrimaryAssetType B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330925)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1306260"></a>

## UKismetSystemLibrary::UnloadPrimaryAsset

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2264 · prototype

```
void UKismetSystemLibrary::UnloadPrimaryAsset(FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330926)

Комментарий исходника

```
Unloads a primary asset, which allows it to be garbage collected if nothing else is referencing it
```

<a id="sym-1306261"></a>

## UKismetSystemLibrary::UnloadPrimaryAssetList

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2268 · prototype

```
void UKismetSystemLibrary::UnloadPrimaryAssetList(const TArray<FPrimaryAssetId> & PrimaryAssetIdList)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330927)

Комментарий исходника

```
Unloads a primary asset, which allows it to be garbage collected if nothing else is referencing it
```

<a id="sym-1306262"></a>

## UKismetSystemLibrary::GetCurrentBundleState

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2275 · prototype

```
bool UKismetSystemLibrary::GetCurrentBundleState(FPrimaryAssetId PrimaryAssetId,bool bForceCurrentState,TArray<FName> & OutBundles)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330928)

Комментарий исходника

```
Returns the list of loaded bundles for a given Primary Asset. This will return false if the asset is not loaded at all.
If ForceCurrentState is true it will return the current state even if a load is in process
```

<a id="sym-1306263"></a>

## UKismetSystemLibrary::GetPrimaryAssetsWithBundleState

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2284 · prototype

```
void UKismetSystemLibrary::GetPrimaryAssetsWithBundleState(const TArray<FName> & RequiredBundles,const TArray<FName> & ExcludedBundles,const TArray<FPrimaryAssetType> & ValidTypes,bool bForceCurrentState,TArray<FPrimaryAssetId> & OutPrimaryAssetIdList)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330929)

Комментарий исходника

```
Returns the list of assets that are in a given bundle state. Required Bundles must be specified
If ExcludedBundles is not empty, it will not return any assets in those bundle states
If ValidTypes is not empty, it will only return assets of those types
If ForceCurrentState is true it will use the current state even if a load is in process
```

<a id="sym-1306264"></a>

## UKismetSystemLibrary::MakeARFilter

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2295 · prototype

```
FARFilter UKismetSystemLibrary::MakeARFilter(const TArray<FName> & PackageNames,const TArray<FName> & PackagePaths,const TArray<FSoftObjectPath> & SoftObjectPaths,const TArray<FTopLevelAssetPath> & ClassPaths,const TSet<FTopLevelAssetPath> & RecursiveClassPathsExclusionSet,const TArray<FName> & ClassNames,const TSet<FName> & RecursiveClassesExclusionSet,const bool bRecursivePaths=false,const bool bRecursiveClasses=false,const bool bIncludeOnlyOnDiskAssets=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330930)

<a id="sym-1306265"></a>

## UKismetSystemLibrary::BreakARFilter

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2315 · prototype

```
void UKismetSystemLibrary::BreakARFilter(FARFilter InARFilter,TArray<FName> & PackageNames,TArray<FName> & PackagePaths,TArray<FSoftObjectPath> & SoftObjectPaths,TArray<FTopLevelAssetPath> & ClassPaths,TSet<FTopLevelAssetPath> & RecursiveClassPathsExclusionSet,TArray<FName> & ClassNames,TSet<FName> & RecursiveClassesExclusionSet,bool & bRecursivePaths,bool & bRecursiveClasses,bool & bIncludeOnlyOnDiskAssets)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330931)

Комментарий исходника

```
Breaks an ARFilter struct into its component pieces. You should be using ClassPaths and RecursiveClassPathsExclusionSet from this node, ClassNames and RecursiveClassesExclusionSet are deprecated.

@param ClassNames [DEPRECATED] - Class names are now represented by path names. Please use the ClassPaths output instead.
@param RecursiveClassesExclusionSet [DEPRECATED] - Class names are now represented by path names. Please use the RecursiveClassPathsExclusionSet output instead.
```

<a id="sym-1306266"></a>

## UKismetSystemLibrary::IsValid

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2337 · function

```
bool UKismetSystemLibrary::IsValid(const UObject * Object)
```

AST · строки 2337–2340

```
2339 Возвращает ::IsValid(Object)
```

<a id="sym-1306267"></a>

## UKismetSystemLibrary::IsValidClass

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2342 · function

```
bool UKismetSystemLibrary::IsValidClass(UClass * Class)
```

AST · строки 2342–2345

```
2344 Возвращает ::IsValid(Class)
```

<a id="sym-1306268"></a>

## UKismetSystemLibrary::MakeLiteralInt

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2347 · function

```
int32 UKismetSystemLibrary::MakeLiteralInt(int32 Value)
```

AST · строки 2347–2350

```
2349 Возвращает Value
```

<a id="sym-1306269"></a>

## UKismetSystemLibrary::MakeLiteralInt64

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2352 · function

```
int64 UKismetSystemLibrary::MakeLiteralInt64(int64 Value)
```

AST · строки 2352–2355

```
2354 Возвращает Value
```

<a id="sym-1306270"></a>

## UKismetSystemLibrary::MakeLiteralFloat

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2357 · function

```
float UKismetSystemLibrary::MakeLiteralFloat(float Value)
```

AST · строки 2357–2360

```
2359 Возвращает Value
```

<a id="sym-1306271"></a>

## UKismetSystemLibrary::MakeLiteralDouble

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2362 · function

```
double UKismetSystemLibrary::MakeLiteralDouble(double Value)
```

AST · строки 2362–2365

```
2364 Возвращает Value
```

<a id="sym-1306272"></a>

## UKismetSystemLibrary::MakeLiteralBool

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2367 · function

```
bool UKismetSystemLibrary::MakeLiteralBool(bool Value)
```

AST · строки 2367–2370

```
2369 Возвращает Value
```

<a id="sym-1306273"></a>

## UKismetSystemLibrary::MakeLiteralName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2372 · function

```
FName UKismetSystemLibrary::MakeLiteralName(FName Value)
```

AST · строки 2372–2375

```
2374 Возвращает Value
```

<a id="sym-1306274"></a>

## UKismetSystemLibrary::MakeLiteralByte

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2377 · function

```
uint8 UKismetSystemLibrary::MakeLiteralByte(uint8 Value)
```

AST · строки 2377–2380

```
2379 Возвращает Value
```

<a id="sym-1306275"></a>

## UKismetSystemLibrary::MakeLiteralString

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2382 · function

```
FString UKismetSystemLibrary::MakeLiteralString(FString Value)
```

AST · строки 2382–2385

```
2384 Возвращает Value
```

<a id="sym-1306276"></a>

## UKismetSystemLibrary::MakeLiteralText

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 2387 · function

```
FText UKismetSystemLibrary::MakeLiteralText(FText Value)
```

AST · строки 2387–2390

```
2389 Возвращает Value
```

<a id="sym-1306277"></a>

## UKismetTextLibrary::Conv_VectorToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 137 · prototype

```
FText UKismetTextLibrary::Conv_VectorToText(FVector InVec)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330933)

Комментарий исходника

```
Converts a vector value to localized formatted text, in the form 'X= Y= Z='
```

<a id="sym-1306278"></a>

## UKismetTextLibrary::Conv_Vector2dToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 141 · prototype

```
FText UKismetTextLibrary::Conv_Vector2dToText(FVector2D InVec)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330934)

Комментарий исходника

```
Converts a vector2d value to localized formatted text, in the form 'X= Y='
```

<a id="sym-1306279"></a>

## UKismetTextLibrary::Conv_RotatorToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 145 · prototype

```
FText UKismetTextLibrary::Conv_RotatorToText(FRotator InRot)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330935)

Комментарий исходника

```
Converts a rotator value to localized formatted text, in the form 'P= Y= R='
```

<a id="sym-1306280"></a>

## UKismetTextLibrary::Conv_TransformToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 149 · prototype

```
FText UKismetTextLibrary::Conv_TransformToText(const FTransform & InTrans)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330936)

Комментарий исходника

```
Converts a transform value to localized formatted text, in the form 'Translation: X= Y= Z= Rotation: P= Y= R= Scale: X= Y= Z='
```

<a id="sym-1306281"></a>

## UKismetTextLibrary::Conv_ObjectToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 153 · prototype

```
FText UKismetTextLibrary::Conv_ObjectToText(class UObject * InObj)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330937)

Комментарий исходника

```
Converts a UObject value to culture invariant text by calling the object's GetName method
```

<a id="sym-1306282"></a>

## UKismetTextLibrary::Conv_ColorToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 157 · prototype

```
FText UKismetTextLibrary::Conv_ColorToText(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330938)

Комментарий исходника

```
Converts a linear color value to localized formatted text, in the form '(R=,G=,B=,A=)'
```

<a id="sym-1306283"></a>

## UKismetTextLibrary::Conv_TextToString

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 161 · prototype

```
FString UKismetTextLibrary::Conv_TextToString(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330939)

Комментарий исходника

```
Converts localizable text to the string
```

<a id="sym-1306284"></a>

## UKismetTextLibrary::Conv_StringToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 165 · prototype

```
FText UKismetTextLibrary::Conv_StringToText(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330940)

Комментарий исходника

```
Converts string to culture invariant text. Use 'Make Literal Text' to create localizable text, or 'Format' if concatenating localized text
```

<a id="sym-1306285"></a>

## UKismetTextLibrary::Conv_NameToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 169 · prototype

```
FText UKismetTextLibrary::Conv_NameToText(FName InName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330941)

Комментарий исходника

```
Converts Name to culture invariant text
```

<a id="sym-1306286"></a>

## UKismetTextLibrary::MakeInvariantText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 173 · prototype

```
FText UKismetTextLibrary::MakeInvariantText(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330942)

Комментарий исходника

```
Converts string to culture invariant text. Use 'Make Literal Text' to create localizable text, or 'Format' if concatenating localized text
```

<a id="sym-1306287"></a>

## UKismetTextLibrary::TextIsEmpty

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 177 · prototype

```
bool UKismetTextLibrary::TextIsEmpty(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330943)

Комментарий исходника

```
Returns true if text is empty.
```

<a id="sym-1306288"></a>

## UKismetTextLibrary::TextIsTransient

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 181 · prototype

```
bool UKismetTextLibrary::TextIsTransient(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330944)

Комментарий исходника

```
Returns true if text is transient.
```

<a id="sym-1306289"></a>

## UKismetTextLibrary::TextIsCultureInvariant

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 185 · prototype

```
bool UKismetTextLibrary::TextIsCultureInvariant(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330945)

Комментарий исходника

```
Returns true if text is culture invariant.
```

<a id="sym-1306290"></a>

## UKismetTextLibrary::TextToLower

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 192 · prototype

```
FText UKismetTextLibrary::TextToLower(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330946)

Комментарий исходника

```
Transforms the text to lowercase in a culture correct way.
@note The returned instance is linked to the original and will be rebuilt if the active culture is changed.
```

<a id="sym-1306291"></a>

## UKismetTextLibrary::TextToUpper

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 199 · prototype

```
FText UKismetTextLibrary::TextToUpper(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330947)

Комментарий исходника

```
Transforms the text to uppercase in a culture correct way.
@note The returned instance is linked to the original and will be rebuilt if the active culture is changed.
```

<a id="sym-1306292"></a>

## UKismetTextLibrary::TextTrimPreceding

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 203 · prototype

```
FText UKismetTextLibrary::TextTrimPreceding(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330948)

Комментарий исходника

```
Removes whitespace characters from the front of the text.
```

<a id="sym-1306293"></a>

## UKismetTextLibrary::TextTrimTrailing

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 207 · prototype

```
FText UKismetTextLibrary::TextTrimTrailing(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330949)

Комментарий исходника

```
Removes trailing whitespace characters.
```

<a id="sym-1306294"></a>

## UKismetTextLibrary::TextTrimPrecedingAndTrailing

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 211 · prototype

```
FText UKismetTextLibrary::TextTrimPrecedingAndTrailing(const FText & InText)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330950)

Комментарий исходника

```
Removes whitespace characters from the front and end of the text.
```

<a id="sym-1306295"></a>

## UKismetTextLibrary::GetEmptyText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 215 · prototype

```
FText UKismetTextLibrary::GetEmptyText()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330951)

Комментарий исходника

```
Returns an empty piece of text.
```

<a id="sym-1306296"></a>

## UKismetTextLibrary::FindTextInLocalizationTable

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 229 · prototype

```
bool UKismetTextLibrary::FindTextInLocalizationTable(const FString & Namespace,const FString & Key,FText & OutText,const FString & SourceString=TEXT (""))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330952)

Комментарий исходника

```
=== !! This is an ADVANCED function. USE WITH CAUTION !! ===

Attempt to dynamically reference an EXISTING Text via its active display string in the live table.
Note: This can ONLY find text that is currently localized (gathered, translated, and has an active display string in TextLocalizationManager). If you need to find a localizable but untranslated text, see 'Make Literal Text'.
Note: Direct dynamic references to Text are EXTREMELY FRAGILE, and you may want to use a string table instead!

@param Namespace The namespace of the text to find (if any).
@param Key The key of the text to find.
@param SourceString If set (not empty) then the found text must also have been created from this source string.
```

<a id="sym-1306297"></a>

## UKismetTextLibrary::EqualEqual_TextText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 233 · prototype

```
bool UKismetTextLibrary::EqualEqual_TextText(const FText & A,const FText & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330954)

Комментарий исходника

```
Returns true if A and B are linguistically equal (A == B).
```

<a id="sym-1306298"></a>

## UKismetTextLibrary::EqualEqual_IgnoreCase_TextText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 237 · prototype

```
bool UKismetTextLibrary::EqualEqual_IgnoreCase_TextText(const FText & A,const FText & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330953)

Комментарий исходника

```
Returns true if A and B are linguistically equal (A == B), ignoring case.
```

<a id="sym-1306299"></a>

## UKismetTextLibrary::NotEqual_TextText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 241 · prototype

```
bool UKismetTextLibrary::NotEqual_TextText(const FText & A,const FText & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330956)

Комментарий исходника

```
Returns true if A and B are linguistically not equal (A != B).
```

<a id="sym-1306300"></a>

## UKismetTextLibrary::NotEqual_IgnoreCase_TextText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 245 · prototype

```
bool UKismetTextLibrary::NotEqual_IgnoreCase_TextText(const FText & A,const FText & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330955)

Комментарий исходника

```
Returns true if A and B are linguistically not equal (A != B), ignoring case.
```

<a id="sym-1306301"></a>

## UKismetTextLibrary::Conv_BoolToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 249 · prototype

```
FText UKismetTextLibrary::Conv_BoolToText(bool InBool)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330957)

Комментарий исходника

```
Converts a boolean value to formatted text, either 'true' or 'false'
```

<a id="sym-1306302"></a>

## UKismetTextLibrary::Conv_ByteToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 253 · prototype

```
FText UKismetTextLibrary::Conv_ByteToText(uint8 Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330958)

Комментарий исходника

```
Converts a byte value to formatted text
```

<a id="sym-1306303"></a>

## UKismetTextLibrary::Conv_IntToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 258 · prototype

```
FText UKismetTextLibrary::Conv_IntToText(int32 Value,bool bAlwaysSign=false,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330959)

Комментарий исходника

```
Converts a passed in integer to text based on formatting options
```

<a id="sym-1306304"></a>

## UKismetTextLibrary::Conv_Int64ToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 262 · prototype

```
FText UKismetTextLibrary::Conv_Int64ToText(int64 Value,bool bAlwaysSign=false,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330960)

Комментарий исходника

```
Converts a passed in integer to text based on formatting options
```

<a id="sym-1306305"></a>

## UKismetTextLibrary::Conv_DoubleToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 266 · prototype

```
FText UKismetTextLibrary::Conv_DoubleToText(double Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign=false,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324,int32 MinimumFractionalDigits=0,int32 MaximumFractionalDigits=3)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330961)

Комментарий исходника

```
Converts a passed in double to text based on formatting options
```

<a id="sym-1306306"></a>

## UKismetTextLibrary::AsCurrencyBase

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 275 · prototype

```
FText UKismetTextLibrary::AsCurrencyBase(int32 BaseValue,const FString & CurrencyCode)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330962)

Комментарий исходника

```
Generate an FText that represents the passed number as currency in the current culture.
BaseVal is specified in the smallest fractional value of the currency and will be converted for formatting according to the selected culture.
Keep in mind the CurrencyCode is completely independent of the culture it's displayed in (and they do not imply one another).
For example: FText::AsCurrencyBase(650, TEXT("EUR")); would return an FText of "<EUR>6.50" in most English cultures (en_US/en_UK) and "6,50<EUR>" in Spanish (es_ES) (where <EUR> is U+20AC)
```

<a id="sym-1306307"></a>

## UKismetTextLibrary::AsCurrency_Integer

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 280 · prototype

```
FText UKismetTextLibrary::AsCurrency_Integer(int32 Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign=false,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324,int32 MinimumFractionalDigits=0,int32 MaximumFractionalDigits=3,const FString & CurrencyCode=TEXT (""))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330963)

Комментарий исходника

```
Converts a passed in integer to a text formatted as a currency
```

<a id="sym-1306308"></a>

## UKismetTextLibrary::AsCurrency_Float

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 285 · prototype

```
FText UKismetTextLibrary::AsCurrency_Float(float Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign=false,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324,int32 MinimumFractionalDigits=0,int32 MaximumFractionalDigits=3,const FString & CurrencyCode=TEXT (""))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330964)

Комментарий исходника

```
Converts a passed in float to a text formatted as a currency
```

<a id="sym-1306309"></a>

## UKismetTextLibrary::AsPercent_Float

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 290 · prototype

```
FText UKismetTextLibrary::AsPercent_Float(float Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign=false,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324,int32 MinimumFractionalDigits=0,int32 MaximumFractionalDigits=3)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330965)

Комментарий исходника

```
Converts a passed in float to a text, formatted as a percent
```

<a id="sym-1306310"></a>

## UKismetTextLibrary::AsDate_DateTime

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 294 · prototype

```
FText UKismetTextLibrary::AsDate_DateTime(const FDateTime & InDateTime,TEnumAsByte<EDateTimeStyle::Type> InDateStyle=EDateTimeStyle::Default)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330966)

Комментарий исходника

```
Converts a passed in date & time to a text, formatted as a date using an invariant timezone. This will use the given date & time as-is, so it's assumed to already be in the correct timezone.
```

<a id="sym-1306311"></a>

## UKismetTextLibrary::AsTimeZoneDate_DateTime

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 298 · prototype

```
FText UKismetTextLibrary::AsTimeZoneDate_DateTime(const FDateTime & InDateTime,const FString & InTimeZone=TEXT (""),TEnumAsByte<EDateTimeStyle::Type> InDateStyle=EDateTimeStyle::Default)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330967)

Комментарий исходника

```
Converts a passed in date & time to a text, formatted as a date using the given timezone (default is the local timezone). This will convert the given date & time from UTC to the given timezone (taking into account DST).
```

<a id="sym-1306312"></a>

## UKismetTextLibrary::AsDateTime_DateTime

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 302 · prototype

```
FText UKismetTextLibrary::AsDateTime_DateTime(const FDateTime & In,TEnumAsByte<EDateTimeStyle::Type> InDateStyle=EDateTimeStyle::Default,TEnumAsByte<EDateTimeStyle::Type> InTimeStyle=EDateTimeStyle::Default)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330968)

Комментарий исходника

```
Converts a passed in date & time to a text, formatted as a date & time using an invariant timezone. This will use the given date & time as-is, so it's assumed to already be in the correct timezone.
```

<a id="sym-1306313"></a>

## UKismetTextLibrary::AsTimeZoneDateTime_DateTime

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 306 · prototype

```
FText UKismetTextLibrary::AsTimeZoneDateTime_DateTime(const FDateTime & InDateTime,const FString & InTimeZone=TEXT (""),TEnumAsByte<EDateTimeStyle::Type> InDateStyle=EDateTimeStyle::Default,TEnumAsByte<EDateTimeStyle::Type> InTimeStyle=EDateTimeStyle::Default)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330969)

Комментарий исходника

```
Converts a passed in date & time to a text, formatted as a date & time using the given timezone (default is the local timezone). This will convert the given date & time from UTC to the given timezone (taking into account DST).
```

<a id="sym-1306314"></a>

## UKismetTextLibrary::AsTime_DateTime

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 310 · prototype

```
FText UKismetTextLibrary::AsTime_DateTime(const FDateTime & In,TEnumAsByte<EDateTimeStyle::Type> InTimeStyle=EDateTimeStyle::Default)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330970)

Комментарий исходника

```
Converts a passed in date & time to a text, formatted as a time using an invariant timezone. This will use the given date & time as-is, so it's assumed to already be in the correct timezone.
```

<a id="sym-1306315"></a>

## UKismetTextLibrary::AsTimeZoneTime_DateTime

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 314 · prototype

```
FText UKismetTextLibrary::AsTimeZoneTime_DateTime(const FDateTime & InDateTime,const FString & InTimeZone=TEXT (""),TEnumAsByte<EDateTimeStyle::Type> InTimeStyle=EDateTimeStyle::Default)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330971)

Комментарий исходника

```
Converts a passed in date & time to a text, formatted as a time using the given timezone (default is the local timezone). This will convert the given date & time from UTC to the given timezone (taking into account DST).
```

<a id="sym-1306316"></a>

## UKismetTextLibrary::AsTimespan_Timespan

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 318 · prototype

```
FText UKismetTextLibrary::AsTimespan_Timespan(const FTimespan & InTimespan)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330972)

Комментарий исходника

```
Converts a passed in time span to a text, formatted as a time span
```

<a id="sym-1306317"></a>

## UKismetTextLibrary::AsMemory

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 322 · prototype

```
FText UKismetTextLibrary::AsMemory(int64 NumBytes,TEnumAsByte<EMemoryUnitStandard> UnitStandard=EMemoryUnitStandard::IEC,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324,int32 MinimumFractionalDigits=0,int32 MaximumFractionalDigits=3)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330973)

Комментарий исходника

```
Generate an FText that represents the passed number as a memory size in the current culture
```

<a id="sym-1306318"></a>

## UKismetTextLibrary::AsMemoryUnit

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 326 · prototype

```
FText UKismetTextLibrary::AsMemoryUnit(int64 NumBytes,EMemoryUnit Unit=EMemoryUnit::Auto_IEC,bool bUseGrouping=true,int32 MinimumIntegralDigits=1,int32 MaximumIntegralDigits=324,int32 MinimumFractionalDigits=0,int32 MaximumFractionalDigits=3)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330974)

Комментарий исходника

```
Generate an FText that represents the passed number as a memory size in a specific unit. Use Auto_IEC or Auto_SI to select automatically by magnitude.
```

<a id="sym-1306319"></a>

## UKismetTextLibrary::Format

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 330 · prototype

```
FText UKismetTextLibrary::Format(FText InPattern,TArray<FFormatArgumentData> InArgs)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330975)

Комментарий исходника

```
Used for formatting text using the FText::Format function and utilized by the UK2Node_FormatText
```

<a id="sym-1306320"></a>

## UKismetTextLibrary::TextIsFromStringTable

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 334 · prototype

```
bool UKismetTextLibrary::TextIsFromStringTable(const FText & Text)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330976)

Комментарий исходника

```
Returns true if the given text is referencing a string table.
```

<a id="sym-1306321"></a>

## UKismetTextLibrary::TextFromStringTable

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 342 · prototype

```
FText UKismetTextLibrary::TextFromStringTable(const FName TableId,const FString & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330977)

Комментарий исходника

```
Attempts to create a text instance from a string table ID and key.
@note This exists to allow programmatic look-up of a string table entry from dynamic content - you should favor setting your string table reference on a text property or pin wherever possible as it is significantly more robust (see "Make Literal Text").
@return The found text, or a dummy text if the entry could not be found.
```

<a id="sym-1306322"></a>

## UKismetTextLibrary::StringTableIdAndKeyFromText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 349 · prototype

```
bool UKismetTextLibrary::StringTableIdAndKeyFromText(FText Text,FName & OutTableId,FString & OutKey)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330978)

Комментарий исходника

```
Attempts to get the String Table ID and key used by the given text.
@return True if the String Table ID and key were found, false otherwise.
```

<a id="sym-1306323"></a>

## UKismetTextLibrary::GetTextId

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 356 · prototype

```
bool UKismetTextLibrary::GetTextId(FText Text,FString & OutNamespace,FString & OutKey)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330979)

Комментарий исходника

```
Attempts to get the ID (namespace and key) used by the given text.
@return True if the namespace (which may be empty) and key were found, false otherwise.
```

<a id="sym-1306324"></a>

## UKismetTextLibrary::GetTextSourceString

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 363 · prototype

```
FString UKismetTextLibrary::GetTextSourceString(FText Text)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330980)

Комментарий исходника

```
Get the (non-localized) source string of the given text.
@note For a generated text (eg, the result of a Format), this will deep build the source string as if the generation had run for the native language.
```

<a id="sym-1306325"></a>

## UKismetTextLibrary::IsPolyglotDataValid

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 370 · prototype

```
void UKismetTextLibrary::IsPolyglotDataValid(const FPolyglotTextData & PolyglotData,bool & IsValid,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330981)

Комментарий исходника

```
Check whether the given polyglot data is valid.
@return True if the polyglot data is valid, false otherwise. ErrorMessage will be filled in if the the data is invalid.
```

<a id="sym-1306326"></a>

## UKismetTextLibrary::PolyglotDataToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 377 · prototype

```
FText UKismetTextLibrary::PolyglotDataToText(const FPolyglotTextData & PolyglotData)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330982)

Комментарий исходника

```
Get the text instance created from this polyglot data.
@return The text instance, or an empty text if the data is invalid.
```

<a id="sym-1306327"></a>

## UKismetTextLibrary::EditTextSourceString

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 393 · prototype

```
bool UKismetTextLibrary::EditTextSourceString(UObject * TextOwner,FText & Text,const FString & SourceString,const bool bEmitChangeNotify=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330983)

Комментарий исходника

```
Edit the source string of the given text property, akin to what happens when editing a text property in a details panel.
This will attempt to preserve the existing ID of the text property being edited, or failing that will attempt to build a deterministic ID based on the object and property info.

@note This is an ADVANCED function that is ONLY safe to be used in environments where the modified text property will be gathered for localization (eg, in the editor, or a game mode that collects text properties to be localized).

@param TextOwner			The object that owns the given Text to be edited.
@param Text				The text property to edit. This must be a property that exists on TextOwner.
@param SourceString		The source string that the edited text property should use.
@param bEmitChangeNotify	True to emit a pre/post edit change notify (in the editor). You should set this to false if editing text within a construction script.

@return True if edit was possible, or false if not.
```

<a id="sym-1306328"></a>

## UKismetTextLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 394 · prototype

```
UKismetTextLibrary::DECLARE_FUNCTION(execEditTextSourceString)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1306329"></a>

## UKismetTextLibrary::EditTextPropertySourceString

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 410 · prototype

```
bool UKismetTextLibrary::EditTextPropertySourceString(UObject * TextOwner,const FName PropertyName,const FString & SourceString,const bool bEmitChangeNotify=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330985)

Комментарий исходника

```
Edit the source string of the given text property, akin to what happens when editing a text property in a details panel.
This will attempt to preserve the existing ID of the text property being edited, or failing that will attempt to build a deterministic ID based on the object and property info.

@note This is an ADVANCED function that is ONLY safe to be used in environments where the modified text property will be gathered for localization (eg, in the editor, or a game mode that collects text properties to be localized).

@param TextOwner			The object that owns the given Text to be edited.
@param PropertyName		The name of the text property to edit. This must be a property that exists on TextOwner.
@param SourceString		The source string that the edited text property should use.
@param bEmitChangeNotify	True to emit a pre/post edit change notify (in the editor). You should set this to false if editing text within a construction script.

@return True if edit was possible, or false if not.
```

<a id="sym-1306330"></a>

## UKismetTextLibrary::Generic_EditTextPropertySourceString

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 411 · prototype

```
bool UKismetTextLibrary::Generic_EditTextPropertySourceString(UObject * TextOwner,const FTextProperty * TextProperty,const FString & SourceString,const bool bEmitChangeNotify)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330986)

<a id="sym-1306331"></a>

## UKismetTextLibrary::Conv_NumericPropertyToText

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 415 · prototype

```
FText UKismetTextLibrary::Conv_NumericPropertyToText(const int32 & Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330990)

Комментарий исходника

```
Converts a generic value to localized formatted text using the user culture.
```

<a id="sym-1306332"></a>

## UKismetTextLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetTextLibrary.h, строка 416 · prototype

```
UKismetTextLibrary::DECLARE_FUNCTION(execConv_NumericPropertyToText)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1306333"></a>

## FLayerActorStats::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 13 · prototype

```
FLayerActorStats::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306334"></a>

## FLayerActorStats::FLayerActorStats

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 23 · function

```
FLayerActorStats::FLayerActorStats()
```

AST · строки 23–27

```
24 Инициализирует — : Type(NULL) , Total(0)
26 Пустое тело функции.
```

<a id="sym-1306335"></a>

## ULayer::SetLayerName

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 36 · prototype

```
void ULayer::SetLayerName(FName InName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331107)

<a id="sym-1306336"></a>

## ULayer::GetLayerName

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 37 · prototype

```
FName ULayer::GetLayerName() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331108)

<a id="sym-1306337"></a>

## ULayer::SetVisible

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 39 · prototype

```
void ULayer::SetVisible(bool bIsVisible)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331109)

<a id="sym-1306338"></a>

## ULayer::IsVisible

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 40 · prototype

```
bool ULayer::IsVisible() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331110)

<a id="sym-1306339"></a>

## ULayer::GetActorStats

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 42 · prototype

```
const TArray<FLayerActorStats> & ULayer::GetActorStats() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331114)

<a id="sym-1306340"></a>

## ULayer::ClearActorStats

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 43 · prototype

```
void ULayer::ClearActorStats()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331111)

<a id="sym-1306341"></a>

## ULayer::AddToStats

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 44 · prototype

```
void ULayer::AddToStats(AActor * Actor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331112)

<a id="sym-1306342"></a>

## ULayer::RemoveFromStats

Source/Runtime/Engine/Classes/Layers/Layer.h, строка 45 · prototype

```
bool ULayer::RemoveFromStats(AActor * Actor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331113)

<a id="sym-1306343"></a>

## ALightmassImportanceVolume::PostEditChangeProperty

Source/Runtime/Engine/Classes/Lightmass/LightmassImportanceVolume.h, строка 20 · prototype

```
void ALightmassImportanceVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332434)

<a id="sym-1306344"></a>

## ALightmassImportanceVolume::PostEditMove

Source/Runtime/Engine/Classes/Lightmass/LightmassImportanceVolume.h, строка 21 · prototype

```
void ALightmassImportanceVolume::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332435)

<a id="sym-1306345"></a>

## ALightmassPortal::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/Lightmass/LightmassPortal.h, строка 28 · function

```
bool ALightmassPortal::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1306346"></a>

## ALightmassPortal::GetPortalComponent

Source/Runtime/Engine/Classes/Lightmass/LightmassPortal.h, строка 30 · function

```
class:ULightmassPortalComponent * ALightmassPortal::GetPortalComponent() const
```

AST · строки 30–30

```
30 Возвращает PortalComponent
```

<a id="sym-1306347"></a>

## ALightmassPortal::GetSpriteComponent

Source/Runtime/Engine/Classes/Lightmass/LightmassPortal.h, строка 33 · function

```
UBillboardComponent * ALightmassPortal::GetSpriteComponent() const
```

AST · строки 33–33

```
33 Возвращает SpriteComponent
```

<a id="sym-1306348"></a>

## ALightmassPortal::PostEditMove

Source/Runtime/Engine/Classes/Lightmass/LightmassPortal.h, строка 37 · prototype

```
void ALightmassPortal::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321499)

<a id="sym-1306349"></a>

## FMeshVertexPainter::PaintVerticesSingleColor

Source/Runtime/Engine/Classes/MeshVertexPainter/MeshVertexPainter.h, строка 30 · prototype

```
void FMeshVertexPainter::PaintVerticesSingleColor(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & FillColor,bool bConvertToSRGB=true)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339191)

Комментарий исходника

```
Paints a single vertex color to the given mesh component.

@param	StaticMeshComponent		The static mesh component to be painted
@param	FillColor				The color to be applied.
@param	bConvertToSRGB			Whether the vertex color should be converted to sRGB.
```

<a id="sym-1306350"></a>

## FMeshVertexPainter::PaintVerticesLerpAlongAxis

Source/Runtime/Engine/Classes/MeshVertexPainter/MeshVertexPainter.h, строка 41 · prototype

```
void FMeshVertexPainter::PaintVerticesLerpAlongAxis(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & StartColor,const FLinearColor & EndColor,EVertexPaintAxis Axis,bool bConvertToSRGB=true)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339192)

Комментарий исходника

```
Paints vertex colors on a mesh component lerping from the start to the end color along the specified axis.

@param	StaticMeshComponent		The static mesh component to be painted
@param	StartColor				The color to paint at the minimum bound
@param	EndColor				The color to paint at the maximum bound
@param	Axis					The mesh local space axis along which to lerp
@param	bConvertToSRGB			Whether the vertex color should be converted to sRGB.
```

<a id="sym-1306351"></a>

## FMeshVertexPainter::RemovePaintedVertices

Source/Runtime/Engine/Classes/MeshVertexPainter/MeshVertexPainter.h, строка 48 · prototype

```
void FMeshVertexPainter::RemovePaintedVertices(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339193)

Комментарий исходника

```
Removes painted vertex colors from the given mesh component.

@param	StaticMeshComponent		The static mesh component to have its vertex colors removed
```

<a id="sym-1306352"></a>

## UMeshVertexPainterKismetLibrary::PaintVerticesSingleColor

Source/Runtime/Engine/Classes/MeshVertexPainter/MeshVertexPainterKismetLibrary.h, строка 21 · prototype

```
void UMeshVertexPainterKismetLibrary::PaintVerticesSingleColor(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & FillColor,bool bConvertToSRGB=true)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339194)

Комментарий исходника

```
Paints vertex colors on a mesh component in a specified color.
```

<a id="sym-1306353"></a>

## UMeshVertexPainterKismetLibrary::PaintVerticesLerpAlongAxis

Source/Runtime/Engine/Classes/MeshVertexPainter/MeshVertexPainterKismetLibrary.h, строка 25 · prototype

```
void UMeshVertexPainterKismetLibrary::PaintVerticesLerpAlongAxis(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & StartColor,const FLinearColor & EndColor,EVertexPaintAxis Axis,bool bConvertToSRGB=true)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339195)

Комментарий исходника

```
Paints vertex colors on a mesh component lerping from the start to the end color along the specified axis.
```

<a id="sym-1306354"></a>

## UMeshVertexPainterKismetLibrary::RemovePaintedVertices

Source/Runtime/Engine/Classes/MeshVertexPainter/MeshVertexPainterKismetLibrary.h, строка 29 · prototype

```
void UMeshVertexPainterKismetLibrary::RemovePaintedVertices(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339196)

Комментарий исходника

```
Removes vertex colors on a mesh component
```

<a id="sym-1306355"></a>

## UEngineHandlerComponentFactory::CreateComponentInstance

Source/Runtime/Engine/Classes/PacketHandlers/EngineHandlerComponentFactory.h, строка 22 · prototype

```
TSharedPtr<HandlerComponent> UEngineHandlerComponentFactory::CreateComponentInstance(FString & Options)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341346)

<a id="sym-1306356"></a>

## UParticleModuleAcceleration::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 40 · prototype

```
void UParticleModuleAcceleration::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342459)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306357"></a>

## UParticleModuleAcceleration::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 44 · prototype

```
void UParticleModuleAcceleration::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342462)

<a id="sym-1306358"></a>

## UParticleModuleAcceleration::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 46 · prototype

```
void UParticleModuleAcceleration::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342460)

<a id="sym-1306359"></a>

## UParticleModuleAcceleration::CompileModule

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 50 · prototype

```
void UParticleModuleAcceleration::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342461)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306360"></a>

## UParticleModuleAcceleration::Spawn

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 51 · prototype

```
void UParticleModuleAcceleration::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342467)

<a id="sym-1306361"></a>

## UParticleModuleAcceleration::Update

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 52 · prototype

```
void UParticleModuleAcceleration::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342468)

<a id="sym-1306362"></a>

## UParticleModuleAcceleration::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 53 · prototype

```
uint32 UParticleModuleAcceleration::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342469)

<a id="sym-1306363"></a>

## UParticleModuleAcceleration::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAcceleration.h, строка 56 · prototype

```
bool UParticleModuleAcceleration::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342470)

<a id="sym-1306364"></a>

## UParticleModuleAccelerationBase::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationBase.h, строка 25 · prototype

```
void UParticleModuleAccelerationBase::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342431)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306365"></a>

## UParticleModuleAccelerationConstant::CompileModule

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationConstant.h, строка 27 · prototype

```
void UParticleModuleAccelerationConstant::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342433)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306366"></a>

## UParticleModuleAccelerationConstant::Spawn

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationConstant.h, строка 28 · prototype

```
void UParticleModuleAccelerationConstant::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342434)

<a id="sym-1306367"></a>

## UParticleModuleAccelerationConstant::Update

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationConstant.h, строка 29 · prototype

```
void UParticleModuleAccelerationConstant::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342435)

<a id="sym-1306368"></a>

## UParticleModuleAccelerationDrag::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDrag.h, строка 32 · prototype

```
void UParticleModuleAccelerationDrag::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342437)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306369"></a>

## UParticleModuleAccelerationDrag::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDrag.h, строка 36 · prototype

```
void UParticleModuleAccelerationDrag::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342441)

<a id="sym-1306370"></a>

## UParticleModuleAccelerationDrag::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDrag.h, строка 38 · prototype

```
void UParticleModuleAccelerationDrag::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342438)

<a id="sym-1306371"></a>

## UParticleModuleAccelerationDrag::CompileModule

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDrag.h, строка 42 · prototype

```
void UParticleModuleAccelerationDrag::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342440)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306372"></a>

## UParticleModuleAccelerationDrag::Update

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDrag.h, строка 43 · prototype

```
void UParticleModuleAccelerationDrag::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342443)

<a id="sym-1306373"></a>

## UParticleModuleAccelerationDrag::PostLoad

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDrag.h, строка 46 · prototype

```
void UParticleModuleAccelerationDrag::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342439)

<a id="sym-1306374"></a>

## UParticleModuleAccelerationDrag::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDrag.h, строка 49 · prototype

```
bool UParticleModuleAccelerationDrag::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342442)

<a id="sym-1306375"></a>

## UParticleModuleAccelerationDragScaleOverLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDragScaleOverLife.h, строка 32 · prototype

```
void UParticleModuleAccelerationDragScaleOverLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342445)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306376"></a>

## UParticleModuleAccelerationDragScaleOverLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDragScaleOverLife.h, строка 36 · prototype

```
void UParticleModuleAccelerationDragScaleOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342449)

<a id="sym-1306377"></a>

## UParticleModuleAccelerationDragScaleOverLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDragScaleOverLife.h, строка 38 · prototype

```
void UParticleModuleAccelerationDragScaleOverLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342446)

<a id="sym-1306378"></a>

## UParticleModuleAccelerationDragScaleOverLife::PostLoad

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDragScaleOverLife.h, строка 39 · prototype

```
void UParticleModuleAccelerationDragScaleOverLife::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342447)

<a id="sym-1306379"></a>

## UParticleModuleAccelerationDragScaleOverLife::CompileModule

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDragScaleOverLife.h, строка 43 · prototype

```
void UParticleModuleAccelerationDragScaleOverLife::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342448)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306380"></a>

## UParticleModuleAccelerationDragScaleOverLife::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationDragScaleOverLife.h, строка 47 · prototype

```
bool UParticleModuleAccelerationDragScaleOverLife::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342450)

<a id="sym-1306381"></a>

## UParticleModuleAccelerationOverLifetime::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationOverLifetime.h, строка 31 · prototype

```
void UParticleModuleAccelerationOverLifetime::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342472)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306382"></a>

## UParticleModuleAccelerationOverLifetime::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationOverLifetime.h, строка 35 · prototype

```
void UParticleModuleAccelerationOverLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342474)

<a id="sym-1306383"></a>

## UParticleModuleAccelerationOverLifetime::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationOverLifetime.h, строка 37 · prototype

```
void UParticleModuleAccelerationOverLifetime::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342473)

<a id="sym-1306384"></a>

## UParticleModuleAccelerationOverLifetime::Update

Source/Runtime/Engine/Classes/Particles/Acceleration/ParticleModuleAccelerationOverLifetime.h, строка 41 · prototype

```
void UParticleModuleAccelerationOverLifetime::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342475)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306385"></a>

## UParticleModuleAttractorLine::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorLine.h, строка 36 · prototype

```
void UParticleModuleAttractorLine::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342539)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306386"></a>

## UParticleModuleAttractorLine::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorLine.h, строка 40 · prototype

```
void UParticleModuleAttractorLine::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342541)

<a id="sym-1306387"></a>

## UParticleModuleAttractorLine::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorLine.h, строка 42 · prototype

```
void UParticleModuleAttractorLine::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342540)

<a id="sym-1306388"></a>

## UParticleModuleAttractorLine::Update

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorLine.h, строка 46 · prototype

```
void UParticleModuleAttractorLine::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342542)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306389"></a>

## UParticleModuleAttractorLine::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorLine.h, строка 47 · prototype

```
void UParticleModuleAttractorLine::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342543)

<a id="sym-1306390"></a>

## UParticleModuleAttractorParticle::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorParticle.h, строка 83 · prototype

```
void UParticleModuleAttractorParticle::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342546)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306391"></a>

## UParticleModuleAttractorParticle::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorParticle.h, строка 87 · prototype

```
void UParticleModuleAttractorParticle::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342548)

<a id="sym-1306392"></a>

## UParticleModuleAttractorParticle::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorParticle.h, строка 89 · prototype

```
void UParticleModuleAttractorParticle::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342547)

<a id="sym-1306393"></a>

## UParticleModuleAttractorParticle::Spawn

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorParticle.h, строка 93 · prototype

```
void UParticleModuleAttractorParticle::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342549)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306394"></a>

## UParticleModuleAttractorParticle::Update

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorParticle.h, строка 94 · prototype

```
void UParticleModuleAttractorParticle::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342550)

<a id="sym-1306395"></a>

## UParticleModuleAttractorParticle::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorParticle.h, строка 95 · prototype

```
uint32 UParticleModuleAttractorParticle::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342551)

<a id="sym-1306396"></a>

## UParticleModuleAttractorPoint::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPoint.h, строка 73 · prototype

```
void UParticleModuleAttractorPoint::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342553)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306397"></a>

## UParticleModuleAttractorPoint::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPoint.h, строка 77 · prototype

```
void UParticleModuleAttractorPoint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342555)

<a id="sym-1306398"></a>

## UParticleModuleAttractorPoint::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPoint.h, строка 79 · prototype

```
void UParticleModuleAttractorPoint::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342554)

<a id="sym-1306399"></a>

## UParticleModuleAttractorPoint::Update

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPoint.h, строка 83 · prototype

```
void UParticleModuleAttractorPoint::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342556)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306400"></a>

## UParticleModuleAttractorPoint::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPoint.h, строка 84 · prototype

```
void UParticleModuleAttractorPoint::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342557)

<a id="sym-1306401"></a>

## UParticleModuleAttractorPointGravity::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPointGravity.h, строка 40 · prototype

```
void UParticleModuleAttractorPointGravity::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342452)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306402"></a>

## UParticleModuleAttractorPointGravity::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPointGravity.h, строка 44 · prototype

```
void UParticleModuleAttractorPointGravity::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342456)

<a id="sym-1306403"></a>

## UParticleModuleAttractorPointGravity::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPointGravity.h, строка 46 · prototype

```
void UParticleModuleAttractorPointGravity::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342453)

<a id="sym-1306404"></a>

## UParticleModuleAttractorPointGravity::PostLoad

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPointGravity.h, строка 47 · prototype

```
void UParticleModuleAttractorPointGravity::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342454)

<a id="sym-1306405"></a>

## UParticleModuleAttractorPointGravity::CompileModule

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPointGravity.h, строка 51 · prototype

```
void UParticleModuleAttractorPointGravity::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342455)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306406"></a>

## UParticleModuleAttractorPointGravity::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Attractor/ParticleModuleAttractorPointGravity.h, строка 52 · prototype

```
void UParticleModuleAttractorPointGravity::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342457)

<a id="sym-1306407"></a>

## UParticleModuleBeamBase::GetModuleType

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamBase.h, строка 65 · function

```
EModuleType UParticleModuleBeamBase::GetModuleType() const
```

AST · строки 65–65

```
65 Возвращает EPMT_Beam
```

<a id="sym-1306408"></a>

## UParticleModuleBeamBase::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamBase.h, строка 67 · function

```
bool UParticleModuleBeamBase::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-1306409"></a>

## FBeamModifierOptions::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 40 · prototype

```
FBeamModifierOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306410"></a>

## FBeamModifierOptions::FBeamModifierOptions

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 55 · function

```
FBeamModifierOptions::FBeamModifierOptions()
```

AST · строки 55–60

```
56 Инициализирует — : bModify(false) , bScale(false) , bLock(false)
59 Пустое тело функции.
```

<a id="sym-1306411"></a>

## UParticleModuleBeamModifier::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 102 · prototype

```
void UParticleModuleBeamModifier::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341675)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306412"></a>

## UParticleModuleBeamModifier::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 106 · prototype

```
void UParticleModuleBeamModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341680)

<a id="sym-1306413"></a>

## UParticleModuleBeamModifier::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 108 · prototype

```
void UParticleModuleBeamModifier::PostInitProperties()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341676)

<a id="sym-1306414"></a>

## UParticleModuleBeamModifier::Spawn

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 112 · prototype

```
void UParticleModuleBeamModifier::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341677)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306415"></a>

## UParticleModuleBeamModifier::Update

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 113 · prototype

```
void UParticleModuleBeamModifier::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341678)

<a id="sym-1306416"></a>

## UParticleModuleBeamModifier::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 114 · prototype

```
uint32 UParticleModuleBeamModifier::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341679)

<a id="sym-1306417"></a>

## UParticleModuleBeamModifier::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 115 · prototype

```
void UParticleModuleBeamModifier::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341681)

<a id="sym-1306418"></a>

## UParticleModuleBeamModifier::GetCurveObjects

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 116 · prototype

```
void UParticleModuleBeamModifier::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341683)

<a id="sym-1306419"></a>

## UParticleModuleBeamModifier::AddModuleCurvesToEditor

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 117 · prototype

```
bool UParticleModuleBeamModifier::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341684)

<a id="sym-1306420"></a>

## UParticleModuleBeamModifier::GetParticleSysParamsUtilized

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 118 · prototype

```
void UParticleModuleBeamModifier::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341682)

<a id="sym-1306421"></a>

## UParticleModuleBeamModifier::GetDataPointers

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 123 · prototype

```
void UParticleModuleBeamModifier::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeam2TypeDataPayload * & BeamDataPayload,FBeamParticleModifierPayloadData * & SourceModifierPayload,FBeamParticleModifierPayloadData * & TargetModifierPayload)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341685)

Комментарий исходника

```
@ todo document
```

<a id="sym-1306422"></a>

## UParticleModuleBeamModifier::GetDataPointerOffsets

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamModifier.h, строка 129 · prototype

```
void UParticleModuleBeamModifier::GetDataPointerOffsets(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,int32 & BeamDataOffset,int32 & SourceModifierOffset,int32 & TargetModifierOffset)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341686)

Комментарий исходника

```
@ todo document
```

<a id="sym-1306423"></a>

## UParticleModuleBeamNoise::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamNoise.h, строка 128 · prototype

```
void UParticleModuleBeamNoise::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341688)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306424"></a>

## UParticleModuleBeamNoise::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamNoise.h, строка 132 · prototype

```
void UParticleModuleBeamNoise::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341693)

<a id="sym-1306425"></a>

## UParticleModuleBeamNoise::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamNoise.h, строка 134 · prototype

```
void UParticleModuleBeamNoise::PostInitProperties()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341689)

<a id="sym-1306426"></a>

## UParticleModuleBeamNoise::Spawn

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamNoise.h, строка 138 · prototype

```
void UParticleModuleBeamNoise::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341690)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306427"></a>

## UParticleModuleBeamNoise::Update

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamNoise.h, строка 139 · prototype

```
void UParticleModuleBeamNoise::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341691)

<a id="sym-1306428"></a>

## UParticleModuleBeamNoise::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamNoise.h, строка 140 · prototype

```
void UParticleModuleBeamNoise::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341692)

<a id="sym-1306429"></a>

## UParticleModuleBeamNoise::GetNoiseRange

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamNoise.h, строка 144 · prototype

```
void UParticleModuleBeamNoise::GetNoiseRange(FVector & NoiseMin,FVector & NoiseMax)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341694)

Комментарий исходника

```
@todo document
```

<a id="sym-1306430"></a>

## UParticleModuleBeamSource::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 70 · prototype

```
void UParticleModuleBeamSource::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341697)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306431"></a>

## UParticleModuleBeamSource::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 74 · prototype

```
void UParticleModuleBeamSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341702)

<a id="sym-1306432"></a>

## UParticleModuleBeamSource::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 76 · prototype

```
void UParticleModuleBeamSource::PostInitProperties()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341698)

<a id="sym-1306433"></a>

## UParticleModuleBeamSource::Spawn

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 80 · prototype

```
void UParticleModuleBeamSource::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341699)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306434"></a>

## UParticleModuleBeamSource::Update

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 81 · prototype

```
void UParticleModuleBeamSource::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341700)

<a id="sym-1306435"></a>

## UParticleModuleBeamSource::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 82 · prototype

```
uint32 UParticleModuleBeamSource::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341701)

<a id="sym-1306436"></a>

## UParticleModuleBeamSource::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 83 · prototype

```
void UParticleModuleBeamSource::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341703)

<a id="sym-1306437"></a>

## UParticleModuleBeamSource::GetParticleSysParamsUtilized

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 84 · prototype

```
void UParticleModuleBeamSource::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341704)

<a id="sym-1306438"></a>

## UParticleModuleBeamSource::GetDataPointers

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 89 · prototype

```
void UParticleModuleBeamSource::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeamParticleSourceTargetPayloadData * & ParticleSource,FBeamParticleSourceBranchPayloadData * & BranchSource)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341705)

Комментарий исходника

```
@todo document
```

<a id="sym-1306439"></a>

## UParticleModuleBeamSource::GetDataPointerOffsets

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 95 · prototype

```
void UParticleModuleBeamSource::GetDataPointerOffsets(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,int32 & ParticleSourceOffset,int32 & BranchSourceOffset)
```

Комментарий исходника

```
@todo document
```

<a id="sym-1306440"></a>

## UParticleModuleBeamSource::ResolveSourceData

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamSource.h, строка 100 · prototype

```
bool UParticleModuleBeamSource::ResolveSourceData(const FContext & Context,FParticleBeam2EmitterInstance * BeamInst,FBeam2TypeDataPayload * BeamData,const uint8 * ParticleBase,int32 & CurrentOffset,int32 ParticleIndex,bool bSpawning,FBeamParticleModifierPayloadData * ModifierData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341706)

Комментарий исходника

```
@todo document
```

<a id="sym-1306441"></a>

## UParticleModuleBeamTarget::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 73 · prototype

```
void UParticleModuleBeamTarget::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341709)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306442"></a>

## UParticleModuleBeamTarget::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 77 · prototype

```
void UParticleModuleBeamTarget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341713)

<a id="sym-1306443"></a>

## UParticleModuleBeamTarget::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 79 · prototype

```
void UParticleModuleBeamTarget::PostInitProperties()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341710)

<a id="sym-1306444"></a>

## UParticleModuleBeamTarget::Spawn

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 83 · prototype

```
void UParticleModuleBeamTarget::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341711)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306445"></a>

## UParticleModuleBeamTarget::Update

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 84 · prototype

```
void UParticleModuleBeamTarget::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341712)

<a id="sym-1306446"></a>

## UParticleModuleBeamTarget::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 85 · prototype

```
void UParticleModuleBeamTarget::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341714)

<a id="sym-1306447"></a>

## UParticleModuleBeamTarget::GetParticleSysParamsUtilized

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 86 · prototype

```
void UParticleModuleBeamTarget::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341715)

<a id="sym-1306448"></a>

## UParticleModuleBeamTarget::GetDataPointers

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 90 · prototype

```
void UParticleModuleBeamTarget::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeamParticleSourceTargetPayloadData * & ParticleSource)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341716)

Комментарий исходника

```
@todo document
```

<a id="sym-1306449"></a>

## UParticleModuleBeamTarget::ResolveTargetData

Source/Runtime/Engine/Classes/Particles/Beam/ParticleModuleBeamTarget.h, строка 95 · prototype

```
bool UParticleModuleBeamTarget::ResolveTargetData(const FContext & Context,FParticleBeam2EmitterInstance * BeamInst,FBeam2TypeDataPayload * BeamData,const uint8 * ParticleBase,int32 & CurrentOffset,int32 ParticleIndex,bool bSpawning,FBeamParticleModifierPayloadData * ModifierData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341717)

Комментарий исходника

```
@todo document
```

<a id="sym-1306450"></a>

## UParticleModuleCameraBase::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraBase.h, строка 16 · function

```
bool UParticleModuleCameraBase::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-1306451"></a>

## UParticleModuleCameraOffset::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraOffset.h, строка 52 · prototype

```
void UParticleModuleCameraOffset::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342576)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306452"></a>

## UParticleModuleCameraOffset::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraOffset.h, строка 56 · prototype

```
void UParticleModuleCameraOffset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342578)

<a id="sym-1306453"></a>

## UParticleModuleCameraOffset::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraOffset.h, строка 58 · prototype

```
void UParticleModuleCameraOffset::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342577)

<a id="sym-1306454"></a>

## UParticleModuleCameraOffset::Spawn

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraOffset.h, строка 62 · prototype

```
void UParticleModuleCameraOffset::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342580)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306455"></a>

## UParticleModuleCameraOffset::Update

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraOffset.h, строка 63 · prototype

```
void UParticleModuleCameraOffset::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342581)

<a id="sym-1306456"></a>

## UParticleModuleCameraOffset::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraOffset.h, строка 64 · prototype

```
uint32 UParticleModuleCameraOffset::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342582)

<a id="sym-1306457"></a>

## UParticleModuleCameraOffset::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Camera/ParticleModuleCameraOffset.h, строка 67 · prototype

```
bool UParticleModuleCameraOffset::CanTickInAnyThread()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342579)

<a id="sym-1306458"></a>

## UParticleModuleCollision::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 161 · prototype

```
void UParticleModuleCollision::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342586)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306459"></a>

## UParticleModuleCollision::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 165 · prototype

```
void UParticleModuleCollision::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342589)

<a id="sym-1306460"></a>

## UParticleModuleCollision::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 167 · prototype

```
void UParticleModuleCollision::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342587)

<a id="sym-1306461"></a>

## UParticleModuleCollision::PostLoad

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 168 · prototype

```
void UParticleModuleCollision::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342588)

<a id="sym-1306462"></a>

## UParticleModuleCollision::Spawn

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 172 · prototype

```
void UParticleModuleCollision::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342593)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306463"></a>

## UParticleModuleCollision::Update

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 173 · prototype

```
void UParticleModuleCollision::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342594)

<a id="sym-1306464"></a>

## UParticleModuleCollision::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 174 · prototype

```
uint32 UParticleModuleCollision::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342590)

<a id="sym-1306465"></a>

## UParticleModuleCollision::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 175 · prototype

```
uint32 UParticleModuleCollision::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342591)

<a id="sym-1306466"></a>

## UParticleModuleCollision::PrepPerInstanceBlock

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 176 · prototype

```
uint32 UParticleModuleCollision::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342592)

<a id="sym-1306467"></a>

## UParticleModuleCollision::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 177 · prototype

```
void UParticleModuleCollision::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342596)

<a id="sym-1306468"></a>

## UParticleModuleCollision::GenerateLODModuleValues

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 178 · prototype

```
bool UParticleModuleCollision::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342597)

<a id="sym-1306469"></a>

## UParticleModuleCollision::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 179 · prototype

```
bool UParticleModuleCollision::CanTickInAnyThread()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342595)

<a id="sym-1306470"></a>

## UParticleModuleCollision::PerformCollisionCheck

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollision.h, строка 195 · prototype

```
bool UParticleModuleCollision::PerformCollisionCheck(FParticleEmitterInstance * Owner,FBaseParticle * InParticle,FHitResult & Hit,AActor * SourceActor,const FVector & End,const FVector & Start,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342598)

Комментарий исходника

```
Perform the desired collision check for this module.

@param	Owner			The emitter instance that owns the particle being checked
@param	InParticle		The particle being checked for a collision
@param	Hit				The hit results to fill in for a collision
@param	SourceActor		The source actor for the check
@param	End				The end position for the check
@param	Start			The start position for the check
@param	Extent			The extent to use for the check

@return bool			true if a collision occurred.
```

<a id="sym-1306471"></a>

## UParticleModuleCollisionGPU::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollisionGPU.h, строка 91 · prototype

```
void UParticleModuleCollisionGPU::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342600)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306472"></a>

## UParticleModuleCollisionGPU::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollisionGPU.h, строка 95 · prototype

```
void UParticleModuleCollisionGPU::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342602)

<a id="sym-1306473"></a>

## UParticleModuleCollisionGPU::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollisionGPU.h, строка 97 · prototype

```
void UParticleModuleCollisionGPU::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342601)

<a id="sym-1306474"></a>

## UParticleModuleCollisionGPU::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollisionGPU.h, строка 101 · prototype

```
void UParticleModuleCollisionGPU::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342603)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306475"></a>

## UParticleModuleCollisionGPU::CompileModule

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollisionGPU.h, строка 102 · prototype

```
void UParticleModuleCollisionGPU::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342604)

<a id="sym-1306476"></a>

## UParticleModuleCollisionGPU::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Collision/ParticleModuleCollisionGPU.h, строка 104 · prototype

```
bool UParticleModuleCollisionGPU::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342605)

<a id="sym-1306477"></a>

## UParticleModuleColor::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 38 · prototype

```
void UParticleModuleColor::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342608)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306478"></a>

## UParticleModuleColor::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 42 · prototype

```
void UParticleModuleColor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342611)

<a id="sym-1306479"></a>

## UParticleModuleColor::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 44 · prototype

```
void UParticleModuleColor::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342609)

<a id="sym-1306480"></a>

## UParticleModuleColor::AddModuleCurvesToEditor

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 49 · prototype

```
bool UParticleModuleColor::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342612)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306481"></a>

## UParticleModuleColor::Spawn

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 50 · prototype

```
void UParticleModuleColor::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342613)

<a id="sym-1306482"></a>

## UParticleModuleColor::CompileModule

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 51 · prototype

```
void UParticleModuleColor::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342610)

<a id="sym-1306483"></a>

## UParticleModuleColor::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 52 · prototype

```
void UParticleModuleColor::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342615)

<a id="sym-1306484"></a>

## UParticleModuleColor::SpawnEx

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor.h, строка 63 · prototype

```
void UParticleModuleColor::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342614)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1306485"></a>

## UParticleModuleColorOverLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 36 · prototype

```
void UParticleModuleColorOverLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342619)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306486"></a>

## UParticleModuleColorOverLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 40 · prototype

```
void UParticleModuleColorOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342622)

<a id="sym-1306487"></a>

## UParticleModuleColorOverLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 42 · prototype

```
void UParticleModuleColorOverLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342620)

<a id="sym-1306488"></a>

## UParticleModuleColorOverLife::AddModuleCurvesToEditor

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 47 · prototype

```
bool UParticleModuleColorOverLife::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342623)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306489"></a>

## UParticleModuleColorOverLife::Spawn

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 48 · prototype

```
void UParticleModuleColorOverLife::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342624)

<a id="sym-1306490"></a>

## UParticleModuleColorOverLife::Update

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 49 · prototype

```
void UParticleModuleColorOverLife::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342625)

<a id="sym-1306491"></a>

## UParticleModuleColorOverLife::CompileModule

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 50 · prototype

```
void UParticleModuleColorOverLife::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342621)

<a id="sym-1306492"></a>

## UParticleModuleColorOverLife::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorOverLife.h, строка 51 · prototype

```
void UParticleModuleColorOverLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342626)

<a id="sym-1306493"></a>

## UParticleModuleColorScaleOverLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 40 · prototype

```
void UParticleModuleColorScaleOverLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342628)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306494"></a>

## UParticleModuleColorScaleOverLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 44 · prototype

```
void UParticleModuleColorScaleOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342631)

<a id="sym-1306495"></a>

## UParticleModuleColorScaleOverLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 46 · prototype

```
void UParticleModuleColorScaleOverLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342629)

<a id="sym-1306496"></a>

## UParticleModuleColorScaleOverLife::CompileModule

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 50 · prototype

```
void UParticleModuleColorScaleOverLife::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342630)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306497"></a>

## UParticleModuleColorScaleOverLife::Spawn

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 51 · prototype

```
void UParticleModuleColorScaleOverLife::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342632)

<a id="sym-1306498"></a>

## UParticleModuleColorScaleOverLife::Update

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 52 · prototype

```
void UParticleModuleColorScaleOverLife::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342633)

<a id="sym-1306499"></a>

## UParticleModuleColorScaleOverLife::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 53 · prototype

```
void UParticleModuleColorScaleOverLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342634)

<a id="sym-1306500"></a>

## UParticleModuleColorScaleOverLife::GetNumberOfCustomMenuOptions

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 55 · prototype

```
int32 UParticleModuleColorScaleOverLife::GetNumberOfCustomMenuOptions() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342635)

<a id="sym-1306501"></a>

## UParticleModuleColorScaleOverLife::GetCustomMenuEntryDisplayString

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 56 · prototype

```
bool UParticleModuleColorScaleOverLife::GetCustomMenuEntryDisplayString(int32 InEntryIndex,FString & OutDisplayString) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342636)

<a id="sym-1306502"></a>

## UParticleModuleColorScaleOverLife::PerformCustomMenuEntry

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColorScaleOverLife.h, строка 57 · prototype

```
bool UParticleModuleColorScaleOverLife::PerformCustomMenuEntry(int32 InEntryIndex)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342637)

<a id="sym-1306503"></a>

## UParticleModuleColor_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleColor_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1306504"></a>

## UParticleModuleColor_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Color/ParticleModuleColor_Seeded.h, строка 28 · prototype

```
void UParticleModuleColor_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342617)

<a id="sym-1306505"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FParticleSpawnSignature,FName,EventName,float,EmitterTime,FVector,Location,FVector,Velocity)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FParticleSpawnSignature,FName,EventName,float,EmitterTime,FVector,Location,FVector,Velocity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1306506"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 29 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FParticleBurstSignature,FName,EventName,float,EmitterTime,int32,ParticleCount)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FParticleBurstSignature,FName,EventName,float,EmitterTime,int32,ParticleCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1306507"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_SixParams

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 39 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_SixParams(FParticleDeathSignature,FName,EventName,float,EmitterTime,int32,ParticleTime,FVector,Location,FVector,Velocity,FVector,Direction)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FParticleDeathSignature,FName,EventName,float,EmitterTime,int32,ParticleTime,FVector,Location,FVector,Velocity,FVector,Direction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:98  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name))
```

<a id="sym-1306508"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_NineParams

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 52 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_NineParams(FParticleCollisionSignature,FName,EventName,float,EmitterTime,int32,ParticleTime,FVector,Location,FVector,Velocity,FVector,Direction,FVector,Normal,FName,BoneName,UPhysicalMaterial *,PhysMat)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FParticleCollisionSignature,FName,EventName,float,EmitterTime,int32,ParticleTime,FVector,Location,FVector,Velocity,FVector,Direction,FVector,Normal,FName,BoneName,UPhysicalMaterial *,PhysMat). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:125  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name, Param8Type Param8Name, Param9Type Param9Name))
```

<a id="sym-1306509"></a>

## AEmitter::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 59 · prototype

```
void AEmitter::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341421)

<a id="sym-1306510"></a>

## AEmitter::OnParticleSystemFinished

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 101 · prototype

```
void AEmitter::OnParticleSystemFinished(class UParticleSystemComponent * FinishedComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341429)

<a id="sym-1306511"></a>

## AEmitter::OnRep_bCurrentlyActive

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 105 · prototype

```
void AEmitter::OnRep_bCurrentlyActive()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341428)

Комментарий исходника

```
Replication Notification Callbacks
```

<a id="sym-1306512"></a>

## AEmitter::Activate

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 109 · prototype

```
void AEmitter::Activate()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341430)

Комментарий исходника

```
BEGIN DEPRECATED (use component functions now in level script)
```

<a id="sym-1306513"></a>

## AEmitter::Deactivate

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 111 · prototype

```
void AEmitter::Deactivate()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341431)

<a id="sym-1306514"></a>

## AEmitter::ToggleActive

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 113 · prototype

```
void AEmitter::ToggleActive()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341432)

<a id="sym-1306515"></a>

## AEmitter::IsActive

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 115 · prototype

```
bool AEmitter::IsActive() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341433)

<a id="sym-1306516"></a>

## AEmitter::SetTemplate

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 117 · prototype

```
void AEmitter::SetTemplate(class UParticleSystem * NewTemplate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341422)

<a id="sym-1306517"></a>

## AEmitter::SetFloatParameter

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 119 · prototype

```
void AEmitter::SetFloatParameter(FName ParameterName,float Param)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341434)

<a id="sym-1306518"></a>

## AEmitter::SetVectorParameter

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 121 · prototype

```
void AEmitter::SetVectorParameter(FName ParameterName,FVector Param)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341435)

<a id="sym-1306519"></a>

## AEmitter::SetColorParameter

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 123 · prototype

```
void AEmitter::SetColorParameter(FName ParameterName,FLinearColor Param)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341436)

<a id="sym-1306520"></a>

## AEmitter::SetActorParameter

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 125 · prototype

```
void AEmitter::SetActorParameter(FName ParameterName,class AActor * Param)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341437)

<a id="sym-1306521"></a>

## AEmitter::SetMaterialParameter

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 127 · prototype

```
void AEmitter::SetMaterialParameter(FName ParameterName,class UMaterialInterface * Param)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341438)

<a id="sym-1306522"></a>

## AEmitter::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 131 · prototype

```
void AEmitter::AutoPopulateInstanceProperties()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341423)

<a id="sym-1306523"></a>

## AEmitter::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 134 · prototype

```
FString AEmitter::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341425)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1306524"></a>

## AEmitter::PostActorCreated

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 139 · prototype

```
void AEmitter::PostActorCreated()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341420)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1306525"></a>

## AEmitter::PostInitializeComponents

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 140 · prototype

```
void AEmitter::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341427)

<a id="sym-1306526"></a>

## AEmitter::CheckForErrors

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 142 · prototype

```
void AEmitter::CheckForErrors()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341424)

<a id="sym-1306527"></a>

## AEmitter::GetReferencedContentObjects

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 143 · prototype

```
bool AEmitter::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341439)

<a id="sym-1306528"></a>

## AEmitter::ResetInLevel

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 150 · prototype

```
void AEmitter::ResetInLevel()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341426)

Комментарий исходника

```
Called to reset the emitter actor in the level.
Intended for use in editor only
```

<a id="sym-1306529"></a>

## AEmitter::GetParticleSystemComponent

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 155 · function

```
class:UParticleSystemComponent * AEmitter::GetParticleSystemComponent()
```

AST · строки 155–155

```
155 Возвращает ParticleSystemComponent
```

<a id="sym-1306530"></a>

## AEmitter::GetSpriteComponent

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 158 · function

```
class:UBillboardComponent * AEmitter::GetSpriteComponent() const
```

AST · строки 158–158

```
158 Возвращает SpriteComponent
```

<a id="sym-1306531"></a>

## AEmitter::GetArrowComponent

Source/Runtime/Engine/Classes/Particles/Emitter.h, строка 160 · function

```
class:UArrowComponent * AEmitter::GetArrowComponent() const
```

AST · строки 160–160

```
160 Возвращает ArrowComponent
```

<a id="sym-1306532"></a>

## AEmitterCameraLensEffectBase::EndPlay

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 61 · prototype

```
void AEmitterCameraLensEffectBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343286)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1306533"></a>

## AEmitterCameraLensEffectBase::PostInitializeComponents

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 62 · prototype

```
void AEmitterCameraLensEffectBase::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343289)

<a id="sym-1306534"></a>

## AEmitterCameraLensEffectBase::PostLoad

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 63 · prototype

```
void AEmitterCameraLensEffectBase::PostLoad()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343290)

<a id="sym-1306535"></a>

## AEmitterCameraLensEffectBase::GetRelativeTransform

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 67 · prototype

```
const FTransform & AEmitterCameraLensEffectBase::GetRelativeTransform() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343294)

Комментарий исходника

```
~ Begin ICameraLensEffectInterface interface
```

<a id="sym-1306536"></a>

## AEmitterCameraLensEffectBase::GetBaseFOV

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 68 · prototype

```
float AEmitterCameraLensEffectBase::GetBaseFOV() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343295)

<a id="sym-1306537"></a>

## AEmitterCameraLensEffectBase::ShouldAllowMultipleInstances

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 69 · prototype

```
bool AEmitterCameraLensEffectBase::ShouldAllowMultipleInstances() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343296)

<a id="sym-1306538"></a>

## AEmitterCameraLensEffectBase::ResetWhenTriggered

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 70 · prototype

```
bool AEmitterCameraLensEffectBase::ResetWhenTriggered() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343297)

<a id="sym-1306539"></a>

## AEmitterCameraLensEffectBase::ShouldTreatEmitterAsSame

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 71 · prototype

```
bool AEmitterCameraLensEffectBase::ShouldTreatEmitterAsSame(TSubclassOf<AActor> OtherEmitter) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343298)

<a id="sym-1306540"></a>

## AEmitterCameraLensEffectBase::IsLooping

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 72 · prototype

```
bool AEmitterCameraLensEffectBase::IsLooping() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343293)

<a id="sym-1306541"></a>

## AEmitterCameraLensEffectBase::AdjustBaseFOV

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 74 · prototype

```
void AEmitterCameraLensEffectBase::AdjustBaseFOV(float NewFOV)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343300)

<a id="sym-1306542"></a>

## AEmitterCameraLensEffectBase::RegisterCamera

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 77 · prototype

```
void AEmitterCameraLensEffectBase::RegisterCamera(APlayerCameraManager * C)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343287)

Комментарий исходника

```
Tell the emitter what camera it is attached to.
```

<a id="sym-1306543"></a>

## AEmitterCameraLensEffectBase::NotifyWillBePooled

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 79 · prototype

```
void AEmitterCameraLensEffectBase::NotifyWillBePooled()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343299)

<a id="sym-1306544"></a>

## AEmitterCameraLensEffectBase::NotifyRetriggered

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 82 · prototype

```
void AEmitterCameraLensEffectBase::NotifyRetriggered()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343288)

Комментарий исходника

```
Called when this emitter is re-triggered, for bAllowMultipleInstances=false emitters.
```

<a id="sym-1306545"></a>

## AEmitterCameraLensEffectBase::ActivateLensEffect

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 85 · prototype

```
void AEmitterCameraLensEffectBase::ActivateLensEffect()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343291)

Комментарий исходника

```
This will actually activate the lens Effect.  We want this separated from PostInitializeComponents so we can cache these emitters *
```

<a id="sym-1306546"></a>

## AEmitterCameraLensEffectBase::DeactivateLensEffect

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 88 · prototype

```
void AEmitterCameraLensEffectBase::DeactivateLensEffect()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343292)

Комментарий исходника

```
Deactivtes the particle system. If bDestroyOnSystemFinish is true, actor will die after particles are all dead.
```

<a id="sym-1306547"></a>

## AEmitterCameraLensEffectBase::UpdateLocation

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 91 · prototype

```
void AEmitterCameraLensEffectBase::UpdateLocation(const FVector & CamLoc,const FRotator & CamRot,float CamFOVDeg)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343285)

Комментарий исходника

```
Given updated camera information, adjust this effect to display appropriately.
```

<a id="sym-1306548"></a>

## AEmitterCameraLensEffectBase::GetAttachedEmitterTransform

Source/Runtime/Engine/Classes/Particles/EmitterCameraLensEffectBase.h, строка 95 · prototype

```
FTransform AEmitterCameraLensEffectBase::GetAttachedEmitterTransform(AEmitterCameraLensEffectBase const * Emitter,const FVector & CamLoc,const FRotator & CamRot,float CamFOVDeg)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343284)

<a id="sym-1306549"></a>

## UParticleModuleEventBase::GetModuleType

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventBase.h, строка 18 · function

```
EModuleType UParticleModuleEventBase::GetModuleType() const
```

AST · строки 18–18

```
18 Возвращает EPMT_Event
```

<a id="sym-1306550"></a>

## FParticleEvent_GenerateInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 20 · prototype

```
FParticleEvent_GenerateInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306551"></a>

## FParticleEvent_GenerateInfo::FParticleEvent_GenerateInfo

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 58 · function

```
FParticleEvent_GenerateInfo::FParticleEvent_GenerateInfo()
```

AST · строки 58–67

```
59 Инициализирует — : Type(0) , Frequency(0) , ParticleFrequency(0) , FirstTimeOnly(false) , LastTimeOnly(false) , UseReflectedImpactVector(false) , bUseOrbitOffset(false)
66 Пустое тело функции.
```

<a id="sym-1306552"></a>

## UParticleModuleEventGenerator::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 83 · prototype

```
void UParticleModuleEventGenerator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342646)

<a id="sym-1306553"></a>

## UParticleModuleEventGenerator::Spawn

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 88 · prototype

```
void UParticleModuleEventGenerator::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342641)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306554"></a>

## UParticleModuleEventGenerator::Update

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 89 · prototype

```
void UParticleModuleEventGenerator::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342642)

<a id="sym-1306555"></a>

## UParticleModuleEventGenerator::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 90 · prototype

```
uint32 UParticleModuleEventGenerator::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342643)

<a id="sym-1306556"></a>

## UParticleModuleEventGenerator::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 91 · prototype

```
uint32 UParticleModuleEventGenerator::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342644)

<a id="sym-1306557"></a>

## UParticleModuleEventGenerator::PrepPerInstanceBlock

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 92 · prototype

```
uint32 UParticleModuleEventGenerator::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342645)

<a id="sym-1306558"></a>

## UParticleModuleEventGenerator::HandleParticleSpawned

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 105 · prototype

```
bool UParticleModuleEventGenerator::HandleParticleSpawned(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,FBaseParticle * NewParticle)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342647)

Комментарий исходника

```
Called when a particle is spawned and an event payload is present.

@param	Owner			Pointer to the owning FParticleEmitterInstance.
@param	EventPayload	Pointer to the event instance payload data.
@param	NewParticle		Pointer to the particle that was spawned.

@return	bool			true if processed, false if not.
```

<a id="sym-1306559"></a>

## UParticleModuleEventGenerator::HandleParticleKilled

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 116 · prototype

```
bool UParticleModuleEventGenerator::HandleParticleKilled(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,FBaseParticle * DeadParticle)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342648)

Комментарий исходника

```
Called when a particle is killed and an event payload is present.

@param	Owner			Pointer to the owning FParticleEmitterInstance.
@param	EventPayload	Pointer to the event instance payload data.
@param	DeadParticle	Pointer to the particle that is being killed.

@return	bool			true if processed, false if not.
```

<a id="sym-1306560"></a>

## UParticleModuleEventGenerator::HandleParticleCollision

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 130 · prototype

```
bool UParticleModuleEventGenerator::HandleParticleCollision(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,FParticleCollisionPayload * CollidePayload,FHitResult * Hit,FBaseParticle * CollideParticle,FVector & CollideDirection)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342649)

Комментарий исходника

```
Called when a particle collides and an event payload is present.

@param	Owner				Pointer to the owning FParticleEmitterInstance.
@param	EventPayload		Pointer to the event instance payload data.
@param	CollidePayload		Pointer to the collision payload data.
@param	Hit					The CheckResult for the collision.
@param	CollideParticle		Pointer to the particle that has collided.
@param	CollideDirection	The direction the particle was traveling when the collision occurred.

@return	bool				true if processed, false if not.
```

<a id="sym-1306561"></a>

## UParticleModuleEventGenerator::HandleParticleBurst

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventGenerator.h, строка 142 · prototype

```
bool UParticleModuleEventGenerator::HandleParticleBurst(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,const int32 ParticleCount)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342650)

Комментарий исходника

```
Called when a particle bursts and an event payload is present.

@param	Owner				Pointer to the owning FParticleEmitterInstance.
@param	EventPayload		Pointer to the event instance payload data.
@param	ParticleCount		The count of particles that are being spawned

@return	bool			true if processed, false if not.
```

<a id="sym-1306562"></a>

## UParticleModuleEventReceiverBase::WillProcessParticleEvent

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventReceiverBase.h, строка 35 · function

```
bool UParticleModuleEventReceiverBase::WillProcessParticleEvent(EParticleEventType InEventType)
```

AST · строки 35–43

```
37 Если ((EventGeneratorType == EPET_Any) || (InEventType == EventGeneratorType))
39   Возвращает true
42 Возвращает false
```

<a id="sym-1306563"></a>

## UParticleModuleEventReceiverBase::ProcessParticleEvent

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventReceiverBase.h, строка 54 · function

```
bool UParticleModuleEventReceiverBase::ProcessParticleEvent(FParticleEmitterInstance * Owner,FParticleEventData & InEvent,float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1306564"></a>

## UParticleModuleEventReceiverKillParticles::ProcessParticleEvent

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventReceiverKillParticles.h, строка 24 · prototype

```
bool UParticleModuleEventReceiverKillParticles::ProcessParticleEvent(FParticleEmitterInstance * Owner,FParticleEventData & InEvent,float DeltaTime)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342653)

Комментарий исходника

```
~ Begin UParticleModuleEventBase Interface
```

<a id="sym-1306565"></a>

## UParticleModuleEventReceiverSpawn::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventReceiverSpawn.h, строка 68 · prototype

```
void UParticleModuleEventReceiverSpawn::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342655)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306566"></a>

## UParticleModuleEventReceiverSpawn::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventReceiverSpawn.h, строка 72 · prototype

```
void UParticleModuleEventReceiverSpawn::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342657)

<a id="sym-1306567"></a>

## UParticleModuleEventReceiverSpawn::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventReceiverSpawn.h, строка 74 · prototype

```
void UParticleModuleEventReceiverSpawn::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342656)

<a id="sym-1306568"></a>

## UParticleModuleEventReceiverSpawn::ProcessParticleEvent

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventReceiverSpawn.h, строка 78 · prototype

```
bool UParticleModuleEventReceiverSpawn::ProcessParticleEvent(FParticleEmitterInstance * Owner,FParticleEventData & InEvent,float DeltaTime)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342658)

Комментарий исходника

```
~ Begin UParticleModuleEventBase Interface
```

<a id="sym-1306569"></a>

## UParticleModuleEventSendToGame::DoEvent

Source/Runtime/Engine/Classes/Particles/Event/ParticleModuleEventSendToGame.h, строка 18 · function

```
void UParticleModuleEventSendToGame::DoEvent(const FVector & InCollideDirection,const FVector & InHitLocation,const FVector & InHitNormal,const FName & InBoneName)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1306570"></a>

## FFXTimeData::FFXTimeData

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 13 · function

```
FFXTimeData::FFXTimeData()
```

AST · строки 13–13

```
13 Инициализирует — : GT(0.0f), GTConcurrent(0.0f), RT(0.0f)
13 Пустое тело функции.
```

<a id="sym-1306571"></a>

## FFXTimeData::FFXTimeData

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 14 · function

```
FFXTimeData::FFXTimeData(float InGT,float InConcurrent,float InRT)
```

AST · строки 14–14

```
14 Инициализирует — : GT(InGT), GTConcurrent(InConcurrent), RT(InRT)
14 Пустое тело функции.
```

<a id="sym-1306572"></a>

## FFXBudget::GetTime

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 29 · prototype

```
FFXTimeData FFXBudget::GetTime()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341455)

Комментарий исходника

```
Returns the global FX time in ms.
```

<a id="sym-1306573"></a>

## FFXBudget::GetBudget

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 31 · prototype

```
FFXTimeData FFXBudget::GetBudget()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341456)

Комментарий исходника

```
Returns the global FX budgets in ms.
```

<a id="sym-1306574"></a>

## FFXBudget::GetUsage

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 33 · prototype

```
FFXTimeData FFXBudget::GetUsage()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341457)

Комментарий исходника

```
Returns the global FX time / budget ratio.
```

<a id="sym-1306575"></a>

## FFXBudget::GetAdjustedUsage

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 39 · prototype

```
FFXTimeData FFXBudget::GetAdjustedUsage()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341458)

Комментарий исходника

```
Returns the global FX time / budget ratio but adjusted in various ways better drive FX scaling. 
e.g. Usage goes up in line with the real usage but can fall only at a set rate. Useful to avoid FX flipping on/off if their cost is tipping the usage over the budget.
	 * Other adjustments may be made in future.
```

<a id="sym-1306576"></a>

## FFXBudget::GetWorstAdjustedUsage

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 41 · function

```
float FFXBudget::GetWorstAdjustedUsage()
```

AST · строки 41–41

```
41 Возвращает WorstAdjustedUsage
```

<a id="sym-1306577"></a>

## FFXBudget::SetWorstAdjustedUsage

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 42 · function

```
void FFXBudget::SetWorstAdjustedUsage(float NewAdjustedUsage)
```

Выполняет присваивание WorstAdjustedUsage из NewAdjustedUsage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в WorstAdjustedUsage значение NewAdjustedUsage
```

<a id="sym-1306578"></a>

## FFXBudget::Reset

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 44 · prototype

```
void FFXBudget::Reset()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341459)

<a id="sym-1306579"></a>

## FFXBudget::OnEnabledCVarChanged

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 48 · prototype

```
void FFXBudget::OnEnabledCVarChanged(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341460)

<a id="sym-1306580"></a>

## FFXBudget::Enabled

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 49 · function

```
bool FFXBudget::Enabled()
```

AST · строки 49–49

```
49 Возвращает bEnabled
```

<a id="sym-1306581"></a>

## FFXBudget::SetEnabled

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 50 · prototype

```
void FFXBudget::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341461)

<a id="sym-1306582"></a>

## FFXBudget::OnEnabledChangedInternal

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 58 · prototype

```
void FFXBudget::OnEnabledChangedInternal()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341462)

<a id="sym-1306583"></a>

## FFXBudget::GetTime

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 64 · function

```
FFXTimeData FFXBudget::GetTime()
```

Возвращает результат FFXTimeData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает FFXTimeData()
```

<a id="sym-1306584"></a>

## FFXBudget::GetBudget

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 65 · function

```
FFXTimeData FFXBudget::GetBudget()
```

Возвращает результат FFXTimeData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает FFXTimeData()
```

<a id="sym-1306585"></a>

## FFXBudget::GetUsage

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 66 · function

```
FFXTimeData FFXBudget::GetUsage()
```

Возвращает результат FFXTimeData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает FFXTimeData()
```

<a id="sym-1306586"></a>

## FFXBudget::GetAdjustedUsage

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 67 · function

```
FFXTimeData FFXBudget::GetAdjustedUsage()
```

Возвращает результат FFXTimeData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает FFXTimeData()
```

<a id="sym-1306587"></a>

## FFXBudget::GetWorstAdjustedUsage

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 68 · function

```
float FFXBudget::GetWorstAdjustedUsage()
```

AST · строки 68–68

```
68 Возвращает 0.0f
```

<a id="sym-1306588"></a>

## FFXBudget::Enabled

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 69 · function

```
bool FFXBudget::Enabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1306589"></a>

## FFXBudget::SetEnabled

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 70 · function

```
void FFXBudget::SetEnabled(bool bInEnabled)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1306590"></a>

## FFXBudget::Reset

Source/Runtime/Engine/Classes/Particles/FXBudget.h, строка 72 · function

```
void FFXBudget::Reset()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1306591"></a>

## UParticleModuleKillBox::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillBox.h, строка 43 · prototype

```
void UParticleModuleKillBox::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342512)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306592"></a>

## UParticleModuleKillBox::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillBox.h, строка 47 · prototype

```
void UParticleModuleKillBox::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342514)

<a id="sym-1306593"></a>

## UParticleModuleKillBox::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillBox.h, строка 49 · prototype

```
void UParticleModuleKillBox::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342513)

<a id="sym-1306594"></a>

## UParticleModuleKillBox::Update

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillBox.h, строка 53 · prototype

```
void UParticleModuleKillBox::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342515)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306595"></a>

## UParticleModuleKillBox::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillBox.h, строка 54 · prototype

```
void UParticleModuleKillBox::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342516)

<a id="sym-1306596"></a>

## UParticleModuleKillHeight::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillHeight.h, строка 39 · prototype

```
void UParticleModuleKillHeight::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342518)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306597"></a>

## UParticleModuleKillHeight::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillHeight.h, строка 43 · prototype

```
void UParticleModuleKillHeight::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342520)

<a id="sym-1306598"></a>

## UParticleModuleKillHeight::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillHeight.h, строка 45 · prototype

```
void UParticleModuleKillHeight::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342519)

<a id="sym-1306599"></a>

## UParticleModuleKillHeight::Update

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillHeight.h, строка 49 · prototype

```
void UParticleModuleKillHeight::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342521)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306600"></a>

## UParticleModuleKillHeight::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Kill/ParticleModuleKillHeight.h, строка 50 · prototype

```
void UParticleModuleKillHeight::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342522)

<a id="sym-1306601"></a>

## UParticleModuleLifetime::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 25 · prototype

```
void UParticleModuleLifetime::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342525)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306602"></a>

## UParticleModuleLifetime::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 29 · prototype

```
void UParticleModuleLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342533)

<a id="sym-1306603"></a>

## UParticleModuleLifetime::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 31 · prototype

```
void UParticleModuleLifetime::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342526)

<a id="sym-1306604"></a>

## UParticleModuleLifetime::CompileModule

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 35 · prototype

```
void UParticleModuleLifetime::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342527)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306605"></a>

## UParticleModuleLifetime::Spawn

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 36 · prototype

```
void UParticleModuleLifetime::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342528)

<a id="sym-1306606"></a>

## UParticleModuleLifetime::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 37 · prototype

```
void UParticleModuleLifetime::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342530)

<a id="sym-1306607"></a>

## UParticleModuleLifetime::GetMaxLifetime

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 41 · prototype

```
float UParticleModuleLifetime::GetMaxLifetime()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342531)

Комментарий исходника

```
~ Begin UParticleModuleLifetimeBase Interface
```

<a id="sym-1306608"></a>

## UParticleModuleLifetime::GetLifetimeValue

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 42 · prototype

```
float UParticleModuleLifetime::GetLifetimeValue(const FContext & Context,float InTime,UObject * Data=NULL)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342532)

<a id="sym-1306609"></a>

## UParticleModuleLifetime::SpawnEx

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime.h, строка 53 · prototype

```
void UParticleModuleLifetime::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342529)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1306610"></a>

## UParticleModuleLifetimeBase::GetMaxLifetime

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetimeBase.h, строка 20 · function

```
float UParticleModuleLifetimeBase::GetMaxLifetime()
```

AST · строки 20–23

```
22 Возвращает 0.0f
```

<a id="sym-1306611"></a>

## UParticleModuleLifetimeBase::GetLifetimeValue

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetimeBase.h, строка 34 · prototype

```
float UParticleModuleLifetimeBase::GetLifetimeValue(const FContext & Context,float InTime,UObject * Data=NULL)
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1306612"></a>

## UParticleModuleLifetime_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleLifetime_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1306613"></a>

## UParticleModuleLifetime_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime_Seeded.h, строка 28 · prototype

```
void UParticleModuleLifetime_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342535)

<a id="sym-1306614"></a>

## UParticleModuleLifetime_Seeded::GetLifetimeValue

Source/Runtime/Engine/Classes/Particles/Lifetime/ParticleModuleLifetime_Seeded.h, строка 32 · prototype

```
float UParticleModuleLifetime_Seeded::GetLifetimeValue(const FContext & Context,float InTime,UObject * Data=NULL)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342536)

Комментарий исходника

```
~ Begin UParticleModuleLifetimeBase Interface
```

<a id="sym-1306615"></a>

## UParticleModuleLight::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 97 · prototype

```
void UParticleModuleLight::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342478)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306616"></a>

## UParticleModuleLight::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 101 · prototype

```
void UParticleModuleLight::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342480)

<a id="sym-1306617"></a>

## UParticleModuleLight::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 103 · prototype

```
void UParticleModuleLight::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342479)

<a id="sym-1306618"></a>

## UParticleModuleLight::Spawn

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 108 · prototype

```
void UParticleModuleLight::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342485)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306619"></a>

## UParticleModuleLight::Update

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 109 · prototype

```
void UParticleModuleLight::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342486)

<a id="sym-1306620"></a>

## UParticleModuleLight::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 110 · prototype

```
uint32 UParticleModuleLight::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342487)

<a id="sym-1306621"></a>

## UParticleModuleLight::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 111 · prototype

```
void UParticleModuleLight::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342488)

<a id="sym-1306622"></a>

## UParticleModuleLight::GetModuleType

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 112 · function

```
EModuleType UParticleModuleLight::GetModuleType() const
```

AST · строки 112–112

```
112 Возвращает EPMT_Light
```

<a id="sym-1306623"></a>

## UParticleModuleLight::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 113 · prototype

```
void UParticleModuleLight::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342489)

<a id="sym-1306624"></a>

## UParticleModuleLight::SpawnEx

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 116 · prototype

```
void UParticleModuleLight::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342482)

<a id="sym-1306625"></a>

## UParticleModuleLight::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 118 · prototype

```
bool UParticleModuleLight::CanTickInAnyThread()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342481)

<a id="sym-1306626"></a>

## UParticleModuleLight::SpawnHQLight

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 122 · prototype

```
uint64 UParticleModuleLight::SpawnHQLight(const FLightParticlePayload & Payload,const FBaseParticle & Particle,FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342483)

<a id="sym-1306627"></a>

## UParticleModuleLight::UpdateHQLight

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight.h, строка 123 · prototype

```
void UParticleModuleLight::UpdateHQLight(UPointLightComponent * PointLightComponent,const FLightParticlePayload & Payload,const FBaseParticle & Particle,int32 ScreenAlignment,FVector ComponentScale,bool bLocalSpace,FSceneInterface * OwnerScene,bool bDoRTUpdate)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342484)

<a id="sym-1306628"></a>

## UParticleModuleLightBase::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLightBase.h, строка 15 · function

```
bool UParticleModuleLightBase::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-1306629"></a>

## UParticleModuleLight_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleLight_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1306630"></a>

## UParticleModuleLight_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Light/ParticleModuleLight_Seeded.h, строка 28 · prototype

```
void UParticleModuleLight_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342491)

<a id="sym-1306631"></a>

## UParticleModuleLocation::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation.h, строка 44 · prototype

```
void UParticleModuleLocation::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342661)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306632"></a>

## UParticleModuleLocation::SpawnEx

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation.h, строка 55 · prototype

```
void UParticleModuleLocation::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342665)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1306633"></a>

## UParticleModuleLocation::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation.h, строка 60 · prototype

```
void UParticleModuleLocation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342663)

<a id="sym-1306634"></a>

## UParticleModuleLocation::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation.h, строка 62 · prototype

```
void UParticleModuleLocation::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342662)

<a id="sym-1306635"></a>

## UParticleModuleLocation::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation.h, строка 66 · prototype

```
void UParticleModuleLocation::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342664)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306636"></a>

## UParticleModuleLocation::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation.h, строка 67 · prototype

```
void UParticleModuleLocation::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342666)

<a id="sym-1306637"></a>

## FLocationBoneSocketInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 38 · prototype

```
FLocationBoneSocketInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306638"></a>

## FLocationBoneSocketInfo::FLocationBoneSocketInfo

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 49 · function

```
FLocationBoneSocketInfo::FLocationBoneSocketInfo()
```

AST · строки 49–52

```
50 Инициализирует — : Offset(ForceInit)
51 Пустое тело функции.
```

<a id="sym-1306639"></a>

## UParticleModuleLocationBoneSocket::PostLoad

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 134 · prototype

```
void UParticleModuleLocationBoneSocket::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342724)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306640"></a>

## UParticleModuleLocationBoneSocket::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 135 · prototype

```
void UParticleModuleLocationBoneSocket::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342725)

<a id="sym-1306641"></a>

## UParticleModuleLocationBoneSocket::Update

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 136 · prototype

```
void UParticleModuleLocationBoneSocket::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342727)

<a id="sym-1306642"></a>

## UParticleModuleLocationBoneSocket::FinalUpdate

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 137 · prototype

```
void UParticleModuleLocationBoneSocket::FinalUpdate(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342728)

<a id="sym-1306643"></a>

## UParticleModuleLocationBoneSocket::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 138 · prototype

```
uint32 UParticleModuleLocationBoneSocket::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342729)

<a id="sym-1306644"></a>

## UParticleModuleLocationBoneSocket::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 139 · prototype

```
uint32 UParticleModuleLocationBoneSocket::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342730)

<a id="sym-1306645"></a>

## UParticleModuleLocationBoneSocket::PrepPerInstanceBlock

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 140 · prototype

```
uint32 UParticleModuleLocationBoneSocket::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342731)

<a id="sym-1306646"></a>

## UParticleModuleLocationBoneSocket::TouchesMeshRotation

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 141 · function

```
bool UParticleModuleLocationBoneSocket::TouchesMeshRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–141

```
141 Возвращает true
```

<a id="sym-1306647"></a>

## UParticleModuleLocationBoneSocket::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 142 · prototype

```
void UParticleModuleLocationBoneSocket::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342732)

<a id="sym-1306648"></a>

## UParticleModuleLocationBoneSocket::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 143 · function

```
bool UParticleModuleLocationBoneSocket::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–146

```
145 Возвращает true
```

<a id="sym-1306649"></a>

## UParticleModuleLocationBoneSocket::GetNumberOfCustomMenuOptions

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 148 · prototype

```
int32 UParticleModuleLocationBoneSocket::GetNumberOfCustomMenuOptions() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342734)

<a id="sym-1306650"></a>

## UParticleModuleLocationBoneSocket::GetCustomMenuEntryDisplayString

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 149 · prototype

```
bool UParticleModuleLocationBoneSocket::GetCustomMenuEntryDisplayString(int32 InEntryIndex,FString & OutDisplayString) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342735)

<a id="sym-1306651"></a>

## UParticleModuleLocationBoneSocket::PerformCustomMenuEntry

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 150 · prototype

```
bool UParticleModuleLocationBoneSocket::PerformCustomMenuEntry(int32 InEntryIndex)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342736)

<a id="sym-1306652"></a>

## UParticleModuleLocationBoneSocket::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 151 · prototype

```
void UParticleModuleLocationBoneSocket::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342733)

<a id="sym-1306653"></a>

## UParticleModuleLocationBoneSocket::GetSkeletalMeshComponentSource

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 162 · prototype

```
void UParticleModuleLocationBoneSocket::GetSkeletalMeshComponentSource(const FContext & Context,FModuleLocationBoneSocketInstancePayload * InstancePayload)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342738)

Комментарий исходника

```
Retrieve the skeletal mesh component source to use for the current emitter instance.

@param	Owner						The particle emitter instance that is being setup

@return	USkeletalMeshComponent*		The skeletal mesh component to use as the source
```

<a id="sym-1306654"></a>

## UParticleModuleLocationBoneSocket::GetParticleLocation

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 175 · prototype

```
bool UParticleModuleLocationBoneSocket::GetParticleLocation(FModuleLocationBoneSocketInstancePayload * InstancePayload,FParticleEmitterInstance * Owner,USkeletalMeshComponent * InSkelMeshComponent,int32 InBoneSocketIndex,FVector & OutPosition,FQuat * OutRotation)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342741)

Комментарий исходника

```
Retrieve the position for the given socket index.

@param	Owner					The particle emitter instance that is being setup
@param	InSkelMeshComponent		The skeletal mesh component to use as the source
@param	InBoneSocketIndex		The index of the bone/socket of interest
@param	OutPosition				The position for the particle location
@param	OutRotation				Optional orientation for the particle (mesh emitters)

@return	bool					true if successful, false if not
```

<a id="sym-1306655"></a>

## UParticleModuleLocationBoneSocket::GetMaxSourceIndex

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 177 · prototype

```
int32 UParticleModuleLocationBoneSocket::GetMaxSourceIndex(FModuleLocationBoneSocketInstancePayload * Payload,USkeletalMeshComponent * SourceComponent) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342737)

<a id="sym-1306656"></a>

## UParticleModuleLocationBoneSocket::GetSocketInfoForSourceIndex

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 178 · prototype

```
bool UParticleModuleLocationBoneSocket::GetSocketInfoForSourceIndex(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,int32 SourceIndex,USkeletalMeshSocket * & OutSocket,FVector & OutOffset) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342739)

<a id="sym-1306657"></a>

## UParticleModuleLocationBoneSocket::GetBoneInfoForSourceIndex

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 179 · prototype

```
bool UParticleModuleLocationBoneSocket::GetBoneInfoForSourceIndex(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,int32 SourceIndex,FMatrix & OutBoneMatrix,FVector & OutOffset) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342740)

<a id="sym-1306658"></a>

## UParticleModuleLocationBoneSocket::SelectNextSpawnIndex

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 182 · prototype

```
int32 UParticleModuleLocationBoneSocket::SelectNextSpawnIndex(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,FRandomStream & InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342720)

Комментарий исходника

```
Selects the next socket or bone index to spawn from.
```

<a id="sym-1306659"></a>

## UParticleModuleLocationBoneSocket::RegeneratePreSelectedIndices

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 183 · prototype

```
void UParticleModuleLocationBoneSocket::RegeneratePreSelectedIndices(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,FRandomStream & InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342721)

<a id="sym-1306660"></a>

## UParticleModuleLocationBoneSocket::UpdatePrevBoneLocationsAndVelocities

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 185 · prototype

```
void UParticleModuleLocationBoneSocket::UpdatePrevBoneLocationsAndVelocities(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,float DeltaTime)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342726)

<a id="sym-1306661"></a>

## UParticleModuleLocationBoneSocket::InheritingBoneVelocity

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 188 · function

```
bool UParticleModuleLocationBoneSocket::InheritingBoneVelocity() const
```

AST · строки 188–188

```
188 Возвращает bInheritBoneVelocity && !bUpdatePositionEachFrame
```

<a id="sym-1306662"></a>

## UParticleModuleLocationBoneSocket::SetSourceIndexMode

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 190 · prototype

```
void UParticleModuleLocationBoneSocket::SetSourceIndexMode()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342722)

<a id="sym-1306663"></a>

## UParticleModuleLocationBoneSocket::ValidateLODLevels

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 193 · prototype

```
void UParticleModuleLocationBoneSocket::ValidateLODLevels(UParticleEmitter * Emitter,int32 iModule)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342723)

Комментарий исходника

```
Validate that all LOD levels will not have issues with indexing into SourceLocations
```

<a id="sym-1306664"></a>

## FModuleLocationBoneSocketInstancePayload::InitArrayProxies

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationBoneSocket.h, строка 213 · function

```
void FModuleLocationBoneSocketInstancePayload::InitArrayProxies(int32 FixedArraySize)
```

AST · строки 213–226

```
217 Объявляет — const uint32 StructSize = sizeof(FModuleLocationBoneSocketInstancePayload);
218 Записывает в PrevFrameBoneSocketPositions значение TPreallocatedArrayProxy<FVector3f>((uint8*)this + StructSize, FixedArraySize)
220 Объявляет — uint32 StructOffset = StructSize + (FixedArraySize*sizeof(FVector3f));
221 Записывает в BoneSocketVelocities значение TPreallocatedArrayProxy<FVector3f>((uint8*)this + StructOffset, FixedArraySize)
222 Обновляет StructOffset операцией += с (FixedArraySize*sizeof(FVector3f))
224 Записывает в PreSelectedBoneSocketIndices значение TPreallocatedArrayProxy<int32>((uint8*)this + StructOffset, FixedArraySize)
225 Обновляет StructOffset операцией += с (FixedArraySize*sizeof(int32))
```

<a id="sym-1306665"></a>

## UParticleModuleLocationDirect::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationDirect.h, строка 52 · prototype

```
void UParticleModuleLocationDirect::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342674)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306666"></a>

## UParticleModuleLocationDirect::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationDirect.h, строка 56 · prototype

```
void UParticleModuleLocationDirect::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342676)

<a id="sym-1306667"></a>

## UParticleModuleLocationDirect::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationDirect.h, строка 58 · prototype

```
void UParticleModuleLocationDirect::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342675)

<a id="sym-1306668"></a>

## UParticleModuleLocationDirect::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationDirect.h, строка 62 · prototype

```
void UParticleModuleLocationDirect::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342677)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306669"></a>

## UParticleModuleLocationDirect::Update

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationDirect.h, строка 63 · prototype

```
void UParticleModuleLocationDirect::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342678)

<a id="sym-1306670"></a>

## UParticleModuleLocationDirect::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationDirect.h, строка 64 · prototype

```
uint32 UParticleModuleLocationDirect::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342679)

<a id="sym-1306671"></a>

## UParticleModuleLocationEmitter::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationEmitter.h, строка 69 · prototype

```
void UParticleModuleLocationEmitter::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342682)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306672"></a>

## UParticleModuleLocationEmitter::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationEmitter.h, строка 70 · prototype

```
uint32 UParticleModuleLocationEmitter::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342683)

<a id="sym-1306673"></a>

## UParticleModuleLocationEmitterDirect::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationEmitterDirect.h, строка 31 · prototype

```
void UParticleModuleLocationEmitterDirect::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342686)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306674"></a>

## UParticleModuleLocationEmitterDirect::Update

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationEmitterDirect.h, строка 32 · prototype

```
void UParticleModuleLocationEmitterDirect::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342687)

<a id="sym-1306675"></a>

## UParticleModuleLocationPrimitiveBase::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveBase.h, строка 65 · prototype

```
void UParticleModuleLocationPrimitiveBase::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342689)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306676"></a>

## UParticleModuleLocationPrimitiveBase::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveBase.h, строка 69 · prototype

```
void UParticleModuleLocationPrimitiveBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342691)

<a id="sym-1306677"></a>

## UParticleModuleLocationPrimitiveBase::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveBase.h, строка 71 · prototype

```
void UParticleModuleLocationPrimitiveBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342690)

<a id="sym-1306678"></a>

## UParticleModuleLocationPrimitiveBase::DetermineUnitDirection

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveBase.h, строка 75 · prototype

```
void UParticleModuleLocationPrimitiveBase::DetermineUnitDirection(FParticleEmitterInstance * Owner,FVector & vUnitDir,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342692)

Комментарий исходника

```
@todo document
```

<a id="sym-1306679"></a>

## UParticleModuleLocationPrimitiveCylinder::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder.h, строка 54 · prototype

```
void UParticleModuleLocationPrimitiveCylinder::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342701)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306680"></a>

## UParticleModuleLocationPrimitiveCylinder::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder.h, строка 58 · prototype

```
void UParticleModuleLocationPrimitiveCylinder::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342703)

<a id="sym-1306681"></a>

## UParticleModuleLocationPrimitiveCylinder::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder.h, строка 60 · prototype

```
void UParticleModuleLocationPrimitiveCylinder::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342702)

<a id="sym-1306682"></a>

## UParticleModuleLocationPrimitiveCylinder::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder.h, строка 64 · prototype

```
void UParticleModuleLocationPrimitiveCylinder::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342704)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306683"></a>

## UParticleModuleLocationPrimitiveCylinder::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder.h, строка 65 · prototype

```
void UParticleModuleLocationPrimitiveCylinder::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342706)

<a id="sym-1306684"></a>

## UParticleModuleLocationPrimitiveCylinder::SpawnEx

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder.h, строка 76 · prototype

```
void UParticleModuleLocationPrimitiveCylinder::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342705)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1306685"></a>

## UParticleModuleLocationPrimitiveCylinder_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleLocationPrimitiveCylinder_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1306686"></a>

## UParticleModuleLocationPrimitiveCylinder_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveCylinder_Seeded.h, строка 28 · prototype

```
void UParticleModuleLocationPrimitiveCylinder_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342708)

<a id="sym-1306687"></a>

## UParticleModuleLocationPrimitiveSphere::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere.h, строка 27 · prototype

```
void UParticleModuleLocationPrimitiveSphere::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342710)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306688"></a>

## UParticleModuleLocationPrimitiveSphere::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere.h, строка 31 · prototype

```
void UParticleModuleLocationPrimitiveSphere::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342712)

<a id="sym-1306689"></a>

## UParticleModuleLocationPrimitiveSphere::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere.h, строка 33 · prototype

```
void UParticleModuleLocationPrimitiveSphere::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342711)

<a id="sym-1306690"></a>

## UParticleModuleLocationPrimitiveSphere::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere.h, строка 37 · prototype

```
void UParticleModuleLocationPrimitiveSphere::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342713)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306691"></a>

## UParticleModuleLocationPrimitiveSphere::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere.h, строка 38 · prototype

```
void UParticleModuleLocationPrimitiveSphere::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342715)

<a id="sym-1306692"></a>

## UParticleModuleLocationPrimitiveSphere::SpawnEx

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere.h, строка 49 · prototype

```
void UParticleModuleLocationPrimitiveSphere::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342714)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1306693"></a>

## UParticleModuleLocationPrimitiveSphere_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleLocationPrimitiveSphere_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1306694"></a>

## UParticleModuleLocationPrimitiveSphere_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveSphere_Seeded.h, строка 28 · prototype

```
void UParticleModuleLocationPrimitiveSphere_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342717)

<a id="sym-1306695"></a>

## UParticleModuleLocationPrimitiveTriangle::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveTriangle.h, строка 38 · prototype

```
void UParticleModuleLocationPrimitiveTriangle::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342694)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306696"></a>

## UParticleModuleLocationPrimitiveTriangle::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveTriangle.h, строка 42 · prototype

```
void UParticleModuleLocationPrimitiveTriangle::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342696)

<a id="sym-1306697"></a>

## UParticleModuleLocationPrimitiveTriangle::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveTriangle.h, строка 44 · prototype

```
void UParticleModuleLocationPrimitiveTriangle::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342695)

<a id="sym-1306698"></a>

## UParticleModuleLocationPrimitiveTriangle::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveTriangle.h, строка 48 · prototype

```
void UParticleModuleLocationPrimitiveTriangle::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342697)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306699"></a>

## UParticleModuleLocationPrimitiveTriangle::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveTriangle.h, строка 49 · prototype

```
void UParticleModuleLocationPrimitiveTriangle::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342699)

<a id="sym-1306700"></a>

## UParticleModuleLocationPrimitiveTriangle::SpawnEx

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationPrimitiveTriangle.h, строка 60 · prototype

```
void UParticleModuleLocationPrimitiveTriangle::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342698)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1306701"></a>

## FModuleLocationVertSurfaceInstancePayload::InitArrayProxies

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 49 · function

```
void FModuleLocationVertSurfaceInstancePayload::InitArrayProxies(int32 FixedArraySize)
```

AST · строки 49–61

```
53 Объявляет — const uint32 StructSize = sizeof(FModuleLocationVertSurfaceInstancePayload);
54 Записывает в ValidAssociatedBoneIndices значение TPreallocatedArrayProxy<int32>((uint8*)this + StructSize, FixedArraySize)
56 Объявляет — uint32 StructOffset = StructSize + (FixedArraySize * sizeof(int32));
57 Записывает в PrevFrameBonePositions значение TPreallocatedArrayProxy<FVector3f>((uint8*)this + StructOffset, FixedArraySize)
59 Записывает в StructOffset значение StructSize + (FixedArraySize * sizeof(int32)) + (FixedArraySize * sizeof(FVector3f))
60 Записывает в BoneVelocities значение TPreallocatedArrayProxy<FVector3f>((uint8*)this + StructOffset, FixedArraySize)
```

<a id="sym-1306702"></a>

## FModuleLocationVertSurfaceInstancePayload::MeshIsValid

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 63 · function

```
bool FModuleLocationVertSurfaceInstancePayload::MeshIsValid()
```

AST · строки 63–63

```
63 Возвращает SourceComponent.IsValid() && MeshMinLOD != INDEX_NONE
```

<a id="sym-1306703"></a>

## UParticleModuleLocationSkelVertSurface::PostLoad

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 161 · prototype

```
void UParticleModuleLocationSkelVertSurface::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342745)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1306704"></a>

## UParticleModuleLocationSkelVertSurface::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 163 · prototype

```
void UParticleModuleLocationSkelVertSurface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342746)

<a id="sym-1306705"></a>

## UParticleModuleLocationSkelVertSurface::Spawn

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 168 · prototype

```
void UParticleModuleLocationSkelVertSurface::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342747)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306706"></a>

## UParticleModuleLocationSkelVertSurface::Update

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 169 · prototype

```
void UParticleModuleLocationSkelVertSurface::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342748)

<a id="sym-1306707"></a>

## UParticleModuleLocationSkelVertSurface::FinalUpdate

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 170 · prototype

```
void UParticleModuleLocationSkelVertSurface::FinalUpdate(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342749)

<a id="sym-1306708"></a>

## UParticleModuleLocationSkelVertSurface::PrepPerInstanceBlock

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 171 · prototype

```
uint32 UParticleModuleLocationSkelVertSurface::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342750)

<a id="sym-1306709"></a>

## UParticleModuleLocationSkelVertSurface::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 172 · prototype

```
uint32 UParticleModuleLocationSkelVertSurface::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342752)

<a id="sym-1306710"></a>

## UParticleModuleLocationSkelVertSurface::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 173 · prototype

```
uint32 UParticleModuleLocationSkelVertSurface::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342753)

<a id="sym-1306711"></a>

## UParticleModuleLocationSkelVertSurface::TouchesMeshRotation

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 174 · function

```
bool UParticleModuleLocationSkelVertSurface::TouchesMeshRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-1306712"></a>

## UParticleModuleLocationSkelVertSurface::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 175 · prototype

```
void UParticleModuleLocationSkelVertSurface::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342754)

<a id="sym-1306713"></a>

## UParticleModuleLocationSkelVertSurface::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 176 · function

```
bool UParticleModuleLocationSkelVertSurface::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–179

```
178 Возвращает false
```

<a id="sym-1306714"></a>

## UParticleModuleLocationSkelVertSurface::GetNumberOfCustomMenuOptions

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 181 · prototype

```
int32 UParticleModuleLocationSkelVertSurface::GetNumberOfCustomMenuOptions() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342755)

<a id="sym-1306715"></a>

## UParticleModuleLocationSkelVertSurface::GetCustomMenuEntryDisplayString

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 182 · prototype

```
bool UParticleModuleLocationSkelVertSurface::GetCustomMenuEntryDisplayString(int32 InEntryIndex,FString & OutDisplayString) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342756)

<a id="sym-1306716"></a>

## UParticleModuleLocationSkelVertSurface::PerformCustomMenuEntry

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 183 · prototype

```
bool UParticleModuleLocationSkelVertSurface::PerformCustomMenuEntry(int32 InEntryIndex)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342757)

<a id="sym-1306717"></a>

## UParticleModuleLocationSkelVertSurface::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 184 · prototype

```
bool UParticleModuleLocationSkelVertSurface::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342758)

<a id="sym-1306718"></a>

## UParticleModuleLocationSkelVertSurface::GetSkeletalMeshComponentSource

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 195 · prototype

```
void UParticleModuleLocationSkelVertSurface::GetSkeletalMeshComponentSource(const FContext & Context,FModuleLocationVertSurfaceInstancePayload * InstancePayload)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342759)

Комментарий исходника

```
Retrieve the skeletal mesh component source to use for the current emitter instance.

@param	Owner						The particle emitter instance that is being setup
@param	Owner						The payload data that is being setup.
```

<a id="sym-1306719"></a>

## UParticleModuleLocationSkelVertSurface::GetParticleLocation

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 209 · prototype

```
bool UParticleModuleLocationSkelVertSurface::GetParticleLocation(const FContext & Context,FModuleLocationVertSurfaceInstancePayload * InstPayload,USkeletalMeshComponent * InSkelMeshComponent,int32 InPrimaryVertexIndex,FVector & OutPosition,FQuat & OutRotation,bool bSpawning=false)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342760)

Комментарий исходника

```
Retrieve the position for the given socket index.

@param	Owner					The particle emitter instance that is being setup
@param	InSkelMeshComponent		The skeletal mesh component to use as the source
@param	InPrimaryVertexIndex	The index of the only vertex (vert mode) or the first vertex (surface mode)
@param	OutPosition				The position for the particle location
@param	OutRotation				Optional orientation for the particle (mesh emitters)
 @param  bSpawning				When true and when using normal check on surfaces, will return false if the check fails.

@return	bool					true if successful, false if not
```

<a id="sym-1306720"></a>

## UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBone

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 221 · prototype

```
bool UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBone(FParticleEmitterInstance * Owner,FModuleLocationVertSurfaceInstancePayload * InstPayload,USkeletalMeshComponent * InSkelMeshComponent,int32 InVertexIndex,int32 * OutBoneIndex=NULL)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342761)

Комментарий исходника

```
Check to see if the vert is influenced by a bone on our approved list.

@param	Owner					The particle emitter instance that is being setup
@param	InSkelMeshComponent		The skeletal mesh component to use as the source
 @param  InVertexIndex			The vertex index of the vert to check.
 @param	OutBoneIndex			Optional return of matching bone index

 @return bool					true if it is influenced by an approved bone, false otherwise.
```

<a id="sym-1306721"></a>

## UParticleModuleLocationSkelVertSurface::UpdateBoneIndicesList

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 228 · prototype

```
void UParticleModuleLocationSkelVertSurface::UpdateBoneIndicesList(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342751)

Комментарий исходника

```
Updates the indices list with the bone index for each named bone in the editor exposed values.

@param	Owner		The FParticleEmitterInstance that 'owns' the particle.
```

<a id="sym-1306722"></a>

## UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBoneTyped

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationSkelVertSurface.h, строка 232 · prototype

```
bool UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBoneTyped(FSkeletalMeshLODRenderData & LODData,int32 LODIndex,const FSkelMeshRenderSection & Section,int32 VertIndex,USkeletalMeshComponent * InSkelMeshComponent,FModuleLocationVertSurfaceInstancePayload * InstancePayload,int32 * OutBoneIndex)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342762)

Комментарий исходника

```
Helper function for concrete types.
```

<a id="sym-1306723"></a>

## UParticleModuleLocationWorldOffset::SpawnEx

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationWorldOffset.h, строка 21 · prototype

```
void UParticleModuleLocationWorldOffset::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342670)

Комментарий исходника

```
Begin UParticleModuleLocation Interface
```

<a id="sym-1306724"></a>

## UParticleModuleLocationWorldOffset_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationWorldOffset_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleLocationWorldOffset_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1306725"></a>

## UParticleModuleLocationWorldOffset_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocationWorldOffset_Seeded.h, строка 28 · prototype

```
void UParticleModuleLocationWorldOffset_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342672)

<a id="sym-1306726"></a>

## UParticleModuleLocation_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleLocation_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1306727"></a>

## UParticleModuleLocation_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleLocation_Seeded.h, строка 28 · prototype

```
void UParticleModuleLocation_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342668)

<a id="sym-1306728"></a>

## UParticleModuleSourceMovement::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleSourceMovement.h, строка 28 · prototype

```
void UParticleModuleSourceMovement::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342319)

<a id="sym-1306729"></a>

## UParticleModuleSourceMovement::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleSourceMovement.h, строка 30 · prototype

```
void UParticleModuleSourceMovement::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342318)

<a id="sym-1306730"></a>

## UParticleModuleSourceMovement::FinalUpdate

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleSourceMovement.h, строка 34 · prototype

```
void UParticleModuleSourceMovement::FinalUpdate(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342320)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306731"></a>

## UParticleModuleSourceMovement::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleSourceMovement.h, строка 35 · prototype

```
bool UParticleModuleSourceMovement::CanTickInAnyThread()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342321)

<a id="sym-1306732"></a>

## UParticleModuleSourceMovement::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Location/ParticleModuleSourceMovement.h, строка 39 · prototype

```
void UParticleModuleSourceMovement::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342317)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306733"></a>

## UParticleModuleMaterialBase::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Material/ParticleModuleMaterialBase.h, строка 16 · function

```
bool UParticleModuleMaterialBase::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-1306734"></a>

## UParticleModuleMeshMaterial::Spawn

Source/Runtime/Engine/Classes/Particles/Material/ParticleModuleMeshMaterial.h, строка 24 · prototype

```
void UParticleModuleMeshMaterial::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342765)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306735"></a>

## UParticleModuleMeshMaterial::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Material/ParticleModuleMeshMaterial.h, строка 25 · prototype

```
uint32 UParticleModuleMeshMaterial::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342766)

<a id="sym-1306736"></a>

## UParticleModuleMeshMaterial::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Material/ParticleModuleMeshMaterial.h, строка 28 · prototype

```
bool UParticleModuleMeshMaterial::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342767)

<a id="sym-1306737"></a>

## UParticleModulePivotOffset::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Modules/Location/ParticleModulePivotOffset.h, строка 22 · prototype

```
void UParticleModulePivotOffset::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342570)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306738"></a>

## UParticleModulePivotOffset::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Modules/Location/ParticleModulePivotOffset.h, строка 25 · prototype

```
void UParticleModulePivotOffset::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342571)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1306739"></a>

## UParticleModulePivotOffset::CompileModule

Source/Runtime/Engine/Classes/Particles/Modules/Location/ParticleModulePivotOffset.h, строка 29 · prototype

```
void UParticleModulePivotOffset::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342572)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306740"></a>

## UParticleModulePivotOffset::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Modules/Location/ParticleModulePivotOffset.h, строка 33 · prototype

```
bool UParticleModulePivotOffset::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342573)

<a id="sym-1306741"></a>

## FOrbitOptions::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 34 · prototype

```
FOrbitOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306742"></a>

## FOrbitOptions::FOrbitOptions

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 56 · function

```
FOrbitOptions::FOrbitOptions()
```

AST · строки 56–61

```
57 Инициализирует — : bProcessDuringSpawn(true) , bProcessDuringUpdate(false) , bUseEmitterTime(false)
60 Пустое тело функции.
```

<a id="sym-1306743"></a>

## UParticleModuleOrbit::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 116 · prototype

```
void UParticleModuleOrbit::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342770)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306744"></a>

## UParticleModuleOrbit::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 120 · prototype

```
void UParticleModuleOrbit::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342773)

<a id="sym-1306745"></a>

## UParticleModuleOrbit::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 122 · prototype

```
void UParticleModuleOrbit::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342771)

<a id="sym-1306746"></a>

## UParticleModuleOrbit::CompileModule

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 126 · prototype

```
void UParticleModuleOrbit::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342772)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1306747"></a>

## UParticleModuleOrbit::Spawn

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 127 · prototype

```
void UParticleModuleOrbit::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342774)

<a id="sym-1306748"></a>

## UParticleModuleOrbit::Update

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 128 · prototype

```
void UParticleModuleOrbit::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342775)

<a id="sym-1306749"></a>

## UParticleModuleOrbit::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 129 · prototype

```
uint32 UParticleModuleOrbit::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342776)

<a id="sym-1306750"></a>

## UParticleModuleOrbit::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 130 · prototype

```
uint32 UParticleModuleOrbit::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342777)

<a id="sym-1306751"></a>

## UParticleModuleOrbit::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Orbit/ParticleModuleOrbit.h, строка 132 · prototype

```
bool UParticleModuleOrbit::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342778)

<a id="sym-1306752"></a>

## UParticleModuleOrientationAxisLock::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Orientation/ParticleModuleOrientationAxisLock.h, строка 65 · prototype

```
void UParticleModuleOrientationAxisLock::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342326)

<a id="sym-1306753"></a>

## UParticleModuleOrientationAxisLock::Spawn

Source/Runtime/Engine/Classes/Particles/Orientation/ParticleModuleOrientationAxisLock.h, строка 70 · prototype

```
void UParticleModuleOrientationAxisLock::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342324)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306754"></a>

## UParticleModuleOrientationAxisLock::Update

Source/Runtime/Engine/Classes/Particles/Orientation/ParticleModuleOrientationAxisLock.h, строка 71 · prototype

```
void UParticleModuleOrientationAxisLock::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342325)

<a id="sym-1306755"></a>

## UParticleModuleOrientationAxisLock::SetLockAxis

Source/Runtime/Engine/Classes/Particles/Orientation/ParticleModuleOrientationAxisLock.h, строка 75 · prototype

```
void UParticleModuleOrientationAxisLock::SetLockAxis(EParticleAxisLock eLockFlags)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342327)

Комментарий исходника

```
@todo document
```

<a id="sym-1306756"></a>

## UParticleModuleParameterBase::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterBase.h, строка 15 · function

```
bool UParticleModuleParameterBase::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-1306757"></a>

## FEmitterDynamicParameter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 50 · prototype

```
FEmitterDynamicParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306758"></a>

## FEmitterDynamicParameter::FEmitterDynamicParameter

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 77 · function

```
FEmitterDynamicParameter::FEmitterDynamicParameter()
```

AST · строки 77–83

```
78 Инициализирует — : bUseEmitterTime(false) , bSpawnTimeOnly(false) , ValueMethod(0) , bScaleVelocityByParamValue(false)
82 Пустое тело функции.
```

<a id="sym-1306759"></a>

## FEmitterDynamicParameter::FEmitterDynamicParameter

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 84 · function

```
FEmitterDynamicParameter::FEmitterDynamicParameter(FName InParamName,uint32 InUseEmitterTime,TEnumAsByte<enum EEmitterDynamicParameterValue> InValueMethod,UDistributionFloatConstant * InDistribution)
```

AST · строки 84–92

```
85 Инициализирует — : ParamName(InParamName) , bUseEmitterTime(InUseEmitterTime) , bSpawnTimeOnly(false) , ValueMethod(InValueMethod) , bScaleVelocityByParamValue(false)
91 Записывает в ParamValue.Distribution значение InDistribution
```

<a id="sym-1306760"></a>

## UParticleModuleParameterDynamic::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 113 · prototype

```
void UParticleModuleParameterDynamic::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342781)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306761"></a>

## UParticleModuleParameterDynamic::PostLoad

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 116 · prototype

```
void UParticleModuleParameterDynamic::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342785)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1306762"></a>

## UParticleModuleParameterDynamic::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 118 · prototype

```
void UParticleModuleParameterDynamic::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342792)

<a id="sym-1306763"></a>

## UParticleModuleParameterDynamic::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 120 · prototype

```
void UParticleModuleParameterDynamic::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342782)

<a id="sym-1306764"></a>

## UParticleModuleParameterDynamic::Spawn

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 124 · prototype

```
void UParticleModuleParameterDynamic::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342787)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306765"></a>

## UParticleModuleParameterDynamic::Update

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 125 · prototype

```
void UParticleModuleParameterDynamic::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342789)

<a id="sym-1306766"></a>

## UParticleModuleParameterDynamic::RequiredBytes

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 126 · prototype

```
uint32 UParticleModuleParameterDynamic::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342790)

<a id="sym-1306767"></a>

## UParticleModuleParameterDynamic::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 127 · prototype

```
void UParticleModuleParameterDynamic::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342791)

<a id="sym-1306768"></a>

## UParticleModuleParameterDynamic::GetCurveObjects

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 128 · prototype

```
void UParticleModuleParameterDynamic::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342793)

<a id="sym-1306769"></a>

## UParticleModuleParameterDynamic::WillGeneratedModuleBeIdentical

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 129 · function

```
bool UParticleModuleParameterDynamic::WillGeneratedModuleBeIdentical(UParticleLODLevel * SourceLODLevel,UParticleLODLevel * DestLODLevel,float Percentage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–134

```
133 Возвращает true
```

<a id="sym-1306770"></a>

## UParticleModuleParameterDynamic::GetParticleSysParamsUtilized

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 135 · prototype

```
void UParticleModuleParameterDynamic::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342794)

<a id="sym-1306771"></a>

## UParticleModuleParameterDynamic::GetParticleParametersUtilized

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 136 · prototype

```
void UParticleModuleParameterDynamic::GetParticleParametersUtilized(TArray<FString> & ParticleParameterList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342795)

<a id="sym-1306772"></a>

## UParticleModuleParameterDynamic::RefreshModule

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 137 · prototype

```
void UParticleModuleParameterDynamic::RefreshModule(UInterpCurveEdSetup * EdSetup,UParticleEmitter * InEmitter,int32 InLODLevel)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342797)

<a id="sym-1306773"></a>

## UParticleModuleParameterDynamic::SpawnEx

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 148 · prototype

```
void UParticleModuleParameterDynamic::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342788)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1306774"></a>

## UParticleModuleParameterDynamic::UpdateParameterNames

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 157 · prototype

```
void UParticleModuleParameterDynamic::UpdateParameterNames(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342796)

Комментарий исходника

```
Update the parameter names with the given material...

@param	InMaterialInterface	Pointer to the material interface
@param	bIsMeshEmitter		true if the emitter is a mesh emitter...
```

<a id="sym-1306775"></a>

## UParticleModuleParameterDynamic::GetParameterValue

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 170 · function

```
float UParticleModuleParameterDynamic::GetParameterValue(const FContext & Context,FEmitterDynamicParameter & InDynParams,FBaseParticle & Particle,FParticleEmitterInstance * Owner,struct FRandomStream * InRandomStream)
```

AST · строки 170–201

```
172 Объявляет — float ScaleValue = 1.0f;
173 Объявляет — float DistributionValue = 1.0f;
174 Выбор ветви — switch (InDynParams.ValueMethod)
176   Ветка EDPV_VelocityX
177     Записывает в ScaleValue значение Particle.Velocity.X
178     Выходит из ближайшего цикла или switch — break;
179   Ветка EDPV_VelocityY
180     Записывает в ScaleValue значение Particle.Velocity.Y
181     Выходит из ближайшего цикла или switch — break;
182   Ветка EDPV_VelocityZ
183     Записывает в ScaleValue значение Particle.Velocity.Z
184     Выходит из ближайшего цикла или switch — break;
185   Ветка EDPV_VelocityMag
186     Записывает в ScaleValue значение Particle.Velocity.Size()
187     Выходит из ближайшего цикла или switch — break;
188   Ветка default
191     Выходит из ближайшего цикла или switch — break;
194 Если ((InDynParams.bScaleVelocityByParamValue == true) || (InDynParams.ValueMethod == EDPV_UserSet))
196   Объявляет — float TimeValue = InDynParams.bUseEmitterTime ? Owner->EmitterTime : Particle.RelativeTime;
197   Записывает в DistributionValue значение InDynParams.ParamValue.GetValue(TimeValue, Context.GetDistributionData(), InRandomStream)
200 Возвращает DistributionValue * ScaleValue
```

<a id="sym-1306776"></a>

## UParticleModuleParameterDynamic::GetParameterValue_UserSet

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 213 · function

```
float UParticleModuleParameterDynamic::GetParameterValue_UserSet(const FContext & Context,FEmitterDynamicParameter & InDynParams,FBaseParticle & Particle,FParticleEmitterInstance * Owner,struct FRandomStream * InRandomStream)
```

AST · строки 213–216

```
215 Возвращает InDynParams.ParamValue.GetValue(InDynParams.bUseEmitterTime ? Owner->EmitterTime : Particle.RelativeTime, Context.GetDistributionData(), InRandomStream)
```

<a id="sym-1306777"></a>

## UParticleModuleParameterDynamic::UpdateUsageFlags

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 221 · prototype

```
void UParticleModuleParameterDynamic::UpdateUsageFlags()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342798)

Комментарий исходника

```
Set the UpdatesFlags and bUsesVelocity
```

<a id="sym-1306778"></a>

## UParticleModuleParameterDynamic::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic.h, строка 223 · prototype

```
bool UParticleModuleParameterDynamic::CanTickInAnyThread()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342786)

<a id="sym-1306779"></a>

## UParticleModuleParameterDynamic_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic_Seeded.h, строка 22 · function

```
FParticleRandomSeedInfo * UParticleModuleParameterDynamic_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 22–25

```
24 Возвращает &RandomSeedInfo
```

<a id="sym-1306780"></a>

## UParticleModuleParameterDynamic_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Parameter/ParticleModuleParameterDynamic_Seeded.h, строка 26 · prototype

```
void UParticleModuleParameterDynamic_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342800)

<a id="sym-1306781"></a>

## FParticleBurst::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 66 · prototype

```
FParticleBurst::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306782"></a>

## FParticleBurst::FParticleBurst

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 82 · function

```
FParticleBurst::FParticleBurst()
```

AST · строки 82–87

```
83 Инициализирует — : Count(0) , CountLow(-1) // Disabled by default... , Time(0.0f)
86 Пустое тело функции.
```

<a id="sym-1306783"></a>

## UParticleEmitter::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 246 · prototype

```
void UParticleEmitter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341786)

<a id="sym-1306784"></a>

## UParticleEmitter::UpdateDetailModeDisplayString

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 252 · function

```
void UParticleEmitter::UpdateDetailModeDisplayString()
```

AST · строки 252–259

```
254 Записывает в DetailModeDisplay значение ""
255 Обновляет DetailModeDisplay операцией += с DetailModeBitmask & (1 << EParticleDetailMode::PDM_Low) ? "Low, " : ""
256 Обновляет DetailModeDisplay операцией += с DetailModeBitmask & (1 << EParticleDetailMode::PDM_Medium) ? "Medium, " : ""
257 Обновляет DetailModeDisplay операцией += с DetailModeBitmask & (1 << EParticleDetailMode::PDM_High) ? "High, " : ""
258 Обновляет DetailModeDisplay операцией += с DetailModeBitmask & (1 << EParticleDetailMode::PDM_Epic) ? "Epic" : ""
```

<a id="sym-1306785"></a>

## UParticleEmitter::Serialize

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 261 · prototype

```
void UParticleEmitter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341784)

<a id="sym-1306786"></a>

## UParticleEmitter::PostLoad

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 262 · prototype

```
void UParticleEmitter::PostLoad()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341785)

<a id="sym-1306787"></a>

## UParticleEmitter::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 263 · prototype

```
bool UParticleEmitter::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341783)

<a id="sym-1306788"></a>

## UParticleEmitter::CreateInstance

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 267 · prototype

```
FParticleEmitterInstance * UParticleEmitter::CreateInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341780)

Комментарий исходника

```
@todo document
```

<a id="sym-1306789"></a>

## UParticleEmitter::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 270 · function

```
void UParticleEmitter::SetToSensibleDefaults()
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1306790"></a>

## UParticleEmitter::UpdateModuleLists

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 273 · prototype

```
void UParticleEmitter::UpdateModuleLists()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341781)

Комментарий исходника

```
@todo document
```

<a id="sym-1306791"></a>

## UParticleEmitter::SetEmitterName

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 276 · prototype

```
void UParticleEmitter::SetEmitterName(FName Name)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341787)

Комментарий исходника

```
@todo document
```

<a id="sym-1306792"></a>

## UParticleEmitter::GetEmitterName

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 279 · prototype

```
FName & UParticleEmitter::GetEmitterName()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341788)

Комментарий исходника

```
@todo document
```

<a id="sym-1306793"></a>

## UParticleEmitter::SetLODCount

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 282 · prototype

```
void UParticleEmitter::SetLODCount(int32 LODCount)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341789)

Комментарий исходника

```
@todo document
```

<a id="sym-1306794"></a>

## UParticleEmitter::AddEmitterCurvesToEditor

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 286 · prototype

```
void UParticleEmitter::AddEmitterCurvesToEditor(UInterpCurveEdSetup * EdSetup)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341790)

Комментарий исходника

```
For Cascade
@todo document
```

<a id="sym-1306795"></a>

## UParticleEmitter::RemoveEmitterCurvesFromEditor

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 289 · prototype

```
void UParticleEmitter::RemoveEmitterCurvesFromEditor(UInterpCurveEdSetup * EdSetup)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341791)

Комментарий исходника

```
@todo document
```

<a id="sym-1306796"></a>

## UParticleEmitter::ChangeEditorColor

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 292 · prototype

```
void UParticleEmitter::ChangeEditorColor(FColor & Color,UInterpCurveEdSetup * EdSetup)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341792)

Комментарий исходника

```
@todo document
```

<a id="sym-1306797"></a>

## UParticleEmitter::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 295 · prototype

```
void UParticleEmitter::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341793)

Комментарий исходника

```
@todo document
```

<a id="sym-1306798"></a>

## UParticleEmitter::CreateLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 304 · prototype

```
int32 UParticleEmitter::CreateLODLevel(int32 LODLevel,bool bGenerateModuleData=true)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341794)

Комментарий исходника

```
CreateLODLevel
Creates the given LOD level.
Intended for editor-time usage.
Assumes that the given LODLevel will be in the [0..100] range.

@return The index of the created LOD level
```

<a id="sym-1306799"></a>

## UParticleEmitter::IsLODLevelValid

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 314 · prototype

```
bool UParticleEmitter::IsLODLevelValid(int32 LODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341795)

Комментарий исходника

```
IsLODLevelValid
Returns true if the given LODLevel is one of the array entries.
Intended for editor-time usage.
Assumes that the given LODLevel will be in the [0..(NumLODLevels - 1)] range.

@return false if the requested LODLevel is not valid.
		true if the requested LODLevel is valid.
```

<a id="sym-1306800"></a>

## UParticleEmitter::GetCurrentLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 323 · prototype

```
UParticleLODLevel * UParticleEmitter::GetCurrentLODLevel(FParticleEmitterInstance * Instance)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341796)

Комментарий исходника

```
GetCurrentLODLevel
Returns the currently set LODLevel. Intended for game-time usage.
Assumes that the given LODLevel will be in the [0..# LOD levels] range.

@return NULL if the requested LODLevel is not valid.
		The pointer to the requested UParticleLODLevel if valid.
```

<a id="sym-1306801"></a>

## UParticleEmitter::EditorUpdateCurrentLOD

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 330 · prototype

```
void UParticleEmitter::EditorUpdateCurrentLOD(FParticleEmitterInstance * Instance)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341797)

Комментарий исходника

```
This will update the LOD of the particle in the editor.

@see GetCurrentLODLevel(FParticleEmitterInstance* Instance)
```

<a id="sym-1306802"></a>

## UParticleEmitter::GetLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 341 · prototype

```
UParticleLODLevel * UParticleEmitter::GetLODLevel(int32 LODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341798)

Комментарий исходника

```
GetLODLevel
Returns the given LODLevel. Intended for game-time usage.
Assumes that the given LODLevel will be in the [0..# LOD levels] range.

@param	LODLevel - the requested LOD level in the range [0..# LOD levels].

@return NULL if the requested LODLevel is not valid.
		The pointer to the requested UParticleLODLevel if valid.
```

<a id="sym-1306803"></a>

## UParticleEmitter::AutogenerateLowestLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 350 · prototype

```
bool UParticleEmitter::AutogenerateLowestLODLevel(bool bDuplicateHighest=false)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341799)

Комментарий исходника

```
Autogenerate the lowest LOD level...

@param	bDuplicateHighest	If true, make the level an exact copy of the highest

@return	bool				true if successful, false if not.
```

<a id="sym-1306804"></a>

## UParticleEmitter::CalculateMaxActiveParticleCount

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 360 · prototype

```
bool UParticleEmitter::CalculateMaxActiveParticleCount()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341800)

Комментарий исходника

```
CalculateMaxActiveParticleCount
Determine the maximum active particles that could occur with this emitter.
This is to avoid reallocation during the life of the emitter.

@return	true	if the number was determined
		false	if the number could not be determined
```

<a id="sym-1306805"></a>

## UParticleEmitter::GetParametersUtilized

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 368 · prototype

```
void UParticleEmitter::GetParametersUtilized(TArray<FString> & ParticleSysParamList,TArray<FString> & ParticleParameterList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341801)

Комментарий исходника

```
Retrieve the parameters associated with this particle system.

@param	ParticleSysParamList	The list of FParticleSysParams used in the system
@param	ParticleParameterList	The list of ParticleParameter distributions used in the system
```

<a id="sym-1306806"></a>

## UParticleEmitter::Build

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 374 · prototype

```
void UParticleEmitter::Build()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341802)

Комментарий исходника

```
Builds data needed for simulation by the emitter from all modules.
```

<a id="sym-1306807"></a>

## UParticleEmitter::CacheEmitterModuleInfo

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 377 · prototype

```
void UParticleEmitter::CacheEmitterModuleInfo()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341803)

Комментарий исходника

```
Pre-calculate data size/offset and other info from modules in this Emitter
```

<a id="sym-1306808"></a>

## UParticleEmitter::GetQualityLevelSpawnRateMult

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 382 · prototype

```
float UParticleEmitter::GetQualityLevelSpawnRateMult()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341804)

Комментарий исходника

```
Calculate spawn rate multiplier based on global effects quality level and emitter's quality scale
```

<a id="sym-1306809"></a>

## UParticleEmitter::HasAnyEnabledLODs

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 385 · prototype

```
bool UParticleEmitter::HasAnyEnabledLODs() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341805)

Комментарий исходника

```
Returns true if the is emitter has any enabled LODs, false otherwise.
```

<a id="sym-1306810"></a>

## UParticleEmitter::STAT

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 389 · function

```
mutable TStatId StatID; UParticleEmitter::STAT(mutable TStatId StatIDRT;)
```

Границы Ctags · строки 389–409

```
397 Ветка препроцессора — #if STATS
399   Если (bForDeferredUse || FThreadStats::IsCollectingData(GET_STATID(STAT_EmittersStatGroupTester)))
401     Если (!StatID.IsValidStat())
403       Вызывает CreateStatID()
405     Возвращает StatID
408 Возвращает TStatId()
```

<a id="sym-1306811"></a>

## UParticleEmitter::GetStatIDRT

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 411 · function

```
TStatId UParticleEmitter::GetStatIDRT(bool bForDeferredUse=false) const
```

AST · строки 411–425

```
413 Ветка препроцессора — #if STATS
415   Если (bForDeferredUse || FThreadStats::IsCollectingData(GET_STATID(STAT_EmittersRTStatGroupTester)))
417     Если (!StatIDRT.IsValidStat())
419       Вызывает CreateStatID()
421     Возвращает StatIDRT
424 Возвращает TStatId()
```

<a id="sym-1306812"></a>

## UParticleEmitter::CreateStatID

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 430 · prototype

```
void UParticleEmitter::CreateStatID() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341808)

<a id="sym-1306813"></a>

## UParticleEmitter::IsSignificant

Source/Runtime/Engine/Classes/Particles/ParticleEmitter.h, строка 434 · prototype

```
bool UParticleEmitter::IsSignificant(EParticleSignificanceLevel RequiredSignificance)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341809)

Комментарий исходника

```
Returns if this emitter is considered significant for the passed requirement.
```

<a id="sym-1306814"></a>

## AParticleEventManager::EndPlay

Source/Runtime/Engine/Classes/Particles/ParticleEventManager.h, строка 18 · prototype

```
void AParticleEventManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342006)

<a id="sym-1306815"></a>

## AParticleEventManager::HandleParticleSpawnEvents

Source/Runtime/Engine/Classes/Particles/ParticleEventManager.h, строка 20 · prototype

```
void AParticleEventManager::HandleParticleSpawnEvents(UParticleSystemComponent * Component,const TArray<FParticleEventSpawnData> & SpawnEvents)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342007)

<a id="sym-1306816"></a>

## AParticleEventManager::HandleParticleDeathEvents

Source/Runtime/Engine/Classes/Particles/ParticleEventManager.h, строка 21 · prototype

```
void AParticleEventManager::HandleParticleDeathEvents(UParticleSystemComponent * Component,const TArray<FParticleEventDeathData> & DeathEvents)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342008)

<a id="sym-1306817"></a>

## AParticleEventManager::HandleParticleCollisionEvents

Source/Runtime/Engine/Classes/Particles/ParticleEventManager.h, строка 22 · prototype

```
void AParticleEventManager::HandleParticleCollisionEvents(UParticleSystemComponent * Component,const TArray<FParticleEventCollideData> & CollisionEvents)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342009)

<a id="sym-1306818"></a>

## AParticleEventManager::HandleParticleBurstEvents

Source/Runtime/Engine/Classes/Particles/ParticleEventManager.h, строка 23 · prototype

```
void AParticleEventManager::HandleParticleBurstEvents(UParticleSystemComponent * Component,const TArray<FParticleEventBurstData> & BurstEvents)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342010)

<a id="sym-1306819"></a>

## UParticleLODLevel::PostLoad

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 83 · prototype

```
void UParticleLODLevel::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342264)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1306820"></a>

## UParticleLODLevel::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 84 · prototype

```
bool UParticleLODLevel::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342263)

<a id="sym-1306821"></a>

## UParticleLODLevel::UpdateModuleLists

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 88 · prototype

```
void UParticleLODLevel::UpdateModuleLists()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342265)

Комментарий исходника

```
@todo document
```

<a id="sym-1306822"></a>

## UParticleLODLevel::GenerateFromLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 91 · prototype

```
bool UParticleLODLevel::GenerateFromLODLevel(UParticleLODLevel * SourceLODLevel,float Percentage,bool bGenerateModuleData=true)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342266)

Комментарий исходника

```
@todo document
```

<a id="sym-1306823"></a>

## UParticleLODLevel::CalculateMaxActiveParticleCount

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 100 · prototype

```
int32 UParticleLODLevel::CalculateMaxActiveParticleCount()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342267)

Комментарий исходника

```
CalculateMaxActiveParticleCount
Determine the maximum active particles that could occur with this emitter.
This is to avoid reallocation during the life of the emitter.

@return		The maximum active particle count for the LOD level.
```

<a id="sym-1306824"></a>

## UParticleLODLevel::ConvertToSpawnModule

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 103 · prototype

```
void UParticleLODLevel::ConvertToSpawnModule()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342268)

Комментарий исходника

```
Update to the new SpawnModule method
```

<a id="sym-1306825"></a>

## UParticleLODLevel::GetModuleIndex

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 106 · prototype

```
int32 UParticleLODLevel::GetModuleIndex(UParticleModule * InModule)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342269)

Комментарий исходника

```
@return the index of the given module if it is contained in the LOD level
```

<a id="sym-1306826"></a>

## UParticleLODLevel::GetModuleAtIndex

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 109 · prototype

```
UParticleModule * UParticleLODLevel::GetModuleAtIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342270)

Комментарий исходника

```
@return the module at the given index if it is contained in the LOD level
```

<a id="sym-1306827"></a>

## UParticleLODLevel::SetLevelIndex

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 117 · prototype

```
void UParticleLODLevel::SetLevelIndex(int32 InLevelIndex)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342271)

Комментарий исходника

```
Sets the LOD 'Level' to the given value, properly updating the modules LOD validity settings.
This function assumes that any error-checking of values was done by the caller!
It also assumes that when inserting an LOD level, indices will be shifted from lowest to highest...
When removing one, the will go from highest to lowest.
```

<a id="sym-1306828"></a>

## UParticleLODLevel::AddCurvesToEditor

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 120 · prototype

```
void UParticleLODLevel::AddCurvesToEditor(UInterpCurveEdSetup * EdSetup)
```

Комментарий исходника

```
For Cascade
```

<a id="sym-1306829"></a>

## UParticleLODLevel::RemoveCurvesFromEditor

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 121 · prototype

```
void UParticleLODLevel::RemoveCurvesFromEditor(UInterpCurveEdSetup * EdSetup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1306830"></a>

## UParticleLODLevel::ChangeEditorColor

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 122 · prototype

```
void UParticleLODLevel::ChangeEditorColor(FColor & Color,UInterpCurveEdSetup * EdSetup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1306831"></a>

## UParticleLODLevel::IsModuleEditable

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 131 · prototype

```
bool UParticleLODLevel::IsModuleEditable(UParticleModule * InModule)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342272)

Комментарий исходника

```
Return true if the given module is editable for this LOD level.

@param	InModule	The module of interest.
@return	true		If it is editable for this LOD level.
		false		If it is not.
```

<a id="sym-1306832"></a>

## UParticleLODLevel::CompileModules

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 137 · prototype

```
void UParticleLODLevel::CompileModules(struct FParticleEmitterBuildInfo & EmitterBuildInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342262)

Комментарий исходника

```
Compiles all modules for this LOD level.
@param EmitterBuildInfo - Where to store emitter information.
```

<a id="sym-1306833"></a>

## UParticleLODLevel::GetUsedMaterials

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 145 · prototype

```
void UParticleLODLevel::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,const TArray<struct FNamedEmitterMaterial> & NamedMaterialSlots,const TArray<UMaterialInterface * > & EmitterMaterials) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342273)

Комментарий исходника

```
Append all used materials to the material list.
@param OutMaterials - the material list.
@param Slots - the material slot names
@param EmitterMaterials - the material slot materials.
```

<a id="sym-1306834"></a>

## UParticleLODLevel::GetStreamingMeshInfo

Source/Runtime/Engine/Classes/Particles/ParticleLODLevel.h, строка 152 · prototype

```
void UParticleLODLevel::GetStreamingMeshInfo(const FBoxSphereBounds & Bounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342274)

Комментарий исходника

```
Appends information on streaming meshes
@param Bounds - the bounds of the parent particle system component
@param OutStreamingRenderAssets - where the streaming mesh information will be added
```

<a id="sym-1306835"></a>

## FParticleCurvePair::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 70 · prototype

```
FParticleCurvePair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306836"></a>

## FParticleCurvePair::FParticleCurvePair

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 79 · function

```
FParticleCurvePair::FParticleCurvePair()
```

AST · строки 79–82

```
80 Инициализирует — : CurveObject(NULL)
81 Пустое тело функции.
```

<a id="sym-1306837"></a>

## FParticleRandomSeedInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 89 · prototype

```
FParticleRandomSeedInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1306838"></a>

## FParticleRandomSeedInfo::FParticleRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 133 · function

```
FParticleRandomSeedInfo::FParticleRandomSeedInfo()
```

AST · строки 133–139

```
134 Инициализирует — : bGetSeedFromInstance(false) , bInstanceSeedIsIndex(false) , bResetSeedOnEmitterLooping(true) , bRandomlySelectSeedArray(false)
138 Пустое тело функции.
```

<a id="sym-1306839"></a>

## FParticleRandomSeedInfo::GetInstancePayloadSize

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 140 · function

```
int32 FParticleRandomSeedInfo::GetInstancePayloadSize() const
```

AST · строки 140–143

```
142 Возвращает ((RandomSeeds.Num() > 0) ? sizeof(FParticleRandomSeedInstancePayload) : 0)
```

<a id="sym-1306840"></a>

## UParticleModule::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 224 · prototype

```
bool UParticleModule::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342280)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1306841"></a>

## UParticleModule::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 226 · prototype

```
void UParticleModule::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342281)

<a id="sym-1306842"></a>

## UParticleModule::CompileModule

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 234 · prototype

```
void UParticleModule::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342282)

Комментарий исходника

```
Called once to compile the effects of this module on runtime simulation.
@param EmitterInfo - Information needed for runtime simulation.
```

<a id="sym-1306843"></a>

## UParticleModule::FContext::GetTransform

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 239 · prototype

```
const FTransform & UParticleModule::FContext::GetTransform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1306844"></a>

## UParticleModule::FContext::GetDistributionData

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 240 · prototype

```
UObject * UParticleModule::FContext::GetDistributionData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1306845"></a>

## UParticleModule::FContext::GetTemplateName

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 241 · prototype

```
FString UParticleModule::FContext::GetTemplateName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1306846"></a>

## UParticleModule::FContext::GetInstanceName

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 242 · prototype

```
FString UParticleModule::FContext::GetInstanceName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1306847"></a>

## UParticleModule::FContext::FContext

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 243 · function

```
UParticleModule::FContext::FContext(FParticleEmitterInstance & Ow)
```

AST · строки 243–243

```
243 Инициализирует — : Owner(Ow)
243 Пустое тело функции.
```

<a id="sym-1306848"></a>

## UParticleModule::FSpawnContext::FSpawnContext

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 258 · function

```
UParticleModule::FSpawnContext::FSpawnContext(FParticleEmitterInstance & Ow,int32 Of,float St,FBaseParticle * Pb)
```

AST · строки 258–258

```
258 Инициализирует — : FContext(Ow), Offset(Of), SpawnTime(St), ParticleBase(Pb)
258 Пустое тело функции.
```

<a id="sym-1306849"></a>

## UParticleModule::Spawn

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 260 · prototype

```
void UParticleModule::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342283)

<a id="sym-1306850"></a>

## UParticleModule::FUpdateContext::FUpdateContext

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 273 · function

```
UParticleModule::FUpdateContext::FUpdateContext(FParticleEmitterInstance & Ow,int32 Of,float Dt)
```

AST · строки 273–273

```
273 Инициализирует — : FContext(Ow), Offset(Of), DeltaTime(Dt)
273 Пустое тело функции.
```

<a id="sym-1306851"></a>

## UParticleModule::Update

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 275 · prototype

```
void UParticleModule::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342284)

<a id="sym-1306852"></a>

## UParticleModule::FinalUpdate

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 284 · prototype

```
void UParticleModule::FinalUpdate(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342285)

Комментарий исходника

```
Called on an emitter when all other update operations have taken place
INCLUDING bounding box cacluations!

@param	Owner		The FParticleEmitterInstance that 'owns' the particle.
@param	Offset		The modules offset into the data payload of the particle.
@param	DeltaTime	The time since the last update.
```

<a id="sym-1306853"></a>

## UParticleModule::RequiredBytes

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 293 · prototype

```
uint32 UParticleModule::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342286)

Комментарий исходника

```
Returns the number of bytes that the module requires in the particle payload block.

@param	TypeData	The UParticleModuleTypeDataBase for the emitter that contains this module

@return	uint32		The number of bytes the module needs per particle.
```

<a id="sym-1306854"></a>

## UParticleModule::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 299 · prototype

```
uint32 UParticleModule::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342287)

Комментарий исходника

```
Returns the number of bytes the module requires in the emitters 'per-instance' data block.

@return uint32		The number of bytes the module needs per emitter instance.
```

<a id="sym-1306855"></a>

## UParticleModule::PrepPerInstanceBlock

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 307 · prototype

```
uint32 UParticleModule::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342288)

Комментарий исходника

```
Allows the module to prep its 'per-instance' data block.

@param	Owner		The FParticleEmitterInstance that 'owns' the particle.
@param	InstData	Pointer to the data block for this module.
```

<a id="sym-1306856"></a>

## UParticleModule::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 316 · prototype

```
void UParticleModule::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342289)

Комментарий исходника

```
Called when the module is created, this function allows for setting values that make
sense for the type of emitter they are being used in.

@param	Owner			The UParticleEmitter that the module is being added to.
```

<a id="sym-1306857"></a>

## UParticleModule::GetCurveObjects

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 323 · prototype

```
void UParticleModule::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342290)

Комментарий исходника

```
Fill an array with each Object property that fulfills the FCurveEdInterface interface.

@param	OutCurve	The array that should be filled in.
```

<a id="sym-1306858"></a>

## UParticleModule::AddModuleCurvesToEditor

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 332 · prototype

```
bool UParticleModule::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342291)

Комментарий исходника

```
Add all curve-editable Objects within this module to the curve editor.

@param	EdSetup		The CurveEd setup to use for adding curved.
@param	OutCurveEntries	The curves which are for this graph node

@return	true, if new curves were added to the graph, otherwise they were already present
```

<a id="sym-1306859"></a>

## UParticleModule::RemoveModuleCurvesFromEditor

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 338 · prototype

```
void UParticleModule::RemoveModuleCurvesFromEditor(UInterpCurveEdSetup * EdSetup)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342292)

Комментарий исходника

```
Remove all curve-editable Objects within this module from the curve editor.

@param	EdSetup		The CurveEd setup to remove the curve from.
```

<a id="sym-1306860"></a>

## UParticleModule::ModuleHasCurves

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 344 · prototype

```
bool UParticleModule::ModuleHasCurves()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342293)

Комментарий исходника

```
Does the module contain curves?

@return	bool		true if it does, false if not.
```

<a id="sym-1306861"></a>

## UParticleModule::IsDisplayedInCurveEd

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 352 · prototype

```
bool UParticleModule::IsDisplayedInCurveEd(UInterpCurveEdSetup * EdSetup)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342294)

Комментарий исходника

```
Are the modules curves displayed in the curve editor?

@param	EdSetup		The CurveEd setup to check.

@return	bool		true if they are, false if not.
```

<a id="sym-1306862"></a>

## UParticleModule::ChangeEditorColor

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 359 · prototype

```
void UParticleModule::ChangeEditorColor(FColor & Color,UInterpCurveEdSetup * EdSetup)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342295)

Комментарий исходника

```
Helper function for updating the curve editor when the module editor color changes.

@param	Color		The new color the module is using.
@param	EdSetup		The CurveEd setup for the module.
```

<a id="sym-1306863"></a>

## UParticleModule::FPreviewContext::FPreviewContext

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 372 · function

```
UParticleModule::FPreviewContext::FPreviewContext(FParticleEmitterInstance & Ow,const FSceneView * Vi,FPrimitiveDrawInterface * Pd)
```

AST · строки 372–372

```
372 Инициализирует — : FContext(Ow), View(Vi), PDI(Pd)
372 Пустое тело функции.
```

<a id="sym-1306864"></a>

## UParticleModule::Render3DPreview

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 374 · function

```
void UParticleModule::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 374–374

```
374 Пустое тело функции.
```

<a id="sym-1306865"></a>

## UParticleModule::GetModuleType

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 381 · function

```
EModuleType UParticleModule::GetModuleType() const
```

AST · строки 381–381

```
381 Возвращает EPMT_General
```

<a id="sym-1306866"></a>

## UParticleModule::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 389 · prototype

```
void UParticleModule::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342296)

Комментарий исходника

```
Helper function used by the editor to auto-populate a placed AEmitter with any
instance parameters that are utilized.

@param	PSysComp		The particle system component to be populated.
```

<a id="sym-1306867"></a>

## UParticleModule::GenerateLODModuleValues

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 402 · prototype

```
bool UParticleModule::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342297)

Комментарий исходника

```
Helper function used by the editor to auto-generate LOD values from a source module
and a percentage value used to scale its values.

@param	SourceModule		The module to use as the source for values
@param	Percentage			The percentage of the source values to set
@param	LODLevel			The LOD level being generated

@return	true	if successful
		false	if failed
```

<a id="sym-1306868"></a>

## UParticleModule::ConvertFloatDistribution

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 413 · prototype

```
bool UParticleModule::ConvertFloatDistribution(UDistributionFloat * FloatDist,UDistributionFloat * SourceFloatDist,float Percentage)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342298)

Комментарий исходника

```
Store the given percentage of the SourceFloat distribution in the FloatDist

@param	FloatDist			The distribution to put the result into.
@param	SourceFloatDist		The distribution of use as the source.
@param	Percentage			The percentage of the source value to use [0..100]

@return	bool				true if successful, false if not.
```

<a id="sym-1306869"></a>

## UParticleModule::ConvertVectorDistribution

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 423 · prototype

```
bool UParticleModule::ConvertVectorDistribution(UDistributionVector * VectorDist,UDistributionVector * SourceVectorDist,float Percentage)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342299)

Комментарий исходника

```
Store the given percentage of the SourceVector distribution in the VectorDist

@param	VectorDist			The distribution to put the result into.
@param	SourceVectorDist	The distribution of use as the source.
@param	Percentage			The percentage of the source value to use [0..100]

@return	bool				true if successful, false if not.
```

<a id="sym-1306870"></a>

## UParticleModule::IsSizeMultiplyLife

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 430 · function

```
bool UParticleModule::IsSizeMultiplyLife()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 430–430

```
430 Возвращает false
```

<a id="sym-1306871"></a>

## UParticleModule::SupportsRandomSeed

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 437 · function

```
bool UParticleModule::SupportsRandomSeed() const
```

AST · строки 437–440

```
439 Возвращает bSupportsRandomSeed
```

<a id="sym-1306872"></a>

## UParticleModule::RequiresLoopingNotification

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 447 · function

```
bool UParticleModule::RequiresLoopingNotification() const
```

AST · строки 447–450

```
449 Возвращает bRequiresLoopingNotification
```

<a id="sym-1306873"></a>

## UParticleModule::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 457 · function

```
void UParticleModule::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 457–459

```
458 Пустое тело функции.
```

<a id="sym-1306874"></a>

## UParticleModule::GenerateLODModule

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 471 · prototype

```
UParticleModule * UParticleModule::GenerateLODModule(UParticleLODLevel * SourceLODLevel,UParticleLODLevel * DestLODLevel,float Percentage,bool bGenerateModuleData,bool bForceModuleConstruction=false)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342300)

Комментарий исходника

```
Generates a new module for LOD levels, setting the values appropriately.
Note that the module returned could simply be the module it was called on.

@param	SourceLODLevel		The source LODLevel
@param	DestLODLevel		The destination LODLevel
@param	Percentage			The percentage value that should be used when setting values

@return	UParticleModule*	The generated module, or this if percentage == 100.
```

<a id="sym-1306875"></a>

## UParticleModule::WillGeneratedModuleBeIdentical

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 485 · function

```
bool UParticleModule::WillGeneratedModuleBeIdentical(UParticleLODLevel * SourceLODLevel,UParticleLODLevel * DestLODLevel,float Percentage)
```

AST · строки 485–496

```
490 Если (Percentage != 100.0f)
492   Возвращает LODDuplicate
495 Возвращает true
```

<a id="sym-1306876"></a>

## UParticleModule::IsUsedInLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 505 · prototype

```
bool UParticleModule::IsUsedInLODLevel(int32 SourceLODIndex) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342301)

Комментарий исходника

```
Returns true if the module validiy flags indicate this module is used in the given LOD level.

@param	SourceLODIndex		The index of the source LODLevel

@return	bool				true if the generated module is used, false if not.
```

<a id="sym-1306877"></a>

## UParticleModule::GetParticleSysParamsUtilized

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 512 · prototype

```
void UParticleModule::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342302)

Комментарий исходника

```
Retrieve the ParticleSysParams associated with this module.

@param	ParticleSysParamList	The list of FParticleSysParams to add to
```

<a id="sym-1306878"></a>

## UParticleModule::GetParticleParametersUtilized

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 519 · prototype

```
void UParticleModule::GetParticleParametersUtilized(TArray<FString> & ParticleParameterList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342303)

Комментарий исходника

```
Retrieve the distributions that use ParticleParameters in this module.

@param	ParticleParameterList	The list of ParticleParameter distributions to add to
```

<a id="sym-1306879"></a>

## UParticleModule::RefreshModule

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 524 · function

```
void UParticleModule::RefreshModule(UInterpCurveEdSetup * EdSetup,UParticleEmitter * InEmitter,int32 InLODLevel)
```

AST · строки 524–524

```
524 Пустое тело функции.
```

<a id="sym-1306880"></a>

## UParticleModule::TouchesMeshRotation

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 530 · function

```
bool UParticleModule::TouchesMeshRotation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 530–530

```
530 Возвращает false
```

<a id="sym-1306881"></a>

## UParticleModule::PrepRandomSeedInstancePayload

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 541 · prototype

```
uint32 UParticleModule::PrepRandomSeedInstancePayload(FParticleEmitterInstance * Owner,FParticleRandomSeedInstancePayload * InRandSeedPayload,const FParticleRandomSeedInfo & InRandSeedInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342304)

Комментарий исходника

```
Prepare a random seed instance payload...

@param	Owner					The emitter instance that owns this module
@param	InRandSeedPayload		The random seed instance payload to initialize
@param	InRandSeedInfo			The random seed info of the module

@return	uint32					0xffffffff is failed
```

<a id="sym-1306882"></a>

## UParticleModule::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 548 · function

```
FParticleRandomSeedInfo * UParticleModule::GetRandomSeedInfo()
```

AST · строки 548–551

```
550 Возвращает NULL
```

<a id="sym-1306883"></a>

## UParticleModule::SetRandomSeedEntry

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 561 · prototype

```
bool UParticleModule::SetRandomSeedEntry(int32 InIndex,int32 InRandomSeed)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342305)

Комментарий исходника

```
Set the random seed info entry at the given index to the given seed

@param	InIndex			The index of the entry to set
@param	InRandomSeed	The seed to set the entry to

@return	bool			true if successful; false if not (not found, etc.)
```

<a id="sym-1306884"></a>

## UParticleModule::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 564 · function

```
bool UParticleModule::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 564–567

```
566 Возвращает true
```

<a id="sym-1306885"></a>

## UParticleModule::IsUsedInGPUEmitter

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 570 · prototype

```
bool UParticleModule::IsUsedInGPUEmitter() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342306)

Комментарий исходника

```
Returns whether this module is used in any GPU emitters.
```

<a id="sym-1306886"></a>

## UParticleModule::GetRandomStream

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 579 · prototype

```
FRandomStream & UParticleModule::GetRandomStream(const FContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342307)

Комментарий исходника

```
Retreive the random stream that should be used for the provided instance.

@param	Owner			The emitter instance that owns this module

@return FRandomStream&	The random stream to use for the provided instance.
```

<a id="sym-1306887"></a>

## UParticleModule::PostLoadSubobjects

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 582 · prototype

```
void UParticleModule::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342312)

<a id="sym-1306888"></a>

## UParticleModule::GetNumberOfCustomMenuOptions

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 592 · function

```
int32 UParticleModule::GetNumberOfCustomMenuOptions() const
```

AST · строки 592–592

```
592 Возвращает 0
```

<a id="sym-1306889"></a>

## UParticleModule::GetCustomMenuEntryDisplayString

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 602 · function

```
bool UParticleModule::GetCustomMenuEntryDisplayString(int32 InEntryIndex,FString & OutDisplayString) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 602–602

```
602 Возвращает false
```

<a id="sym-1306890"></a>

## UParticleModule::PerformCustomMenuEntry

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 611 · function

```
bool UParticleModule::PerformCustomMenuEntry(int32 InEntryIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 611–611

```
611 Возвращает false
```

<a id="sym-1306891"></a>

## UParticleModule::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 614 · function

```
bool UParticleModule::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 614–617

```
616 Возвращает true
```

<a id="sym-1306892"></a>

## UParticleModule::GetDistributionsRestrictedOnGPU

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 622 · prototype

```
void UParticleModule::GetDistributionsRestrictedOnGPU(TArray<FString> & OutRestrictedDistributions)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342313)

Комментарий исходника

```
Gets a list of the names of distributions not allowed on GPU emitters.
```

<a id="sym-1306893"></a>

## UParticleModule::IsDistributionAllowedOnGPU

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 630 · prototype

```
bool UParticleModule::IsDistributionAllowedOnGPU(const UDistribution * Distribution)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342314)

Комментарий исходника

```
Checks if a distribution is allowed on the GPU.

@param	Distribution		The Distribution to test.
@return	bool				true if allowed on the GPU, false if not.
```

<a id="sym-1306894"></a>

## UParticleModule::GetDistributionNotAllowedOnGPUText

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 639 · prototype

```
FText UParticleModule::GetDistributionNotAllowedOnGPUText(const FString & ModuleName,const FString & PropertyName)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342315)

Комментарий исходника

```
Generates the FText to display to the user informing them that a module is using a distribution that is not allowed on GPU emitters.

@param	ModuleName		The name of the module the distribution is in.
@param	PropertyName	The name of the distribution's property.
@return	FText			The generated FText.
```

<a id="sym-1306895"></a>

## UParticleModule::SetTransactionFlag

Source/Runtime/Engine/Classes/Particles/ParticleModule.h, строка 644 · prototype

```
void UParticleModule::SetTransactionFlag()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342308)

Комментарий исходника

```
Set the transaction flag on the module and any members which require it
```

<a id="sym-1306896"></a>

## AdjustParticleBaseSizeForUVFlipping

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 40 · function

```
void AdjustParticleBaseSizeForUVFlipping(FVector & OutSize,EParticleUVFlipMode FlipMode,FRandomStream & InRandomStream)
```

AST · строки 40–82

```
42 Объявляет — static const float HalfRandMax = 0.5f;
44 Выбор ветви — switch (FlipMode)
46   Ветка EParticleUVFlipMode::None
47     Завершает вызов без значения
49   Ветка EParticleUVFlipMode::FlipUV
50     Записывает в OutSize значение -OutSize
51     Завершает вызов без значения
53   Ветка EParticleUVFlipMode::FlipUOnly
54     Записывает в OutSize.X значение -OutSize.X
55     Завершает вызов без значения
57   Ветка EParticleUVFlipMode::FlipVOnly
58     Записывает в OutSize.Y значение -OutSize.Y
59     Завершает вызов без значения
61   Ветка EParticleUVFlipMode::RandomFlipUV
62     Записывает в OutSize значение InRandomStream.FRand() > HalfRandMax ? -OutSize : OutSize
63     Завершает вызов без значения
65   Ветка EParticleUVFlipMode::RandomFlipUOnly
66     Записывает в OutSize.X значение InRandomStream.FRand() > HalfRandMax ? -OutSize.X : OutSize.X
67     Завершает вызов без значения
69   Ветка EParticleUVFlipMode::RandomFlipVOnly
70     Записывает в OutSize.Y значение InRandomStream.FRand() > HalfRandMax ? -OutSize.Y : OutSize.Y
71     Завершает вызов без значения
73   Ветка EParticleUVFlipMode::RandomFlipUVIndependent
74     Записывает в OutSize.X значение InRandomStream.FRand() > HalfRandMax ? -OutSize.X : OutSize.X
75     Записывает в OutSize.Y значение InRandomStream.FRand() > HalfRandMax ? -OutSize.Y : OutSize.Y
76     Завершает вызов без значения
78   Ветка default
79     Вызывает checkNoEntry()
80     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1306897"></a>

## UParticleModuleRequired::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 428 · prototype

```
void UParticleModuleRequired::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342329)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1306898"></a>

## UParticleModuleRequired::PostLoad

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 431 · prototype

```
void UParticleModuleRequired::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342335)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1306899"></a>

## UParticleModuleRequired::PostInitProperties

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 432 · prototype

```
void UParticleModuleRequired::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342330)

<a id="sym-1306900"></a>

## UParticleModuleRequired::Serialize

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 433 · prototype

```
void UParticleModuleRequired::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342331)

<a id="sym-1306901"></a>

## UParticleModuleRequired::PreEditChange

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 435 · prototype

```
void UParticleModuleRequired::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342332)

<a id="sym-1306902"></a>

## UParticleModuleRequired::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 436 · prototype

```
void UParticleModuleRequired::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342333)

<a id="sym-1306903"></a>

## UParticleModuleRequired::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 437 · prototype

```
bool UParticleModuleRequired::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342334)

<a id="sym-1306904"></a>

## UParticleModuleRequired::BeginDestroy

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 439 · prototype

```
void UParticleModuleRequired::BeginDestroy()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342336)

<a id="sym-1306905"></a>

## UParticleModuleRequired::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 440 · prototype

```
bool UParticleModuleRequired::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342337)

<a id="sym-1306906"></a>

## UParticleModuleRequired::FinishDestroy

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 441 · prototype

```
void UParticleModuleRequired::FinishDestroy()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342338)

<a id="sym-1306907"></a>

## UParticleModuleRequired::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 445 · prototype

```
void UParticleModuleRequired::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342339)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1306908"></a>

## UParticleModuleRequired::AddModuleCurvesToEditor

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 446 · function

```
bool UParticleModuleRequired::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 446–450

```
449 Возвращает true
```

<a id="sym-1306909"></a>

## UParticleModuleRequired::GetModuleType

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 451 · function

```
EModuleType UParticleModuleRequired::GetModuleType() const
```

AST · строки 451–451

```
451 Возвращает EPMT_Required
```

<a id="sym-1306910"></a>

## UParticleModuleRequired::GenerateLODModuleValues

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 452 · prototype

```
bool UParticleModuleRequired::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342340)

<a id="sym-1306911"></a>

## UParticleModuleRequired::ShouldUseVelocityForMotionBlur

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 455 · prototype

```
bool UParticleModuleRequired::ShouldUseVelocityForMotionBlur() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342342)

<a id="sym-1306912"></a>

## UParticleModuleRequired::GetNumFrames

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 457 · function

```
int32 UParticleModuleRequired::GetNumFrames() const
```

AST · строки 457–460

```
459 Возвращает SubImages_Vertical * SubImages_Horizontal
```

<a id="sym-1306913"></a>

## UParticleModuleRequired::IsBoundingGeometryValid

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 462 · function

```
bool UParticleModuleRequired::IsBoundingGeometryValid() const
```

Результат определяет оператор != для левого операнда CutoutTexture и правого операнда nullptr.

AST · строки 462–465

```
464 Возвращает CutoutTexture != nullptr
```

<a id="sym-1306914"></a>

## UParticleModuleRequired::GetBoundingGeometrySRV

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 467 · function

```
FRHIShaderResourceView * UParticleModuleRequired::GetBoundingGeometrySRV() const
```

AST · строки 467–470

```
469 Возвращает BoundingGeometryBuffer->ShaderResourceView
```

<a id="sym-1306915"></a>

## UParticleModuleRequired::GetNumBoundingVertices

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 472 · function

```
int32 UParticleModuleRequired::GetNumBoundingVertices() const
```

AST · строки 472–475

```
474 Возвращает BoundingMode == BVC_FourVertices ? 4 : 8
```

<a id="sym-1306916"></a>

## UParticleModuleRequired::GetNumBoundingTriangles

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 477 · function

```
int32 UParticleModuleRequired::GetNumBoundingTriangles() const
```

AST · строки 477–480

```
479 Возвращает BoundingMode == BVC_FourVertices ? 2 : 6
```

<a id="sym-1306917"></a>

## UParticleModuleRequired::GetFrameData

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 482 · function

```
const FVector2f * UParticleModuleRequired::GetFrameData(int32 FrameIndex) const
```

AST · строки 482–485

```
484 Возвращает &DerivedData.BoundingGeometry[FrameIndex * GetNumBoundingVertices()]
```

<a id="sym-1306918"></a>

## UParticleModuleRequired::CreateRendererResource

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 487 · function

```
FParticleRequiredModule * UParticleModuleRequired::CreateRendererResource()
```

AST · строки 487–500

```
489 Объявляет — FParticleRequiredModule *FReqMod = new FParticleRequiredModule();
490 Записывает в FReqMod->bCutoutTexureIsValid значение IsBoundingGeometryValid()
491 Записывает в FReqMod->bUseVelocityForMotionBlur значение ShouldUseVelocityForMotionBlur()
492 Записывает в FReqMod->NumFrames значение GetNumFrames()
493 Записывает в FReqMod->FrameData значение DerivedData.BoundingGeometry
494 Записывает в FReqMod->NumBoundingVertices значение GetNumBoundingVertices()
495 Записывает в FReqMod->NumBoundingTriangles значение GetNumBoundingTriangles()
496 Вызывает check(FReqMod->NumBoundingTriangles == 2 || FReqMod->NumBoundingTriangles == 6)
497 Записывает в FReqMod->AlphaThreshold значение AlphaThreshold
498 Записывает в FReqMod->BoundingGeometryBufferSRV значение GetBoundingGeometrySRV()
499 Возвращает FReqMod
```

<a id="sym-1306919"></a>

## UParticleModuleRequired::CacheDerivedData

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 516 · prototype

```
void UParticleModuleRequired::CacheDerivedData()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342341)

<a id="sym-1306920"></a>

## UParticleModuleRequired::InitBoundingGeometryBuffer

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 517 · prototype

```
void UParticleModuleRequired::InitBoundingGeometryBuffer()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342343)

<a id="sym-1306921"></a>

## UParticleModuleRequired::GetDefaultCutout

Source/Runtime/Engine/Classes/Particles/ParticleModuleRequired.h, строка 518 · prototype

```
void UParticleModuleRequired::GetDefaultCutout()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342344)

<a id="sym-1306922"></a>

## FParticlePerfStats_GT::FParticlePerfStats_GT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 53 · function

```
FParticlePerfStats_GT::FParticlePerfStats_GT()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает Reset()
```

<a id="sym-1306923"></a>

## FParticlePerfStats_GT::FParticlePerfStats_GT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 55 · function

```
FParticlePerfStats_GT::FParticlePerfStats_GT(const FParticlePerfStats_GT & Other)
```

AST · строки 55–65

```
57 Записывает в NumInstances значение Other.NumInstances
58 Записывает в TickGameThreadCycles значение Other.TickGameThreadCycles
59 Записывает в TickConcurrentCycles значение Other.TickConcurrentCycles.Load()
60 Записывает в FinalizeCycles значение Other.FinalizeCycles
61 Записывает в EndOfFrameCycles значение Other.EndOfFrameCycles.Load()
62 Записывает в ActivationCycles значение Other.ActivationCycles.Load()
63 Записывает в WaitCycles значение Other.WaitCycles
64 Записывает в MemoryBytes значение Other.MemoryBytes
```

<a id="sym-1306924"></a>

## FParticlePerfStats_GT::operator =

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 67 · function

```
FParticlePerfStats_GT & FParticlePerfStats_GT::operator =(const FParticlePerfStats_GT & Other)
```

Границы Ctags · строки 67–78

```
69 Записывает в NumInstances значение Other.NumInstances
70 Записывает в TickGameThreadCycles значение Other.TickGameThreadCycles
71 Записывает в TickConcurrentCycles значение Other.TickConcurrentCycles.Load()
72 Записывает в FinalizeCycles значение Other.FinalizeCycles
73 Записывает в EndOfFrameCycles значение Other.EndOfFrameCycles.Load()
74 Записывает в ActivationCycles значение Other.ActivationCycles.Load()
75 Записывает в WaitCycles значение Other.WaitCycles
76 Записывает в MemoryBytes значение Other.MemoryBytes
77 Возвращает *this
```

<a id="sym-1306925"></a>

## FParticlePerfStats_GT::FParticlePerfStats_GT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 80 · function

```
FParticlePerfStats_GT::FParticlePerfStats_GT(FParticlePerfStats_GT && Other)
```

AST · строки 80–84

```
82 Записывает в *this значение Other
83 Вызывает Other.Reset()
```

<a id="sym-1306926"></a>

## FParticlePerfStats_GT::operator =

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 86 · function

```
FParticlePerfStats_GT & FParticlePerfStats_GT::operator =(FParticlePerfStats_GT && Other)
```

Границы Ctags · строки 86–91

```
88 Записывает в *this значение Other
89 Вызывает Other.Reset()
90 Возвращает *this
```

<a id="sym-1306927"></a>

## FParticlePerfStats_GT::operator +=

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 93 · function

```
FParticlePerfStats_GT & FParticlePerfStats_GT::operator +=(FParticlePerfStats_GT & Other)
```

Границы Ctags · строки 93–104

```
95 Обновляет NumInstances операцией += с Other.NumInstances
96 Обновляет TickGameThreadCycles операцией += с Other.TickGameThreadCycles
97 Обновляет TickConcurrentCycles операцией += с Other.TickConcurrentCycles.Load()
98 Обновляет FinalizeCycles операцией += с Other.FinalizeCycles
99 Обновляет EndOfFrameCycles операцией += с Other.EndOfFrameCycles.Load()
100 Обновляет ActivationCycles операцией += с Other.ActivationCycles.Load()
101 Обновляет WaitCycles операцией += с Other.WaitCycles
102 Обновляет MemoryBytes операцией += с Other.MemoryBytes
103 Возвращает *this
```

<a id="sym-1306928"></a>

## FParticlePerfStats_GT::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 106 · function

```
void FParticlePerfStats_GT::Reset()
```

AST · строки 106–116

```
108 Записывает в NumInstances значение 0
109 Записывает в TickGameThreadCycles значение 0
110 Записывает в TickConcurrentCycles значение 0
111 Записывает в FinalizeCycles значение 0
112 Записывает в EndOfFrameCycles значение 0
113 Записывает в ActivationCycles значение 0
114 Записывает в WaitCycles значение 0
115 Записывает в MemoryBytes значение 0
```

<a id="sym-1306929"></a>

## FParticlePerfStats_GT::GetTotalCycles_GTOnly

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 118 · function

```
uint64 FParticlePerfStats_GT::GetTotalCycles_GTOnly() const
```

AST · строки 118–118

```
118 Возвращает TickGameThreadCycles + FinalizeCycles + ActivationCycles + WaitCycles
```

<a id="sym-1306930"></a>

## FParticlePerfStats_GT::GetPerInstanceAvgCycles_GTOnly

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 119 · function

```
uint64 FParticlePerfStats_GT::GetPerInstanceAvgCycles_GTOnly() const
```

AST · строки 119–119

```
119 Возвращает NumInstances > 0 ? GetTotalCycles_GTOnly() / NumInstances : 0
```

<a id="sym-1306931"></a>

## FParticlePerfStats_GT::GetTotalCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 121 · function

```
uint64 FParticlePerfStats_GT::GetTotalCycles() const
```

AST · строки 121–121

```
121 Возвращает GetTotalCycles_GTOnly() + TickConcurrentCycles + EndOfFrameCycles
```

<a id="sym-1306932"></a>

## FParticlePerfStats_GT::GetPerInstanceAvgCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 122 · function

```
uint64 FParticlePerfStats_GT::GetPerInstanceAvgCycles() const
```

AST · строки 122–122

```
122 Возвращает NumInstances > 0 ? GetTotalCycles() / NumInstances : 0
```

<a id="sym-1306933"></a>

## FParticlePerfStats_RT::FParticlePerfStats_RT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 132 · function

```
FParticlePerfStats_RT::FParticlePerfStats_RT()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает Reset()
```

<a id="sym-1306934"></a>

## FParticlePerfStats_RT::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 133 · function

```
void FParticlePerfStats_RT::Reset()
```

AST · строки 133–138

```
135 Записывает в NumInstances значение 0
136 Записывает в RenderUpdateCycles значение 0
137 Записывает в GetDynamicMeshElementsCycles значение 0
```

<a id="sym-1306935"></a>

## FParticlePerfStats_RT::GetTotalCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 139 · function

```
uint64 FParticlePerfStats_RT::GetTotalCycles() const
```

AST · строки 139–139

```
139 Возвращает RenderUpdateCycles + GetDynamicMeshElementsCycles
```

<a id="sym-1306936"></a>

## FParticlePerfStats_RT::GetPerInstanceAvgCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 140 · function

```
uint64 FParticlePerfStats_RT::GetPerInstanceAvgCycles() const
```

AST · строки 140–140

```
140 Возвращает NumInstances > 0 ? (RenderUpdateCycles + GetDynamicMeshElementsCycles) / NumInstances : 0
```

<a id="sym-1306937"></a>

## FParticlePerfStats_RT::operator +=

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 142 · function

```
FParticlePerfStats_RT & FParticlePerfStats_RT::operator +=(FParticlePerfStats_RT & Other)
```

Границы Ctags · строки 142–148

```
144 Обновляет NumInstances операцией += с Other.NumInstances
145 Обновляет RenderUpdateCycles операцией += с Other.RenderUpdateCycles
146 Обновляет GetDynamicMeshElementsCycles операцией += с Other.GetDynamicMeshElementsCycles
147 Возвращает *this
```

<a id="sym-1306938"></a>

## FParticlePerfStats_GPU::GetTotalMicroseconds

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 157 · function

```
uint64 FParticlePerfStats_GPU::GetTotalMicroseconds() const
```

AST · строки 157–157

```
157 Возвращает TotalMicroseconds
```

<a id="sym-1306939"></a>

## FParticlePerfStats_GPU::GetPerInstanceAvgMicroseconds

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 158 · function

```
uint64 FParticlePerfStats_GPU::GetPerInstanceAvgMicroseconds() const
```

AST · строки 158–158

```
158 Возвращает NumInstances > 0 ? GetTotalMicroseconds() / NumInstances : 0
```

<a id="sym-1306940"></a>

## FParticlePerfStats_GPU::FParticlePerfStats_GPU

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 160 · function

```
FParticlePerfStats_GPU::FParticlePerfStats_GPU()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает Reset()
```

<a id="sym-1306941"></a>

## FParticlePerfStats_GPU::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 161 · function

```
void FParticlePerfStats_GPU::Reset()
```

AST · строки 161–165

```
163 Записывает в NumInstances значение 0
164 Записывает в TotalMicroseconds значение 0
```

<a id="sym-1306942"></a>

## FParticlePerfStats_GPU::operator +=

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 167 · function

```
FParticlePerfStats_GPU & FParticlePerfStats_GPU::operator +=(FParticlePerfStats_GPU & Other)
```

Границы Ctags · строки 167–172

```
169 Обновляет NumInstances операцией += с Other.NumInstances
170 Обновляет TotalMicroseconds операцией += с Other.TotalMicroseconds
171 Возвращает *this
```

<a id="sym-1306943"></a>

## FParticlePerfStats::FParticlePerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 177 · prototype

```
FParticlePerfStats::FParticlePerfStats()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342927)

<a id="sym-1306944"></a>

## FParticlePerfStats::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 179 · prototype

```
void FParticlePerfStats::Reset(bool bSyncWithRT)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342928)

<a id="sym-1306945"></a>

## FParticlePerfStats::ResetGT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 180 · prototype

```
void FParticlePerfStats::ResetGT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342925)

<a id="sym-1306946"></a>

## FParticlePerfStats::ResetRT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 181 · prototype

```
void FParticlePerfStats::ResetRT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342926)

<a id="sym-1306947"></a>

## FParticlePerfStats::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 182 · prototype

```
void FParticlePerfStats::Tick()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342930)

<a id="sym-1306948"></a>

## FParticlePerfStats::TickRT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 183 · prototype

```
void FParticlePerfStats::TickRT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342931)

<a id="sym-1306949"></a>

## FParticlePerfStats::GetCSVStatsEnabled

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 185 · function

```
bool FParticlePerfStats::GetCSVStatsEnabled()
```

Возвращает результат bCSVStatsEnabled.Load с аргументами EMemoryOrder::Relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает bCSVStatsEnabled.Load(EMemoryOrder::Relaxed)
```

<a id="sym-1306950"></a>

## FParticlePerfStats::GetStatsEnabled

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 186 · function

```
bool FParticlePerfStats::GetStatsEnabled()
```

Возвращает результат bStatsEnabled.Load с аргументами EMemoryOrder::Relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает bStatsEnabled.Load(EMemoryOrder::Relaxed)
```

<a id="sym-1306951"></a>

## FParticlePerfStats::GetGatherWorldStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 187 · function

```
bool FParticlePerfStats::GetGatherWorldStats()
```

AST · строки 187–187

```
187 Возвращает WorldStatsReaders.Load(EMemoryOrder::Relaxed) > 0
```

<a id="sym-1306952"></a>

## FParticlePerfStats::GetGatherSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 188 · function

```
bool FParticlePerfStats::GetGatherSystemStats()
```

AST · строки 188–188

```
188 Возвращает SystemStatsReaders.Load(EMemoryOrder::Relaxed) > 0
```

<a id="sym-1306953"></a>

## FParticlePerfStats::GetGatherComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 189 · function

```
bool FParticlePerfStats::GetGatherComponentStats()
```

AST · строки 189–189

```
189 Возвращает ComponentStatsReaders.Load(EMemoryOrder::Relaxed) > 0
```

<a id="sym-1306954"></a>

## FParticlePerfStats::ShouldGatherStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 190 · function

```
bool FParticlePerfStats::ShouldGatherStats()
```

AST с фрагментами · строки 190–201

```
192 Возвращает GetStatsEnabled() && (GetGatherWorldStats() #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS || GetGatherSystemStats() #endif #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS || GetGatherComponentStats() #endif )
```

<a id="sym-1306955"></a>

## FParticlePerfStats::SetCSVStatsEnabled

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 204 · function

```
void FParticlePerfStats::SetCSVStatsEnabled(bool bEnabled)
```

Передаёт управление bCSVStatsEnabled.Store с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 204–204

```
204 Вызывает bCSVStatsEnabled.Store(bEnabled)
```

<a id="sym-1306956"></a>

## FParticlePerfStats::SetStatsEnabled

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 205 · function

```
void FParticlePerfStats::SetStatsEnabled(bool bEnabled)
```

Передаёт управление bStatsEnabled.Store с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает bStatsEnabled.Store(bEnabled)
```

<a id="sym-1306957"></a>

## FParticlePerfStats::AddWorldStatReader

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 206 · function

```
void FParticlePerfStats::AddWorldStatReader()
```

AST · строки 206–206

```
206 Операция — ++WorldStatsReaders
```

<a id="sym-1306958"></a>

## FParticlePerfStats::RemoveWorldStatReader

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 207 · function

```
void FParticlePerfStats::RemoveWorldStatReader()
```

AST · строки 207–207

```
207 Операция — --WorldStatsReaders
```

<a id="sym-1306959"></a>

## FParticlePerfStats::AddSystemStatReader

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 208 · function

```
void FParticlePerfStats::AddSystemStatReader()
```

AST · строки 208–208

```
208 Операция — ++SystemStatsReaders
```

<a id="sym-1306960"></a>

## FParticlePerfStats::RemoveSystemStatReader

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 209 · function

```
void FParticlePerfStats::RemoveSystemStatReader()
```

AST · строки 209–209

```
209 Операция — --SystemStatsReaders
```

<a id="sym-1306961"></a>

## FParticlePerfStats::AddComponentStatReader

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 210 · function

```
void FParticlePerfStats::AddComponentStatReader()
```

AST · строки 210–210

```
210 Операция — ++ComponentStatsReaders
```

<a id="sym-1306962"></a>

## FParticlePerfStats::RemoveComponentStatReader

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 211 · function

```
void FParticlePerfStats::RemoveComponentStatReader()
```

AST · строки 211–211

```
211 Операция — --ComponentStatsReaders
```

<a id="sym-1306963"></a>

## FParticlePerfStats::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 213 · function

```
FParticlePerfStats * FParticlePerfStats::GetStats(const UWorld * World)
```

AST · строки 213–220

```
215 Если (World && GetGatherWorldStats() && GetStatsEnabled())
217   Возвращает GetWorldPerfStats(World)
219 Возвращает nullptr
```

<a id="sym-1306964"></a>

## FParticlePerfStats::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 222 · function

```
FParticlePerfStats * FParticlePerfStats::GetStats(const UFXSystemAsset * System)
```

AST · строки 222–231

```
224 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
225   Если (System && GetGatherSystemStats() && GetStatsEnabled())
227     Возвращает GetSystemPerfStats(System)
230 Возвращает nullptr
```

<a id="sym-1306965"></a>

## FParticlePerfStats::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 233 · function

```
FParticlePerfStats * FParticlePerfStats::GetStats(const UFXSystemComponent * Component)
```

AST · строки 233–242

```
235 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
236   Если (Component && GetGatherComponentStats() && GetStatsEnabled())
238     Возвращает GetComponentPerfStats(Component)
241 Возвращает nullptr
```

<a id="sym-1306966"></a>

## FParticlePerfStats::GetGameThreadStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 261 · function

```
FParticlePerfStats_GT & FParticlePerfStats::GetGameThreadStats()
```

Границы Ctags · строки 261–264

```
263 Возвращает GameThreadStats
```

<a id="sym-1306967"></a>

## FParticlePerfStats::GetRenderThreadStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 267 · function

```
FParticlePerfStats_RT & FParticlePerfStats::GetRenderThreadStats()
```

Границы Ctags · строки 267–270

```
269 Возвращает RenderThreadStats
```

<a id="sym-1306968"></a>

## FParticlePerfStats::GetGPUStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 273 · function

```
FParticlePerfStats_GPU & FParticlePerfStats::GetGPUStats()
```

Границы Ctags · строки 273–276

```
275 Возвращает GPUStats
```

<a id="sym-1306969"></a>

## FParticlePerfStats::PopulateStatNames

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 293 · prototype

```
void FParticlePerfStats::PopulateStatNames(const FName InName)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342913)

<a id="sym-1306970"></a>

## FParticlePerfStats::ResetStatNames

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 294 · prototype

```
void FParticlePerfStats::ResetStatNames()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342914)

<a id="sym-1306971"></a>

## FParticlePerfStats::GetWorldPerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 302 · prototype

```
FParticlePerfStats * FParticlePerfStats::GetWorldPerfStats(const UWorld * World)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342922)

<a id="sym-1306972"></a>

## FParticlePerfStats::GetSystemPerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 303 · prototype

```
FParticlePerfStats * FParticlePerfStats::GetSystemPerfStats(const UFXSystemAsset * FXAsset)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342923)

<a id="sym-1306973"></a>

## FParticlePerfStats::GetComponentPerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 304 · prototype

```
FParticlePerfStats * FParticlePerfStats::GetComponentPerfStats(const UFXSystemComponent * FXComponent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342924)

<a id="sym-1306974"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 310 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext()
```

AST · строки 310–318

```
311 Инициализирует — : WorldStats(nullptr) #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS , SystemStats(nullptr) #endif #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS , ComponentStats(nullptr)
318 Пустое тело функции.
```

<a id="sym-1306975"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 320 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(FParticlePerfStats * InWorldStats,FParticlePerfStats * InSystemStats,FParticlePerfStats * InComponentStats)
```

AST · строки 320–325

```
322 Вызывает SetWorldStats(InWorldStats)
323 Вызывает SetSystemStats(InSystemStats)
324 Вызывает SetComponentStats(InComponentStats)
```

<a id="sym-1306976"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 327 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(FParticlePerfStats * InWorldStats,FParticlePerfStats * InSystemStats)
```

AST · строки 327–331

```
329 Вызывает SetWorldStats(InWorldStats)
330 Вызывает SetSystemStats(InSystemStats)
```

<a id="sym-1306977"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 333 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(FParticlePerfStats * InComponentStats)
```

Передаёт управление SetComponentStats с аргументами InComponentStats. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает SetComponentStats(InComponentStats)
```

<a id="sym-1306978"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 338 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(const UWorld * InWorld,const UFXSystemAsset * InSystem,const UFXSystemComponent * InComponent)
```

AST · строки 338–343

```
340 Вызывает SetWorldStats(FParticlePerfStats::GetStats(InWorld))
341 Вызывает SetSystemStats(FParticlePerfStats::GetStats(InSystem))
342 Вызывает SetComponentStats(FParticlePerfStats::GetStats(InComponent))
```

<a id="sym-1306979"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 345 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(const UWorld * InWorld,const UFXSystemAsset * InSystem)
```

AST · строки 345–349

```
347 Вызывает SetWorldStats(FParticlePerfStats::GetStats(InWorld))
348 Вызывает SetSystemStats(FParticlePerfStats::GetStats(InSystem))
```

<a id="sym-1306980"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 351 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(const UFXSystemComponent * InComponent)
```

AST · строки 351–354

```
353 Вызывает SetComponentStats(FParticlePerfStats::GetStats(InComponent))
```

<a id="sym-1306981"></a>

## FParticlePerfStatsContext::IsValid

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 356 · function

```
bool FParticlePerfStatsContext::IsValid()
```

AST · строки 356–359

```
358 Возвращает GetWorldStats() != nullptr || GetSystemStats() != nullptr || GetComponentStats() != nullptr
```

<a id="sym-1306982"></a>

## FParticlePerfStatsContext::GetWorldStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 362 · function

```
FParticlePerfStats * FParticlePerfStatsContext::GetWorldStats()
```

AST · строки 362–362

```
362 Возвращает WorldStats
```

<a id="sym-1306983"></a>

## FParticlePerfStatsContext::SetWorldStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 363 · function

```
void FParticlePerfStatsContext::SetWorldStats(FParticlePerfStats * Stats)
```

Выполняет присваивание WorldStats из Stats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–363

```
363 Записывает в WorldStats значение Stats
```

<a id="sym-1306984"></a>

## FParticlePerfStatsContext::GetSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 367 · function

```
FParticlePerfStats * FParticlePerfStatsContext::GetSystemStats()
```

AST · строки 367–367

```
367 Возвращает SystemStats
```

<a id="sym-1306985"></a>

## FParticlePerfStatsContext::SetSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 368 · function

```
void FParticlePerfStatsContext::SetSystemStats(FParticlePerfStats * Stats)
```

Выполняет присваивание SystemStats из Stats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–368

```
368 Записывает в SystemStats значение Stats
```

<a id="sym-1306986"></a>

## FParticlePerfStatsContext::GetSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 370 · function

```
FParticlePerfStats * FParticlePerfStatsContext::GetSystemStats()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 370–370

```
370 Возвращает nullptr
```

<a id="sym-1306987"></a>

## FParticlePerfStatsContext::SetSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 371 · function

```
void FParticlePerfStatsContext::SetSystemStats(FParticlePerfStats * Stats)
```

AST · строки 371–371

```
371 Пустое тело функции.
```

<a id="sym-1306988"></a>

## FParticlePerfStatsContext::GetComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 376 · function

```
FParticlePerfStats * FParticlePerfStatsContext::GetComponentStats()
```

AST · строки 376–376

```
376 Возвращает ComponentStats
```

<a id="sym-1306989"></a>

## FParticlePerfStatsContext::SetComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 377 · function

```
void FParticlePerfStatsContext::SetComponentStats(FParticlePerfStats * Stats)
```

Выполняет присваивание ComponentStats из Stats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–377

```
377 Записывает в ComponentStats значение Stats
```

<a id="sym-1306990"></a>

## FParticlePerfStatsContext::GetComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 379 · function

```
FParticlePerfStats * FParticlePerfStatsContext::GetComponentStats()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 379–379

```
379 Возвращает nullptr
```

<a id="sym-1306991"></a>

## FParticlePerfStatsContext::SetComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 380 · function

```
void FParticlePerfStatsContext::SetComponentStats(FParticlePerfStats * Stats)
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-1306992"></a>

## FParticlePerfStatScope::FParticlePerfStatScope

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 389 · function

```
FParticlePerfStatScope::FParticlePerfStatScope(FParticlePerfStatsContext InContext,int32 InCount=0)
```

AST · строки 389–398

```
390 Инициализирует — : Context(InContext) , StartCycles(INDEX_NONE) , Count(InCount)
394 Если (Context.IsValid())
396   Записывает в StartCycles значение FPlatformTime::Cycles64()
```

<a id="sym-1306993"></a>

## FParticlePerfStatScope::~FParticlePerfStatScope

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 400 · function

```
FParticlePerfStatScope::~FParticlePerfStatScope()
```

AST · строки 400–409

```
402 Если (StartCycles != INDEX_NONE)
404   Объявляет — uint64 Cycles = FPlatformTime::Cycles64() - StartCycles;
405   Вызывает TWriterFunc::Write(Context.GetWorldStats(), Cycles, Count)
406   Вызывает TWriterFunc::Write(Context.GetSystemStats(), Cycles, Count)
407   Вызывает TWriterFunc::Write(Context.GetComponentStats(), Cycles, Count)
```

<a id="sym-1306994"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 456 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(FParticlePerfStats * InWorldStats,FParticlePerfStats * InSystemStats,FParticlePerfStats * InComponentStats)
```

AST · строки 456–456

```
456 Пустое тело функции.
```

<a id="sym-1306995"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 457 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(FParticlePerfStats * InWorldStats,FParticlePerfStats * InSystemStats)
```

AST · строки 457–457

```
457 Пустое тело функции.
```

<a id="sym-1306996"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 458 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(FParticlePerfStats * InComponentStats)
```

AST · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-1306997"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 459 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(UWorld * InWorld,UFXSystemAsset * InSystem,const UFXSystemComponent * InComponent)
```

AST · строки 459–459

```
459 Пустое тело функции.
```

<a id="sym-1306998"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 460 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(UWorld * InWorld,UFXSystemAsset * InSystem)
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-1306999"></a>

## FParticlePerfStatsContext::FParticlePerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticlePerfStats.h, строка 461 · function

```
FParticlePerfStatsContext::FParticlePerfStatsContext(const UFXSystemComponent * InComponent)
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-1307000"></a>

## FAccumulatedParticlePerfStats_GT::FAccumulatedParticlePerfStats_GT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 26 · prototype

```
FAccumulatedParticlePerfStats_GT::FAccumulatedParticlePerfStats_GT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342932)

