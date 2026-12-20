# Записи 745001–746000

[По модулям](README.md) · [Предыдущий том](symbols-0745.md) · [Следующий том](symbols-0747.md)

<a id="sym-745001"></a>

## USignificanceManager::Update::__anon0acdebbc0302

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 501 · function

```
USignificanceManager::Update::__anon0acdebbc0302(int32 Index)
```

Лямбда AST · строки 501–507

```
500 Захват лямбды — [&]
502 Объявляет — FManagedObjectInfo* ObjectInfo = ObjArrayCopy[Index];
504 Вызывает checkSlow(ObjectInfo->GetObject()->IsValidLowLevel())
506 Вызывает ObjectInfo->UpdateSignificance(Viewpoints,bSortSignificanceAscending)
```

<a id="sym-745002"></a>

## USignificanceManager::OnShowDebugInfo

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 541 · function

```
void USignificanceManager::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 541–578

```
543 Объявляет — static const FName NAME_SignificanceManager("SignificanceManager");
544 Если (Canvas && HUD->ShouldDisplayDebug(NAME_SignificanceManager))
546   Если (HasAnyFlags(RF_ClassDefaultObject))
548     Если (USignificanceManager* SignificanceManager = Get(HUD->GetWorld()))
550       Вызывает SignificanceManager->OnShowDebugInfo(HUD, Canvas, DisplayInfo, YL, YPos)
553   Иначе
555     Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
556     Вызывает DisplayDebugManager.SetFont(GEngine->GetSmallFont())
557     Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
558     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("SIGNIFICANCE MANAGER - %d Managed Objects"), ManagedObjects.Num()))
560     Объявляет — const FName SignificanceManagerTag(*CVarSignificanceManagerFilterTag->GetString());
561     Объявляет — TArray<FManagedObjectInfo*> AllObjects;
562     Объявляет — const TArray<FManagedObjectInfo*>& ObjectsToShow = (SignificanceManagerTag.IsNone() ? AllObjects : GetManagedObjects(SignificanceManagerTag));
563     Если (SignificanceManagerTag.IsNone())
565       Вызывает GetManagedObjects(AllObjects, true)
568     Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
569     Объявляет — const int32 NumObjectsToShow = FMath::Min(GSignificanceManagerObjectsToShow, ObjectsToShow.Num());
570     Цикл — for (int32 Index = 0; Index < NumObjectsToShow; ++Index)
572       Объявляет — const FManagedObjectInfo* ObjectInfo = ObjectsToShow[Index];
573       Объявляет — const FString Str = FString::Printf(TEXT("%6.3f - %s (%s)"), ObjectInfo->GetSignificance(), *ObjectInfo->GetObject()->GetName(), *ObjectInfo->GetTag().ToString());
574       Вызывает DisplayDebugManager.DrawString(Str)
```

<a id="sym-745003"></a>

## FOrderedBudget::FOrderedBudget

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/OrderedBudget.h, строка 11 · function

```
FOrderedBudget::FOrderedBudget()
```

AST · строки 11–14

```
12 Инициализирует — : ValueForOutOfBounds(0)
13 Пустое тело функции.
```

<a id="sym-745004"></a>

## FOrderedBudget::GetBudgetForIndex

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/OrderedBudget.h, строка 17 · function

```
int32 FOrderedBudget::GetBudgetForIndex(int32 Index) const
```

AST · строки 17–21

```
19 Записывает в Index значение Index / BudgetValuesScale
20 Возвращает (Index < BudgetValues.Num()) ? BudgetValues[Index] : ValueForOutOfBounds
```

<a id="sym-745005"></a>

## FOrderedBudget::GetBudgetLength

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/OrderedBudget.h, строка 24 · function

```
int32 FOrderedBudget::GetBudgetLength() const
```

Возвращает результат BudgetValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает BudgetValues.Num()
```

<a id="sym-745006"></a>

## FOrderedBudget::RecreateBudget

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/OrderedBudget.h, строка 37 · function

```
bool FOrderedBudget::RecreateBudget(const FString & Specification)
```

AST · строки 37–67

```
39 Объявляет — const bool bSpecificationDiffers = Specification != BudgetString;
41 Если (bSpecificationDiffers)
43   Вызывает BudgetValues.Reset()
44   Записывает в BudgetString значение Specification
46   Объявляет — TArray<FString> BudgetStrings;
47   Вызывает BudgetString.ParseIntoArray(/*out*/ BudgetStrings, TEXT(","), /*bCullEmpty=*/ false)
49   Объявляет — int32 LevelIndex = 0;
50   Перебор — for (const FString& BudgetItem : BudgetStrings)
52     Объявляет — const int32 CountForThisLevel = FCString::Atoi(*BudgetItem);
53     Вызывает check(CountForThisLevel >= 0)
55     Цикл — for (int32 ThisLevelIndex = 0; ThisLevelIndex < CountForThisLevel; ++ThisLevelIndex)
57       Вызывает BudgetValues.Add(LevelIndex)
60     Операция — ++LevelIndex
63   Записывает в ValueForOutOfBounds значение LevelIndex
66 Возвращает bSpecificationDiffers
```

<a id="sym-745007"></a>

## FOrderedBudget::SetBudgetScale

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/OrderedBudget.h, строка 69 · function

```
void FOrderedBudget::SetBudgetScale(float InScale)
```

AST · строки 69–75

```
71 Если (InScale > 0)
73   Записывает в BudgetValuesScale значение InScale
```

<a id="sym-745008"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSignificance,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-745009"></a>

## USignificanceManager::FManagedObjectInfoFixLayout::~FManagedObjectInfoFixLayout

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 57 · prototype

```
USignificanceManager::FManagedObjectInfoFixLayout::~FManagedObjectInfoFixLayout()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-745010"></a>

## USignificanceManager::FManagedObjectInfo::FManagedObjectInfo

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 62 · function

```
USignificanceManager::FManagedObjectInfo::FManagedObjectInfo()
```

AST · строки 62–67

```
63 Инициализирует — : Object(nullptr) , Significance(-1.0f) , PostSignificanceType(EPostSignificanceType::None)
66 Пустое тело функции.
```

<a id="sym-745011"></a>

## USignificanceManager::FManagedObjectInfo::FManagedObjectInfo

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 69 · function

```
USignificanceManager::FManagedObjectInfo::FManagedObjectInfo(UObject * InObject,FName InTag,FManagedObjectSignificanceFunction InSignificanceFunction,EPostSignificanceType InPostSignificanceType=EPostSignificanceType::None,FManagedObjectPostSignificanceFunction InPostSignificanceFunction=nullptr)
```

AST · строки 69–86

```
70 Инициализирует — : Object(InObject) , Tag(InTag) , Significance(1.0f) , PostSignificanceType(InPostSignificanceType) , SignificanceFunction(MoveTemp(InSignificanceFunction)) , PostSignificanceFunction(MoveTemp(InPostSignificanceFunction))
77 Если (PostSignificanceFunction)
79   Вызывает ensure(PostSignificanceType != EPostSignificanceType::None)
81 Иначе
83   Вызывает ensure(PostSignificanceType == EPostSignificanceType::None)
84   Записывает в PostSignificanceType значение EPostSignificanceType::None
```

<a id="sym-745012"></a>

## USignificanceManager::FManagedObjectInfo::GetObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 88 · function

```
UObject * USignificanceManager::FManagedObjectInfo::GetObject() const
```

AST · строки 88–88

```
88 Возвращает Object
```

<a id="sym-745013"></a>

## USignificanceManager::FManagedObjectInfo::GetTag

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 89 · function

```
FName USignificanceManager::FManagedObjectInfo::GetTag() const
```

AST · строки 89–89

```
89 Возвращает Tag
```

<a id="sym-745014"></a>

## USignificanceManager::FManagedObjectInfo::GetSignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 90 · function

```
float USignificanceManager::FManagedObjectInfo::GetSignificance() const
```

AST · строки 90–90

```
90 Возвращает Significance
```

<a id="sym-745015"></a>

## USignificanceManager::FManagedObjectInfo::GetSignificanceFunction

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 91 · function

```
FManagedObjectSignificanceFunction USignificanceManager::FManagedObjectInfo::GetSignificanceFunction() const
```

AST · строки 91–91

```
91 Возвращает SignificanceFunction
```

<a id="sym-745016"></a>

## USignificanceManager::FManagedObjectInfo::GetPostSignificanceType

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 92 · function

```
EPostSignificanceType USignificanceManager::FManagedObjectInfo::GetPostSignificanceType() const
```

AST · строки 92–92

```
92 Возвращает PostSignificanceType
```

<a id="sym-745017"></a>

## USignificanceManager::FManagedObjectInfo::GetPostSignificanceNotifyDelegate

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 93 · function

```
FManagedObjectPostSignificanceFunction USignificanceManager::FManagedObjectInfo::GetPostSignificanceNotifyDelegate() const
```

AST · строки 93–93

```
93 Возвращает PostSignificanceFunction
```

<a id="sym-745018"></a>

## USignificanceManager::FManagedObjectInfo::UpdateSignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 104 · prototype

```
UE_API void USignificanceManager::FManagedObjectInfo::UpdateSignificance(const TArray<FTransform> & ViewPoints,const bool bSortSignificanceAscending)
```

[Разбор связанной реализации](symbols-0745.md#sym-744999)

<a id="sym-745019"></a>

## USignificanceManager::USignificanceManager

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 110 · prototype

```
UE_API USignificanceManager::USignificanceManager()
```

[Разбор связанной реализации](symbols-0745.md#sym-744982)

<a id="sym-745020"></a>

## USignificanceManager::BeginDestroy

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 113 · prototype

```
UE_API void USignificanceManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0745.md#sym-744983)

Комментарий исходника

```
Begin UObject overrides
```

<a id="sym-745021"></a>

## USignificanceManager::GetWorld

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 114 · prototype

```
UE_API UWorld * USignificanceManager::GetWorld() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744984)

<a id="sym-745022"></a>

## USignificanceManager::Update

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 118 · prototype

```
UE_API void USignificanceManager::Update(TArrayView<const FTransform> Viewpoints)
```

[Разбор связанной реализации](symbols-0745.md#sym-745000)

Комментарий исходника

```
Overridable function to update the managed objects' significance
```

<a id="sym-745023"></a>

## USignificanceManager::RegisterObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 121 · prototype

```
UE_API void USignificanceManager::RegisterObject(UObject * Object,FName Tag,FManagedObjectSignificanceFunction SignificanceFunction,EPostSignificanceType InPostSignificanceType=EPostSignificanceType::None,FManagedObjectPostSignificanceFunction InPostSignificanceFunction=nullptr)
```

Комментарий исходника

```
Overridable function used to register an object as managed by the significance manager
```

<a id="sym-745024"></a>

## USignificanceManager::UnregisterObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 124 · prototype

```
UE_API void USignificanceManager::UnregisterObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0745.md#sym-744988)

Комментарий исходника

```
Overridable function used to unregister an object as managed by the significance manager
```

<a id="sym-745025"></a>

## USignificanceManager::UnregisterAll

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 127 · prototype

```
UE_API void USignificanceManager::UnregisterAll(FName Tag)
```

[Разбор связанной реализации](symbols-0745.md#sym-744990)

Комментарий исходника

```
Unregisters all objects with the specified tag.
```

<a id="sym-745026"></a>

## USignificanceManager::GetManagedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 130 · prototype

```
UE_API const TArray<FManagedObjectInfo * > & USignificanceManager::GetManagedObjects(FName Tag) const
```

Комментарий исходника

```
Returns objects of specified tag, Tag must be specified or else an empty array will be returned
```

<a id="sym-745027"></a>

## USignificanceManager::GetManagedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 133 · prototype

```
UE_API void USignificanceManager::GetManagedObjects(TArray<FManagedObjectInfo * > & OutManagedObjects,bool bInSignificanceOrder=false) const
```

Комментарий исходника

```
Returns all managed objects regardless of tag
```

<a id="sym-745028"></a>

## USignificanceManager::GetManagedObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 136 · prototype

```
UE_API USignificanceManager::FManagedObjectInfo * USignificanceManager::GetManagedObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744993)

Комментарий исходника

```
Returns the managed object for the passed-in object, if any. Otherwise returns nullptr
```

<a id="sym-745029"></a>

## USignificanceManager::GetManagedObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 139 · prototype

```
UE_API const USignificanceManager::FManagedObjectInfo * USignificanceManager::GetManagedObject(const UObject * Object) const
```

Комментарий исходника

```
Returns the managed object for the passed-in object, if any. Otherwise returns nullptr
```

<a id="sym-745030"></a>

## USignificanceManager::GetSignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 142 · prototype

```
UE_API float USignificanceManager::GetSignificance(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744996)

Комментарий исходника

```
Returns the significance value for a given object, returns 0 if object is not managed
```

<a id="sym-745031"></a>

## USignificanceManager::QuerySignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 145 · prototype

```
UE_API bool USignificanceManager::QuerySignificance(const UObject * Object,float & OutSignificance) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744997)

Комментарий исходника

```
Returns true if the object is being tracked, placing the significance value in OutSignificance (or 0 if object is not managed)
```

<a id="sym-745032"></a>

## USignificanceManager::Get

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 148 · prototype

```
UE_API USignificanceManager * USignificanceManager::Get(const UWorld * World)
```

[Разбор связанной реализации](symbols-0745.md#sym-744998)

Комментарий исходника

```
Returns the significance manager for the specified World
```

<a id="sym-745033"></a>

## USignificanceManager::Get

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 152 · function

```
T * USignificanceManager::Get(const UWorld * World)
```

AST · строки 152–155

```
154 Возвращает CastChecked<T>(Get(World), ECastCheckedType::NullAllowed)
```

<a id="sym-745034"></a>

## USignificanceManager::GetViewpoints

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 158 · function

```
const TArray<FTransform> & USignificanceManager::GetViewpoints() const
```

Границы Ctags · строки 158–158

```
158 Возвращает Viewpoints
```

<a id="sym-745035"></a>

## USignificanceManager::AddReferencedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 160 · prototype

```
UE_API void USignificanceManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0745.md#sym-744987)

<a id="sym-745036"></a>

## USignificanceManager::RegisterManagedObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 164 · prototype

```
UE_API void USignificanceManager::RegisterManagedObject(FManagedObjectInfo * ObjectInfo)
```

[Разбор связанной реализации](symbols-0745.md#sym-744986)

Комментарий исходника

```
Internal function that takes the managed object info and registers it with the significance manager
```

<a id="sym-745037"></a>

## USignificanceManager::OnShowDebugInfo

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Public/SignificanceManager.h, строка 167 · prototype

```
UE_API void USignificanceManager::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0746.md#sym-745002)

Комментарий исходника

```
Callback function registered with HUD to supply debug info when ShowDebug SignificanceManager has been entered on the console
```

<a id="sym-745038"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(IModuleInterface,SkeletalMerging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-745039"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalMeshMerge)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-745040"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::FMergedBoneHierarchy

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 23 · function

```
UE::SkeletonMerging::FMergedBoneHierarchy::FMergedBoneHierarchy(uint32 NumExpectedBones)
```

AST · строки 23–28

```
25 Вызывает BoneNamePose.Reserve(NumExpectedBones)
26 Вызывает PathToBoneNames.Reserve(NumExpectedBones)
27 Вызывает PathHashToBoneNames.Reserve(NumExpectedBones)
```

<a id="sym-745041"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::AddBone

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 30 · function

```
void UE::SkeletonMerging::FMergedBoneHierarchy::AddBone(const FName & BoneName,const FTransform & ReferencePose,uint32 PathHash)
```

AST · строки 30–41

```
33 Вызывает BoneNamePose.Add(BoneName, ReferencePose)
36 Вызывает PathHashToBoneNames.FindOrAdd(PathHash).Add(BoneName)
39 Объявляет — const uint32 BoneHash = GetTypeHash(BoneName);
40 Вызывает PathToBoneNames.Add(BoneName, HashCombine(PathHash, BoneHash))
```

<a id="sym-745042"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::PopulateSkeleton

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 43 · function

```
void UE::SkeletonMerging::FMergedBoneHierarchy::PopulateSkeleton(FReferenceSkeletonModifier & SkeletonModifier)
```

AST · строки 43–58

```
45 Объявляет — const uint32 Zero = 0;
46 Объявляет — const uint32 RootParentHash = HashCombine(Zero, Zero);
49 Объявляет — const TSet<FName>& ChildBoneNames = GetChildBonesForPath(RootParentHash);
50 Вызывает ensure(ChildBoneNames.Num() == 1)
51 Объявляет — const FName RootBoneName = ChildBoneNames.Array()[0];
54 Объявляет — const FMeshBoneInfo BoneInfo(RootBoneName, RootBoneName.ToString(), INDEX_NONE);
55 Вызывает SkeletonModifier.Add(BoneInfo, GetReferencePose(RootBoneName))
57 Вызывает RecursiveAddBones(SkeletonModifier, RootBoneName)
```

<a id="sym-745043"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::GetReferencePose

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 60 · function

```
const FTransform & UE::SkeletonMerging::FMergedBoneHierarchy::GetReferencePose(const FName & InName) const
```

Возвращает результат BoneNamePose.FindChecked с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–60

```
60 Возвращает BoneNamePose.FindChecked(InName)
```

<a id="sym-745044"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::GetBonePathHash

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 61 · function

```
uint32 UE::SkeletonMerging::FMergedBoneHierarchy::GetBonePathHash(const FName & InName) const
```

Возвращает результат PathToBoneNames.FindChecked с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает PathToBoneNames.FindChecked(InName)
```

<a id="sym-745045"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::FindChildBonesForPath

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 62 · function

```
const TSet<FName> * UE::SkeletonMerging::FMergedBoneHierarchy::FindChildBonesForPath(uint32 InPath) const
```

Возвращает результат PathHashToBoneNames.Find с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает PathHashToBoneNames.Find(InPath)
```

<a id="sym-745046"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::GetChildBonesForPath

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 63 · function

```
const TSet<FName> & UE::SkeletonMerging::FMergedBoneHierarchy::GetChildBonesForPath(uint32 InPath) const
```

Возвращает результат PathHashToBoneNames.FindChecked с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–63

```
63 Возвращает PathHashToBoneNames.FindChecked(InPath)
```

<a id="sym-745047"></a>

## UE::SkeletonMerging::FMergedBoneHierarchy::RecursiveAddBones

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 65 · function

```
void UE::SkeletonMerging::FMergedBoneHierarchy::RecursiveAddBones(FReferenceSkeletonModifier & SkeletonModifier,const FName ParentBoneName)
```

AST · строки 65–77

```
67 Объявляет — const uint32 PathHash = GetBonePathHash(ParentBoneName);
68 Если (const TSet<FName>* BoneNamesPtr = FindChildBonesForPath(PathHash))
70   Перебор — for (const FName& ChildBoneName : *BoneNamesPtr)
72     Объявляет — FMeshBoneInfo BoneInfo(ChildBoneName, ChildBoneName.ToString(), SkeletonModifier.FindBoneIndex(ParentBoneName));
73     Вызывает SkeletonModifier.Add(BoneInfo, GetReferencePose(ChildBoneName))
74     Вызывает RecursiveAddBones(SkeletonModifier, ChildBoneName)
```

<a id="sym-745048"></a>

## USkeletalMergingLibrary::MergeSkeletons

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 90 · function

```
USkeleton * USkeletalMergingLibrary::MergeSkeletons(const FSkeletonMergeParams & Params)
```

AST · строки 90–298

```
93 Объявляет — TArray<TObjectPtr<USkeleton>> ToMergeSkeletons;
94 Перебор — for ( TObjectPtr<USkeleton> SkeletonPtr : Params.SkeletonsToMerge)
96   Вызывает ToMergeSkeletons.AddUnique(SkeletonPtr)
100 Объявляет — const int32 NumberOfSkeletons = ToMergeSkeletons.Num();
101 Если (NumberOfSkeletons == 0)
103   Возвращает nullptr
107 Объявляет — const int32 TotalPossibleBones = Algo::Accumulate(ToMergeSkeletons, 0, [](int32 Sum, const USkeleton* Skeleton) { return Sum + Skeleton->GetReferenceSkeleton().GetRawBoneNum(); });
113 Если (TotalPossibleBones == 0)
115   Возвращает nullptr
118 Объявляет — UE::SkeletonMerging::FMergedBoneHierarchy MergedBoneHierarchy(TotalPossibleBones);
121 Объявляет — TMap<FName, uint32> BoneNamesToPathHash;
122 Вызывает BoneNamesToPathHash.Reserve(TotalPossibleBones)
125 Объявляет — TMap<FName, FTransform> BoneNamesToBonePose;
126 Вызывает BoneNamesToBonePose.Reserve(TotalPossibleBones)
129 Объявляет — TMap<uint32, TObjectPtr<USkeletalMeshSocket>> HashToSockets;
131 Объявляет — TMap<uint32, const FVirtualBone*> HashToVirtualBones;
133 Объявляет — TMap<FName, const FCurveMetaData*> UniqueCurveNames;
134 Объявляет — TMap<FName, TSet<FName>> GroupToSlotNames;
135 Объявляет — TMap<FName, TArray<const UBlendProfile*>> UniqueBlendProfiles;
137 Объявляет — bool bMergeSkeletonsFailed = false;
139 Цикл — for (int32 SkeletonIndex = 0; SkeletonIndex < NumberOfSkeletons; ++SkeletonIndex)
141   Объявляет — const USkeleton* Skeleton = ToMergeSkeletons[SkeletonIndex];
142   Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
143   Объявляет — const TArray<FMeshBoneInfo>& Bones = ReferenceSkeleton.GetRawRefBoneInfo();
144   Объявляет — const TArray<FTransform>& BonePoses = ReferenceSkeleton.GetRawRefBonePose();
147   Объявляет — bool bConflictivePoseFound = false;
149   Объявляет — const int32 NumBones = Bones.Num();
150   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
152     Объявляет — const FMeshBoneInfo& Bone = Bones[BoneIndex];
155     Объявляет — const FName ParentName = Bone.ParentIndex != INDEX_NONE ? Bones[Bone.ParentIndex].Name : NAME_None;
156     Объявляет — const uint32 ParentHash = Bone.ParentIndex != INDEX_NONE ? GetTypeHash(ParentName) : 0;
159     Объявляет — const uint32* ParentPath = BoneNamesToPathHash.Find(ParentName);
160     Объявляет — const uint32 ParentPathHash = ParentPath ? *ParentPath : 0;
163     Объявляет — const uint32 BonePathHash = HashCombine(ParentPathHash, ParentHash);
165     Если (Params.bCheckSkeletonsCompatibility)
168       Если (const uint32* ExistingPath = BoneNamesToPathHash.Find(Bone.Name))
170         Объявляет — const uint32 ExistingPathHash = *ExistingPath;
173         Если (ExistingPathHash != BonePathHash)
175           Вызывает UE_LOGF(LogSkeletalMeshMerge, Error, "Failed to merge skeletons. Skeleton %ls has an invalid bone chain.", *Skeleton->GetName())
176           Записывает в bMergeSkeletonsFailed значение true
177           Выходит из ближайшего цикла или switch — break;
181         Если (!bConflictivePoseFound && !BoneNamesToBonePose[Bone.Name].Equals(BonePoses[BoneIndex]))
183           Вызывает UE_LOGF(LogSkeletalMeshMerge, Warning, "Skeleton %ls has a different reference pose, reference pose will be overwritten.", *Skeleton->GetName())
184           Записывает в bConflictivePoseFound значение true
188       Вызывает BoneNamesToBonePose.Add(Bone.Name, BonePoses[BoneIndex])
192     Вызывает BoneNamesToPathHash.Add(Bone.Name, BonePathHash)
195     Вызывает MergedBoneHierarchy.AddBone(Bone.Name, BonePoses[BoneIndex], BonePathHash)
199   Если (Params.bCheckSkeletonsCompatibility && bMergeSkeletonsFailed)
201     Переходит к следующей итерации — continue;
204   Если (Params.bMergeSockets)
206     Перебор — for (const TObjectPtr<USkeletalMeshSocket>& Socket : Skeleton->Sockets)
208       Объявляет — const uint32 Hash = HashCombine(GetTypeHash(Socket->SocketName), GetTypeHash(Socket->BoneName));
209       Вызывает HashToSockets.Add(Hash, Socket)
213   Если (Params.bMergeVirtualBones)
215     Объявляет — const TArray<FVirtualBone>& VirtualBones = Skeleton->GetVirtualBones();
216     Перебор — for (const FVirtualBone& VB : VirtualBones)
218       Объявляет — const uint32 Hash = HashCombine(GetTypeHash(VB.SourceBoneName), GetTypeHash(VB.TargetBoneName));
219       Вызывает HashToVirtualBones.Add(Hash, &VB)
223   Если (Params.bMergeCurveNames)
225     Вызывает Skeleton->ForEachCurveMetaData([&UniqueCurveNames](FName InCurveName, const FCurveMetaData& InCurveMetaData) { UniqueCurveNames.FindOrAdd(InCurveName, &InCurveMetaData); })
231   Если (Params.bMergeAnimSlotGroups)
233     Объявляет — const TArray<FAnimSlotGroup>& SlotGroups = Skeleton->GetSlotGroups();
234     Перебор — for (const FAnimSlotGroup& AnimSlotGroup : SlotGroups)
236       Вызывает GroupToSlotNames.FindOrAdd(AnimSlotGroup.GroupName).Append(AnimSlotGroup.SlotNames)
240   Если (Params.bMergeBlendProfiles)
242     Перебор — for ( const TObjectPtr<UBlendProfile>& BlendProfile : Skeleton->BlendProfiles)
244       Вызывает UniqueBlendProfiles.FindOrAdd(BlendProfile->GetFName()).Add(BlendProfile.Get())
249 Если (bMergeSkeletonsFailed)
251   Вызывает UE_LOGF(LogSkeletalMeshMerge, Error, "Failed to merge skeletons. One or more skeletons with invalid parent chains were found.")
252   Возвращает nullptr
255 Объявляет — USkeleton* GeneratedSkeleton = NewObject<USkeleton>();
259 Объявляет — FReferenceSkeletonModifier Modifier(GeneratedSkeleton);
260 Вызывает MergedBoneHierarchy.PopulateSkeleton(Modifier)
264 Если (Params.bMergeSockets)
266   Объявляет — TArray<TObjectPtr<USkeletalMeshSocket>> Sockets;
267   Вызывает HashToSockets.GenerateValueArray(Sockets)
268   Вызывает AddSockets(GeneratedSkeleton, Sockets)
272 Если (Params.bMergeVirtualBones)
274   Объявляет — TArray<const FVirtualBone*> VirtualBones;
275   Вызывает HashToVirtualBones.GenerateValueArray(VirtualBones)
276   Вызывает AddVirtualBones(GeneratedSkeleton, VirtualBones)
280 Если (Params.bMergeCurveNames)
282   Вызывает AddCurveNames(GeneratedSkeleton, UniqueCurveNames)
286 Если (Params.bMergeBlendProfiles)
288   Вызывает AddBlendProfiles(GeneratedSkeleton, UniqueBlendProfiles)
292 Если (Params.bMergeAnimSlotGroups)
294   Вызывает AddAnimationSlotGroups(GeneratedSkeleton, GroupToSlotNames)
297 Возвращает GeneratedSkeleton
```

<a id="sym-745049"></a>

## USkeletalMergingLibrary::MergeSkeletons::__anonb4025f710102

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 108 · function

```
USkeletalMergingLibrary::MergeSkeletons::__anonb4025f710102(int32 Sum, const USkeleton* Skeleton)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — []
109 Возвращает Sum + Skeleton->GetReferenceSkeleton().GetRawBoneNum()
```

<a id="sym-745050"></a>

## USkeletalMergingLibrary::MergeSkeletons::__anonb4025f710202

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 226 · function

```
USkeletalMergingLibrary::MergeSkeletons::__anonb4025f710202(FName InCurveName, const FCurveMetaData& InCurveMetaData)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&UniqueCurveNames]
227 Вызывает UniqueCurveNames.FindOrAdd(InCurveName, &InCurveMetaData)
```

<a id="sym-745051"></a>

## USkeletalMergingLibrary::AddSockets

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 300 · function

```
void USkeletalMergingLibrary::AddSockets(USkeleton * InSkeleton,const TArray<TObjectPtr<USkeletalMeshSocket>> & InSockets)
```

AST · строки 300–318

```
302 Перебор — for (const TObjectPtr<USkeletalMeshSocket>& MergeSocket : InSockets)
304   Объявляет — USkeletalMeshSocket* NewSocket = NewObject<USkeletalMeshSocket>(InSkeleton);
305   Если (NewSocket != nullptr)
307     Вызывает InSkeleton->Sockets.Add(NewSocket)
310     Записывает в NewSocket->SocketName значение MergeSocket->SocketName
311     Записывает в NewSocket->BoneName значение MergeSocket->BoneName
312     Записывает в NewSocket->RelativeLocation значение MergeSocket->RelativeLocation
313     Записывает в NewSocket->RelativeRotation значение MergeSocket->RelativeRotation
314     Записывает в NewSocket->RelativeScale значение MergeSocket->RelativeScale
315     Записывает в NewSocket->bForceAlwaysAnimated значение MergeSocket->bForceAlwaysAnimated
```

<a id="sym-745052"></a>

## USkeletalMergingLibrary::AddVirtualBones

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 320 · function

```
void USkeletalMergingLibrary::AddVirtualBones(USkeleton * InSkeleton,const TArray<const FVirtualBone * > & InVirtualBones)
```

AST · строки 320–326

```
322 Перебор — for (const FVirtualBone* VirtualBone : InVirtualBones)
324   Вызывает InSkeleton->AddNewNamedVirtualBone(VirtualBone->SourceBoneName, VirtualBone->TargetBoneName, VirtualBone->VirtualBoneName)
```

<a id="sym-745053"></a>

## USkeletalMergingLibrary::AddCurveNames

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 328 · function

```
void USkeletalMergingLibrary::AddCurveNames(USkeleton * InSkeleton,const TMap<FName,const FCurveMetaData * > & InCurves)
```

AST · строки 328–344

```
330 Перебор — for(const TPair<FName, const FCurveMetaData*>& CurveMetaDataPair : InCurves)
332   Если (CurveMetaDataPair.Value)
334     Вызывает InSkeleton->AddCurveMetaData(CurveMetaDataPair.Key, false)
336     Объявляет — FCurveMetaData& SkeletonCurveMetaData = *InSkeleton->GetCurveMetaData(CurveMetaDataPair.Key);
337     Записывает в SkeletonCurveMetaData значение *CurveMetaDataPair.Value
338     Перебор — for (FBoneReference& BoneReference : SkeletonCurveMetaData.LinkedBones)
340       Вызывает BoneReference.Initialize(InSkeleton)
```

<a id="sym-745054"></a>

## USkeletalMergingLibrary::AddBlendProfiles

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 346 · function

```
void USkeletalMergingLibrary::AddBlendProfiles(USkeleton * InSkeleton,const TMap<FName,TArray<const UBlendProfile * >> & InBlendProfiles)
```

AST · строки 346–373

```
348 Перебор — for (const TPair<FName, TArray<const UBlendProfile*>>& BlendProfilesPair : InBlendProfiles)
350   Объявляет — const TArray<const UBlendProfile*>& BlendProfiles = BlendProfilesPair.Value;
351   Объявляет — UBlendProfile* MergedBlendProfile = InSkeleton->CreateNewBlendProfile(BlendProfilesPair.Key);
353   Цикл — for (int32 ProfileIndex = 0; ProfileIndex < BlendProfiles.Num(); ++ProfileIndex)
355     Объявляет — const UBlendProfile* Profile = BlendProfiles[ProfileIndex];
356     Записывает в MergedBlendProfile->Mode значение ProfileIndex == 0 ? Profile->Mode : MergedBlendProfile->Mode
359     Вызывает ensure(MergedBlendProfile->Mode == Profile->Mode)
361     Перебор — for (const FBlendProfileBoneEntry& Entry : Profile->ProfileEntries)
364       Вызывает ensure(!MergedBlendProfile->ProfileEntries.ContainsByPredicate([Entry](const FBlendProfileBoneEntry& InEntry) { return InEntry.BoneReference.BoneName == Entry.BoneReference.BoneName; }))
369       Вызывает MergedBlendProfile->SetBoneBlendScale(Entry.BoneReference.BoneName, Entry.BlendScale, false, true)
```

<a id="sym-745055"></a>

## USkeletalMergingLibrary::AddBlendProfiles::__anonb4025f710302

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 365 · function

```
USkeletalMergingLibrary::AddBlendProfiles::__anonb4025f710302(const FBlendProfileBoneEntry& InEntry)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [Entry]
366 Возвращает InEntry.BoneReference.BoneName == Entry.BoneReference.BoneName
```

<a id="sym-745056"></a>

## USkeletalMergingLibrary::AddAnimationSlotGroups

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 375 · function

```
void USkeletalMergingLibrary::AddAnimationSlotGroups(USkeleton * InSkeleton,const TMap<FName,TSet<FName>> & InSlotGroupsNames)
```

AST · строки 375–385

```
377 Перебор — for (const TPair<FName, TSet<FName>>& SlotGroupNamePair : InSlotGroupsNames)
379   Вызывает InSkeleton->AddSlotGroupName(SlotGroupNamePair.Key)
380   Перебор — for (const FName& SlotName : SlotGroupNamePair.Value)
382     Вызывает InSkeleton->SetSlotGroupName(SlotName, SlotGroupNamePair.Key)
```

<a id="sym-745057"></a>

## USkeletalMergingLibrary::MergeMeshes

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 387 · function

```
USkeletalMesh * USkeletalMergingLibrary::MergeMeshes(const FSkeletalMeshMergeParams & Params)
```

AST · строки 387–482

```
389 Объявляет — TArray<USkeletalMesh*> MeshesToMergeCopy = Params.MeshesToMerge;
390 Вызывает MeshesToMergeCopy.RemoveAll([](USkeletalMesh* InMesh) { return InMesh == nullptr; })
395 Если (MeshesToMergeCopy.Num() <= 1)
397   Вызывает UE_LOGF(LogTemp, Warning, "Must provide multiple valid Skeletal Meshes in order to perform a merge.")
398   Возвращает nullptr
401 Объявляет — EMeshBufferAccess BufferAccess = Params.bNeedsCpuAccess ? EMeshBufferAccess::ForceCPUAndGPU : EMeshBufferAccess::Default;
405 Объявляет — bool bRunDuplicateCheck = false;
406 Объявляет — USkeletalMesh* BaseMesh = NewObject<USkeletalMesh>();
408 Если (Params.Skeleton && Params.bSkeletonBefore)
410   Вызывает BaseMesh->SetSkeleton(Params.Skeleton)
411   Записывает в bRunDuplicateCheck значение true
413   Перебор — for (USkeletalMeshSocket* Socket : BaseMesh->GetMeshOnlySocketList())
415     Если (Socket)
417       Вызывает UE_LOGF(LogTemp, Warning, "SkelMeshSocket: %ls", *(Socket->SocketName.ToString()))
421   Перебор — for (USkeletalMeshSocket* Socket : BaseMesh->GetSkeleton()->Sockets)
423     Если (Socket)
425       Вызывает UE_LOGF(LogTemp, Warning, "SkelSocket: %ls", *(Socket->SocketName.ToString()))
430 Объявляет — FSkelMeshMergeUVTransformMapping Mapping;
431 Записывает в Mapping.UVTransformsPerMesh значение Params.UVTransformsPerMesh
432 Объявляет — FSkeletalMeshMerge Merger(BaseMesh, MeshesToMergeCopy, Params.MeshSectionMappings, Params.StripTopLODS, BufferAccess, &Mapping);
433 Если (!Merger.DoMerge())
435   Вызывает UE_LOGF(LogTemp, Warning, "Merge failed!")
436   Возвращает nullptr
439 Если (Params.Skeleton && !Params.bSkeletonBefore)
441   Вызывает BaseMesh->SetSkeleton(Params.Skeleton)
444 Если (bRunDuplicateCheck)
446   Объявляет — TArray<FName> SkelMeshSockets;
447   Объявляет — TArray<FName> SkelSockets;
449   Перебор — for (USkeletalMeshSocket* Socket : BaseMesh->GetMeshOnlySocketList())
451     Если (Socket)
453       Вызывает SkelMeshSockets.Add(Socket->GetFName())
454       Вызывает UE_LOGF(LogTemp, Warning, "SkelMeshSocket: %ls", *(Socket->SocketName.ToString()))
458   Перебор — for (USkeletalMeshSocket* Socket : BaseMesh->GetSkeleton()->Sockets)
460     Если (Socket)
462       Вызывает SkelSockets.Add(Socket->GetFName())
463       Вызывает UE_LOGF(LogTemp, Warning, "SkelSocket: %ls", *(Socket->SocketName.ToString()))
467   Объявляет — TSet<FName> UniqueSkelMeshSockets;
468   Объявляет — TSet<FName> UniqueSkelSockets;
470   Вызывает UniqueSkelMeshSockets.Append(SkelMeshSockets)
471   Вызывает UniqueSkelSockets.Append(SkelSockets)
473   Объявляет — int32 Total = SkelSockets.Num() + SkelMeshSockets.Num();
474   Объявляет — int32 UniqueTotal = UniqueSkelMeshSockets.Num() + UniqueSkelSockets.Num();
476   Вызывает UE_LOGF(LogTemp, Warning, "SkelMeshSocketCount: %d | SkelSocketCount: %d | Combined: %d", SkelMeshSockets.Num(), SkelSockets.Num(), Total)
477   Вызывает UE_LOGF(LogTemp, Warning, "SkelMeshSocketCount: %d | SkelSocketCount: %d | Combined: %d", UniqueSkelMeshSockets.Num(), UniqueSkelSockets.Num(), UniqueTotal)
478   Вызывает UE_LOGF(LogTemp, Warning, "Found Duplicates: %ls", *((Total != UniqueTotal) ? FString("True") : FString("False")))
481 Возвращает BaseMesh
```

<a id="sym-745058"></a>

## USkeletalMergingLibrary::MergeMeshes::__anonb4025f710402

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Private/SkeletalMergingLibrary.cpp, строка 391 · function

```
USkeletalMergingLibrary::MergeMeshes::__anonb4025f710402(USkeletalMesh* InMesh)
```

Лямбда AST · строки 391–393

```
390 Захват лямбды — []
392 Возвращает InMesh == nullptr
```

<a id="sym-745059"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMeshMerge,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-745060"></a>

## FSkeletalMeshMergeParams::FSkeletalMeshMergeParams

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 21 · function

```
GENERATED_USTRUCT_BODY () FSkeletalMeshMergeParams::FSkeletalMeshMergeParams()
```

AST · строки 21–30

```
23 Записывает в MeshSectionMappings значение TArray<FSkelMeshMergeSectionMapping>()
24 Записывает в UVTransformsPerMesh значение TArray<FSkelMeshMergeMeshUVTransforms>()
26 Записывает в StripTopLODS значение 0
27 Записывает в bNeedsCpuAccess значение false
28 Записывает в bSkeletonBefore значение false
29 Записывает в Skeleton значение nullptr
```

<a id="sym-745061"></a>

## FSkeletonMergeParams::GENERATED_USTRUCT_BODY

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 69 · prototype

```
FSkeletonMergeParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-745062"></a>

## USkeletalMergingLibrary::MergeMeshes

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 113 · prototype

```
UE_API class USkeletalMesh * USkeletalMergingLibrary::MergeMeshes(const FSkeletalMeshMergeParams & Params)
```

[Разбор связанной реализации](symbols-0746.md#sym-745057)

Комментарий исходника

```
Merges the given meshes into a single mesh.
@return The merged mesh (will be invalid if the merge failed).
```

<a id="sym-745063"></a>

## USkeletalMergingLibrary::MergeSkeletons

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 120 · prototype

```
UE_API class USkeleton * USkeletalMergingLibrary::MergeSkeletons(const FSkeletonMergeParams & Params)
```

[Разбор связанной реализации](symbols-0746.md#sym-745048)

Комментарий исходника

```
Merges the skeletons for the provided meshes into a single skeleton.
@return The merged Skeleton
```

<a id="sym-745064"></a>

## USkeletalMergingLibrary::AddSockets

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 123 · prototype

```
UE_API void USkeletalMergingLibrary::AddSockets(USkeleton * InSkeleton,const TArray<TObjectPtr<class USkeletalMeshSocket>> & InSockets)
```

[Разбор связанной реализации](symbols-0746.md#sym-745051)

<a id="sym-745065"></a>

## USkeletalMergingLibrary::AddVirtualBones

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 124 · prototype

```
UE_API void USkeletalMergingLibrary::AddVirtualBones(USkeleton * InSkeleton,const TArray<const struct FVirtualBone * > & InVirtualBones)
```

[Разбор связанной реализации](symbols-0746.md#sym-745052)

<a id="sym-745066"></a>

## USkeletalMergingLibrary::AddCurveNames

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 125 · prototype

```
UE_API void USkeletalMergingLibrary::AddCurveNames(USkeleton * InSkeleton,const TMap<FName,const struct FCurveMetaData * > & InCurves)
```

[Разбор связанной реализации](symbols-0746.md#sym-745053)

<a id="sym-745067"></a>

## USkeletalMergingLibrary::AddBlendProfiles

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 126 · prototype

```
UE_API void USkeletalMergingLibrary::AddBlendProfiles(USkeleton * InSkeleton,const TMap<FName,TArray<const class UBlendProfile * >> & InBlendProfiles)
```

[Разбор связанной реализации](symbols-0746.md#sym-745054)

<a id="sym-745068"></a>

## USkeletalMergingLibrary::AddAnimationSlotGroups

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/Public/SkeletalMergingLibrary.h, строка 127 · prototype

```
UE_API void USkeletalMergingLibrary::AddAnimationSlotGroups(USkeleton * InSkeleton,const TMap<FName,TSet<FName>> & InSlotGroupsNames)
```

[Разбор связанной реализации](symbols-0746.md#sym-745056)

<a id="sym-745069"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetDisplayName

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.cpp, строка 13 · function

```
FText UAssetDefinition_SmartObjectDefinition::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_SmartObjectDefinition", "SmartObject Definition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("AssetTypeActions_SmartObjectDefinition", "SmartObject Definition")
```

<a id="sym-745070"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetColor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.cpp, строка 18 · function

```
FLinearColor UAssetDefinition_SmartObjectDefinition::GetAssetColor() const
```

AST · строки 18–21

```
20 Возвращает FSmartObjectEditorStyle::TypeColor
```

<a id="sym-745071"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetClass

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.cpp, строка 23 · function

```
TSoftClassPtr<> UAssetDefinition_SmartObjectDefinition::GetAssetClass() const
```

Возвращает результат USmartObjectDefinition::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает USmartObjectDefinition::StaticClass()
```

<a id="sym-745072"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetCategories

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.cpp, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SmartObjectDefinition::GetAssetCategories() const
```

AST · строки 28–32

```
30 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::AI, LOCTEXT("AssetDefinition_SmartObjectDefinitionSubMenu", "NPC"), ECategoryMenuType::Section) };
31 Возвращает Categories
```

<a id="sym-745073"></a>

## UAssetDefinition_SmartObjectDefinition::OpenAssets

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.cpp, строка 34 · function

```
EAssetCommandResult UAssetDefinition_SmartObjectDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 34–45

```
36 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
38 Перебор — for (USmartObjectDefinition* Definition : OpenArgs.LoadObjects<USmartObjectDefinition>())
40   Объявляет — USmartObjectAssetEditor* AssetEditor = NewObject<USmartObjectAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
41   Вызывает AssetEditor->SetObjectToEdit(Definition)
42   Вызывает AssetEditor->Initialize()
44 Возвращает EAssetCommandResult::Handled
```

<a id="sym-745074"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetDisplayName

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.h, строка 15 · prototype

```
FText UAssetDefinition_SmartObjectDefinition::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745069)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-745075"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetColor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_SmartObjectDefinition::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745070)

<a id="sym-745076"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetClass

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_SmartObjectDefinition::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-745077"></a>

## UAssetDefinition_SmartObjectDefinition::GetAssetCategories

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SmartObjectDefinition::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745072)

<a id="sym-745078"></a>

## UAssetDefinition_SmartObjectDefinition::OpenAssets

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/AssetDefinition_SmartObjectDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_SmartObjectDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745073)

<a id="sym-745079"></a>

## FSmartObjectDefinitionDataStructDetails::FSmartObjectDefinitionDataStructDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 31 · function

```
FSmartObjectDefinitionDataStructDetails::FSmartObjectDefinitionDataStructDetails(TSharedPtr<IPropertyHandle> InStructProperty,const FGuid InID)
```

AST · строки 31–35

```
32 Инициализирует — : FInstancedStructDataDetails(InStructProperty) , ID(InID)
34 Пустое тело функции.
```

<a id="sym-745080"></a>

## FSmartObjectDefinitionDataStructDetails::OnChildRowAdded

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 37 · function

```
void FSmartObjectDefinitionDataStructDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 37–47

```
39 Если (ID.IsValid())
41   Объявляет — TSharedPtr<IPropertyHandle> ChildPropHandle = ChildRow.GetPropertyHandle();
42   Вызывает check(ChildPropHandle.IsValid())
45   Вызывает ChildPropHandle->SetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName, LexToString(ID))
```

<a id="sym-745081"></a>

## FSmartObjectDefinitionDataStructFilter::IsStructAllowed

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 66 · function

```
bool FSmartObjectDefinitionDataStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 66–88

```
68 Перебор — for (const UScriptStruct* DisallowedStruct : DisallowedStructs)
70   Если (InStruct->IsChildOf(DisallowedStruct))
72     Возвращает false
76 Если (InStruct == BaseStruct)
78   Возвращает bAllowBaseStruct
81 Если (InStruct->HasMetaData(TEXT("Hidden")))
83   Возвращает false
87 Возвращает !BaseStruct || InStruct->IsChildOf(BaseStruct)
```

<a id="sym-745082"></a>

## FSmartObjectDefinitionDataStructFilter::IsUnloadedStructAllowed

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 90 · function

```
bool FSmartObjectDefinitionDataStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–94

```
93 Возвращает false
```

<a id="sym-745083"></a>

## FSmartObjectDefinitionDataProxyDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 100 · function

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectDefinitionDataProxyDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSmartObjectDefinitionDataProxyDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает MakeShareable(new FSmartObjectDefinitionDataProxyDetails)
```

<a id="sym-745084"></a>

## FSmartObjectDefinitionDataProxyDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 105 · function

```
void FSmartObjectDefinitionDataProxyDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 105–204

```
107 Записывает в StructProperty значение StructPropertyHandle
108 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities()
110 Записывает в DataPropertyHandle значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSmartObjectDefinitionDataProxy, Data))
111 Вызывает check(DataPropertyHandle)
114 Объявляет — const FGuid ItemID = GetItemID();
115 Объявляет — TSharedPtr<FSmartObjectViewModel> ViewModel = GetViewModel();
117 Вызывает HeaderRow .WholeRowContent() .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(FMargin(4,1)) .BorderImage_Lambda([ViewModel, ItemID]() { bool bSelected = false; if (ViewModel.IsValid()) { bSelected = ViewModel->IsSelected(ItemID); } return bSelected ? FSmartObjectEditorStyle::Get().GetBrush("ItemSelection") : nullptr; }) .OnMouseButtonDown_Lambda([ViewModel, ItemID](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { const bool bToggleSelection = MouseEvent.IsShiftDown() || MouseEvent.IsControlDown(); if (ViewModel.IsValid()) { if (bToggleSelection) { if (ViewModel->IsSelected(ItemID)) { ViewModel->RemoveFromSelection(ItemID); } else { ViewModel->AddToSelection(ItemID); } } else { ViewModel->SetSelection({ ItemID }); } } } return FReply::Unhandled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 4, 0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("SCS.Component")) .ColorAndOpacity(FColor(255,255,255,128)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(ComboButton, SComboButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .OnGetMenuContent(this, &FSmartObjectDefinitionDataProxyDetails::GenerateStructPicker) .ContentPadding(0.f) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FSmartObjectDefinitionDataProxyDetails::GetDefinitionDataName) .ToolTipText(LOCTEXT("SelectDefinitionDataType", "Select Definition Data Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ StructProperty->CreateDefaultPropertyButtonWidgets() ] ] ] .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FSmartObjectDefinitionDataProxyDetails::OnCopy))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FSmartObjectDefinitionDataProxyDetails::OnPaste)))
```

<a id="sym-745085"></a>

## FSmartObjectDefinitionDataProxyDetails::CustomizeHeader::__anon3c5972950102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 124 · function

```
FSmartObjectDefinitionDataProxyDetails::CustomizeHeader::__anon3c5972950102()
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — [ViewModel, ItemID]
125 Объявляет — bool bSelected = false;
126 Если (ViewModel.IsValid())
128   Записывает в bSelected значение ViewModel->IsSelected(ItemID)
130 Возвращает bSelected ? FSmartObjectEditorStyle::Get().GetBrush("ItemSelection") : nullptr
```

<a id="sym-745086"></a>

## FSmartObjectDefinitionDataProxyDetails::CustomizeHeader::__anon3c5972950202

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 133 · function

```
FSmartObjectDefinitionDataProxyDetails::CustomizeHeader::__anon3c5972950202(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 133–157

```
132 Захват лямбды — [ViewModel, ItemID]
134 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
136   Объявляет — const bool bToggleSelection = MouseEvent.IsShiftDown() || MouseEvent.IsControlDown();
137   Если (ViewModel.IsValid())
139     Если (bToggleSelection)
141       Если (ViewModel->IsSelected(ItemID))
143         Вызывает ViewModel->RemoveFromSelection(ItemID)
145       Иначе
147         Вызывает ViewModel->AddToSelection(ItemID)
150     Иначе
152       Вызывает ViewModel->SetSelection({ ItemID })
156 Возвращает FReply::Unhandled()
```

<a id="sym-745087"></a>

## FSmartObjectDefinitionDataProxyDetails::GetDefinitionDataName

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 206 · function

```
FText FSmartObjectDefinitionDataProxyDetails::GetDefinitionDataName() const
```

AST · строки 206–226

```
208 Вызывает check(StructProperty)
210 Объявляет — const UScriptStruct* Struct = nullptr;
211 Вызывает StructProperty->EnumerateConstRawData([&Struct](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { Struct = static_cast<const FSmartObjectDefinitionDataProxy*>(RawData)->Data.GetScriptStruct(); return false; // stop } return true; })
221 Если (Struct)
223   Возвращает Struct->GetDisplayNameText()
225 Возвращает LOCTEXT("None", "None")
```

<a id="sym-745088"></a>

## FSmartObjectDefinitionDataProxyDetails::GetDefinitionDataName::__anon3c5972950302

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 212 · function

```
FSmartObjectDefinitionDataProxyDetails::GetDefinitionDataName::__anon3c5972950302(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 212–219

```
211 Захват лямбды — [&Struct]
213 Если (RawData)
215   Записывает в Struct значение static_cast<const FSmartObjectDefinitionDataProxy*>(RawData)->Data.GetScriptStruct()
216   Возвращает false
218 Возвращает true
```

<a id="sym-745089"></a>

## FSmartObjectDefinitionDataProxyDetails::GetItemID

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 228 · function

```
FGuid FSmartObjectDefinitionDataProxyDetails::GetItemID() const
```

AST · строки 228–242

```
231 Объявляет — FGuid ItemID;
232 Вызывает StructProperty->EnumerateConstRawData([&ItemID](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { ItemID = static_cast<const FSmartObjectDefinitionDataProxy*>(RawData)->ID; return false; // stop } return true; })
241 Возвращает ItemID
```

<a id="sym-745090"></a>

## FSmartObjectDefinitionDataProxyDetails::GetItemID::__anon3c5972950402

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 233 · function

```
FSmartObjectDefinitionDataProxyDetails::GetItemID::__anon3c5972950402(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 233–240

```
232 Захват лямбды — [&ItemID]
234 Если (RawData)
236   Записывает в ItemID значение static_cast<const FSmartObjectDefinitionDataProxy*>(RawData)->ID
237   Возвращает false
239 Возвращает true
```

<a id="sym-745091"></a>

## FSmartObjectDefinitionDataProxyDetails::GetViewModel

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 244 · function

```
TSharedPtr<FSmartObjectViewModel> FSmartObjectDefinitionDataProxyDetails::GetViewModel() const
```

AST · строки 244–265

```
246 Объявляет — const USmartObjectDefinition* Definition = nullptr;
248 Объявляет — TArray<UObject*> OuterObjects;
249 Вызывает StructProperty->GetOuterObjects(OuterObjects)
250 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < OuterObjects.Num(); ObjectIdx++)
252   Если (const USmartObjectDefinition* OuterDefinition = Cast<USmartObjectDefinition>(OuterObjects[ObjectIdx]))
254     Записывает в Definition значение OuterDefinition
255     Выходит из ближайшего цикла или switch — break;
257   Если (const USmartObjectDefinition* OuterDefinition = OuterObjects[ObjectIdx]->GetTypedOuter<USmartObjectDefinition>())
259     Записывает в Definition значение OuterDefinition
260     Выходит из ближайшего цикла или switch — break;
264 Возвращает FSmartObjectViewModel::Get(Definition)
```

<a id="sym-745092"></a>

## FSmartObjectDefinitionDataProxyDetails::OnCopy

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 267 · function

```
void FSmartObjectDefinitionDataProxyDetails::OnCopy() const
```

AST · строки 267–274

```
269 Объявляет — FString Value;
270 Если (StructProperty->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
272   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-745093"></a>

## FSmartObjectDefinitionDataProxyDetails::OnPaste

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 276 · function

```
void FSmartObjectDefinitionDataProxyDetails::OnPaste() const
```

AST · строки 276–310

```
278 Объявляет — FString PastedText;
279 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
281 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteDefinitionData", "Paste Definition Data"));
283 Вызывает StructProperty->NotifyPreChange()
285 Если (StructProperty->SetValueFromFormattedString(PastedText, EPropertyValueSetFlags::InstanceObjects) == FPropertyAccess::Success)
288   Вызывает StructProperty->EnumerateRawData([](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { FSmartObjectDefinitionDataProxy& DataItem = *static_cast<FSmartObjectDefinitionDataProxy*>(RawData); DataItem.ID = FGuid::NewGuid(); } return true; })
298   Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
299   Вызывает StructProperty->NotifyFinishedChangingProperties()
301   Если (PropUtils)
303     Вызывает PropUtils->ForceRefresh()
306 Иначе
308   Вызывает Transaction.Cancel()
```

<a id="sym-745094"></a>

## FSmartObjectDefinitionDataProxyDetails::OnPaste::__anon3c5972950502

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 289 · function

```
FSmartObjectDefinitionDataProxyDetails::OnPaste::__anon3c5972950502(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 289–296

```
288 Захват лямбды — []
290 Если (RawData)
292   Объявляет — FSmartObjectDefinitionDataProxy& DataItem = *static_cast<FSmartObjectDefinitionDataProxy*>(RawData);
293   Записывает в DataItem.ID значение FGuid::NewGuid()
295 Возвращает true
```

<a id="sym-745095"></a>

## FSmartObjectDefinitionDataProxyDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 312 · function

```
void FSmartObjectDefinitionDataProxyDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 312–318

```
314 Вызывает check(DataPropertyHandle)
316 Объявляет — const TSharedRef<FSmartObjectDefinitionDataStructDetails> DataDetails = MakeShared<FSmartObjectDefinitionDataStructDetails>(DataPropertyHandle, GetItemID());
317 Вызывает StructBuilder.AddCustomBuilder(DataDetails)
```

<a id="sym-745096"></a>

## FSmartObjectDefinitionDataProxyDetails::GenerateStructPicker

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 320 · function

```
TSharedRef<SWidget> FSmartObjectDefinitionDataProxyDetails::GenerateStructPicker()
```

AST · строки 320–381

```
322 Объявляет — static const FName NAME_ExcludeBaseStruct = "ExcludeBaseStruct";
323 Объявляет — static const FName NAME_HideViewOptions = "HideViewOptions";
324 Объявляет — static const FName NAME_ShowTreeView = "ShowTreeView";
325 Объявляет — static const FName NAME_DisallowedStructs = "DisallowedStructs";
327 Объявляет — const bool bExcludeBaseStruct = DataPropertyHandle->HasMetaData(NAME_ExcludeBaseStruct);
328 Объявляет — const bool bAllowNone = !(DataPropertyHandle->GetMetaDataProperty()->PropertyFlags & CPF_NoClear);
329 Объявляет — const bool bHideViewOptions = DataPropertyHandle->HasMetaData(NAME_HideViewOptions);
330 Объявляет — const bool bShowTreeView = DataPropertyHandle->HasMetaData(NAME_ShowTreeView);
332 Объявляет — TSharedRef<FSmartObjectDefinitionDataStructFilter> StructFilter = MakeShared<FSmartObjectDefinitionDataStructFilter>();
333 Записывает в StructFilter->BaseStruct значение TBaseStructure<FSmartObjectDefinitionData>::Get()
334 Записывает в StructFilter->bAllowBaseStruct значение !bExcludeBaseStruct
336 Цикл — for (TSharedPtr<IPropertyHandle> Handle = DataPropertyHandle; Handle.IsValid(); Handle = Handle->GetParentHandle())
338   Объявляет — const FString& DisallowedStructs = Handle->GetMetaData(NAME_DisallowedStructs);
339   Если (!DisallowedStructs.IsEmpty())
341     Объявляет — TArray<FString> DisallowedStructNames;
342     Вызывает DisallowedStructs.ParseIntoArray(DisallowedStructNames, TEXT(","))
344     Перебор — for (const FString& DisallowedStructName : DisallowedStructNames)
346       Объявляет — UScriptStruct* ScriptStruct = FindObject<UScriptStruct>(nullptr, *DisallowedStructName, EFindObjectFlags::None);
347       Если (ScriptStruct == nullptr)
349         Записывает в ScriptStruct значение LoadObject<UScriptStruct>(nullptr, *DisallowedStructName)
351       Если (ScriptStruct)
353         Вызывает StructFilter->DisallowedStructs.Add(ScriptStruct)
356     Выходит из ближайшего цикла или switch — break;
361 Объявляет — FStructViewerInitializationOptions Options;
362 Записывает в Options.bShowNoneOption значение bAllowNone
363 Записывает в Options.StructFilter значение StructFilter
364 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
365 Записывает в Options.DisplayMode значение bShowTreeView ? EStructViewerDisplayMode::TreeView : EStructViewerDisplayMode::ListView
366 Записывает в Options.bAllowViewOptions значение !bHideViewOptions
368 Объявляет — FOnStructPicked OnPicked(FOnStructPicked::CreateSP(this, &FSmartObjectDefinitionDataProxyDetails::OnStructPicked));
370 Возвращает SNew(SBox) .WidthOverride(280.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500.f) [ FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, OnPicked) ] ]
```

<a id="sym-745097"></a>

## FSmartObjectDefinitionDataProxyDetails::OnStructPicked

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 383 · function

```
void FSmartObjectDefinitionDataProxyDetails::OnStructPicked(const UScriptStruct * InStruct)
```

AST · строки 383–411

```
385 Если (DataPropertyHandle && DataPropertyHandle->IsValidHandle())
387   Объявляет — FScopedTransaction Transaction(LOCTEXT("OnStructPicked", "Set Struct"));
389   Вызывает DataPropertyHandle->NotifyPreChange()
391   Вызывает StructProperty->EnumerateRawData([InStruct](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { InstancedStruct->InitializeAs(InStruct); } return true; })
400   Вызывает DataPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
401   Вызывает DataPropertyHandle->NotifyFinishedChangingProperties()
404   Если (PropUtils.IsValid())
406     Вызывает PropUtils->ForceRefresh()
410 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-745098"></a>

## FSmartObjectDefinitionDataProxyDetails::OnStructPicked::__anon3c5972950602

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.cpp, строка 392 · function

```
FSmartObjectDefinitionDataProxyDetails::OnStructPicked::__anon3c5972950602(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 392–398

```
391 Захват лямбды — [InStruct]
393 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
395   Вызывает InstancedStruct->InitializeAs(InStruct)
397 Возвращает true
```

<a id="sym-745099"></a>

## FSmartObjectDefinitionDataProxyDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectDefinitionDataProxyDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0746.md#sym-745083)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-745100"></a>

## FSmartObjectDefinitionDataProxyDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 25 · prototype

```
void FSmartObjectDefinitionDataProxyDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745084)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-745101"></a>

## FSmartObjectDefinitionDataProxyDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 26 · prototype

```
void FSmartObjectDefinitionDataProxyDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745095)

<a id="sym-745102"></a>

## FSmartObjectDefinitionDataProxyDetails::GetDefinitionDataName

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 30 · prototype

```
FText FSmartObjectDefinitionDataProxyDetails::GetDefinitionDataName() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745087)

<a id="sym-745103"></a>

## FSmartObjectDefinitionDataProxyDetails::OnCopy

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 31 · prototype

```
void FSmartObjectDefinitionDataProxyDetails::OnCopy() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745092)

<a id="sym-745104"></a>

## FSmartObjectDefinitionDataProxyDetails::OnPaste

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 32 · prototype

```
void FSmartObjectDefinitionDataProxyDetails::OnPaste() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745093)

<a id="sym-745105"></a>

## FSmartObjectDefinitionDataProxyDetails::GetViewModel

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 33 · prototype

```
TSharedPtr<FSmartObjectViewModel> FSmartObjectDefinitionDataProxyDetails::GetViewModel() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745091)

<a id="sym-745106"></a>

## FSmartObjectDefinitionDataProxyDetails::GetItemID

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 34 · prototype

```
FGuid FSmartObjectDefinitionDataProxyDetails::GetItemID() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745089)

<a id="sym-745107"></a>

## FSmartObjectDefinitionDataProxyDetails::GenerateStructPicker

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 36 · prototype

```
TSharedRef<SWidget> FSmartObjectDefinitionDataProxyDetails::GenerateStructPicker()
```

[Разбор связанной реализации](symbols-0746.md#sym-745096)

<a id="sym-745108"></a>

## FSmartObjectDefinitionDataProxyDetails::OnStructPicked

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDataProxyDetails.h, строка 37 · prototype

```
void FSmartObjectDefinitionDataProxyDetails::OnStructPicked(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0746.md#sym-745097)

<a id="sym-745109"></a>

## FSmartObjectDefinitionDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDetails.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FSmartObjectDefinitionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSmartObjectDefinitionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FSmartObjectDefinitionDetails)
```

<a id="sym-745110"></a>

## FSmartObjectDefinitionDetails::CustomizeDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDetails.cpp, строка 17 · function

```
void FSmartObjectDefinitionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–51

```
19 Объявляет — const TSharedPtr<IPropertyHandle> SlotsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_STRING_CHECKED(USmartObjectDefinition, Slots));
20 Объявляет — const TSharedPtr<IPropertyHandle> DefinitionDataProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_STRING_CHECKED(USmartObjectDefinition, DefinitionData));
23 Если (IDetailPropertyRow* DefinitionDataRow = DetailBuilder.EditDefaultProperty(DefinitionDataProperty))
25   Операция — DefinitionDataRow->CustomWidget(true) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(DefinitionDataProperty->GetPropertyDisplayName()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ DefinitionDataProperty->CreateDefaultPropertyButtonWidgets() ] ]
46 Объявляет — IDetailCategoryBuilder& SmartObjectCategory = DetailBuilder.EditCategory(TEXT("SmartObject"));
47 Вызывает SmartObjectCategory.SetSortOrder(0)
50 Вызывает MakeArrayCategory(DetailBuilder, "Slots", LOCTEXT("SmartObjectDefinitionSlots", "Slots"), 1, SlotsProperty)
```

<a id="sym-745111"></a>

## FSmartObjectDefinitionDetails::MakeArrayCategory

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDetails.cpp, строка 53 · function

```
void FSmartObjectDefinitionDetails::MakeArrayCategory(IDetailLayoutBuilder & DetailBuilder,FName CategoryName,const FText & DisplayName,int32 SortOrder,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 53–74

```
55 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(CategoryName, DisplayName);
56 Вызывает Category.SetSortOrder(SortOrder)
58 Объявляет — const TSharedRef<SHorizontalBox> HeaderContentWidget = SNew(SHorizontalBox);
59 Операция — HeaderContentWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ PropertyHandle->CreateDefaultPropertyButtonWidgets() ]
65 Вызывает Category.HeaderContent(HeaderContentWidget)
68 Объявляет — const TSharedRef<FDetailArrayBuilder> Builder = MakeShareable(new FDetailArrayBuilder(PropertyHandle.ToSharedRef(), /*InGenerateHeader*/ false, /*InDisplayResetToDefault*/ true, /*InDisplayElementNum*/ false));
69 Вызывает Builder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda([](TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder) { ChildrenBuilder.AddProperty(PropertyHandle); }))
73 Вызывает Category.AddCustomBuilder(Builder, /*bForAdvanced*/ false)
```

<a id="sym-745112"></a>

## FSmartObjectDefinitionDetails::MakeArrayCategory::__anona16904390102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDetails.cpp, строка 70 · function

```
FSmartObjectDefinitionDetails::MakeArrayCategory::__anona16904390102(TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Вызывает ChildrenBuilder.AddProperty(PropertyHandle)
```

<a id="sym-745113"></a>

## FSmartObjectDefinitionDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FSmartObjectDefinitionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0746.md#sym-745109)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-745114"></a>

## FSmartObjectDefinitionDetails::CustomizeDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDetails.h, строка 21 · prototype

```
void FSmartObjectDefinitionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0746.md#sym-745110)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-745115"></a>

## FSmartObjectDefinitionDetails::MakeArrayCategory

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionDetails.h, строка 24 · prototype

```
void FSmartObjectDefinitionDetails::MakeArrayCategory(IDetailLayoutBuilder & DetailBuilder,FName CategoryName,const FText & DisplayName,int32 SortOrder,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745111)

<a id="sym-745116"></a>

## FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionRefParametersDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 18 · function

```
FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionRefParametersDetails(const TSharedPtr<IPropertyHandle> InSmartObjectDefinitionRefStructProperty,const TSharedPtr<IPropertyHandle> InParametersStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils)
```

AST · строки 18–22

```
19 Инициализирует — : FPropertyBagInstanceDataDetails(InParametersStructProperty, InPropUtils, /*bInFixedLayout*/true) , SmartObjectDefinitionRefStructProperty(InSmartObjectDefinitionRefStructProperty)
21 Пустое тело функции.
```

<a id="sym-745117"></a>

## FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionReferenceOverrideProvider::FSmartObjectDefinitionReferenceOverrideProvider

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 27 · function

```
FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionReferenceOverrideProvider::FSmartObjectDefinitionReferenceOverrideProvider(FSmartObjectDefinitionReference & InSmartObjectDefinitionRef)
```

AST · строки 27–30

```
28 Инициализирует — : SmartObjectDefinitionRef(InSmartObjectDefinitionRef)
29 Пустое тело функции.
```

<a id="sym-745118"></a>

## FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionReferenceOverrideProvider::IsPropertyOverridden

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 32 · function

```
bool FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionReferenceOverrideProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат SmartObjectDefinitionRef.IsPropertyOverridden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает SmartObjectDefinitionRef.IsPropertyOverridden(PropertyID)
```

<a id="sym-745119"></a>

## FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionReferenceOverrideProvider::SetPropertyOverride

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 37 · function

```
void FSmartObjectDefinitionRefParametersDetails::FSmartObjectDefinitionReferenceOverrideProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

Передаёт управление SmartObjectDefinitionRef.SetPropertyOverridden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает SmartObjectDefinitionRef.SetPropertyOverridden(PropertyID, bIsOverridden)
```

<a id="sym-745120"></a>

## FSmartObjectDefinitionRefParametersDetails::HasPropertyOverrides

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 46 · function

```
bool FSmartObjectDefinitionRefParametersDetails::HasPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-745121"></a>

## FSmartObjectDefinitionRefParametersDetails::PreChangeOverrides

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 51 · function

```
void FSmartObjectDefinitionRefParametersDetails::PreChangeOverrides()
```

AST · строки 51–55

```
53 Вызывает check(SmartObjectDefinitionRefStructProperty)
54 Вызывает SmartObjectDefinitionRefStructProperty->NotifyPreChange()
```

<a id="sym-745122"></a>

## FSmartObjectDefinitionRefParametersDetails::PostChangeOverrides

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 57 · function

```
void FSmartObjectDefinitionRefParametersDetails::PostChangeOverrides()
```

AST · строки 57–62

```
59 Вызывает check(SmartObjectDefinitionRefStructProperty)
60 Вызывает SmartObjectDefinitionRefStructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
61 Вызывает SmartObjectDefinitionRefStructProperty->NotifyFinishedChangingProperties()
```

<a id="sym-745123"></a>

## FSmartObjectDefinitionRefParametersDetails::EnumeratePropertyBags

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 64 · function

```
void FSmartObjectDefinitionRefParametersDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 64–84

```
66 Вызывает check(SmartObjectDefinitionRefStructProperty)
67 Вызывает SmartObjectDefinitionRefStructProperty->EnumerateRawData([Func](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FSmartObjectDefinitionReference* SmartObjectDefinitionRef = static_cast<FSmartObjectDefinitionReference*>(RawData)) { if (const USmartObjectDefinition* Definition = SmartObjectDefinitionRef->GetSmartObjectDefinition()) { const FInstancedPropertyBag& DefaultParameters = Definition->GetDefaultParameters(); FInstancedPropertyBag& Parameters = SmartObjectDefinitionRef->GetMutableParameters(); FSmartObjectDefinitionReferenceOverrideProvider OverrideProvider(*SmartObjectDefinitionRef); if (!Func(DefaultParameters, Parameters, OverrideProvider)) { return false; } } } return true; })
```

<a id="sym-745124"></a>

## FSmartObjectDefinitionRefParametersDetails::EnumeratePropertyBags::__anon337867680102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 68 · function

```
FSmartObjectDefinitionRefParametersDetails::EnumeratePropertyBags::__anon337867680102(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 68–83

```
67 Захват лямбды — [Func]
69 Если (FSmartObjectDefinitionReference* SmartObjectDefinitionRef = static_cast<FSmartObjectDefinitionReference*>(RawData))
71   Если (const USmartObjectDefinition* Definition = SmartObjectDefinitionRef->GetSmartObjectDefinition())
73     Объявляет — const FInstancedPropertyBag& DefaultParameters = Definition->GetDefaultParameters();
74     Объявляет — FInstancedPropertyBag& Parameters = SmartObjectDefinitionRef->GetMutableParameters();
75     Объявляет — FSmartObjectDefinitionReferenceOverrideProvider OverrideProvider(*SmartObjectDefinitionRef);
76     Если (!Func(DefaultParameters, Parameters, OverrideProvider))
78       Возвращает false
82 Возвращает true
```

<a id="sym-745125"></a>

## FSmartObjectDefinitionReferenceDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 92 · function

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectDefinitionReferenceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSmartObjectDefinitionReferenceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает MakeShareable(new FSmartObjectDefinitionReferenceDetails)
```

<a id="sym-745126"></a>

## FSmartObjectDefinitionReferenceDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 97 · function

```
void FSmartObjectDefinitionReferenceDetails::CustomizeHeader(const TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 97–139

```
99 Записывает в StructPropertyHandle значение InStructPropertyHandle
100 Записывает в PropUtils значение InCustomizationUtils.GetPropertyUtilities()
102 Записывает в ParametersHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSmartObjectDefinitionReference, Parameters))
103 Вызывает check(ParametersHandle)
108 Если (!GIsTransacting)
110   Вызывает SyncParameters()
113 Объявляет — const TSharedPtr<IPropertyHandle> SmartObjectDefinitionProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSmartObjectDefinitionReference, SmartObjectDefinition));
114 Вызывает check(SmartObjectDefinitionProperty.IsValid())
116 Вызывает InHeaderRow .NameContent() [ SmartObjectDefinitionProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(SmartObjectDefinitionProperty) .AllowedClass(USmartObjectDefinition::StaticClass()) .ThumbnailPool(InCustomizationUtils.GetThumbnailPool()) ] .FilterString(SmartObjectDefinitionProperty->GetPropertyDisplayName()) .ShouldAutoExpand(true)
131 Вызывает SmartObjectDefinitionProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this]() { SyncParameters(); }))
138 Вызывает UE::SmartObject::Delegates::OnParametersChanged.AddSP(this, &FSmartObjectDefinitionReferenceDetails::OnParametersChanged)
```

<a id="sym-745127"></a>

## FSmartObjectDefinitionReferenceDetails::CustomizeHeader::__anon337867680202

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 132 · function

```
FSmartObjectDefinitionReferenceDetails::CustomizeHeader::__anon337867680202()
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this]
133 Вызывает SyncParameters()
```

<a id="sym-745128"></a>

## FSmartObjectDefinitionReferenceDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 141 · function

```
void FSmartObjectDefinitionReferenceDetails::CustomizeChildren(const TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 141–146

```
144 Объявляет — const TSharedRef<FSmartObjectDefinitionRefParametersDetails> ParameterInstanceDetails = MakeShareable(new FSmartObjectDefinitionRefParametersDetails(StructPropertyHandle, ParametersHandle, PropUtils));
145 Вызывает InChildrenBuilder.AddCustomBuilder(ParameterInstanceDetails)
```

<a id="sym-745129"></a>

## FSmartObjectDefinitionReferenceDetails::OnParametersChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 148 · function

```
void FSmartObjectDefinitionReferenceDetails::OnParametersChanged(const USmartObjectDefinition & SmartObjectDefinition) const
```

Передаёт управление SyncParameters с аргументами &SmartObjectDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает SyncParameters(&SmartObjectDefinition)
```

<a id="sym-745130"></a>

## FSmartObjectDefinitionReferenceDetails::SyncParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.cpp, строка 153 · function

```
void FSmartObjectDefinitionReferenceDetails::SyncParameters(const USmartObjectDefinition * DefinitionToSync) const
```

AST · строки 153–192

```
155 Вызывает check(StructPropertyHandle.IsValid())
162 Объявляет — TArray<UObject*> OuterObjects;
163 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
165 Объявляет — TArray<void*> RawData;
166 Вызывает StructPropertyHandle->AccessRawData(RawData)
168 Объявляет — bool bDidSync = false;
170 Цикл — for (int32 i = 0; i < RawData.Num(); i++)
172   Если (FSmartObjectDefinitionReference* SmartObjectDefinitionReference = static_cast<FSmartObjectDefinitionReference*>(RawData[i]))
174     Объявляет — const USmartObjectDefinition* Definition = SmartObjectDefinitionReference->GetSmartObjectDefinition();
176     Если ((DefinitionToSync == nullptr || Definition == DefinitionToSync) && SmartObjectDefinitionReference->RequiresParametersSync())
182       Вызывает SmartObjectDefinitionReference->SyncParameters()
183       Записывает в bDidSync значение true
188 Если (bDidSync && PropUtils)
190   Вызывает PropUtils->RequestRefresh()
```

<a id="sym-745131"></a>

## FSmartObjectDefinitionReferenceDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectDefinitionReferenceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0746.md#sym-745125)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-745132"></a>

## FSmartObjectDefinitionReferenceDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.h, строка 21 · prototype

```
void FSmartObjectDefinitionReferenceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745126)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-745133"></a>

## FSmartObjectDefinitionReferenceDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.h, строка 22 · prototype

```
void FSmartObjectDefinitionReferenceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745128)

<a id="sym-745134"></a>

## FSmartObjectDefinitionReferenceDetails::OnParametersChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.h, строка 26 · prototype

```
void FSmartObjectDefinitionReferenceDetails::OnParametersChanged(const USmartObjectDefinition & SmartObjectDefinition) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745129)

<a id="sym-745135"></a>

## FSmartObjectDefinitionReferenceDetails::SyncParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectDefinitionReferenceDetails.h, строка 32 · prototype

```
void FSmartObjectDefinitionReferenceDetails::SyncParameters(const USmartObjectDefinition * DefinitionToSync=nullptr) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745130)

Комментарий исходника

```
Synchronizes parameters with SmartObject Definition asset parameters if needed.
@param DefinitionToSync Optional SmartObject Definition asset used to filter which parameters should be synced. A null value indicates that all parameters should be synced.
```

<a id="sym-745136"></a>

## FSmartObjectSlotDefinitionDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectSlotDefinitionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSmartObjectSlotDefinitionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FSmartObjectSlotDefinitionDetails)
```

<a id="sym-745137"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 27 · function

```
void FSmartObjectSlotDefinitionDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–144

```
29 Записывает в StructProperty значение StructPropertyHandle
30 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
32 Записывает в NamePropertyHandle значение StructProperty->GetChildHandle(TEXT("Name"))
33 Вызывает check(NamePropertyHandle)
35 Записывает в DefinitionDataPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSmartObjectSlotDefinition, DefinitionData))
36 Вызывает check(DefinitionDataPropertyHandle)
38 Объявляет — TSharedPtr<IPropertyHandle> ColorPropertyHandle = StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSmartObjectSlotDefinition, DEBUG_DrawColor));
39 Вызывает check(ColorPropertyHandle)
41 Вызывает CacheOuterDefinition()
42 Объявляет — TSharedPtr<FSmartObjectViewModel> ViewModel = FSmartObjectViewModel::Get(Definition);
45 Объявляет — FGuid ItemID;
46 Вызывает StructProperty->EnumerateConstRawData([&ItemID](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { ItemID = static_cast<const FSmartObjectSlotDefinition*>(RawData)->ID; return false; // stop } return true; })
56 Вызывает HeaderRow .WholeRowContent() [ SNew(SBorder) .Padding(FMargin(4,1)) .BorderImage_Lambda([ViewModel, ItemID]() { bool bSelected = false; if (ViewModel.IsValid()) { bSelected = ViewModel->IsSelected(ItemID); } return bSelected ? FSmartObjectEditorStyle::Get().GetBrush("ItemSelection") : nullptr; }) .OnMouseButtonDown_Lambda([ViewModel, ItemID](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { const bool bToggleSelection = MouseEvent.IsShiftDown() || MouseEvent.IsControlDown(); if (ViewModel.IsValid()) { if (bToggleSelection) { if (ViewModel->IsSelected(ItemID)) { ViewModel->RemoveFromSelection(ItemID); } else { ViewModel->AddToSelection(ItemID); } } else { ViewModel->SetSelection({ ItemID }); } } } return FReply::Unhandled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,0,4,0)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Transform")) .ColorAndOpacity_Lambda([ColorPropertyHandle]() { FColor Color = FColor::White; ColorPropertyHandle->EnumerateConstRawData([&Color](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { Color = *static_cast<const FColor*>(RawData); return false; // stop } return true; }); return Color; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEditableText) .Text(this, &FSmartObjectSlotDefinitionDetails::GetSlotName) .OnTextCommitted(this, &FSmartObjectSlotDefinitionDetails::OnSlotNameCommitted) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(FSmartObjectEditorStyle::Get().GetFontStyle("LargerDetailFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ StructProperty->CreateDefaultPropertyButtonWidgets() ] ] ] .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FSmartObjectSlotDefinitionDetails::OnCopy))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FSmartObjectSlotDefinitionDetails::OnPaste)))
```

<a id="sym-745138"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 47 · function

```
FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0102(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [&ItemID]
48 Если (RawData)
50   Записывает в ItemID значение static_cast<const FSmartObjectSlotDefinition*>(RawData)->ID
51   Возвращает false
53 Возвращает true
```

<a id="sym-745139"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0202

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 62 · function

```
FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0202()
```

Лямбда AST · строки 62–69

```
61 Захват лямбды — [ViewModel, ItemID]
63 Объявляет — bool bSelected = false;
64 Если (ViewModel.IsValid())
66   Записывает в bSelected значение ViewModel->IsSelected(ItemID)
68 Возвращает bSelected ? FSmartObjectEditorStyle::Get().GetBrush("ItemSelection") : nullptr
```

<a id="sym-745140"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0302

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 71 · function

```
FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0302(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 71–95

```
70 Захват лямбды — [ViewModel, ItemID]
72 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
74   Объявляет — const bool bToggleSelection = MouseEvent.IsShiftDown() || MouseEvent.IsControlDown();
75   Если (ViewModel.IsValid())
77     Если (bToggleSelection)
79       Если (ViewModel->IsSelected(ItemID))
81         Вызывает ViewModel->RemoveFromSelection(ItemID)
83       Иначе
85         Вызывает ViewModel->AddToSelection(ItemID)
88     Иначе
90       Вызывает ViewModel->SetSelection({ ItemID })
94 Возвращает FReply::Unhandled()
```

<a id="sym-745141"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0402

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 107 · function

```
FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0402()
```

Лямбда AST · строки 107–119

```
106 Захват лямбды — [ColorPropertyHandle]
108 Объявляет — FColor Color = FColor::White;
109 Вызывает ColorPropertyHandle->EnumerateConstRawData([&Color](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { Color = *static_cast<const FColor*>(RawData); return false; // stop } return true; })
118 Возвращает Color
```

<a id="sym-745142"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0402::__anon98820f9b0502

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 110 · function

```
FSmartObjectSlotDefinitionDetails::CustomizeHeader::__anon98820f9b0402::__anon98820f9b0502(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 110–117

```
109 Захват лямбды — [&Color]
111 Если (RawData)
113   Записывает в Color значение *static_cast<const FColor*>(RawData)
114   Возвращает false
116 Возвращает true
```

<a id="sym-745143"></a>

## FSmartObjectSlotDefinitionDetails::GetSlotName

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 146 · function

```
FText FSmartObjectSlotDefinitionDetails::GetSlotName() const
```

AST · строки 146–154

```
148 Вызывает check(NamePropertyHandle)
150 Объявляет — FName Name;
151 Вызывает NamePropertyHandle->GetValue(Name)
153 Возвращает FText::FromName(Name)
```

<a id="sym-745144"></a>

## FSmartObjectSlotDefinitionDetails::OnSlotNameCommitted

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 156 · function

```
void FSmartObjectSlotDefinitionDetails::OnSlotNameCommitted(const FText & NewText,ETextCommit::Type InTextCommit) const
```

AST · строки 156–166

```
158 Вызывает check(NamePropertyHandle)
160 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
163   Объявляет — const FName NewName = FName(FText::TrimPrecedingAndTrailing(NewText).ToString());
164   Вызывает NamePropertyHandle->SetValue(NewName)
```

<a id="sym-745145"></a>

## FSmartObjectSlotDefinitionDetails::CacheOuterDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 168 · function

```
void FSmartObjectSlotDefinitionDetails::CacheOuterDefinition()
```

AST · строки 168–185

```
170 Объявляет — TArray<UObject*> OuterObjects;
171 Вызывает StructProperty->GetOuterObjects(OuterObjects)
172 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < OuterObjects.Num(); ObjectIdx++)
174   Если (USmartObjectDefinition* OuterDefinition = Cast<USmartObjectDefinition>(OuterObjects[ObjectIdx]))
176     Записывает в Definition значение OuterDefinition
177     Выходит из ближайшего цикла или switch — break;
179   Если (USmartObjectDefinition* OuterDefinition = OuterObjects[ObjectIdx]->GetTypedOuter<USmartObjectDefinition>())
181     Записывает в Definition значение OuterDefinition
182     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-745146"></a>

## FSmartObjectSlotDefinitionDetails::OnCopy

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 187 · function

```
void FSmartObjectSlotDefinitionDetails::OnCopy() const
```

AST · строки 187–194

```
189 Объявляет — FString Value;
190 Если (StructProperty->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
192   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-745147"></a>

## FSmartObjectSlotDefinitionDetails::OnPaste

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 196 · function

```
void FSmartObjectSlotDefinitionDetails::OnPaste() const
```

AST · строки 196–247

```
198 Если (Definition == nullptr)
200   Завершает вызов без значения
203 Объявляет — FString PastedText;
204 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
206 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteSlot", "Paste Slot"));
208 Вызывает StructProperty->NotifyPreChange()
210 Если (StructProperty->SetValueFromFormattedString(PastedText, EPropertyValueSetFlags::InstanceObjects) == FPropertyAccess::Success)
213   Объявляет — TArray<void*> RawNodeData;
214   Объявляет — TArray<UObject*> OuterObjects;
216   Вызывает StructProperty->AccessRawData(RawNodeData)
217   Вызывает StructProperty->GetOuterObjects(OuterObjects)
218   Вызывает check(RawNodeData.Num() == OuterObjects.Num())
220   Цикл — for (int32 Index = 0; Index < RawNodeData.Num(); Index++)
222     Если (FSmartObjectSlotDefinition* SlotDefinition = static_cast<FSmartObjectSlotDefinition*>(RawNodeData[Index]))
224       Записывает в SlotDefinition->ID значение FGuid::NewGuid()
225       Вызывает SlotDefinition->SelectionPreconditions.Initialize(OuterObjects[Index], Definition->GetWorldConditionSchemaClass(), {})
228       Перебор — for (FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition->DefinitionData)
230         Записывает в DataProxy.ID значение FGuid::NewGuid()
235   Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
236   Вызывает StructProperty->NotifyFinishedChangingProperties()
238   Если (PropUtils)
240     Вызывает PropUtils->ForceRefresh()
243 Иначе
245   Вызывает Transaction.Cancel()
```

<a id="sym-745148"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 249 · function

```
void FSmartObjectSlotDefinitionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST с фрагментами · строки 249–322

```
251 Объявляет — const FName HiddenName(TEXT("Hidden"));
252 Вызывает check(DefinitionDataPropertyHandle)
253 Вызывает check(NamePropertyHandle)
256 Объявляет — FGuid SlotID;
257 Вызывает StructProperty->EnumerateConstRawData([&SlotID](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { const FSmartObjectSlotDefinition& SlotDefinition = *static_cast<const FSmartObjectSlotDefinition*>(RawData); SlotID = SlotDefinition.ID; return false; // stop } return true; })
268 Объявляет — const FString SlotIDString = LexToString(SlotID);
270 Объявляет — uint32 NumChildren = 0;
271 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
272 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
274   Если (TSharedPtr<IPropertyHandle> ChildPropertyHandle = StructPropertyHandle->GetChildHandle(ChildIndex))
276     Объявляет — const bool bIsHidden = ChildPropertyHandle->HasMetaData(HiddenName);
277     Если (bIsHidden)
279       Переходит к следующей итерации — continue;
283     Если (ChildPropertyHandle->GetProperty() == DefinitionDataPropertyHandle->GetProperty())
285       Переходит к следующей итерации — continue;
289     Вызывает ChildPropertyHandle->SetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName, LexToString(SlotIDString))
291     Вызывает StructBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
295 Если (DefinitionDataPropertyHandle)
298   Вызывает DefinitionDataPropertyHandle->SetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName, LexToString(SlotIDString))
300   Объявляет — IDetailPropertyRow& DefinitionDataRow = StructBuilder.AddProperty(DefinitionDataPropertyHandle.ToSharedRef());
302   Операция — DefinitionDataRow.CustomWidget(true) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(DefinitionDataPropertyHandle->GetPropertyDisplayName()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ DefinitionDataPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-745149"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeChildren::__anon98820f9b0602

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.cpp, строка 258 · function

```
FSmartObjectSlotDefinitionDetails::CustomizeChildren::__anon98820f9b0602(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 258–266

```
257 Захват лямбды — [&SlotID]
259 Если (RawData)
261   Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = *static_cast<const FSmartObjectSlotDefinition*>(RawData);
262   Записывает в SlotID значение SlotDefinition.ID
263   Возвращает false
265 Возвращает true
```

<a id="sym-745150"></a>

## FSmartObjectSlotDefinitionDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectSlotDefinitionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0746.md#sym-745136)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-745151"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 22 · prototype

```
void FSmartObjectSlotDefinitionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745137)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-745152"></a>

## FSmartObjectSlotDefinitionDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 23 · prototype

```
void FSmartObjectSlotDefinitionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745148)

<a id="sym-745153"></a>

## FSmartObjectSlotDefinitionDetails::GetSlotName

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 27 · prototype

```
FText FSmartObjectSlotDefinitionDetails::GetSlotName() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745143)

<a id="sym-745154"></a>

## FSmartObjectSlotDefinitionDetails::OnSlotNameCommitted

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 28 · prototype

```
void FSmartObjectSlotDefinitionDetails::OnSlotNameCommitted(const FText & NewText,ETextCommit::Type InTextCommit) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745144)

<a id="sym-745155"></a>

## FSmartObjectSlotDefinitionDetails::OnCopy

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 29 · prototype

```
void FSmartObjectSlotDefinitionDetails::OnCopy() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745146)

<a id="sym-745156"></a>

## FSmartObjectSlotDefinitionDetails::OnPaste

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 30 · prototype

```
void FSmartObjectSlotDefinitionDetails::OnPaste() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745147)

<a id="sym-745157"></a>

## FSmartObjectSlotDefinitionDetails::CacheOuterDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotDefinitionDetails.h, строка 31 · prototype

```
void FSmartObjectSlotDefinitionDetails::CacheOuterDefinition()
```

[Разбор связанной реализации](symbols-0746.md#sym-745145)

<a id="sym-745158"></a>

## FSmartObjectSlotReferenceDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectSlotReferenceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSmartObjectSlotReferenceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FSmartObjectSlotReferenceDetails)
```

<a id="sym-745159"></a>

## FSmartObjectSlotReferenceDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.cpp, строка 19 · function

```
void FSmartObjectSlotReferenceDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–41

```
21 Записывает в StructProperty значение StructPropertyHandle
22 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
24 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FSmartObjectSlotReferenceDetails::OnGetSlotListContent) .ContentPadding(FMargin(6.f, 0.f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FSmartObjectSlotReferenceDetails::GetCurrentSlotDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-745160"></a>

## FSmartObjectSlotReferenceDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.cpp, строка 43 · function

```
void FSmartObjectSlotReferenceDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 43–46

```
44 Пустое тело функции.
```

<a id="sym-745161"></a>

## FSmartObjectSlotReferenceDetails::GetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.cpp, строка 48 · function

```
const USmartObjectDefinition * FSmartObjectSlotReferenceDetails::GetSmartObjectDefinition() const
```

AST · строки 48–55

```
51 Вызывает check(StructProperty.IsValid())
52 Объявляет — TArray<UObject*> OuterObjects;
53 Вызывает StructProperty->GetOuterObjects(OuterObjects)
54 Возвращает OuterObjects.IsEmpty() ? nullptr : Cast<USmartObjectDefinition>(OuterObjects[0])
```

<a id="sym-745162"></a>

## FSmartObjectSlotReferenceDetails::OnSlotComboChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.cpp, строка 57 · function

```
void FSmartObjectSlotReferenceDetails::OnSlotComboChanged(const FGuid NewID)
```

AST · строки 57–83

```
59 Вызывает check(StructProperty.IsValid())
60 Объявляет — const USmartObjectDefinition* Definition = GetSmartObjectDefinition();
61 Объявляет — const int32 Index = Definition->FindSlotByID(NewID);
63 Если (Index != INDEX_NONE)
65   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetValue", "Set Value"));
67   Вызывает StructProperty->NotifyPreChange()
69   Объявляет — TArray<void*> RawNodeData;
70   Вызывает StructProperty->AccessRawData(RawNodeData)
71   Перебор — for (void* Data : RawNodeData)
73     Если (FSmartObjectSlotReference* SlotRef = static_cast<FSmartObjectSlotReference*>(Data))
75       Записывает в SlotRef->SlotID значение NewID
76       Вызывает SlotRef->SetIndex(Index)
80   Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
81   Вызывает StructProperty->NotifyFinishedChangingProperties()
```

<a id="sym-745163"></a>

## FSmartObjectSlotReferenceDetails::OnGetSlotListContent

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.cpp, строка 85 · function

```
TSharedRef<SWidget> FSmartObjectSlotReferenceDetails::OnGetSlotListContent() const
```

AST · строки 85–114

```
87 Объявляет — const USmartObjectDefinition* Definition = GetSmartObjectDefinition();
89 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
91 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SlotNone", "None"), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(const_cast<FSmartObjectSlotReferenceDetails*>(this), &FSmartObjectSlotReferenceDetails::OnSlotComboChanged, FGuid())))
97 Если (Definition)
99   Вызывает MenuBuilder.AddSeparator()
101   Перебор — for (const FSmartObjectSlotDefinition& Slot : Definition->GetSlots())
103     Вызывает MenuBuilder.AddMenuEntry( FText::FromName(Slot.Name), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(const_cast<FSmartObjectSlotReferenceDetails*>(this), &FSmartObjectSlotReferenceDetails::OnSlotComboChanged, Slot.ID)))
110   Вызывает MenuBuilder.EndSection()
113 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-745164"></a>

## FSmartObjectSlotReferenceDetails::GetCurrentSlotDesc

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.cpp, строка 116 · function

```
FText FSmartObjectSlotReferenceDetails::GetCurrentSlotDesc() const
```

AST · строки 116–157

```
118 Вызывает check(StructProperty.IsValid())
119 Объявляет — const USmartObjectDefinition* Definition = GetSmartObjectDefinition();
122 Объявляет — FGuid CurrentID;
123 Объявляет — TArray<void*> RawNodeData;
124 Вызывает StructProperty->AccessRawData(RawNodeData)
125 Перебор — for (void* Data : RawNodeData)
127   Если (const FSmartObjectSlotReference* SlotRef = static_cast<FSmartObjectSlotReference*>(Data))
129     Записывает в CurrentID значение SlotRef->SlotID
130     Выходит из ближайшего цикла или switch — break;
134 Объявляет — int32 SlotIndex = INDEX_NONE;
136 Если (Definition != nullptr && CurrentID.IsValid())
138   Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> Slots = Definition->GetSlots();
139   Цикл — for (int32 Index = 0; Index < Slots.Num(); Index++)
141     Если (Slots[Index].ID == CurrentID)
143       Записывает в SlotIndex значение Index
144       Выходит из ближайшего цикла или switch — break;
150 Если (SlotIndex != INDEX_NONE)
152   Возвращает FText::FromName(Definition->GetSlots()[SlotIndex].Name)
156 Возвращает LOCTEXT("InvalidSlot", "None")
```

<a id="sym-745165"></a>

## FSmartObjectSlotReferenceDetails::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSmartObjectSlotReferenceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0746.md#sym-745158)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-745166"></a>

## FSmartObjectSlotReferenceDetails::CustomizeHeader

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.h, строка 23 · prototype

```
void FSmartObjectSlotReferenceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745159)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-745167"></a>

## FSmartObjectSlotReferenceDetails::CustomizeChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.h, строка 24 · prototype

```
void FSmartObjectSlotReferenceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0746.md#sym-745160)

<a id="sym-745168"></a>

## FSmartObjectSlotReferenceDetails::GetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.h, строка 28 · prototype

```
const USmartObjectDefinition * FSmartObjectSlotReferenceDetails::GetSmartObjectDefinition() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745161)

<a id="sym-745169"></a>

## FSmartObjectSlotReferenceDetails::OnSlotComboChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.h, строка 30 · prototype

```
void FSmartObjectSlotReferenceDetails::OnSlotComboChanged(const FGuid NewID)
```

[Разбор связанной реализации](symbols-0746.md#sym-745162)

<a id="sym-745170"></a>

## FSmartObjectSlotReferenceDetails::OnGetSlotListContent

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.h, строка 31 · prototype

```
TSharedRef<SWidget> FSmartObjectSlotReferenceDetails::OnGetSlotListContent() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745163)

<a id="sym-745171"></a>

## FSmartObjectSlotReferenceDetails::GetCurrentSlotDesc

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/Customizations/SmartObjectSlotReferenceDetails.h, строка 32 · prototype

```
FText FSmartObjectSlotReferenceDetails::GetCurrentSlotDesc() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745164)

<a id="sym-745172"></a>

## SSmartObjectViewport::Construct

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 15 · function

```
void SSmartObjectViewport::Construct(const FArguments & InArgs)
```

AST · строки 15–24

```
17 Записывает в ViewportClient значение InArgs._EditorViewportClient
18 Записывает в PreviewScene значение InArgs._PreviewScene
19 Записывает в AssetEditorToolkitPtr значение InArgs._AssetEditorToolkit
21 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments().IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) )
```

<a id="sym-745173"></a>

## SSmartObjectViewport::BindCommands

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 26 · function

```
void SSmartObjectViewport::BindCommands()
```

AST · строки 26–37

```
28 Вызывает SEditorViewport::BindCommands()
32 Вызывает CommandList->MapAction( FEditorViewportCommands::Get().ScaleGridSnap, FExecuteAction(), FCanExecuteAction::CreateLambda([] { return false; }), FIsActionChecked::CreateLambda([] { return false; }))
```

<a id="sym-745174"></a>

## SSmartObjectViewport::BindCommands::__anon81b990c20102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 35 · function

```
SSmartObjectViewport::BindCommands::__anon81b990c20102
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает false
```

<a id="sym-745175"></a>

## SSmartObjectViewport::BindCommands::__anon81b990c20202

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 36 · function

```
SSmartObjectViewport::BindCommands::__anon81b990c20202
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает false
```

<a id="sym-745176"></a>

## SSmartObjectViewport::MakeEditorViewportClient

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 39 · function

```
TSharedRef<FEditorViewportClient> SSmartObjectViewport::MakeEditorViewportClient()
```

Возвращает результат ViewportClient.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-745177"></a>

## SSmartObjectViewport::BuildViewportToolbar

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 44 · function

```
TSharedPtr<SWidget> SSmartObjectViewport::BuildViewportToolbar()
```

AST с фрагментами · строки 44–138

```
47 Объявляет — const FName ViewportToolbarName = "SmartObjectEditor.ViewportToolbar";
49 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
51   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
55   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
59   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
60   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateTransformsSubmenu())
61   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
66   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
67   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
70   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
76   Объявляет — const FName ParentSubmenuName = "UnrealEd.ViewportToolbar.View";
78   Если (!UToolMenus::Get()->IsMenuRegistered(ParentSubmenuName))
80     Вызывает UToolMenus::Get()->RegisterMenu(ParentSubmenuName)
84   Вызывает UToolMenus::Get()->RegisterMenu("SmartObjectEditor.ViewportToolbar.ViewModes", ParentSubmenuName)
87   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
90   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
91   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
92   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
96 Объявляет — FToolMenuContext ViewportToolbarContext;
98 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
102 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
103 Записывает в ContextObject->Viewport значение SharedThis(this)
106 Записывает в ContextObject->bShowCoordinateSystemControls значение false
108 Записывает в ContextObject->bShowSurfaceSnap значение false
111 Записывает в ContextObject->IsViewModeSupported значение UE::UnrealEd::IsViewModeSupportedDelegate::CreateLambda( [](EViewModeIndex ViewModeIndex) -> bool { // This code is taken from SViewportToolBar::IsViewModeSupported // SSCSEditorViewportToolBar does not override it, so we just take it as-is // TODO: maybe create a private function for it, or move IsViewModeSupported to SEditorViewport switch (ViewModeIndex) { case VMI_PrimitiveDistanceAccuracy: case VMI_MaterialTextureScaleAccuracy: case VMI_RequiredTextureResolution: PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS return false; default: return true; } } )
133 Вызывает ViewportToolbarContext.AddObject(ContextObject)
137 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-745178"></a>

## SSmartObjectViewport::BuildViewportToolbar::__anon81b990c20302

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 113 · function

```
bool SSmartObjectViewport::BuildViewportToolbar::__anon81b990c20302(EViewModeIndex ViewModeIndex)
```

Лямбда AST с фрагментами · строки 113–130

```
112 Захват лямбды — []
118 Выбор ветви — switch (ViewModeIndex)
120   Ветка VMI_PrimitiveDistanceAccuracy
121   Ветка VMI_MaterialTextureScaleAccuracy
122   Ветка VMI_RequiredTextureResolution
123     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
127   Ветка default
128     Возвращает true
```

<a id="sym-745179"></a>

## SSmartObjectViewport::CreatePreviewProfileController

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 140 · function

```
TSharedPtr<IPreviewProfileController> SSmartObjectViewport::CreatePreviewProfileController()
```

AST · строки 140–143

```
142 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-745180"></a>

## SSmartObjectViewport::GetViewportWidget

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 145 · function

```
TSharedRef<SEditorViewport> SSmartObjectViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает SharedThis(this)
```

<a id="sym-745181"></a>

## SSmartObjectViewport::GetExtenders

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 150 · function

```
TSharedPtr<FExtender> SSmartObjectViewport::GetExtenders() const
```

AST · строки 150–154

```
152 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
153 Возвращает Result
```

<a id="sym-745182"></a>

## SSmartObjectViewport::OnFloatingButtonClicked

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.cpp, строка 156 · function

```
void SSmartObjectViewport::OnFloatingButtonClicked()
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-745183"></a>

## SSmartObjectViewport::SLATE_BEGIN_ARGS

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 18 · function

```
SSmartObjectViewport::SLATE_BEGIN_ARGS(SSmartObjectViewport)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-745184"></a>

## SSmartObjectViewport::SLATE_ARGUMENT

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 19 · prototype

```
SSmartObjectViewport::SLATE_ARGUMENT(TSharedPtr<FSmartObjectAssetEditorViewportClient>,EditorViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-745185"></a>

## SSmartObjectViewport::Construct

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 24 · prototype

```
void SSmartObjectViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0746.md#sym-745172)

<a id="sym-745186"></a>

## SSmartObjectViewport::~SSmartObjectViewport

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 25 · prototype

```
SSmartObjectViewport::~SSmartObjectViewport()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-745187"></a>

## SSmartObjectViewport::GetViewportWidget

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 28 · prototype

```
TSharedRef<class SEditorViewport> SSmartObjectViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0746.md#sym-745180)

Комментарий исходника

```
~ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-745188"></a>

## SSmartObjectViewport::GetExtenders

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 29 · prototype

```
TSharedPtr<FExtender> SSmartObjectViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745181)

<a id="sym-745189"></a>

## SSmartObjectViewport::OnFloatingButtonClicked

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 30 · prototype

```
void SSmartObjectViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0746.md#sym-745182)

<a id="sym-745190"></a>

## SSmartObjectViewport::BindCommands

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 36 · prototype

```
void SSmartObjectViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0746.md#sym-745173)

Комментарий исходника

```
~SEditorViewport interface
```

<a id="sym-745191"></a>

## SSmartObjectViewport::MakeEditorViewportClient

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 37 · prototype

```
TSharedRef<FEditorViewportClient> SSmartObjectViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0746.md#sym-745176)

<a id="sym-745192"></a>

## SSmartObjectViewport::BuildViewportToolbar

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 38 · prototype

```
TSharedPtr<SWidget> SSmartObjectViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0746.md#sym-745177)

<a id="sym-745193"></a>

## SSmartObjectViewport::CreatePreviewProfileController

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SSmartObjectViewport.h, строка 39 · prototype

```
TSharedPtr<IPreviewProfileController> SSmartObjectViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0746.md#sym-745179)

<a id="sym-745194"></a>

## USmartObjectAssetEditor::GetObjectsToEdit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditor.cpp, строка 9 · function

```
void USmartObjectAssetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

Передаёт управление OutObjectsToEdit.Add с аргументами ObjectToEdit. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает OutObjectsToEdit.Add(ObjectToEdit)
```

<a id="sym-745195"></a>

## USmartObjectAssetEditor::SetObjectToEdit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditor.cpp, строка 14 · function

```
void USmartObjectAssetEditor::SetObjectToEdit(UObject * InObject)
```

Выполняет присваивание ObjectToEdit из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в ObjectToEdit значение InObject
```

<a id="sym-745196"></a>

## USmartObjectAssetEditor::CreateToolkit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditor.cpp, строка 19 · function

```
TSharedPtr<FBaseAssetToolkit> USmartObjectAssetEditor::CreateToolkit()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FSmartObjectAssetToolkit>(this)
```

<a id="sym-745197"></a>

## USmartObjectAssetEditorSettings::USmartObjectAssetEditorSettings

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorSettings.cpp, строка 7 · function

```
USmartObjectAssetEditorSettings::USmartObjectAssetEditorSettings()
```

AST · строки 7–10

```
8 Инициализирует — : bShowGridByDefault(true)
9 Пустое тело функции.
```

<a id="sym-745198"></a>

## USmartObjectAssetEditorSettings::USmartObjectAssetEditorSettings

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorSettings.h, строка 16 · prototype

```
USmartObjectAssetEditorSettings::USmartObjectAssetEditorSettings()
```

[Разбор связанной реализации](symbols-0746.md#sym-745197)

<a id="sym-745199"></a>

## FSmartObjectAssetEditorViewportClient::FSmartObjectAssetEditorViewportClient

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 17 · function

```
FSmartObjectAssetEditorViewportClient::FSmartObjectAssetEditorViewportClient(const TSharedRef<const FSmartObjectAssetToolkit> & InAssetEditorToolkit,FPreviewScene * InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget)
```

AST · строки 17–27

```
18 Инициализирует — : FEditorViewportClient(&InAssetEditorToolkit->GetEditorModeManager(), InPreviewScene, InEditorViewportWidget) , AssetEditorToolkit(InAssetEditorToolkit)
21 Вызывает EngineShowFlags.DisableAdvancedFeatures()
22 Записывает в bUsingOrbitCamera значение true
25 Записывает в DrawHelper.bDrawGrid значение GetDefault<USmartObjectAssetEditorSettings>()->bShowGridByDefault
26 Записывает в DrawHelper.bDrawWorldBox значение false
```

<a id="sym-745200"></a>

## FSmartObjectAssetEditorViewportClient::~FSmartObjectAssetEditorViewportClient

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 29 · function

```
FSmartObjectAssetEditorViewportClient::~FSmartObjectAssetEditorViewportClient()
```

AST · строки 29–38

```
31 Вызывает RemoveViewModelDelegates()
33 Если (ScopedTransaction != nullptr)
35   Операция — delete ScopedTransaction
36   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-745201"></a>

## FSmartObjectAssetEditorViewportClient::Draw

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 40 · function

```
void FSmartObjectAssetEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 40–55

```
42 Вызывает FEditorViewportClient::Draw(View, PDI)
44 Если (View != nullptr && PDI != nullptr)
47   Если (const USmartObjectDefinition* Definition = SmartObjectDefinition.Get())
49     Вызывает UE::SmartObject::Editor::Draw(*Definition, GetSelection(), FTransform::Identity, *View, *PDI, *PreviewScene->GetWorld(), PreviewActor.Get())
53   Вызывает DrawCoordinateSystem(PDI, FVector::ZeroVector, FRotator::ZeroRotator, 20.f, SDPG_World, 1.f)
```

<a id="sym-745202"></a>

## FSmartObjectAssetEditorViewportClient::DrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 58 · function

```
void FSmartObjectAssetEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 58–67

```
60 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
63 Если (const USmartObjectDefinition* Definition = SmartObjectDefinition.Get())
65   Вызывает UE::SmartObject::Editor::DrawCanvas(*Definition, GetSelection(), FTransform::Identity, View, Canvas, *PreviewScene->GetWorld(), PreviewActor.Get())
```

<a id="sym-745203"></a>

## FSmartObjectAssetEditorViewportClient::ProcessClick

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 69 · function

```
void FSmartObjectAssetEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 69–117

```
71 Вызывает FEditorViewportClient::ProcessClick(View, HitProxy, Key, Event, HitX, HitY)
73 Если (!ViewModel.IsValid())
75   Завершает вызов без значения
78 Если (Key == EKeys::LeftMouseButton)
80   Объявляет — bool bClickHandled = false;
81   Если (HitProxy)
83     Объявляет — const FViewportClick Click(&View, this, Key, Event, HitX, HitY);
85     Если (HitProxy->IsA(HSmartObjectItemProxy::StaticGetType()))
87       Объявляет — const HSmartObjectItemProxy* SlotProxy = static_cast<HSmartObjectItemProxy*>(HitProxy);
88       Объявляет — const FGuid HitItem = SlotProxy->ItemID;
90       Если (IsCtrlPressed())
93         Если (ViewModel->IsSelected(HitItem))
95           Вызывает ViewModel->RemoveFromSelection(HitItem)
97         Иначе
99           Вызывает ViewModel->AddToSelection(HitItem)
102       Иначе
105         Вызывает ViewModel->SetSelection({ HitItem })
108       Записывает в bClickHandled значение true
112   Если (!bClickHandled)
114     Вызывает ViewModel->ResetSelection()
```

<a id="sym-745204"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 119 · function

```
FVector FSmartObjectAssetEditorViewportClient::GetWidgetLocation() const
```

AST · строки 119–181

```
121 Если (bIsManipulating)
124   Возвращает CachedWidgetLocation
127 Объявляет — FVector Result = FVector::ZeroVector;
129 Если (!ViewModel.IsValid())
131   Возвращает Result
134 Объявляет — const USmartObjectDefinition* Definition = SmartObjectDefinition.Get();
135 Если (Definition != nullptr)
137   Объявляет — int32 NumSlots = 0;
138   Объявляет — FVector AccumulatedSlotLocation = FVector::ZeroVector;
139   Объявляет — const FTransform OwnerLocalToWorld = FTransform::Identity;
140   Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> SlotDefinitions = Definition->GetSlots();
142   Цикл — for (int32 Index = 0; Index < SlotDefinitions.Num(); ++Index)
144     Объявляет — const FTransform SlotTransform = Definition->GetSlotWorldTransform(Index, OwnerLocalToWorld);
146     Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = SlotDefinitions[Index];
148     Если (ViewModel->IsSelected(SlotDefinition.ID))
150       Обновляет AccumulatedSlotLocation операцией += с SlotTransform.GetLocation()
151       Операция — NumSlots++
154     Перебор — for (TConstEnumerateRef<const FSmartObjectDefinitionDataProxy> DataProxy : EnumerateRange(SlotDefinition.DefinitionData))
156       Если (const FSmartObjectSlotAnnotation* Annotation = DataProxy->Data.GetPtr<FSmartObjectSlotAnnotation>())
158         Если (ViewModel->IsSelected(DataProxy->ID))
160           Если (Annotation->HasTransform())
162             Объявляет — const FTransform AnnotationTransform = Annotation->GetAnnotationWorldTransform(SlotTransform);
163             Обновляет AccumulatedSlotLocation операцией += с AnnotationTransform.GetLocation()
164             Операция — NumSlots++
172   Если (NumSlots > 0)
174     Записывает в Result значение AccumulatedSlotLocation / NumSlots
178 Записывает в CachedWidgetLocation значение Result
180 Возвращает Result
```

<a id="sym-745205"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 183 · function

```
FMatrix FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystem() const
```

AST · строки 183–186

```
185 Возвращает FMatrix::Identity
```

<a id="sym-745206"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystemSpace

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 188 · function

```
ECoordSystem FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystemSpace() const
```

AST · строки 188–191

```
190 Возвращает WidgetCoordSystemSpace
```

<a id="sym-745207"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetMode

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 193 · function

```
UE::Widget::EWidgetMode FSmartObjectAssetEditorViewportClient::GetWidgetMode() const
```

AST · строки 193–238

```
195 Если (!ViewModel.IsValid())
197   Возвращает UE::Widget::EWidgetMode::WM_None
200 Объявляет — bool bIsWidgetValid = false;
202 Объявляет — const USmartObjectDefinition* Definition = SmartObjectDefinition.Get();
203 Если (Definition != nullptr)
205   Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> SlotDefinitions = Definition->GetSlots();
207   Перебор — for (const FSmartObjectSlotDefinition& SlotDefinition : SlotDefinitions)
209     Если (ViewModel->IsSelected(SlotDefinition.ID))
211       Записывает в bIsWidgetValid значение true
212       Выходит из ближайшего цикла или switch — break;
215     Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
217       Если (const FSmartObjectSlotAnnotation* Annotation = DataProxy.Data.GetPtr<FSmartObjectSlotAnnotation>())
219         Если (ViewModel->IsSelected(DataProxy.ID))
221           Если (Annotation->HasTransform())
223             Записывает в bIsWidgetValid значение true
224             Выходит из ближайшего цикла или switch — break;
230     Если (bIsWidgetValid)
232       Выходит из ближайшего цикла или switch — break;
237 Возвращает bIsWidgetValid ? WidgetMode : UE::Widget::EWidgetMode::WM_None
```

<a id="sym-745208"></a>

## FSmartObjectAssetEditorViewportClient::CanSetWidgetMode

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 240 · function

```
bool FSmartObjectAssetEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

AST · строки 240–246

```
242 Возвращает NewMode == UE::Widget::EWidgetMode::WM_None || NewMode == UE::Widget::EWidgetMode::WM_Translate || NewMode == UE::Widget::EWidgetMode::WM_TranslateRotateZ || NewMode == UE::Widget::EWidgetMode::WM_Rotate
```

<a id="sym-745209"></a>

## FSmartObjectAssetEditorViewportClient::SetWidgetMode

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 248 · function

```
void FSmartObjectAssetEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

AST · строки 248–252

```
250 Вызывает FEditorViewportClient::SetWidgetMode(NewMode)
251 Записывает в WidgetMode значение NewMode
```

<a id="sym-745210"></a>

## FSmartObjectAssetEditorViewportClient::SetWidgetCoordSystemSpace

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 254 · function

```
void FSmartObjectAssetEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

AST · строки 254–257

```
255 Пустое тело функции.
```

<a id="sym-745211"></a>

## FSmartObjectAssetEditorViewportClient::BeginTransaction

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 259 · function

```
void FSmartObjectAssetEditorViewportClient::BeginTransaction(FText Text)
```

AST · строки 259–270

```
261 Если (ScopedTransaction)
263   Вызывает ScopedTransaction->Cancel()
264   Операция — delete ScopedTransaction
265   Записывает в ScopedTransaction значение nullptr
268 Записывает в ScopedTransaction значение new FScopedTransaction(Text)
269 Вызывает check(ScopedTransaction)
```

<a id="sym-745212"></a>

## FSmartObjectAssetEditorViewportClient::EndTransaction

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 272 · function

```
void FSmartObjectAssetEditorViewportClient::EndTransaction()
```

AST · строки 272–279

```
274 Если (ScopedTransaction)
276   Операция — delete ScopedTransaction
277   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-745213"></a>

## FSmartObjectAssetEditorViewportClient::TrackingStarted

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 281 · function

```
void FSmartObjectAssetEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 281–292

```
283 Если (!bIsManipulating && bIsDraggingWidget)
285   Записывает в bIsManipulating значение true
288   Вызывает BeginTransaction(LOCTEXT("ModifySlots", "Modify Slots(s)"))
289   Записывает в bIsManipulating значение true
```

<a id="sym-745214"></a>

## FSmartObjectAssetEditorViewportClient::TrackingStopped

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 294 · function

```
void FSmartObjectAssetEditorViewportClient::TrackingStopped()
```

AST · строки 294–302

```
296 Если (bIsManipulating)
299   Записывает в bIsManipulating значение false
300   Вызывает EndTransaction()
```

<a id="sym-745215"></a>

## FSmartObjectAssetEditorViewportClient::InputWidgetDelta

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 304 · function

```
bool FSmartObjectAssetEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST · строки 304–395

```
306 Объявляет — USmartObjectDefinition* Definition = SmartObjectDefinition.Get();
307 Если (Definition == nullptr)
309   Возвращает false
312 Если (!ViewModel.IsValid())
314   Возвращает false
317 Вызывает Definition->SetFlags(RF_Transactional)
318 Вызывает Definition->Modify()
320 Объявляет — bool bResult = false;
323 Вызывает FSnappingUtils::SnapPointToGrid(Drag, FVector(GEditor->GetGridSize()))
326 Обновляет CachedWidgetLocation операцией += с Drag
328 Если (bIsManipulating && CurrentAxis != EAxisList::None)
330   Объявляет — const FTransform OwnerLocalToWorld = FTransform::Identity;
331   Объявляет — const TArrayView<FSmartObjectSlotDefinition> SlotDefinitions = Definition->GetMutableSlots();
333   Цикл — for (int32 Index = 0; Index < Definition->GetSlots().Num(); ++Index)
335     Объявляет — FSmartObjectSlotDefinition& SlotDefinition = SlotDefinitions[Index];
336     Объявляет — const FTransform SlotTransform = Definition->GetSlotWorldTransform(Index, OwnerLocalToWorld);
339     Если (ViewModel->IsSelected(SlotDefinition.ID))
341       Объявляет — FVector SlotDrag = Drag;
342       Если (!Rot.IsZero())
345         Объявляет — const FVector SlotOffset = SlotTransform.GetTranslation() - CachedWidgetLocation;
346         Если (!SlotOffset.IsNearlyZero())
348           Объявляет — const FVector RotatedSlotOffset = Rot.RotateVector(SlotOffset);
349           Обновляет SlotDrag операцией += с RotatedSlotOffset - SlotOffset
352       Вызывает check(OwnerLocalToWorld.EqualsNoScale(FTransform::Identity))
353       Если (!SlotDrag.IsZero())
355         Обновляет SlotDefinition.Offset операцией += с FVector3f(SlotDrag)
357       Если (!Rot.IsZero())
359         Обновляет SlotDefinition.Rotation операцией += с FRotator3f(Rot)
360         Вызывает SlotDefinition.Rotation.Normalize()
363     Иначе
365       Перебор — for (FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
367         Если (FSmartObjectSlotAnnotation* Annotation = DataProxy.Data.GetMutablePtr<FSmartObjectSlotAnnotation>())
369           Если (ViewModel->IsSelected(DataProxy.ID))
371             Объявляет — const FTransform AnnotationTransform = Annotation->GetAnnotationWorldTransform(SlotTransform);
372             Объявляет — FVector AnnotationDrag = Drag;
373             Если (!Rot.IsZero())
376               Объявляет — const FVector AnnotationOffset = AnnotationTransform.GetTranslation() - CachedWidgetLocation;
377               Если (!AnnotationOffset.IsNearlyZero())
379                 Объявляет — const FVector RotatedSlotOffset = Rot.RotateVector(AnnotationOffset);
380                 Обновляет AnnotationDrag операцией += с RotatedSlotOffset - AnnotationOffset
384             Вызывает Annotation->AdjustWorldTransform(SlotTransform, AnnotationDrag, Rot)
390     Записывает в bResult значение true
394 Возвращает bResult
```

<a id="sym-745216"></a>

## FSmartObjectAssetEditorViewportClient::RemoveViewModelDelegates

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 397 · function

```
void FSmartObjectAssetEditorViewportClient::RemoveViewModelDelegates()
```

AST · строки 397–406

```
399 Если (ViewModel.IsValid() && SelectionChangedHandle.IsValid())
402   Вызывает ViewModel->GetOnSelectionChanged().Remove(SelectionChangedHandle)
405 Вызывает SelectionChangedHandle.Reset()
```

<a id="sym-745217"></a>

## FSmartObjectAssetEditorViewportClient::SetViewModel

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 408 · function

```
void FSmartObjectAssetEditorViewportClient::SetViewModel(TSharedPtr<FSmartObjectViewModel> InViewModel)
```

AST · строки 408–418

```
410 Вызывает RemoveViewModelDelegates()
412 Записывает в ViewModel значение InViewModel
414 Если (ViewModel)
416   Записывает в SelectionChangedHandle значение ViewModel->GetOnSelectionChanged().AddRaw(this, &FSmartObjectAssetEditorViewportClient::HandleSelectionChanged)
```

<a id="sym-745218"></a>

## FSmartObjectAssetEditorViewportClient::HandleSelectionChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 420 · function

```
void FSmartObjectAssetEditorViewportClient::HandleSelectionChanged(TConstArrayView<FGuid> Selection)
```

Передаёт управление RedrawAllViewportsIntoThisScene без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает RedrawAllViewportsIntoThisScene()
```

<a id="sym-745219"></a>

## FSmartObjectAssetEditorViewportClient::SetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 425 · function

```
void FSmartObjectAssetEditorViewportClient::SetSmartObjectDefinition(USmartObjectDefinition & InDefinition)
```

AST · строки 425–432

```
427 Записывает в SmartObjectDefinition значение &InDefinition
428 Если (Viewport)
430   Вызывает FocusViewportOnBox(GetPreviewBounds())
```

<a id="sym-745220"></a>

## FSmartObjectAssetEditorViewportClient::ResetPreviewActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 434 · function

```
void FSmartObjectAssetEditorViewportClient::ResetPreviewActor()
```

AST · строки 434–441

```
436 Если (AActor* Actor = PreviewActor.Get())
438   Вызывает PreviewScene->GetWorld()->DestroyActor(Actor)
439   Вызывает PreviewActor.Reset()
```

<a id="sym-745221"></a>

## FSmartObjectAssetEditorViewportClient::SetPreviewMesh

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 443 · function

```
void FSmartObjectAssetEditorViewportClient::SetPreviewMesh(UStaticMesh * InStaticMesh)
```

AST · строки 443–457

```
445 Вызывает ResetPreviewActor()
447 Объявляет — AActor* Actor = PreviewScene->GetWorld()->SpawnActor<AActor>();
448 Объявляет — UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(Actor->AddComponentByClass(UStaticMeshComponent::StaticClass(), true, FTransform::Identity, false));
449 Если (MeshComponent)
451   Вызывает MeshComponent->SetStaticMesh(InStaticMesh)
454 Записывает в PreviewActor значение Actor
456 Вызывает FocusViewportOnBox(GetPreviewBounds())
```

<a id="sym-745222"></a>

## FSmartObjectAssetEditorViewportClient::SetPreviewActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 459 · function

```
void FSmartObjectAssetEditorViewportClient::SetPreviewActor(AActor * InActor)
```

AST · строки 459–469

```
461 Вызывает ResetPreviewActor()
463 Если (InActor != nullptr)
465   Записывает в PreviewActor значение PreviewScene->GetWorld()->SpawnActor(InActor->GetClass())
468 Вызывает FocusViewportOnBox(GetPreviewBounds())
```

<a id="sym-745223"></a>

## FSmartObjectAssetEditorViewportClient::SetPreviewActorClass

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 471 · function

```
void FSmartObjectAssetEditorViewportClient::SetPreviewActorClass(const UClass * ActorClass)
```

AST · строки 471–481

```
473 Вызывает ResetPreviewActor()
475 Если (ActorClass != nullptr)
477   Записывает в PreviewActor значение PreviewScene->GetWorld()->SpawnActor(const_cast<UClass*>(ActorClass))
480 Вызывает FocusViewportOnBox(GetPreviewBounds())
```

<a id="sym-745224"></a>

## FSmartObjectAssetEditorViewportClient::GetPreviewBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 483 · function

```
FBox FSmartObjectAssetEditorViewportClient::GetPreviewBounds() const
```

AST · строки 483–512

```
485 Объявляет — FBoxSphereBounds::Builder Bounds;
486 Если (const AActor* Actor = PreviewActor.Get())
488   Обновляет Bounds операцией += с Actor->GetComponentsBoundingBox()
491 Объявляет — const TSharedRef<const FSmartObjectAssetToolkit> Toolkit = AssetEditorToolkit.Pin().ToSharedRef();
492 Объявляет — const TArray< UObject* >* EditedObjects = Toolkit->GetObjectsCurrentlyBeingEdited();
493 Если (EditedObjects != nullptr)
495   Перебор — for (const UObject* EditedObject : *EditedObjects)
497     Объявляет — const USmartObjectDefinition* Definition = Cast<USmartObjectDefinition>(EditedObject);
498     Если (IsValid(Definition))
500       Объявляет — const FBox DefinitionBounds = Definition->GetBounds();
501       Если (DefinitionBounds.IsValid)
503         Обновляет Bounds операцией += с DefinitionBounds
509 Объявляет — static constexpr double DefaultRadius = 100;
510 Объявляет — static const FBoxSphereBounds DefaultBounds(FSphere(FVector::ZeroVector, DefaultRadius));
511 Возвращает Bounds.IsValid() ? FBoxSphereBounds(Bounds).GetBox() : DefaultBounds.GetBox()
```

<a id="sym-745225"></a>

## FSmartObjectAssetEditorViewportClient::GetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.cpp, строка 514 · function

```
TConstArrayView<FGuid> FSmartObjectAssetEditorViewportClient::GetSelection() const
```

AST · строки 514–521

```
516 Если (ViewModel.IsValid())
518   Возвращает ViewModel->GetSelection()
520 Возвращает {}
```

<a id="sym-745226"></a>

## FSmartObjectAssetEditorViewportClient::FSmartObjectAssetEditorViewportClient

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 20 · prototype

```
FSmartObjectAssetEditorViewportClient::FSmartObjectAssetEditorViewportClient(const TSharedRef<const FSmartObjectAssetToolkit> & InAssetEditorToolkit,FPreviewScene * InPreviewScene=nullptr,const TWeakPtr<SEditorViewport> & InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745199)

<a id="sym-745227"></a>

## FSmartObjectAssetEditorViewportClient::SetViewModel

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 23 · prototype

```
void FSmartObjectAssetEditorViewportClient::SetViewModel(TSharedPtr<FSmartObjectViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-0746.md#sym-745217)

<a id="sym-745228"></a>

## FSmartObjectAssetEditorViewportClient::SetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 24 · prototype

```
void FSmartObjectAssetEditorViewportClient::SetSmartObjectDefinition(USmartObjectDefinition & Definition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745219)

<a id="sym-745229"></a>

## FSmartObjectAssetEditorViewportClient::SetPreviewMesh

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 25 · prototype

```
void FSmartObjectAssetEditorViewportClient::SetPreviewMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0746.md#sym-745221)

<a id="sym-745230"></a>

## FSmartObjectAssetEditorViewportClient::SetPreviewActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 26 · prototype

```
void FSmartObjectAssetEditorViewportClient::SetPreviewActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745222)

<a id="sym-745231"></a>

## FSmartObjectAssetEditorViewportClient::SetPreviewActorClass

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 27 · prototype

```
void FSmartObjectAssetEditorViewportClient::SetPreviewActorClass(const UClass * ActorClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745223)

<a id="sym-745232"></a>

## FSmartObjectAssetEditorViewportClient::ResetPreviewActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 28 · prototype

```
void FSmartObjectAssetEditorViewportClient::ResetPreviewActor()
```

[Разбор связанной реализации](symbols-0746.md#sym-745220)

<a id="sym-745233"></a>

## FSmartObjectAssetEditorViewportClient::GetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 30 · function

```
USmartObjectDefinition * FSmartObjectAssetEditorViewportClient::GetSmartObjectDefinition() const
```

Возвращает результат SmartObjectDefinition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает SmartObjectDefinition.Get()
```

<a id="sym-745234"></a>

## FSmartObjectAssetEditorViewportClient::Draw

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 33 · prototype

```
void FSmartObjectAssetEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0746.md#sym-745201)

<a id="sym-745235"></a>

## FSmartObjectAssetEditorViewportClient::DrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 34 · prototype

```
void FSmartObjectAssetEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0746.md#sym-745202)

<a id="sym-745236"></a>

## FSmartObjectAssetEditorViewportClient::ProcessClick

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 35 · prototype

```
void FSmartObjectAssetEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0746.md#sym-745203)

<a id="sym-745237"></a>

## FSmartObjectAssetEditorViewportClient::TrackingStarted

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 36 · prototype

```
void FSmartObjectAssetEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

[Разбор связанной реализации](symbols-0746.md#sym-745213)

<a id="sym-745238"></a>

## FSmartObjectAssetEditorViewportClient::TrackingStopped

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 37 · prototype

```
void FSmartObjectAssetEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0746.md#sym-745214)

<a id="sym-745239"></a>

## FSmartObjectAssetEditorViewportClient::InputWidgetDelta

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 38 · prototype

```
bool FSmartObjectAssetEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-0746.md#sym-745215)

<a id="sym-745240"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 40 · prototype

```
FVector FSmartObjectAssetEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745204)

<a id="sym-745241"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 41 · prototype

```
FMatrix FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745205)

<a id="sym-745242"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystemSpace

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 42 · prototype

```
ECoordSystem FSmartObjectAssetEditorViewportClient::GetWidgetCoordSystemSpace() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745206)

<a id="sym-745243"></a>

## FSmartObjectAssetEditorViewportClient::GetWidgetMode

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 43 · prototype

```
UE::Widget::EWidgetMode FSmartObjectAssetEditorViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745207)

<a id="sym-745244"></a>

## FSmartObjectAssetEditorViewportClient::CanSetWidgetMode

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 44 · prototype

```
bool FSmartObjectAssetEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745208)

<a id="sym-745245"></a>

## FSmartObjectAssetEditorViewportClient::SetWidgetMode

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 45 · prototype

```
void FSmartObjectAssetEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-0746.md#sym-745209)

<a id="sym-745246"></a>

## FSmartObjectAssetEditorViewportClient::SetWidgetCoordSystemSpace

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 46 · prototype

```
void FSmartObjectAssetEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-0746.md#sym-745210)

<a id="sym-745247"></a>

## FSmartObjectAssetEditorViewportClient::GetPreviewBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 49 · prototype

```
FBox FSmartObjectAssetEditorViewportClient::GetPreviewBounds() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745224)

Комментарий исходника

```
Computes and returns a bounding box that encapsulated preview actor or mesh
```

<a id="sym-745248"></a>

## FSmartObjectAssetEditorViewportClient::RemoveViewModelDelegates

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 52 · prototype

```
void FSmartObjectAssetEditorViewportClient::RemoveViewModelDelegates()
```

[Разбор связанной реализации](symbols-0746.md#sym-745216)

<a id="sym-745249"></a>

## FSmartObjectAssetEditorViewportClient::HandleSelectionChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 53 · prototype

```
void FSmartObjectAssetEditorViewportClient::HandleSelectionChanged(TConstArrayView<FGuid> Selection)
```

[Разбор связанной реализации](symbols-0746.md#sym-745218)

<a id="sym-745250"></a>

## FSmartObjectAssetEditorViewportClient::BeginTransaction

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 55 · prototype

```
void FSmartObjectAssetEditorViewportClient::BeginTransaction(FText Text)
```

[Разбор связанной реализации](symbols-0746.md#sym-745211)

<a id="sym-745251"></a>

## FSmartObjectAssetEditorViewportClient::EndTransaction

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 56 · prototype

```
void FSmartObjectAssetEditorViewportClient::EndTransaction()
```

[Разбор связанной реализации](symbols-0746.md#sym-745212)

<a id="sym-745252"></a>

## FSmartObjectAssetEditorViewportClient::GetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetEditorViewportClient.h, строка 59 · prototype

```
TConstArrayView<FGuid> FSmartObjectAssetEditorViewportClient::GetSelection() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745225)

Комментарий исходника

```
Helper method to return selection from view model.
```

<a id="sym-745253"></a>

## FSmartObjectOutlinerItem::IsAllowedToDrag

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 44 · function

```
bool FSmartObjectOutlinerItem::IsAllowedToDrag() const
```

Результат определяет оператор == для левого операнда Type и правого операнда ESmartObjectSlotItemType::Slot.

AST · строки 44–44

```
44 Возвращает Type == ESmartObjectSlotItemType::Slot
```

<a id="sym-745254"></a>

## FSmartObjectOutlinerItem::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 46 · function

```
bool FSmartObjectOutlinerItem::operator ==(const FSmartObjectOutlinerItem & RHS) const
```

Результат определяет оператор == для левого операнда ID и правого операнда RHS.ID.

AST · строки 46–46

```
46 Возвращает ID == RHS.ID
```

<a id="sym-745255"></a>

## FSmartObjectItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 58 · function

```
FSmartObjectItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSmartObjectItemDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 58–67

```
62 Объявляет — TSharedRef<FSmartObjectItemDragDropOp> Operation = MakeShared<FSmartObjectItemDragDropOp>();
63 Записывает в Operation->Item значение InItem
64 Записывает в Operation->Description значение InDescription
65 Вызывает Operation->Construct()
66 Возвращает Operation
```

<a id="sym-745256"></a>

## FSmartObjectItemDragDropOp::GetDefaultDecorator

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 69 · function

```
TSharedPtr<SWidget> FSmartObjectItemDragDropOp::GetDefaultDecorator() const
```

AST · строки 69–78

```
71 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(Description) ]
```

<a id="sym-745257"></a>

## UE::SmartObject::Editor::FindItem

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 87 · function

```
TSharedPtr<FSmartObjectOutlinerItem> UE::SmartObject::Editor::FindItem(const FGuid ItemToFind,TConstArrayView<TSharedPtr<FSmartObjectOutlinerItem>> Items)
```

AST · строки 87–107

```
89 Перебор — for (const TSharedPtr<FSmartObjectOutlinerItem>& Item : Items)
91   Если (Item.IsValid())
93     Если (Item->ID == ItemToFind)
95       Возвращает Item
98     Объявляет — const TSharedPtr<FSmartObjectOutlinerItem> ChildItem = FindItem(ItemToFind, Item->ChildItems);
99     Если (ChildItem.IsValid())
101       Возвращает ChildItem
106 Возвращает nullptr
```

<a id="sym-745258"></a>

## UE::SmartObject::Editor::FlattenItemList

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 109 · function

```
void UE::SmartObject::Editor::FlattenItemList(TArray<TSharedPtr<FSmartObjectOutlinerItem>> & InItems,TArray<TSharedPtr<FSmartObjectOutlinerItem>> & OutItems)
```

AST · строки 109–123

```
111 Перебор — for (TSharedPtr<FSmartObjectOutlinerItem>& Item : InItems)
113   Если (Item.IsValid())
115     Если (Item->ChildItems.Num() > 0)
117       Вызывает FlattenItemList(Item->ChildItems, OutItems)
119     Вызывает OutItems.Add(Item)
122 Вызывает InItems.Reset()
```

<a id="sym-745259"></a>

## FSmartObjectAssetToolkit::FSmartObjectAssetToolkit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 129 · function

```
FSmartObjectAssetToolkit::FSmartObjectAssetToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 129–178

```
130 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
132 Объявляет — FPreviewScene::ConstructionValues PreviewSceneArgs;
133 Записывает в AdvancedPreviewScene значение MakeUnique<FAdvancedPreviewScene>(PreviewSceneArgs)
136 Объявляет — constexpr float DefaultFloorOffset = 1.0f;
137 Вызывает AdvancedPreviewScene->SetFloorOffset(DefaultFloorOffset)
140 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName("SmartObjectAssetEditorLayout3")) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(SceneViewportTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.3f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(OutlinerTabID, ETabState::OpenedTab) ->AddTab(PreviewSettingsTabID, ETabState::OpenedTab) ->SetForegroundTab(OutlinerTabID) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ) ) ) )
```

<a id="sym-745260"></a>

## FSmartObjectAssetToolkit::~FSmartObjectAssetToolkit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 180 · function

```
FSmartObjectAssetToolkit::~FSmartObjectAssetToolkit()
```

AST · строки 180–188

```
182 Если (ViewModel.IsValid())
184   Вызывает ViewModel->Unregister()
186 Вызывает SelectionChangedHandle.Reset()
187 Вызывает SlotsChangedHandle.Reset()
```

<a id="sym-745261"></a>

## FSmartObjectAssetToolkit::CreateEditorViewportClient

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 190 · function

```
TSharedPtr<FEditorViewportClient> FSmartObjectAssetToolkit::CreateEditorViewportClient() const
```

AST · строки 190–203

```
193 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(EditorModeManager)->SetPreviewScene(AdvancedPreviewScene.Get())
196 Записывает в SmartObjectViewportClient значение MakeShared<FSmartObjectAssetEditorViewportClient>(SharedThis(this), AdvancedPreviewScene.Get())
198 Записывает в SmartObjectViewportClient->ViewportType значение LVT_Perspective
199 Вызывает SmartObjectViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
200 Вызывает SmartObjectViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
202 Возвращает SmartObjectViewportClient
```

<a id="sym-745262"></a>

## FSmartObjectAssetToolkit::SetEditingObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 205 · function

```
void FSmartObjectAssetToolkit::SetEditingObject(UObject * InObject)
```

AST · строки 205–208

```
206 Пустое тело функции.
```

<a id="sym-745263"></a>

## FSmartObjectAssetToolkit::PostInitAssetEditor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 210 · function

```
void FSmartObjectAssetToolkit::PostInitAssetEditor()
```

AST · строки 210–243

```
212 Объявляет — USmartObjectDefinition* Definition = Cast<USmartObjectDefinition>(GetEditingObject());
213 Вызывает check(Definition)
215 Если (!ViewModel)
217   Записывает в ViewModel значение FSmartObjectViewModel::Register(Definition)
218   Вызывает check(ViewModel.IsValid())
222 Вызывает checkf(SmartObjectViewportClient.IsValid(), TEXT("ViewportClient is created in CreateEditorViewportClient before calling PostInitAssetEditor"))
223 Вызывает SmartObjectViewportClient->SetSmartObjectDefinition(*Definition)
224 Вызывает SmartObjectViewportClient->SetViewModel(ViewModel)
226 Если (PreviewDetailsView.IsValid())
228   Записывает в CachedPreviewData значение MakeShared<FStructOnScope>(TBaseStructure<FSmartObjectDefinitionPreviewData>::Get(), (uint8*)&Definition->PreviewData)
229   Вызывает CachedPreviewData->SetPackage(Definition->GetPackage())
230   Вызывает PreviewDetailsView->SetStructureData(CachedPreviewData)
233 Вызывает UpdatePreviewActor()
234 Вызывает UpdateItemList()
236 Записывает в SelectionChangedHandle значение ViewModel->GetOnSelectionChanged().AddSP(this, &FSmartObjectAssetToolkit::HandleSelectionChanged)
237 Записывает в SlotsChangedHandle значение ViewModel->GetOnSlotsChanged().AddSP(this, &FSmartObjectAssetToolkit::HandleSlotsChanged)
240 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FSmartObjectAssetToolkit::OnPropertyChanged)
242 Вызывает UE::SmartObject::Delegates::OnParametersChanged.AddSP(this, &FSmartObjectAssetToolkit::OnParametersChanged)
```

<a id="sym-745264"></a>

## FSmartObjectAssetToolkit::OnParametersChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 245 · function

```
void FSmartObjectAssetToolkit::OnParametersChanged(const USmartObjectDefinition & SmartObjectDefinition)
```

AST · строки 245–256

```
247 Если (ViewModel && ViewModel->GetAsset() == &SmartObjectDefinition)
251   Если (DetailsAssetView.IsValid())
253     Вызывает DetailsAssetView->ForceRefresh()
```

<a id="sym-745265"></a>

## FSmartObjectAssetToolkit::RegisterTabSpawners

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 258 · function

```
void FSmartObjectAssetToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 258–288

```
260 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
262 Если (!AssetEditorTabsCategory.IsValid())
265   Объявляет — const TArray<TSharedRef<FWorkspaceItem>>& LocalCategories = InTabManager->GetLocalWorkspaceMenuRoot()->GetChildItems();
266   Записывает в AssetEditorTabsCategory значение LocalCategories.Num() > 0 ? LocalCategories[0] : InTabManager->GetLocalWorkspaceMenuRoot()
269 Вызывает InTabManager->RegisterTabSpawner(DetailsTabID, FOnSpawnTab::CreateSP(this, &FSmartObjectAssetToolkit::SpawnTab_SelectionDetails)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
274 Вызывает InTabManager->RegisterTabSpawner(SceneViewportTabID, FOnSpawnTab::CreateSP(this, &FSmartObjectAssetToolkit::SpawnTab_SceneViewport)) .SetDisplayName(LOCTEXT("Viewport", "Viewport")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
279 Вызывает InTabManager->RegisterTabSpawner(OutlinerTabID, FOnSpawnTab::CreateSP(this, &FSmartObjectAssetToolkit::SpawnTab_Outliner)) .SetDisplayName(LOCTEXT("Outliner", "Outliner")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
284 Вызывает InTabManager->RegisterTabSpawner(PreviewSettingsTabID, FOnSpawnTab::CreateSP(this, &FSmartObjectAssetToolkit::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSettings", "Preview Settings")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Visibility"))
```

<a id="sym-745266"></a>

## FSmartObjectAssetToolkit::SpawnTab_SceneViewport

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 290 · function

```
TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_SceneViewport(const FSpawnTabArgs & Args)
```

AST · строки 290–309

```
292 Вызывает check(Args.GetTabId() == FSmartObjectAssetToolkit::SceneViewportTabID)
294 Объявляет — const TSharedRef<SSmartObjectViewport> ViewportWidget = SNew(SSmartObjectViewport) .EditorViewportClient(StaticCastSharedPtr<FSmartObjectAssetEditorViewportClient>(ViewportClient)) .AssetEditorToolkit(StaticCastSharedRef<FSmartObjectAssetToolkit>(AsShared())) .PreviewScene(AdvancedPreviewScene.Get());
299 Если (FEditorModeTools* const ModeTools = ViewportClient->GetModeTools())
302   Вызывает ModeTools->SetSupportsViewportITF(false)
305 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"));
306 Вызывает SpawnedTab->SetContent(ViewportWidget)
308 Возвращает SpawnedTab
```

<a id="sym-745267"></a>

## FSmartObjectAssetToolkit::SpawnTab_Outliner

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 311 · function

```
TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_Outliner(const FSpawnTabArgs & Args)
```

AST · строки 311–364

```
313 Вызывает UpdateItemList()
315 Объявляет — const TSharedPtr<SDockTab> OutlinerTab = SNew(SDockTab) .Label(LOCTEXT("OutlinerTitle", "Outliner")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,0,4,0)) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddSlot", "Add Slot")) .OnClicked_Lambda([this]() { if (ViewModel.IsValid()) { const FGuid NewSlotID = ViewModel->AddSlot(FGuid()); ViewModel->SetSelection({ NewSlotID }); return FReply::Handled(); } return FReply::Unhandled(); }) ] ] + SVerticalBox::Slot() .FillHeight(1) .Padding(2) [ SAssignNew(ItemTreeWidget, STreeView<TSharedPtr<FSmartObjectOutlinerItem>>) .TreeItemsSource(&ItemList) .OnGenerateRow(this, &FSmartObjectAssetToolkit::OnGenerateRow) .OnGetChildren(this, &FSmartObjectAssetToolkit::OnGetChildren) .OnSelectionChanged(this, &FSmartObjectAssetToolkit::OnOutlinerSelectionChanged) .OnContextMenuOpening(this, &FSmartObjectAssetToolkit::OnOutlinerContextMenu) .SelectionMode(ESelectionMode::Multi) ] ];
363 Возвращает OutlinerTab.ToSharedRef()
```

<a id="sym-745268"></a>

## FSmartObjectAssetToolkit::SpawnTab_Outliner::__anonc95ff1f50102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 334 · function

```
FSmartObjectAssetToolkit::SpawnTab_Outliner::__anonc95ff1f50102()
```

Лямбда AST · строки 334–345

```
333 Захват лямбды — [this]
335 Если (ViewModel.IsValid())
337   Объявляет — const FGuid NewSlotID = ViewModel->AddSlot(FGuid());
339   Вызывает ViewModel->SetSelection({ NewSlotID })
341   Возвращает FReply::Handled()
344 Возвращает FReply::Unhandled()
```

<a id="sym-745269"></a>

## FSmartObjectAssetToolkit::SpawnTab_SelectionDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 366 · function

```
TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_SelectionDetails(const FSpawnTabArgs & Args)
```

AST · строки 366–395

```
368 Записывает в DetailsTab значение SNew(SDockTab).Label(LOCTEXT("DetailsTitle", "Details"))
370 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
372 Объявляет — FDetailsViewArgs DetailsViewArgs;
373 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
374 Записывает в DetailsViewArgs.bHideSelectionTip значение true
375 Записывает в DetailsViewArgs.bAllowSearch значение true
377 Записывает в DetailsAssetView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
379 Вызывает DetailsAssetView->SetExtensionHandler(MakeShared<FPropertyBindingExtension>())
381 Если (USmartObjectDefinition* Definition = CastChecked<USmartObjectDefinition>(GetEditingObject()))
383   Если (!ViewModel)
385     Записывает в ViewModel значение FSmartObjectViewModel::Register(Definition)
386     Вызывает check(ViewModel.IsValid())
389   Вызывает DetailsAssetView->SetObject(Definition)
392 Вызывает DetailsTab->SetContent(DetailsAssetView.ToSharedRef())
394 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-745270"></a>

## FSmartObjectAssetToolkit::UpdateDetailsSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 397 · function

```
void FSmartObjectAssetToolkit::UpdateDetailsSelection()
```

AST · строки 397–470

```
399 Если (!DetailsTab.IsValid() || !ViewModel.IsValid())
402   Завершает вызов без значения
405 Объявляет — USmartObjectDefinition* Definition = ViewModel->GetAsset();
406 Если (!Definition)
408   Завершает вызов без значения
412 Объявляет — bool bIsSelectedAsset = false;
413 Объявляет — int32 SelectedSlotIndex = INDEX_NONE;
414 Объявляет — int32 SelectedDefinitionDataIndex = INDEX_NONE;
416 Объявляет — const TConstArrayView<FGuid> Selection = ViewModel->GetSelection();
418 Цикл — for (int32 Index = Selection.Num() - 1; Index >= 0; Index--)
420   Объявляет — const FGuid ItemID = Selection[Index];
423   Если (!ItemID.IsValid())
425     Записывает в bIsSelectedAsset значение true
426     Выходит из ближайшего цикла или switch — break;
430   Если (Definition->FindSlotAndDefinitionDataIndexByID(ItemID, SelectedSlotIndex, SelectedDefinitionDataIndex))
432     Выходит из ближайшего цикла или switch — break;
436 Объявляет — FPropertyPath HighlightPath;
438 Если (SelectedDefinitionDataIndex != INDEX_NONE)
441   Объявляет — FArrayProperty* SlotsProperty = CastFieldChecked<FArrayProperty>(USmartObjectDefinition::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USmartObjectDefinition, Slots)));
443   Вызывает HighlightPath.AddProperty(FPropertyInfo(SlotsProperty))
444   Вызывает HighlightPath.AddProperty(FPropertyInfo(SlotsProperty->Inner, SelectedSlotIndex))
446   Объявляет — FArrayProperty* DefinitionDataProperty = CastFieldChecked<FArrayProperty>(TBaseStructure<FSmartObjectSlotDefinition>::Get()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSmartObjectSlotDefinition, DefinitionData)));
448   Вызывает HighlightPath.AddProperty(FPropertyInfo(DefinitionDataProperty))
449   Вызывает HighlightPath.AddProperty(FPropertyInfo(DefinitionDataProperty->Inner, SelectedDefinitionDataIndex))
451 Иначе
451   Если (SelectedSlotIndex != INDEX_NONE)
454     Объявляет — FArrayProperty* SlotsProperty = CastFieldChecked<FArrayProperty>(USmartObjectDefinition::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USmartObjectDefinition, Slots)));
456     Вызывает HighlightPath.AddProperty(FPropertyInfo(SlotsProperty))
457     Вызывает HighlightPath.AddProperty(FPropertyInfo(SlotsProperty->Inner, SelectedSlotIndex))
459   Иначе
459     Если (bIsSelectedAsset)
462       Объявляет — FArrayProperty* DefaultBehaviorDefinitionsProperty = CastFieldChecked<FArrayProperty>(USmartObjectDefinition::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USmartObjectDefinition, DefaultBehaviorDefinitions)));
463       Вызывает HighlightPath.AddProperty(FPropertyInfo(DefaultBehaviorDefinitionsProperty))
466 Если (DetailsAssetView.IsValid())
468   Вызывает DetailsAssetView->ScrollPropertyIntoView(HighlightPath)
```

<a id="sym-745271"></a>

## FSmartObjectAssetToolkit::GetOutlinerItemDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 472 · function

```
FText FSmartObjectAssetToolkit::GetOutlinerItemDescription(TSharedPtr<FSmartObjectOutlinerItem> Item) const
```

AST · строки 472–526

```
474 Если (!Item.IsValid())
476   Возвращает FText::GetEmpty()
478 Объявляет — const USmartObjectDefinition* Definition = CastChecked<USmartObjectDefinition>(GetEditingObject());
479 Если (!Definition)
481   Возвращает FText::GetEmpty()
484 Если (Item->Type == ESmartObjectSlotItemType::Object)
486   Возвращает FText::FromString(Definition->GetName())
488 Иначе
488   Если (Item->Type == ESmartObjectSlotItemType::ObjectDefinitionData)
490     Объявляет — const FSmartObjectDefinitionDataProxy* DataProxy = Definition->DefinitionData.FindByPredicate([&ID = Item->ID](const FSmartObjectDefinitionDataProxy& DataProxy) { return DataProxy.ID == ID; });
494     Если (DataProxy && DataProxy->Data.GetScriptStruct() != nullptr)
496       Возвращает DataProxy->Data.GetScriptStruct()->GetDisplayNameText()
498     Возвращает LOCTEXT("None", "None")
500   Иначе
500     Если (Item->Type == ESmartObjectSlotItemType::Slot)
502       Объявляет — const int32 SlotIndex = Definition->FindSlotByID(Item->ID);
503       Если (SlotIndex != INDEX_NONE)
505         Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = Definition->GetSlot(SlotIndex);
506         Возвращает FText::FromName(SlotDefinition.Name)
509     Иначе
509       Если (Item->Type == ESmartObjectSlotItemType::SlotDefinitionData)
511         Объявляет — int32 SlotIndex = INDEX_NONE;
512         Объявляет — int32 DefinitionDataIndex = INDEX_NONE;
513         Если (Definition->FindSlotAndDefinitionDataIndexByID(Item->ID, SlotIndex, DefinitionDataIndex))
515           Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = Definition->GetSlot(SlotIndex);
516           Объявляет — const FSmartObjectDefinitionDataProxy& DataProxy = SlotDefinition.DefinitionData[DefinitionDataIndex];
517           Если (DataProxy.Data.GetScriptStruct() != nullptr)
519             Возвращает DataProxy.Data.GetScriptStruct()->GetDisplayNameText()
522         Возвращает LOCTEXT("None", "None")
525 Возвращает FText::GetEmpty()
```

<a id="sym-745272"></a>

## FSmartObjectAssetToolkit::GetOutlinerItemDescription::__anonc95ff1f50202

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 491 · function

```
FSmartObjectAssetToolkit::GetOutlinerItemDescription::__anonc95ff1f50202(const FSmartObjectDefinitionDataProxy& DataProxy)
```

Лямбда AST · строки 491–493

```
490 Захват лямбды — [&ID = Item->ID]
492 Возвращает DataProxy.ID == ID
```

<a id="sym-745273"></a>

## FSmartObjectAssetToolkit::GetOutlinerItemColor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 528 · function

```
FSlateColor FSmartObjectAssetToolkit::GetOutlinerItemColor(TSharedPtr<FSmartObjectOutlinerItem> Item) const
```

AST · строки 528–564

```
530 Если (!Item.IsValid())
532   Возвращает FColor::Silver
534 Объявляет — const USmartObjectDefinition* Definition = CastChecked<USmartObjectDefinition>(GetEditingObject());
535 Если (!Definition)
537   Возвращает FColor::Silver
540 Если (Item->Type == ESmartObjectSlotItemType::Object)
542   Возвращает FColor::Silver
544 Иначе
544   Если (Item->Type == ESmartObjectSlotItemType::ObjectDefinitionData)
546     Возвращает FColor::Silver
548   Иначе
548     Если (Item->Type == ESmartObjectSlotItemType::Slot)
550       Объявляет — const int32 SlotIndex = Definition->FindSlotByID(Item->ID);
551       Если (SlotIndex != INDEX_NONE)
553         Объявляет — const FSmartObjectSlotDefinition& Slot = Definition->GetSlot(SlotIndex);
554         Возвращает Slot.DEBUG_DrawColor
556       Возвращает FColor::Silver
558     Иначе
558       Если (Item->Type == ESmartObjectSlotItemType::SlotDefinitionData)
560         Возвращает FColor::Silver
563 Возвращает FColor::Silver
```

<a id="sym-745274"></a>

## FSmartObjectAssetToolkit::OnGenerateRow

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 566 · function

```
TSharedRef<ITableRow> FSmartObjectAssetToolkit::OnGenerateRow(TSharedPtr<FSmartObjectOutlinerItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 566–637

```
568 Возвращает SNew(STableRow< TSharedPtr<FSmartObjectOutlinerItem> >, OwnerTable) .ShowSelection(true) .OnDragDetected(this, &FSmartObjectAssetToolkit::OnOutlinerDragDetected) .OnCanAcceptDrop(this, &FSmartObjectAssetToolkit::OnOutlinerCanAcceptDrop) .OnAcceptDrop(this, &FSmartObjectAssetToolkit::OnOutlinerAcceptDrop) [ SNew(SBox) .Padding(FMargin(0, 2)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0, 0, 0) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) .Visibility_Lambda([InItem]() { return InItem->IsAllowedToDrag() ? EVisibility::Visible : EVisibility::Hidden; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0, 0, 0) [ SNew(SImage) .Image_Lambda([InItem]() -> const FSlateBrush* { if (InItem->Type == ESmartObjectSlotItemType::Object) { return FAppStyle::Get().GetBrush("Icons.Settings"); } if (InItem->Type == ESmartObjectSlotItemType::ObjectDefinitionData) { return FAppStyle::Get().GetBrush("SCS.Component"); } if (InItem->Type == ESmartObjectSlotItemType::Slot) { return FAppStyle::Get().GetBrush("Icons.Transform"); } if (InItem->Type == ESmartObjectSlotItemType::SlotDefinitionData) { return FAppStyle::Get().GetBrush("SCS.Component"); } return nullptr; }) .ColorAndOpacity(this, &FSmartObjectAssetToolkit::GetOutlinerItemColor, InItem) ] + SHorizontalBox::Slot() .Padding(FMargin(10, 0, 0, 0)) [ SNew(STextBlock) .Font_Lambda([InItem]() -> FSlateFontInfo { if (InItem->Type == ESmartObjectSlotItemType::Object) { return FCoreStyle::Get().GetFontStyle("BoldFont"); } return FCoreStyle::Get().GetFontStyle("NormalFont"); }) .MinDesiredWidth(150) .Text(this, &FSmartObjectAssetToolkit::GetOutlinerItemDescription, InItem) .Justification(ETextJustify::Left) ] ] ]
```

<a id="sym-745275"></a>

## FSmartObjectAssetToolkit::OnGenerateRow::__anonc95ff1f50302

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 586 · function

```
FSmartObjectAssetToolkit::OnGenerateRow::__anonc95ff1f50302()
```

Лямбда AST · строки 586–588

```
585 Захват лямбды — [InItem]
587 Возвращает InItem->IsAllowedToDrag() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-745276"></a>

## FSmartObjectAssetToolkit::OnGenerateRow::__anonc95ff1f50402

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 597 · function

```
const FSlateBrush * FSmartObjectAssetToolkit::OnGenerateRow::__anonc95ff1f50402()
```

Лямбда AST · строки 597–615

```
596 Захват лямбды — [InItem]
598 Если (InItem->Type == ESmartObjectSlotItemType::Object)
600   Возвращает FAppStyle::Get().GetBrush("Icons.Settings")
602 Если (InItem->Type == ESmartObjectSlotItemType::ObjectDefinitionData)
604   Возвращает FAppStyle::Get().GetBrush("SCS.Component")
606 Если (InItem->Type == ESmartObjectSlotItemType::Slot)
608   Возвращает FAppStyle::Get().GetBrush("Icons.Transform")
610 Если (InItem->Type == ESmartObjectSlotItemType::SlotDefinitionData)
612   Возвращает FAppStyle::Get().GetBrush("SCS.Component")
614 Возвращает nullptr
```

<a id="sym-745277"></a>

## FSmartObjectAssetToolkit::OnGenerateRow::__anonc95ff1f50502

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 624 · function

```
FSlateFontInfo FSmartObjectAssetToolkit::OnGenerateRow::__anonc95ff1f50502()
```

Лямбда AST · строки 624–630

```
623 Захват лямбды — [InItem]
625 Если (InItem->Type == ESmartObjectSlotItemType::Object)
627   Возвращает FCoreStyle::Get().GetFontStyle("BoldFont")
629 Возвращает FCoreStyle::Get().GetFontStyle("NormalFont")
```

<a id="sym-745278"></a>

## FSmartObjectAssetToolkit::OnGetChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 639 · function

```
void FSmartObjectAssetToolkit::OnGetChildren(TSharedPtr<FSmartObjectOutlinerItem> InItem,TArray<TSharedPtr<FSmartObjectOutlinerItem>> & OutChildren) const
```

Выполняет присваивание OutChildren из InItem->ChildItems. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 639–642

```
641 Записывает в OutChildren значение InItem->ChildItems
```

<a id="sym-745279"></a>

## FSmartObjectAssetToolkit::OnOutlinerSelectionChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 644 · function

```
void FSmartObjectAssetToolkit::OnOutlinerSelectionChanged(TSharedPtr<FSmartObjectOutlinerItem> SelectedItem,ESelectInfo::Type SelectType)
```

AST · строки 644–669

```
646 Если (bUpdatingOutlinerSelection || !ItemTreeWidget.IsValid() || !ViewModel.IsValid())
650   Завершает вызов без значения
653 Объявляет — TGuardValue<bool> UpdatingOutlinerSelectionGuard(bUpdatingViewSelection, true);
655 Объявляет — const TArray<TSharedPtr<FSmartObjectOutlinerItem>>& OutlinerSelectedItems = ItemTreeWidget->GetSelectedItems();
656 Объявляет — TArray<FGuid> SelectedItems;
658 Перебор — for (const TSharedPtr<FSmartObjectOutlinerItem>& OutlinerItem : OutlinerSelectedItems)
660   Если (OutlinerItem.IsValid())
662     Вызывает SelectedItems.Add(OutlinerItem->ID)
666 Вызывает ViewModel->SetSelection(SelectedItems)
668 Вызывает UpdateDetailsSelection()
```

<a id="sym-745280"></a>

## FSmartObjectAssetToolkit::OnOutlinerContextMenu

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 671 · function

```
TSharedPtr<SWidget> FSmartObjectAssetToolkit::OnOutlinerContextMenu()
```

AST · строки 671–721

```
673 Объявляет — TArray<TSharedPtr<FSmartObjectOutlinerItem>> OutlinerSelectedItems = ItemTreeWidget->GetSelectedItems();
674 Если (OutlinerSelectedItems.IsEmpty())
676   Возвращает {}
679 Объявляет — TSharedPtr<FSmartObjectOutlinerItem> OutlinerSelectedItem = OutlinerSelectedItems[0];
680 Если (!OutlinerSelectedItem.IsValid())
682   Возвращает {}
685 Объявляет — const bool bIsSlot = OutlinerSelectedItem->Type == ESmartObjectSlotItemType::Slot;
687 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/true, /*InCommandList*/nullptr);
689 Если (bIsSlot)
691   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddSlot", "Add Slot"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction( FExecuteAction::CreateLambda([ViewModel = ViewModel, SlotID = OutlinerSelectedItem->ID]() { if (ViewModel.IsValid()) { ViewModel->AddSlot(SlotID); } })) )
705   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveSlot", "Remove Slot"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateLambda([ViewModel = ViewModel, SlotID = OutlinerSelectedItem->ID]() { if (ViewModel.IsValid()) { ViewModel->RemoveSlot(SlotID); } })) )
720 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-745281"></a>

## FSmartObjectAssetToolkit::OnOutlinerContextMenu::__anonc95ff1f50602

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 697 · function

```
FSmartObjectAssetToolkit::OnOutlinerContextMenu::__anonc95ff1f50602()
```

Лямбда AST · строки 697–702

```
696 Захват лямбды — [ViewModel = ViewModel, SlotID = OutlinerSelectedItem->ID]
698 Если (ViewModel.IsValid())
700   Вызывает ViewModel->AddSlot(SlotID)
```

<a id="sym-745282"></a>

## FSmartObjectAssetToolkit::OnOutlinerContextMenu::__anonc95ff1f50702

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 711 · function

```
FSmartObjectAssetToolkit::OnOutlinerContextMenu::__anonc95ff1f50702()
```

Лямбда AST · строки 711–716

```
710 Захват лямбды — [ViewModel = ViewModel, SlotID = OutlinerSelectedItem->ID]
712 Если (ViewModel.IsValid())
714   Вызывает ViewModel->RemoveSlot(SlotID)
```

<a id="sym-745283"></a>

## FSmartObjectAssetToolkit::HandleSelectionChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 723 · function

```
void FSmartObjectAssetToolkit::HandleSelectionChanged(TConstArrayView<FGuid> InSelection)
```

AST · строки 723–755

```
725 Если (bUpdatingViewSelection)
727   Завершает вызов без значения
730 Объявляет — TGuardValue<bool> UpdatingOutlinerSelectionGuard(bUpdatingOutlinerSelection, true);
732 Вызывает ItemTreeWidget->ClearSelection()
734 Объявляет — TArray<TSharedPtr<FSmartObjectOutlinerItem>> Selection;
735 Вызывает Selection.Reserve(InSelection.Num())
736 Перебор — for (const FGuid& Item : InSelection)
738   Объявляет — TSharedPtr<FSmartObjectOutlinerItem> OutlinerItem = UE::SmartObject::Editor::FindItem(Item, ItemList);
739   Если (OutlinerItem.IsValid())
741     Вызывает Selection.Add(OutlinerItem)
744     Объявляет — TSharedPtr<FSmartObjectOutlinerItem> ExpandingOutlinerItem = OutlinerItem->Parent.Pin();
745     Цикл с условием — while (ExpandingOutlinerItem.IsValid())
747       Вызывает ItemTreeWidget->SetItemExpansion(ExpandingOutlinerItem, true)
748       Записывает в ExpandingOutlinerItem значение ExpandingOutlinerItem->Parent.Pin()
752 Вызывает ItemTreeWidget->SetItemSelection(Selection, true)
754 Вызывает UpdateDetailsSelection()
```

<a id="sym-745284"></a>

## FSmartObjectAssetToolkit::HandleSlotsChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 757 · function

```
void FSmartObjectAssetToolkit::HandleSlotsChanged(USmartObjectDefinition * Definition)
```

AST · строки 757–761

```
759 Вызывает UpdateItemList()
760 Вызывает UpdateDetailsSelection()
```

<a id="sym-745285"></a>

## FSmartObjectAssetToolkit::OnOutlinerDragDetected

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 763 · function

```
FReply FSmartObjectAssetToolkit::OnOutlinerDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 763–784

```
765 Объявляет — const TArray<TSharedPtr<FSmartObjectOutlinerItem>> SelectedItems = ItemTreeWidget.Get()->GetSelectedItems();
766 Если (SelectedItems.Num() != 1)
768   Возвращает FReply::Unhandled()
771 Если (!SelectedItems[0]->IsAllowedToDrag())
773   Возвращает FReply::Unhandled()
776 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
778   Объявляет — const TSharedPtr<FSmartObjectOutlinerItem> DraggedItem = SelectedItems[0];
779   Объявляет — const TSharedRef<FSmartObjectItemDragDropOp> DragDropOp = FSmartObjectItemDragDropOp::New(DraggedItem, GetOutlinerItemDescription(DraggedItem));
780   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
783 Возвращает FReply::Unhandled()
```

<a id="sym-745286"></a>

## FSmartObjectAssetToolkit::OnOutlinerCanAcceptDrop

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 786 · function

```
TOptional<EItemDropZone> FSmartObjectAssetToolkit::OnOutlinerCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,const TSharedPtr<FSmartObjectOutlinerItem> TargetItem) const
```

AST · строки 786–829

```
788 Объявляет — const USmartObjectDefinition* Definition = CastChecked<USmartObjectDefinition>(GetEditingObject());
789 Если (!Definition)
791   Возвращает {}
794 Объявляет — const TSharedPtr<FSmartObjectItemDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSmartObjectItemDragDropOp>();
795 Если (!DragDropOp.IsValid())
797   Возвращает {}
800 Объявляет — const TSharedPtr<FSmartObjectOutlinerItem> SourceItem = DragDropOp->Item.Pin();
801 Если (!SourceItem.IsValid() || !TargetItem.IsValid())
803   Возвращает {}
806 Объявляет — int32 SourceSlotIndex = INDEX_NONE;
807 Объявляет — int32 SourceDataDefinitionIndex = INDEX_NONE;
808 Вызывает Definition->FindSlotAndDefinitionDataIndexByID(SourceItem->ID, SourceSlotIndex, SourceDataDefinitionIndex)
810 Объявляет — int32 TargetSlotIndex = INDEX_NONE;
811 Объявляет — int32 TargetDataDefinitionIndex = INDEX_NONE;
812 Вызывает Definition->FindSlotAndDefinitionDataIndexByID(TargetItem->ID, TargetSlotIndex, TargetDataDefinitionIndex)
814 Если (SourceItem->Type == ESmartObjectSlotItemType::Slot && (TargetItem->Type == ESmartObjectSlotItemType::Slot || TargetItem->Type == ESmartObjectSlotItemType::SlotDefinitionData))
818   Если (TargetSlotIndex < SourceSlotIndex)
820     Возвращает EItemDropZone::AboveItem
822   Если (TargetSlotIndex > SourceSlotIndex)
824     Возвращает EItemDropZone::BelowItem
828 Возвращает {}
```

<a id="sym-745287"></a>

## FSmartObjectAssetToolkit::OnOutlinerAcceptDrop

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 831 · function

```
FReply FSmartObjectAssetToolkit::OnOutlinerAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,const TSharedPtr<FSmartObjectOutlinerItem> TargetItem)
```

AST · строки 831–856

```
833 Если (!ViewModel.IsValid())
835   Возвращает FReply::Unhandled()
838 Объявляет — const TSharedPtr<FSmartObjectItemDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSmartObjectItemDragDropOp>();
839 Если (!DragDropOp.IsValid())
841   Возвращает FReply::Unhandled()
844 Объявляет — const TSharedPtr<FSmartObjectOutlinerItem> SourceItem = DragDropOp->Item.Pin();
845 Если (!SourceItem.IsValid() || !TargetItem.IsValid())
847   Возвращает FReply::Unhandled()
850 Вызывает ViewModel->MoveSlot(SourceItem->ID, TargetItem->ID)
852 Вызывает UpdateCachedPreviewDataFromDefinition()
853 Вызывает UpdateDetailsSelection()
855 Возвращает FReply::Handled()
```

<a id="sym-745288"></a>

## FSmartObjectAssetToolkit::SpawnTab_PreviewSettings

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 858 · function

```
TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 858–908

```
860 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
861 Объявляет — FDetailsViewArgs DetailsViewArgs;
862 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
864 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
865 Записывает в StructureViewArgs.bShowObjects значение true
866 Записывает в StructureViewArgs.bShowAssets значение true
867 Записывает в StructureViewArgs.bShowClasses значение true
868 Записывает в StructureViewArgs.bShowInterfaces значение true
870 Записывает в PreviewDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
871 Вызывает PreviewDetailsView->GetOnFinishedChangingPropertiesDelegate().AddLambda([&](const FPropertyChangedEvent& PropertyChangedEvent) { USmartObjectDefinition* Definition = Cast<USmartObjectDefinition>(GetEditingObject()); // Ignore temporary interaction (dragging sliders, etc.) if (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet && CachedPreviewData.IsValid() && Definition) { { const FText PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetDisplayNameText() : FText::GetEmpty(); FScopedTransaction Transaction(FText::Format(LOCTEXT("OnPreviewValueChanged", "Set {0}"), PropertyName)); Definition->Modify(); if (const FSmartObjectDefinitionPreviewData* PreviewData = reinterpret_cast<const FSmartObjectDefinitionPreviewData*>(CachedPreviewData->GetStructMemory())) { Definition->PreviewData = *PreviewData; } } UpdatePreviewActor(); } })
894 Если (USmartObjectDefinition* Definition = Cast<USmartObjectDefinition>(GetEditingObject()))
896   Записывает в CachedPreviewData значение MakeShared<TStructOnScope<FSmartObjectDefinitionPreviewData>>(Definition->PreviewData)
897   Вызывает CachedPreviewData->SetPackage(Definition->GetPackage())
898   Вызывает PreviewDetailsView->SetStructureData(CachedPreviewData)
901 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSettingsTitle", "Preview Settings")) [ PreviewDetailsView->GetWidget().ToSharedRef() ];
907 Возвращает SpawnedTab
```

<a id="sym-745289"></a>

## FSmartObjectAssetToolkit::SpawnTab_PreviewSettings::__anonc95ff1f50802

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 872 · function

```
FSmartObjectAssetToolkit::SpawnTab_PreviewSettings::__anonc95ff1f50802(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 872–892

```
871 Захват лямбды — [&]
873 Объявляет — USmartObjectDefinition* Definition = Cast<USmartObjectDefinition>(GetEditingObject());
875 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet && CachedPreviewData.IsValid() && Definition)
880   Объявляет — const FText PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetDisplayNameText() : FText::GetEmpty();
881   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("OnPreviewValueChanged", "Set {0}"), PropertyName));
882   Вызывает Definition->Modify()
884   Если (const FSmartObjectDefinitionPreviewData* PreviewData = reinterpret_cast<const FSmartObjectDefinitionPreviewData*>(CachedPreviewData->GetStructMemory()))
886     Записывает в Definition->PreviewData значение *PreviewData
890   Вызывает UpdatePreviewActor()
```

<a id="sym-745290"></a>

## FSmartObjectAssetToolkit::PostUndo

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 910 · function

```
void FSmartObjectAssetToolkit::PostUndo(bool bSuccess)
```

AST · строки 910–915

```
912 Вызывает UpdateItemList()
913 Вызывает UpdateDetailsSelection()
914 Вызывает UpdateCachedPreviewDataFromDefinition()
```

<a id="sym-745291"></a>

## FSmartObjectAssetToolkit::PostRedo

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 917 · function

```
void FSmartObjectAssetToolkit::PostRedo(bool bSuccess)
```

AST · строки 917–922

```
919 Вызывает UpdateItemList()
920 Вызывает UpdateDetailsSelection()
921 Вызывает UpdateCachedPreviewDataFromDefinition()
```

<a id="sym-745292"></a>

## FSmartObjectAssetToolkit::UpdateCachedPreviewDataFromDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 924 · function

```
void FSmartObjectAssetToolkit::UpdateCachedPreviewDataFromDefinition()
```

AST · строки 924–939

```
926 Объявляет — const USmartObjectDefinition* Definition = Cast<USmartObjectDefinition>(GetEditingObject());
927 Если (Definition && CachedPreviewData.IsValid())
930   Если (FSmartObjectDefinitionPreviewData* PreviewData = reinterpret_cast<FSmartObjectDefinitionPreviewData*>(CachedPreviewData->GetStructMemory()))
932     Записывает в *PreviewData значение Definition->PreviewData
935   Вызывает UpdateDetailsSelection()
936   Вызывает PreviewDetailsView->GetDetailsView()->ForceRefresh()
937   Вызывает UpdatePreviewActor()
```

<a id="sym-745293"></a>

## FSmartObjectAssetToolkit::UpdatePreviewActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 941 · function

```
void FSmartObjectAssetToolkit::UpdatePreviewActor()
```

AST · строки 941–963

```
943 Вызывает SmartObjectViewportClient->ResetPreviewActor()
945 Объявляет — const USmartObjectDefinition* Definition = CastChecked<USmartObjectDefinition>(GetEditingObject());
946 Если (!Definition)
948   Завершает вызов без значения
951 Если (!Definition->PreviewData.ObjectActorClass.IsNull())
953   Вызывает SmartObjectViewportClient->SetPreviewActorClass(Definition->PreviewData.ObjectActorClass.LoadSynchronous())
955 Иначе
955   Если (Definition->PreviewData.ObjectMeshPath.IsValid())
957     Объявляет — UStaticMesh* PreviewMesh = Cast<UStaticMesh>(Definition->PreviewData.ObjectMeshPath.TryLoad());
958     Если (PreviewMesh)
960       Вызывает SmartObjectViewportClient->SetPreviewMesh(PreviewMesh)
```

<a id="sym-745294"></a>

## FSmartObjectAssetToolkit::UpdateItemList

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 965 · function

```
void FSmartObjectAssetToolkit::UpdateItemList()
```

AST · строки 965–1030

```
967 Объявляет — const USmartObjectDefinition* Definition = CastChecked<USmartObjectDefinition>(GetEditingObject());
968 Если (!Definition)
970   Завершает вызов без значения
974 Объявляет — TArray<TSharedPtr<FSmartObjectOutlinerItem>> OldItemList;
975 Вызывает UE::SmartObject::Editor::FlattenItemList(ItemList, OldItemList)
978 Объявляет — auto CreateItem = [&OldItemList](const FGuid ID, const ESmartObjectSlotItemType Type, TSharedPtr<FSmartObjectOutlinerItem> Parent) -> TSharedPtr<FSmartObjectOutlinerItem> { const int32 MatchIndex = OldItemList.IndexOfByPredicate([ID, Type](const TSharedPtr<FSmartObjectOutlinerItem>& Item) { return Item->ID == ID && Item->Type == Type; }); if (MatchIndex != INDEX_NONE) { TSharedPtr<FSmartObjectOutlinerItem> Item = OldItemList[MatchIndex]; OldItemList.RemoveAtSwap(MatchIndex); return Item; } TSharedPtr<FSmartObjectOutlinerItem> NewItem = MakeShared<FSmartObjectOutlinerItem>(); NewItem->ID = ID; NewItem->Type = Type; NewItem->Parent = Parent; return NewItem; };
1001 Объявляет — TSharedPtr<FSmartObjectOutlinerItem> Item = CreateItem(FGuid(), ESmartObjectSlotItemType::Object, /*Parent*/nullptr);
1002 Вызывает ItemList.Add(Item)
1005 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : Definition->DefinitionData)
1007   Объявляет — TSharedPtr<FSmartObjectOutlinerItem> DataOutlinerItem = CreateItem(DataProxy.ID, ESmartObjectSlotItemType::ObjectDefinitionData, Item);
1008   Вызывает Item->ChildItems.Add(DataOutlinerItem)
1013 Перебор — for (const FSmartObjectSlotDefinition& Slot : Definition->GetSlots())
1015   Объявляет — TSharedPtr<FSmartObjectOutlinerItem> SlotOutlinerItem = CreateItem(Slot.ID, ESmartObjectSlotItemType::Slot, /*Parent*/nullptr);
1016   Вызывает ItemList.Add(SlotOutlinerItem)
1019   Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : Slot.DefinitionData)
1021     Объявляет — TSharedPtr<FSmartObjectOutlinerItem> DataOutlinerItem = CreateItem(DataProxy.ID, ESmartObjectSlotItemType::SlotDefinitionData, SlotOutlinerItem);
1022     Вызывает SlotOutlinerItem->ChildItems.Add(DataOutlinerItem)
1026 Если (ItemTreeWidget)
1028   Вызывает ItemTreeWidget->RequestTreeRefresh()
```

<a id="sym-745295"></a>

## FSmartObjectAssetToolkit::UpdateItemList::__anonc95ff1f50902

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 979 · function

```
TSharedPtr<FSmartObjectOutlinerItem> FSmartObjectAssetToolkit::UpdateItemList::__anonc95ff1f50902(const FGuid ID, const ESmartObjectSlotItemType Type, TSharedPtr<FSmartObjectOutlinerItem> Parent)
```

Лямбда AST · строки 979–997

```
978 Захват лямбды — [&OldItemList]
980 Объявляет — const int32 MatchIndex = OldItemList.IndexOfByPredicate([ID, Type](const TSharedPtr<FSmartObjectOutlinerItem>& Item) { return Item->ID == ID && Item->Type == Type; });
985 Если (MatchIndex != INDEX_NONE)
987   Объявляет — TSharedPtr<FSmartObjectOutlinerItem> Item = OldItemList[MatchIndex];
988   Вызывает OldItemList.RemoveAtSwap(MatchIndex)
989   Возвращает Item
992 Объявляет — TSharedPtr<FSmartObjectOutlinerItem> NewItem = MakeShared<FSmartObjectOutlinerItem>();
993 Записывает в NewItem->ID значение ID
994 Записывает в NewItem->Type значение Type
995 Записывает в NewItem->Parent значение Parent
996 Возвращает NewItem
```

<a id="sym-745296"></a>

## FSmartObjectAssetToolkit::UpdateItemList::__anonc95ff1f50902::__anonc95ff1f50a02

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 981 · function

```
FSmartObjectAssetToolkit::UpdateItemList::__anonc95ff1f50902::__anonc95ff1f50a02(const TSharedPtr<FSmartObjectOutlinerItem>& Item)
```

Лямбда AST · строки 981–983

```
980 Захват лямбды — [ID, Type]
982 Возвращает Item->ID == ID && Item->Type == Type
```

<a id="sym-745297"></a>

## FSmartObjectAssetToolkit::OnClose

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 1033 · function

```
void FSmartObjectAssetToolkit::OnClose()
```

AST · строки 1033–1037

```
1035 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
1036 Вызывает FBaseAssetToolkit::OnClose()
```

<a id="sym-745298"></a>

## FSmartObjectAssetToolkit::AddReferencedObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 1039 · function

```
void FSmartObjectAssetToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1039–1041

```
1040 Пустое тело функции.
```

<a id="sym-745299"></a>

## FSmartObjectAssetToolkit::OnPropertyChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 1043 · function

```
void FSmartObjectAssetToolkit::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1043–1058

```
1045 Если (ObjectBeingModified == nullptr || ObjectBeingModified != GetEditingObject())
1047   Завершает вызов без значения
1050 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(USmartObjectDefinition, Slots) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(USmartObjectDefinition, DefinitionData))
1053   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this]() { UpdateItemList(); })
```

<a id="sym-745300"></a>

## FSmartObjectAssetToolkit::OnPropertyChanged::__anonc95ff1f50b02

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectAssetToolkit.cpp, строка 1054 · function

```
FSmartObjectAssetToolkit::OnPropertyChanged::__anonc95ff1f50b02()
```

Лямбда AST · строки 1054–1056

```
1053 Захват лямбды — [this]
1055 Вызывает UpdateItemList()
```

<a id="sym-745301"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.cpp, строка 12 · prototype

```
IMPLEMENT_HIT_PROXY(HSmartObjectItemProxy,HComponentVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-745302"></a>

## UE::SmartObject::Editor::Draw

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.cpp, строка 18 · function

```
void UE::SmartObject::Editor::Draw(const USmartObjectDefinition & Definition,TConstArrayView<FGuid> Selection,const FTransform & OwnerLocalToWorld,const FSceneView & View,FPrimitiveDrawInterface & PDI,const UWorld & World,const AActor * PreviewActor)
```

AST · строки 18–105

```
20 Объявляет — constexpr float DepthBias = 2.0f;
21 Объявляет — constexpr bool Screenspace = true;
23 Объявляет — FSmartObjectVisualizationContext VisContext(Definition, World);
24 Записывает в VisContext.OwnerLocalToWorld значение OwnerLocalToWorld
25 Записывает в VisContext.View значение &View
26 Записывает в VisContext.PDI значение &PDI
27 Записывает в VisContext.Font значение GEngine->GetSmallFont()
28 Записывает в VisContext.SelectedColor значение GetDefault<UEditorStyleSettings>()->SelectionColor
29 Записывает в VisContext.PreviewActor значение PreviewActor
31 Если (!VisContext.IsValidForDraw())
33   Завершает вызов без значения
36 Объявляет — FLinearColor Color = FColor::White;
37 Объявляет — FGuid SlotID;
38 Объявляет — bool bIsSelected = false;
40 Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> Slots = Definition.GetSlots();
41 Перебор — for (TConstEnumerateRef<FSmartObjectSlotDefinition> Slot : EnumerateRange(Slots))
43   Объявляет — constexpr FVector::FReal DebugCylinderRadius = 40.0;
44   Объявляет — constexpr FVector::FReal TickSize = 10.0;
46   Объявляет — const FTransform Transform = Definition.GetSlotWorldTransform(Slot.GetIndex(), OwnerLocalToWorld);
48   Записывает в bIsSelected значение false
49   Объявляет — float SlotSize = DebugCylinderRadius;
50   Объявляет — ESmartObjectSlotShape SlotShape = ESmartObjectSlotShape::Circle;
52   Ветка препроцессора — #if WITH_EDITORONLY_DATA
53     Записывает в Color значение Slot->bEnabled ? Slot->DEBUG_DrawColor : FColor::Silver
54     Записывает в SlotID значение Slot->ID
55     Записывает в SlotShape значение Slot->DEBUG_DrawShape
56     Записывает в SlotSize значение Slot->DEBUG_DrawSize
58     Если (Selection.Contains(Slot->ID))
60       Записывает в Color значение VisContext.SelectedColor
61       Записывает в bIsSelected значение true
65   Вызывает PDI.SetHitProxy(new HSmartObjectItemProxy(SlotID))
68   Объявляет — const FVector Location = Transform.GetLocation();
69   Объявляет — const FVector AxisX = Transform.GetUnitAxis(EAxis::X);
70   Объявляет — const FVector AxisY = Transform.GetUnitAxis(EAxis::Y);
73   Вызывает VisContext.DrawArrow(Location - AxisX * TickSize, Location + AxisX * SlotSize * 2.0, Color, /*ArrowHeadLength*/ 10.0f, /*EndLocationInset*/ 0.0f, SDPG_World, 2.0f, DepthBias, Screenspace)
74   Вызывает PDI.DrawTranslucentLine(Location - AxisY * TickSize, Location + AxisY * TickSize, Color, SDPG_World, 1.0f, DepthBias, Screenspace)
77   Если (SlotShape == ESmartObjectSlotShape::Circle)
79     Вызывает DrawCircle(&PDI, Location, AxisX, AxisY, Color, SlotSize, /*NumSides*/64, SDPG_World, /*Thickness*/4.f, DepthBias, Screenspace)
81   Иначе
81     Если (SlotShape == ESmartObjectSlotShape::Rectangle)
83       Вызывает DrawRectangle(&PDI, Location, AxisX, AxisY, Color.ToFColor(/*bSRGB*/true), SlotSize * 2.0f, SlotSize * 2.0f, SDPG_World, /*Thickness*/4.f, DepthBias, Screenspace)
87   Вызывает PDI.SetHitProxy(nullptr)
89   Перебор — for (TConstEnumerateRef<const FSmartObjectDefinitionDataProxy> DataProxy : EnumerateRange(Slot->DefinitionData))
91     Если (const FSmartObjectSlotAnnotation* Annotation = DataProxy->Data.GetPtr<FSmartObjectSlotAnnotation>())
93       Вызывает PDI.SetHitProxy(new HSmartObjectItemProxy(DataProxy->ID))
95       Записывает в VisContext.SlotIndex значение Slot.GetIndex()
96       Записывает в VisContext.AnnotationIndex значение DataProxy.GetIndex()
97       Записывает в VisContext.bIsSlotSelected значение bIsSelected
98       Записывает в VisContext.bIsAnnotationSelected значение Selection.Contains(DataProxy->ID)
100       Вызывает Annotation->DrawVisualization(VisContext)
```

<a id="sym-745303"></a>

## UE::SmartObject::Editor::DrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.cpp, строка 107 · function

```
void UE::SmartObject::Editor::DrawCanvas(const USmartObjectDefinition & Definition,TConstArrayView<FGuid> Selection,const FTransform & OwnerLocalToWorld,const FSceneView & View,FCanvas & Canvas,const UWorld & World,const AActor * PreviewActor)
```

AST · строки 107–159

```
109 Объявляет — FSmartObjectVisualizationContext VisContext(Definition, World);
110 Записывает в VisContext.OwnerLocalToWorld значение OwnerLocalToWorld
111 Записывает в VisContext.View значение &View
112 Записывает в VisContext.Canvas значение &Canvas
113 Записывает в VisContext.Font значение GEngine->GetSmallFont()
114 Записывает в VisContext.SelectedColor значение GetDefault<UEditorStyleSettings>()->SelectionColor
115 Записывает в VisContext.PreviewActor значение PreviewActor
117 Если (!VisContext.IsValidForDrawHUD())
119   Завершает вызов без значения
122 Объявляет — FColor Color = FColor::White;
123 Объявляет — bool bIsSelected = false;
125 Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> Slots = Definition.GetSlots();
126 Перебор — for (TConstEnumerateRef<FSmartObjectSlotDefinition> Slot : EnumerateRange(Slots))
128   Объявляет — const FTransform Transform = Definition.GetSlotWorldTransform(Slot.GetIndex(), OwnerLocalToWorld);
130   Записывает в bIsSelected значение false
131   Ветка препроцессора — #if WITH_EDITORONLY_DATA
132     Записывает в Color значение Slot->bEnabled ? Slot->DEBUG_DrawColor : FColor::Silver
134     Если (Selection.Contains(Slot->ID))
136       Записывает в Color значение FColor::Red
137       Записывает в bIsSelected значение true
142   Объявляет — const FVector SlotLocation = Transform.GetLocation();
143   Вызывает VisContext.DrawString(SlotLocation, *Slot->Name.ToString(), Color)
146   Перебор — for (TConstEnumerateRef<const FSmartObjectDefinitionDataProxy> DataProxy : EnumerateRange(Slot->DefinitionData))
148     Если (const FSmartObjectSlotAnnotation* Annotation = DataProxy->Data.GetPtr<FSmartObjectSlotAnnotation>())
150       Записывает в VisContext.SlotIndex значение Slot.GetIndex()
151       Записывает в VisContext.AnnotationIndex значение DataProxy.GetIndex()
152       Записывает в VisContext.bIsSlotSelected значение bIsSelected
153       Записывает в VisContext.bIsAnnotationSelected значение Selection.Contains(DataProxy->ID)
155       Вызывает Annotation->DrawVisualizationHUD(VisContext)
```

<a id="sym-745304"></a>

## FSmartObjectComponentVisualizer::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.cpp, строка 163 · function

```
void FSmartObjectComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 163–185

```
165 Если (View == nullptr || PDI == nullptr)
167   Завершает вызов без значения
170 Объявляет — const USmartObjectComponent* SOComp = Cast<const USmartObjectComponent>(Component);
171 Если (SOComp == nullptr)
173   Завершает вызов без значения
176 Объявляет — const USmartObjectDefinition* Definition = SOComp->GetDefinition();
177 Если (Definition == nullptr)
179   Завершает вызов без значения
182 Объявляет — const FTransform OwnerLocalToWorld = SOComp->GetComponentTransform();
184 Вызывает UE::SmartObject::Editor::Draw(*Definition, {}, OwnerLocalToWorld, *View, *PDI, *Component->GetWorld(), Component->GetOwner())
```

<a id="sym-745305"></a>

## FSmartObjectComponentVisualizer::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.cpp, строка 188 · function

```
void FSmartObjectComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 188–210

```
190 Если (View == nullptr || Canvas == nullptr)
192   Завершает вызов без значения
195 Объявляет — const USmartObjectComponent* SOComp = Cast<const USmartObjectComponent>(Component);
196 Если (SOComp == nullptr)
198   Завершает вызов без значения
201 Объявляет — const USmartObjectDefinition* Definition = SOComp->GetDefinition();
202 Если (Definition == nullptr)
204   Завершает вызов без значения
207 Объявляет — const FTransform OwnerLocalToWorld = SOComp->GetComponentTransform();
209 Вызывает UE::SmartObject::Editor::DrawCanvas(*Definition, {}, OwnerLocalToWorld, *View, *Canvas, *Component->GetWorld(), Component->GetOwner())
```

<a id="sym-745306"></a>

## HSmartObjectItemProxy::DECLARE_HIT_PROXY

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.h, строка 19 · prototype

```
HSmartObjectItemProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-745307"></a>

## HSmartObjectItemProxy::HSmartObjectItemProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.h, строка 21 · function

```
HSmartObjectItemProxy::HSmartObjectItemProxy(const FGuid InID)
```

AST · строки 21–24

```
22 Инициализирует — : HHitProxy(HPP_Foreground) , ItemID(InID)
24 Пустое тело функции.
```

<a id="sym-745308"></a>

## HSmartObjectItemProxy::GetMouseCursor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.h, строка 26 · function

```
EMouseCursor::Type HSmartObjectItemProxy::GetMouseCursor()
```

AST · строки 26–29

```
28 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-745309"></a>

## UE::SmartObject::Editor::Draw

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.h, строка 39 · prototype

```
void UE::SmartObject::Editor::Draw(const USmartObjectDefinition & Definition,TConstArrayView<FGuid> Selection,const FTransform & OwnerLocalToWorld,const FSceneView & View,FPrimitiveDrawInterface & PDI,const UWorld & World,const AActor * PreviewActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745302)

<a id="sym-745310"></a>

## UE::SmartObject::Editor::DrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.h, строка 40 · prototype

```
void UE::SmartObject::Editor::DrawCanvas(const USmartObjectDefinition & Definition,TConstArrayView<FGuid> Selection,const FTransform & OwnerLocalToWorld,const FSceneView & View,FCanvas & Canvas,const UWorld & World,const AActor * PreviewActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745303)

<a id="sym-745311"></a>

## FSmartObjectComponentVisualizer::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.h, строка 50 · prototype

```
UE_API void FSmartObjectComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0746.md#sym-745304)

<a id="sym-745312"></a>

## FSmartObjectComponentVisualizer::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectComponentVisualizer.h, строка 51 · prototype

```
UE_API void FSmartObjectComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0746.md#sym-745305)

<a id="sym-745313"></a>

## USmartObjectDefinitionFactory::USmartObjectDefinitionFactory

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectDefinitionFactory.cpp, строка 8 · function

```
USmartObjectDefinitionFactory::USmartObjectDefinitionFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в SupportedClass значение USmartObjectDefinition::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-745314"></a>

## USmartObjectDefinitionFactory::FactoryCreateNew

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectDefinitionFactory.cpp, строка 16 · function

```
UObject * USmartObjectDefinitionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,const FName Name,const EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–19

```
18 Возвращает NewObject<USmartObjectDefinition>(InParent, Class, Name, Flags)
```

<a id="sym-745315"></a>

## USmartObjectDefinitionFactory::FactoryCreateNew

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectDefinitionFactory.h, строка 19 · prototype

```
UE_API UObject * USmartObjectDefinitionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0746.md#sym-745314)

<a id="sym-745316"></a>

## FSmartObjectEditorStyle::Instance

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.cpp, строка 11 · prototype

```
TUniquePtr<FSmartObjectEditorStyle> FSmartObjectEditorStyle::Instance(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-745317"></a>

## FSmartObjectEditorStyle::FSmartObjectEditorStyle

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.cpp, строка 14 · function

```
FSmartObjectEditorStyle::FSmartObjectEditorStyle()
```

AST · строки 14–37

```
14 Инициализирует — : FSlateStyleSet("SmartObjectEditorStyle")
16 Объявляет — const FString PluginContentDir = FPaths::EnginePluginsDir() / TEXT("Runtime/SmartObjects/Resources");
17 Вызывает SetContentRoot(PluginContentDir)
19 Вызывает Set("ClassIcon.BlackboardKeyType_SOClaimHandle", new FSlateRoundedBoxBrush(FLinearColor(TypeColor), 2.5f, FVector2D(16.f, 5.f)))
21 Вызывает Set("ClassIcon.SmartObjectDefinition", new IMAGE_BRUSH_SVG("Icons/SmartObject_16", CoreStyleConstants::Icon16x16))
22 Вызывает Set("ClassThumbnail.SmartObjectDefinition", new IMAGE_BRUSH_SVG("Icons/SmartObject_64", CoreStyleConstants::Icon64x64))
23 Вызывает Set("ClassIcon.SmartObjectComponent", new IMAGE_BRUSH_SVG("Icons/SmartObject_16", CoreStyleConstants::Icon16x16))
24 Вызывает Set("ClassThumbnail.SmartObjectComponent", new IMAGE_BRUSH_SVG("Icons/SmartObject_64", CoreStyleConstants::Icon64x64))
26 Объявляет — FSlateFontInfo LargerDetailFont = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
27 Записывает в LargerDetailFont.Size значение 10
28 Вызывает Set("LargerDetailFont", LargerDetailFont)
30 Объявляет — FSlateFontInfo LargerDetailFontBold = FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"));
31 Записывает в LargerDetailFontBold.Size значение 10
32 Вызывает Set("LargerDetailFontBold", LargerDetailFontBold)
34 Вызывает Set("ItemSelection", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 2.0f, FStyleColors::Select, 2.0f))
36 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-745318"></a>

## FSmartObjectEditorStyle::~FSmartObjectEditorStyle

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.cpp, строка 39 · function

```
FSmartObjectEditorStyle::~FSmartObjectEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-745319"></a>

## FSmartObjectEditorStyle::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.cpp, строка 44 · function

```
FSmartObjectEditorStyle & FSmartObjectEditorStyle::Get()
```

Границы Ctags · строки 44–51

```
46 Если (!Instance.IsValid())
48   Записывает в Instance значение TUniquePtr<FSmartObjectEditorStyle>(new FSmartObjectEditorStyle)
50 Возвращает *(Instance.Get())
```

<a id="sym-745320"></a>

## FSmartObjectEditorStyle::Shutdown

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.cpp, строка 53 · function

```
void FSmartObjectEditorStyle::Shutdown()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Instance.Reset()
```

<a id="sym-745321"></a>

## FSmartObjectEditorStyle::~FSmartObjectEditorStyle

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.h, строка 10 · prototype

```
FSmartObjectEditorStyle::~FSmartObjectEditorStyle()
```

[Разбор связанной реализации](symbols-0746.md#sym-745318)

<a id="sym-745322"></a>

## FSmartObjectEditorStyle::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.h, строка 12 · prototype

```
FSmartObjectEditorStyle & FSmartObjectEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0746.md#sym-745319)

<a id="sym-745323"></a>

## FSmartObjectEditorStyle::Shutdown

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.h, строка 13 · prototype

```
void FSmartObjectEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0746.md#sym-745320)

<a id="sym-745324"></a>

## FSmartObjectEditorStyle::FSmartObjectEditorStyle

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectEditorStyle.h, строка 17 · prototype

```
FSmartObjectEditorStyle::FSmartObjectEditorStyle()
```

[Разбор связанной реализации](symbols-0746.md#sym-745317)

<a id="sym-745325"></a>

## FSmartObjectViewModel::FSmartObjectViewModel

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 12 · function

```
FSmartObjectViewModel::FSmartObjectViewModel(USmartObjectDefinition * InDefinition)
```

AST · строки 12–16

```
13 Инициализирует — : WeakDefinition(InDefinition)
15 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-745326"></a>

## FSmartObjectViewModel::~FSmartObjectViewModel

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 18 · function

```
FSmartObjectViewModel::~FSmartObjectViewModel()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-745327"></a>

## FSmartObjectViewModel::Register

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 23 · function

```
TSharedPtr<FSmartObjectViewModel> FSmartObjectViewModel::Register(USmartObjectDefinition * InDefinition)
```

AST · строки 23–36

```
25 Объявляет — TSharedPtr<FSmartObjectViewModel> ViewModel = Get(InDefinition);
26 Если (ViewModel.IsValid())
28   Вызывает ensureAlwaysMsgf(false, TEXT("Smart Object View model for %s already exsits."), *GetNameSafe(InDefinition))
29   Возвращает ViewModel
32 Записывает в ViewModel значение MakeShared<FSmartObjectViewModel>(InDefinition)
33 Вызывает AllViewModels.Add(ViewModel)
35 Возвращает ViewModel
```

<a id="sym-745328"></a>

## FSmartObjectViewModel::Unregister

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 38 · function

```
void FSmartObjectViewModel::Unregister()
```

AST · строки 38–41

```
40 Вызывает AllViewModels.Remove(AsShared())
```

<a id="sym-745329"></a>

## FSmartObjectViewModel::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 43 · function

```
TSharedPtr<FSmartObjectViewModel> FSmartObjectViewModel::Get(const USmartObjectDefinition * InDefinition)
```

AST · строки 43–51

```
45 Объявляет — TSharedPtr<FSmartObjectViewModel>* ViewModel = AllViewModels.FindByPredicate([InDefinition](const TSharedPtr<FSmartObjectViewModel>& ViewModel) { check(ViewModel.IsValid()); return ViewModel->WeakDefinition.Get() == InDefinition; });
50 Возвращает ViewModel ? *ViewModel : nullptr
```

<a id="sym-745330"></a>

## FSmartObjectViewModel::Get::__anona1b89cdb0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 46 · function

```
FSmartObjectViewModel::Get::__anona1b89cdb0102(const TSharedPtr<FSmartObjectViewModel>& ViewModel)
```

Лямбда AST · строки 46–49

```
45 Захват лямбды — [InDefinition]
47 Вызывает check(ViewModel.IsValid())
48 Возвращает ViewModel->WeakDefinition.Get() == InDefinition
```

<a id="sym-745331"></a>

## FSmartObjectViewModel::ResetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 53 · function

```
void FSmartObjectViewModel::ResetSelection()
```

AST · строки 53–63

```
55 Если (Selection.Num() > 0)
57   Вызывает Selection.Reset()
58   Если (OnSelectionChanged.IsBound())
60     Вызывает OnSelectionChanged.Broadcast(Selection)
```

<a id="sym-745332"></a>

## FSmartObjectViewModel::SetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 65 · function

```
void FSmartObjectViewModel::SetSelection(const TConstArrayView<FGuid> Items)
```

AST · строки 65–77

```
67 Вызывает Selection.Reset()
68 Перебор — for (const FGuid& Item : Items)
70   Вызывает Selection.AddUnique(Item)
73 Если (OnSelectionChanged.IsBound())
75   Вызывает OnSelectionChanged.Broadcast(Selection)
```

<a id="sym-745333"></a>

## FSmartObjectViewModel::AddToSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 79 · function

```
void FSmartObjectViewModel::AddToSelection(const FGuid & Item)
```

AST · строки 79–86

```
81 Вызывает Selection.AddUnique(Item)
82 Если (OnSelectionChanged.IsBound())
84   Вызывает OnSelectionChanged.Broadcast(Selection)
```

<a id="sym-745334"></a>

## FSmartObjectViewModel::RemoveFromSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 88 · function

```
void FSmartObjectViewModel::RemoveFromSelection(const FGuid & Item)
```

AST · строки 88–95

```
90 Вызывает Selection.Remove(Item)
91 Если (OnSelectionChanged.IsBound())
93   Вызывает OnSelectionChanged.Broadcast(Selection)
```

<a id="sym-745335"></a>

## FSmartObjectViewModel::IsSelected

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 97 · function

```
bool FSmartObjectViewModel::IsSelected(const FGuid & Item) const
```

Возвращает результат Selection.Contains с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Selection.Contains(Item)
```

<a id="sym-745336"></a>

## FSmartObjectViewModel::GetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 102 · function

```
TConstArrayView<FGuid> FSmartObjectViewModel::GetSelection() const
```

AST · строки 102–105

```
104 Возвращает Selection
```

<a id="sym-745337"></a>

## FSmartObjectViewModel::AddSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 107 · function

```
FGuid FSmartObjectViewModel::AddSlot(const FGuid InsertAfterSlotID)
```

AST · строки 107–139

```
109 Объявляет — FGuid NewSlotID;
111 Если (USmartObjectDefinition* Definition = WeakDefinition.Get())
114   Объявляет — FScopedTransaction Transaction(LOCTEXT("SmartObject_AddSlot", "Add Slot"));
115   Вызывает Definition->Modify()
117   Объявляет — int32 InsertAtIndex = 0;
118   Цикл — for ( ; InsertAtIndex < Definition->Slots.Num(); InsertAtIndex++)
120     Если (Definition->Slots[InsertAtIndex].ID == InsertAfterSlotID)
122       Операция — InsertAtIndex++
123       Выходит из ближайшего цикла или switch — break;
127   Объявляет — FSmartObjectSlotDefinition& Slot = Definition->Slots.InsertDefaulted_GetRef(InsertAtIndex);
128   Записывает в Slot.ID значение FGuid::NewGuid()
129   Записывает в NewSlotID значение Slot.ID
132   Если (OnSlotsChanged.IsBound())
134     Вызывает OnSlotsChanged.Broadcast(Definition)
138 Возвращает NewSlotID
```

<a id="sym-745338"></a>

## FSmartObjectViewModel::MoveSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 141 · function

```
void FSmartObjectViewModel::MoveSlot(const FGuid SourceSlotID,const FGuid TargetSlotID)
```

AST · строки 141–171

```
143 Если (USmartObjectDefinition* Definition = WeakDefinition.Get())
145   Объявляет — const int32 SourceSlotIndex = Definition->FindSlotByID(SourceSlotID);
147   Объявляет — int32 TargetSlotIndex = INDEX_NONE;
148   Объявляет — int32 TargetDataDefinitionIndex = INDEX_NONE;
149   Вызывает Definition->FindSlotAndDefinitionDataIndexByID(TargetSlotID, TargetSlotIndex, TargetDataDefinitionIndex)
151   Если (SourceSlotIndex == INDEX_NONE || TargetSlotIndex == INDEX_NONE)
154     Завершает вызов без значения
158   Объявляет — FScopedTransaction Transaction(LOCTEXT("SmartObject_MoveSlot", "Move Slot"));
159   Вызывает Definition->Modify()
161   Объявляет — const FSmartObjectSlotDefinition SlotCopy = Definition->Slots[SourceSlotIndex];
162   Вызывает Definition->Slots.RemoveAt(SourceSlotIndex)
163   Вызывает Definition->Slots.Insert(SlotCopy, TargetSlotIndex)
166   Если (OnSlotsChanged.IsBound())
168     Вызывает OnSlotsChanged.Broadcast(Definition)
```

<a id="sym-745339"></a>

## FSmartObjectViewModel::RemoveSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.cpp, строка 173 · function

```
void FSmartObjectViewModel::RemoveSlot(const FGuid SlotID)
```

AST · строки 173–195

```
175 Если (USmartObjectDefinition* Definition = WeakDefinition.Get())
177   Объявляет — const int32 SlotIndex = Definition->FindSlotByID(SlotID);
179   Если (SlotIndex == INDEX_NONE)
181     Завершает вызов без значения
185   Объявляет — FScopedTransaction Transaction(LOCTEXT("SmartObject_RemoveSlot", "Remove Slot"));
186   Вызывает Definition->Modify()
187   Вызывает Definition->Slots.RemoveAt(SlotIndex)
190   Если (OnSlotsChanged.IsBound())
192     Вызывает OnSlotsChanged.Broadcast(Definition)
```

<a id="sym-745340"></a>

## FSmartObjectViewModel::FSmartObjectViewModel

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 16 · prototype

```
FSmartObjectViewModel::FSmartObjectViewModel(USmartObjectDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745325)

<a id="sym-745341"></a>

## FSmartObjectViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 19 · prototype

```
FSmartObjectViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionChanged,TConstArrayView<FGuid>)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged,TConstArrayView<FGuid>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-745342"></a>

## FSmartObjectViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 20 · prototype

```
FSmartObjectViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSlotsChanged,USmartObjectDefinition *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSlotsChanged,USmartObjectDefinition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-745343"></a>

## FSmartObjectViewModel::Register

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 22 · prototype

```
TSharedPtr<FSmartObjectViewModel> FSmartObjectViewModel::Register(USmartObjectDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745327)

<a id="sym-745344"></a>

## FSmartObjectViewModel::Unregister

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 23 · prototype

```
void FSmartObjectViewModel::Unregister()
```

[Разбор связанной реализации](symbols-0746.md#sym-745328)

<a id="sym-745345"></a>

## FSmartObjectViewModel::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 24 · prototype

```
TSharedPtr<FSmartObjectViewModel> FSmartObjectViewModel::Get(const USmartObjectDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745329)

<a id="sym-745346"></a>

## FSmartObjectViewModel::ResetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 26 · prototype

```
void FSmartObjectViewModel::ResetSelection()
```

[Разбор связанной реализации](symbols-0746.md#sym-745331)

<a id="sym-745347"></a>

## FSmartObjectViewModel::SetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 27 · prototype

```
void FSmartObjectViewModel::SetSelection(const TConstArrayView<FGuid> Items)
```

[Разбор связанной реализации](symbols-0746.md#sym-745332)

<a id="sym-745348"></a>

## FSmartObjectViewModel::AddToSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 28 · prototype

```
void FSmartObjectViewModel::AddToSelection(const FGuid & Item)
```

[Разбор связанной реализации](symbols-0746.md#sym-745333)

<a id="sym-745349"></a>

## FSmartObjectViewModel::RemoveFromSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 29 · prototype

```
void FSmartObjectViewModel::RemoveFromSelection(const FGuid & Item)
```

[Разбор связанной реализации](symbols-0746.md#sym-745334)

<a id="sym-745350"></a>

## FSmartObjectViewModel::IsSelected

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 30 · prototype

```
bool FSmartObjectViewModel::IsSelected(const FGuid & Item) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745335)

<a id="sym-745351"></a>

## FSmartObjectViewModel::GetSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 31 · prototype

```
TConstArrayView<FGuid> FSmartObjectViewModel::GetSelection() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745336)

<a id="sym-745352"></a>

## FSmartObjectViewModel::GetOnSelectionChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 34 · function

```
FOnSelectionChanged & FSmartObjectViewModel::GetOnSelectionChanged()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnSelectionChanged
```

<a id="sym-745353"></a>

## FSmartObjectViewModel::GetOnSlotsChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 36 · function

```
FOnSlotsChanged & FSmartObjectViewModel::GetOnSlotsChanged()
```

Границы Ctags · строки 36–36

```
36 Возвращает OnSlotsChanged
```

<a id="sym-745354"></a>

## FSmartObjectViewModel::AddSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 38 · prototype

```
FGuid FSmartObjectViewModel::AddSlot(const FGuid InsertAfterSlotID)
```

[Разбор связанной реализации](symbols-0746.md#sym-745337)

<a id="sym-745355"></a>

## FSmartObjectViewModel::MoveSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 39 · prototype

```
void FSmartObjectViewModel::MoveSlot(const FGuid SourceSlotID,const FGuid TargetSlotID)
```

[Разбор связанной реализации](symbols-0746.md#sym-745338)

<a id="sym-745356"></a>

## FSmartObjectViewModel::RemoveSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 40 · prototype

```
void FSmartObjectViewModel::RemoveSlot(const FGuid SlotID)
```

[Разбор связанной реализации](symbols-0746.md#sym-745339)

<a id="sym-745357"></a>

## FSmartObjectViewModel::GetAsset

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectViewModel.h, строка 42 · function

```
USmartObjectDefinition * FSmartObjectViewModel::GetAsset() const
```

Возвращает результат WeakDefinition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает WeakDefinition.Get()
```

<a id="sym-745358"></a>

## FSmartObjectsEditorModule::StartupModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectsEditorModule.cpp, строка 29 · prototype

```
void FSmartObjectsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0746.md#sym-745361)

<a id="sym-745359"></a>

## FSmartObjectsEditorModule::ShutdownModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectsEditorModule.cpp, строка 30 · prototype

```
void FSmartObjectsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0746.md#sym-745362)

<a id="sym-745360"></a>

## FSmartObjectsEditorModule::RegisterComponentVisualizer

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectsEditorModule.cpp, строка 32 · prototype

```
void FSmartObjectsEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

[Разбор связанной реализации](symbols-0746.md#sym-745363)

<a id="sym-745361"></a>

## FSmartObjectsEditorModule::StartupModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectsEditorModule.cpp, строка 38 · function

```
void FSmartObjectsEditorModule::StartupModule()
```

AST · строки 38–64

```
40 Вызывает FSmartObjectEditorStyle::Get()
43 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
44 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SmartObjectSlotDefinition", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSmartObjectSlotDefinitionDetails::MakeInstance))
45 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SmartObjectDefinitionDataProxy", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSmartObjectDefinitionDataProxyDetails::MakeInstance))
46 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SmartObjectSlotReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSmartObjectSlotReferenceDetails::MakeInstance))
47 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SmartObjectDefinitionReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSmartObjectDefinitionReferenceDetails::MakeInstance))
48 Вызывает PropertyModule.RegisterCustomClassLayout("SmartObjectDefinition", FOnGetDetailCustomizationInstance::CreateStatic(&FSmartObjectDefinitionDetails::MakeInstance))
50 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
53 Вызывает RegisterComponentVisualizer(USmartObjectComponent::StaticClass()->GetFName(), MakeShareable(new FSmartObjectComponentVisualizer))
56 Вызывает FEditorBuildUtils::RegisterCustomBuildType( UE::SmartObject::EditorBuildType, FCanDoEditorBuildDelegate::CreateStatic(&UWorldPartitionSmartObjectCollectionBuilder::CanBuildCollections), FDoEditorBuildDelegate::CreateStatic(&UWorldPartitionSmartObjectCollectionBuilder::BuildCollections), /*BuildAllExtensionPoint*/NAME_None, /*MenuEntryLabel*/LOCTEXT("BuildCollections", "Build Smart Object Collections"), /*MenuSectionLabel*/LOCTEXT("Gameplay", "Gameplay"), /*bExternalProcess*/true)
```

<a id="sym-745362"></a>

## FSmartObjectsEditorModule::ShutdownModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectsEditorModule.cpp, строка 66 · function

```
void FSmartObjectsEditorModule::ShutdownModule()
```

AST · строки 66–92

```
69 Вызывает FEditorBuildUtils::UnregisterCustomBuildType(UE::SmartObject::EditorBuildType)
72 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
74   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
75   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("SmartObjectSlotDefinition")
76   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("SmartObjectDefinitionDataItem")
77   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("SmartObjectSlotReference")
78   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("SmartObjectDefinitionReference")
79   Вызывает PropertyModule.UnregisterCustomClassLayout("SmartObjectDefinition")
83 Если (GEngine)
85   Перебор — for (const FName ClassName : RegisteredComponentClassNames)
87     Вызывает GUnrealEd->UnregisterComponentVisualizer(ClassName)
91 Вызывает FSmartObjectEditorStyle::Shutdown()
```

<a id="sym-745363"></a>

## FSmartObjectsEditorModule::RegisterComponentVisualizer

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/SmartObjectsEditorModule.cpp, строка 94 · function

```
void FSmartObjectsEditorModule::RegisterComponentVisualizer(const FName ComponentClassName,const TSharedPtr<FComponentVisualizer> Visualizer)
```

AST · строки 94–103

```
96 Если (GUnrealEd != nullptr && Visualizer.IsValid())
98   Вызывает GUnrealEd->RegisterComponentVisualizer(ComponentClassName, Visualizer)
99   Вызывает Visualizer->OnRegister()
101   Вызывает RegisteredComponentClassNames.Add(ComponentClassName)
```

<a id="sym-745364"></a>

## UWorldPartitionSmartObjectCollectionBuilder::UWorldPartitionSmartObjectCollectionBuilder

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/WorldPartitionSmartObjectCollectionBuilder.cpp, строка 24 · function

```
UWorldPartitionSmartObjectCollectionBuilder::UWorldPartitionSmartObjectCollectionBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–28

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в IterativeCellSize значение 51200
```

<a id="sym-745365"></a>

## UWorldPartitionSmartObjectCollectionBuilder::PreRun

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/WorldPartitionSmartObjectCollectionBuilder.cpp, строка 30 · function

```
bool UWorldPartitionSmartObjectCollectionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 30–103

```
32 Вызывает Super::PreRun(World, PackageHelper)
34 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = UWorld::GetSubsystem<USmartObjectSubsystem>(World);
35 Если (SmartObjectSubsystem == nullptr)
37   Вызывает UE_LOGF(LogSmartObject, Error, "SmartObjectSubsystem not found.")
38   Возвращает false
43 Вызывает NumSmartObjectsBefore.Reserve(SmartObjectSubsystem->GetRegisteredCollections().Num())
44 Вызывает OriginalContentsHash.Reserve(SmartObjectSubsystem->GetRegisteredCollections().Num())
47 Объявляет — TArray<TWeakObjectPtr<ASmartObjectPersistentCollection>> RegisteredCollections(SmartObjectSubsystem->GetRegisteredCollections());
48 Перебор — for (const TWeakObjectPtr<ASmartObjectPersistentCollection>& WeakCollection : RegisteredCollections)
50   Если (ASmartObjectPersistentCollection* Collection = WeakCollection.Get())
52     Вызывает NumSmartObjectsBefore.Add(Collection->GetEntries().Num())
53     Вызывает OriginalContentsHash.Add(GetTypeHash(Collection->GetSmartObjectContainer()))
57     Вызывает SmartObjectSubsystem->UnregisterCollection(*Collection)
58     Вызывает Collection->ResetCollection()
59     Вызывает SmartObjectSubsystem->RegisterCollection(*Collection)
61   Иначе
63     Вызывает NumSmartObjectsBefore.Add(0)
64     Вызывает OriginalContentsHash.Add(0)
69 Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
70 Если (!WorldPartition)
72   Вызывает UE_LOGF(LogSmartObject, Error, "Failed to retrieve WorldPartition.")
73   Возвращает false
77 Объявляет — TArray<USmartObjectComponent*> ExistingSOComponents;
78 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, AActor::StaticClass(), [this, WorldPartition, &ExistingSOComponents](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (ActorDescInstance->HasProperty(UE::SmartObject::WithSmartObjectTag) && ActorDescInstance->GetDataLayers().Num() > 0) { FWorldPartitionReference& ActorReference = SmartObjectReferences.Emplace_GetRef(WorldPartition, ActorDescInstance->GetGuid()); if (AActor* Actor = ActorReference.GetActor()) { if (USmartObjectComponent* SOComponent = Actor->GetComponentByClass<USmartObjectComponent>()) { ExistingSOComponents.Add(SOComponent); } } } return true; })
97 Перебор — for (USmartObjectComponent* SOComponent : ExistingSOComponents)
99   Вызывает SmartObjectSubsystem->RegisterSmartObject(SOComponent)
102 Возвращает true
```

<a id="sym-745366"></a>

## UWorldPartitionSmartObjectCollectionBuilder::PreRun::__anon3e4c5ea40102

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/WorldPartitionSmartObjectCollectionBuilder.cpp, строка 79 · function

```
UWorldPartitionSmartObjectCollectionBuilder::PreRun::__anon3e4c5ea40102(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 79–94

```
78 Захват лямбды — [this, WorldPartition, &ExistingSOComponents]
80 Если (ActorDescInstance->HasProperty(UE::SmartObject::WithSmartObjectTag) && ActorDescInstance->GetDataLayers().Num() > 0)
83   Объявляет — FWorldPartitionReference& ActorReference = SmartObjectReferences.Emplace_GetRef(WorldPartition, ActorDescInstance->GetGuid());
84   Если (AActor* Actor = ActorReference.GetActor())
86     Если (USmartObjectComponent* SOComponent = Actor->GetComponentByClass<USmartObjectComponent>())
88       Вызывает ExistingSOComponents.Add(SOComponent)
93 Возвращает true
```

<a id="sym-745367"></a>

## UWorldPartitionSmartObjectCollectionBuilder::RunInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/WorldPartitionSmartObjectCollectionBuilder.cpp, строка 105 · function

```
bool UWorldPartitionSmartObjectCollectionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 105–118

```
107 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = UWorld::GetSubsystem<USmartObjectSubsystem>(World);
108 Если (SmartObjectSubsystem == nullptr)
111   Возвращает false
115 Вызывает SmartObjectSubsystem->IterativelyBuildCollections()
117 Возвращает true
```

<a id="sym-745368"></a>

## UWorldPartitionSmartObjectCollectionBuilder::PostRun

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/WorldPartitionSmartObjectCollectionBuilder.cpp, строка 120 · function

```
bool UWorldPartitionSmartObjectCollectionBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

AST · строки 120–237

```
122 Вызывает Super::PostRun(World, PackageHelper, bInRunSuccess)
124 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = UWorld::GetSubsystem<USmartObjectSubsystem>(World);
125 Если (SmartObjectSubsystem == nullptr)
127   Возвращает false
130 Объявляет — bool bErrorsEncountered = !bInRunSuccess;
132 Объявляет — const int32 CollectionsCount = SmartObjectSubsystem->GetMutableRegisteredCollections().Num();
133 Цикл — for (int32 CollectionIndex = 0; CollectionIndex < CollectionsCount; ++CollectionIndex)
135   Объявляет — ASmartObjectPersistentCollection* Collection = SmartObjectSubsystem->GetMutableRegisteredCollections()[CollectionIndex].Get();
136   Если (Collection == nullptr)
138     Переходит к следующей итерации — continue;
141   Объявляет — const int32 NumSmartObjectsAfter = Collection->GetEntries().Num();
143   Если (NumSmartObjectsBefore[CollectionIndex] == NumSmartObjectsAfter)
145     Если (NumSmartObjectsAfter == 0 && bRemoveEmptyCollections == false)
148       Переходит к следующей итерации — continue;
150     Иначе
152       Объявляет — const uint32 NewHash = GetTypeHash(Collection->GetSmartObjectContainer());
153       Если (NewHash == OriginalContentsHash[CollectionIndex])
156         Переходит к следующей итерации — continue;
161   Вызывает Collection->MarkPackageDirty()
163   Объявляет — UPackage* Package = Collection->GetPackage();
164   Вызывает ensure(Package->IsDirty())
166   Объявляет — const bool bDeletePackage = UPackage::IsEmptyPackage(Package) || (NumSmartObjectsAfter == 0 && bRemoveEmptyCollections);
168   Если (bDeletePackage)
170     Вызывает UE_LOGF(LogSmartObject, Log, "Deleting package %ls.", *Package->GetName())
171     Если (!PackageHelper.Delete(Package))
173       Вызывает UE_LOGF(LogSmartObject, Error, "Error deleting package.")
174       Записывает в bErrorsEncountered значение true
177   Иначе
181     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckoutPackage)
182     Если (PackageHelper.UseSourceControl())
184       Вызывает FEditorFileUtils::CheckoutPackages({Package}, /*OutPackagesCheckedOut*/nullptr, /*bErrorIfAlreadyCheckedOut*/false)
186     Иначе
189       Объявляет — const FString PackageFilename = SourceControlHelpers::PackageFilename(Package);
190       Если (IPlatformFile::GetPlatformPhysical().FileExists(*PackageFilename))
192         Если (!IPlatformFile::GetPlatformPhysical().SetReadOnly(*PackageFilename, /*bNewReadOnlyValue*/false))
194           Вызывает UE_LOGF(LogSmartObject, Error, "Error setting %ls writable", *PackageFilename)
195           Записывает в bErrorsEncountered значение true
196           Переходит к следующей итерации — continue;
204     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SavingPackage)
205     Вызывает UE_LOGF(LogSmartObject, Log, "   Saving package  %ls.", *Package->GetName())
206     Объявляет — const FString PackageFileName = SourceControlHelpers::PackageFilename(Package);
207     Объявляет — FSavePackageArgs SaveArgs;
208     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
209     Записывает в SaveArgs.SaveFlags значение SAVE_None
210     Если (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
212       Вызывает UE_LOGF(LogSmartObject, Error, "Error saving package %ls.", *Package->GetName())
213       Записывает в bErrorsEncountered значение true
214       Переходит к следующей итерации — continue;
220     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddingToSourceControl)
221     Вызывает UE_LOGF(LogSmartObject, Log, "Adding package to source control.")
223     Если (!PackageHelper.AddToSourceControl(Package))
225       Вызывает UE_LOGF(LogSmartObject, Error, "Error adding package %ls to source control.", *Package->GetName())
226       Записывает в bErrorsEncountered значение true
227       Переходит к следующей итерации — continue;
234 Вызывает SmartObjectReferences.Empty()
236 Возвращает (bErrorsEncountered == false)
```

<a id="sym-745369"></a>

## UWorldPartitionSmartObjectCollectionBuilder::CanBuildCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/WorldPartitionSmartObjectCollectionBuilder.cpp, строка 239 · function

```
bool UWorldPartitionSmartObjectCollectionBuilder::CanBuildCollections(const UWorld * InWorld,FName BuildOption)
```

AST · строки 239–242

```
241 Возвращает InWorld != nullptr && InWorld->IsPartitionedWorld()
```

<a id="sym-745370"></a>

## UWorldPartitionSmartObjectCollectionBuilder::BuildCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Private/WorldPartitionSmartObjectCollectionBuilder.cpp, строка 244 · function

```
EEditorBuildResult UWorldPartitionSmartObjectCollectionBuilder::BuildCollections(UWorld * InWorld,FName BuildOption)
```

AST с фрагментами · строки 244–268

```
246 Фрагмент с неоднозначным синтаксисом — check(InWorld) const
248 Объявляет — FString& PackageToReloadOnSuccess = GetNameSafe(InWorld->GetPackage());
251 Объявляет — const FString ProjectPath = FPaths::IsProjectFilePathSet() ? FPaths::GetProjectFilePath() : FApp::GetProjectName();
253 Объявляет — const ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
255 Объявляет — const FString Arguments = FString::Printf(TEXT("\"%s\" -run=WorldPartitionBuilderCommandlet %s %s -SCCProvider=%s"), *ProjectPath, *PackageToReloadOnSuccess, TEXT(" -AllowCommandletRendering -Builder=WorldPartitionSmartObjectCollectionBuilder -log=WPSmartObjectCollectionBuilderLog.txt -logcmds=\"LogSmartObject VeryVerbose\""), *SCCProvider.GetName().ToString());
261 Объявляет — const bool bSuccess = FEditorBuildUtils::RunWorldPartitionBuilder(PackageToReloadOnSuccess, LOCTEXT("WorldPartitionBuildSmartObjectCollectionProgress", "Building smart object collections..."), LOCTEXT("WorldPartitionBuildSmartObjectCollectionCancelled", "Building smart object collections cancelled!"), LOCTEXT("WorldPartitionBuildSmartObjectCollectionFailed", "Errors occured during the build process, please refer to the logs ('WPSmartObjectCollectionBuilderLog.txt')."), Arguments);
267 Возвращает bSuccess ? EEditorBuildResult::Success : EEditorBuildResult::Skipped
```

<a id="sym-745371"></a>

## USmartObjectAssetEditor::SetObjectToEdit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetEditor.h, строка 15 · prototype

```
void USmartObjectAssetEditor::SetObjectToEdit(UObject * InObject)
```

[Разбор связанной реализации](symbols-0746.md#sym-745195)

<a id="sym-745372"></a>

## USmartObjectAssetEditor::GetObjectsToEdit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetEditor.h, строка 18 · prototype

```
void USmartObjectAssetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

[Разбор связанной реализации](symbols-0746.md#sym-745194)

<a id="sym-745373"></a>

## USmartObjectAssetEditor::CreateToolkit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetEditor.h, строка 19 · prototype

```
TSharedPtr<FBaseAssetToolkit> USmartObjectAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0746.md#sym-745196)

<a id="sym-745374"></a>

## FSmartObjectAssetToolkit::FSmartObjectAssetToolkit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 27 · prototype

```
UE_API FSmartObjectAssetToolkit::FSmartObjectAssetToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745259)

<a id="sym-745375"></a>

## FSmartObjectAssetToolkit::~FSmartObjectAssetToolkit

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 28 · prototype

```
UE_API FSmartObjectAssetToolkit::~FSmartObjectAssetToolkit()
```

[Разбор связанной реализации](symbols-0746.md#sym-745260)

<a id="sym-745376"></a>

## FSmartObjectAssetToolkit::CreateEditorViewportClient

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 30 · prototype

```
UE_API TSharedPtr<FEditorViewportClient> FSmartObjectAssetToolkit::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745261)

<a id="sym-745377"></a>

## FSmartObjectAssetToolkit::PostInitAssetEditor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 33 · prototype

```
UE_API void FSmartObjectAssetToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0746.md#sym-745263)

<a id="sym-745378"></a>

## FSmartObjectAssetToolkit::RegisterTabSpawners

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 34 · prototype

```
UE_API void FSmartObjectAssetToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0746.md#sym-745265)

<a id="sym-745379"></a>

## FSmartObjectAssetToolkit::OnClose

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 35 · prototype

```
UE_API void FSmartObjectAssetToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0746.md#sym-745297)

<a id="sym-745380"></a>

## FSmartObjectAssetToolkit::SetEditingObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 36 · prototype

```
UE_API void FSmartObjectAssetToolkit::SetEditingObject(class UObject * InObject)
```

[Разбор связанной реализации](symbols-0746.md#sym-745262)

<a id="sym-745381"></a>

## FSmartObjectAssetToolkit::AddReferencedObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 38 · prototype

```
UE_API void FSmartObjectAssetToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0746.md#sym-745298)

<a id="sym-745382"></a>

## FSmartObjectAssetToolkit::GetReferencerName

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 39 · function

```
FString FSmartObjectAssetToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSmartObjectAssetToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("FSmartObjectAssetToolkit")
```

<a id="sym-745383"></a>

## FSmartObjectAssetToolkit::PostUndo

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 44 · prototype

```
UE_API void FSmartObjectAssetToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0746.md#sym-745290)

<a id="sym-745384"></a>

## FSmartObjectAssetToolkit::PostRedo

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 45 · prototype

```
UE_API void FSmartObjectAssetToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0746.md#sym-745291)

<a id="sym-745385"></a>

## FSmartObjectAssetToolkit::OnParametersChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 49 · prototype

```
UE_API void FSmartObjectAssetToolkit::OnParametersChanged(const USmartObjectDefinition & SmartObjectDefinition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745264)

<a id="sym-745386"></a>

## FSmartObjectAssetToolkit::UpdatePreviewActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 51 · prototype

```
UE_API void FSmartObjectAssetToolkit::UpdatePreviewActor()
```

[Разбор связанной реализации](symbols-0746.md#sym-745293)

<a id="sym-745387"></a>

## FSmartObjectAssetToolkit::UpdateCachedPreviewDataFromDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 52 · prototype

```
UE_API void FSmartObjectAssetToolkit::UpdateCachedPreviewDataFromDefinition()
```

[Разбор связанной реализации](symbols-0746.md#sym-745292)

<a id="sym-745388"></a>

## FSmartObjectAssetToolkit::UpdateItemList

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 54 · prototype

```
UE_API void FSmartObjectAssetToolkit::UpdateItemList()
```

[Разбор связанной реализации](symbols-0746.md#sym-745294)

<a id="sym-745389"></a>

## FSmartObjectAssetToolkit::OnPropertyChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 57 · prototype

```
UE_API void FSmartObjectAssetToolkit::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745299)

Комментарий исходника

```
Callback to detect changes in number of slot to keep gizmos in sync.
```

<a id="sym-745390"></a>

## FSmartObjectAssetToolkit::SpawnTab_PreviewSettings

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 60 · prototype

```
UE_API TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0746.md#sym-745288)

Комментарий исходника

```
Creates a tab allowing the user to select a mesh or actor template to spawn in the preview scene.
```

<a id="sym-745391"></a>

## FSmartObjectAssetToolkit::SpawnTab_Outliner

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 61 · prototype

```
UE_API TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_Outliner(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0746.md#sym-745267)

<a id="sym-745392"></a>

## FSmartObjectAssetToolkit::SpawnTab_SelectionDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 62 · prototype

```
UE_API TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_SelectionDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0746.md#sym-745269)

<a id="sym-745393"></a>

## FSmartObjectAssetToolkit::SpawnTab_SceneViewport

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 63 · prototype

```
UE_API TSharedRef<SDockTab> FSmartObjectAssetToolkit::SpawnTab_SceneViewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0746.md#sym-745266)

<a id="sym-745394"></a>

## FSmartObjectAssetToolkit::OnGenerateRow

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 65 · prototype

```
UE_API TSharedRef<ITableRow> FSmartObjectAssetToolkit::OnGenerateRow(TSharedPtr<FSmartObjectOutlinerItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0746.md#sym-745274)

<a id="sym-745395"></a>

## FSmartObjectAssetToolkit::OnGetChildren

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 66 · prototype

```
UE_API void FSmartObjectAssetToolkit::OnGetChildren(TSharedPtr<FSmartObjectOutlinerItem> InItem,TArray<TSharedPtr<FSmartObjectOutlinerItem>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745278)

<a id="sym-745396"></a>

## FSmartObjectAssetToolkit::OnOutlinerSelectionChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 67 · prototype

```
UE_API void FSmartObjectAssetToolkit::OnOutlinerSelectionChanged(TSharedPtr<FSmartObjectOutlinerItem> SelectedItem,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0746.md#sym-745279)

<a id="sym-745397"></a>

## FSmartObjectAssetToolkit::OnOutlinerContextMenu

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 68 · prototype

```
UE_API TSharedPtr<SWidget> FSmartObjectAssetToolkit::OnOutlinerContextMenu()
```

[Разбор связанной реализации](symbols-0746.md#sym-745280)

<a id="sym-745398"></a>

## FSmartObjectAssetToolkit::HandleSelectionChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 69 · prototype

```
UE_API void FSmartObjectAssetToolkit::HandleSelectionChanged(TConstArrayView<FGuid> Selection)
```

[Разбор связанной реализации](symbols-0746.md#sym-745283)

<a id="sym-745399"></a>

## FSmartObjectAssetToolkit::HandleSlotsChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 70 · prototype

```
UE_API void FSmartObjectAssetToolkit::HandleSlotsChanged(USmartObjectDefinition * Definition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745284)

<a id="sym-745400"></a>

## FSmartObjectAssetToolkit::OnOutlinerDragDetected

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 72 · prototype

```
UE_API FReply FSmartObjectAssetToolkit::OnOutlinerDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745285)

<a id="sym-745401"></a>

## FSmartObjectAssetToolkit::OnOutlinerCanAcceptDrop

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 73 · prototype

```
UE_API TOptional<EItemDropZone> FSmartObjectAssetToolkit::OnOutlinerCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,const TSharedPtr<FSmartObjectOutlinerItem> TargetItem) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745286)

<a id="sym-745402"></a>

## FSmartObjectAssetToolkit::OnOutlinerAcceptDrop

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 74 · prototype

```
UE_API FReply FSmartObjectAssetToolkit::OnOutlinerAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,const TSharedPtr<FSmartObjectOutlinerItem> TargetItem)
```

[Разбор связанной реализации](symbols-0746.md#sym-745287)

<a id="sym-745403"></a>

## FSmartObjectAssetToolkit::UpdateDetailsSelection

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 76 · prototype

```
UE_API void FSmartObjectAssetToolkit::UpdateDetailsSelection()
```

[Разбор связанной реализации](symbols-0746.md#sym-745270)

<a id="sym-745404"></a>

## FSmartObjectAssetToolkit::GetOutlinerItemDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 78 · prototype

```
UE_API FText FSmartObjectAssetToolkit::GetOutlinerItemDescription(TSharedPtr<FSmartObjectOutlinerItem> Item) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745271)

<a id="sym-745405"></a>

## FSmartObjectAssetToolkit::GetOutlinerItemColor

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectAssetToolkit.h, строка 79 · prototype

```
UE_API FSlateColor FSmartObjectAssetToolkit::GetOutlinerItemColor(TSharedPtr<FSmartObjectOutlinerItem> Item) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745273)

<a id="sym-745406"></a>

## ISmartObjectsEditorModule::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectsEditorModule.h, строка 21 · function

```
ISmartObjectsEditorModule & ISmartObjectsEditorModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<ISmartObjectsEditorModule>("SmartObjectsEditorModule")
```

<a id="sym-745407"></a>

## ISmartObjectsEditorModule::IsAvailable

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/SmartObjectsEditorModule.h, строка 31 · function

```
bool ISmartObjectsEditorModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("SmartObjectsEditorModule")
```

<a id="sym-745408"></a>

## UWorldPartitionSmartObjectCollectionBuilder::CanBuildCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/WorldPartitionSmartObjectCollectionBuilder.h, строка 22 · prototype

```
UE_API bool UWorldPartitionSmartObjectCollectionBuilder::CanBuildCollections(const UWorld * InWorld,FName BuildOption)
```

[Разбор связанной реализации](symbols-0746.md#sym-745369)

<a id="sym-745409"></a>

## UWorldPartitionSmartObjectCollectionBuilder::BuildCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/WorldPartitionSmartObjectCollectionBuilder.h, строка 23 · prototype

```
UE_API EEditorBuildResult UWorldPartitionSmartObjectCollectionBuilder::BuildCollections(UWorld * InWorld,FName BuildOption)
```

[Разбор связанной реализации](symbols-0746.md#sym-745370)

<a id="sym-745410"></a>

## UWorldPartitionSmartObjectCollectionBuilder::RequiresCommandletRendering

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/WorldPartitionSmartObjectCollectionBuilder.h, строка 26 · function

```
bool UWorldPartitionSmartObjectCollectionBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-745411"></a>

## UWorldPartitionSmartObjectCollectionBuilder::GetLoadingMode

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/WorldPartitionSmartObjectCollectionBuilder.h, строка 27 · function

```
ELoadingMode UWorldPartitionSmartObjectCollectionBuilder::GetLoadingMode() const
```

AST · строки 27–27

```
27 Возвращает IterativeCells
```

<a id="sym-745412"></a>

## UWorldPartitionSmartObjectCollectionBuilder::RunInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/WorldPartitionSmartObjectCollectionBuilder.h, строка 28 · prototype

```
UE_API bool UWorldPartitionSmartObjectCollectionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0746.md#sym-745367)

<a id="sym-745413"></a>

## UWorldPartitionSmartObjectCollectionBuilder::PreRun

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/WorldPartitionSmartObjectCollectionBuilder.h, строка 29 · prototype

```
UE_API bool UWorldPartitionSmartObjectCollectionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0746.md#sym-745365)

<a id="sym-745414"></a>

## UWorldPartitionSmartObjectCollectionBuilder::PostRun

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/Public/WorldPartitionSmartObjectCollectionBuilder.h, строка 30 · prototype

```
UE_API bool UWorldPartitionSmartObjectCollectionBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

[Разбор связанной реализации](symbols-0746.md#sym-745368)

<a id="sym-745415"></a>

## FSmartObjectAnnotation_SlotUserCollision::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectAnnotation_SlotUserCollision.cpp, строка 30 · function

```
void FSmartObjectAnnotation_SlotUserCollision::DrawVisualization(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 30–97

```
32 Объявляет — constexpr float DepthBias = 2.0f;
33 Объявляет — constexpr bool ScreenSpace = true;
35 Объявляет — const FTransform SlotTransform = VisContext.Definition.GetSlotWorldTransform(VisContext.SlotIndex, VisContext.OwnerLocalToWorld);
37 Объявляет — const USmartObjectSlotValidationFilter* PreviewValidationFilter = VisContext.PreviewValidationFilterClass.GetDefaultObject();
38 Вызывает check(PreviewValidationFilter)
39 Объявляет — const FSmartObjectSlotValidationParams& ValidationParams = PreviewValidationFilter->GetEntryValidationParams();
41 Объявляет — FSmartObjectUserCapsuleParams CapsuleValue = Capsule;
42 Если (bUseUserCapsuleSize)
44   Если (!ValidationParams.GetPreviewUserCapsule(VisContext.World, CapsuleValue))
46     Завершает вызов без значения
50 Объявляет — FLinearColor Color = UE::SmartObject::Annotations::CapsuleColor;
51 Если (VisContext.bIsAnnotationSelected)
53   Записывает в Color значение VisContext.SelectedColor
56 Объявляет — TArray<FSmartObjectAnnotationCollider> Colliders;
57 Вызывает GetColliders(CapsuleValue, SlotTransform, Colliders)
59 Объявляет — const FSmartObjectTraceParams& OverlapParameters = ValidationParams.GetTransitionTraceParameters();
60 Объявляет — FCollisionQueryParams OverlapQueryParams(SCENE_QUERY_STAT(SmartObjectTrace), OverlapParameters.bTraceComplex);
61 Записывает в OverlapQueryParams.bIgnoreTouches значение true
63 Если (VisContext.PreviewActor)
65   Вызывает OverlapQueryParams.AddIgnoredActor(VisContext.PreviewActor)
68 Если (UE::SmartObject::Annotations::TestCollidersOverlap(VisContext.World, Colliders, OverlapParameters, OverlapQueryParams))
70   Записывает в Color значение UE::SmartObject::Annotations::CapsuleCollisionColor
73 Если (!Colliders.IsEmpty())
75   Перебор — for (const FSmartObjectAnnotationCollider& Collider : Colliders)
77     Если (Collider.CollisionShape.IsCapsule())
79       Вызывает DrawWireCapsule(VisContext.PDI, Collider.Location, Collider.Rotation.GetAxisX(), Collider.Rotation.GetAxisY(), Collider.Rotation.GetAxisZ(), Color, Collider.CollisionShape.GetCapsuleRadius(), Collider.CollisionShape.GetCapsuleHalfHeight(), 12, SDPG_World, 1.0f, DepthBias, ScreenSpace)
82     Иначе
82       Если (Collider.CollisionShape.IsBox())
84         Вызывает DrawOrientedWireBox(VisContext.PDI, Collider.Location, Collider.Rotation.GetAxisX(), Collider.Rotation.GetAxisY(), Collider.Rotation.GetAxisZ(), Collider.CollisionShape.GetExtent(), Color, SDPG_World, 1.0f, DepthBias, ScreenSpace)
88       Иначе
88         Если (Collider.CollisionShape.IsSphere())
90           Вызывает DrawWireSphere(VisContext.PDI, Collider.Location, Color, Collider.CollisionShape.GetSphereRadius(), 12, SDPG_World, 1.0f, DepthBias, ScreenSpace)
96 Вызывает DrawCircle(VisContext.PDI, SlotTransform.GetLocation(), SlotTransform.GetUnitAxis(EAxis::X), SlotTransform.GetUnitAxis(EAxis::Y), UE::SmartObject::Annotations::CapsuleFloorColor, CapsuleValue.Radius, 12, SDPG_World, 1.0f, DepthBias, ScreenSpace)
```

<a id="sym-745416"></a>

## FSmartObjectAnnotation_SlotUserCollision::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectAnnotation_SlotUserCollision.cpp, строка 99 · function

```
void FSmartObjectAnnotation_SlotUserCollision::DrawVisualizationHUD(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-745417"></a>

## FSmartObjectAnnotation_SlotUserCollision::CollectDataForGameplayDebugger

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectAnnotation_SlotUserCollision.cpp, строка 106 · function

```
void FSmartObjectAnnotation_SlotUserCollision::CollectDataForGameplayDebugger(FSmartObjectAnnotationGameplayDebugContext & DebugContext) const
```

AST · строки 106–185

```
108 Объявляет — const UWorld* World = DebugContext.Category.GetWorldFromReplicator();
109 Если (!World)
111   Завершает вызов без значения
114 Объявляет — TSubclassOf<USmartObjectSlotValidationFilter> ValidationFilterClass = nullptr;
115 Если (DebugContext.DebugActor)
118   Если (!ValidationFilterClass.Get())
120     Если (const USmartObjectUserComponent* UserComponent = DebugContext.DebugActor->GetComponentByClass<USmartObjectUserComponent>())
122       Записывает в ValidationFilterClass значение UserComponent->GetValidationFilter()
127 Объявляет — const USmartObjectSlotValidationFilter* ValidationFilter = ValidationFilterClass.Get() ? ValidationFilterClass.GetDefaultObject() : GetDefault<USmartObjectSlotValidationFilter>();
128 Вызывает check(ValidationFilter)
129 Объявляет — const FSmartObjectSlotValidationParams& ValidationParams = ValidationFilter->GetEntryValidationParams();
131 Объявляет — FSmartObjectUserCapsuleParams CapsuleValue = Capsule;
132 Если (bUseUserCapsuleSize)
134   Если (!DebugContext.DebugActor || !ValidationParams.GetUserCapsuleForActor(*DebugContext.DebugActor, CapsuleValue))
137     Завершает вызов без значения
141 Объявляет — FLinearColor Color = UE::SmartObject::Annotations::CapsuleColor;
144 Объявляет — TArray<FSmartObjectAnnotationCollider> Colliders;
145 Вызывает GetColliders(CapsuleValue, DebugContext.SlotTransform, Colliders)
147 Объявляет — const FSmartObjectTraceParams& OverlapParameters = ValidationParams.GetTransitionTraceParameters();
148 Объявляет — FCollisionQueryParams OverlapQueryParams(SCENE_QUERY_STAT(SmartObjectTrace), OverlapParameters.bTraceComplex);
149 Записывает в OverlapQueryParams.bIgnoreTouches значение true
151 Если (DebugContext.SmartObjectOwnerActor)
153   Вызывает OverlapQueryParams.AddIgnoredActor(DebugContext.SmartObjectOwnerActor)
155 Если (DebugContext.DebugActor)
157   Вызывает OverlapQueryParams.AddIgnoredActor(DebugContext.DebugActor)
159 Если (UE::SmartObject::Annotations::TestCollidersOverlap(*World, Colliders, OverlapParameters, OverlapQueryParams))
161   Записывает в Color значение UE::SmartObject::Annotations::CapsuleCollisionColor
164 Если (!Colliders.IsEmpty())
166   Перебор — for (const FSmartObjectAnnotationCollider& Collider : Colliders)
168     Если (Collider.CollisionShape.IsCapsule())
170       Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeCapsule(Collider.Location, Collider.Rotation.Rotator(), Collider.CollisionShape.GetCapsuleRadius(), Collider.CollisionShape.GetCapsuleHalfHeight(), Color.ToFColor(/*bSRGB*/true)))
172     Иначе
172       Если (Collider.CollisionShape.IsBox())
174         Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeBox(Collider.Location, Collider.Rotation.Rotator(), Collider.CollisionShape.GetExtent(), Color.ToFColor(/*bSRGB*/true)))
176       Иначе
176         Если (Collider.CollisionShape.IsSphere())
178           Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakePoint(Collider.Location, Collider.CollisionShape.GetSphereRadius(), Color.ToFColor(/*bSRGB*/true)))
184 Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeCircle(DebugContext.SlotTransform.GetLocation(), DebugContext.SlotTransform.GetUnitAxis(EAxis::X), DebugContext.SlotTransform.GetUnitAxis(EAxis::Y), CapsuleValue.Radius, UE::SmartObject::Annotations::CapsuleFloorColor))
```

<a id="sym-745418"></a>

## FSmartObjectAnnotation_SlotUserCollision::GetColliders

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectAnnotation_SlotUserCollision.cpp, строка 188 · function

```
void FSmartObjectAnnotation_SlotUserCollision::GetColliders(const FSmartObjectUserCapsuleParams & UserCapsule,const FTransform & SlotTransform,TArray<FSmartObjectAnnotationCollider> & OutColliders) const
```

AST · строки 188–192

```
190 Объявляет — const FSmartObjectUserCapsuleParams& CapsuleValue = bUseUserCapsuleSize ? UserCapsule : Capsule;
191 Вызывает OutColliders.Add(CapsuleValue.GetAsCollider(SlotTransform.GetLocation(), SlotTransform.GetRotation()))
```

<a id="sym-745419"></a>

## UE::SmartObject::Annotations::GetDefaultNavData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 23 · function

```
const ANavigationData * UE::SmartObject::Annotations::GetDefaultNavData(const UWorld & World)
```

AST · строки 23–31

```
25 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
26 Если (!NavSys)
28   Возвращает nullptr
30 Возвращает NavSys->GetDefaultNavDataInstance()
```

<a id="sym-745420"></a>

## UE::SmartObject::Annotations::GetNavDataForActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 33 · function

```
const ANavigationData * UE::SmartObject::Annotations::GetNavDataForActor(const UWorld & World,const AActor * UserActor)
```

AST · строки 33–47

```
35 Если (const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World))
37   Объявляет — const INavAgentInterface* NavAgent = Cast<INavAgentInterface>(UserActor);
38   Если (NavAgent)
40     Объявляет — const FNavAgentProperties& NavAgentProps = NavAgent->GetNavAgentPropertiesRef();
41     Возвращает NavSys->GetNavDataForProps(NavAgentProps, NavAgent->GetNavAgentLocation())
43   Возвращает NavSys->GetDefaultNavDataInstance()
46 Возвращает nullptr
```

<a id="sym-745421"></a>

## UE::SmartObject::Annotations::ProjectNavigationLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 49 · function

```
bool UE::SmartObject::Annotations::ProjectNavigationLocation(const ANavigationData & NavData,const FVector Location,const FBox & SearchBounds,const FSharedConstNavQueryFilter & NavigationFilter,const AActor * InstigatorActor,FNavLocation & OutNavLocation)
```

AST · строки 49–54

```
51 Возвращает NavData.ProjectPoint(Location, OutNavLocation, SearchBounds.GetExtent(), NavigationFilter, InstigatorActor) && OutNavLocation.HasNodeRef() && SearchBounds.IsInsideOrOn(OutNavLocation.Location)
```

<a id="sym-745422"></a>

## UE::SmartObject::Annotations::TraceGroundLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 56 · function

```
bool UE::SmartObject::Annotations::TraceGroundLocation(const UWorld & World,const FVector Location,const FBox & SearchBounds,const FSmartObjectTraceParams & TraceParameters,const FCollisionQueryParams & CollisionQueryParams,FVector & OutGroundLocation)
```

AST · строки 56–107

```
58 Объявляет — const FVector TraceStart(Location.X, Location.Y, SearchBounds.Max.Z);
59 Объявляет — const FVector TraceEnd(Location.X, Location.Y, SearchBounds.Min.Z);
61 Объявляет — FHitResult HitResult;
62 Объявляет — bool bHasHit = false;
63 Объявляет — constexpr float SphereRadius = 1.f;
65 Если (TraceParameters.Type == ESmartObjectTraceType::ByChannel)
67   Записывает в bHasHit значение World.SweepSingleByChannel( HitResult, TraceStart, TraceEnd, FQuat::Identity, UEngineTypes::ConvertToCollisionChannel(TraceParameters.TraceChannel), FCollisionShape::MakeSphere(SphereRadius), CollisionQueryParams)
76 Иначе
76   Если (TraceParameters.Type == ESmartObjectTraceType::ByProfile)
78     Записывает в bHasHit значение World.SweepSingleByProfile( HitResult, TraceStart, TraceEnd, FQuat::Identity, TraceParameters.CollisionProfile.Name, FCollisionShape::MakeSphere(SphereRadius), CollisionQueryParams)
87   Иначе
87     Если (TraceParameters.Type == ESmartObjectTraceType::ByObjectTypes)
89       Объявляет — const FCollisionObjectQueryParams ObjectQueryParams(TraceParameters.ObjectTypes);
90       Записывает в bHasHit значение World.SweepSingleByObjectType( HitResult, TraceStart, TraceEnd, FQuat::Identity, ObjectQueryParams, FCollisionShape::MakeSphere(SphereRadius), CollisionQueryParams)
100 Если (bHasHit)
102   Записывает в OutGroundLocation значение HitResult.Location
103   Возвращает true
106 Возвращает false
```

<a id="sym-745423"></a>

## UE::SmartObject::Annotations::TestCollidersOverlap

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 109 · function

```
bool UE::SmartObject::Annotations::TestCollidersOverlap(const UWorld & World,TConstArrayView<FSmartObjectAnnotationCollider> Colliders,const FSmartObjectTraceParams & TraceParameters,const FCollisionQueryParams & CollisionQueryParams)
```

AST · строки 109–140

```
111 Объявляет — bool bHasHit = false;
113 Объявляет — TArray<FOverlapResult> Overlaps;
115 Перебор — for (const FSmartObjectAnnotationCollider& Collider : Colliders)
117   Вызывает Overlaps.Reset()
118   Если (TraceParameters.Type == ESmartObjectTraceType::ByChannel)
120     Записывает в bHasHit значение World.OverlapMultiByChannel(Overlaps, Collider.Location, Collider.Rotation, UEngineTypes::ConvertToCollisionChannel(TraceParameters.TraceChannel), Collider.CollisionShape, CollisionQueryParams)
122   Иначе
122     Если (TraceParameters.Type == ESmartObjectTraceType::ByProfile)
124       Записывает в bHasHit значение World.OverlapMultiByProfile(Overlaps, Collider.Location, Collider.Rotation, TraceParameters.CollisionProfile.Name, Collider.CollisionShape, CollisionQueryParams)
126     Иначе
126       Если (TraceParameters.Type == ESmartObjectTraceType::ByObjectTypes)
129         Объявляет — const FCollisionObjectQueryParams ObjectQueryParams(TraceParameters.ObjectTypes);
130         Записывает в bHasHit значение World.OverlapMultiByObjectType(Overlaps, Collider.Location, Collider.Rotation, ObjectQueryParams, Collider.CollisionShape, CollisionQueryParams)
133   Если (bHasHit)
135     Выходит из ближайшего цикла или switch — break;
139 Возвращает bHasHit
```

<a id="sym-745424"></a>

## UE::SmartObject::Annotations::UpdateVisualizationLogic

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 160 · function

```
void UE::SmartObject::Annotations::UpdateVisualizationLogic(const UWorld & World,const FSmartObjectSlotEntranceAnnotation & Annotation,const FTransform & SlotTransform,const FTransform & AnnotationTransform,const AActor * PreviewSmartObjectActor,const AActor * PreviewUserActor,TSubclassOf<USmartObjectSlotValidationFilter> PreviewValidationFilterClass,FVisualizationData & OutData)
```

AST · строки 160–254

```
163 Объявляет — const USmartObjectSlotValidationFilter* PreviewValidationFilter = PreviewValidationFilterClass.GetDefaultObject();
164 Если (!PreviewValidationFilter)
166   Записывает в PreviewValidationFilter значение GetDefault<USmartObjectSlotValidationFilter>()
169 Объявляет — const ANavigationData* DefaultNavData = GetDefaultNavData(World);
171 Объявляет — const FSmartObjectSlotValidationParams& ValidationParams = PreviewValidationFilter->GetEntryValidationParams();
172 Объявляет — const FSmartObjectTraceParams& GroundTraceParameters = ValidationParams.GetGroundTraceParameters();
173 Объявляет — const FSmartObjectTraceParams& TransitionTraceParameters = ValidationParams.GetTransitionTraceParameters();
175 Объявляет — FCollisionQueryParams GroundTraceQueryParams(SCENE_QUERY_STAT(SmartObjectTrace), GroundTraceParameters.bTraceComplex);
176 Объявляет — FCollisionQueryParams TransitionTraceQueryParams(SCENE_QUERY_STAT(SmartObjectTrace), TransitionTraceParameters.bTraceComplex);
178 Записывает в GroundTraceQueryParams.bIgnoreTouches значение true
179 Записывает в TransitionTraceQueryParams.bIgnoreTouches значение true
181 Если (PreviewSmartObjectActor)
183   Вызывает GroundTraceQueryParams.AddIgnoredActor(PreviewSmartObjectActor)
184   Вызывает TransitionTraceQueryParams.AddIgnoredActor(PreviewSmartObjectActor)
186 Если (PreviewUserActor)
188   Вызывает GroundTraceQueryParams.AddIgnoredActor(PreviewUserActor)
189   Вызывает TransitionTraceQueryParams.AddIgnoredActor(PreviewUserActor)
192 Объявляет — const FVector AnnotationWorldLocation = AnnotationTransform.GetTranslation();
193 Объявляет — const FVector AxisX = AnnotationTransform.GetUnitAxis(EAxis::X);
194 Объявляет — const FVector AxisY = AnnotationTransform.GetUnitAxis(EAxis::Y);
196 Записывает в OutData.SlotLocation значение SlotTransform.GetLocation()
197 Записывает в OutData.MarkerColor значение EntryColor
198 Записывает в OutData.ColliderColor значение CollisionColor
200 Записывает в OutData.MarkerLocation значение AnnotationWorldLocation
201 Записывает в OutData.MarkerAxisX значение AxisX
202 Записывает в OutData.MarkerAxisY значение AxisY
204 Объявляет — const FBox SearchBounds(AnnotationWorldLocation - ValidationParams.GetSearchExtents(), AnnotationWorldLocation + ValidationParams.GetSearchExtents());
206 Записывает в OutData.ValidatedLocation значение AnnotationWorldLocation
210 Если (DefaultNavData)
212   Объявляет — FSharedConstNavQueryFilter NavigationFilter;
213   Если (ValidationParams.GetNavigationFilter())
215     Записывает в NavigationFilter значение UNavigationQueryFilter::GetQueryFilter(*DefaultNavData, nullptr, ValidationParams.GetNavigationFilter())
218   Объявляет — FNavLocation NavLocation;
219   Если (ProjectNavigationLocation(*DefaultNavData, AnnotationWorldLocation, SearchBounds, NavigationFilter, /*RequesterActor*/nullptr, NavLocation))
221     Записывает в OutData.ValidatedLocation значение NavLocation.Location
223   Иначе
225     Записывает в OutData.MarkerColor значение InvalidEntryColor
230 Если (Annotation.bTraceGroundLocation)
232   Объявляет — FVector GroundLocation;
233   Если (TraceGroundLocation(World, OutData.ValidatedLocation, SearchBounds, GroundTraceParameters, GroundTraceQueryParams, GroundLocation))
235     Записывает в OutData.ValidatedLocation значение GroundLocation
237   Иначе
239     Записывает в OutData.MarkerColor значение InvalidEntryColor
243 Если (Annotation.bCheckTransitionTrajectory)
245   Вызывает Annotation.GetTrajectoryColliders(SlotTransform, OutData.Colliders)
246   Если (TestCollidersOverlap(World, OutData.Colliders, TransitionTraceParameters, TransitionTraceQueryParams))
248     Записывает в OutData.ColliderColor значение InvalidEntryColor
252 Записывает в OutData.GroundLocationStart значение FVector(OutData.ValidatedLocation.X, OutData.ValidatedLocation.Y, FMath::Max(OutData.ValidatedLocation.Z, OutData.MarkerLocation.Z))
253 Записывает в OutData.GroundLocationEnd значение FVector(OutData.ValidatedLocation.X, OutData.ValidatedLocation.Y, FMath::Min(OutData.ValidatedLocation.Z, OutData.MarkerLocation.Z))
```

<a id="sym-745425"></a>

## FSmartObjectSlotEntranceAnnotation::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 259 · function

```
void FSmartObjectSlotEntranceAnnotation::DrawVisualization(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 259–342

```
261 Объявляет — constexpr FVector::FReal MarkerRadius = 20.0;
262 Объявляет — constexpr FVector::FReal TickSize = 5.0;
263 Объявляет — constexpr FVector::FReal MinArrowDrawDistance = 20.0;
264 Объявляет — constexpr float DepthBias = 2.0f;
265 Объявляет — constexpr bool ScreenSpace = true;
267 Объявляет — const FTransform SlotTransform = VisContext.Definition.GetSlotWorldTransform(VisContext.SlotIndex, VisContext.OwnerLocalToWorld);
268 Объявляет — const FTransform AnnotationTransform = GetAnnotationWorldTransform(SlotTransform);
270 Объявляет — UE::SmartObject::Annotations::FVisualizationData Data;
271 Вызывает UE::SmartObject::Annotations::UpdateVisualizationLogic(VisContext.World, *this, SlotTransform, AnnotationTransform, VisContext.PreviewActor, nullptr, VisContext.PreviewValidationFilterClass, Data)
275 Если (FVector::Distance(Data.MarkerLocation, Data.ValidatedLocation) > UE_KINDA_SMALL_NUMBER)
277   Вызывает VisContext.PDI->DrawTranslucentLine(Data.GroundLocationStart, Data.GroundLocationEnd, Data.MarkerColor, SDPG_World, 1.0f, DepthBias, ScreenSpace)
278   Вызывает VisContext.PDI->DrawTranslucentLine(Data.ValidatedLocation - Data.MarkerAxisX * TickSize * 0.5, Data.ValidatedLocation + Data.MarkerAxisX * TickSize * 0.5, Data.MarkerColor, SDPG_World, 1.0f, DepthBias, ScreenSpace)
279   Вызывает VisContext.PDI->DrawTranslucentLine(Data.ValidatedLocation - Data.MarkerAxisY * TickSize * 0.5, Data.ValidatedLocation + Data.MarkerAxisY * TickSize * 0.5, Data.MarkerColor, SDPG_World, 1.0f, DepthBias, ScreenSpace)
282 Если (VisContext.bIsAnnotationSelected)
284   Записывает в Data.MarkerColor значение VisContext.SelectedColor
287 Если (bIsEntry)
289   Объявляет — const FVector V0 = Data.MarkerLocation + Data.MarkerAxisX * MarkerRadius;
290   Объявляет — const FVector V1 = Data.MarkerLocation + Data.MarkerAxisX * MarkerRadius * 0.25 + Data.MarkerAxisY * MarkerRadius;
291   Объявляет — const FVector V2 = Data.MarkerLocation + Data.MarkerAxisX * MarkerRadius * 0.25 - Data.MarkerAxisY * MarkerRadius;
292   Объявляет — const FVector V3 = Data.MarkerLocation + Data.MarkerAxisY * MarkerRadius;
293   Объявляет — const FVector V4 = Data.MarkerLocation - Data.MarkerAxisY * MarkerRadius;
294   Вызывает VisContext.PDI->DrawTranslucentLine(V0, V1, Data.MarkerColor, SDPG_World, 4.0f, DepthBias, ScreenSpace)
295   Вызывает VisContext.PDI->DrawTranslucentLine(V0, V2, Data.MarkerColor, SDPG_World, 4.0f, DepthBias, ScreenSpace)
296   Вызывает VisContext.PDI->DrawTranslucentLine(V1, V3, Data.MarkerColor, SDPG_World, 4.0f, DepthBias, ScreenSpace)
297   Вызывает VisContext.PDI->DrawTranslucentLine(V2, V4, Data.MarkerColor, SDPG_World, 4.0f, DepthBias, ScreenSpace)
300 Если (bIsExit)
302   Объявляет — const FVector V1 = Data.MarkerLocation - Data.MarkerAxisX * MarkerRadius * 0.75 + Data.MarkerAxisY * MarkerRadius;
303   Объявляет — const FVector V2 = Data.MarkerLocation - Data.MarkerAxisX * MarkerRadius * 0.75 - Data.MarkerAxisY * MarkerRadius;
304   Объявляет — const FVector V3 = Data.MarkerLocation + Data.MarkerAxisY * MarkerRadius;
305   Объявляет — const FVector V4 = Data.MarkerLocation - Data.MarkerAxisY * MarkerRadius;
306   Вызывает VisContext.PDI->DrawTranslucentLine(V1, V2, Data.MarkerColor, SDPG_World, 4.0f, DepthBias, ScreenSpace)
307   Вызывает VisContext.PDI->DrawTranslucentLine(V1, V3, Data.MarkerColor, SDPG_World, 4.0f, DepthBias, ScreenSpace)
308   Вызывает VisContext.PDI->DrawTranslucentLine(V2, V4, Data.MarkerColor, SDPG_World, 4.0f, DepthBias, ScreenSpace)
311 Если (!Data.Colliders.IsEmpty())
313   Перебор — for (const FSmartObjectAnnotationCollider& Collider : Data.Colliders)
315     Если (Collider.CollisionShape.IsCapsule())
317       Вызывает DrawWireCapsule(VisContext.PDI, Collider.Location, Collider.Rotation.GetAxisX(), Collider.Rotation.GetAxisY(), Collider.Rotation.GetAxisZ(), Data.ColliderColor, Collider.CollisionShape.GetCapsuleRadius(), Collider.CollisionShape.GetCapsuleHalfHeight(), 12, SDPG_World, 1.0f, DepthBias, ScreenSpace)
320     Иначе
320       Если (Collider.CollisionShape.IsBox())
322         Вызывает DrawOrientedWireBox(VisContext.PDI, Collider.Location, Collider.Rotation.GetAxisX(), Collider.Rotation.GetAxisY(), Collider.Rotation.GetAxisZ(), Collider.CollisionShape.GetExtent(), Data.ColliderColor, SDPG_World, 1.0f, DepthBias, ScreenSpace)
326       Иначе
326         Если (Collider.CollisionShape.IsSphere())
328           Вызывает DrawWireSphere(VisContext.PDI, Collider.Location, Data.ColliderColor, Collider.CollisionShape.GetSphereRadius(), 12, SDPG_World, 1.0f, DepthBias, ScreenSpace)
334 Вызывает VisContext.PDI->DrawTranslucentLine(Data.MarkerLocation - Data.MarkerAxisX * TickSize, Data.MarkerLocation + Data.MarkerAxisX * TickSize, Data.MarkerColor, SDPG_World, 1.0f, DepthBias, ScreenSpace)
335 Вызывает VisContext.PDI->DrawTranslucentLine(Data.MarkerLocation - Data.MarkerAxisY * TickSize, Data.MarkerLocation + Data.MarkerAxisY * TickSize, Data.MarkerColor, SDPG_World, 1.0f, DepthBias, ScreenSpace)
338 Если (FVector::DistSquared(Data.MarkerLocation, Data.SlotLocation) > FMath::Square(MinArrowDrawDistance))
340   Вызывает VisContext.DrawArrow(Data.MarkerLocation, Data.SlotLocation, Data.MarkerColor, 5.0f, 5.0f, /*DepthPrioGroup*/0, /*Thickness*/1.0f, DepthBias, ScreenSpace)
```

<a id="sym-745426"></a>

## FSmartObjectSlotEntranceAnnotation::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 344 · function

```
void FSmartObjectSlotEntranceAnnotation::DrawVisualizationHUD(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 344–372

```
347 Объявляет — constexpr FVector::FReal MaxDrawDistance = 1500.0;
348 Объявляет — constexpr FVector::FReal FadeDrawDistance = MaxDrawDistance * 0.75;
350 Объявляет — const FTransform SlotTransform = VisContext.Definition.GetSlotWorldTransform(VisContext.SlotIndex, VisContext.OwnerLocalToWorld);
351 Объявляет — const FTransform AnnotationTransform = GetAnnotationWorldTransform(SlotTransform);
352 Объявляет — const FVector AnnotationWorldLocation = AnnotationTransform.GetTranslation();
354 Объявляет — const FVector::FReal Distance = VisContext.GetDistanceToCamera(AnnotationWorldLocation);
355 Если (Distance < MaxDrawDistance)
357   Объявляет — FString Text = FString::Printf(TEXT("S%d NAV%d \n"), VisContext.SlotIndex, VisContext.AnnotationIndex);
358   Если (SelectionPriority != ESmartObjectEntrancePriority::Normal)
360     Обновляет Text операцией += с UEnum::GetDisplayValueAsText(SelectionPriority).ToString()
362   Если (Tags.IsValid())
364     Обновляет Text операцией += с Tags.ToString()
367   Объявляет — FLinearColor Color = FLinearColor::White;
368   Записывает в Color.A значение static_cast<float>(FMath::Clamp(1.0 - (Distance - FadeDrawDistance) / (MaxDrawDistance - FadeDrawDistance), 0.0, 1.0))
370   Вызывает VisContext.DrawString(AnnotationWorldLocation, *Text, Color)
```

<a id="sym-745427"></a>

## FSmartObjectSlotEntranceAnnotation::AdjustWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 374 · function

```
void FSmartObjectSlotEntranceAnnotation::AdjustWorldTransform(const FTransform & SlotTransform,const FVector & DeltaTranslation,const FRotator & DeltaRotation)
```

AST · строки 374–388

```
376 Если (!DeltaTranslation.IsZero())
378   Объявляет — const FVector LocalTranslation = SlotTransform.InverseTransformVector(DeltaTranslation);
379   Обновляет Offset операцией += с FVector3f(LocalTranslation)
382 Если (!DeltaRotation.IsZero())
384   Объявляет — const FRotator3f LocalRotation = FRotator3f(SlotTransform.InverseTransformRotation(DeltaRotation.Quaternion()).Rotator());
385   Обновляет Rotation операцией += с LocalRotation
386   Вызывает Rotation.Normalize()
```

<a id="sym-745428"></a>

## FSmartObjectSlotEntranceAnnotation::GetTrajectoryColliders

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 392 · function

```
void FSmartObjectSlotEntranceAnnotation::GetTrajectoryColliders(const FTransform & SlotTransform,TArray<FSmartObjectAnnotationCollider> & OutColliders) const
```

AST · строки 392–410

```
394 Объявляет — const FVector SlotWorldLocation = SlotTransform.GetLocation();
395 Объявляет — const FVector AnnotationWorldLocation = SlotTransform.TransformPosition(FVector(Offset));
397 Объявляет — const FVector SegmentStart = AnnotationWorldLocation + FVector(0, 0, TrajectoryStartHeightOffset);
398 Объявляет — const FVector SegmentEnd = SlotWorldLocation + FVector(0, 0, TrajectorySlotHeightOffset);
399 Объявляет — const FVector Center = (SegmentStart + SegmentEnd) * 0.5;
400 Объявляет — const FVector Dir = SegmentEnd - SegmentStart;
402 Объявляет — FVector Up;
403 Объявляет — float Length = 0.0f;
404 Вызывает Dir.ToDirectionAndLength(Up, Length)
406 Объявляет — FSmartObjectAnnotationCollider& Collider = OutColliders.AddDefaulted_GetRef();
407 Записывает в Collider.Location значение Center
408 Записывает в Collider.Rotation значение FQuat::FindBetweenNormals(FVector::UpVector, Up)
409 Записывает в Collider.CollisionShape значение FCollisionShape::MakeCapsule(TransitionCheckRadius, Length * 0.5f + TransitionCheckRadius)
```

<a id="sym-745429"></a>

## FSmartObjectSlotEntranceAnnotation::GetAnnotationWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 412 · function

```
FTransform FSmartObjectSlotEntranceAnnotation::GetAnnotationWorldTransform(const FTransform & SlotTransform) const
```

AST · строки 412–416

```
414 Объявляет — const FTransform LocalTransform = FTransform(FRotator(Rotation), FVector(Offset));
415 Возвращает LocalTransform * SlotTransform
```

<a id="sym-745430"></a>

## FSmartObjectSlotEntranceAnnotation::GetWorldLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 418 · function

```
FVector FSmartObjectSlotEntranceAnnotation::GetWorldLocation(const FTransform & SlotTransform) const
```

AST · строки 418–421

```
420 Возвращает SlotTransform.TransformPosition(FVector(Offset))
```

<a id="sym-745431"></a>

## FSmartObjectSlotEntranceAnnotation::GetWorldRotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 423 · function

```
FRotator FSmartObjectSlotEntranceAnnotation::GetWorldRotation(const FTransform & SlotTransform) const
```

AST · строки 423–426

```
425 Возвращает SlotTransform.TransformRotation(FQuat(Rotation.Quaternion())).Rotator()
```

<a id="sym-745432"></a>

## FSmartObjectSlotEntranceAnnotation::PostSerialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 430 · function

```
void FSmartObjectSlotEntranceAnnotation::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 430–439

```
432 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Tag_DEPRECATED.IsValid())
435 Вызывает Tags.AddTag(Tag_DEPRECATED)
436 Записывает в Tag_DEPRECATED значение FGameplayTag()
438 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-745433"></a>

## FSmartObjectSlotEntranceAnnotation::CollectDataForGameplayDebugger

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotEntranceAnnotation.cpp, строка 443 · function

```
void FSmartObjectSlotEntranceAnnotation::CollectDataForGameplayDebugger(FSmartObjectAnnotationGameplayDebugContext & DebugContext) const
```

AST · строки 443–541

```
445 Объявляет — constexpr FVector::FReal MarkerRadius = 20.0;
446 Объявляет — constexpr FVector::FReal TickSize = 5.0;
447 Объявляет — constexpr FVector::FReal MinArrowDrawDistance = 20.0;
449 Объявляет — const UWorld* World = DebugContext.Category.GetWorldFromReplicator();
450 Если (!World)
452   Завершает вызов без значения
455 Объявляет — const FTransform AnnotationTransform = GetAnnotationWorldTransform(DebugContext.SlotTransform);
457 Объявляет — TSubclassOf<USmartObjectSlotValidationFilter> ValidationFilterClass;
458 Если (DebugContext.DebugActor)
461   Если (!ValidationFilterClass.Get())
463     Если (const USmartObjectUserComponent* UserComponent = DebugContext.DebugActor->GetComponentByClass<USmartObjectUserComponent>())
465       Если (UserComponent->GetValidationFilter().Get())
467         Записывает в ValidationFilterClass значение UserComponent->GetValidationFilter()
473 Объявляет — UE::SmartObject::Annotations::FVisualizationData Data;
474 Вызывает UE::SmartObject::Annotations::UpdateVisualizationLogic(*World, *this, DebugContext.SlotTransform, AnnotationTransform, DebugContext.SmartObjectOwnerActor, DebugContext.DebugActor, ValidationFilterClass, Data)
478 Если (FVector::Distance(Data.MarkerLocation, Data.ValidatedLocation) > UE_KINDA_SMALL_NUMBER)
480   Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeSegmentList( { Data.GroundLocationStart, Data.GroundLocationEnd, Data.ValidatedLocation - Data.MarkerAxisX * TickSize * 0.5, Data.ValidatedLocation + Data.MarkerAxisX * TickSize * 0.5, Data.ValidatedLocation - Data.MarkerAxisY * TickSize * 0.5, Data.ValidatedLocation + Data.MarkerAxisY * TickSize * 0.5 }, 1.0f, Data.MarkerColor.ToFColor(/*bSRGB*/true)))
487 Если (bIsEntry)
489   Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakePolyline({ Data.MarkerLocation + Data.MarkerAxisY * MarkerRadius, Data.MarkerLocation + Data.MarkerAxisX * MarkerRadius * 0.25 + Data.MarkerAxisY * MarkerRadius, Data.MarkerLocation + Data.MarkerAxisX * MarkerRadius, Data.MarkerLocation + Data.MarkerAxisX * MarkerRadius * 0.25 - Data.MarkerAxisY * MarkerRadius, Data.MarkerLocation - Data.MarkerAxisY * MarkerRadius }, 4.0f, Data.MarkerColor.ToFColor(/*bSRGB*/true)))
498 Если (bIsExit)
500   Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakePolyline({ Data.MarkerLocation + Data.MarkerAxisY * MarkerRadius, Data.MarkerLocation - Data.MarkerAxisX * MarkerRadius * 0.5 + Data.MarkerAxisY * MarkerRadius, Data.MarkerLocation - Data.MarkerAxisX * MarkerRadius * 0.5 - Data.MarkerAxisY * MarkerRadius, Data.MarkerLocation - Data.MarkerAxisY * MarkerRadius }, 4.0f, Data.MarkerColor.ToFColor(/*bSRGB*/true)))
508 Если (!Data.Colliders.IsEmpty())
510   Перебор — for (const FSmartObjectAnnotationCollider& Collider : Data.Colliders)
512     Если (Collider.CollisionShape.IsCapsule())
514       Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeCapsule(Collider.Location, Collider.Rotation.Rotator(), Collider.CollisionShape.GetCapsuleRadius(), Collider.CollisionShape.GetCapsuleHalfHeight(), Data.ColliderColor.ToFColor(/*bSRGB*/true)))
516     Иначе
516       Если (Collider.CollisionShape.IsBox())
518         Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeBox(Collider.Location, Collider.Rotation.Rotator(), Collider.CollisionShape.GetExtent(), Data.ColliderColor.ToFColor(/*bSRGB*/true)))
520       Иначе
520         Если (Collider.CollisionShape.IsSphere())
522           Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakePoint(Collider.Location, Collider.CollisionShape.GetSphereRadius(), Data.ColliderColor.ToFColor(/*bSRGB*/true)))
528 Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeSegmentList( { Data.MarkerLocation - Data.MarkerAxisX * TickSize, Data.MarkerLocation + Data.MarkerAxisX * TickSize, Data.MarkerLocation - Data.MarkerAxisY * TickSize, Data.MarkerLocation + Data.MarkerAxisY * TickSize }, 1.0f, Data.MarkerColor.ToFColor(/*bSRGB*/true)))
536 Если (FVector::DistSquared(Data.MarkerLocation, Data.SlotLocation) > FMath::Square(MinArrowDrawDistance))
538   Вызывает DebugContext.Category.AddShape(FGameplayDebuggerShape::MakeSegment(Data.MarkerLocation, Data.SlotLocation, 1.0f, Data.MarkerColor.ToFColor(/*bSRGB*/true)))
```

<a id="sym-745434"></a>

## FSmartObjectSlotLinkAnnotation::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotLinkAnnotation.cpp, строка 11 · function

```
void FSmartObjectSlotLinkAnnotation::DrawVisualization(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 11–30

```
13 Объявляет — constexpr float DepthBias = 2.0f;
14 Объявляет — constexpr bool Screenspace = true;
16 Если (!LinkedSlot.IsValid() || !VisContext.Definition.IsValidSlotIndex(LinkedSlot.GetIndex()))
18   Завершает вызов без значения
21 Объявляет — const FTransform Transform = VisContext.Definition.GetSlotWorldTransform(VisContext.SlotIndex, VisContext.OwnerLocalToWorld);
22 Объявляет — const FTransform TargetTransform = VisContext.Definition.GetSlotWorldTransform(LinkedSlot.GetIndex(), VisContext.OwnerLocalToWorld);
24 Объявляет — FLinearColor Color = FLinearColor::White;
25 Если (VisContext.bIsSlotSelected)
27   Записывает в Color значение VisContext.SelectedColor
29 Вызывает VisContext.DrawArrow(Transform.GetLocation(), TargetTransform.GetLocation(), Color, 5.0f, 5.0f, /*DepthPrioGroup*/0, /*Thickness*/1.0f, DepthBias, Screenspace)
```

<a id="sym-745435"></a>

## FSmartObjectSlotLinkAnnotation::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/Annotations/SmartObjectSlotLinkAnnotation.cpp, строка 32 · function

```
void FSmartObjectSlotLinkAnnotation::DrawVisualizationHUD(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 32–46

```
34 Если (!LinkedSlot.IsValid() || !VisContext.Definition.IsValidSlotIndex(LinkedSlot.GetIndex()))
36   Завершает вызов без значения
38 Объявляет — const FTransform Transform = VisContext.Definition.GetSlotWorldTransform(VisContext.SlotIndex, VisContext.OwnerLocalToWorld);
39 Объявляет — const FTransform TargetTransform = VisContext.Definition.GetSlotWorldTransform(LinkedSlot.GetIndex(), VisContext.OwnerLocalToWorld);
41 Если (VisContext.bIsSlotSelected)
43   Объявляет — const FVector LabelPos = FMath::Lerp(Transform.GetLocation(), TargetTransform.GetLocation(), 0.3);
44   Вызывает VisContext.DrawString(LabelPos, *Tag.ToString(), FLinearColor::White)
```

<a id="sym-745436"></a>

## UBlackboardKeyType_SOClaimHandle::UBlackboardKeyType_SOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 10 · function

```
UBlackboardKeyType_SOClaimHandle::UBlackboardKeyType_SOClaimHandle(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ValueSize значение sizeof(FSmartObjectClaimHandle)
13 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
```

<a id="sym-745437"></a>

## UBlackboardKeyType_SOClaimHandle::GetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 16 · function

```
FSmartObjectClaimHandle UBlackboardKeyType_SOClaimHandle::GetValue(const UBlackboardKeyType_SOClaimHandle * KeyOb,const uint8 * MemoryBlock)
```

AST · строки 16–19

```
18 Возвращает GetValueFromMemory<FSmartObjectClaimHandle>(MemoryBlock)
```

<a id="sym-745438"></a>

## UBlackboardKeyType_SOClaimHandle::SetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 21 · function

```
bool UBlackboardKeyType_SOClaimHandle::SetValue(UBlackboardKeyType_SOClaimHandle * KeyOb,uint8 * MemoryBlock,const FSmartObjectClaimHandle & Value)
```

AST · строки 21–24

```
23 Возвращает SetValueInMemory<FSmartObjectClaimHandle>(MemoryBlock, Value)
```

<a id="sym-745439"></a>

## UBlackboardKeyType_SOClaimHandle::CompareValues

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 26 · function

```
EBlackboardCompare::Type UBlackboardKeyType_SOClaimHandle::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 26–33

```
29 Объявляет — const FSmartObjectClaimHandle MyValue = GetValue(this, MemoryBlock);
30 Объявляет — const FSmartObjectClaimHandle OtherValue = GetValue((UBlackboardKeyType_SOClaimHandle*)OtherKeyOb, OtherMemoryBlock);
32 Возвращает (MyValue == OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-745440"></a>

## UBlackboardKeyType_SOClaimHandle::InitializeMemory

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 35 · function

```
void UBlackboardKeyType_SOClaimHandle::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

AST · строки 35–38

```
37 Вызывает SetValueInMemory<FSmartObjectClaimHandle>(MemoryBlock, FSmartObjectClaimHandle::InvalidHandle)
```

<a id="sym-745441"></a>

## UBlackboardKeyType_SOClaimHandle::Clear

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 40 · function

```
void UBlackboardKeyType_SOClaimHandle::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

AST · строки 40–43

```
42 Вызывает SetValueInMemory<FSmartObjectClaimHandle>(MemoryBlock, FSmartObjectClaimHandle::InvalidHandle)
```

<a id="sym-745442"></a>

## UBlackboardKeyType_SOClaimHandle::DescribeValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 45 · function

```
FString UBlackboardKeyType_SOClaimHandle::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

AST · строки 45–48

```
47 Возвращает LexToString(GetValue(this, MemoryBlock))
```

<a id="sym-745443"></a>

## UBlackboardKeyType_SOClaimHandle::TestBasicOperation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/BlackboardKeyType_SOClaimHandle.cpp, строка 50 · function

```
bool UBlackboardKeyType_SOClaimHandle::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const EBasicKeyOperation::Type Op) const
```

AST · строки 50–54

```
52 Объявляет — const FSmartObjectClaimHandle ClaimHandle = GetValue(this, MemoryBlock);
53 Возвращает (Op == EBasicKeyOperation::Set) ? ClaimHandle.IsValid() : !ClaimHandle.IsValid()
```

<a id="sym-745444"></a>

## UEnvQueryGenerator_SmartObjects::UEnvQueryGenerator_SmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryGenerator_SmartObjects.cpp, строка 16 · function

```
UEnvQueryGenerator_SmartObjects::UEnvQueryGenerator_SmartObjects()
```

AST · строки 16–22

```
18 Записывает в ItemType значение UEnvQueryItemType_SmartObject::StaticClass()
20 Вызывает QueryBoxExtent.Set(2000,2000, 500)
21 Записывает в QueryOriginContext значение UEnvQueryContext_Querier::StaticClass()
```

<a id="sym-745445"></a>

## UEnvQueryGenerator_SmartObjects::GenerateItems

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryGenerator_SmartObjects.cpp, строка 24 · function

```
void UEnvQueryGenerator_SmartObjects::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 24–85

```
26 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
27 Если (QueryOwner == nullptr)
29   Завершает вызов без значения
32 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(QueryOwner, EGetWorldErrorMode::LogAndReturnNull);
33 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = UWorld::GetSubsystem<USmartObjectSubsystem>(World);
35 Если (SmartObjectSubsystem == nullptr)
37   Завершает вызов без значения
40 Объявляет — TArray<FSmartObjectRequestResult> FoundSlots;
41 Объявляет — TArray<FVector> OriginLocations;
42 Вызывает QueryInstance.PrepareContext(QueryOriginContext, OriginLocations)
43 Объявляет — int32 NumberOfSuccessfulQueries = 0;
45 Перебор — for (const FVector& Origin : OriginLocations)
47   Объявляет — FBox QueryBox(Origin - QueryBoxExtent, Origin + QueryBoxExtent);
48   Объявляет — FSmartObjectRequest Request(QueryBox, SmartObjectRequestFilter);
52   Обновляет NumberOfSuccessfulQueries операцией += с SmartObjectSubsystem->FindSmartObjects(Request, FoundSlots, Cast<AActor>(QueryOwner)) ? 1 : 0
55 Если (NumberOfSuccessfulQueries > 1)
57   Вызывает FoundSlots.Sort([](const FSmartObjectRequestResult& A, const FSmartObjectRequestResult& B) { return A.SlotHandle < B.SlotHandle; })
63 Объявляет — TArray<FSmartObjectSlotEQSItem> AllResults;
64 Вызывает AllResults.Reserve(FoundSlots.Num())
66 Объявляет — FSmartObjectSlotHandle PreviousSlotHandle;
68 Перебор — for (const FSmartObjectRequestResult& SlotResult : FoundSlots)
70   Если (NumberOfSuccessfulQueries > 1 && SlotResult.SlotHandle == PreviousSlotHandle)
73     Переходит к следующей итерации — continue;
75   Записывает в PreviousSlotHandle значение SlotResult.SlotHandle
77   Если (bOnlyClaimable == false || SmartObjectSubsystem->CanBeClaimed(SlotResult.SlotHandle))
79     Объявляет — const FTransform& SlotTransform = SmartObjectSubsystem->GetSlotTransformChecked(SlotResult.SlotHandle);
80     Вызывает AllResults.Emplace(SlotTransform.GetLocation(), SlotResult.SmartObjectHandle, SlotResult.SlotHandle)
84 Вызывает QueryInstance.AddItemData<UEnvQueryItemType_SmartObject>(AllResults)
```

<a id="sym-745446"></a>

## UEnvQueryGenerator_SmartObjects::GenerateItems::__anond99624000102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryGenerator_SmartObjects.cpp, строка 58 · function

```
UEnvQueryGenerator_SmartObjects::GenerateItems::__anond99624000102(const FSmartObjectRequestResult& A, const FSmartObjectRequestResult& B)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Возвращает A.SlotHandle < B.SlotHandle
```

<a id="sym-745447"></a>

## UEnvQueryGenerator_SmartObjects::GetDescriptionTitle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryGenerator_SmartObjects.cpp, строка 87 · function

```
FText UEnvQueryGenerator_SmartObjects::GetDescriptionTitle() const
```

AST · строки 87–92

```
89 Объявляет — FFormatNamedArguments Args;
90 Вызывает Args.Add(TEXT("DescribeContext"), UEnvQueryTypes::DescribeContext(QueryOriginContext))
91 Возвращает FText::Format(LOCTEXT("DescriptionGenerateSmartObjects", "Smart Object slots around {DescribeContext}"), Args)
```

<a id="sym-745448"></a>

## UEnvQueryGenerator_SmartObjects::GetDescriptionDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryGenerator_SmartObjects.cpp, строка 94 · function

```
FText UEnvQueryGenerator_SmartObjects::GetDescriptionDetails() const
```

AST · строки 94–148

```
96 Объявляет — FFormatNamedArguments Args;
98 Объявляет — FTextBuilder DescBuilder;
100 Если (!SmartObjectRequestFilter.UserTags.IsEmpty() || !SmartObjectRequestFilter.ActivityRequirements.IsEmpty() || !SmartObjectRequestFilter.BehaviorDefinitionClasses.IsEmpty() || SmartObjectRequestFilter.Predicate)
105   Вызывает DescBuilder.AppendLine(LOCTEXT("SmartObjectFilterHeader", "Smart Object Filter:"))
106   Если (!SmartObjectRequestFilter.UserTags.IsEmpty())
108     Вызывает DescBuilder.AppendLineFormat(LOCTEXT("SmartObjectFilterUserTags", "\tUser Tags: {0}"), FText::FromString(SmartObjectRequestFilter.UserTags.ToString()))
111   Если (!SmartObjectRequestFilter.ActivityRequirements.IsEmpty())
113     Вызывает DescBuilder.AppendLineFormat(LOCTEXT("SmartObjectFilterActivityRequirements", "\tActivity Requirements: {0}") , FText::FromString(SmartObjectRequestFilter.ActivityRequirements.GetDescription()))
117   Если (!SmartObjectRequestFilter.BehaviorDefinitionClasses.IsEmpty())
119     Если (SmartObjectRequestFilter.BehaviorDefinitionClasses.Num() == 1)
121       Вызывает DescBuilder.AppendLineFormat(LOCTEXT("SmartObjectFilterBehaviorDefinitionClass", "\tBehavior Definition Class: {0}") , FText::FromString(GetNameSafe(SmartObjectRequestFilter.BehaviorDefinitionClasses[0])))
124     Иначе
126       Вызывает DescBuilder.AppendLine(LOCTEXT("SmartObjectFilterBehaviorDefinitionClassed", "\tBehavior Definition Classes:"))
127       Цикл — for (int i = 0; i < SmartObjectRequestFilter.BehaviorDefinitionClasses.Num(); ++i)
129         Объявляет — const TSubclassOf<USmartObjectBehaviorDefinition>& BehaviorClass = SmartObjectRequestFilter.BehaviorDefinitionClasses[i];
130         Вызывает DescBuilder.AppendLineFormat(LOCTEXT("SmartObjectFilterBehaviorDefinitionClassesElement", "\t\t[{0}]: {1}") , i, FText::FromString(GetNameSafe(BehaviorClass)))
136   Если (SmartObjectRequestFilter.Predicate)
138     Вызывает DescBuilder.AppendLine(LOCTEXT("SmartObjectFilterPredicate", "\tWith Predicate function"))
142 Вызывает Args.Add(TEXT("QUERYEXTENT"), FText::FromString(FString::Printf(TEXT("[%.1f, %.1f, %.1f]"), float(QueryBoxExtent.X), float(QueryBoxExtent.Y), float(QueryBoxExtent.Z))))
143 Вызывает Args.Add(TEXT("CLAIMABLE"), FText::FromString(bOnlyClaimable ? TEXT("Claimable") : TEXT("All")))
145 Вызывает DescBuilder.AppendLineFormat(LOCTEXT("SmartObjectGeneratorParamsDescription", "Query Extent: {QUERYEXTENT}\nSlots: {CLAIMABLE}"), Args)
147 Возвращает DescBuilder.ToText()
```

<a id="sym-745449"></a>

## UEnvQueryItemType_SmartObject::UEnvQueryItemType_SmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryItemType_SmartObject.cpp, строка 8 · function

```
UEnvQueryItemType_SmartObject::UEnvQueryItemType_SmartObject()
```

AST · строки 8–11

```
10 Записывает в ValueSize значение sizeof(FSmartObjectSlotEQSItem)
```

<a id="sym-745450"></a>

## UEnvQueryItemType_SmartObject::GetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryItemType_SmartObject.cpp, строка 13 · function

```
const FSmartObjectSlotEQSItem & UEnvQueryItemType_SmartObject::GetValue(const uint8 * RawData)
```

Границы Ctags · строки 13–16

```
15 Возвращает GetValueFromMemory<FSmartObjectSlotEQSItem>(RawData)
```

<a id="sym-745451"></a>

## UEnvQueryItemType_SmartObject::SetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryItemType_SmartObject.cpp, строка 18 · function

```
void UEnvQueryItemType_SmartObject::SetValue(uint8 * RawData,const FSmartObjectSlotEQSItem & Value)
```

AST · строки 18–21

```
20 Возвращает SetValueInMemory<FSmartObjectSlotEQSItem>(RawData, Value)
```

<a id="sym-745452"></a>

## UEnvQueryItemType_SmartObject::GetItemLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/EnvQueryItemType_SmartObject.cpp, строка 23 · function

```
FVector UEnvQueryItemType_SmartObject::GetItemLocation(const uint8 * RawData) const
```

AST · строки 23–26

```
25 Возвращает UEnvQueryItemType_SmartObject::GetValue(RawData).Location
```

<a id="sym-745453"></a>

## FGameplayDebuggerCategory_SmartObject::FGameplayDebuggerCategory_SmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 12 · function

```
FGameplayDebuggerCategory_SmartObject::FGameplayDebuggerCategory_SmartObject()
```

AST · строки 12–26

```
14 Вызывает SetDataPackReplication<FReplicationData>(&DataPack, EGameplayDebuggerDataPack::Persistent)
16 Записывает в bShowOnlyWithDebugActor значение false
18 Объявляет — const FGameplayDebuggerInputHandlerConfig InstanceTagsKeyConfig(TEXT("ToggleInstanceTags"), EKeys::Add.GetFName(), FGameplayDebuggerInputModifier::Shift);
19 Вызывает BindKeyPress(InstanceTagsKeyConfig, this, &FGameplayDebuggerCategory_SmartObject::ToggleInstanceTags, EGameplayDebuggerInputMode::Replicated)
21 Объявляет — const FGameplayDebuggerInputHandlerConfig SlotDetailsKeyConfig(TEXT("ToggleSlotDetails"), EKeys::Multiply.GetFName(), FGameplayDebuggerInputModifier::Shift);
22 Вызывает BindKeyPress(SlotDetailsKeyConfig, this, &FGameplayDebuggerCategory_SmartObject::ToggleSlotDetails, EGameplayDebuggerInputMode::Replicated)
24 Объявляет — const FGameplayDebuggerInputHandlerConfig AnnotationsKeyConfig(TEXT("ToggleAnnotations"), EKeys::Subtract.GetFName(), FGameplayDebuggerInputModifier::Shift);
25 Вызывает BindKeyPress(AnnotationsKeyConfig, this, &FGameplayDebuggerCategory_SmartObject::ToggleAnnotations, EGameplayDebuggerInputMode::Replicated)
```

<a id="sym-745454"></a>

## FGameplayDebuggerCategory_SmartObject::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 28 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_SmartObject::MakeInstance()
```

AST · строки 28–31

```
30 Возвращает MakeShareable(new FGameplayDebuggerCategory_SmartObject())
```

<a id="sym-745455"></a>

## FGameplayDebuggerCategory_SmartObject::ToggleInstanceTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 33 · function

```
void FGameplayDebuggerCategory_SmartObject::ToggleInstanceTags()
```

AST · строки 33–37

```
35 Обновляет DataPack.bDisplayInstanceTags операцией ^= с true
36 Вызывает MarkRenderStateDirty()
```

<a id="sym-745456"></a>

## FGameplayDebuggerCategory_SmartObject::ToggleSlotDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 39 · function

```
void FGameplayDebuggerCategory_SmartObject::ToggleSlotDetails()
```

AST · строки 39–49

```
41 Обновляет DataPack.bDisplaySlotDetails операцией ^= с true
42 Если (!DataPack.bDisplaySlotDetails)
45   Записывает в DataPack.bDisplayAnnotations значение false
48 Вызывает MarkRenderStateDirty()
```

<a id="sym-745457"></a>

## FGameplayDebuggerCategory_SmartObject::ToggleAnnotations

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 51 · function

```
void FGameplayDebuggerCategory_SmartObject::ToggleAnnotations()
```

AST · строки 51–61

```
53 Обновляет DataPack.bDisplayAnnotations операцией ^= с true
54 Если (DataPack.bDisplayAnnotations)
57   Записывает в DataPack.bDisplaySlotDetails значение true
60 Вызывает MarkRenderStateDirty()
```

<a id="sym-745458"></a>

## FGameplayDebuggerCategory_SmartObject::CollectData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 63 · function

```
void FGameplayDebuggerCategory_SmartObject::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST с фрагментами · строки 63–260

```
65 Объявляет — UWorld* World = GetDataWorld(OwnerPC, DebugActor);
66 Вызывает check(World)
68 Объявляет — USmartObjectSubsystem* Subsystem = World->GetSubsystem<USmartObjectSubsystem>();
69 Если (Subsystem == nullptr)
71   Вызывает AddTextLine(FString::Printf(TEXT("{Red}SmartObjectSubsystem instance is missing")))
72   Завершает вызов без значения
75 Объявляет — FVector ViewLocation = FVector::ZeroVector;
76 Объявляет — FVector ViewDirection = FVector::ForwardVector;
77 Объявляет — bool bApplyCulling = GetViewPoint(OwnerPC, ViewLocation, ViewDirection);
79 Объявляет — FColor DebugColor = FColor::Yellow;
80 Объявляет — const FColor FreeColor = FColorList::LimeGreen;
81 Объявляет — const FColor ClaimedColor = FColorList::Gold;
82 Объявляет — const FColor OccupiedColor = FColorList::Red;
83 Объявляет — const FColor SlotDisabledColor = FColorList::LightGrey;
84 Объявляет — const FColor ObjectDisabledColor = FColorList::Black;
86 Объявляет — uint32 NumActiveObjects = 0;
87 Объявляет — const TMap<FSmartObjectHandle, FSmartObjectRuntime>& RuntimeSmartObjects = Subsystem->DebugGetRuntimeObjects();
88 Вызывает ensureAlways(IsInGameThread() || IsInParallelGameThread())
89 Перебор — for (auto& RuntimeSmartObjectEntry : RuntimeSmartObjects)
91   Объявляет — const FSmartObjectRuntime& SmartObjectRuntime = RuntimeSmartObjectEntry.Value;
92   Обновляет NumActiveObjects операцией += с SmartObjectRuntime.IsEnabled() ? 1 : 0
95   Если (DataPack.bDisplayInstanceTags || !DataPack.bDisplaySlotDetails)
97     Объявляет — FVector Location = SmartObjectRuntime.GetTransform().GetLocation();
98     Если (!bApplyCulling || IsLocationInViewCone(ViewLocation, ViewDirection, Location))
100       Если (!DataPack.bDisplaySlotDetails)
102         Вызывает AddShape(FGameplayDebuggerShape::MakeBox(Location, FVector(50), /*Thickness*/3, DebugColor #if !UE_ENABLE_DEBUG_DRAWING // Add some text when debug drawing is not defined since this is the only that can be rendered , TEXT("SO") #endif // UE_ENABLE_DEBUG_DRAWING ))
110       Если (DataPack.bDisplayInstanceTags)
112         Объявляет — FString TagsAsString = SmartObjectRuntime.GetTags().ToStringSimple();
113         Если (!TagsAsString.IsEmpty())
116           Вызывает AddShape(FGameplayDebuggerShape::MakePoint(Location, /*Radius*/ 1.0f, FColorList::White, TagsAsString))
123   Если (!DataPack.bDisplaySlotDetails)
125     Переходит к следующей итерации — continue;
128   Перебор — for (TConstEnumerateRef<FSmartObjectRuntimeSlot> RuntimeSlot : EnumerateRange(SmartObjectRuntime.GetSlots()))
130     Объявляет — const FTransform SlotTransform = RuntimeSlot->GetSlotWorldTransform(SmartObjectRuntime.GetTransform());
132     Если (bApplyCulling && !IsLocationInViewCone(ViewLocation, ViewDirection, SlotTransform.GetLocation()))
134       Переходит к следующей итерации — continue;
137     Объявляет — constexpr float DebugArrowThickness = 2.f;
138     Объявляет — constexpr float DebugCircleRadius = 40.f;
139     Объявляет — constexpr float DebugArrowHeadSize = 10.f;
140     Объявляет — float SlotSize = DebugCircleRadius;
141     Объявляет — ESmartObjectSlotShape SlotShape = ESmartObjectSlotShape::Circle;
143     Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = SmartObjectRuntime.GetDefinition().GetSlot(RuntimeSlot.GetIndex());
145     Ветка препроцессора — #if WITH_EDITORONLY_DATA
146       Записывает в DebugColor значение SlotDefinition.DEBUG_DrawColor
147       Записывает в SlotShape значение SlotDefinition.DEBUG_DrawShape
148       Записывает в SlotSize значение SlotDefinition.DEBUG_DrawSize
150     Объявляет — const FVector Pos = SlotTransform.GetLocation() + FVector(0.0f, 0.0f, 2.0f);
151     Объявляет — const FVector Dir = SlotTransform.GetRotation().GetForwardVector();
153     Объявляет — FColor StateColor = FColor::Silver;
154     Если (!RuntimeSlot->IsEnabled())
156       Если (SmartObjectRuntime.IsEnabled())
159         Записывает в StateColor значение SlotDisabledColor
161       Иначе
164         Записывает в StateColor значение ObjectDisabledColor
167         Объявляет — FString DisableFlagsAsString(SmartObjectRuntime.DebugGetDisableFlagsString());
168         Вызывает AddShape(FGameplayDebuggerShape::MakePoint(Pos, /*Radius*/ 1.0f, FColorList::White, DisableFlagsAsString))
171     Иначе
173       Выбор ветви — switch (RuntimeSlot->GetState())
175         Ветка ESmartObjectSlotState::Free
176           Записывает в StateColor значение FreeColor
177           Выходит из ближайшего цикла или switch — break;
178         Ветка ESmartObjectSlotState::Claimed
179           Записывает в StateColor значение ClaimedColor
180           Выходит из ближайшего цикла или switch — break;
181         Ветка ESmartObjectSlotState::Occupied
182           Записывает в StateColor значение OccupiedColor
183           Выходит из ближайшего цикла или switch — break;
184         Ветка default
185           Вызывает ensureMsgf(false, TEXT("Unsupported value: %s"), *UEnum::GetValueAsString(RuntimeSlot->GetState()))
189     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
190       Объявляет — const FVector AxisX = SlotTransform.GetUnitAxis(EAxis::X);
191       Объявляет — const FVector AxisY = SlotTransform.GetUnitAxis(EAxis::Y);
192       Если (SlotShape == ESmartObjectSlotShape::Circle)
194         Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(Pos, AxisX, AxisY, SlotSize, DebugColor))
195         Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(Pos, AxisX, AxisY, 0.75f * SlotSize, /* Thickness */5.f, StateColor))
197       Иначе
197         Если (SlotShape == ESmartObjectSlotShape::Rectangle)
199           Вызывает AddShape(FGameplayDebuggerShape::MakeRectangle(Pos, AxisX, AxisY, SlotSize * 2.0f, SlotSize * 2.0f, DebugColor))
200           Вызывает AddShape(FGameplayDebuggerShape::MakeRectangle(Pos, AxisX, AxisY, .75f * SlotSize * 2.0f, .75f * SlotSize * 2.0f, /* Thickness */5.f, StateColor))
203       Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(Pos, Pos + Dir * 2.0f * SlotSize, DebugArrowHeadSize, DebugArrowThickness, DebugColor))
204       Ветка препроцессора — #else
206         Вызывает AddShape(FGameplayDebuggerShape::MakePoint(Pos, /*Radius*/ 1.0f, FColorList::White, TEXT("Slot")))
209     Если (DataPack.bDisplayInstanceTags)
211       Объявляет — FString TagsAsString = RuntimeSlot->GetTags().ToStringSimple();
212       Если (!TagsAsString.IsEmpty())
215         Вызывает AddShape(FGameplayDebuggerShape::MakePoint(Pos, /*Radius*/ 1.0f, FColorList::White, TagsAsString))
220     Если (DataPack.bDisplayAnnotations)
222       Объявляет — FSmartObjectAnnotationGameplayDebugContext DebugContext(*this, SmartObjectRuntime.GetDefinition());
223       Записывает в DebugContext.SmartObjectOwnerActor значение SmartObjectRuntime.GetOwnerActor()
224       Записывает в DebugContext.DebugActor значение DebugActor
225       Записывает в DebugContext.SlotTransform значение SlotTransform
226       Записывает в DebugContext.ViewLocation значение ViewLocation
227       Записывает в DebugContext.ViewDirection значение ViewDirection
229       Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
231         Если (const FSmartObjectSlotAnnotation* Annotation = DataProxy.Data.GetPtr<FSmartObjectSlotAnnotation>())
233           Вызывает Annotation->CollectDataForGameplayDebugger(DebugContext)
239     Если (const FSmartObjectActorUserData* ActorUser = RuntimeSlot->GetUserData().GetPtr<const FSmartObjectActorUserData>())
241       Если (const AActor* Actor = ActorUser->UserActor.Get())
243         Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(Pos, Actor->GetActorLocation(), DebugArrowThickness, DebugColor, GetNameSafe(Actor)))
249 Объявляет — const uint32 NumRuntimeObjects = Subsystem->DebugGetNumRuntimeObjects();
250 Объявляет — const uint32 NumRegisteredComponents = Subsystem->DebugGetNumRegisteredComponents();
251 Объявляет — const uint32 NumCollectionEntries = Subsystem->GetSmartObjectContainer().GetEntries().Num();
253 Вызывает AddTextLine(FString::Printf(TEXT( "{White}Collection entries = {Green}%d\n" "{White}Runtime objects (Active / Inactive) = {Green}%s {White}/ {Grey}%s\n" "{White}Registered components = {Green}%s"), NumCollectionEntries, *LexToString(NumActiveObjects), *LexToString(NumRuntimeObjects-NumActiveObjects), *LexToString(NumRegisteredComponents)))
```

<a id="sym-745459"></a>

## FGameplayDebuggerCategory_SmartObject::DrawData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 262 · function

```
void FGameplayDebuggerCategory_SmartObject::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 262–282

```
264 Вызывает FGameplayDebuggerCategory::DrawData(OwnerPC, CanvasContext)
266 Вызывает CanvasContext.Printf(TEXT("Display:\n" "{white}[{yellow}%s{white}]:{%s}Instance Tags\n" "{white}[{yellow}%s{white}]:{%s}Slots Details\n" "{white}[{yellow}%s{white}]:{%s}Annotations\n"), *GetInputHandlerDescription(0), DataPack.bDisplayInstanceTags ? *FGameplayDebuggerCanvasStrings::ColorNameEnabled : *FGameplayDebuggerCanvasStrings::ColorNameDisabled, *GetInputHandlerDescription(1), DataPack.bDisplaySlotDetails ? *FGameplayDebuggerCanvasStrings::ColorNameEnabled : *FGameplayDebuggerCanvasStrings::ColorNameDisabled, *GetInputHandlerDescription(2), DataPack.bDisplayAnnotations ? *FGameplayDebuggerCanvasStrings::ColorNameEnabled : *FGameplayDebuggerCanvasStrings::ColorNameDisabled)
```

<a id="sym-745460"></a>

## FGameplayDebuggerCategory_SmartObject::FReplicationData::Serialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GameplayDebuggerCategory_SmartObject.cpp, строка 284 · function

```
void FGameplayDebuggerCategory_SmartObject::FReplicationData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 284–289

```
286 Операция — Ar << bDisplayAnnotations
287 Операция — Ar << bDisplayInstanceTags
288 Операция — Ar << bDisplaySlotDetails
```

<a id="sym-745461"></a>

## AGenericSmartObject::AGenericSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GenericSmartObject.cpp, строка 17 · function

```
AGenericSmartObject::AGenericSmartObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–67

```
18 Инициализирует — : Super(ObjectInitializer)
20 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
21 Записывает в RootComponent значение SceneComponent
22 Записывает в RootComponent->Mobility значение EComponentMobility::Static
24 Записывает в SOComponent значение CreateDefaultSubobject<USmartObjectComponent>(TEXT("SmartObjectComp"))
25 Вызывает SOComponent->SetupAttachment(RootComponent)
27 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Объявляет — UBillboardComponent* SpriteComponent = CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"));
29   Записывает в RenderingComponent значение CreateEditorOnlyDefaultSubobject<USmartObjectRenderingComponent>(TEXT("RenderComp"))
31   Если (!IsRunningCommandlet())
34     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> NoteTextureObject; FName NotesID; FText GenericSOName; FConstructorStatics() : NoteTextureObject(TEXT("/SmartObjects/S_SmartObject")) , NotesID(TEXT("SmartObject")) , GenericSOName(NSLOCTEXT("SpriteCategory", "GenericSO", "GenericSO")) { } }
46     Объявляет — static FConstructorStatics ConstructorStatics;
47     Если (SpriteComponent)
49       Записывает в SpriteComponent->Sprite значение ConstructorStatics.NoteTextureObject.Get()
50       Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
51       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.NotesID
52       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.GenericSOName
53       Вызывает SpriteComponent->SetupAttachment(RootComponent)
54       Записывает в SpriteComponent->Mobility значение EComponentMobility::Static
57     Если (RenderingComponent)
59       Вызывает RenderingComponent->SetupAttachment(RootComponent)
65 Вызывает SetHidden(true)
66 Вызывает SetCanBeDamaged(false)
```

<a id="sym-745462"></a>

## AGenericSmartObject::AGenericSmartObject::FConstructorStatics::FConstructorStatics

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GenericSmartObject.cpp, строка 39 · function

```
AGenericSmartObject::AGenericSmartObject::FConstructorStatics::FConstructorStatics()
```

AST · строки 39–44

```
40 Инициализирует — : NoteTextureObject(TEXT("/SmartObjects/S_SmartObject")) , NotesID(TEXT("SmartObject")) , GenericSOName(NSLOCTEXT("SpriteCategory", "GenericSO", "GenericSO"))
43 Пустое тело функции.
```

<a id="sym-745463"></a>

## AGenericSmartObject::PostEditChangeProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/GenericSmartObject.cpp, строка 70 · function

```
void AGenericSmartObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 70–86

```
72 Объявляет — static const FName SmartObjectName = FName(TEXT("SmartObject"));
74 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
76 Если (PropertyChangedEvent.Property)
78   Если (FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property) == SmartObjectName)
80     Если (RenderingComponent)
82       Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-745464"></a>

## FSmartObjectBindingCollection::GetBindableStructDescriptorFromHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 15 · function

```
const FPropertyBindingBindableStructDescriptor * FSmartObjectBindingCollection::GetBindableStructDescriptorFromHandle(const FConstStructView InSourceHandleView) const
```

AST · строки 15–21

```
17 Возвращает BindableStructs.FindByPredicate([SourceDataHandle = InSourceHandleView.Get<const FSmartObjectDefinitionDataHandle>()](const FSmartObjectDefinitionBindableStructDescriptor& Desc) { return Desc.DataHandle == SourceDataHandle; })
```

<a id="sym-745465"></a>

## FSmartObjectBindingCollection::GetBindableStructDescriptorFromHandle::__anoncd2daeef0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 18 · function

```
FSmartObjectBindingCollection::GetBindableStructDescriptorFromHandle::__anoncd2daeef0102(const FSmartObjectDefinitionBindableStructDescriptor& Desc)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [SourceDataHandle = InSourceHandleView.Get<const FSmartObjectDefinitionDataHandle>()]
19 Возвращает Desc.DataHandle == SourceDataHandle
```

<a id="sym-745466"></a>

## FSmartObjectBindingCollection::ExtractBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 23 · function

```
TArray<FSmartObjectDefinitionPropertyBinding> && FSmartObjectBindingCollection::ExtractBindings()
```

Возвращает результат MoveTemp с аргументами PropertyBindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–26

```
25 Возвращает MoveTemp(PropertyBindings)
```

<a id="sym-745467"></a>

## FSmartObjectBindingCollection::GetMutableBindableStructDescriptorFromHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 28 · function

```
FPropertyBindingBindableStructDescriptor * FSmartObjectBindingCollection::GetMutableBindableStructDescriptorFromHandle(const FSmartObjectDefinitionDataHandle InSourceHandle)
```

AST · строки 28–34

```
30 Возвращает BindableStructs.FindByPredicate([InSourceHandle](const FSmartObjectDefinitionBindableStructDescriptor& Desc) { return Desc.DataHandle == InSourceHandle; })
```

<a id="sym-745468"></a>

## FSmartObjectBindingCollection::GetMutableBindableStructDescriptorFromHandle::__anoncd2daeef0202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 31 · function

```
FSmartObjectBindingCollection::GetMutableBindableStructDescriptorFromHandle::__anoncd2daeef0202(const FSmartObjectDefinitionBindableStructDescriptor& Desc)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [InSourceHandle]
32 Возвращает Desc.DataHandle == InSourceHandle
```

<a id="sym-745469"></a>

## FSmartObjectBindingCollection::GetNumBindableStructDescriptors

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 36 · function

```
int32 FSmartObjectBindingCollection::GetNumBindableStructDescriptors() const
```

Возвращает результат BindableStructs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает BindableStructs.Num()
```

<a id="sym-745470"></a>

## FSmartObjectBindingCollection::GetNumBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 41 · function

```
int32 FSmartObjectBindingCollection::GetNumBindings() const
```

Возвращает результат PropertyBindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает PropertyBindings.Num()
```

<a id="sym-745471"></a>

## FSmartObjectBindingCollection::OnReset

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 46 · function

```
void FSmartObjectBindingCollection::OnReset()
```

AST · строки 46–50

```
48 Вызывает BindableStructs.Reset()
49 Вызывает PropertyBindings.Reset()
```

<a id="sym-745472"></a>

## FSmartObjectBindingCollection::VisitSourceStructDescriptorInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 52 · function

```
void FSmartObjectBindingCollection::VisitSourceStructDescriptorInternal(TFunctionRef<EVisitResult (const FPropertyBindingBindableStructDescriptor & Descriptor)> InFunction) const
```

AST · строки 52–62

```
55 Перебор — for (const FSmartObjectDefinitionBindableStructDescriptor& SourceStruct : BindableStructs)
57   Если (InFunction(SourceStruct) == EVisitResult::Break)
59     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-745473"></a>

## FSmartObjectBindingCollection::ForEachBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 64 · function

```
void FSmartObjectBindingCollection::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 64–70

```
66 Перебор — for (const FPropertyBindingBinding& Binding : PropertyBindings)
68   Вызывает InFunction(Binding)
```

<a id="sym-745474"></a>

## FSmartObjectBindingCollection::ForEachBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 72 · function

```
void FSmartObjectBindingCollection::ForEachBinding(const FPropertyBindingIndex16 InBegin,const FPropertyBindingIndex16 InEnd,const TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 72–82

```
75 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("%hs expects valid indices."), __FUNCTION__)
77 Объявляет — const TConstArrayView<FSmartObjectDefinitionPropertyBinding> Bindings = PropertyBindings;
78 Цикл — for (int32 BindingIndex = InBegin.Get(); BindingIndex < InEnd.Get(); ++BindingIndex)
80   Вызывает InFunction(Bindings[BindingIndex], BindingIndex)
```

<a id="sym-745475"></a>

## FSmartObjectBindingCollection::ForEachMutableBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 84 · function

```
void FSmartObjectBindingCollection::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 84–90

```
86 Перебор — for (FPropertyBindingBinding& Binding : PropertyBindings)
88   Вызывает InFunction(Binding)
```

<a id="sym-745476"></a>

## FSmartObjectBindingCollection::VisitBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 92 · function

```
void FSmartObjectBindingCollection::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 92–101

```
94 Перебор — for (const FPropertyBindingBinding& Binding : PropertyBindings)
96   Если (InFunction(Binding) == EVisitResult::Break)
98     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-745477"></a>

## FSmartObjectBindingCollection::VisitBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 103 · function

```
void FSmartObjectBindingCollection::VisitBindings(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 103–115

```
106 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("%hs expects valid indices."), __FUNCTION__)
108 Цикл — for (int32 BindingIdx = InBegin.Get(); BindingIdx < InEnd.Get(); ++BindingIdx)
110   Если (InFunction(PropertyBindings[BindingIdx], BindingIdx) == EVisitResult::Break)
112     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-745478"></a>

## FSmartObjectBindingCollection::VisitMutableBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 117 · function

```
void FSmartObjectBindingCollection::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 117–126

```
119 Перебор — for (FPropertyBindingBinding& Binding : PropertyBindings)
121   Если (InFunction(Binding) == EVisitResult::Break)
123     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-745479"></a>

## FSmartObjectBindingCollection::AddSmartObjectBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 129 · function

```
void FSmartObjectBindingCollection::AddSmartObjectBinding(FSmartObjectDefinitionPropertyBinding && InBinding)
```

AST · строки 129–134

```
131 Вызывает RemoveBindings(InBinding.GetTargetPath(), ESearchMode::Exact)
133 Вызывает PropertyBindings.Add(MoveTemp(InBinding))
```

<a id="sym-745480"></a>

## FSmartObjectBindingCollection::AddBindingInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 136 · function

```
FPropertyBindingBinding * FSmartObjectBindingCollection::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 136–148

```
139 Если (const UObject* LogOwner = Cast<UObject>(GetBindingsOwner()))
141   Вызывает UE_VLOG_UELOG(LogOwner, LogPropertyBindingUtils, Verbose, TEXT("%hs %d bindings"), __FUNCTION__, PropertyBindings.Num()+1)
143 Иначе
145   Вызывает UE_LOGF(LogPropertyBindingUtils, Verbose, "%s %d bindings", __FUNCTION__, PropertyBindings.Num()+1)
147 Возвращает &PropertyBindings.Emplace_GetRef(InSourcePath, InTargetPath)
```

<a id="sym-745481"></a>

## FSmartObjectBindingCollection::RemoveBindingsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 150 · function

```
void FSmartObjectBindingCollection::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

Передаёт управление PropertyBindings.RemoveAllSwap с аргументами InPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает PropertyBindings.RemoveAllSwap(InPredicate)
```

<a id="sym-745482"></a>

## FSmartObjectBindingCollection::HasBindingInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 155 · function

```
bool FSmartObjectBindingCollection::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Возвращает результат PropertyBindings.ContainsByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает PropertyBindings.ContainsByPredicate(InPredicate)
```

<a id="sym-745483"></a>

## FSmartObjectBindingCollection::FindBindingInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 160 · function

```
const FPropertyBindingBinding * FSmartObjectBindingCollection::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Возвращает результат PropertyBindings.FindByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает PropertyBindings.FindByPredicate(InPredicate)
```

<a id="sym-745484"></a>

## FSmartObjectDefinitionPropertyBinding::PostSerialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBindingCollection.cpp, строка 171 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FSmartObjectDefinitionPropertyBinding::PostSerialize(const FArchive & Ar)
```

AST · строки 171–184

```
173 Если (!SourcePath_DEPRECATED.IsPathEmpty())
175   Записывает в SourcePropertyPath значение SourcePath_DEPRECATED
176   Вызывает SourcePath_DEPRECATED.Reset()
179 Если (!TargetPath_DEPRECATED.IsPathEmpty())
181   Записывает в TargetPropertyPath значение TargetPath_DEPRECATED
182   Вызывает TargetPath_DEPRECATED.Reset()
```

<a id="sym-745485"></a>

## USmartObjectBlueprintFunctionLibrary::GetValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 19 · function

```
FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::GetValueAsSOClaimHandle(UBlackboardComponent * BlackboardComponent,const FName & KeyName)
```

AST · строки 19–26

```
21 Если (BlackboardComponent == nullptr)
23   Возвращает {}
25 Возвращает BlackboardComponent->GetValue<UBlackboardKeyType_SOClaimHandle>(KeyName)
```

<a id="sym-745486"></a>

## USmartObjectBlueprintFunctionLibrary::SetValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 28 · function

```
void USmartObjectBlueprintFunctionLibrary::SetValueAsSOClaimHandle(UBlackboardComponent * BlackboardComponent,const FName & KeyName,const FSmartObjectClaimHandle Value)
```

AST · строки 28–36

```
30 Если (BlackboardComponent == nullptr)
32   Завершает вызов без значения
34 Объявляет — const FBlackboard::FKey KeyID = BlackboardComponent->GetKeyID(KeyName);
35 Вызывает BlackboardComponent->SetValue<UBlackboardKeyType_SOClaimHandle>(KeyID, Value)
```

<a id="sym-745487"></a>

## USmartObjectBlueprintFunctionLibrary::SmartObjectClaimHandle_Invalid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 38 · function

```
FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::SmartObjectClaimHandle_Invalid()
```

AST · строки 38–41

```
40 Возвращает FSmartObjectClaimHandle::InvalidHandle
```

<a id="sym-745488"></a>

## USmartObjectBlueprintFunctionLibrary::AddOrRemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 43 · function

```
bool USmartObjectBlueprintFunctionLibrary::AddOrRemoveSmartObject(AActor * SmartObjectActor,const bool bAdd)
```

Возвращает результат AddOrRemoveMultipleSmartObjects с аргументами {SmartObjectActor}, bAdd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает AddOrRemoveMultipleSmartObjects({SmartObjectActor}, bAdd)
```

<a id="sym-745489"></a>

## USmartObjectBlueprintFunctionLibrary::AddSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 48 · function

```
bool USmartObjectBlueprintFunctionLibrary::AddSmartObject(AActor * SmartObjectActor)
```

Возвращает результат AddOrRemoveMultipleSmartObjects с аргументами {SmartObjectActor}, /*bAdd*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает AddOrRemoveMultipleSmartObjects({SmartObjectActor}, /*bAdd*/true)
```

<a id="sym-745490"></a>

## USmartObjectBlueprintFunctionLibrary::AddMultipleSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 53 · function

```
bool USmartObjectBlueprintFunctionLibrary::AddMultipleSmartObjects(const TArray<AActor * > & SmartObjectActors)
```

Возвращает результат AddOrRemoveMultipleSmartObjects с аргументами SmartObjectActors, /*bAdd*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает AddOrRemoveMultipleSmartObjects(SmartObjectActors, /*bAdd*/true)
```

<a id="sym-745491"></a>

## USmartObjectBlueprintFunctionLibrary::RemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 58 · function

```
bool USmartObjectBlueprintFunctionLibrary::RemoveSmartObject(AActor * SmartObjectActor)
```

Возвращает результат AddOrRemoveMultipleSmartObjects с аргументами {SmartObjectActor}, /*bAdd*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает AddOrRemoveMultipleSmartObjects({SmartObjectActor}, /*bAdd*/false)
```

<a id="sym-745492"></a>

## USmartObjectBlueprintFunctionLibrary::RemoveMultipleSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 63 · function

```
bool USmartObjectBlueprintFunctionLibrary::RemoveMultipleSmartObjects(const TArray<AActor * > & SmartObjectActors)
```

Возвращает результат AddOrRemoveMultipleSmartObjects с аргументами SmartObjectActors, /*bAdd*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает AddOrRemoveMultipleSmartObjects(SmartObjectActors, /*bAdd*/false)
```

<a id="sym-745493"></a>

## USmartObjectBlueprintFunctionLibrary::AddOrRemoveMultipleSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 68 · function

```
bool USmartObjectBlueprintFunctionLibrary::AddOrRemoveMultipleSmartObjects(const TArray<AActor * > & SmartObjectActors,const bool bAdd)
```

AST с фрагментами · строки 68–100

```
70 Объявляет — bool bSuccess = true;
71 Если (SmartObjectActors.IsEmpty())
73   Возвращает bSuccess
76 Объявляет — USmartObjectSubsystem* Subsystem = nullptr;
77 Перебор — for (const AActor* SmartObjectActor : SmartObjectActors)
79   Если (SmartObjectActor == nullptr)
81     Обновляет UE_LOGF(LogSmartObject, Warning, "Null actor found and skipped") операцией bSuccess = с false
83     Переходит к следующей итерации — continue;
86   Если (Subsystem == nullptr)
88     Записывает в Subsystem значение USmartObjectSubsystem::GetCurrent(SmartObjectActor->GetWorld())
89     Если (Subsystem == nullptr)
91       Вызывает UE_LOGF(LogSmartObject, Warning, "Unable to find SmartObjectSubsystem for the provided actors.")
92       Возвращает false
96   Записывает в bSuccess значение bAdd ? Subsystem->RegisterSmartObjectActor(*SmartObjectActor) : Subsystem->RemoveSmartObjectActor(*SmartObjectActor) && bSuccess
99 Возвращает bSuccess
```

<a id="sym-745494"></a>

## USmartObjectBlueprintFunctionLibrary::SetSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 102 · function

```
bool USmartObjectBlueprintFunctionLibrary::SetSmartObjectEnabled(AActor * SmartObjectActor,const bool bEnabled)
```

Возвращает результат SetMultipleSmartObjectsEnabled с аргументами {SmartObjectActor}, bEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает SetMultipleSmartObjectsEnabled({SmartObjectActor}, bEnabled)
```

<a id="sym-745495"></a>

## USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 107 · function

```
FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsClaimed(UObject * WorldContextObject,const FSmartObjectSlotHandle SlotHandle,const AActor * UserActor,ESmartObjectClaimPriority ClaimPriority)
```

AST · строки 107–120

```
113 Объявляет — const UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
114 Если (USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(World))
116   Возвращает Subsystem->MarkSlotAsClaimed(SlotHandle, ClaimPriority, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
119 Возвращает FSmartObjectClaimHandle::InvalidHandle
```

<a id="sym-745496"></a>

## USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsOccupied

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 122 · function

```
const USmartObjectBehaviorDefinition * USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsOccupied(UObject * WorldContextObject,const FSmartObjectClaimHandle ClaimHandle,const TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

AST · строки 122–134

```
127 Объявляет — const UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
128 Если (USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(World))
130   Возвращает Subsystem->MarkSlotAsOccupied(ClaimHandle, DefinitionClass)
133 Возвращает nullptr
```

<a id="sym-745497"></a>

## USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsFree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 136 · function

```
bool USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsFree(UObject * WorldContextObject,const FSmartObjectClaimHandle ClaimHandle)
```

AST · строки 136–147

```
140 Объявляет — const UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
141 Если (USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(World))
143   Возвращает Subsystem->MarkSlotAsFree(ClaimHandle)
146 Возвращает false
```

<a id="sym-745498"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 149 · function

```
bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInComponent(const FSmartObjectRequestFilter & Filter,USmartObjectComponent * SmartObjectComponent,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor)
```

AST · строки 149–160

```
151 Если (SmartObjectComponent)
153   Если (const USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(SmartObjectComponent->GetWorld()))
155     Возвращает Subsystem->FindSmartObjectsInList(Filter, { SmartObjectComponent->GetOwner() }, OutResults, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
159 Возвращает false
```

<a id="sym-745499"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 162 · function

```
bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInActor(const FSmartObjectRequestFilter & Filter,AActor * SearchActor,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor)
```

AST · строки 162–172

```
164 Если (SearchActor)
166   Если (const USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(SearchActor->GetWorld()))
168     Возвращает Subsystem->FindSmartObjectsInList(Filter, { SearchActor }, OutResults, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
171 Возвращает false
```

<a id="sym-745500"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInTargetingRequest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 174 · function

```
bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInTargetingRequest(UObject * WorldContextObject,const FSmartObjectRequestFilter & Filter,const FTargetingRequestHandle TargetingHandle,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor)
```

AST · строки 174–182

```
176 Объявляет — const UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
177 Если (const USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(World))
179   Возвращает Subsystem->FindSmartObjectsInTargetingRequest(Filter, TargetingHandle, OutResults, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
181 Возвращает false
```

<a id="sym-745501"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInList

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 184 · function

```
bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInList(UObject * WorldContextObject,const FSmartObjectRequestFilter & Filter,const TArray<AActor * > & ActorList,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor)
```

AST · строки 184–192

```
186 Объявляет — const UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
187 Если (const USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(World))
189   Возвращает Subsystem->FindSmartObjectsInList(Filter, ActorList, OutResults, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
191 Возвращает false
```

<a id="sym-745502"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectClaimHandleToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 194 · function

```
FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectClaimHandleToString(const FSmartObjectClaimHandle & Result)
```

Возвращает результат LexToString с аргументами Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает LexToString(Result)
```

<a id="sym-745503"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectRequestResultToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 199 · function

```
FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectRequestResultToString(const FSmartObjectRequestResult & Result)
```

Возвращает результат LexToString с аргументами Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает LexToString(Result)
```

<a id="sym-745504"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectDefinitionToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 204 · function

```
FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectDefinitionToString(const USmartObjectDefinition * Definition)
```

AST · строки 204–215

```
206 Если (Definition)
208   Возвращает LexToString(*Definition)
211 Вызывает UE_LOGF(LogSmartObject, Error, "Attempted to convert null SmartObjectDefinition to string!")
213 Объявляет — static const FString InvalidDefinitionString = TEXT("INVALID");
214 Возвращает InvalidDefinitionString
```

<a id="sym-745505"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectHandleToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 217 · function

```
FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectHandleToString(const FSmartObjectHandle & Handle)
```

Возвращает результат LexToString с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает LexToString(Handle)
```

<a id="sym-745506"></a>

## USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectHandleSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 222 · function

```
bool USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectHandleSmartObjectHandle(const FSmartObjectHandle & A,const FSmartObjectHandle & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 222–225

```
224 Возвращает A != B
```

<a id="sym-745507"></a>

## USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectHandleSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 227 · function

```
bool USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectHandleSmartObjectHandle(const FSmartObjectHandle & A,const FSmartObjectHandle & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 227–230

```
229 Возвращает A == B
```

<a id="sym-745508"></a>

## USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 232 · function

```
bool USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectHandle(const FSmartObjectHandle & Handle)
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает Handle.IsValid()
```

<a id="sym-745509"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectSlotHandleToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 237 · function

```
FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectSlotHandleToString(const FSmartObjectSlotHandle & Handle)
```

Возвращает результат LexToString с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает LexToString(Handle)
```

<a id="sym-745510"></a>

## USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectSlotHandleSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 242 · function

```
bool USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectSlotHandleSmartObjectSlotHandle(const FSmartObjectSlotHandle & A,const FSmartObjectSlotHandle & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 242–245

```
244 Возвращает A == B
```

<a id="sym-745511"></a>

## USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectSlotHandleSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 247 · function

```
bool USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectSlotHandleSmartObjectSlotHandle(const FSmartObjectSlotHandle & A,const FSmartObjectSlotHandle & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 247–250

```
249 Возвращает A != B
```

<a id="sym-745512"></a>

## USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 252 · function

```
bool USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectSlotHandle(const FSmartObjectSlotHandle & Handle)
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает Handle.IsValid()
```

<a id="sym-745513"></a>

## USmartObjectBlueprintFunctionLibrary::SetMultipleSmartObjectsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 257 · function

```
bool USmartObjectBlueprintFunctionLibrary::SetMultipleSmartObjectsEnabled(const TArray<AActor * > & SmartObjectActors,const bool bEnabled)
```

AST с фрагментами · строки 257–289

```
259 Объявляет — bool bSuccess = true;
260 Если (SmartObjectActors.IsEmpty())
262   Возвращает bSuccess
265 Объявляет — USmartObjectSubsystem* Subsystem = nullptr;
266 Перебор — for (const AActor* SmartObjectActor : SmartObjectActors)
268   Если (SmartObjectActor == nullptr)
270     Обновляет UE_LOGF(LogSmartObject, Warning, "Null actor found and skipped") операцией bSuccess = с false
272     Переходит к следующей итерации — continue;
275   Если (Subsystem == nullptr)
277     Записывает в Subsystem значение USmartObjectSubsystem::GetCurrent(SmartObjectActor->GetWorld())
278     Если (Subsystem == nullptr)
280       Вызывает UE_LOGF(LogSmartObject, Warning, "Unable to find SmartObjectSubsystem for the provided actors.")
281       Возвращает false
285   Записывает в bSuccess значение Subsystem->SetSmartObjectActorEnabled(*SmartObjectActor, bEnabled) && bSuccess
288 Возвращает bSuccess
```

<a id="sym-745514"></a>

## USmartObjectBlueprintFunctionLibrary::SetBlackboardValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 291 · function

```
void USmartObjectBlueprintFunctionLibrary::SetBlackboardValueAsSOClaimHandle(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,const FSmartObjectClaimHandle & Value)
```

AST · строки 291–297

```
293 Если (UBlackboardComponent* BlackboardComp = UBTFunctionLibrary::GetOwnersBlackboard(NodeOwner))
295   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_SOClaimHandle>(Key.SelectedKeyName, Value)
```

<a id="sym-745515"></a>

## USmartObjectBlueprintFunctionLibrary::GetBlackboardValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 299 · function

```
FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::GetBlackboardValueAsSOClaimHandle(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 299–303

```
301 Объявляет — UBlackboardComponent* BlackboardComp = UBTFunctionLibrary::GetOwnersBlackboard(NodeOwner);
302 Возвращает BlackboardComp ? BlackboardComp->GetValue<UBlackboardKeyType_SOClaimHandle>(Key.SelectedKeyName) : FSmartObjectClaimHandle::InvalidHandle
```

<a id="sym-745516"></a>

## USmartObjectBlueprintFunctionLibrary::GetNumSlotEntrances

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 305 · function

```
int32 USmartObjectBlueprintFunctionLibrary::GetNumSlotEntrances(const USmartObjectDefinition * Definition,const int32 SlotIndex)
```

AST · строки 305–336

```
307 Если (Definition == nullptr)
310   Вызывает UE_LOGF(LogSmartObject, Warning, "GetNumSlotEntrances: Definition is null.")
311   Возвращает 0
314 Если (!Definition->IsValidSlotIndex(SlotIndex))
317   Вызывает UE_LOGF(LogSmartObject, Warning, "GetNumSlotEntrances: SlotIndex %d is invalid for definition '%ls'.", SlotIndex, *Definition->GetName())
318   Возвращает 0
322 Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = Definition->GetSlot(SlotIndex);
323 Объявляет — const UScriptStruct* EntranceStaticStruct = FSmartObjectSlotEntranceAnnotation::StaticStruct();
324 Объявляет — int32 Count = 0;
326 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
328   Объявляет — const UScriptStruct* DataStruct = DataProxy.Data.GetScriptStruct();
329   Если (DataStruct != nullptr && DataStruct->IsChildOf(EntranceStaticStruct))
331     Операция — ++Count
335 Возвращает Count
```

<a id="sym-745517"></a>

## USmartObjectBlueprintFunctionLibrary::GetSlotEntranceOffsetAndRotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 338 · function

```
bool USmartObjectBlueprintFunctionLibrary::GetSlotEntranceOffsetAndRotation(const USmartObjectDefinition * Definition,const int32 SlotIndex,const int32 EntranceIndex,FVector & OutOffset,FRotator & OutRotation)
```

AST · строки 338–385

```
340 Записывает в OutOffset значение FVector::ZeroVector
341 Записывает в OutRotation значение FRotator::ZeroRotator
343 Если (Definition == nullptr)
346   Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotEntranceOffsetAndRotation: Definition is null.")
347   Возвращает false
350 Если (!Definition->IsValidSlotIndex(SlotIndex))
353   Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotEntranceOffsetAndRotation: SlotIndex %d is invalid for definition '%ls'.", SlotIndex, *Definition->GetName())
354   Возвращает false
358 Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = Definition->GetSlot(SlotIndex);
359 Объявляет — const UScriptStruct* EntranceStaticStruct = FSmartObjectSlotEntranceAnnotation::StaticStruct();
360 Объявляет — int32 CurrentEntranceIndex = 0;
362 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
364   Объявляет — const UScriptStruct* DataStruct = DataProxy.Data.GetScriptStruct();
365   Если (DataStruct == nullptr || !DataStruct->IsChildOf(EntranceStaticStruct))
368     Переходит к следующей итерации — continue;
371   Если (CurrentEntranceIndex == EntranceIndex)
373     Объявляет — const FSmartObjectSlotEntranceAnnotation& EntranceAnnotation = DataProxy.Data.Get<FSmartObjectSlotEntranceAnnotation>();
374     Записывает в OutOffset значение FVector(EntranceAnnotation.Offset)
375     Записывает в OutRotation значение FRotator(EntranceAnnotation.Rotation)
376     Возвращает true
379   Операция — ++CurrentEntranceIndex
383 Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotEntranceOffsetAndRotation: EntranceIndex %d not found for slot %d in definition '%ls'. Found %d entrance(s).", EntranceIndex, SlotIndex, *Definition->GetName(), CurrentEntranceIndex)
384 Возвращает false
```

<a id="sym-745518"></a>

## USmartObjectBlueprintFunctionLibrary::GetSlotEntranceTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 387 · function

```
bool USmartObjectBlueprintFunctionLibrary::GetSlotEntranceTransform(const USmartObjectDefinition * Definition,const int32 SlotIndex,const int32 EntranceIndex,FTransform & OutTransform)
```

AST · строки 387–401

```
389 Объявляет — FVector Offset;
390 Объявляет — FRotator Rotation;
391 Если (!GetSlotEntranceOffsetAndRotation(Definition, SlotIndex, EntranceIndex, Offset, Rotation))
394   Записывает в OutTransform значение FTransform::Identity
395   Возвращает false
399 Записывает в OutTransform значение FTransform(Rotation, Offset)
400 Возвращает true
```

<a id="sym-745519"></a>

## USmartObjectBlueprintFunctionLibrary::GetSlotDefinitionDataByType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 403 · function

```
bool USmartObjectBlueprintFunctionLibrary::GetSlotDefinitionDataByType(const USmartObjectDefinition * Definition,int32 SlotIndex,TArray<int32> & OutDefinitionData)
```

AST · строки 403–408

```
406 Вызывает checkNoEntry()
407 Возвращает false
```

<a id="sym-745520"></a>

## DEFINE_FUNCTION

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectBlueprintFunctionLibrary.cpp, строка 410 · function

```
DEFINE_FUNCTION(USmartObjectBlueprintFunctionLibrary::execGetSlotDefinitionDataByType)
```

AST · строки 410–508

```
413 Вызывает P_GET_OBJECT(USmartObjectDefinition, Definition)
416 Вызывает P_GET_PROPERTY(FIntProperty, SlotIndex)
419 Записывает в Stack.MostRecentProperty значение nullptr
420 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
421 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
422 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
423 Если (!ArrayProperty)
426   Записывает в Stack.bArrayContextFailed значение true
427   Завершает вызов без значения
430 Операция — P_FINISH
432 Если (!ArrayAddr)
435   Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotDefinitionDataByType: Output array address is null.")
436   Записывает в *(bool*)RESULT_PARAM значение false
437   Завершает вызов без значения
441 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayAddr);
442 Вызывает ArrayHelper.EmptyValues()
445 Объявляет — const FStructProperty* InnerStructProperty = CastField<FStructProperty>(ArrayProperty->Inner);
446 Если (InnerStructProperty == nullptr)
449   Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotDefinitionDataByType: Output array must be a struct type that inherits from FSmartObjectDefinitionData.")
450   Записывает в *(bool*)RESULT_PARAM значение false
451   Завершает вызов без значения
454 Объявляет — const UScriptStruct* RequestedStruct = InnerStructProperty->Struct;
455 Если (!RequestedStruct->IsChildOf(FSmartObjectDefinitionData::StaticStruct()))
458   Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotDefinitionDataByType: Struct type '%ls' does not inherit from FSmartObjectDefinitionData.", *RequestedStruct->GetName())
459   Записывает в *(bool*)RESULT_PARAM значение false
460   Завершает вызов без значения
463 Если (RequestedStruct == FSmartObjectDefinitionData::StaticStruct())
466   Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotDefinitionDataByType: Output type is the base FSmartObjectDefinitionData which has no Blueprint-visible fields. Use a derived type instead.")
467   Записывает в *(bool*)RESULT_PARAM значение false
468   Завершает вызов без значения
471 Операция — P_NATIVE_BEGIN
473 Если (Definition == nullptr)
476   Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotDefinitionDataByType: Definition is null.")
477   Записывает в *(bool*)RESULT_PARAM значение false
479 Иначе
479   Если (!Definition->IsValidSlotIndex(SlotIndex))
482     Вызывает UE_LOGF(LogSmartObject, Warning, "GetSlotDefinitionDataByType: SlotIndex %d is invalid for definition '%ls'.", SlotIndex, *Definition->GetName())
483     Записывает в *(bool*)RESULT_PARAM значение false
485   Иначе
488     Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = Definition->GetSlot(SlotIndex);
490     Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
492       Объявляет — const UScriptStruct* DataStruct = DataProxy.Data.GetScriptStruct();
493       Если (DataStruct == nullptr || !DataStruct->IsChildOf(RequestedStruct))
496         Переходит к следующей итерации — continue;
500       Объявляет — const int32 NewIndex = ArrayHelper.AddValue();
501       Вызывает RequestedStruct->CopyScriptStruct(ArrayHelper.GetRawPtr(NewIndex), DataProxy.Data.GetMemory())
504     Записывает в *(bool*)RESULT_PARAM значение ArrayHelper.Num() > 0
507 Операция — P_NATIVE_END
```

<a id="sym-745521"></a>

## ADEPRECATED_SmartObjectCollection::ADEPRECATED_SmartObjectCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectCollection.cpp, строка 13 · function

```
ADEPRECATED_SmartObjectCollection::ADEPRECATED_SmartObjectCollection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–23

```
14 Инициализирует — : Super(ObjectInitializer)
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в bActorLabelEditable значение false
20 Записывает в PrimaryActorTick.bCanEverTick значение false
21 Записывает в bNetLoadOnClient значение false
22 Вызывает SetCanBeDamaged(false)
```

<a id="sym-745522"></a>

## ADEPRECATED_SmartObjectCollection::PostLoad

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectCollection.cpp, строка 25 · function

```
void ADEPRECATED_SmartObjectCollection::PostLoad()
```

AST · строки 25–43

```
27 Вызывает Super::PostLoad()
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bBuildCollectionAutomatically = !bBuildOnDemand_DEPRECATED;
31   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-745523"></a>

## ADEPRECATED_SmartObjectCollection::ClearCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectCollection.cpp, строка 45 · function

```
void ADEPRECATED_SmartObjectCollection::ClearCollection()
```

AST · строки 45–50

```
47 Вызывает CollectionEntries.Reset()
48 Вызывает RegisteredIdToObjectMap.Empty()
49 Вызывает Definitions.Reset()
```

<a id="sym-745524"></a>

## USmartObjectComponent::USmartObjectComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 21 · function

```
USmartObjectComponent::USmartObjectComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-745525"></a>

## USmartObjectComponent::GetLifetimeReplicatedProps

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 27 · function

```
void USmartObjectComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 27–34

```
30 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
32 Вызывает DISABLE_REPLICATED_PROPERTY(USmartObjectComponent, DefinitionRef)
33 Вызывает DISABLE_REPLICATED_PROPERTY(USmartObjectComponent, RegisteredHandle)
```

<a id="sym-745526"></a>

## USmartObjectComponent::ValidateGUID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 36 · function

```
void USmartObjectComponent::ValidateGUID()
```

AST с фрагментами · строки 36–58

```
38 Если (!ComponentGuid.IsValid())
40   Вызывает UpdateGUID()
42 Иначе
44   Вызывает UE_SUPPRESS(LogSmartObject, Verbose, { if (const AActor* Owner = GetOwner()) { const FGuid OwnerGuid = FActorInstanceGuid::GetActorInstanceGuid(*Owner); UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Valid Guid:    A:%s + C:%s = %s (%s)") , *OwnerGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *ComponentGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *FGuid::Combine(ComponentGuid, OwnerGuid).ToString(EGuidFormats::DigitsWithHyphensInBraces) , *FPackageName::ObjectPathToSubObjectPath(GetPathName()) ); } })
```

<a id="sym-745527"></a>

## USmartObjectComponent::UpdateGUID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 60 · function

```
void USmartObjectComponent::UpdateGUID()
```

AST с фрагментами · строки 60–87

```
62 Ветка препроцессора — #if WITH_EDITOR
65   Если (IsRunningCookCommandlet())
67     Записывает в ComponentGuid значение FGuid::NewDeterministicGuid(GetFullName())
69   Фрагмент с неоднозначным синтаксисом — else
72 Записывает в ComponentGuid значение FGuid::NewGuid()
75 Вызывает UE_SUPPRESS(LogSmartObject, Verbose, { if (const AActor * Owner = GetOwner()) { const FGuid OwnerGuid = FActorInstanceGuid::GetActorInstanceGuid(*GetOwner()); UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Updating Guid: A:%s + C:%s = %s (%s)") , *OwnerGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *ComponentGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *FGuid::Combine(ComponentGuid, OwnerGuid).ToString(EGuidFormats::DigitsWithHyphensInBraces) , *FPackageName::ObjectPathToSubObjectPath(GetPathName())); } })
```

<a id="sym-745528"></a>

## USmartObjectComponent::ApplyDeprecation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 90 · function

```
bool USmartObjectComponent::ApplyDeprecation()
```

AST с фрагментами · строки 90–110

```
92 Если (bDeprecationApplied)
94   Возвращает false
99 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
104 Записывает в CachedDefinitionAssetVariation значение nullptr
105 Записывает в DefinitionAsset_DEPRECATED значение nullptr
106 Записывает в bDeprecationApplied значение true
107 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-745529"></a>

## USmartObjectComponent::ApplyParentDeprecation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 112 · function

```
bool USmartObjectComponent::ApplyParentDeprecation()
```

AST · строки 112–132

```
114 Если (bDeprecationApplied)
116   Возвращает false
119 Если (USmartObjectComponent* Archetype = Cast<USmartObjectComponent>(GetArchetype()))
124   Если (const bool bArchetypeAlreadyDeprecated = !Archetype->ApplyParentDeprecation())
126     Записывает в bDeprecationApplied значение true
127     Возвращает false
131 Возвращает ApplyDeprecation()
```

<a id="sym-745530"></a>

## USmartObjectComponent::Serialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 135 · function

```
void USmartObjectComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 135–162

```
137 Ветка препроцессора — #if WITH_EDITORONLY_DATA
138   Если (Ar.IsLoading())
142     Объявляет — const TObjectPtr<USmartObjectDefinition> AssetBeforeSerialization = DefinitionAsset_DEPRECATED;
145     Вызывает ApplyParentDeprecation()
147     Вызывает Super::Serialize(Ar)
150     Если (DefinitionAsset_DEPRECATED != AssetBeforeSerialization)
153       Записывает в bDeprecationApplied значение false
154       Вызывает ApplyDeprecation()
157   Фрагмент с неоднозначным синтаксисом — else
160 Вызывает Super::Serialize(Ar)
```

<a id="sym-745531"></a>

## USmartObjectComponent::PostDuplicate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 164 · function

```
void USmartObjectComponent::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 164–171

```
166 Вызывает Super::PostDuplicate(DuplicateMode)
167 Если (DuplicateMode == EDuplicateMode::Normal)
169   Вызывает UpdateGUID()
```

<a id="sym-745532"></a>

## USmartObjectComponent::OnRegister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 173 · function

```
void USmartObjectComponent::OnRegister()
```

AST · строки 173–199

```
175 Вызывает Super::OnRegister()
177 Вызывает ValidateGUID()
179 Ветка препроцессора — #if WITH_EDITOR
180   Объявляет — const UWorld* World = GetWorld();
181   Если (World != nullptr && !World->IsGameWorld())
184     Вызывает RegisterToSubsystem()
189     Записывает в OnSavingDefinitionDelegateHandle значение UE::SmartObject::Delegates::OnSavingDefinition.AddLambda([this](const USmartObjectDefinition& Definition) { if (CachedDefinitionAssetVariation && GetBaseDefinition() == &Definition) { CachedDefinitionAssetVariation = nullptr; } })
```

<a id="sym-745533"></a>

## USmartObjectComponent::OnRegister::__anonaab2fefb0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 190 · function

```
USmartObjectComponent::OnRegister::__anonaab2fefb0102(const USmartObjectDefinition& Definition)
```

Лямбда AST · строки 190–196

```
189 Захват лямбды — [this]
191 Если (CachedDefinitionAssetVariation && GetBaseDefinition() == &Definition)
194   Записывает в CachedDefinitionAssetVariation значение nullptr
```

<a id="sym-745534"></a>

## USmartObjectComponent::OnUnregister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 202 · function

```
void USmartObjectComponent::OnUnregister()
```

AST · строки 202–217

```
204 Если (OnSavingDefinitionDelegateHandle.IsValid())
206   Вызывает UE::SmartObject::Delegates::OnSavingDefinition.Remove(OnSavingDefinitionDelegateHandle)
210 Объявляет — const UWorld* World = GetWorld();
211 Если (World != nullptr && World->IsGameWorld() == false)
213   Вызывает UnregisterFromSubsystem(ESmartObjectUnregistrationType::RegularProcess)
216 Вызывает Super::OnUnregister()
```

<a id="sym-745535"></a>

## USmartObjectComponent::PostEditImport

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 219 · function

```
void USmartObjectComponent::PostEditImport()
```

AST · строки 219–224

```
221 Вызывает Super::PostEditImport()
223 Вызывает UpdateGUID()
```

<a id="sym-745536"></a>

## USmartObjectComponent::RegisterToSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 227 · function

```
void USmartObjectComponent::RegisterToSubsystem()
```

AST · строки 227–252

```
229 Объявляет — const UWorld* World = GetWorld();
230 Если (World == nullptr)
232   Завершает вызов без значения
235 Ветка препроцессора — #if WITH_EDITOR
237   Если (World->WorldType == EWorldType::EditorPreview)
239     Завершает вызов без значения
243 Если (GetOwnerRole() == ROLE_Authority)
247   Если (USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(World))
249     Вызывает Subsystem->RegisterSmartObject(this)
```

<a id="sym-745537"></a>

## USmartObjectComponent::UnregisterFromSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 254 · function

```
void USmartObjectComponent::UnregisterFromSubsystem(const ESmartObjectUnregistrationType UnregistrationType)
```

AST · строки 254–288

```
256 Объявляет — const UWorld* World = GetWorld();
257 Если (World == nullptr)
259   Завершает вызов без значения
262 Ветка препроцессора — #if WITH_EDITOR
264   Если (World->WorldType == EWorldType::EditorPreview)
266     Завершает вызов без значения
271 Если (GetRegisteredHandle().IsValid() && GetOwnerRole() == ENetRole::ROLE_Authority)
273   Если (USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(World))
275     Если (UnregistrationType == ESmartObjectUnregistrationType::ForceRemove || (!World->IsGameWorld() && (IsBeingDestroyed() || (GetOwner() && GetOwner()->IsActorBeingDestroyed()))))
280       Вызывает Subsystem->RemoveSmartObject(this)
282     Иначе
284       Вызывает Subsystem->UnregisterSmartObject(this)
```

<a id="sym-745538"></a>

## USmartObjectComponent::BeginPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 290 · function

```
void USmartObjectComponent::BeginPlay()
```

AST · строки 290–301

```
292 Вызывает Super::BeginPlay()
296 Объявляет — const UWorld* World = GetWorld();
297 Если (World != nullptr && World->IsGameWorld())
299   Вызывает RegisterToSubsystem()
```

<a id="sym-745539"></a>

## USmartObjectComponent::EndPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 303 · function

```
void USmartObjectComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 303–324

```
306 Объявляет — const UWorld* World = GetWorld();
307 Если (World != nullptr && World->IsGameWorld())
311   Если (EndPlayReason == EEndPlayReason::RemovedFromWorld || EndPlayReason == EEndPlayReason::Destroyed)
314     Вызывает UnregisterFromSubsystem(ESmartObjectUnregistrationType::RegularProcess)
317   Иначе
319     Вызывает UnregisterFromSubsystem(ESmartObjectUnregistrationType::ForceRemove)
323 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-745540"></a>

## USmartObjectComponent::GetSmartObjectBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 326 · function

```
FBox USmartObjectComponent::GetSmartObjectBounds() const
```

AST · строки 326–339

```
328 Объявляет — FBox BoundingBox(ForceInitToZero);
330 Если (const AActor* Owner = GetOwner())
332   Если (const USmartObjectDefinition* Definition = GetDefinition())
334     Записывает в BoundingBox значение Definition->GetBounds().TransformBy(GetComponentTransform())
338 Возвращает BoundingBox
```

<a id="sym-745541"></a>

## USmartObjectComponent::GetDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 341 · function

```
const USmartObjectDefinition * USmartObjectComponent::GetDefinition() const
```

AST · строки 341–352

```
343 Если (!CachedDefinitionAssetVariation)
345   Вызывает ensureMsgf(!FUObjectThreadContext::Get().IsRoutingPostLoad , TEXT("%hs can't be called from PostLoad since the required level's owning world is not set yet." " Consider moving the function call to OnRegister or BeginPlay."), __FUNCTION__)
348   Записывает в CachedDefinitionAssetVariation значение DefinitionRef.GetAssetVariation(GetWorld())
351 Возвращает CachedDefinitionAssetVariation
```

<a id="sym-745542"></a>

## USmartObjectComponent::GetBaseDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 354 · function

```
const USmartObjectDefinition * USmartObjectComponent::GetBaseDefinition() const
```

Возвращает результат DefinitionRef.GetSmartObjectDefinition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает DefinitionRef.GetSmartObjectDefinition()
```

<a id="sym-745543"></a>

## USmartObjectComponent::SetDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 359 · function

```
void USmartObjectComponent::SetDefinition(USmartObjectDefinition * Definition)
```

AST · строки 359–373

```
361 Если (IsBoundToSimulation())
363   Вызывает UE_LOGF(LogSmartObject, Warning, "Changing Definition is not supported when the component is registered to the simulation." " Call UnregisterSmartObject before, set the definition, then register again to update the runtime instance with the new definition.")
366   Завершает вызов без значения
369 Вызывает DefinitionRef.SetSmartObjectDefinition(Definition)
372 Записывает в CachedDefinitionAssetVariation значение nullptr
```

<a id="sym-745544"></a>

## USmartObjectComponent::SetRegisteredHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 375 · function

```
void USmartObjectComponent::SetRegisteredHandle(const FSmartObjectHandle Value,const ESmartObjectRegistrationType InRegistrationType)
```

AST · строки 375–382

```
377 Вызывает ensure(Value.IsValid())
378 Вызывает ensure(RegisteredHandle.IsValid() == false || RegisteredHandle == Value)
379 Записывает в RegisteredHandle значение Value
380 Вызывает ensure(RegistrationType == ESmartObjectRegistrationType::NotRegistered && InRegistrationType != ESmartObjectRegistrationType::NotRegistered)
381 Записывает в RegistrationType значение InRegistrationType
```

<a id="sym-745545"></a>

## USmartObjectComponent::InvalidateRegisteredHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 384 · function

```
void USmartObjectComponent::InvalidateRegisteredHandle()
```

AST · строки 384–388

```
386 Записывает в RegisteredHandle значение FSmartObjectHandle::Invalid
387 Записывает в RegistrationType значение ESmartObjectRegistrationType::NotRegistered
```

<a id="sym-745546"></a>

## USmartObjectComponent::OnRuntimeInstanceBound

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 390 · function

```
void USmartObjectComponent::OnRuntimeInstanceBound(FSmartObjectRuntime & RuntimeInstance)
```

AST · строки 390–394

```
392 Вызывает checkf(!RuntimeInstance.GetMutableEventDelegate().IsBoundToObject(this), TEXT("Component and runtime instance should be bound only once."))
393 Записывает в EventDelegateHandle значение RuntimeInstance.GetMutableEventDelegate().AddUObject(this, &USmartObjectComponent::OnRuntimeEventReceived)
```

<a id="sym-745547"></a>

## USmartObjectComponent::OnRuntimeInstanceUnbound

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 396 · function

```
void USmartObjectComponent::OnRuntimeInstanceUnbound(FSmartObjectRuntime & RuntimeInstance)
```

AST · строки 396–403

```
398 Если (EventDelegateHandle.IsValid())
400   Вызывает RuntimeInstance.GetMutableEventDelegate().Remove(EventDelegateHandle)
401   Вызывает EventDelegateHandle.Reset()
```

<a id="sym-745548"></a>

## USmartObjectComponent::SetSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 405 · function

```
bool USmartObjectComponent::SetSmartObjectEnabled(const bool bEnable) const
```

Возвращает результат K2_SetSmartObjectEnabledForReason с аргументами UE::SmartObject::EnabledReason::Gameplay, bEnable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает K2_SetSmartObjectEnabledForReason(UE::SmartObject::EnabledReason::Gameplay, bEnable)
```

<a id="sym-745549"></a>

## USmartObjectComponent::K2_SetSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 410 · function

```
bool USmartObjectComponent::K2_SetSmartObjectEnabled(const bool bEnable) const
```

Возвращает результат K2_SetSmartObjectEnabledForReason с аргументами UE::SmartObject::EnabledReason::Gameplay, bEnable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает K2_SetSmartObjectEnabledForReason(UE::SmartObject::EnabledReason::Gameplay, bEnable)
```

<a id="sym-745550"></a>

## USmartObjectComponent::SetSmartObjectEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 415 · function

```
bool USmartObjectComponent::SetSmartObjectEnabledForReason(const FGameplayTag ReasonTag,const bool bEnabled) const
```

Возвращает результат K2_SetSmartObjectEnabledForReason с аргументами ReasonTag, bEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает K2_SetSmartObjectEnabledForReason(ReasonTag, bEnabled)
```

<a id="sym-745551"></a>

## USmartObjectComponent::K2_SetSmartObjectEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 420 · function

```
bool USmartObjectComponent::K2_SetSmartObjectEnabledForReason(FGameplayTag ReasonTag,const bool bEnabled) const
```

AST · строки 420–433

```
422 Если (GetRegisteredHandle().IsValid())
424   Если (USmartObjectSubsystem* const Subsystem = USmartObjectSubsystem::GetCurrent(GetWorld()))
426     Вызывает Subsystem->SetEnabledForReason(GetRegisteredHandle(), ReasonTag, bEnabled)
428     Возвращает true
432 Возвращает false
```

<a id="sym-745552"></a>

## USmartObjectComponent::IsSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 435 · function

```
bool USmartObjectComponent::IsSmartObjectEnabled() const
```

AST · строки 435–446

```
437 Если (GetRegisteredHandle().IsValid())
439   Если (const USmartObjectSubsystem* const Subsystem = USmartObjectSubsystem::GetCurrent(GetWorld()))
441     Возвращает Subsystem->IsEnabled(GetRegisteredHandle())
445 Возвращает false
```

<a id="sym-745553"></a>

## USmartObjectComponent::IsSmartObjectEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 448 · function

```
bool USmartObjectComponent::IsSmartObjectEnabledForReason(const FGameplayTag ReasonTag) const
```

AST · строки 448–459

```
450 Если (GetRegisteredHandle().IsValid())
452   Если (const USmartObjectSubsystem* const Subsystem = USmartObjectSubsystem::GetCurrent(GetWorld()))
454     Возвращает Subsystem->IsEnabledForReason(GetRegisteredHandle(), ReasonTag)
458 Возвращает false
```

<a id="sym-745554"></a>

## USmartObjectComponent::GetComponentInstanceData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 461 · function

```
TStructOnScope<FActorComponentInstanceData> USmartObjectComponent::GetComponentInstanceData() const
```

AST · строки 461–464

```
463 Возвращает MakeStructOnScope<FActorComponentInstanceData, FSmartObjectComponentInstanceData>(this)
```

<a id="sym-745555"></a>

## USmartObjectComponent::GetActorDescProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 467 · function

```
void USmartObjectComponent::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 467–472

```
469 Вызывает Super::GetActorDescProperties(PropertyPairsMap)
471 Вызывает PropertyPairsMap.AddProperty(UE::SmartObject::WithSmartObjectTag)
```

<a id="sym-745556"></a>

## USmartObjectComponent::PostEditUndo

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 474 · function

```
void USmartObjectComponent::PostEditUndo()
```

AST · строки 474–480

```
476 Вызывает Super::PostEditUndo()
477 Записывает в CachedDefinitionAssetVariation значение nullptr
479 Вызывает OnSmartObjectComponentChanged.Broadcast(this)
```

<a id="sym-745557"></a>

## USmartObjectComponent::PostEditChangeProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 482 · function

```
void USmartObjectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 482–488

```
484 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
485 Записывает в CachedDefinitionAssetVariation значение nullptr
487 Вызывает OnSmartObjectComponentChanged.Broadcast(this)
```

<a id="sym-745558"></a>

## USmartObjectComponent::PreSave

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 490 · function

```
void USmartObjectComponent::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 490–506

```
492 Вызывает Super::PreSave(SaveContext)
494 Если (!IsTemplate())
497   Вызывает ValidateGUID()
501   Если (SaveContext.IsCooking() && GetCanBePartOfCollection())
503     Записывает в ComponentGuid значение FSmartObjectHandleFactory::CreateHandleGuidFromComponent(this)
```

<a id="sym-745559"></a>

## FSmartObjectComponentInstanceData::ContainsData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 512 · function

```
bool FSmartObjectComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 512–515

```
514 Возвращает true
```

<a id="sym-745560"></a>

## FSmartObjectComponentInstanceData::ApplyToComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 517 · function

```
void FSmartObjectComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 517–546

```
521 Если (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript)
523   Объявляет — USmartObjectComponent* SmartObjectComponent = CastChecked<USmartObjectComponent>(Component);
526   Записывает в SmartObjectComponent->CachedDefinitionAssetVariation значение nullptr
529   Если (SmartObjectComponent->IsRegistered())
531     Вызывает SmartObjectComponent->UnregisterFromSubsystem(ESmartObjectUnregistrationType::ForceRemove)
534   Записывает в SmartObjectComponent->ComponentGuid значение OriginalGuid
535   Записывает в SmartObjectComponent->DefinitionRef значение SmartObjectDefinitionRef
539   Если (SmartObjectComponent->IsRegistered())
541     Вызывает SmartObjectComponent->RegisterToSubsystem()
545 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
```

<a id="sym-745561"></a>

## USmartObjectComponent::OnRuntimeEventReceived

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectComponent.cpp, строка 548 · function

```
void USmartObjectComponent::OnRuntimeEventReceived(const FSmartObjectEventData & Event)
```

AST · строки 548–563

```
550 Объявляет — const AActor* Interactor = nullptr;
551 Если (const FSmartObjectActorUserData* ActorUser = Event.EventPayload.GetPtr<const FSmartObjectActorUserData>())
553   Записывает в Interactor значение ActorUser->UserActor.Get()
556 Вызывает UE_CVLOG_LOCATION(Interactor != nullptr, USmartObjectSubsystem::GetCurrent(GetWorld()), LogSmartObject, Display, Interactor->GetActorLocation(), /*Radius*/25, FColor::Green, TEXT("%s: %s. Interactor: %s"), *GetNameSafe(GetOwner()), *UEnum::GetValueAsString(Event.Reason), *GetNameSafe(Interactor))
560 Вызывает ReceiveOnEvent(Event, Interactor)
561 Вызывает OnSmartObjectEvent.Broadcast(Event, Interactor)
562 Вызывает OnSmartObjectEventNative.Broadcast(Event, Interactor)
```

<a id="sym-745562"></a>

## FSOContainerRenderingSceneProxy::FSOContainerRenderingSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectContainerRenderingComponent.cpp, строка 29 · function

```
FSOContainerRenderingSceneProxy::FSOContainerRenderingSceneProxy(const USmartObjectContainerRenderingComponent & InComponent)
```

AST · строки 29–46

```
30 Инициализирует — : FDebugRenderSceneProxy(&InComponent)
32 Объявляет — ASmartObjectPersistentCollection* Owner = Cast<ASmartObjectPersistentCollection>(InComponent.GetOwner());
33 Если (Owner == nullptr || Owner->IsEmpty() || Owner->ShouldDebugDraw() == false)
35   Завершает вызов без значения
38 Записывает в OwnerLocation значение Owner->GetActorLocation()
39 Вызывает EndLocations.Reserve(Owner->GetSmartObjectContainer().GetEntries().Num())
41 Перебор — for (const FSmartObjectCollectionEntry& Entry : Owner->GetSmartObjectContainer().GetEntries())
43   Объявляет — const FVector EntryLocation = Entry.GetTransform().GetLocation();
44   Вызывает EndLocations.Add(EntryLocation)
```

<a id="sym-745563"></a>

## FSOContainerRenderingSceneProxy::GetDynamicMeshElements

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectContainerRenderingComponent.cpp, строка 48 · function

```
void FSOContainerRenderingSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 48–67

```
50 Объявляет — constexpr float ArrowLineThickness = 5.f;
51 Объявляет — constexpr float ArrowHeadSize = 30.f;
52 Объявляет — static const FLinearColor RadiusColor = FLinearColor(FColorList::Orange);
54 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
56   Если (VisibilityMap & (1 << ViewIndex))
58     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
60     Перебор — for (const FVector& Location : EndLocations)
62       Вызывает PDI->DrawLine(OwnerLocation, Location, RadiusColor, SDPG_World, ArrowLineThickness, /*DepthBias=*/0.f, /*bScreenSpace=*/true)
63       Вызывает DrawArrowHead(PDI, Location, OwnerLocation, ArrowHeadSize, RadiusColor, SDPG_World, ArrowLineThickness, /*bScreenSpace=*/true)
```

<a id="sym-745564"></a>

## FSOContainerRenderingSceneProxy::GetViewRelevance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectContainerRenderingComponent.cpp, строка 69 · function

```
FPrimitiveViewRelevance FSOContainerRenderingSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 69–77

```
71 Объявляет — FPrimitiveViewRelevance Result;
72 Записывает в Result.bDrawRelevance значение IsShown(View) && IsSelected()
73 Записывает в Result.bDynamicRelevance значение true
75 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = IsShown(View)
76 Возвращает Result
```

<a id="sym-745565"></a>

## USmartObjectContainerRenderingComponent::USmartObjectContainerRenderingComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectContainerRenderingComponent.cpp, строка 88 · function

```
USmartObjectContainerRenderingComponent::USmartObjectContainerRenderingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 88–99

```
89 Инициализирует — : Super(ObjectInitializer)
92 Записывает в Mobility значение EComponentMobility::Stationary
94 Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
96 Записывает в bIsEditorOnly значение true
98 Вызывает SetGenerateOverlapEvents(false)
```

<a id="sym-745566"></a>

## USmartObjectContainerRenderingComponent::CreateSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectContainerRenderingComponent.cpp, строка 101 · function

```
FPrimitiveSceneProxy * USmartObjectContainerRenderingComponent::CreateSceneProxy()
```

AST · строки 101–108

```
103 Ветка препроцессора — #if WITH_EDITORONLY_DATA
104   Возвращает new FSOContainerRenderingSceneProxy(*this)
105   Ветка препроцессора — #else
106     Возвращает nullptr
```

<a id="sym-745567"></a>

## USmartObjectContainerRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectContainerRenderingComponent.cpp, строка 110 · function

```
FBoxSphereBounds USmartObjectContainerRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 110–124

```
112 Объявляет — FBox BoundingBox(EForceInit::ForceInitToZero);
113 Ветка препроцессора — #if WITH_EDITORONLY_DATA
114   Объявляет — const ASmartObjectPersistentCollection* Owner = Cast<ASmartObjectPersistentCollection>(GetOwner());
115   Если (Owner && HasAnyFlags(RF_BeginDestroyed) == false)
117     Объявляет — FVector Origin(ForceInit), BoxExtent(ForceInit);
118     Вызывает Owner->GetActorBounds(/*bOnlyCollidingComponents=*/false, Origin, BoxExtent)
119     Записывает в BoundingBox значение FBox(Origin - BoxExtent, Origin + BoxExtent)
120     Обновляет BoundingBox операцией += с Owner->GetBounds()
123 Возвращает FBoxSphereBounds(BoundingBox)
```

<a id="sym-745568"></a>

## USmartObjectDebugRenderingComponent::USmartObjectDebugRenderingComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDebugRenderingComponent.cpp, строка 9 · function

```
USmartObjectDebugRenderingComponent::USmartObjectDebugRenderingComponent(const FObjectInitializer & ObjectInitialize)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitialize)
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в HitProxyPriority значение HPP_Wireframe
```

<a id="sym-745569"></a>

## USmartObjectDebugRenderingComponent::OnRegister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDebugRenderingComponent.cpp, строка 18 · function

```
void USmartObjectDebugRenderingComponent::OnRegister()
```

AST · строки 18–26

```
20 Вызывает Super::OnRegister()
22 Если (!HasAnyFlags(RF_ClassDefaultObject))
24   Записывает в CanvasDebugDrawDelegateHandle значение UDebugDrawService::Register(TEXT("Game"), FDebugDrawDelegate::CreateUObject(this, &USmartObjectDebugRenderingComponent::DebugDrawCanvas))
```

<a id="sym-745570"></a>

## USmartObjectDebugRenderingComponent::OnUnregister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDebugRenderingComponent.cpp, строка 28 · function

```
void USmartObjectDebugRenderingComponent::OnUnregister()
```

AST · строки 28–36

```
30 Если (!HasAnyFlags(RF_ClassDefaultObject))
32   Вызывает UDebugDrawService::Unregister(CanvasDebugDrawDelegateHandle)
35 Вызывает Super::OnUnregister()
```

<a id="sym-745571"></a>

## USmartObjectDebugRenderingComponent::CreateDebugSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDebugRenderingComponent.cpp, строка 38 · function

```
FDebugRenderSceneProxy * USmartObjectDebugRenderingComponent::CreateDebugSceneProxy()
```

AST · строки 38–43

```
40 Объявляет — FSmartObjectDebugSceneProxy* DebugProxy = new FSmartObjectDebugSceneProxy(*this, FDebugRenderSceneProxy::WireMesh, *ViewFlagName);
41 Вызывает DebugDraw(DebugProxy)
42 Возвращает DebugProxy
```

<a id="sym-745572"></a>

## FSmartObjectDebugSceneProxy::FSmartObjectDebugSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDebugSceneProxy.cpp, строка 7 · function

```
FSmartObjectDebugSceneProxy::FSmartObjectDebugSceneProxy(const UPrimitiveComponent & InComponent,const EDrawType InDrawType,const TCHAR * InViewFlagName)
```

AST · строки 7–13

```
8 Инициализирует — : FDebugRenderSceneProxy(&InComponent)
10 Записывает в DrawType значение InDrawType
11 Записывает в ViewFlagName значение InViewFlagName
12 Записывает в ViewFlagIndex значение uint32(FEngineShowFlags::FindIndexByName(*ViewFlagName))
```

<a id="sym-745573"></a>

## FSmartObjectDebugSceneProxy::GetViewRelevance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDebugSceneProxy.cpp, строка 15 · function

```
FPrimitiveViewRelevance FSmartObjectDebugSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 15–22

```
17 Объявляет — FPrimitiveViewRelevance Result;
18 Записывает в Result.bDrawRelevance значение IsShown(View) && (ViewFlagIndex == INDEX_NONE || View->Family->EngineShowFlags.GetSingleFlag(ViewFlagIndex))
19 Записывает в Result.bDynamicRelevance значение true
20 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = true
21 Возвращает Result
```

<a id="sym-745574"></a>

## FSmartObjectDebugSceneProxy::GetMemoryFootprint

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDebugSceneProxy.cpp, строка 24 · function

```
uint32 FSmartObjectDebugSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 24–27

```
26 Возвращает sizeof(*this) + FDebugRenderSceneProxy::GetAllocatedSize()
```

<a id="sym-745575"></a>

## FSmartObjectDefinitionDataHandle::Invalid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 53 · prototype

```
const FSmartObjectDefinitionDataHandle FSmartObjectDefinitionDataHandle::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-745576"></a>

## FSmartObjectDefinitionDataHandle::Root

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 54 · prototype

```
const FSmartObjectDefinitionDataHandle FSmartObjectDefinitionDataHandle::Root(RootIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-745577"></a>

## FSmartObjectDefinitionDataHandle::Parameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 55 · prototype

```
const FSmartObjectDefinitionDataHandle FSmartObjectDefinitionDataHandle::Parameters(ParametersIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-745578"></a>

## USmartObjectDefinition::USmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 58 · function

```
USmartObjectDefinition::USmartObjectDefinition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–65

```
58 Инициализирует — : UDataAsset(ObjectInitializer)
60 Записывает в UserTagsFilteringPolicy значение GetDefault<USmartObjectSettings>()->DefaultUserTagsFilteringPolicy
61 Записывает в ActivityTagsMergingPolicy значение GetDefault<USmartObjectSettings>()->DefaultActivityTagsMergingPolicy
62 Записывает в WorldConditionSchemaClass значение GetDefault<USmartObjectSettings>()->DefaultWorldConditionSchemaClass
64 Вызывает BindingCollection.SetBindingsOwner(this)
```

<a id="sym-745579"></a>

## USmartObjectDefinition::PostDuplicate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 67 · function

```
void USmartObjectDefinition::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 67–71

```
69 Вызывает BindingCollection.SetBindingsOwner(this)
70 Вызывает Super::PostDuplicate(DuplicateMode)
```

<a id="sym-745580"></a>

## USmartObjectDefinition::IsDataValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 74 · function

```
EDataValidationResult USmartObjectDefinition::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 74–89

```
76 Объявляет — const EDataValidationResult Result = Super::IsDataValid(Context);
78 Объявляет — TArray<TPair<EMessageSeverity::Type, FText>> ValidationMessages;
79 Вызывает Validate(&ValidationMessages)
81 Объявляет — bool bAtLeastOneError = false;
82 Перебор — for (const TPair<EMessageSeverity::Type, FText>& MessagePair : ValidationMessages)
84   Вызывает Context.AddMessage(this, MessagePair.Key, MessagePair.Value)
85   Обновляет bAtLeastOneError операцией |= с MessagePair.Key == EMessageSeverity::Error
88 Возвращает CombineDataValidationResults(Result, bAtLeastOneError ? EDataValidationResult::Invalid : EDataValidationResult::Valid)
```

<a id="sym-745581"></a>

## USmartObjectDefinition::GetPreviewValidationFilterClass

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 91 · function

```
TSubclassOf<USmartObjectSlotValidationFilter> USmartObjectDefinition::GetPreviewValidationFilterClass() const
```

AST · строки 91–129

```
93 Если (PreviewData.UserActorClass.IsValid())
95   Если (const UClass* UserActorClass = PreviewData.UserActorClass.Get())
98     Если (const UBlueprintGeneratedClass* UserBlueprintClass = Cast<UBlueprintGeneratedClass>(UserActorClass))
100       Объявляет — const TArray<USCS_Node*>& Nodes = UserBlueprintClass->SimpleConstructionScript->GetAllNodes();
101       Перебор — for (USCS_Node* Node : Nodes)
103         Объявляет — UActorComponent* Component = Node->GetActualComponentTemplate(const_cast<UBlueprintGeneratedClass*>(UserBlueprintClass));
104         Если (const USmartObjectUserComponent* UserComponent = Cast<USmartObjectUserComponent>(Component))
106           Возвращает UserComponent->GetValidationFilter()
112     Если (const AActor* UserActor = Cast<AActor>(UserActorClass->GetDefaultObject()))
114       Если (const USmartObjectUserComponent* UserComponent = UserActor->GetComponentByClass<USmartObjectUserComponent>())
116         Возвращает UserComponent->GetValidationFilter()
120   Возвращает nullptr
123 Если (PreviewData.UserValidationFilterClass.IsValid())
125   Возвращает PreviewData.UserValidationFilterClass.Get()
128 Возвращает nullptr
```

<a id="sym-745582"></a>

## USmartObjectDefinition::Validate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 133 · function

```
bool USmartObjectDefinition::Validate(TArray<TPair<EMessageSeverity::Type,FText>> * ErrorsToReport) const
```

AST · строки 133–228

```
135 Записывает в bValid значение false
137 Ветка препроцессора — #if WITH_EDITOR
139   Объявляет — const UPropertyBag* ParametersScriptStruct = Parameters.GetPropertyBagStruct();
140   Если (ErrorsToReport && ParametersScriptStruct != nullptr)
142     Объявляет — TArray<FName> BoundParameters;
143     Объявляет — const FPropertyBindingBindableStructDescriptor* Descriptor = BindingCollection.GetBindableStructDescriptorFromHandle(FConstStructView::Make(FSmartObjectDefinitionDataHandle::Parameters));
144     Вызывает BindingCollection.ForEachBinding([&BoundParameters, StructID = Descriptor->ID](const FPropertyBindingBinding& Binding) { if (!Binding.GetSourcePath().IsPathEmpty() && Binding.GetSourcePath().GetStructID() == StructID) { // We only need at least one binding in the first segment to consider the parameters bound BoundParameters.AddUnique(Binding.GetSourcePath().GetSegments()[0].GetName()); } })
154     Объявляет — TArray<FText> UnboundParameterNames;
155     Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : ParametersScriptStruct->GetPropertyDescs())
157       Если (BoundParameters.Find(PropertyDesc.Name) == INDEX_NONE)
159         Вызывает UnboundParameterNames.Add(FText::FromName(PropertyDesc.Name))
163     Если (!UnboundParameterNames.IsEmpty())
165       Вызывает ErrorsToReport->Emplace(EMessageSeverity::Warning , FText::Format(LOCTEXT("UnboundParametersWarning", "The following parameters are not bound and could be removed: {0}") , FText::Join(LOCTEXT("Separator", ", "), UnboundParameterNames)))
173 Объявляет — int32 NullEntryIndex;
174 Если (DefaultBehaviorDefinitions.Find(nullptr, NullEntryIndex))
176   Если (ErrorsToReport)
178     Вызывает ErrorsToReport->Emplace(EMessageSeverity::Error , FText::Format(LOCTEXT("NullDefaultBehaviorEntryError", "Null entry found at index {0} in default behavior definition list"), NullEntryIndex))
181   Иначе
183     Возвращает false
188 Цикл — for (int i = 0; i < Slots.Num(); ++i)
190   Объявляет — const FSmartObjectSlotDefinition& Slot = Slots[i];
191   Если (Slot.BehaviorDefinitions.Find(nullptr, NullEntryIndex))
193     Если (ErrorsToReport)
195       Вызывает ErrorsToReport->Emplace(EMessageSeverity::Error , FText::Format(LOCTEXT("NullSlotBehaviorEntryError", "Null entry found at index {0} in default behavior definition list"), NullEntryIndex))
198     Иначе
200       Возвращает false
206 Если (DefaultBehaviorDefinitions.Num() == 0)
208   Цикл — for (int i = 0; i < Slots.Num(); ++i)
210     Объявляет — const FSmartObjectSlotDefinition& Slot = Slots[i];
211     Если (Slot.BehaviorDefinitions.Num() == 0)
213       Если (ErrorsToReport)
215         Вызывает ErrorsToReport->Emplace(EMessageSeverity::Error , FText::Format(LOCTEXT("MissingSlotBehaviorError", "Slot at index {0} needs to provide a behavior definition since there is no default one in the SmartObject definition"), i))
218       Иначе
220         Возвращает false
226 Записывает в bValid значение ErrorsToReport == nullptr || ErrorsToReport->IsEmpty()
227 Возвращает bValid.GetValue()
```

<a id="sym-745583"></a>

## USmartObjectDefinition::Validate::__anon2baac7f10102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 145 · function

```
USmartObjectDefinition::Validate::__anon2baac7f10102(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 145–152

```
144 Захват лямбды — [&BoundParameters, StructID = Descriptor->ID]
146 Если (!Binding.GetSourcePath().IsPathEmpty() && Binding.GetSourcePath().GetStructID() == StructID)
150   Вызывает BoundParameters.AddUnique(Binding.GetSourcePath().GetSegments()[0].GetName())
```

<a id="sym-745584"></a>

## USmartObjectDefinition::GetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 230 · function

```
FBox USmartObjectDefinition::GetBounds() const
```

AST · строки 230–239

```
232 Объявляет — FBox BoundingBox(ForceInitToZero);
233 Перебор — for (const FSmartObjectSlotDefinition& Slot : GetSlots())
235   Обновляет BoundingBox операцией += с FVector(Slot.Offset) + UE::SmartObject::DefaultSlotSize
236   Обновляет BoundingBox операцией += с FVector(Slot.Offset) - UE::SmartObject::DefaultSlotSize
238 Возвращает BoundingBox
```

<a id="sym-745585"></a>

## USmartObjectDefinition::GetSlotActivityTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 241 · function

```
void USmartObjectDefinition::GetSlotActivityTags(const int32 SlotIndex,FGameplayTagContainer & OutActivityTags) const
```

AST · строки 241–247

```
243 Если (ensureMsgf(Slots.IsValidIndex(SlotIndex), TEXT("Requesting activity tags for an out of range slot index: %s"), *LexToString(SlotIndex)))
245   Вызывает GetSlotActivityTags(Slots[SlotIndex], OutActivityTags)
```

<a id="sym-745586"></a>

## USmartObjectDefinition::GetSlotActivityTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 249 · function

```
void USmartObjectDefinition::GetSlotActivityTags(const FSmartObjectSlotDefinition & SlotDefinition,FGameplayTagContainer & OutActivityTags) const
```

AST · строки 249–261

```
251 Записывает в OutActivityTags значение ActivityTags
253 Если (ActivityTagsMergingPolicy == ESmartObjectTagMergingPolicy::Combine)
255   Вызывает OutActivityTags.AppendTags(SlotDefinition.ActivityTags)
257 Иначе
257   Если (ActivityTagsMergingPolicy == ESmartObjectTagMergingPolicy::Override && !SlotDefinition.ActivityTags.IsEmpty())
259     Записывает в OutActivityTags значение SlotDefinition.ActivityTags
```

<a id="sym-745587"></a>

## USmartObjectDefinition::GetSlotWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 263 · function

```
FTransform USmartObjectDefinition::GetSlotWorldTransform(const int32 SlotIndex,const FTransform & OwnerTransform) const
```

AST · строки 263–271

```
265 Если (ensureMsgf(Slots.IsValidIndex(SlotIndex), TEXT("Requesting slot transform for an out of range index: %s"), *LexToString(SlotIndex)))
267   Объявляет — const FSmartObjectSlotDefinition& Slot = Slots[SlotIndex];
268   Возвращает FTransform(FRotator(Slot.Rotation), FVector(Slot.Offset)) * OwnerTransform
270 Возвращает OwnerTransform
```

<a id="sym-745588"></a>

## USmartObjectDefinition::GetBehaviorDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 273 · function

```
const USmartObjectBehaviorDefinition * USmartObjectDefinition::GetBehaviorDefinition(const int32 SlotIndex,const TSubclassOf<USmartObjectBehaviorDefinition> & DefinitionClass) const
```

AST · строки 273–288

```
276 Объявляет — const USmartObjectBehaviorDefinition* Definition = nullptr;
277 Если (Slots.IsValidIndex(SlotIndex))
279   Записывает в Definition значение GetBehaviorDefinitionByType(Slots[SlotIndex].BehaviorDefinitions, DefinitionClass)
282 Если (Definition == nullptr)
284   Записывает в Definition значение GetBehaviorDefinitionByType(DefaultBehaviorDefinitions, DefinitionClass)
287 Возвращает Definition
```

<a id="sym-745589"></a>

## USmartObjectDefinition::GetBehaviorDefinitionByType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 291 · function

```
const USmartObjectBehaviorDefinition * USmartObjectDefinition::GetBehaviorDefinitionByType(const TArray<USmartObjectBehaviorDefinition * > & BehaviorDefinitions,const TSubclassOf<USmartObjectBehaviorDefinition> & DefinitionClass)
```

AST · строки 291–300

```
294 Объявляет — USmartObjectBehaviorDefinition* const* BehaviorDefinition = BehaviorDefinitions.FindByPredicate([&DefinitionClass](const USmartObjectBehaviorDefinition* SlotBehaviorDefinition) { return SlotBehaviorDefinition != nullptr && SlotBehaviorDefinition->GetClass()->IsChildOf(*DefinitionClass); });
299 Возвращает BehaviorDefinition != nullptr ? *BehaviorDefinition : nullptr
```

<a id="sym-745590"></a>

## USmartObjectDefinition::GetBehaviorDefinitionByType::__anon2baac7f10202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 295 · function

```
USmartObjectDefinition::GetBehaviorDefinitionByType::__anon2baac7f10202(const USmartObjectBehaviorDefinition* SlotBehaviorDefinition)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&DefinitionClass]
296 Возвращает SlotBehaviorDefinition != nullptr && SlotBehaviorDefinition->GetClass()->IsChildOf(*DefinitionClass)
```

<a id="sym-745591"></a>

## USmartObjectDefinition::FindSlotByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 303 · function

```
int32 USmartObjectDefinition::FindSlotByID(const FGuid ID) const
```

AST · строки 303–307

```
305 Объявляет — const int32 Slot = Slots.IndexOfByPredicate([&ID](const FSmartObjectSlotDefinition& Slot) { return Slot.ID == ID; });
306 Возвращает Slot
```

<a id="sym-745592"></a>

## USmartObjectDefinition::FindSlotByID::__anon2baac7f10302

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 305 · function

```
USmartObjectDefinition::FindSlotByID::__anon2baac7f10302(const FSmartObjectSlotDefinition& Slot)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [&ID]
305 Возвращает Slot.ID == ID
```

<a id="sym-745593"></a>

## USmartObjectDefinition::FindSlotAndDefinitionDataIndexByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 309 · function

```
bool USmartObjectDefinition::FindSlotAndDefinitionDataIndexByID(const FGuid ID,int32 & OutSlotIndex,int32 & OutDefinitionDataIndex) const
```

AST · строки 309–337

```
311 Записывает в OutSlotIndex значение INDEX_NONE
312 Записывает в OutDefinitionDataIndex значение INDEX_NONE
315 Перебор — for (TConstEnumerateRef<const FSmartObjectSlotDefinition> SlotDefinition : EnumerateRange(Slots))
317   Если (SlotDefinition->ID == ID)
319     Записывает в OutSlotIndex значение SlotDefinition.GetIndex()
320     Возвращает true
324   Объявляет — const int32 DefinitionDataIndex = SlotDefinition->DefinitionData.IndexOfByPredicate([&ID](const FSmartObjectDefinitionDataProxy& DataProxy) { return DataProxy.ID == ID; });
328   Если (DefinitionDataIndex != INDEX_NONE)
330     Записывает в OutSlotIndex значение SlotDefinition.GetIndex()
331     Записывает в OutDefinitionDataIndex значение DefinitionDataIndex
332     Возвращает true
336 Возвращает false
```

<a id="sym-745594"></a>

## USmartObjectDefinition::FindSlotAndDefinitionDataIndexByID::__anon2baac7f10402

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 325 · function

```
USmartObjectDefinition::FindSlotAndDefinitionDataIndexByID::__anon2baac7f10402(const FSmartObjectDefinitionDataProxy& DataProxy)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [&ID]
326 Возвращает DataProxy.ID == ID
```

<a id="sym-745595"></a>

## USmartObjectDefinition::GetAssetRegistryTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 339 · function

```
void USmartObjectDefinition::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 339–344

```
341 Вызывает Super::GetAssetRegistryTags(Context)
343 Операция — (void)UE::SmartObject::Delegates::OnGetAssetRegistryTags.ExecuteIfBound(*this, Context)
```

<a id="sym-745596"></a>

## USmartObjectDefinition::PostEditChangeChainProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 346 · function

```
void USmartObjectDefinition::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 346–435

```
348 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
350 Объявляет — const FSmartObjectEditPropertyPath ChangePropertyPath(PropertyChangedEvent);
352 Объявляет — static const FSmartObjectEditPropertyPath ParametersPath(USmartObjectDefinition::StaticClass(), TEXT("Parameters"));
353 Объявляет — static const FSmartObjectEditPropertyPath SlotsPath(USmartObjectDefinition::StaticClass(), TEXT("Slots"));
354 Объявляет — static const FSmartObjectEditPropertyPath WorldConditionSchemaClassPath(USmartObjectDefinition::StaticClass(), TEXT("WorldConditionSchemaClass"));
355 Объявляет — static const FSmartObjectEditPropertyPath SlotsDefinitionDataPath(USmartObjectDefinition::StaticClass(), TEXT("Slots.DefinitionData"));
358 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd || PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
361   Если (ChangePropertyPath.IsPathExact(SlotsPath))
363     Объявляет — const int32 SlotIndex = ChangePropertyPath.GetPropertyArrayIndex(SlotsPath);
364     Если (Slots.IsValidIndex(SlotIndex))
366       Объявляет — FSmartObjectSlotDefinition& SlotDefinition = Slots[SlotIndex];
367       Записывает в SlotDefinition.ID значение FGuid::NewGuid()
368       Вызывает SlotDefinition.SelectionPreconditions.SetSchemaClass(WorldConditionSchemaClass)
371       Перебор — for (FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
373         Записывает в DataProxy.ID значение FGuid::NewGuid()
377       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
379         Операция — (void)UE::SmartObject::Delegates::OnSlotDefinitionCreated.ExecuteIfBound(*this, Slots[SlotIndex])
384   Если (ChangePropertyPath.IsPathExact(SlotsDefinitionDataPath))
386     Объявляет — const int32 SlotIndex = ChangePropertyPath.GetPropertyArrayIndex(SlotsPath);
387     Если (Slots.IsValidIndex(SlotIndex))
389       Объявляет — FSmartObjectSlotDefinition& SlotDefinition = Slots[SlotIndex];
390       Объявляет — const int32 DataIndex = ChangePropertyPath.GetPropertyArrayIndex(SlotsDefinitionDataPath);
391       Если (SlotDefinition.DefinitionData.IsValidIndex(DataIndex))
393         Объявляет — FSmartObjectDefinitionDataProxy& DataProxy = SlotDefinition.DefinitionData[DataIndex];
394         Записывает в DataProxy.ID значение FGuid::NewGuid()
402 Вызывает UpdateBindingPaths()
403 Объявляет — bool bParametersUpdateRequired = false;
406 Если (ChangePropertyPath.ContainsPath(ParametersPath))
408   Записывает в bParametersUpdateRequired значение true
409   Вызывает UE::SmartObject::Delegates::OnParametersChanged.Broadcast(*this)
413 Если (ChangePropertyPath.ContainsPath(SlotsPath))
415   Вызывает UpdateSlotReferences()
419 Если (ChangePropertyPath.IsPathExact(WorldConditionSchemaClassPath))
421   Перебор — for (FSmartObjectSlotDefinition& Slot : Slots)
423     Вызывает Slot.SelectionPreconditions.SetSchemaClass(WorldConditionSchemaClass)
424     Вызывает Slot.SelectionPreconditions.Initialize(this)
428 Вызывает UpdatePropertyBindings()
429 Если (bParametersUpdateRequired)
431   Вызывает ApplyParameters()
434 Вызывает Validate()
```

<a id="sym-745597"></a>

## USmartObjectDefinition::GetPreloadDependencies

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 437 · function

```
void USmartObjectDefinition::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 437–451

```
439 Вызывает Super::GetPreloadDependencies(OutDeps)
441 Перебор — for (FSmartObjectSlotDefinition& Slot : Slots)
443   Перебор — for (USmartObjectBehaviorDefinition* BehaviorDefinition : Slot.BehaviorDefinitions)
445     Если (BehaviorDefinition)
447       Вызывает OutDeps.Add(BehaviorDefinition)
```

<a id="sym-745598"></a>

## USmartObjectDefinition::PreSave

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 453 · function

```
void USmartObjectDefinition::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 453–475

```
455 Перебор — for (FSmartObjectSlotDefinition& Slot : Slots)
457   Вызывает Slot.SelectionPreconditions.Initialize(this)
460 Вызывает UpdateSlotReferences()
461 Вызывает Super::PreSave(SaveContext)
466 Если (!IsRunningCookCommandlet())
468   Вызывает UpdatePropertyBindings()
473 Вызывает Variations.Reset()
474 Вызывает UE::SmartObject::Delegates::OnSavingDefinition.Broadcast(*this)
```

<a id="sym-745599"></a>

## USmartObjectDefinition::CollectSaveOverrides

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 477 · function

```
void USmartObjectDefinition::CollectSaveOverrides(FObjectCollectSaveOverridesContext SaveContext)
```

AST · строки 477–505

```
479 Вызывает Super::CollectSaveOverrides(SaveContext)
481 Если (SaveContext.IsCooking() && SaveContext.GetTargetPlatform()->IsClientOnly() && GetDefault<USmartObjectSettings>()->bShouldExcludePreConditionsOnDedicatedClient && !HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
486   Объявляет — FObjectSaveOverride ObjSaveOverride;
489   Объявляет — FProperty* OverrideProperty = FindFProperty<FProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(USmartObjectDefinition, Preconditions));
490   Вызывает check(OverrideProperty)
491   Объявляет — FPropertySaveOverride PropOverride;
492   Записывает в PropOverride.PropertyPath значение FFieldPath(OverrideProperty)
493   Записывает в PropOverride.bMarkTransient значение true
495   Вызывает ObjSaveOverride.PropOverrides.Add(PropOverride)
498   Записывает в OverrideProperty значение FindFProperty<FProperty>(FSmartObjectSlotDefinition::StaticStruct(), GET_MEMBER_NAME_CHECKED(FSmartObjectSlotDefinition, SelectionPreconditions))
499   Вызывает check(OverrideProperty)
500   Записывает в PropOverride.PropertyPath значение FFieldPath(OverrideProperty)
501   Вызывает ObjSaveOverride.PropOverrides.Add(PropOverride)
503   Вызывает SaveContext.AddSaveOverride(this, ObjSaveOverride)
```

<a id="sym-745600"></a>

## USmartObjectDefinition::UpdateSlotReferences

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 507 · function

```
void USmartObjectDefinition::UpdateSlotReferences()
```

AST · строки 507–534

```
509 Перебор — for (FSmartObjectSlotDefinition& Slot : Slots)
511   Перебор — for (FSmartObjectDefinitionDataProxy& DataProxy : Slot.DefinitionData)
513     Если (!DataProxy.Data.IsValid())
515       Переходит к следующей итерации — continue;
517     Объявляет — const UScriptStruct* ScriptStruct = DataProxy.Data.GetScriptStruct();
518     Объявляет — uint8* Memory = DataProxy.Data.GetMutableMemory();
520     Цикл — for (TFieldIterator<FProperty> It(ScriptStruct); It; ++It)
522       Если (const FStructProperty* StructProp = CastField<FStructProperty>(*It))
524         Если (StructProp->Struct == TBaseStructure<FSmartObjectSlotReference>::Get())
526           Объявляет — FSmartObjectSlotReference& Ref = *StructProp->ContainerPtrToValuePtr<FSmartObjectSlotReference>(Memory);
527           Объявляет — const int32 Index = FindSlotByID(Ref.GetSlotID());
528           Вызывает Ref.SetIndex(Index)
```

<a id="sym-745601"></a>

## USmartObjectDefinition::UpdateBindingPaths

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 536 · function

```
void USmartObjectDefinition::UpdateBindingPaths()
```

AST · строки 536–543

```
538 Вызывает BindingCollection.RemoveBindings([this](FPropertyBindingBinding& Binding) { return !UpdateAndValidatePath(Binding.GetMutableTargetPath()) || !UpdateAndValidatePath(Binding.GetMutableSourcePath()); })
```

<a id="sym-745602"></a>

## USmartObjectDefinition::UpdateBindingPaths::__anon2baac7f10502

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 539 · function

```
USmartObjectDefinition::UpdateBindingPaths::__anon2baac7f10502(FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 539–542

```
538 Захват лямбды — [this]
540 Возвращает !UpdateAndValidatePath(Binding.GetMutableTargetPath()) || !UpdateAndValidatePath(Binding.GetMutableSourcePath())
```

<a id="sym-745603"></a>

## USmartObjectDefinition::UpdateAndValidatePath

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 545 · function

```
bool USmartObjectDefinition::UpdateAndValidatePath(FPropertyBindingPath & Path) const
```

AST · строки 545–557

```
547 Объявляет — FPropertyBindingDataView DataView;
548 Если (!GetBindingDataViewByID(Path.GetStructID(), DataView))
550   Возвращает false
552 Если (!Path.UpdateSegmentsFromValue(DataView))
554   Возвращает false
556 Возвращает true
```

<a id="sym-745604"></a>

## USmartObjectDefinition::PostInitProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 560 · function

```
void USmartObjectDefinition::PostInitProperties()
```

AST · строки 560–567

```
562 Вызывает Super::PostInitProperties()
564 Ветка препроцессора — #if WITH_EDITOR
565   Вызывает EnsureValidGuids()
```

<a id="sym-745605"></a>

## USmartObjectDefinition::Serialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 569 · function

```
void USmartObjectDefinition::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 569–628

```
571 Ветка препроцессора — #if WITH_EDITORONLY_DATA
574   Объявляет — FSmartObjectBindingCollection CollectionToRestore;
575   Если (Ar.IsSaving() && Ar.IsCooking() && (Ar.CookingTarget()->IsClientOnly() || Ar.CookingTarget()->IsServerOnly()))
580     Объявляет — const bool bClientOnly = Ar.CookingTarget()->IsClientOnly();
581     Объявляет — const bool bServerOnly = Ar.CookingTarget()->IsServerOnly();
582     Объявляет — TArray<const UClass*> FilteredClasses;
583     Вызывает BindingCollection.RemoveBindings( [&Collection = BindingCollection, &CollectionToRestore, &FilteredClasses, bClientOnly, bServerOnly](const FPropertyBindingBinding& Binding) { for (const FPropertyBindingPathSegment& Segment : Binding.GetTargetPath().GetSegments()) { if (const UClass* Class = Cast<const UClass>(Segment.GetInstanceStruct())) { if (FilteredClasses.Contains(Class)) { return true; } const UObject* CDO = GetDefault<UObject>(const_cast<UClass*>(Class)); if ((bClientOnly && !CDO->NeedsLoadForClient()) || (bServerOnly && !CDO->NeedsLoadForServer())) { if (CollectionToRestore.GetNumBindings() == 0) { CollectionToRestore = Collection; } FilteredClasses.Add(Class); return true; } } } return false; })
612     Если (CollectionToRestore.GetNumBindings())
614       Вызывает UpdatePropertyBindings()
617   Операция — ON_SCOPE_EXIT { if (CollectionToRestore.GetNumBindings()) { BindingCollection = MoveTemp(CollectionToRestore); UpdatePropertyBindings(); } }
627 Вызывает Super::Serialize(Ar)
```

<a id="sym-745606"></a>

## USmartObjectDefinition::Serialize::__anon2baac7f10602

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 585 · function

```
USmartObjectDefinition::Serialize::__anon2baac7f10602(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 585–610

```
584 Захват лямбды — [&Collection = BindingCollection, &CollectionToRestore, &FilteredClasses, bClientOnly, bServerOnly]
586 Перебор — for (const FPropertyBindingPathSegment& Segment : Binding.GetTargetPath().GetSegments())
588   Если (const UClass* Class = Cast<const UClass>(Segment.GetInstanceStruct()))
590     Если (FilteredClasses.Contains(Class))
592       Возвращает true
595     Объявляет — const UObject* CDO = GetDefault<UObject>(const_cast<UClass*>(Class));
596     Если ((bClientOnly && !CDO->NeedsLoadForClient()) || (bServerOnly && !CDO->NeedsLoadForServer()))
599       Если (CollectionToRestore.GetNumBindings() == 0)
601         Записывает в CollectionToRestore значение Collection
603       Вызывает FilteredClasses.Add(Class)
604       Возвращает true
609 Возвращает false
```

<a id="sym-745607"></a>

## USmartObjectDefinition::PostLoad

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 630 · function

```
void USmartObjectDefinition::PostLoad()
```

AST с фрагментами · строки 630–779

```
632 Вызывает Super::PostLoad()
635 Если (!WorldConditionSchemaClass)
637   Записывает в WorldConditionSchemaClass значение GetDefault<USmartObjectSettings>()->DefaultWorldConditionSchemaClass
640 Если (Preconditions.GetSchemaClass().Get() != nullptr)
642   Вызывает Preconditions.GetSchemaClass()->ConditionalPostLoad()
644 Иначе
646   Вызывает Preconditions.SetSchemaClass(WorldConditionSchemaClass)
649 Ветка препроцессора — #if WITH_EDITOR
650   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!ObjectTagFilter.IsEmpty())
653   Объявляет — FWorldCondition_SmartObjectActorTagQuery NewActorTagQueryCondition;
654   Записывает в NewActorTagQueryCondition.TagQuery значение ObjectTagFilter
655   Вызывает Preconditions.AddCondition(FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(NewActorTagQueryCondition)))
656   Вызывает ObjectTagFilter.Clear()
657   Вызывает UE_ASSET_LOG(LogSmartObject, Log, this, TEXT("Deprecated object tag filter has been replaced by a %s precondition to validate tags on the smart object actor." " If the intent was to validate against instance runtime tags then the condition should be replaced by %s."), *FWorldCondition_SmartObjectActorTagQuery::StaticStruct()->GetName(), *FSmartObjectWorldConditionObjectTagQuery::StaticStruct()->GetName())
663   Если (PreviewClass_DEPRECATED.IsValid())
665     Записывает в PreviewData.ObjectActorClass значение PreviewClass_DEPRECATED
666     Вызывает PreviewClass_DEPRECATED.Reset()
668   Если (PreviewMeshPath_DEPRECATED.IsValid())
670     Записывает в PreviewData.ObjectMeshPath значение PreviewMeshPath_DEPRECATED
671     Вызывает PreviewMeshPath_DEPRECATED.Reset()
674   Перебор — for (TEnumerateRef<FSmartObjectSlotDefinition> Slot : EnumerateRange(Slots))
676     Если (Slot->Data_DEPRECATED.Num() > 0)
678       Вызывает Slot->DefinitionData.Reserve(Slot->Data_DEPRECATED.Num())
680       Перебор — for (TEnumerateRef<const FInstancedStruct> Data : EnumerateRange(Slot->Data_DEPRECATED))
682         Объявляет — FSmartObjectDefinitionDataProxy& DataProxy = Slot->DefinitionData.AddDefaulted_GetRef();
683         Вызывает DataProxy.Data.InitializeAsScriptStruct(Data->GetScriptStruct(), Data->GetMemory())
685         Объявляет — static FName DataProxyName(TEXT("DataProxy"));
686         Объявляет — const uint32 Hashes[] = { GetTypeHash(DataProxyName), GetTypeHash(Slot.GetIndex()), GetTypeHash(Data.GetIndex()) };
691         Объявляет — const uint64 Hash = CityHash64((const char*)Hashes, sizeof Hashes);
692         Записывает в DataProxy.ID значение FGuid::NewDeterministicGuid(GetPathName(), Hash)
694       Вызывает Slot->Data_DEPRECATED.Reset()
699   Если (!PropertyBindings_DEPRECATED.IsEmpty())
701     Перебор — for (FSmartObjectDefinitionPropertyBinding& Binding : PropertyBindings_DEPRECATED)
703       Вызывает BindingCollection.AddSmartObjectBinding(MoveTemp(Binding))
705     Вызывает PropertyBindings_DEPRECATED.Empty()
708   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Preload dependencies TArray<UObject*> Dependencies;
712   Вызывает GetPreloadDependencies(Dependencies)
713   Перебор — for (FSmartObjectSlotDefinition& Slot : Slots)
715     Перебор — for (USmartObjectBehaviorDefinition* BehaviorDefinition : Slot.BehaviorDefinitions)
717       Если (BehaviorDefinition)
719         Вызывает BehaviorDefinition->ConditionalPostLoad()
720         Вызывает BehaviorDefinition->GetPreloadDependencies(Dependencies)
724   Перебор — for (UObject* Dependency : Dependencies)
726     Если (Dependency)
728       Вызывает Dependency->ConditionalPostLoad()
732   Вызывает EnsureValidGuids()
735 Вызывает Preconditions.Initialize(this)
737 Перебор — for (FSmartObjectSlotDefinition& Slot : Slots)
739   Ветка препроцессора — #if WITH_EDITOR
741     Если (!Slot.ID.IsValid())
743       Записывает в Slot.ID значение FGuid::NewGuid()
748   Если (Slot.SelectionPreconditions.GetSchemaClass().Get() != nullptr)
750     Вызывает Slot.SelectionPreconditions.GetSchemaClass()->ConditionalPostLoad()
752   Иначе
754     Вызывает Slot.SelectionPreconditions.SetSchemaClass(WorldConditionSchemaClass)
757   Вызывает Slot.SelectionPreconditions.Initialize(this)
760 Ветка препроцессора — #if WITH_EDITOR
761   Вызывает UpdateBindingPaths()
762   Вызывает UpdatePropertyBindings()
763   Вызывает UpdateSlotReferences()
764   Вызывает ApplyParameters()
765   Ветка препроцессора — #else
767     Если (Parameters.GetPropertyBagStruct())
769       Объявляет — FPropertyBindingBindableStructDescriptor* Descriptor = BindingCollection.GetMutableBindableStructDescriptorFromHandle(FSmartObjectDefinitionDataHandle::Parameters);
770       Если (ensureMsgf(Descriptor, TEXT("The binding collection is expected to contain a bindable struct descriptor for the parameters")) && Descriptor->Struct == nullptr)
773         Записывает в Descriptor->Struct значение Parameters.GetPropertyBagStruct()
778 Вызывает Validate()
```

<a id="sym-745608"></a>

## USmartObjectDefinition::GetVariationParametersHash

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 781 · function

```
uint64 USmartObjectDefinition::GetVariationParametersHash(const FInstancedPropertyBag & Parameters)
```

AST · строки 781–794

```
783 Если (UPropertyBag* ParametersBag = const_cast<UPropertyBag*>(Parameters.GetPropertyBagStruct()))
785   Объявляет — TArray<uint8> Data;
786   Объявляет — FMemoryWriter Writer(Data);
787   Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/true);
788   Вызывает ParametersBag->SerializeItem(WriterProxy, const_cast<uint8*>(Parameters.GetValue().GetMemory()), /* Defaults */ nullptr)
790   Возвращает CityHash64(reinterpret_cast<const char*>(Data.GetData()), Data.Num())
793 Возвращает 0
```

<a id="sym-745609"></a>

## USmartObjectDefinition::GetAssetVariation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 796 · function

```
USmartObjectDefinition * USmartObjectDefinition::GetAssetVariation(const FInstancedPropertyBag & VariationParameters,UWorld * World)
```

AST · строки 796–870

```
798 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("%hs %s"), __FUNCTION__, *GetFullNameSafe(this))
801 Если (!VariationParameters.IsValid())
803   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("%hs: no parameters -> returning base asset"), __FUNCTION__)
804   Возвращает this
808 Цикл — for (auto It = Variations.CreateIterator(); It; ++It)
810   Если (!It->DefinitionAsset.IsValid())
812     Вызывает It.RemoveCurrentSwap()
817 Объявляет — UPropertyBag* VariationParametersBag = const_cast<UPropertyBag*>(VariationParameters.GetPropertyBagStruct());
818 Если (!VariationParametersBag || VariationParametersBag != Parameters.GetPropertyBagStruct())
820   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("%hs %s: Expecting matching variation parameters."), __FUNCTION__, *GetFullNameSafe(this))
821   Возвращает nullptr
825 Объявляет — const uint64 VariationParametersHash = GetVariationParametersHash(VariationParameters);
827 Объявляет — const FSmartObjectDefinitionAssetVariation* ExistingVariation = Variations.FindByPredicate([VariationParametersHash, World](const FSmartObjectDefinitionAssetVariation& Variation) { // DefinitionAsset has been validated above in the 'Remove unused variations' section return Variation.ParametersHash == VariationParametersHash && Variation.DefinitionAsset->GetOuter() == World; });
832 Если (ExistingVariation)
834   Возвращает ExistingVariation->DefinitionAsset.Get()
838 Объявляет — const FName UniqueName = MakeUniqueObjectName( GetTransientPackage(), USmartObjectDefinition::StaticClass(), FName(FString::Printf(TEXT("%s_Var%llx"), *GetNameSafe(this), VariationParametersHash)) );
846 Объявляет — USmartObjectDefinition* AssetVariation = DuplicateObject(this, World, UniqueName);
847 Вызывает check(AssetVariation)
848 Вызывает AssetVariation->SetFlags(RF_Transient)
851 Вызывает UE_SUPPRESS(LogSmartObject, Verbose, { FString AsText; VariationParametersBag->ExportText(AsText, VariationParameters.GetValue().GetMemory(), /*Defaults*/nullptr, VariationParametersBag, PPF_None, /*ExportRootScope*/nullptr); UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("%hs %s: Assigning parameters: %s."), __FUNCTION__, *GetFullNameSafe(AssetVariation), *AsText); })
858 Записывает в AssetVariation->Parameters значение VariationParameters
860 Ветка препроцессора — #if WITH_EDITOR
861   Вызывает AssetVariation->UpdatePropertyBindings()
864 Вызывает AssetVariation->ApplyParameters()
867 Вызывает Variations.Emplace(AssetVariation, VariationParametersHash)
869 Возвращает AssetVariation
```

<a id="sym-745610"></a>

## USmartObjectDefinition::GetAssetVariation::__anon2baac7f10702

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 828 · function

```
USmartObjectDefinition::GetAssetVariation::__anon2baac7f10702(const FSmartObjectDefinitionAssetVariation& Variation)
```

Лямбда AST · строки 828–831

```
827 Захват лямбды — [VariationParametersHash, World]
830 Возвращает Variation.ParametersHash == VariationParametersHash && Variation.DefinitionAsset->GetOuter() == World
```

<a id="sym-745611"></a>

## USmartObjectDefinition::ApplyParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 872 · function

```
void USmartObjectDefinition::ApplyParameters()
```

AST · строки 872–924

```
874 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("%hs %s."), __FUNCTION__, *GetFullNameSafe(this))
876 Если (!BindingCollection.ResolvePaths())
878   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("%hs for '%s' failed: Unable to resolve binding paths") , __FUNCTION__, *GetFullNameSafe(this))
880   Завершает вызов без значения
883 Объявляет — bool bSucceeded = true;
884 Перебор — for (const FPropertyBindingCopyInfoBatch& Batch : BindingCollection.GetCopyBatches())
886   Вызывает ensureMsgf((Batch.BindingsEnd.AsInt32() - Batch.BindingsBegin.AsInt32()) == 1 , TEXT("SmartObject bindings are not currently using batches so we expect one binding per batch, " "if that assumption changed we need to adapt the following code to fetch the TargetView only once per batch"))
890   Вызывает BindingCollection.ForEachBinding(Batch.BindingsBegin, Batch.BindingsEnd ,[this, &Batch, &bSucceeded](const FPropertyBindingBinding& Binding, const int32 /*BindingIndex*/) { const FSmartObjectDefinitionPropertyBinding& SmartObjectBinding = static_cast<const FSmartObjectDefinitionPropertyBinding&>(Binding); FPropertyBindingDataView SourceDataView; if (!GetDataView(SmartObjectBinding.SourceDataHandle, SourceDataView)) { UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Could not find data view for property copy source %s."), *Binding.GetSourcePath().ToString()); bSucceeded = false; return; } FPropertyBindingDataView TargetDataView; if (!GetDataView(SmartObjectBinding.TargetDataHandle, TargetDataView)) { UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Could not find data view for property copy target %s."), *Binding.GetTargetPath().ToString()); bSucceeded = false; return; } for (const FPropertyBindingCopyInfo& Copy : BindingCollection.GetBatchCopies(Batch)) { if (!BindingCollection.CopyProperty(Copy, SourceDataView, TargetDataView)) { UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Could not copy property for binding %s."), *Binding.ToString()); bSucceeded = false; } } })
922 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("%hs for '%s': %s") , __FUNCTION__, *GetFullNameSafe(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
```

<a id="sym-745612"></a>

## USmartObjectDefinition::ApplyParameters::__anon2baac7f10802

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 892 · function

```
USmartObjectDefinition::ApplyParameters::__anon2baac7f10802(const FPropertyBindingBinding& Binding, const int32 )
```

Лямбда AST · строки 892–919

```
891 Захват лямбды — [this, &Batch, &bSucceeded]
893 Объявляет — const FSmartObjectDefinitionPropertyBinding& SmartObjectBinding = static_cast<const FSmartObjectDefinitionPropertyBinding&>(Binding);
895 Объявляет — FPropertyBindingDataView SourceDataView;
896 Если (!GetDataView(SmartObjectBinding.SourceDataHandle, SourceDataView))
898   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Could not find data view for property copy source %s."), *Binding.GetSourcePath().ToString())
899   Записывает в bSucceeded значение false
900   Завершает вызов без значения
903 Объявляет — FPropertyBindingDataView TargetDataView;
904 Если (!GetDataView(SmartObjectBinding.TargetDataHandle, TargetDataView))
906   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Could not find data view for property copy target %s."), *Binding.GetTargetPath().ToString())
907   Записывает в bSucceeded значение false
908   Завершает вызов без значения
911 Перебор — for (const FPropertyBindingCopyInfo& Copy : BindingCollection.GetBatchCopies(Batch))
913   Если (!BindingCollection.CopyProperty(Copy, SourceDataView, TargetDataView))
915     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Could not copy property for binding %s."), *Binding.ToString())
916     Записывает в bSucceeded значение false
```

<a id="sym-745613"></a>

## USmartObjectDefinition::EnsureValidGuids

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 927 · function

```
void USmartObjectDefinition::EnsureValidGuids()
```

AST · строки 927–937

```
929 Если (!RootID.IsValid())
931   Записывает в RootID значение FGuid::NewDeterministicGuid(GetPathName(), FCrc::StrCrc32<TCHAR>(TEXT("RootID")))
933 Если (!ParametersID.IsValid())
935   Записывает в ParametersID значение FGuid::NewDeterministicGuid(GetPathName(), FCrc::StrCrc32<TCHAR>(TEXT("ParametersID")))
```

<a id="sym-745614"></a>

## USmartObjectDefinition::UpdatePropertyBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 939 · function

```
void USmartObjectDefinition::UpdatePropertyBindings()
```

AST · строки 939–1118

```
944 Объявляет — TArray<FSmartObjectDefinitionPropertyBinding> Bindings(BindingCollection.ExtractBindings());
945 Вызывает BindingCollection.Reset()
949 Вызывает BindingCollection.AddBindableStruct({TEXT("Parameters"), Parameters.GetPropertyBagStruct(), ParametersID, FSmartObjectDefinitionDataHandle::Parameters})
950 Вызывает BindingCollection.AddBindableStruct({TEXT("Root"), GetClass(), RootID, FSmartObjectDefinitionDataHandle::Root})
953 Объявляет — int32 SlotIndex = 0;
954 Перебор — for (const FSmartObjectSlotDefinition& Slot : Slots)
956   Вызывает BindingCollection.AddBindableStruct({TEXT("Slot"), FSmartObjectSlotDefinition::StaticStruct(), Slot.ID, FSmartObjectDefinitionDataHandle(SlotIndex)})
959   Объявляет — int32 DataIndex = 0;
960   Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : Slot.DefinitionData)
962     Вызывает BindingCollection.AddBindableStruct({TEXT("DefinitionData"), DataProxy.Data.GetScriptStruct(), DataProxy.ID, FSmartObjectDefinitionDataHandle(SlotIndex, DataIndex)})
963     Операция — DataIndex++
966   Операция — SlotIndex++
972 Перебор — for (FSmartObjectDefinitionPropertyBinding& Binding : Bindings)
975   Если (Binding.TargetPathRetargetingStatus == ESmartObjectPropertyPathRetargetingStatus::RetargetedPath)
977     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("%hs: skipping binding with retargeted path '%s'."), __FUNCTION__, *Binding.ToString())
978     Переходит к следующей итерации — continue;
981   Записывает в Binding.SourceDataHandle значение GetDataHandleByID(Binding.GetSourcePath().GetStructID())
982   Записывает в Binding.TargetDataHandle значение GetDataHandleByID(Binding.GetTargetPath().GetStructID())
984   Объявляет — const FPropertyBindingBindableStructDescriptor* SourceDesc = BindingCollection.GetBindableStructDescriptorFromHandle(FConstStructView::Make(Binding.SourceDataHandle));
985   Объявляет — const FPropertyBindingBindableStructDescriptor* TargetDesc = BindingCollection.GetBindableStructDescriptorFromHandle(FConstStructView::Make(Binding.TargetDataHandle));
988   Если (SourceDesc == nullptr)
990     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("%hs %s: Could not find a struct descriptor for Source '%s'.") , __FUNCTION__, *GetFullNameSafe(this), *Binding.GetSourcePath().ToString())
992     Завершает вызов без значения
996   Если (TargetDesc == nullptr)
998     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("%hs %s: Could not find a struct descriptor for Target '%s'.") , __FUNCTION__, *GetFullNameSafe(this), *Binding.GetTargetPath().ToString())
1000     Завершает вызов без значения
1003   Если (!ensureMsgf(Binding.GetTargetPath().GetStructID() == TargetDesc->ID, TEXT("StructID of the Target struct descriptor is expected to match the struct Id of the TargetPath")))
1005     Завершает вызов без значения
1008   Объявляет — FPropertyBindingDataView SourceDataView;
1009   Если (!GetDataView(Binding.SourceDataHandle, SourceDataView))
1011     Вызывает UE_VLOG_UELOG(this ,LogSmartObject, Error, TEXT("%hs %s: Could not find data view for property copy source %s.") , __FUNCTION__, *GetFullNameSafe(this), *Binding.GetSourcePath().ToString())
1013     Завершает вызов без значения
1016   Объявляет — FPropertyBindingDataView TargetDataView;
1017   Если (!GetDataView(Binding.TargetDataHandle, TargetDataView))
1019     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("%hs %s: Could not find data view for property copy target %s.") , __FUNCTION__, *GetFullNameSafe(this), *Binding.GetTargetPath().ToString())
1021     Завершает вызов без значения
1024   Объявляет — FString Error;
1025   Объявляет — TArray<FPropertyBindingPathIndirection> SourceIndirections;
1026   Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
1028   Если (!Binding.GetSourcePath().ResolveIndirectionsWithValue(SourceDataView, SourceIndirections, &Error))
1030     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("%hs %s: Resolving path in %s: %s") , __FUNCTION__, *GetFullNameSafe(this), *SourceDesc->ToString(), *Error)
1032     Завершает вызов без значения
1035   Объявляет — auto ResolveFunc = [&BindingCollection = BindingCollection, LogOwner = this, SourceDataView, TargetDataView, SourceDesc, TargetDesc, &SourceIndirections, &TargetIndirections, &Error, &Binding] (FSmartObjectDefinitionPropertyBinding& BindingToResolve) { if (!BindingToResolve.GetTargetPath().ResolveIndirectionsWithValue(TargetDataView, TargetIndirections, &Error)) { UE_VLOG_UELOG(LogOwner, LogSmartObject, Error, TEXT("ResolveIndirectionsWithValue failed to resolve path in %s: %s") , *TargetDesc->ToString(), *Error); return false; } FPropertyBindingCopyInfo DummyCopy; FPropertyBindingPathIndirection LastSourceIndirection = !SourceIndirections.IsEmpty() ? SourceIndirections.Last() : FPropertyBindingPathIndirection(SourceDataView.GetStruct()); FPropertyBindingPathIndirection LastTargetIndirection = !TargetIndirections.IsEmpty() ? TargetIndirections.Last() : FPropertyBindingPathIndirection(TargetDataView.GetStruct()); if (!BindingCollection.ResolveBindingCopyInfo(Binding, LastSourceIndirection, LastTargetIndirection, DummyCopy)) { UE_VLOG_UELOG(LogOwner, LogSmartObject, Error, TEXT("ResolveCopyType %s failed to copy properties between %s and %s: types are incompatible.") , *GetFullNameSafe(LogOwner) , *UE::PropertyBinding::GetDescriptorAndPathAsString(*SourceDesc, BindingToResolve.GetSourcePath()) , *UE::PropertyBinding::GetDescriptorAndPathAsString(*TargetDesc, BindingToResolve.GetTargetPath())); return false; } return true; };
1060   Объявляет — FSmartObjectDefinitionPropertyBinding BindingUsingRetargetedPath(Binding);
1062   Объявляет — FPropertyBindingPath RedirectedPath(Binding.GetTargetPath());
1063   Объявляет — const bool bRetargeted = FWorldConditionQueryDefinition::TryRetargetingPathToConditions(RedirectedPath);
1064   Если (bRetargeted)
1066     Записывает в BindingUsingRetargetedPath.GetMutableTargetPath() значение RedirectedPath
1067     Записывает в BindingUsingRetargetedPath.TargetPathRetargetingStatus значение ESmartObjectPropertyPathRetargetingStatus::RetargetedPath
1068     Записывает в Binding.TargetPathRetargetingStatus значение ESmartObjectPropertyPathRetargetingStatus::PickedPath
1072   Если (!ResolveFunc(Binding))
1074     Переходит к следующей итерации — continue;
1077   Если (bRetargeted)
1080     Если (!ResolveFunc(BindingUsingRetargetedPath))
1082       Переходит к следующей итерации — continue;
1086   Объявляет — auto AddBindingToCollectionFunc = [&BindingCollection = BindingCollection, TargetDesc](FSmartObjectDefinitionPropertyBinding& BindingToAdd) { // When cooking we discard the Editor picked path since we only want to use the retargeted path if (IsRunningCookCommandlet() && BindingToAdd.TargetPathRetargetingStatus == ESmartObjectPropertyPathRetargetingStatus::PickedPath) { return; } FPropertyBindingCopyInfoBatch& Batch = BindingCollection.AddCopyBatch(); Batch.TargetStruct = TInstancedStruct<FPropertyBindingBindableStructDescriptor>::Make(*TargetDesc); const int32 NumBindings = BindingCollection.GetNumBindings(); Batch.BindingsBegin = FPropertyBindingIndex16(NumBindings); Batch.BindingsEnd = FPropertyBindingIndex16(NumBindings + 1); // PropertyFunctions are not used by SmartObject definitions Batch.PropertyFunctionsBegin = FPropertyBindingIndex16(); Batch.PropertyFunctionsEnd = FPropertyBindingIndex16(); // Add the validated binding to the collection. BindingCollection.AddSmartObjectBinding(MoveTemp(BindingToAdd)); };
1110   Вызывает AddBindingToCollectionFunc(Binding)
1113   Если (bRetargeted)
1115     Вызывает AddBindingToCollectionFunc(BindingUsingRetargetedPath)
```

<a id="sym-745615"></a>

## USmartObjectDefinition::UpdatePropertyBindings::__anon2baac7f10902

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1037 · function

```
USmartObjectDefinition::UpdatePropertyBindings::__anon2baac7f10902(FSmartObjectDefinitionPropertyBinding& BindingToResolve)
```

Лямбда AST · строки 1037–1057

```
1035 Захват лямбды — [&BindingCollection = BindingCollection, LogOwner = this, SourceDataView, TargetDataView, SourceDesc, TargetDesc, &SourceIndirections, &TargetIndirections, &Error, &Binding]
1038 Если (!BindingToResolve.GetTargetPath().ResolveIndirectionsWithValue(TargetDataView, TargetIndirections, &Error))
1040   Вызывает UE_VLOG_UELOG(LogOwner, LogSmartObject, Error, TEXT("ResolveIndirectionsWithValue failed to resolve path in %s: %s") , *TargetDesc->ToString(), *Error)
1041   Возвращает false
1044 Объявляет — FPropertyBindingCopyInfo DummyCopy;
1045 Объявляет — FPropertyBindingPathIndirection LastSourceIndirection = !SourceIndirections.IsEmpty() ? SourceIndirections.Last() : FPropertyBindingPathIndirection(SourceDataView.GetStruct());
1046 Объявляет — FPropertyBindingPathIndirection LastTargetIndirection = !TargetIndirections.IsEmpty() ? TargetIndirections.Last() : FPropertyBindingPathIndirection(TargetDataView.GetStruct());
1047 Если (!BindingCollection.ResolveBindingCopyInfo(Binding, LastSourceIndirection, LastTargetIndirection, DummyCopy))
1049   Вызывает UE_VLOG_UELOG(LogOwner, LogSmartObject, Error, TEXT("ResolveCopyType %s failed to copy properties between %s and %s: types are incompatible.") , *GetFullNameSafe(LogOwner) , *UE::PropertyBinding::GetDescriptorAndPathAsString(*SourceDesc, BindingToResolve.GetSourcePath()) , *UE::PropertyBinding::GetDescriptorAndPathAsString(*TargetDesc, BindingToResolve.GetTargetPath()))
1053   Возвращает false
1056 Возвращает true
```

<a id="sym-745616"></a>

## USmartObjectDefinition::UpdatePropertyBindings::__anon2baac7f10a02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1087 · function

```
USmartObjectDefinition::UpdatePropertyBindings::__anon2baac7f10a02(FSmartObjectDefinitionPropertyBinding& BindingToAdd)
```

Лямбда AST · строки 1087–1107

```
1086 Захват лямбды — [&BindingCollection = BindingCollection, TargetDesc]
1089 Если (IsRunningCookCommandlet() && BindingToAdd.TargetPathRetargetingStatus == ESmartObjectPropertyPathRetargetingStatus::PickedPath)
1091   Завершает вызов без значения
1094 Объявляет — FPropertyBindingCopyInfoBatch& Batch = BindingCollection.AddCopyBatch();
1095 Записывает в Batch.TargetStruct значение TInstancedStruct<FPropertyBindingBindableStructDescriptor>::Make(*TargetDesc)
1097 Объявляет — const int32 NumBindings = BindingCollection.GetNumBindings();
1098 Записывает в Batch.BindingsBegin значение FPropertyBindingIndex16(NumBindings)
1099 Записывает в Batch.BindingsEnd значение FPropertyBindingIndex16(NumBindings + 1)
1102 Записывает в Batch.PropertyFunctionsBegin значение FPropertyBindingIndex16()
1103 Записывает в Batch.PropertyFunctionsEnd значение FPropertyBindingIndex16()
1106 Вызывает BindingCollection.AddSmartObjectBinding(MoveTemp(BindingToAdd))
```

<a id="sym-745617"></a>

## USmartObjectDefinition::GetBindableStructs

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1120 · function

```
void USmartObjectDefinition::GetBindableStructs(const FGuid InTargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

AST · строки 1120–1126

```
1122 Объявляет — FPropertyBindingBindableStructDescriptor& ParametersDesc = OutStructDescs.Add_GetRef(TInstancedStruct<FPropertyBindingBindableStructDescriptor>::Make()).GetMutable();
1123 Записывает в ParametersDesc.Name значение FName(TEXT("Parameters"))
1124 Записывает в ParametersDesc.ID значение ParametersID
1125 Записывает в ParametersDesc.Struct значение Parameters.GetPropertyBagStruct()
```

<a id="sym-745618"></a>

## USmartObjectDefinition::GetEditorPropertyBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1128 · function

```
FPropertyBindingBindingCollection * USmartObjectDefinition::GetEditorPropertyBindings()
```

Применяет унарный оператор & к BindingCollection и возвращает результат.

AST · строки 1128–1131

```
1130 Возвращает &BindingCollection
```

<a id="sym-745619"></a>

## USmartObjectDefinition::GetEditorPropertyBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1133 · function

```
const FPropertyBindingBindingCollection * USmartObjectDefinition::GetEditorPropertyBindings() const
```

Применяет унарный оператор & к BindingCollection и возвращает результат.

AST · строки 1133–1136

```
1135 Возвращает &BindingCollection
```

<a id="sym-745620"></a>

## USmartObjectDefinition::OnPropertyBindingChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1138 · function

```
void USmartObjectDefinition::OnPropertyBindingChanged(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 1138–1143

```
1140 Вызывает UpdateBindingPaths()
1141 Вызывает UpdatePropertyBindings()
1142 Вызывает ApplyParameters()
```

<a id="sym-745621"></a>

## USmartObjectDefinition::GetBindingDataViewByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1145 · function

```
bool USmartObjectDefinition::GetBindingDataViewByID(const FGuid InStructID,FPropertyBindingDataView & OutDataView) const
```

AST · строки 1145–1176

```
1147 Если (InStructID == ParametersID)
1149   Записывает в OutDataView значение FPropertyBindingDataView(const_cast<FInstancedPropertyBag&>(Parameters).GetMutableValue())
1150   Возвращает true
1152 Если (InStructID == RootID)
1154   Записывает в OutDataView значение FPropertyBindingDataView(const_cast<UObject*>(static_cast<const UObject*>(this)))
1155   Возвращает true
1158 Перебор — for (const FSmartObjectSlotDefinition& Slot : Slots)
1160   Если (InStructID == Slot.ID)
1162     Записывает в OutDataView значение FPropertyBindingDataView(FStructView::Make(const_cast<FSmartObjectSlotDefinition&>(Slot)))
1163     Возвращает true
1165   Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : Slot.DefinitionData)
1167     Если (InStructID == DataProxy.ID)
1169       Записывает в OutDataView значение FPropertyBindingDataView(DataProxy.Data.GetScriptStruct(), const_cast<TInstancedStruct<FSmartObjectDefinitionData>&>(DataProxy.Data).GetMutableMemory())
1170       Возвращает true
1175 Возвращает false
```

<a id="sym-745622"></a>

## USmartObjectDefinition::GetBindableStructByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1178 · function

```
bool USmartObjectDefinition::GetBindableStructByID(const FGuid InStructID,TInstancedStruct<FPropertyBindingBindableStructDescriptor> & OutDesc) const
```

AST · строки 1178–1216

```
1180 Если (InStructID == ParametersID)
1182   Записывает в OutDesc значение TInstancedStruct<FPropertyBindingBindableStructDescriptor>::Make(FName(TEXT("Parameters")), const_cast<FInstancedPropertyBag&>(Parameters).GetMutableValue().GetScriptStruct(), ParametersID)
1183   Возвращает true
1185 Если (InStructID == RootID)
1187   Записывает в OutDesc значение TInstancedStruct<FPropertyBindingBindableStructDescriptor>::Make(FName(TEXT("Root")), StaticClass(), RootID)
1188   Возвращает true
1191 Перебор — for (const FSmartObjectSlotDefinition& Slot : Slots)
1193   Если (InStructID == Slot.ID)
1195     Записывает в OutDesc значение TInstancedStruct<FPropertyBindingBindableStructDescriptor>::Make(Slot.Name, TBaseStructure<FSmartObjectSlotDefinition>::Get(), Slot.ID)
1196     Возвращает true
1198   Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : Slot.DefinitionData)
1200     Если (InStructID == DataProxy.ID)
1202       Объявляет — FString DataName = Slot.Name.ToString();
1203       Объявляет — const UScriptStruct* ScriptStruct = DataProxy.Data.GetScriptStruct();
1204       Если (ScriptStruct)
1206         Обновляет DataName операцией += с TEXT(" ")
1207         Обновляет DataName операцией += с ScriptStruct->GetDisplayNameText().ToString()
1209       Записывает в OutDesc значение TInstancedStruct<FPropertyBindingBindableStructDescriptor>::Make(FName(DataName), ScriptStruct, DataProxy.ID)
1210       Возвращает true
1215 Возвращает false
```

<a id="sym-745623"></a>

## USmartObjectDefinition::GetDataHandleByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1218 · function

```
FSmartObjectDefinitionDataHandle USmartObjectDefinition::GetDataHandleByID(const FGuid StructID)
```

AST · строки 1218–1245

```
1220 Если (StructID == ParametersID)
1222   Возвращает FSmartObjectDefinitionDataHandle::Parameters
1224 Если (StructID == RootID)
1226   Возвращает FSmartObjectDefinitionDataHandle::Root
1229 Перебор — for (const TEnumerateRef<const FSmartObjectSlotDefinition> Slot : EnumerateRange(Slots))
1231   Если (StructID == Slot->ID)
1233     Возвращает FSmartObjectDefinitionDataHandle(Slot.GetIndex())
1235   Перебор — for (const TEnumerateRef<const FSmartObjectDefinitionDataProxy> DataProxy : EnumerateRange(Slot->DefinitionData))
1237     Если (StructID == DataProxy->ID)
1239       Возвращает FSmartObjectDefinitionDataHandle(Slot.GetIndex(), DataProxy.GetIndex())
1244 Возвращает {}
```

<a id="sym-745624"></a>

## USmartObjectDefinition::GetFallbackStructID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1247 · function

```
FGuid USmartObjectDefinition::GetFallbackStructID() const
```

AST · строки 1247–1250

```
1249 Возвращает RootID
```

<a id="sym-745625"></a>

## USmartObjectDefinition::CreateParametersForStruct

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1252 · function

```
void USmartObjectDefinition::CreateParametersForStruct(const FGuid InStructID,const TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

AST · строки 1252–1263

```
1254 Если (InOutCreationDescs.IsEmpty())
1256   Завершает вызов без значения
1259 Вызывает UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag(InOutCreationDescs, Parameters)
1262 Вызывает UE::SmartObject::Delegates::OnParametersChanged.Broadcast(*this)
```

<a id="sym-745626"></a>

## USmartObjectDefinition::GetBindingDataView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1267 · function

```
bool USmartObjectDefinition::GetBindingDataView(const FPropertyBindingBinding & InBinding,const EBindingSide InSide,FPropertyBindingDataView & OutDataView)
```

AST · строки 1267–1279

```
1269 Объявляет — const FSmartObjectDefinitionPropertyBinding& SmartObjectBinding = reinterpret_cast<const FSmartObjectDefinitionPropertyBinding&>(InBinding);
1270 Выбор ветви — switch (InSide)
1272   Ветка EBindingSide::Source
1273     Возвращает GetDataView(SmartObjectBinding.SourceDataHandle, OutDataView)
1274   Ветка EBindingSide::Target
1275     Возвращает GetDataView(SmartObjectBinding.TargetDataHandle, OutDataView)
1278 Возвращает false
```

<a id="sym-745627"></a>

## USmartObjectDefinition::GetDataView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinition.cpp, строка 1281 · function

```
bool USmartObjectDefinition::GetDataView(const FSmartObjectDefinitionDataHandle DataHandle,FPropertyBindingDataView & OutDataView)
```

AST · строки 1281–1324

```
1283 Если (!DataHandle.IsSlotValid())
1285   Возвращает false
1288 Если (DataHandle.IsParameters())
1290   Записывает в OutDataView значение FPropertyBindingDataView(Parameters.GetMutableValue())
1291   Возвращает true
1293 Если (DataHandle.IsRoot())
1295   Записывает в OutDataView значение FPropertyBindingDataView(this)
1296   Возвращает true
1299 Объявляет — const int32 SlotIndex = DataHandle.GetSlotIndex();
1300 Если (Slots.IsValidIndex(SlotIndex))
1302   Объявляет — FSmartObjectSlotDefinition& Slot = Slots[SlotIndex];
1304   Если (DataHandle.IsDataValid())
1307     Объявляет — const int32 DataDefinitionIndex = DataHandle.GetDataIndex();
1308     Если (Slot.DefinitionData.IsValidIndex(DataDefinitionIndex))
1310       Объявляет — FSmartObjectDefinitionDataProxy& DataProxy = Slot.DefinitionData[DataDefinitionIndex];
1311       Записывает в OutDataView значение FPropertyBindingDataView(DataProxy.Data.GetScriptStruct(), DataProxy.Data.GetMutableMemory())
1312       Возвращает true
1315   Иначе
1318     Записывает в OutDataView значение FPropertyBindingDataView(FStructView::Make(Slot))
1319     Возвращает true
1323 Возвращает false
```

<a id="sym-745628"></a>

## FSmartObjectDefinitionReference::GetAssetVariation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinitionReference.cpp, строка 9 · function

```
USmartObjectDefinition * FSmartObjectDefinitionReference::GetAssetVariation(UWorld * World) const
```

AST · строки 9–13

```
11 Объявляет — USmartObjectDefinition* BaseDefinitionAsset = const_cast<USmartObjectDefinition*>(GetSmartObjectDefinition());
12 Возвращает BaseDefinitionAsset != nullptr ? BaseDefinitionAsset->GetAssetVariation(GetParameters(), World) : nullptr
```

<a id="sym-745629"></a>

## FSmartObjectDefinitionReference::SyncParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinitionReference.cpp, строка 15 · function

```
void FSmartObjectDefinitionReference::SyncParameters()
```

AST · строки 15–46

```
17 Если (SmartObjectDefinition == nullptr)
19   Вызывает Parameters.Reset()
21 Иначе
23   Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Verbose, TEXT("%hs for '%s'") , __FUNCTION__, *GetNameSafe(SmartObjectDefinition))
27   Вызывает Parameters.MigrateToNewBagInstanceWithOverrides(SmartObjectDefinition->GetDefaultParameters(), PropertyOverrides)
30   Если (!PropertyOverrides.IsEmpty())
32     Если (const UPropertyBag* Bag = Parameters.GetPropertyBagStruct())
34       Цикл — for (TArray<FGuid>::TIterator It = PropertyOverrides.CreateIterator(); It; ++It)
36         Если (!Bag->FindPropertyDescByID(*It))
38           Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Verbose, TEXT("%hs removed override for Guid: '%s'") , __FUNCTION__, *LexToString(*It))
40           Вызывает It.RemoveCurrentSwap()
```

<a id="sym-745630"></a>

## FSmartObjectDefinitionReference::RequiresParametersSync

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinitionReference.cpp, строка 48 · function

```
bool FSmartObjectDefinitionReference::RequiresParametersSync() const
```

AST с фрагментами · строки 48–118

```
50 Объявляет — bool bShouldSync = false;
52 Если (SmartObjectDefinition)
54   Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Log, TEXT("%hs for '%s'") , __FUNCTION__, *GetNameSafe(SmartObjectDefinition))
57   Объявляет — const FInstancedPropertyBag& DefaultParameters = SmartObjectDefinition->GetDefaultParameters();
58   Объявляет — const UPropertyBag* DefaultParametersBag = DefaultParameters.GetPropertyBagStruct();
59   Объявляет — const UPropertyBag* ParametersBag = Parameters.GetPropertyBagStruct();
62   Если (DefaultParametersBag != ParametersBag)
64     Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Log, TEXT("%hs - sync required: mismatching property bags DefaultParameters '%s' vs Parameters '%s'") , __FUNCTION__, *GetNameSafe(DefaultParametersBag), *GetNameSafe(ParametersBag))
67     Записывает в bShouldSync значение true
69   Иначе
69     Если (ParametersBag && DefaultParametersBag)
72       Объявляет — const uint8* SourceAddress = DefaultParameters.GetValue().GetMemory();
73       Объявляет — const uint8* TargetAddress = Parameters.GetValue().GetMemory();
74       Вызывает check(SourceAddress)
75       Вызывает check(TargetAddress)
77       Перебор — for (const FPropertyBagPropertyDesc& Desc : ParametersBag->GetPropertyDescs())
79         Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Verbose, TEXT("%hs - processing property '%s'"), __FUNCTION__, *Desc.Name.ToString())
82         Если (PropertyOverrides.Contains(Desc.ID))
84           Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Verbose, TEXT("%hs - property %s skipped since it is overridden"), __FUNCTION__, *Desc.Name.ToString())
85           Переходит к следующей итерации — continue;
88         Объявляет — const uint8* SourceValueAddress = SourceAddress + Desc.CachedProperty->GetOffset_ForInternal();
89         Объявляет — const uint8* TargetValueAddress = TargetAddress + Desc.CachedProperty->GetOffset_ForInternal();
90         Если (!Desc.CachedProperty->Identical(SourceValueAddress, TargetValueAddress))
92           Объявляет — FString Details;
93           Вызывает UE_SUPPRESS(LogSmartObject, Log, { FString SourceValueString; FString TargetValueString; Desc.CachedProperty->ExportTextItem_Direct(SourceValueString, SourceValueAddress, /*Default*/nullptr, /*Parent*/nullptr, PPF_None); Desc.CachedProperty->ExportTextItem_Direct(TargetValueString, TargetValueAddress, /*Default*/nullptr, /*Parent*/nullptr, PPF_None); Details = FString::Printf(TEXT(": '%s' vs '%s'"), *SourceValueString, *TargetValueString); })
103           Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Log, TEXT("%hs - sync required: mismatching values for property '%s'%s") , __FUNCTION__, *Desc.Name.ToString(), *Details)
105           Записывает в bShouldSync значение true
106           Выходит из ближайшего цикла или switch — break;
111 Иначе
114   Записывает в bShouldSync значение Parameters.IsValid()
117 Возвращает bShouldSync
```

<a id="sym-745631"></a>

## FSmartObjectDefinitionReference::ConditionallySyncParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinitionReference.cpp, строка 120 · function

```
void FSmartObjectDefinitionReference::ConditionallySyncParameters() const
```

AST · строки 120–129

```
122 Если (RequiresParametersSync())
124   Объявляет — FSmartObjectDefinitionReference* NonConstThis = const_cast<FSmartObjectDefinitionReference*>(this);
125   Вызывает NonConstThis->SyncParameters()
126   Вызывает UE_VLOG_UELOG(SmartObjectDefinition, LogSmartObject, Log, TEXT("%hs: Parameters for '%s' stored in SmartObjectDefinitionReference were auto-fixed to be usable at runtime.") , __FUNCTION__, *GetNameSafe(SmartObjectDefinition))
```

<a id="sym-745632"></a>

## FSmartObjectDefinitionReference::SetPropertyOverridden

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinitionReference.cpp, строка 131 · function

```
void FSmartObjectDefinitionReference::SetPropertyOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

AST · строки 131–142

```
133 Если (bIsOverridden)
135   Вызывает PropertyOverrides.AddUnique(PropertyID)
137 Иначе
139   Вызывает PropertyOverrides.Remove(PropertyID)
140   Вызывает ConditionallySyncParameters()
```

<a id="sym-745633"></a>

## FSmartObjectDefinitionReference::SerializeFromMismatchedTag

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinitionReference.cpp, строка 144 · function

```
bool FSmartObjectDefinitionReference::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 144–154

```
147 Если (Tag.Type == NAME_ObjectProperty)
149   Операция — Slot << SmartObjectDefinition
150   Возвращает true
153 Возвращает false
```

<a id="sym-745634"></a>

## GetTypeHash

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectDefinitionReference.cpp, строка 156 · function

```
uint32 GetTypeHash(const FSmartObjectDefinitionReference & DefinitionReference)
```

AST · строки 156–169

```
158 Объявляет — const USmartObjectDefinition* Definition = DefinitionReference.GetSmartObjectDefinition();
159 Если (Definition == nullptr)
161   Возвращает 0
164 Объявляет — const uint32 AssetPathHash = GetTypeHash(FSoftObjectPath(Definition).GetAssetPathString());
165 Объявляет — const uint32 ParametersHash = GetTypeHash(USmartObjectDefinition::GetVariationParametersHash(DefinitionReference.GetParameters()));
166 Объявляет — const uint32 OverridesHash = GetTypeHash(DefinitionReference.PropertyOverrides);
168 Возвращает HashCombine(AssetPathHash, HashCombine(ParametersHash, OverridesHash))
```

<a id="sym-745635"></a>

## USmartObjectHashGrid::Add

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectHashGrid.cpp, строка 9 · function

```
void USmartObjectHashGrid::Add(const FSmartObjectHandle Handle,const FBox & Bounds,FInstancedStruct & OutHandle)
```

AST · строки 9–15

```
11 Объявляет — FSmartObjectHashGridEntryData GridEntryData;
12 Записывает в GridEntryData.CellLoc значение HashGrid.Add(Handle, Bounds)
14 Записывает в OutHandle значение FConstStructView::Make(GridEntryData)
```

<a id="sym-745636"></a>

## USmartObjectHashGrid::Remove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectHashGrid.cpp, строка 17 · function

```
void USmartObjectHashGrid::Remove(const FSmartObjectHandle Handle,FStructView EntryData)
```

AST · строки 17–22

```
19 Объявляет — FSmartObjectHashGridEntryData& GridEntryData = EntryData.Get<FSmartObjectHashGridEntryData>();
20 Вызывает HashGrid.Remove(Handle, GridEntryData.CellLoc)
21 Записывает в GridEntryData.CellLoc значение {}
```

<a id="sym-745637"></a>

## USmartObjectHashGrid::Find

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectHashGrid.cpp, строка 24 · function

```
void USmartObjectHashGrid::Find(const FBox & QueryBox,TArray<FSmartObjectHandle> & OutResults)
```

Передаёт управление HashGrid.QuerySmall с аргументами QueryBox, OutResults. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает HashGrid.QuerySmall(QueryBox, OutResults)
```

<a id="sym-745638"></a>

## USmartObjectHashGrid::Draw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectHashGrid.cpp, строка 30 · function

```
void USmartObjectHashGrid::Draw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 30–38

```
32 Объявляет — const TSet<FSmartObjectHashGrid2D::FCell>& AllCells = HashGrid.GetCells();
33 Цикл — for (auto It(AllCells.CreateConstIterator()); It; ++It)
35   Объявляет — FBox CellBounds = HashGrid.CalcCellBounds(FSmartObjectHashGrid2D::FCellLocation(It->X, It->Y, It->Level));
36   Вызывает DebugProxy->Boxes.Emplace(CellBounds, GColorList.GetFColorByIndex(It->Level))
```

<a id="sym-745639"></a>

## FSmartObjectOctreeElement::FSmartObjectOctreeElement

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 10 · function

```
FSmartObjectOctreeElement::FSmartObjectOctreeElement(const FBoxCenterAndExtent & InBounds,const FSmartObjectHandle InSmartObjectHandle,const FSmartObjectOctreeIDSharedRef & InSharedOctreeID)
```

AST · строки 10–15

```
11 Инициализирует — : Bounds(InBounds) , SmartObjectHandle(InSmartObjectHandle) , SharedOctreeID(InSharedOctreeID)
14 Пустое тело функции.
```

<a id="sym-745640"></a>

## FSmartObjectOctree::FSmartObjectOctree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 20 · function

```
FSmartObjectOctree::FSmartObjectOctree()
```

AST · строки 20–24

```
21 Инициализирует — : FSmartObjectOctree(FVector::ZeroVector, 0)
22 Пустое тело функции.
```

<a id="sym-745641"></a>

## FSmartObjectOctree::FSmartObjectOctree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 26 · function

```
FSmartObjectOctree::FSmartObjectOctree(const FVector & Origin,const FVector::FReal Radius)
```

AST · строки 26–29

```
27 Инициализирует — : TOctree2<FSmartObjectOctreeElement, FSmartObjectOctreeSemantics>(Origin, Radius)
28 Пустое тело функции.
```

<a id="sym-745642"></a>

## FSmartObjectOctree::~FSmartObjectOctree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 31 · function

```
FSmartObjectOctree::~FSmartObjectOctree()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-745643"></a>

## FSmartObjectOctree::AddNode

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 35 · function

```
void FSmartObjectOctree::AddNode(const FBoxCenterAndExtent & Bounds,const FSmartObjectHandle SmartObjectHandle,const FSmartObjectOctreeIDSharedRef & SharedOctreeID)
```

AST · строки 35–38

```
37 Вызывает AddElement(FSmartObjectOctreeElement(Bounds, SmartObjectHandle, SharedOctreeID))
```

<a id="sym-745644"></a>

## FSmartObjectOctree::UpdateNode

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 40 · function

```
void FSmartObjectOctree::UpdateNode(const FOctreeElementId2 & Id,const FBox & NewBounds)
```

AST · строки 40–46

```
42 Объявляет — FSmartObjectOctreeElement ElementCopy = GetElementById(Id);
43 Вызывает RemoveElement(Id)
44 Записывает в ElementCopy.Bounds значение NewBounds
45 Вызывает AddElement(ElementCopy)
```

<a id="sym-745645"></a>

## FSmartObjectOctree::RemoveNode

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 48 · function

```
void FSmartObjectOctree::RemoveNode(const FOctreeElementId2 & Id)
```

Передаёт управление RemoveElement с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает RemoveElement(Id)
```

<a id="sym-745646"></a>

## FSmartObjectOctreeSemantics::SetElementId

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 56 · function

```
void FSmartObjectOctreeSemantics::SetElementId(const FSmartObjectOctreeElement & Element,const FOctreeElementId2 Id)
```

Выполняет присваивание Element.SharedOctreeID->ID из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в Element.SharedOctreeID->ID значение Id
```

<a id="sym-745647"></a>

## USmartObjectOctree::SetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 64 · function

```
void USmartObjectOctree::SetBounds(const FBox & Bounds)
```

AST · строки 64–67

```
66 Операция — new(&SmartObjectOctree) FSmartObjectOctree(Bounds.GetCenter(), Bounds.GetExtent().Size2D())
```

<a id="sym-745648"></a>

## USmartObjectOctree::Add

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 69 · function

```
void USmartObjectOctree::Add(const FSmartObjectHandle Handle,const FBox & Bounds,FInstancedStruct & OutHandle)
```

AST · строки 69–75

```
71 Объявляет — const FSmartObjectOctreeEntryData EntryData;
72 Вызывает SmartObjectOctree.AddNode(Bounds, Handle, EntryData.SharedOctreeID)
74 Записывает в OutHandle значение FConstStructView::Make(EntryData)
```

<a id="sym-745649"></a>

## USmartObjectOctree::Remove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 77 · function

```
void USmartObjectOctree::Remove(const FSmartObjectHandle Handle,FStructView EntryData)
```

AST · строки 77–86

```
79 Объявляет — const FSmartObjectOctreeEntryData& OctreeEntryData = EntryData.Get<FSmartObjectOctreeEntryData>();
80 Объявляет — FSmartObjectOctreeID& SharedOctreeID = OctreeEntryData.SharedOctreeID.Get();
81 Если (SharedOctreeID.ID.IsValidId())
83   Вызывает SmartObjectOctree.RemoveNode(SharedOctreeID.ID)
84   Записывает в SharedOctreeID.ID значение {}
```

<a id="sym-745650"></a>

## USmartObjectOctree::Find

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 88 · function

```
void USmartObjectOctree::Find(const FBox & QueryBox,TArray<FSmartObjectHandle> & OutResults)
```

AST · строки 88–95

```
90 Вызывает SmartObjectOctree.FindElementsWithBoundsTest(QueryBox, [&OutResults](const FSmartObjectOctreeElement& Element) { OutResults.Add(Element.SmartObjectHandle); })
```

<a id="sym-745651"></a>

## USmartObjectOctree::Find::__anon1b3a706a0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectOctree.cpp, строка 92 · function

```
USmartObjectOctree::Find::__anon1b3a706a0102(const FSmartObjectOctreeElement& Element)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [&OutResults]
93 Вызывает OutResults.Add(Element.SmartObjectHandle)
```

<a id="sym-745652"></a>

## UE::SmartObject::FEntryFinder::FEntryFinder

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 23 · function

```
UE::SmartObject::FEntryFinder::FEntryFinder(const FSmartObjectHandle & InHandle)
```

AST · строки 23–24

```
23 Инициализирует — : Handle(InHandle)
24 Пустое тело функции.
```

<a id="sym-745653"></a>

## UE::SmartObject::FEntryFinder::operator ()

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 26 · function

```
bool UE::SmartObject::FEntryFinder::operator ()(const FSmartObjectCollectionEntry & ExistingEntry) const
```

AST · строки 26–29

```
28 Возвращает ExistingEntry.GetHandle() == Handle
```

<a id="sym-745654"></a>

## FSmartObjectCollectionEntry::FSmartObjectCollectionEntry

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 38 · function

```
FSmartObjectCollectionEntry::FSmartObjectCollectionEntry(const FSmartObjectHandle SmartObjectHandle,TNotNull<USmartObjectComponent * > SmartObjectComponent,const uint32 DefinitionIndex)
```

AST · строки 38–49

```
39 Инициализирует — : Component(SmartObjectComponent) , Transform(SmartObjectComponent->GetComponentTransform()) , Bounds(SmartObjectComponent->GetSmartObjectBounds()) , Handle(SmartObjectHandle) , DefinitionIdx(DefinitionIndex)
45 Если (const IGameplayTagAssetInterface* TagInterface = Cast<IGameplayTagAssetInterface>(SmartObjectComponent->GetOwner()))
47   Вызывает TagInterface->GetOwnedGameplayTags(Tags)
```

<a id="sym-745655"></a>

## FSmartObjectCollectionEntry::GetComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 51 · function

```
USmartObjectComponent * FSmartObjectCollectionEntry::GetComponent() const
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Component.Get()
```

<a id="sym-745656"></a>

## FSmartObjectContainer::FSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 59 · function

```
FSmartObjectContainer::FSmartObjectContainer(UObject * InOwner)
```

AST · строки 59–61

```
59 Инициализирует — : Owner(InOwner)
60 Пустое тело функции.
```

<a id="sym-745657"></a>

## FSmartObjectContainer::~FSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 64 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSmartObjectContainer::~FSmartObjectContainer()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-745658"></a>

## FSmartObjectContainer::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 69 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSmartObjectContainer & FSmartObjectContainer::operator =(const FSmartObjectContainer & Other)
```

Границы Ctags · строки 69–81

```
71 Если (this == &Other)
73   Возвращает *this
75 Записывает в Bounds значение Other.Bounds
76 Записывает в CollectionEntries значение Other.CollectionEntries
77 Записывает в HandleToComponentMappings значение Other.HandleToComponentMappings
78 Записывает в DefinitionReferences значение Other.DefinitionReferences
79 Записывает в Owner значение Other.Owner
80 Возвращает *this
```

<a id="sym-745659"></a>

## FSmartObjectContainer::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 83 · function

```
FSmartObjectContainer & FSmartObjectContainer::operator =(FSmartObjectContainer && Other)
```

Границы Ctags · строки 83–95

```
85 Если (this == &Other)
87   Возвращает *this
89 Записывает в Bounds значение MoveTemp(Other.Bounds)
90 Записывает в CollectionEntries значение MoveTemp(Other.CollectionEntries)
91 Записывает в HandleToComponentMappings значение MoveTemp(Other.HandleToComponentMappings)
92 Записывает в DefinitionReferences значение MoveTemp(Other.DefinitionReferences)
93 Записывает в Owner значение MoveTemp(Other.Owner)
94 Возвращает *this
```

<a id="sym-745660"></a>

## FSmartObjectContainer::Append

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 97 · function

```
void FSmartObjectContainer::Append(const FSmartObjectContainer & Other)
```

AST · строки 97–123

```
99 Если (Other.IsEmpty())
102   Завершает вызов без значения
105 Обновляет Bounds операцией += с Other.Bounds
108 Объявляет — TArray<int32> DefinitionsMapping;
109 Вызывает DefinitionsMapping.Reserve(Other.DefinitionReferences.Num())
110 Перебор — for (const FSmartObjectDefinitionReference& SODefinitionReference : Other.DefinitionReferences)
112   Вызывает DefinitionsMapping.Add(DefinitionReferences.AddUnique(SODefinitionReference))
115 Перебор — for (const FSmartObjectCollectionEntry& Entry : Other.CollectionEntries)
117   Объявляет — FSmartObjectCollectionEntry& NewEntry = CollectionEntries.Add_GetRef(Entry);
119   Записывает в NewEntry.DefinitionIdx значение DefinitionsMapping[Entry.GetDefinitionIndex()]
122 Вызывает HandleToComponentMappings.Append(Other.HandleToComponentMappings)
```

<a id="sym-745661"></a>

## FSmartObjectContainer::Remove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 125 · function

```
int32 FSmartObjectContainer::Remove(const FSmartObjectContainer & Other)
```

AST · строки 125–190

```
127 Если (Other.IsEmpty())
130   Возвращает 0
133 Объявляет — int32 EntriesRemovedCount = 0;
135 Цикл — for (int32 InputIndex = 0; InputIndex < Other.CollectionEntries.Num();)
137   Объявляет — const FSmartObjectCollectionEntry& Entry = Other.CollectionEntries[InputIndex];
139   Объявляет — const int32 LocalIndex = CollectionEntries.IndexOfByPredicate([Handle = Entry.GetHandle()](const FSmartObjectCollectionEntry& Element) { return Element.GetHandle() == Handle; });
145   Если (LocalIndex != INDEX_NONE)
147     Вызывает HandleToComponentMappings.Remove(Entry.GetHandle())
151     Объявляет — int32 NumMatchingSequentialEntries = 1;
153     Цикл — for (int32 NextLocalIndex = LocalIndex + 1, NextInputIndex = InputIndex + 1 ; (NextLocalIndex < CollectionEntries.Num()) && (NextInputIndex < Other.CollectionEntries.Num()) ; ++NextLocalIndex, ++NextInputIndex)
157       Объявляет — const FSmartObjectCollectionEntry& AnotherLocalEntry = CollectionEntries[NextLocalIndex];
158       Объявляет — const FSmartObjectCollectionEntry& AnotherInputEntry = Other.CollectionEntries[NextInputIndex];
159       Если (AnotherLocalEntry.GetHandle() != AnotherInputEntry.GetHandle())
161         Выходит из ближайшего цикла или switch — break;
163       Вызывает HandleToComponentMappings.Remove(AnotherInputEntry.GetHandle())
164       Операция — ++NumMatchingSequentialEntries
168     Вызывает CollectionEntries.RemoveAt(LocalIndex, NumMatchingSequentialEntries, EAllowShrinking::No)
169     Обновляет EntriesRemovedCount операцией += с NumMatchingSequentialEntries
170     Обновляет InputIndex операцией += с NumMatchingSequentialEntries
172   Иначе
174     Операция — ++InputIndex
179 Если (EntriesRemovedCount)
181   Записывает в Bounds значение FBox(ForceInitToZero)
183   Перебор — for (const FSmartObjectCollectionEntry& Entry : CollectionEntries)
185     Обновляет Bounds операцией += с Entry.GetBounds()
189 Возвращает EntriesRemovedCount
```

<a id="sym-745662"></a>

## FSmartObjectContainer::Remove::__anon95ba4a850102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 140 · function

```
FSmartObjectContainer::Remove::__anon95ba4a850102(const FSmartObjectCollectionEntry& Element)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [Handle = Entry.GetHandle()]
141 Возвращает Element.GetHandle() == Handle
```

<a id="sym-745663"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 192 · function

```
FString LexToString(const FSmartObjectCollectionEntry & CollectionEntry)
```

AST · строки 192–195

```
194 Возвращает FString::Printf(TEXT("%s - %s"), *LexToString(CollectionEntry.Handle), *GetPathNameSafe(CollectionEntry.GetComponent()))
```

<a id="sym-745664"></a>

## GetTypeHash

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 197 · function

```
uint32 GetTypeHash(const FSmartObjectContainer & Container)
```

AST · строки 197–221

```
201 Объявляет — uint32 Hash = HashCombine(GetTypeHash(Container.Bounds.Min), GetTypeHash(Container.Bounds.Max));
203 Объявляет — TArray<uint32> DefinitionHashes;
204 Вызывает DefinitionHashes.AddZeroed(Container.DefinitionReferences.Num())
205 Цикл — for (int32 DefIndex = 0; DefIndex < DefinitionHashes.Num(); ++DefIndex)
207   Записывает в DefinitionHashes[DefIndex] значение GetTypeHash(Container.DefinitionReferences[DefIndex])
210 Перебор — for (const FSmartObjectCollectionEntry& Entry : Container.CollectionEntries)
212   Объявляет — const int32 DefIndex = Entry.GetDefinitionIndex();
213   Если (DefinitionHashes.IsValidIndex(DefIndex))
215     Объявляет — uint32 EntryHash = HashCombine(GetTypeHash(Entry.GetHandle()), DefinitionHashes[DefIndex]);
216     Записывает в Hash значение HashCombine(Hash, EntryHash)
220 Возвращает Hash
```

<a id="sym-745665"></a>

## FSmartObjectContainer::AddSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 223 · function

```
FSmartObjectCollectionEntry * FSmartObjectContainer::AddSmartObject(TNotNull<USmartObjectComponent * > SOComponent,bool & bOutAlreadyInCollection)
```

AST · строки 223–270

```
226 Записывает в bOutAlreadyInCollection значение false
228 Объявляет — const UWorld* World = Owner ? Owner->GetWorld() : (const UWorld*)nullptr;
229 Если (World == nullptr)
231   Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Error, TEXT("'%s' can't be registered to collection '%s': no associated world") , *SOComponent->GetPathName(SOComponent->GetOwner()), *GetPathNameSafe(Owner))
233   Возвращает nullptr
236 Если (SOComponent->GetRegisteredHandle().IsValid())
238   Объявляет — FSmartObjectCollectionEntry* Entry = CollectionEntries.FindByPredicate(UE::SmartObject::FEntryFinder(SOComponent->GetRegisteredHandle()));
240   Вызывает UE_CVLOG_UELOG(Entry == nullptr, Owner, LogSmartObject, Warning, TEXT("%s: Attempting to add '%s' to collection '%s', but it already seems registered with a different container. Adding a single SmartObjectComponent to multiple collections is not supported.") , ANSI_TO_TCHAR(__FUNCTION__), *SOComponent->GetPathName(SOComponent->GetOwner()), *GetPathNameSafe(Owner))
243   Записывает в bOutAlreadyInCollection значение (Entry != nullptr)
244   Возвращает Entry
247 Объявляет — const FSmartObjectHandle Handle = FSmartObjectHandleFactory::CreateHandleFromComponent(SOComponent);
249 Если (TObjectPtr<USmartObjectComponent>* SmartObjectComponent = HandleToComponentMappings.Find(Handle))
251   Вызывает ensureMsgf(*SmartObjectComponent == SOComponent || !IsValid(*SmartObjectComponent) , TEXT("There's already an entry for a given handle that points to a different SmartObject. New SmartObject %s, Existing one %s") , *SOComponent->GetPathName(), *GetPathNameSafe(*SmartObjectComponent))
255   Записывает в *SmartObjectComponent значение SOComponent
257   Объявляет — FSmartObjectCollectionEntry* Entry = CollectionEntries.FindByPredicate(UE::SmartObject::FEntryFinder(Handle));
259   Если (ensureMsgf(Entry, TEXT("An Entry is expected to be found since the handle has already been found in the RegisteredIdToObjectMap")))
261     Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, VeryVerbose, TEXT("'%s[%s]' already registered to collection '%s'") , *SOComponent->GetPathName(SOComponent->GetOwner()), *LexToString(Handle), *GetPathNameSafe(Owner))
264     Записывает в bOutAlreadyInCollection значение true
265     Возвращает Entry
269 Возвращает AddSmartObjectInternal(Handle, SOComponent)
```

<a id="sym-745666"></a>

## FSmartObjectContainer::AddSmartObjectInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 272 · function

```
FSmartObjectCollectionEntry * FSmartObjectContainer::AddSmartObjectInternal(const FSmartObjectHandle Handle,TNotNull<USmartObjectComponent * > SOComponent)
```

AST · строки 272–287

```
275 Вызывает check(HandleToComponentMappings.Find(Handle) == nullptr)
277 Объявляет — const uint32 DefinitionIndex = DefinitionReferences.AddUnique(SOComponent->GetDefinitionReference());
279 Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Verbose, TEXT("Adding '%s[%s]' to collection '%s'"), *SOComponent->GetPathName(SOComponent->GetOwner()), *LexToString(Handle), *GetPathNameSafe(Owner))
280 Объявляет — const int32 NewEntryIndex = CollectionEntries.Emplace(Handle, SOComponent, DefinitionIndex);
282 Вызывает HandleToComponentMappings.Add(Handle, SOComponent)
284 Обновляет Bounds операцией += с CollectionEntries[NewEntryIndex].GetBounds()
286 Возвращает &CollectionEntries[NewEntryIndex]
```

<a id="sym-745667"></a>

## FSmartObjectContainer::RemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 289 · function

```
bool FSmartObjectContainer::RemoveSmartObject(TNotNull<USmartObjectComponent * > SOComponent)
```

AST · строки 289–315

```
291 Объявляет — FSmartObjectHandle Handle = SOComponent->GetRegisteredHandle();
292 Если (!Handle.IsValid())
294   Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Verbose, TEXT("Skipped removal of '%s[%s]' from collection '%s'. Handle is not valid"), *SOComponent->GetPathName(SOComponent->GetOwner()), *LexToString(Handle), *GetPathNameSafe(Owner))
296   Возвращает false
299 Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Verbose, TEXT("Removing '%s[%s]' from collection '%s'"), *SOComponent->GetPathName(SOComponent->GetOwner()), *LexToString(Handle), *GetPathNameSafe(Owner))
300 Объявляет — const int32 Index = CollectionEntries.IndexOfByPredicate( [&Handle](const FSmartObjectCollectionEntry& Entry) { return Entry.GetHandle() == Handle; });
306 Если (Index != INDEX_NONE)
308   Вызывает CollectionEntries.RemoveAt(Index)
309   Вызывает HandleToComponentMappings.Remove(Handle)
312 Вызывает SOComponent->InvalidateRegisteredHandle()
314 Возвращает Index != INDEX_NONE
```

<a id="sym-745668"></a>

## FSmartObjectContainer::RemoveSmartObject::__anon95ba4a850202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 302 · function

```
FSmartObjectContainer::RemoveSmartObject::__anon95ba4a850202(const FSmartObjectCollectionEntry& Entry)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — [&Handle]
303 Возвращает Entry.GetHandle() == Handle
```

<a id="sym-745669"></a>

## FSmartObjectContainer::UpdateSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 318 · function

```
bool FSmartObjectContainer::UpdateSmartObject(TNotNull<const USmartObjectComponent * > SOComponent)
```

AST · строки 318–377

```
320 Объявляет — const FSmartObjectHandle SOHandle = SOComponent->GetRegisteredHandle();
322 Если (HandleToComponentMappings.Contains(SOHandle) == false)
324   Возвращает false
327 Объявляет — FSmartObjectCollectionEntry* UpdatedEntry = CollectionEntries.FindByPredicate(UE::SmartObject::FEntryFinder(SOHandle));
329 Если (!ensureMsgf(UpdatedEntry, TEXT("FSmartObjectContainer.RegisteredIdToObjectMap contains the handle, but there's no entry for it. This is pretty serious.")))
331   Возвращает false
334 Объявляет — const FSmartObjectDefinitionReference& DefinitionReference = SOComponent->GetDefinitionReference();
335 Если (!DefinitionReference.IsValid())
337   Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Error, TEXT("Updating '%s[%s]' in collection '%s' while the SmartObjectDefinition is None. Maintaining the previous definition.") , *SOComponent->GetPathName(SOComponent->GetOwner()), *LexToString(SOHandle), *GetPathNameSafe(Owner))
339   Возвращает false
343 Объявляет — const uint32 PrevDefinitionIndex = UpdatedEntry->GetDefinitionIndex();
345 Если (DefinitionReferences.IsValidIndex(PrevDefinitionIndex) == false || DefinitionReferences[PrevDefinitionIndex] != DefinitionReference)
347   Вызывает UpdatedEntry->SetDefinitionIndex(DefinitionReferences.AddUnique(DefinitionReference))
350   Объявляет — bool bPrevDefinitionStillUsed = false;
351   Перебор — for (const FSmartObjectCollectionEntry& Entry : CollectionEntries)
353     Если (Entry.GetDefinitionIndex() == PrevDefinitionIndex)
355       Записывает в bPrevDefinitionStillUsed значение true
356       Выходит из ближайшего цикла или switch — break;
362   Объявляет — const uint32 LastIndex(DefinitionReferences.Num() - 1);
363   Если (bPrevDefinitionStillUsed == false && PrevDefinitionIndex != LastIndex)
365     Перебор — for (FSmartObjectCollectionEntry& Entry : CollectionEntries)
367       Если (Entry.GetDefinitionIndex() == LastIndex)
369         Вызывает Entry.SetDefinitionIndex(PrevDefinitionIndex)
373   Вызывает DefinitionReferences.RemoveAtSwap(PrevDefinitionIndex, EAllowShrinking::No)
376 Возвращает true
```

<a id="sym-745670"></a>

## FSmartObjectContainer::ConvertDeprecatedDefinitionsToReferences

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 379 · function

```
void FSmartObjectContainer::ConvertDeprecatedDefinitionsToReferences()
```

AST с фрагментами · строки 379–415

```
381 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Definitions_DEPRECATED.Num())
384 Вызывает DefinitionReferences.Reserve(Definitions_DEPRECATED.Num())
386 Перебор — for (const TObjectPtr<const USmartObjectDefinition>& Definition : Definitions_DEPRECATED)
388   Если (Definition)
390     Вызывает DefinitionReferences.Add(FSmartObjectDefinitionReference(Definition))
392   Иначе
394     Объявляет — const int32 DefinitionIndex = Definitions_DEPRECATED.IndexOfByKey(Definition);
395     Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Warning , TEXT("Null definition found at index (%d) in collection '%s'. Entries referring to that index will be removed and collection needs to be rebuilt and saved.") , DefinitionIndex , *GetPathNameSafe(Owner))
400     Вызывает CollectionEntries.SetNum( Algo::StableRemoveIf(CollectionEntries, [DefinitionIndex](const FSmartObjectCollectionEntry& Entry) { return Entry.GetDefinitionIndex() == DefinitionIndex; } ) )
411 Вызывает Definitions_DEPRECATED.Empty()
412 Вызывает DefinitionReferences.Shrink()
414 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-745671"></a>

## FSmartObjectContainer::ConvertDeprecatedDefinitionsToReferences::__anon95ba4a850302

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 403 · function

```
FSmartObjectContainer::ConvertDeprecatedDefinitionsToReferences::__anon95ba4a850302(const FSmartObjectCollectionEntry& Entry)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [DefinitionIndex]
404 Возвращает Entry.GetDefinitionIndex() == DefinitionIndex
```

<a id="sym-745672"></a>

## FSmartObjectContainer::ConvertDeprecatedEntries

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 417 · function

```
void FSmartObjectContainer::ConvertDeprecatedEntries()
```

AST с фрагментами · строки 417–481

```
419 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (RegisteredIdToObjectMap_DEPRECATED.Num())
422 Объявляет — bool bConversionSuccessful = true;
423 Вызывает HandleToComponentMappings.Reserve(RegisteredIdToObjectMap_DEPRECATED.Num())
425 Перебор — for (TTuple<FSmartObjectHandle, FSoftObjectPath>& HandleToPath : RegisteredIdToObjectMap_DEPRECATED)
427   Если (USmartObjectComponent* Component = Cast<USmartObjectComponent>(HandleToPath.Value.ResolveObject()))
430     Вызывает Component->ValidateGUIDForDeprecation()
431     Объявляет — FSmartObjectHandle Handle = FSmartObjectHandleFactory::CreateHandleFromComponent(Component);
432     Если (Handle.IsValid())
434       Вызывает HandleToComponentMappings.Add(Handle, Component)
435       Переходит к следующей итерации — continue;
439   Записывает в bConversionSuccessful значение false
440   Выходит из ближайшего цикла или switch — break;
443 Вызывает RegisteredIdToObjectMap_DEPRECATED.Empty()
446 Если (bConversionSuccessful)
448   Перебор — for (FSmartObjectCollectionEntry& CollectionEntry : CollectionEntries)
450     Если (USmartObjectComponent* Component = Cast<USmartObjectComponent>(CollectionEntry.Path_DEPRECATED.ResolveObject()))
453       Вызывает Component->ValidateGUIDForDeprecation()
454       Объявляет — const FSmartObjectHandle Handle = FSmartObjectHandleFactory::CreateHandleFromComponent(Component);
455       Если (Handle.IsValid())
457         Записывает в CollectionEntry.Handle значение Handle
458         Записывает в CollectionEntry.Component значение Component
459         Переходит к следующей итерации — continue;
463     Записывает в bConversionSuccessful значение false
464     Выходит из ближайшего цикла или switch — break;
468 Если (!bConversionSuccessful)
470   Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Error, TEXT("Unable to convert existing collection '%s'. Please rebuild your collections."), *GetPathNameSafe(Owner))
471   Вызывает HandleToComponentMappings.Reset()
472   Вызывает CollectionEntries.Reset()
473   Вызывает DefinitionReferences.Reset()
475 Иначе
477   Вызывает HandleToComponentMappings.Shrink()
480 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-745673"></a>

## FSmartObjectContainer::GetSmartObjectComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 484 · function

```
USmartObjectComponent * FSmartObjectContainer::GetSmartObjectComponent(const FSmartObjectHandle SmartObjectHandle) const
```

AST · строки 484–488

```
486 Объявляет — const TObjectPtr<USmartObjectComponent>* RegisteredComponent = HandleToComponentMappings.Find(SmartObjectHandle);
487 Возвращает RegisteredComponent != nullptr ? &(**RegisteredComponent) : nullptr
```

<a id="sym-745674"></a>

## FSmartObjectContainer::GetDefinitionForEntry

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 490 · function

```
const USmartObjectDefinition * FSmartObjectContainer::GetDefinitionForEntry(const FSmartObjectCollectionEntry & Entry,TNotNull<UWorld * > World) const
```

AST · строки 490–502

```
492 Объявляет — const bool bIsValidIndex = DefinitionReferences.IsValidIndex(Entry.GetDefinitionIndex());
493 Если (!bIsValidIndex)
495   Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Error, TEXT("Using invalid index (%d) to retrieve definition from collection '%s'"), Entry.GetDefinitionIndex(), *GetPathNameSafe(Owner))
496   Возвращает nullptr
499 Объявляет — const USmartObjectDefinition* Definition = DefinitionReferences[Entry.GetDefinitionIndex()].GetAssetVariation(World);
500 Вызывает ensureMsgf(Definition != nullptr, TEXT("Collection is expected to contain only valid definition entries"))
501 Возвращает Definition
```

<a id="sym-745675"></a>

## FSmartObjectContainer::ValidateDefinitions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 504 · function

```
void FSmartObjectContainer::ValidateDefinitions()
```

AST · строки 504–520

```
506 Перебор — for (const FSmartObjectDefinitionReference& DefinitionReference : DefinitionReferences)
508   Если (DefinitionReference.IsValid())
510     Вызывает DefinitionReference.GetSmartObjectDefinition()->Validate()
512   Иначе
514     Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Warning , TEXT("Null definition found at index (%d) in collection '%s'. Collection needs to be rebuilt and saved.") , DefinitionReferences.IndexOfByKey(DefinitionReference) , *GetPathNameSafe(Owner))
```

<a id="sym-745676"></a>

## ASmartObjectPersistentCollection::ASmartObjectPersistentCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 525 · function

```
ASmartObjectPersistentCollection::ASmartObjectPersistentCollection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 525–572

```
526 Инициализирует — : Super(ObjectInitializer) , SmartObjectContainer(this)
529 Записывает в PrimaryActorTick.bCanEverTick значение false
530 Записывает в bNetLoadOnClient значение false
531 Вызывает SetCanBeDamaged(false)
533 Ветка препроцессора — #if WITH_EDITORONLY_DATA
534   Записывает в bIsSpatiallyLoaded значение false
536   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
537   Записывает в RootComponent значение SpriteComponent
539   Если (!IsRunningCommandlet())
542     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> NoteTextureObject; FName ID; FText NAME; FConstructorStatics() : NoteTextureObject(TEXT("/SmartObjects/S_SmartObject")) , ID(TEXT("SmartObjects")) , NAME(NSLOCTEXT("SpriteCategory", "SmartObject", "SmartObject")) { } }
554     Объявляет — static FConstructorStatics ConstructorStatics;
556     Если (SpriteComponent)
558       Записывает в SpriteComponent->Sprite значение ConstructorStatics.NoteTextureObject.Get()
559       Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
560       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID
561       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME
562       Записывает в SpriteComponent->Mobility значение EComponentMobility::Static
565     Записывает в RenderingComponent значение CreateEditorOnlyDefaultSubobject<USmartObjectContainerRenderingComponent>(TEXT("RenderingComponent"))
566     Если (RenderingComponent)
568       Вызывает RenderingComponent->SetupAttachment(RootComponent)
```

<a id="sym-745677"></a>

## ASmartObjectPersistentCollection::ASmartObjectPersistentCollection::FConstructorStatics::FConstructorStatics

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 547 · function

```
ASmartObjectPersistentCollection::ASmartObjectPersistentCollection::FConstructorStatics::FConstructorStatics()
```

AST · строки 547–552

```
548 Инициализирует — : NoteTextureObject(TEXT("/SmartObjects/S_SmartObject")) , ID(TEXT("SmartObjects")) , NAME(NSLOCTEXT("SpriteCategory", "SmartObject", "SmartObject"))
551 Пустое тело функции.
```

<a id="sym-745678"></a>

## ASmartObjectPersistentCollection::PostLoad

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 574 · function

```
void ASmartObjectPersistentCollection::PostLoad()
```

AST · строки 574–587

```
576 Вызывает Super::PostLoad()
577 Ветка препроцессора — #if WITH_EDITORONLY_DATA
578   Объявляет — UWorld* World = GetWorld();
579   Если (World && !World->IsGameWorld())
581     Записывает в OnSmartObjectChangedDelegateHandle значение USmartObjectComponent::GetOnSmartObjectComponentChanged().AddUObject(this, &ASmartObjectPersistentCollection::OnSmartObjectComponentChanged)
584   Вызывает SmartObjectContainer.ConvertDeprecatedDefinitionsToReferences()
585   Вызывает SmartObjectContainer.ConvertDeprecatedEntries()
```

<a id="sym-745679"></a>

## ASmartObjectPersistentCollection::Destroyed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 589 · function

```
void ASmartObjectPersistentCollection::Destroyed()
```

AST · строки 589–598

```
591 Ветка препроцессора — #if WITH_EDITORONLY_DATA
592   Вызывает USmartObjectComponent::GetOnSmartObjectComponentChanged().Remove(OnSmartObjectChangedDelegateHandle)
596 Вызывает UnregisterWithSubsystem(ANSI_TO_TCHAR(__FUNCTION__))
597 Вызывает Super::Destroyed()
```

<a id="sym-745680"></a>

## ASmartObjectPersistentCollection::EndPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 600 · function

```
void ASmartObjectPersistentCollection::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 600–605

```
603 Вызывает UnregisterWithSubsystem(ANSI_TO_TCHAR(__FUNCTION__))
604 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-745681"></a>

## ASmartObjectPersistentCollection::PostActorCreated

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 607 · function

```
void ASmartObjectPersistentCollection::PostActorCreated()
```

AST · строки 607–612

```
610 Вызывает Super::PostActorCreated()
611 Вызывает RegisterWithSubsystem(ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-745682"></a>

## ASmartObjectPersistentCollection::PreRegisterAllComponents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 614 · function

```
void ASmartObjectPersistentCollection::PreRegisterAllComponents()
```

AST · строки 614–627

```
616 Вызывает Super::PreRegisterAllComponents()
619 Если (const ULevel* Level = GetLevel())
622   Если (Level->bIsAssociatingLevel)
624     Вызывает RegisterWithSubsystem(ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-745683"></a>

## ASmartObjectPersistentCollection::PostUnregisterAllComponents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 629 · function

```
void ASmartObjectPersistentCollection::PostUnregisterAllComponents()
```

AST · строки 629–642

```
632 Если (const ULevel* Level = GetLevel())
635   Если (Level->bIsDisassociatingLevel)
637     Вызывает UnregisterWithSubsystem(ANSI_TO_TCHAR(__FUNCTION__))
641 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-745684"></a>

## ASmartObjectPersistentCollection::RegisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 644 · function

```
bool ASmartObjectPersistentCollection::RegisterWithSubsystem(const FString & Context)
```

AST · строки 644–670

```
646 Если (bRegistered)
648   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("'%s' %s - Failed: already registered"), *GetPathName(), *Context)
649   Возвращает false
652 Если (HasAnyFlags(RF_ClassDefaultObject))
654   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("'%s' %s - Failed: ignoring default object"), *GetPathName(), *Context)
655   Возвращает false
658 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(GetWorld());
659 Если (SmartObjectSubsystem == nullptr)
663   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("'%s' %s - Failed: unable to find smart object subsystem"), *GetPathName(), *Context)
664   Возвращает false
667 Объявляет — const ESmartObjectCollectionRegistrationResult Result = SmartObjectSubsystem->RegisterCollection(*this);
668 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("'%s' %s - %s"), *GetPathName(), *Context, *UEnum::GetValueAsString(Result))
669 Возвращает true
```

<a id="sym-745685"></a>

## ASmartObjectPersistentCollection::UnregisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 672 · function

```
bool ASmartObjectPersistentCollection::UnregisterWithSubsystem(const FString & Context)
```

AST · строки 672–690

```
674 Если (!bRegistered)
676   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("'%s' %s - Failed: not registered"), *GetPathName(), *Context)
677   Возвращает false
680 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(GetWorld());
681 Если (SmartObjectSubsystem == nullptr)
683   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("'%s' %s - Failed: unable to find smart object subsystem"), *GetPathName(), *Context)
684   Возвращает false
687 Вызывает SmartObjectSubsystem->UnregisterCollection(*this)
688 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("'%s' %s - Succeeded"), *GetPathName(), *Context)
689 Возвращает true
```

<a id="sym-745686"></a>

## ASmartObjectPersistentCollection::OnRegistered

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 692 · function

```
void ASmartObjectPersistentCollection::OnRegistered()
```

Выполняет присваивание bRegistered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 692–695

```
694 Записывает в bRegistered значение true
```

<a id="sym-745687"></a>

## ASmartObjectPersistentCollection::OnUnregistered

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 697 · function

```
void ASmartObjectPersistentCollection::OnUnregistered()
```

Выполняет присваивание bRegistered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 697–700

```
699 Записывает в bRegistered значение false
```

<a id="sym-745688"></a>

## ASmartObjectPersistentCollection::PostEditUndo

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 703 · function

```
void ASmartObjectPersistentCollection::PostEditUndo()
```

AST · строки 703–715

```
705 Вызывает Super::PostEditUndo()
707 Если (IsPendingKillPending())
709   Вызывает UnregisterWithSubsystem(ANSI_TO_TCHAR(__FUNCTION__))
711 Иначе
713   Вызывает RegisterWithSubsystem(ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-745689"></a>

## ASmartObjectPersistentCollection::ClearCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 717 · function

```
void ASmartObjectPersistentCollection::ClearCollection()
```

AST · строки 717–725

```
719 Если (SmartObjectContainer.IsEmpty() == false)
721   Вызывает ResetCollection()
722   Вызывает MarkPackageDirty()
723   Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-745690"></a>

## ASmartObjectPersistentCollection::RebuildCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 727 · function

```
void ASmartObjectPersistentCollection::RebuildCollection()
```

AST · строки 727–746

```
729 Если (USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(GetWorld()))
731   Объявляет — const uint32 CollectionHash = GetTypeHash(SmartObjectContainer);
733   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Rebuilding collection '%s' from component list"), *GetPathName())
735   Вызывает ResetCollection(SmartObjectContainer.CollectionEntries.Num())
737   Вызывает SmartObjectSubsystem->PopulateCollection(*this)
739   Если (GetTypeHash(SmartObjectContainer) != CollectionHash)
742     Вызывает MarkPackageDirty()
743     Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-745691"></a>

## ASmartObjectPersistentCollection::AppendToCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 748 · function

```
void ASmartObjectPersistentCollection::AppendToCollection(const TConstArrayView<USmartObjectComponent * > InComponents)
```

AST · строки 748–792

```
750 Объявляет — UWorld* World = GetWorld();
751 Вызывает check(World)
753 Цикл — for (int ComponentIndex = 0; ComponentIndex < InComponents.Num(); ++ComponentIndex)
755   Объявляет — USmartObjectComponent* const Component = InComponents[ComponentIndex];
757   Если (Component != nullptr)
759     Если (Component->GetRegisteredHandle().IsValid() == false || Component->GetRegistrationType() == ESmartObjectRegistrationType::Dynamic)
761       Вызывает Component->InvalidateRegisteredHandle()
763       Объявляет — const FSmartObjectHandle Handle = FSmartObjectHandleFactory::CreateHandleFromComponent(Component);
764       Объявляет — const FSmartObjectCollectionEntry* Entry = SmartObjectContainer.AddSmartObjectInternal(Handle, Component);
765       Вызывает check(Entry)
766       Вызывает Component->SetRegisteredHandle(Entry->GetHandle(), ESmartObjectRegistrationType::BindToExistingInstance)
769     Иначе
769       Если (InComponents.IsValidIndex(ComponentIndex + 1) && MakeArrayView(&InComponents[ComponentIndex + 1], InComponents.Num() - (ComponentIndex + 1)).Find(Component) != INDEX_NONE)
772         Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Warning, TEXT("%s: found '%s' duplicates while adding component array to %s.") , ANSI_TO_TCHAR(__FUNCTION__), *Component->GetPathName(Component->GetOwner()), *GetPathName())
775       Иначе
775         Если (SmartObjectContainer.CollectionEntries.ContainsByPredicate(UE::SmartObject::FEntryFinder(Component->GetRegisteredHandle())))
778           Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Verbose, TEXT("%s: Attempting to add '%s' to collection '%s', but it has already been added previously.") , ANSI_TO_TCHAR(__FUNCTION__), *Component->GetPathName(Component->GetOwner()), *GetPathName())
781         Иначе
783           Вызывает UE_VLOG_UELOG(Owner, LogSmartObject, Warning, TEXT("%s: Attempting to add '%s' to collection '%s', but it has already been added to a different container.") , ANSI_TO_TCHAR(__FUNCTION__), *Component->GetPathName(Component->GetOwner()), *GetPathName())
789 Вызывает SmartObjectContainer.CollectionEntries.Shrink()
790 Вызывает SmartObjectContainer.HandleToComponentMappings.Shrink()
791 Вызывает SmartObjectContainer.DefinitionReferences.Shrink()
```

<a id="sym-745692"></a>

## ASmartObjectPersistentCollection::ResetCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 794 · function

```
void ASmartObjectPersistentCollection::ResetCollection(const int32 ExpectedNumElements)
```

AST · строки 794–809

```
796 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Resetting collection '%s'"), *GetPathName())
798 Записывает в SmartObjectContainer.Bounds значение FBox(ForceInitToZero)
799 Перебор — for (FSmartObjectCollectionEntry& Entry : SmartObjectContainer.CollectionEntries)
801   Если (USmartObjectComponent* Component = Entry.GetComponent())
803     Вызывает Component->InvalidateRegisteredHandle()
806 Вызывает SmartObjectContainer.CollectionEntries.Reset(ExpectedNumElements)
807 Вызывает SmartObjectContainer.HandleToComponentMappings.Empty(ExpectedNumElements)
808 Вызывает SmartObjectContainer.DefinitionReferences.Reset()
```

<a id="sym-745693"></a>

## ASmartObjectPersistentCollection::OnSmartObjectComponentChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPersistentCollection.cpp, строка 811 · function

```
void ASmartObjectPersistentCollection::OnSmartObjectComponentChanged(TNotNull<const USmartObjectComponent * > Instance)
```

AST · строки 811–817

```
813 Если (bUpdateCollectionOnSmartObjectsChange)
815   Вызывает SmartObjectContainer.UpdateSmartObject(Instance)
```

<a id="sym-745694"></a>

## FSmartObjectEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 18 · prototype

```
FSmartObjectEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-745695"></a>

## FSmartObjectEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 19 · function

```
FSmartObjectEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment(const FProperty * InProperty,const FName InPropertyName,const int32 InArrayIndex=INDEX_NONE)
```

AST · строки 19–24

```
20 Инициализирует — : Property(InProperty) , PropertyName(InPropertyName) , ArrayIndex(InArrayIndex)
23 Пустое тело функции.
```

<a id="sym-745696"></a>

## FSmartObjectEditPropertyPath::FSmartObjectEditPropertyPath

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 32 · prototype

```
FSmartObjectEditPropertyPath::FSmartObjectEditPropertyPath()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-745697"></a>

## FSmartObjectEditPropertyPath::FSmartObjectEditPropertyPath

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 35 · function

```
FSmartObjectEditPropertyPath::FSmartObjectEditPropertyPath(const UStruct * BaseStruct,const FString & InPath)
```

AST · строки 35–70

```
37 Объявляет — TArray<FString> PathSegments;
38 Вызывает InPath.ParseIntoArray(PathSegments, TEXT("."))
40 Объявляет — const UStruct* CurrBase = BaseStruct;
41 Перебор — for (const FString& Segment : PathSegments)
43   Вызывает check(CurrBase)
44   Объявляет — const FName PropertyName(Segment);
45   Если (const FProperty* Property = CurrBase->FindPropertyByName(PropertyName))
47     Вызывает Path.Emplace(Property, PropertyName)
49     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
51       Записывает в Property значение ArrayProperty->Inner
54     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
56       Записывает в CurrBase значение StructProperty->Struct
58     Иначе
58       Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
60         Записывает в CurrBase значение ObjectProperty->PropertyClass
63   Иначе
65     Вызывает checkf(false, TEXT("Path %s id not part of type %s."), *InPath, *GetNameSafe(BaseStruct))
66     Вызывает Path.Reset()
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-745698"></a>

## FSmartObjectEditPropertyPath::FSmartObjectEditPropertyPath

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 73 · function

```
FSmartObjectEditPropertyPath::FSmartObjectEditPropertyPath(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 73–86

```
75 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* PropertyNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
76 Цикл с условием — while (PropertyNode != nullptr)
78   Если (FProperty* Property = PropertyNode->GetValue())
80     Объявляет — const FName PropertyName = Property->GetFName();
81     Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
82     Вызывает Path.Emplace(Property, PropertyName, ArrayIndex)
84   Записывает в PropertyNode значение PropertyNode->GetNextNode()
```

<a id="sym-745699"></a>

## FSmartObjectEditPropertyPath::ContainsPath

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 89 · function

```
bool FSmartObjectEditPropertyPath::ContainsPath(const FSmartObjectEditPropertyPath & InPath) const
```

AST · строки 89–104

```
91 Если (InPath.Path.Num() > Path.Num())
93   Возвращает false
96 Перебор — for (TConstEnumerateRef<FStateTreeEditPropertySegment> Segment : EnumerateRange(InPath.Path))
98   Если (Segment->PropertyName != Path[Segment.GetIndex()].PropertyName)
100     Возвращает false
103 Возвращает true
```

<a id="sym-745700"></a>

## FSmartObjectEditPropertyPath::IsPathExact

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 107 · function

```
bool FSmartObjectEditPropertyPath::IsPathExact(const FSmartObjectEditPropertyPath & InPath) const
```

AST · строки 107–122

```
109 Если (InPath.Path.Num() != Path.Num())
111   Возвращает false
114 Перебор — for (TConstEnumerateRef<FStateTreeEditPropertySegment> Segment : EnumerateRange(InPath.Path))
116   Если (Segment->PropertyName != Path[Segment.GetIndex()].PropertyName)
118     Возвращает false
121 Возвращает true
```

<a id="sym-745701"></a>

## FSmartObjectEditPropertyPath::GetPropertyArrayIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectPropertyHelpers.h, строка 125 · function

```
int32 FSmartObjectEditPropertyPath::GetPropertyArrayIndex(const FSmartObjectEditPropertyPath & InPath) const
```

AST · строки 125–128

```
127 Возвращает ContainsPath(InPath) ? Path[InPath.Path.Num() - 1].ArrayIndex : INDEX_NONE
```

<a id="sym-745702"></a>

## FSORenderingSceneProxy::GetTypeHash

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRenderingComponent.cpp, строка 19 · function

```
SIZE_T FSORenderingSceneProxy::GetTypeHash() const
```

AST · строки 19–23

```
21 Объявляет — static size_t UniquePointer;
22 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-745703"></a>

## FSORenderingSceneProxy::FSORenderingSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRenderingComponent.cpp, строка 26 · function

```
FSORenderingSceneProxy::FSORenderingSceneProxy(const USmartObjectRenderingComponent & InComponent)
```

AST · строки 26–85

```
27 Инициализирует — : FDebugRenderSceneProxy(&InComponent)
29 Объявляет — const AActor* Owner = InComponent.GetOwner();
30 Если (Owner == nullptr)
32   Завершает вызов без значения
35 Объявляет — const USmartObjectComponent* SOComp = Owner->FindComponentByClass<USmartObjectComponent>();
36 Если (SOComp == nullptr || SOComp->GetDefinition() == nullptr)
38   Завершает вызов без значения
41 Объявляет — const USmartObjectDefinition* Definition = SOComp->GetDefinition();
42 Если (Definition == nullptr)
44   Завершает вызов без значения
50 Записывает в bDrawEvenIfNotSelected значение !Owner->HasAnyFlags(RF_WasLoaded)
52 Объявляет — constexpr float DebugCylinderRadius = 40.f;
53 Объявляет — constexpr float DebugCylinderHalfHeight = 100.f;
54 Объявляет — FColor DebugColor = FColor::Yellow;
55 Объявляет — ESmartObjectSlotShape SlotShape = ESmartObjectSlotShape::Circle;
56 Объявляет — float SlotSize = DebugCylinderRadius;
58 Объявляет — const FTransform OwnerLocalToWorld = SOComp->GetComponentTransform();
60 Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> Slots(Definition->GetSlots());
61 Цикл — for (int32 Index = 0; Index < Slots.Num(); Index++)
63   Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = Slots[Index];
64   Объявляет — const FTransform Transform = Definition->GetSlotWorldTransform(Index, OwnerLocalToWorld);
66   Ветка препроцессора — #if WITH_EDITORONLY_DATA
67     Записывает в DebugColor значение SlotDefinition.DEBUG_DrawColor
68     Записывает в SlotShape значение SlotDefinition.DEBUG_DrawShape
69     Записывает в SlotSize значение SlotDefinition.DEBUG_DrawSize
72   Объявляет — const FVector DebugPosition = Transform.GetLocation();
73   Объявляет — const FVector Direction = Transform.GetRotation().GetForwardVector();
74   Если (SlotShape == ESmartObjectSlotShape::Circle)
76     Вызывает Cylinders.Emplace(DebugPosition, FVector::UpVector, SlotSize, DebugCylinderHalfHeight, DebugColor)
78   Иначе
78     Если (SlotShape == ESmartObjectSlotShape::Rectangle)
80       Вызывает Boxes.Emplace(FBox(FVector(-SlotSize,-SlotSize,0), FVector(SlotSize,SlotSize,DebugCylinderHalfHeight)), DebugColor, Transform)
83   Вызывает ArrowLines.Emplace(DebugPosition, DebugPosition + Direction * 2.0f * SlotSize, DebugColor)
```

<a id="sym-745704"></a>

## FSORenderingSceneProxy::GetViewRelevance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRenderingComponent.cpp, строка 87 · function

```
FPrimitiveViewRelevance FSORenderingSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 87–95

```
89 Объявляет — FPrimitiveViewRelevance Result;
90 Записывает в Result.bDrawRelevance значение IsShown(View) && (IsSelected() || bDrawEvenIfNotSelected)
91 Записывает в Result.bDynamicRelevance значение true
93 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = IsShown(View)
94 Возвращает Result
```

<a id="sym-745705"></a>

## USmartObjectRenderingComponent::USmartObjectRenderingComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRenderingComponent.cpp, строка 103 · function

```
USmartObjectRenderingComponent::USmartObjectRenderingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 103–114

```
104 Инициализирует — : Super(ObjectInitializer)
107 Записывает в Mobility значение EComponentMobility::Stationary
109 Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
111 Записывает в bIsEditorOnly значение true
113 Вызывает SetGenerateOverlapEvents(false)
```

<a id="sym-745706"></a>

## USmartObjectRenderingComponent::CreateSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRenderingComponent.cpp, строка 116 · function

```
FPrimitiveSceneProxy * USmartObjectRenderingComponent::CreateSceneProxy()
```

AST · строки 116–119

```
118 Возвращает new FSORenderingSceneProxy(*this)
```

<a id="sym-745707"></a>

## USmartObjectRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRenderingComponent.cpp, строка 121 · function

```
FBoxSphereBounds USmartObjectRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 121–143

```
123 Объявляет — FBox BoundingBox(EForceInit::ForceInitToZero);
125 Если (HasAnyFlags(RF_BeginDestroyed) == false && GetAttachParent() != nullptr)
127   Объявляет — const USmartObjectComponent* SOComp = nullptr;
129   Объявляет — const AActor* Owner = GetOwner();
130   Если (Owner)
132     Обновляет BoundingBox операцией += с Owner->GetActorLocation()
133     Записывает в SOComp значение Owner->FindComponentByClass<USmartObjectComponent>()
136   Если (SOComp)
138     Обновляет BoundingBox операцией += с SOComp->GetSmartObjectBounds()
142 Возвращает FBoxSphereBounds(BoundingBox)
```

<a id="sym-745708"></a>

## USmartObjectRenderingComponent::PostEditChangeProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRenderingComponent.cpp, строка 146 · function

```
void USmartObjectRenderingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 146–157

```
148 Объявляет — const FName SmartObjectsName = TEXT("SmartObjects");
150 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
152 Если (PropertyChangedEvent.Property && FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property) == SmartObjectsName)
155   Вызывает MarkRenderStateDirty()
```

<a id="sym-745709"></a>

## UE::SmartObject::GetMaskForEnabledReasonTag

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 15 · function

```
uint16 UE::SmartObject::GetMaskForEnabledReasonTag(const FGameplayTag Tag)
```

AST · строки 15–27

```
17 Объявляет — int32 Index = GEnabledReasonTags.IndexOfByKey(Tag);
18 Если (Index == INDEX_NONE)
20   Вызывает checkf(GEnabledReasonTags.Num() <= FSmartObjectRuntime::MaxNumDisableFlags, TEXT("Too many different Tags were used to control smart object enabled state. You need to limit to %d or change to a larger type for DisableFlags in FSmartObjectRuntime."), FSmartObjectRuntime::MaxNumDisableFlags)
24   Записывает в Index значение GEnabledReasonTags.Add(Tag)
26 Возвращает static_cast<uint16>(1 << Index)
```

<a id="sym-745710"></a>

## FSmartObjectRuntime::FSmartObjectRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 33 · function

```
FSmartObjectRuntime::FSmartObjectRuntime(const USmartObjectDefinition & InDefinition)
```

AST · строки 33–36

```
34 Инициализирует — : Definition(&InDefinition)
35 Пустое тело функции.
```

<a id="sym-745711"></a>

## FSmartObjectRuntime::IsEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 38 · function

```
bool FSmartObjectRuntime::IsEnabledForReason(const FGameplayTag ReasonTag) const
```

AST · строки 38–47

```
40 Если (ensureMsgf(ReasonTag.IsValid(), TEXT("%hs expects a valid tag. If the intent is to test the enabled state regardless of the reason use IsEnabled() instead."), __FUNCTION__))
42   Объявляет — const uint16 TagMask = UE::SmartObject::GetMaskForEnabledReasonTag(ReasonTag);
43   Возвращает (DisableFlags & TagMask) == 0
46 Возвращает DisableFlags == 0
```

<a id="sym-745712"></a>

## FSmartObjectRuntime::SetEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 49 · function

```
void FSmartObjectRuntime::SetEnabled(const bool bEnabled,const uint16 ReasonMask)
```

AST · строки 49–61

```
51 Если (bEnabled)
54   Обновляет DisableFlags операцией &= с ~ReasonMask
56 Иначе
59   Обновляет DisableFlags операцией |= с ReasonMask
```

<a id="sym-745713"></a>

## FSmartObjectRuntime::SetEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 63 · function

```
void FSmartObjectRuntime::SetEnabled(const FGameplayTag ReasonTag,const bool bEnabled)
```

AST · строки 63–70

```
65 Если (ensureMsgf(ReasonTag.IsValid(), TEXT("%hs expects a valid tag."), __FUNCTION__))
67   Объявляет — const uint16 ReasonMask = UE::SmartObject::GetMaskForEnabledReasonTag(ReasonTag);
68   Вызывает SetEnabled(bEnabled, ReasonMask)
```

<a id="sym-745714"></a>

## FSmartObjectRuntime::ResolveOwnerActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 72 · function

```
bool FSmartObjectRuntime::ResolveOwnerActor() const
```

AST · строки 72–95

```
74 Если (OwnerComponent.IsExplicitlyNull())
76   Если (const FSmartObjectActorOwnerData* ActorOwnerData = OwnerData.GetPtr<const FSmartObjectActorOwnerData>())
82     Если (ActorOwnerData->Handle.FetchActor() != nullptr)
84       Вызывает ensureMsgf(!OwnerComponent.IsExplicitlyNull(), TEXT("Successfully resolved actor is expected to register its smartobject component for '%s'."), *LexToString(GetRegisteredHandle()))
85       Возвращает true
90   Возвращает false
94 Возвращает true
```

<a id="sym-745715"></a>

## FSmartObjectRuntime::GetOwnerActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 97 · function

```
AActor * FSmartObjectRuntime::GetOwnerActor(const ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated) const
```

AST · строки 97–101

```
99 Объявляет — const USmartObjectComponent* Component = GetOwnerComponent(TrySpawnActorIfDehydrated);
100 Возвращает Component != nullptr ? Component->GetOwner() : nullptr
```

<a id="sym-745716"></a>

## FSmartObjectRuntime::GetOwnerComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 103 · function

```
USmartObjectComponent * FSmartObjectRuntime::GetOwnerComponent(const ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated) const
```

AST · строки 103–111

```
105 Если (TrySpawnActorIfDehydrated == ETrySpawnActorIfDehydrated::Yes)
107   Вызывает ResolveOwnerActor()
110 Возвращает OwnerComponent.Get()
```

<a id="sym-745717"></a>

## FSmartObjectRuntime::DebugGetDisableFlagsString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 114 · function

```
FString FSmartObjectRuntime::DebugGetDisableFlagsString() const
```

AST · строки 114–128

```
116 Объявляет — TStringBuilder<256> DisableFlagsStringBuilder;
117 Цикл — for (int TagIndex = 0; TagIndex < MaxNumDisableFlags; ++TagIndex)
119   Объявляет — const uint16 TagMask = (uint16)(1 << TagIndex);
120   Если (!!(DisableFlags & TagMask))
122     Вызывает check(UE::SmartObject::GEnabledReasonTags.IsValidIndex(TagIndex))
123     Обновляет DisableFlagsStringBuilder операцией += с DisableFlagsStringBuilder.Len() ? TEXT(", ") : TEXT("Disabled by: ")
124     Обновляет DisableFlagsStringBuilder операцией += с UE::SmartObject::GEnabledReasonTags[TagIndex].ToString()
127 Возвращает FString(DisableFlagsStringBuilder)
```

<a id="sym-745718"></a>

## FSmartObjectRuntimeSlot::Claim

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 134 · function

```
bool FSmartObjectRuntimeSlot::Claim(const FSmartObjectUserHandle & InUser,ESmartObjectClaimPriority ClaimPriority)
```

AST · строки 134–144

```
136 Если (CanBeClaimed(ClaimPriority))
138   Записывает в State значение ESmartObjectSlotState::Claimed
139   Записывает в User значение InUser
140   Записывает в ClaimedPriority значение ClaimPriority
141   Возвращает true
143 Возвращает false
```

<a id="sym-745719"></a>

## FSmartObjectRuntimeSlot::Release

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectRuntime.cpp, строка 146 · function

```
bool FSmartObjectRuntimeSlot::Release(const FSmartObjectClaimHandle & ClaimHandle,const bool bAborted)
```

AST · строки 146–181

```
148 Если (!ensureMsgf(ClaimHandle.IsValid(), TEXT("Attempting to release a slot using an invalid handle: %s"), *LexToString(ClaimHandle)))
150   Возвращает false
153 Объявляет — bool bReleased = false;
155 Если (State != ESmartObjectSlotState::Claimed && State != ESmartObjectSlotState::Occupied)
157   Вызывает UE_LOGF(LogSmartObject, Error, "Expected slot state is 'Claimed' or 'Occupied' but current state is '%ls'. Slot will not be released", *UEnum::GetValueAsString(State))
160 Иначе
160   Если (ClaimHandle.UserHandle != User)
162     Вызывает UE_LOGF(LogSmartObject, Error, "User '%ls' is trying to release slot claimed or used by other user '%ls'. Slot will not be released", *LexToString(ClaimHandle.UserHandle), *LexToString(User))
165   Иначе
167     Если (bAborted)
169       Объявляет — const bool bFunctionWasExecuted = OnSlotInvalidatedDelegate.ExecuteIfBound(ClaimHandle, State);
170       Вызывает UE_LOGF(LogSmartObject, Verbose, "Slot invalidated callback was%lscalled for %ls", bFunctionWasExecuted ? TEXT(" ") : TEXT(" not "), *LexToString(ClaimHandle))
173     Записывает в State значение ESmartObjectSlotState::Free
174     Вызывает User.Invalidate()
175     Вызывает UserData.Reset()
176     Записывает в ClaimedPriority значение ESmartObjectClaimPriority::None
177     Записывает в bReleased значение true
180 Возвращает bReleased
```

<a id="sym-745720"></a>

## UE::SmartObject::__anonaecdb9770102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 71 · function

```
UE::SmartObject::__anonaecdb9770102(const TArray<FString>& Args, const UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 71–88

```
70 Захват лямбды — []
72 Если (const USmartObjectSubsystem* Subsystem = World->GetSubsystem<USmartObjectSubsystem>())
74   Объявляет — const TMap<FSmartObjectHandle, FSmartObjectRuntime>& RuntimeSmartObjects = Subsystem->DebugGetRuntimeObjects();
75   Перебор — for (auto& RuntimeSmartObjectEntry : RuntimeSmartObjects)
77     Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("Handle: [%s] Component:'%s'"), *LexToString(RuntimeSmartObjectEntry.Key), *GetNameSafe(RuntimeSmartObjectEntry.Value.GetOwnerComponent(ETrySpawnActorIfDehydrated::No)))
82   Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("Total: %d elements"), RuntimeSmartObjects.Num())
84 Иначе
86   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed since it was unable to access the SmartObject subsystem"))
```

<a id="sym-745721"></a>

## UE::SmartObject::Debug::__anonaecdb9770202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 98 · function

```
UE::SmartObject::Debug::__anonaecdb9770202(const UWorld* InWorld)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — []
99 Если (USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(InWorld))
101   Вызывает Subsystem->DebugRegisterAllSmartObjects()
```

<a id="sym-745722"></a>

## UE::SmartObject::Debug::__anonaecdb9770302

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 111 · function

```
UE::SmartObject::Debug::__anonaecdb9770302(const UWorld* InWorld)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — []
112 Если (USmartObjectSubsystem* Subsystem = USmartObjectSubsystem::GetCurrent(InWorld))
114   Вызывает Subsystem->DebugUnregisterAllSmartObjects()
```

<a id="sym-745723"></a>

## UE::SmartObject::DebugGetComponentName

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 121 · function

```
FString UE::SmartObject::DebugGetComponentName(const TNotNull<const USmartObjectComponent * > SmartObjectComponent)
```

AST · строки 121–127

```
123 Объявляет — const AActor* Owner = SmartObjectComponent->GetOwner();
124 Возвращает SmartObjectComponent->GetFullName(Owner != nullptr ? Owner->GetOwner() // Get path relative to the owner's owner to get a good compromise between not enough and too many details : nullptr)
```

<a id="sym-745724"></a>

## FSmartObjectValidationContext::Init

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 161 · function

```
bool FSmartObjectValidationContext::Init(const UWorld * World,const FSmartObjectSlotEntranceLocationRequest & Request,const AActor * SmartObjectActor)
```

AST · строки 161–277

```
163 Объявляет — const UObject* LogOwner = USmartObjectSubsystem::GetCurrent(World);
164 Если (!LogOwner)
166   Записывает в LogOwner значение World
169 Объявляет — TSubclassOf<USmartObjectSlotValidationFilter> ValidationFilterClass = Request.ValidationFilter;
171 Записывает в NavigationData значение Request.NavigationData
173 Если (Request.UserActor)
176   Если (!ValidationFilterClass.Get())
178     Если (const USmartObjectUserComponent* UserComponent = Request.UserActor->GetComponentByClass<USmartObjectUserComponent>())
180       Записывает в ValidationFilterClass значение UserComponent->GetValidationFilter()
184   Если (!NavigationData)
186     Записывает в NavigationData значение UE::SmartObject::Annotations::GetNavDataForActor(*World, Request.UserActor)
190 Если (ValidationFilterClass.Get())
192   Записывает в ValidationFilter значение ValidationFilterClass.GetDefaultObject()
194 Иначе
196   Вызывает UE_VLOG_UELOG(LogOwner, LogSmartObject, Log, TEXT("%hs: no validation filter provided for user actor %s, using default filter"), __FUNCTION__, *GetNameSafe(Request.UserActor))
199   Записывает в ValidationFilter значение GetDefault<USmartObjectSlotValidationFilter>()
202 Вызывает check(ValidationFilter)
203 Записывает в ValidationParams значение &ValidationFilter->GetValidationParams(Request.LocationType)
205 Объявляет — const bool bRequiresValidUserCapsule = Request.bCheckSlotLocationOverlap || Request.bCheckEntranceLocationOverlap;
206 Если (bRequiresValidUserCapsule)
208   Если (Request.UserCapsuleParams.IsValid())
210     Записывает в UserCapsuleParams значение ValidationParams->GetUserCapsule(Request.UserCapsuleParams)
212   Иначе
212     Если (Request.UserActor)
214       Если (!ValidationParams->GetUserCapsuleForActor(*Request.UserActor, UserCapsuleParams))
216         Вызывает UE_VLOG_UELOG(LogOwner, LogSmartObject, Error, TEXT("%hs: Could not resolve user capsule size. Failed to access navigation parameters for user actor %s."), __FUNCTION__, *GetNameSafe(Request.UserActor))
219         Возвращает false
222     Иначе
225       Записывает в UserCapsuleParams значение ValidationParams->GetUserCapsule()
230 Если (Request.bProjectNavigationLocation)
232   Если (!NavigationData)
234     Вызывает UE_VLOG_UELOG(LogOwner, LogSmartObject, Error, TEXT("%hs: ProjectNavigationLocation is requested, expecting valid navigation data, NavigationData is not set."), __FUNCTION__)
237     Возвращает false
241   Если (ValidationParams->GetNavigationFilter().Get())
243     Записывает в NavigationFilter значение UNavigationQueryFilter::GetQueryFilter(*NavigationData, Request.UserActor, ValidationParams->GetNavigationFilter())
244     Если (!NavigationFilter.IsValid())
246       Вызывает UE_VLOG_UELOG(LogOwner, LogSmartObject, Error, TEXT("%hs: Navigation filter was specified was failed to resolve it."), __FUNCTION__)
249       Возвращает false
254 Записывает в NavigationSearchExtents значение FVector(ValidationParams->GetSearchExtents())
256 Записывает в GroundTraceParams значение ValidationParams->GetGroundTraceParameters()
257 Записывает в TransitionTraceParams значение ValidationParams->GetTransitionTraceParameters()
259 Записывает в GroundTraceQueryParams значение FCollisionQueryParams(SCENE_QUERY_STAT(SmartObjectTrace), GroundTraceParams.bTraceComplex)
260 Записывает в TransitionTraceQueryParams значение FCollisionQueryParams(SCENE_QUERY_STAT(SmartObjectTrace), TransitionTraceParams.bTraceComplex)
262 Записывает в GroundTraceQueryParams.bIgnoreTouches значение true
263 Записывает в TransitionTraceQueryParams.bIgnoreTouches значение true
265 Если (SmartObjectActor)
267   Вызывает GroundTraceQueryParams.AddIgnoredActor(SmartObjectActor)
268   Вызывает TransitionTraceQueryParams.AddIgnoredActor(SmartObjectActor)
270 Если (Request.UserActor)
272   Вызывает GroundTraceQueryParams.AddIgnoredActor(Request.UserActor)
273   Вызывает TransitionTraceQueryParams.AddIgnoredActor(Request.UserActor)
276 Возвращает true
```

<a id="sym-745725"></a>

## USmartObjectSubsystem::USmartObjectSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 326 · function

```
USmartObjectSubsystem::USmartObjectSubsystem()
```

AST · строки 326–329

```
327 Инициализирует — : SmartObjectContainer(this)
328 Пустое тело функции.
```

<a id="sym-745726"></a>

## USmartObjectSubsystem::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 331 · function

```
void USmartObjectSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 331–338

```
333 Вызывает Super::Initialize(Collection)
337 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(Collection, GetClass(), UE::Mass::FSubsystemTypeTraits::Make<USmartObjectSubsystem>())
```

<a id="sym-745727"></a>

## USmartObjectSubsystem::OnWorldComponentsUpdated

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 340 · function

```
void USmartObjectSubsystem::OnWorldComponentsUpdated(UWorld & World)
```

AST · строки 340–387

```
342 Ветка препроцессора — #if WITH_EDITORONLY_DATA
343   Записывает в bIsPartitionedWorld значение World.IsPartitionedWorld()
347 Вызывает UE_CVLOG_UELOG(!SpacePartitionClassName.IsValid(), this, LogSmartObject, Error, TEXT("A valid space partition class name is required."))
348 Если (SpacePartitionClassName.IsValid())
350   Записывает в SpacePartitionClass значение LoadClass<USmartObjectSpacePartition>(nullptr, *SpacePartitionClassName.ToString())
351   Вызывает UE_CVLOG_UELOG(*SpacePartitionClass == nullptr, this, LogSmartObject, Error, TEXT("Unable to load class %s"), *SpacePartitionClassName.ToString())
355 Если (SpacePartitionClass.Get() == nullptr)
357   Записывает в SpacePartitionClassName значение FSoftClassPath(USmartObjectHashGrid::StaticClass())
358   Записывает в SpacePartitionClass значение USmartObjectHashGrid::StaticClass()
359   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Warning, TEXT("Using default class %s"), *SpacePartitionClassName.ToString())
362 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
364   Если (RenderingActor == nullptr)
366     Объявляет — FActorSpawnParameters SpawnInfo;
367     Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
368     Записывает в RenderingActor значение World.SpawnActor<ASmartObjectSubsystemRenderingActor>(SpawnInfo)
373 Вызывает RegisterCollectionInstances()
375 Ветка препроцессора — #if WITH_EDITOR
376   Если (!World.IsGameWorld() && bAutoInitializeEditorInstances)
382     Вызывает SmartObjectContainer.SetBounds(ComputeBounds(World))
384     Вызывает InitializeRuntime()
```

<a id="sym-745728"></a>

## USmartObjectSubsystem::GetCurrent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 389 · function

```
USmartObjectSubsystem * USmartObjectSubsystem::GetCurrent(const UWorld * World)
```

AST · строки 389–392

```
391 Возвращает UWorld::GetSubsystem<USmartObjectSubsystem>(World)
```

<a id="sym-745729"></a>

## USmartObjectSubsystem::AddComponentToSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 394 · function

```
FSmartObjectRuntime * USmartObjectSubsystem::AddComponentToSimulationInternal(TNotNull<USmartObjectComponent * > SmartObjectComponent,const FSmartObjectCollectionEntry & NewEntry)
```

AST · строки 394–407

```
399 Вызывает checkf(SmartObjectComponent->GetDefinition() != nullptr, TEXT("Shouldn't reach this point with an invalid definition asset"))
401 Объявляет — FSmartObjectRuntime* SmartObjectRuntime = AddCollectionEntryToSimulationInternal(NewEntry, *SmartObjectComponent->GetDefinition(), SmartObjectComponent);
402 Если (SmartObjectRuntime != nullptr)
404   Вызывает BindComponentToSimulationInternal(SmartObjectComponent, *SmartObjectRuntime)
406 Возвращает SmartObjectRuntime
```

<a id="sym-745730"></a>

## USmartObjectSubsystem::UpdateSmartObjectTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 409 · function

```
bool USmartObjectSubsystem::UpdateSmartObjectTransform(const FSmartObjectHandle Handle,const FTransform & NewTransform)
```

AST · строки 409–437

```
411 Возвращает ExecuteOnValidatedMutableRuntime(Handle, [this, &Handle, &NewTransform](FSmartObjectRuntime& SmartObjectRuntime) { check(SpacePartition); // Remove from old location in spatial partition. if (SmartObjectRuntime.SpatialEntryData.IsValid()) { SpacePartition->Remove(Handle, SmartObjectRuntime.SpatialEntryData); } // Set transform and register back to spatial partition. SmartObjectRuntime.SetTransform(NewTransform); const FBox Bounds = SmartObjectRuntime.GetDefinition().GetBounds().TransformBy(NewTransform); SpacePartition->Add(Handle, Bounds, SmartObjectRuntime.SpatialEntryData); #if UE_ENABLE_DEBUG_DRAWING // Refresh debug draw SmartObjectRuntime.Bounds = Bounds; if (RenderingActor != nullptr) { RenderingActor->MarkComponentsRenderStateDirty(); } #endif // UE_ENABLE_DEBUG_DRAWING }, __FUNCTION__)
```

<a id="sym-745731"></a>

## USmartObjectSubsystem::UpdateSmartObjectTransform::__anonaecdb9770402

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 413 · function

```
USmartObjectSubsystem::UpdateSmartObjectTransform::__anonaecdb9770402(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 413–436

```
412 Захват лямбды — [this, &Handle, &NewTransform]
414 Вызывает check(SpacePartition)
417 Если (SmartObjectRuntime.SpatialEntryData.IsValid())
419   Вызывает SpacePartition->Remove(Handle, SmartObjectRuntime.SpatialEntryData)
423 Вызывает SmartObjectRuntime.SetTransform(NewTransform)
425 Объявляет — const FBox Bounds = SmartObjectRuntime.GetDefinition().GetBounds().TransformBy(NewTransform);
426 Вызывает SpacePartition->Add(Handle, Bounds, SmartObjectRuntime.SpatialEntryData)
428 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
430   Записывает в SmartObjectRuntime.Bounds значение Bounds
431   Если (RenderingActor != nullptr)
433     Вызывает RenderingActor->MarkComponentsRenderStateDirty()
```

<a id="sym-745732"></a>

## USmartObjectSubsystem::BindComponentToSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 439 · function

```
void USmartObjectSubsystem::BindComponentToSimulationInternal(const TNotNull<USmartObjectComponent * > SmartObjectComponent,FSmartObjectRuntime & SmartObjectRuntime) const
```

AST · строки 439–475

```
441 Вызывает ensureMsgf(SmartObjectComponent->GetRegisteredHandle().IsValid(), TEXT("%hs expects parameter SmartObjectComponent to be already registered."), __FUNCTION__)
443 Если (!ensureMsgf(!SmartObjectComponent->IsBoundToSimulation(), TEXT("Component and runtime instance should only bound once")))
445   Завершает вызов без значения
449 Объявляет — const USmartObjectComponent* CurrentComponent = SmartObjectRuntime.GetOwnerComponent();
450 Вызывает ensureMsgf(CurrentComponent == nullptr || CurrentComponent == SmartObjectComponent, TEXT("Different OwnerComponent (was %s) when binding SmartObjectComponent %s. This might indicate multiple objects using the same handle."), *GetFullNameSafe(CurrentComponent), *SmartObjectComponent->GetFullName())
454 Записывает в SmartObjectRuntime.OwnerComponent значение SmartObjectComponent
456 Если (!SmartObjectRuntime.OwnerData.IsValid())
458   Записывает в SmartObjectRuntime.OwnerData значение FConstStructView::Make(FSmartObjectActorUserData(SmartObjectComponent->GetOwner()))
462 Вызывает SmartObjectComponent->OnRuntimeInstanceBound(SmartObjectRuntime)
463 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("'%s' using definition '%s' bound to simulation instance with handle '%s'."), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent), *SmartObjectComponent->GetDefinition()->GetPathName(), *LexToString(SmartObjectComponent->GetRegisteredHandle()))
468 Если (SmartObjectRuntime.OnEvent.IsBound())
470   Объявляет — FSmartObjectEventData Data;
471   Записывает в Data.SmartObjectHandle значение SmartObjectRuntime.GetRegisteredHandle()
472   Записывает в Data.Reason значение ESmartObjectChangeReason::OnComponentBound
473   Вызывает SmartObjectRuntime.OnEvent.Broadcast(Data)
```

<a id="sym-745733"></a>

## USmartObjectSubsystem::UnbindComponentFromSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 477 · function

```
void USmartObjectSubsystem::UnbindComponentFromSimulationInternal(TNotNull<USmartObjectComponent * > SmartObjectComponent,FSmartObjectRuntime & SmartObjectRuntime) const
```

AST · строки 477–498

```
479 Если (!ensureMsgf(SmartObjectComponent->IsBoundToSimulation(), TEXT("Component and runtime instance should only bound once")))
481   Завершает вызов без значения
484 Если (SmartObjectRuntime.OnEvent.IsBound())
486   Объявляет — FSmartObjectEventData Data;
487   Записывает в Data.SmartObjectHandle значение SmartObjectRuntime.GetRegisteredHandle()
488   Записывает в Data.Reason значение ESmartObjectChangeReason::OnComponentUnbound
489   Вызывает SmartObjectRuntime.OnEvent.Broadcast(Data)
492 Вызывает SmartObjectComponent->OnRuntimeInstanceUnbound(SmartObjectRuntime)
493 Записывает в SmartObjectRuntime.OwnerComponent значение nullptr
495 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("'%s' unbound from simulation instance '%s'."), *GetNameSafe(SmartObjectComponent->GetOwner()), *LexToString(SmartObjectRuntime.GetRegisteredHandle()))
```

<a id="sym-745734"></a>

## USmartObjectSubsystem::AddCollectionEntryToSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 500 · function

```
FSmartObjectRuntime * USmartObjectSubsystem::AddCollectionEntryToSimulationInternal(const FSmartObjectCollectionEntry & Entry,const USmartObjectDefinition & Definition,USmartObjectComponent * OwnerComponent)
```

AST · строки 500–519

```
506 Объявляет — const FSmartObjectHandle Handle = Entry.GetHandle();
507 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Creating SmartObject using handle '%s' from collection entry using definition '%s'%s."), *LexToString(Handle), *Definition.GetName(), (OwnerComponent != nullptr) ? *FString::Printf(TEXT(" for '%s'"), *GetNameSafe(OwnerComponent->GetOwner())) : TEXT(""))
512 Объявляет — FSmartObjectRuntime* Runtime = CreateRuntimeInstance(Handle, Definition, Entry.GetBounds(), OwnerComponent);
513 Если (Runtime != nullptr)
515   Вызывает Runtime->SetTransform(Entry.GetTransform())
516   Записывает в Runtime->Tags значение Entry.GetTags()
518 Возвращает Runtime
```

<a id="sym-745735"></a>

## USmartObjectSubsystem::CreateRuntimeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 521 · function

```
FSmartObjectRuntime * USmartObjectSubsystem::CreateRuntimeInstance(const FSmartObjectHandle Handle,const USmartObjectDefinition & Definition,const FBox & Bounds,USmartObjectComponent * OwnerComponent)
```

AST · строки 521–598

```
523 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
524 Вызывает ensure(IsInGameThread() || IsInParallelGameThread())
526 Если (!ensureMsgf(Handle.IsValid(), TEXT("SmartObject needs a valid Handle to be added to the simulation")))
528   Возвращает nullptr
531 Если (!ensureMsgf(GetRuntimeInstanceInternal(Handle) == nullptr, TEXT("Handle '%s' already registered in runtime simulation"), *LexToString(Handle)))
533   Возвращает nullptr
536 Объявляет — FSmartObjectRuntime& Runtime = RuntimeSmartObjects.Emplace(Handle, FSmartObjectRuntime(Definition));
537 Вызывает Runtime.SetRegisteredHandle(Handle)
538 Записывает в Runtime.OwnerComponent значение OwnerComponent
540 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
541   Записывает в Runtime.Bounds значение Bounds
544 Объявляет — FWorldConditionContextData ConditionContextData(*Definition.GetWorldConditionSchema());
545 Вызывает SetupConditionContextCommonDataInternal(ConditionContextData, Runtime)
548 Вызывает Runtime.PreconditionState.Initialize(*this, Definition.GetPreconditions())
552 Объявляет — const bool bActivateConditions = Runtime.GetOwnerActor(ETrySpawnActorIfDehydrated::No) != nullptr;
553 Если (bActivateConditions)
555   Вызывает ActivateObjectPreconditionsInternal(ConditionContextData, Runtime)
559 Вызывает Runtime.Slots.Reserve(Definition.GetSlots().Num())
561 Объявляет — int32 SlotIndex = 0;
562 Перебор — for (const FSmartObjectSlotDefinition& SlotDefinition : Definition.GetSlots())
564   Объявляет — FSmartObjectRuntimeSlot& Slot = Runtime.Slots.AddDefaulted_GetRef();
567   Записывает в Slot.Offset значение SlotDefinition.Offset
568   Записывает в Slot.Rotation значение SlotDefinition.Rotation
569   Записывает в Slot.bSlotEnabled значение SlotDefinition.bEnabled
570   Записывает в Slot.Tags значение SlotDefinition.RuntimeTags
571   Записывает в Slot.bObjectEnabled значение Runtime.IsEnabled()
574   Вызывает Slot.PreconditionState.Initialize(*this, SlotDefinition.SelectionPreconditions)
576   Если (bActivateConditions)
578     Вызывает ActivateSlotPreconditionsInternal(ConditionContextData, Slot, FSmartObjectSlotHandle(Handle, SlotIndex))
581   Операция — SlotIndex++
585 Вызывает checkfSlow(SpacePartition != nullptr, TEXT("Space partition is expected to be valid since we use the plugins default in OnWorldComponentsUpdated."))
586 Вызывает SpacePartition->Add(Handle, Bounds, Runtime.SpatialEntryData)
589 Если (Runtime.OnEvent.IsBound())
591   Объявляет — FSmartObjectEventData Data;
592   Записывает в Data.SmartObjectHandle значение Runtime.GetRegisteredHandle()
593   Записывает в Data.Reason значение ESmartObjectChangeReason::OnObjectEnabled
594   Вызывает Runtime.OnEvent.Broadcast(Data)
597 Возвращает &Runtime
```

<a id="sym-745736"></a>

## USmartObjectSubsystem::RemoveRuntimeInstanceFromSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 600 · function

```
bool USmartObjectSubsystem::RemoveRuntimeInstanceFromSimulationInternal(FSmartObjectRuntime & SmartObjectRuntime,USmartObjectComponent * SmartObjectComponent)
```

AST · строки 600–620

```
602 Объявляет — const FSmartObjectHandle Handle = SmartObjectRuntime.GetRegisteredHandle();
604 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Removing SmartObject '%s' using definition '%s' from runtime simulation%s."), *LexToString(Handle), *SmartObjectRuntime.GetDefinition().GetName(), (SmartObjectComponent != nullptr) ? *FString::Printf(TEXT(" for '%s'"), *GetNameSafe(SmartObjectComponent->GetOwner())) : TEXT(""))
609 Если (SmartObjectComponent != nullptr)
611   Вызывает UnbindComponentFromSimulationInternal(SmartObjectComponent, SmartObjectRuntime)
614 Вызывает DestroyRuntimeInstanceInternal(Handle, SmartObjectRuntime)
617 Вызывает RuntimeSmartObjects.Remove(Handle)
619 Возвращает true
```

<a id="sym-745737"></a>

## USmartObjectSubsystem::DestroyRuntimeInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 622 · function

```
void USmartObjectSubsystem::DestroyRuntimeInstanceInternal(const FSmartObjectHandle Handle,FSmartObjectRuntime & SmartObjectRuntime)
```

AST · строки 622–664

```
628 Вызывает AbortAllInternal(Handle, SmartObjectRuntime)
631 Если (SmartObjectRuntime.OnEvent.IsBound())
633   Объявляет — FSmartObjectEventData Data;
634   Записывает в Data.SmartObjectHandle значение SmartObjectRuntime.GetRegisteredHandle()
635   Записывает в Data.Reason значение ESmartObjectChangeReason::OnObjectDisabled
636   Вызывает SmartObjectRuntime.OnEvent.Broadcast(Data)
640 Вызывает checkfSlow(SpacePartition != nullptr, TEXT("Space partition is expected to be valid since we use the plugins default in OnWorldComponentsUpdated."))
641 Вызывает SpacePartition->Remove(Handle, SmartObjectRuntime.SpatialEntryData)
643 Если (SmartObjectRuntime.PreconditionState.AreConditionsActivated())
645   Объявляет — FWorldConditionContextData ConditionContextData(*SmartObjectRuntime.GetDefinition().GetWorldConditionSchema());
646   Вызывает SetupConditionContextCommonDataInternal(ConditionContextData, SmartObjectRuntime)
649   Объявляет — const FWorldConditionContext ObjectContext(SmartObjectRuntime.PreconditionState, ConditionContextData);
650   Вызывает ObjectContext.Deactivate()
652   Объявляет — const USmartObjectWorldConditionSchema* DefaultWorldConditionSchema = GetDefault<USmartObjectWorldConditionSchema>();
653   Перебор — for (TConstEnumerateRef<FSmartObjectRuntimeSlot> RuntimeSlot : EnumerateRange(SmartObjectRuntime.Slots))
655     Объявляет — const FSmartObjectSlotHandle SlotHandle(Handle, RuntimeSlot.GetIndex());
656     Вызывает ensureMsgf(ConditionContextData.SetContextData(DefaultWorldConditionSchema->GetSlotHandleRef(), &SlotHandle), TEXT("Expecting USmartObjectWorldConditionSchema::SlotHandleRef to be valid."))
660     Объявляет — const FWorldConditionContext SlotContext(RuntimeSlot->PreconditionState, ConditionContextData);
661     Вызывает SlotContext.Deactivate()
```

<a id="sym-745738"></a>

## USmartObjectSubsystem::RemoveCollectionEntryFromSimulation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 666 · function

```
bool USmartObjectSubsystem::RemoveCollectionEntryFromSimulation(const FSmartObjectCollectionEntry & Entry)
```

AST · строки 666–669

```
668 Возвращает DestroySmartObject(Entry.GetHandle())
```

<a id="sym-745739"></a>

## USmartObjectSubsystem::RemoveComponentFromSimulation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 671 · function

```
void USmartObjectSubsystem::RemoveComponentFromSimulation(TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

AST · строки 671–697

```
673 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
675 Объявляет — const FSmartObjectHandle Handle = SmartObjectComponent->GetRegisteredHandle();
676 Если (FSmartObjectRuntime* SmartObjectRuntime = GetRuntimeInstanceInternal(Handle))
678   Если (RemoveRuntimeInstanceFromSimulationInternal(*SmartObjectRuntime, SmartObjectComponent))
680     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("%hs call succeeded for %s"), __FUNCTION__, *GetNameSafe(SmartObjectComponent->GetOwner()))
682   Иначе
684     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("%hs call failed for %s"), __FUNCTION__, *GetNameSafe(SmartObjectComponent->GetOwner()))
687 Иначе
689   Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
690     Вызывает ensureAlwaysMsgf(false, TEXT("RemoveComponentFromSimulation is an internal call and should only be used for objects still part of the simulation"))
693   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("%hs called with %s handle and no corresponding SmartObjectRuntime") , __FUNCTION__ , Handle.IsValid() ? *FString::Printf(TEXT("a VALID '%s'"), *LexToString(Handle)) : TEXT("an INVALID"))
```

<a id="sym-745740"></a>

## USmartObjectSubsystem::AbortAllInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 699 · function

```
void USmartObjectSubsystem::AbortAllInternal(const FSmartObjectHandle Handle,FSmartObjectRuntime & SmartObjectRuntime) const
```

AST · строки 699–735

```
701 Перебор — for (TEnumerateRef<FSmartObjectRuntimeSlot> RuntimeSlot : EnumerateRange(SmartObjectRuntime.Slots))
703   Объявляет — const FSmartObjectSlotHandle SlotHandle(Handle, RuntimeSlot.GetIndex());
705   Выбор ветви — switch (RuntimeSlot->State)
707     Ветка ESmartObjectSlotState::Claimed
708     Ветка ESmartObjectSlotState::Occupied
710       Объявляет — const FSmartObjectClaimHandle ClaimHandle(SmartObjectRuntime.GetRegisteredHandle(), SlotHandle, RuntimeSlot->User);
714       Объявляет — const FInstancedStruct Payload(MoveTemp(RuntimeSlot->UserData));
715       Если (RuntimeSlot->Release(ClaimHandle, /* bAborted */true))
717         Вызывает OnSlotChangedInternal(SmartObjectRuntime, *RuntimeSlot, SlotHandle, ESmartObjectChangeReason::OnReleased, Payload)
719         Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Slot %s released by an abort"), *LexToString(ClaimHandle.SlotHandle))
720         Вызывает UE_VLOG_LOCATION(this, LogSmartObject, Display, SmartObjectRuntime.Transform.TransformPosition(FVector(RuntimeSlot->Offset)), /*Radius*/50, FColor::Red, TEXT("Released by abort"))
722       Выходит из ближайшего цикла или switch — break;
724     Ветка ESmartObjectSlotState::Free
725     Ветка default
726       Вызывает UE_CVLOG_UELOG(RuntimeSlot->User.IsValid(), this, LogSmartObject, Warning, TEXT("SmartObject '%s' using definition '%s' used by %s while the slot it's assigned to is not marked Claimed nor Occupied"), *LexToString(Handle), *LexToString(SmartObjectRuntime.GetDefinition()), *LexToString(RuntimeSlot->User))
731       Выходит из ближайшего цикла или switch — break;
733   Записывает в RuntimeSlot->State значение ESmartObjectSlotState::Free
```

<a id="sym-745741"></a>

## USmartObjectSubsystem::RegisterSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 737 · function

```
bool USmartObjectSubsystem::RegisterSmartObject(const TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

AST · строки 737–852

```
739 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
741 Объявляет — const USmartObjectDefinition* Definition = SmartObjectComponent->GetDefinition();
742 Если (Definition == nullptr)
744   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Attempting to register '%s' while its DefinitionAsset is not set. Bailing out."), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent))
746   Возвращает false
749 Если (Definition->HasBeenValidated() == false)
751   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Attempting to register '%s' while its DefinitionAsset has not been Validated. Validating now."), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent))
753   Вызывает Definition->Validate()
756 Если (Definition->IsDefinitionValid() == false)
758   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Attempting to register '%s' while its DefinitionAsset fails validation test. Bailing out." " Resave asset '%s' to see the errors and fix the problem."), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent), *GetPathNameSafe(Definition))
762   Возвращает false
765 Если (Definition->GetSlots().IsEmpty())
767   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Attempting to register '%s' while its DefinitionAsset doesn't contain any slots. Bailing out." " Resave asset '%s' to see the errors and fix the problem."), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent), *GetPathNameSafe(Definition))
771   Возвращает false
774 Если (RegisteredSOComponents.Contains(SmartObjectComponent))
776   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Failed to register '%s'. Already registered"), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent))
777   Возвращает false
782 Если (bRuntimeInitialized)
784   Если (SmartObjectComponent->GetRegisteredHandle().IsValid())
789     Если (!SmartObjectComponent->IsBoundToSimulation())
791       Объявляет — const bool bInstanceFound = ExecuteOnValidatedMutableRuntime(SmartObjectComponent->GetRegisteredHandle(), [this, &SmartObjectComponent](FSmartObjectRuntime& SmartObjectRuntime) { BindComponentToSimulationInternal(SmartObjectComponent, SmartObjectRuntime); }, __FUNCTION__);
797       Вызывает ensureAlwaysMsgf(bInstanceFound, TEXT("Unable to bind %s using handle '%s' since an associated runtime doesn't exist."), *SmartObjectComponent->GetFullName(), *LexToString(SmartObjectComponent->GetRegisteredHandle()))
802   Иначе
804     Объявляет — bool bAlreadyInCollection = false;
805     Если (const FSmartObjectCollectionEntry* Entry = SmartObjectContainer.AddSmartObject(SmartObjectComponent, bAlreadyInCollection))
807       Если (bAlreadyInCollection)
809         Вызывает SmartObjectComponent->SetRegisteredHandle(Entry->GetHandle(), ESmartObjectRegistrationType::BindToExistingInstance)
810         Объявляет — const bool bInstanceFound = ExecuteOnValidatedMutableRuntime(SmartObjectComponent->GetRegisteredHandle(), [this, &SmartObjectComponent](FSmartObjectRuntime& SmartObjectRuntime) { BindComponentToSimulationInternal(SmartObjectComponent, SmartObjectRuntime); }, __FUNCTION__);
816         Вызывает ensureAlwaysMsgf(bInstanceFound, TEXT("Unable to bind %s using handle '%s' since an associated runtime doesn't exist."), *SmartObjectComponent->GetFullName(), *LexToString(SmartObjectComponent->GetRegisteredHandle()))
820       Иначе
822         Вызывает SmartObjectComponent->SetRegisteredHandle(Entry->GetHandle(), ESmartObjectRegistrationType::Dynamic)
823         Вызывает AddComponentToSimulationInternal(SmartObjectComponent, *Entry)
824         Ветка препроцессора — #if WITH_EDITOR
825           Вызывает OnMainCollectionDirtied.Broadcast()
831   Вызывает ensureMsgf(RegisteredSOComponents.Find(SmartObjectComponent) == INDEX_NONE , TEXT("Adding '%s' to list of registered components, but it has already been added. Missing unregister call?"), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent))
833   Вызывает RegisteredSOComponents.Add(SmartObjectComponent)
835   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
837     Если (RenderingActor != nullptr)
839       Вызывает RenderingActor->MarkComponentsRenderStateDirty()
843 Иначе
845   Вызывает UE_VLOG_UELOG(this, LogSmartObject, VeryVerbose, TEXT("'%s' not registered since InitializeRuntime has not been called yet. Storing component for registration during InitializeRuntime call.") , *UE::SmartObject::DebugGetComponentName(SmartObjectComponent))
848   Вызывает PendingSmartObjectRegistration.Add(SmartObjectComponent)
851 Возвращает true
```

<a id="sym-745742"></a>

## USmartObjectSubsystem::RegisterSmartObject::__anonaecdb9770502

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 793 · function

```
USmartObjectSubsystem::RegisterSmartObject::__anonaecdb9770502(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 793–795

```
792 Захват лямбды — [this, &SmartObjectComponent]
794 Вызывает BindComponentToSimulationInternal(SmartObjectComponent, SmartObjectRuntime)
```

<a id="sym-745743"></a>

## USmartObjectSubsystem::RegisterSmartObject::__anonaecdb9770602

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 812 · function

```
USmartObjectSubsystem::RegisterSmartObject::__anonaecdb9770602(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 812–814

```
811 Захват лямбды — [this, &SmartObjectComponent]
813 Вызывает BindComponentToSimulationInternal(SmartObjectComponent, SmartObjectRuntime)
```

<a id="sym-745744"></a>

## USmartObjectSubsystem::CreateSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 854 · function

```
FSmartObjectHandle USmartObjectSubsystem::CreateSmartObject(const USmartObjectDefinition & Definition,const FTransform & Transform,const FConstStructView OwnerData)
```

AST · строки 854–878

```
856 Если (!ensureMsgf(bRuntimeInitialized, TEXT("")))
858   Возвращает FSmartObjectHandle::Invalid
861 Объявляет — FSmartObjectHandle Handle = FSmartObjectHandleFactory::CreateHandleForDynamicObject();
863 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Creating SmartObject '%s' using definition '%s'."), *LexToString(Handle), *Definition.GetName())
867 Если (FSmartObjectRuntime* Runtime = CreateRuntimeInstance(Handle, Definition, Definition.GetBounds().TransformBy(Transform)))
869   Вызывает Runtime->SetTransform(Transform)
870   Записывает в Runtime->OwnerData значение OwnerData
872 Иначе
874   Вызывает Handle.Invalidate()
877 Возвращает Handle
```

<a id="sym-745745"></a>

## USmartObjectSubsystem::DestroySmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 880 · function

```
bool USmartObjectSubsystem::DestroySmartObject(const FSmartObjectHandle Handle)
```

AST · строки 880–899

```
882 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
884 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Destroying SmartObject using handle '%s'."), *LexToString(Handle))
886 Если (FSmartObjectRuntime* SmartObjectRuntime = GetRuntimeInstanceInternal(Handle))
888   Если (USmartObjectComponent* Component = SmartObjectRuntime->GetOwnerComponent())
890     Вызывает RemoveSmartObject(Component)
892   Иначе
894     Возвращает RemoveRuntimeInstanceFromSimulationInternal(*SmartObjectRuntime)
898 Возвращает false
```

<a id="sym-745746"></a>

## USmartObjectSubsystem::RemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 901 · function

```
bool USmartObjectSubsystem::RemoveSmartObject(const TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

AST · строки 901–914

```
903 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
905 Если (RegisteredSOComponents.Contains(SmartObjectComponent))
907   Возвращает UnregisterSmartObjectInternal(SmartObjectComponent, /*bDestroyRuntimeState=*/true)
910 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Failed to remove '%s' since it doesn't seem registered or has already been unregistered."), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent))
913 Возвращает false
```

<a id="sym-745747"></a>

## USmartObjectSubsystem::UnregisterSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 916 · function

```
bool USmartObjectSubsystem::UnregisterSmartObject(const TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

AST · строки 916–930

```
918 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
920 Если (RegisteredSOComponents.Contains(SmartObjectComponent))
922   Возвращает UnregisterSmartObjectInternal(SmartObjectComponent, /*bDestroyRuntimeState=*/SmartObjectComponent->GetRegistrationType() == ESmartObjectRegistrationType::Dynamic)
926 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Failed to unregister '%s' since it doesn't seem registered or has already been unregistered."), *UE::SmartObject::DebugGetComponentName(SmartObjectComponent))
929 Возвращает false
```

<a id="sym-745748"></a>

## USmartObjectSubsystem::UnregisterSmartObjectInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 932 · function

```
bool USmartObjectSubsystem::UnregisterSmartObjectInternal(const TNotNull<USmartObjectComponent * > SmartObjectComponent,const bool bDestroyRuntimeState)
```

AST · строки 932–972

```
934 Вызывает UE_VLOG_UELOG(this, LogSmartObject, VeryVerbose, TEXT("Unregistering '%s' using definition '%s' associated to '%s'."), *LexToString(SmartObjectComponent->GetRegisteredHandle()), *GetNameSafe(SmartObjectComponent->GetDefinition()), *GetNameSafe(SmartObjectComponent->GetOwner()))
939 Если (bRuntimeInitialized)
941   Вызывает ensure(SmartObjectComponent->GetRegisteredHandle().IsValid())
943   Если (SmartObjectComponent->IsBoundToSimulation())
945     Если (bDestroyRuntimeState)
947       Вызывает RemoveComponentFromSimulation(SmartObjectComponent)
948       Вызывает SmartObjectContainer.RemoveSmartObject(SmartObjectComponent)
951     Иначе
953       Объявляет — FSmartObjectRuntime* SmartObjectRuntime = GetRuntimeInstanceInternal(SmartObjectComponent->GetRegisteredHandle());
954       Если (ensureAlwaysMsgf(SmartObjectRuntime != nullptr, TEXT("Unable to unbind '%s' using handle '%s' since an associated runtime doesn't exist."), *SmartObjectComponent->GetFullName(), *LexToString(SmartObjectComponent->GetRegisteredHandle())))
959         Вызывает UnbindComponentFromSimulationInternal(SmartObjectComponent, *SmartObjectRuntime)
964   Вызывает RegisteredSOComponents.Remove(SmartObjectComponent)
966 Иначе
968   Вызывает PendingSmartObjectRegistration.RemoveSingleSwap(SmartObjectComponent)
971 Возвращает true
```

<a id="sym-745749"></a>

## USmartObjectSubsystem::RegisterSmartObjectActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 974 · function

```
bool USmartObjectSubsystem::RegisterSmartObjectActor(const AActor & SmartObjectActor)
```

AST · строки 974–990

```
976 Объявляет — TArray<USmartObjectComponent*> Components;
977 Вызывает SmartObjectActor.GetComponents(Components)
978 Вызывает UE_CVLOG_UELOG(Components.Num() == 0, &SmartObjectActor, LogSmartObject, Log, TEXT("Failed to register SmartObject components for '%s'. No components found."), *SmartObjectActor.GetFullName(SmartObjectActor.GetOwner()))
981 Объявляет — int32 NumSuccess = 0;
982 Перебор — for (USmartObjectComponent* SOComponent : Components)
984   Если (RegisterSmartObject(SOComponent))
986     Операция — NumSuccess++
989 Возвращает NumSuccess > 0 && NumSuccess == Components.Num()
```

<a id="sym-745750"></a>

## USmartObjectSubsystem::UnregisterSmartObjectActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 992 · function

```
bool USmartObjectSubsystem::UnregisterSmartObjectActor(const AActor & SmartObjectActor)
```

AST · строки 992–1008

```
994 Объявляет — TArray<USmartObjectComponent*> Components;
995 Вызывает SmartObjectActor.GetComponents(Components)
996 Вызывает UE_CVLOG_UELOG(Components.Num() == 0, &SmartObjectActor, LogSmartObject, Log, TEXT("Failed to unregister SmartObject components for '%s'. No components found."), *SmartObjectActor.GetFullName(SmartObjectActor.GetOwner()))
999 Объявляет — int32 NumSuccess = 0;
1000 Перебор — for (USmartObjectComponent* SOComponent : Components)
1002   Если (UnregisterSmartObject(SOComponent))
1004     Операция — NumSuccess++
1007 Возвращает NumSuccess > 0 && NumSuccess == Components.Num()
```

<a id="sym-745751"></a>

## USmartObjectSubsystem::RemoveSmartObjectActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1010 · function

```
bool USmartObjectSubsystem::RemoveSmartObjectActor(const AActor & SmartObjectActor)
```

AST · строки 1010–1026

```
1012 Объявляет — TArray<USmartObjectComponent*> Components;
1013 Вызывает SmartObjectActor.GetComponents(Components)
1014 Вызывает UE_CVLOG_UELOG(Components.Num() == 0, &SmartObjectActor, LogSmartObject, Log, TEXT("Failed to remove SmartObject components runtime data for '%s'. No components found."), *SmartObjectActor.GetFullName())
1017 Объявляет — int32 NumSuccess = 0;
1018 Перебор — for (USmartObjectComponent* SOComponent : Components)
1020   Если (RemoveSmartObject(SOComponent))
1022     Операция — NumSuccess++
1025 Возвращает NumSuccess > 0 && NumSuccess == Components.Num()
```

<a id="sym-745752"></a>

## USmartObjectSubsystem::SetSmartObjectActorEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1028 · function

```
bool USmartObjectSubsystem::SetSmartObjectActorEnabled(const AActor & SmartObjectActor,const bool bEnabled)
```

AST · строки 1028–1045

```
1030 Объявляет — TArray<USmartObjectComponent*> Components;
1031 Вызывает SmartObjectActor.GetComponents(Components)
1032 Вызывает UE_CVLOG_UELOG(Components.Num() == 0, this, LogSmartObject, Log, TEXT("Failed to change SmartObject components enabled state for '%s'. No components found."), *SmartObjectActor.GetFullName())
1035 Объявляет — int32 NumSuccess = 0;
1036 Перебор — for (const USmartObjectComponent* SOComponent : Components)
1038   Если (SetEnabledForReason(SOComponent->GetRegisteredHandle(), UE::SmartObject::EnabledReason::Gameplay, bEnabled))
1040     Операция — NumSuccess++
1044 Возвращает NumSuccess > 0 && NumSuccess == Components.Num()
```

<a id="sym-745753"></a>

## USmartObjectSubsystem::SetEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1047 · function

```
bool USmartObjectSubsystem::SetEnabled(const FSmartObjectHandle Handle,const bool bEnabled)
```

Возвращает результат SetEnabledForReason с аргументами Handle, UE::SmartObject::EnabledReason::Gameplay, bEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает SetEnabledForReason(Handle, UE::SmartObject::EnabledReason::Gameplay, bEnabled)
```

<a id="sym-745754"></a>

## USmartObjectSubsystem::SetEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1052 · function

```
bool USmartObjectSubsystem::SetEnabledForReason(const FSmartObjectHandle Handle,const FGameplayTag ReasonTag,const bool bEnabled)
```

AST · строки 1052–1119

```
1054 Если (!ensureMsgf(ReasonTag.IsValid(), TEXT("All code paths are expected to provide a specific reason tag.")))
1056   Возвращает false
1059 Возвращает ExecuteOnValidatedMutableRuntime(Handle, [this, Handle, ReasonTag, bEnabled](FSmartObjectRuntime& SmartObjectRuntime) { UE_VLOG_UELOG(this, LogSmartObject, VeryVerbose, TEXT("%s Tag %s"), bEnabled ? TEXT("Removing") : TEXT("Adding"), *ReasonTag.ToString()); // Keep track of our previous state const uint16 OldFlags = SmartObjectRuntime.DisableFlags; const uint16 ReasonFlag = UE::SmartObject::GetMaskForEnabledReasonTag(ReasonTag); const bool bWasEnabled = !(OldFlags & ReasonFlag); if (bWasEnabled == bEnabled) { // Already in the proper state, nothing to notify UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Object is already in the desired state for Tag %s. That might indicates asymmetrical calls to SetEnabledForReason(..., ReasonX, true|false)"), *ReasonTag.ToString()); return; } // Apply the mask SmartObjectRuntime.SetEnabled(bEnabled, ReasonFlag); if (!OldFlags == !SmartObjectRuntime.DisableFlags) { // Already in the proper state for other reasons, nothing to notify return; } // Notify if needed if (SmartObjectRuntime.OnEvent.IsBound()) { FSmartObjectEventData Data; Data.SmartObjectHandle = SmartObjectRuntime.GetRegisteredHandle(); Data.Reason = bEnabled ? ESmartObjectChangeReason::OnObjectEnabled : ESmartObjectChangeReason::OnObjectDisabled; SmartObjectRuntime.OnEvent.Broadcast(Data); } // Propagate object enabled state to slots and notify if needed. for (TEnumerateRef<FSmartObjectRuntimeSlot> RuntimeSlot : EnumerateRange(SmartObjectRuntime.Slots)) { const FSmartObjectSlotHandle SlotHandle(Handle, RuntimeSlot.GetIndex()); // Using 'IsEnabled' to combine slot enable and smart object enable const bool bSlotPreviousValue = RuntimeSlot->IsEnabled(); // Always set object enabled state even if combined result might not be affected RuntimeSlot->bObjectEnabled = bEnabled; // Using new combined value to detect changes if (RuntimeSlot->IsEnabled() != bSlotPreviousValue) { OnSlotChangedInternal( SmartObjectRuntime, *RuntimeSlot, SlotHandle, RuntimeSlot->IsEnabled() ? ESmartObjectChangeReason::OnSlotEnabled : ESmartObjectChangeReason::OnSlotDisabled, RuntimeSlot->UserData); } } }, __FUNCTION__)
```

<a id="sym-745755"></a>

## USmartObjectSubsystem::SetEnabledForReason::__anonaecdb9770702

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1061 · function

```
USmartObjectSubsystem::SetEnabledForReason::__anonaecdb9770702(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1061–1118

```
1060 Захват лямбды — [this, Handle, ReasonTag, bEnabled]
1062 Вызывает UE_VLOG_UELOG(this, LogSmartObject, VeryVerbose, TEXT("%s Tag %s"), bEnabled ? TEXT("Removing") : TEXT("Adding"), *ReasonTag.ToString())
1066 Объявляет — const uint16 OldFlags = SmartObjectRuntime.DisableFlags;
1067 Объявляет — const uint16 ReasonFlag = UE::SmartObject::GetMaskForEnabledReasonTag(ReasonTag);
1068 Объявляет — const bool bWasEnabled = !(OldFlags & ReasonFlag);
1070 Если (bWasEnabled == bEnabled)
1073   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Object is already in the desired state for Tag %s. That might indicates asymmetrical calls to SetEnabledForReason(..., ReasonX, true|false)"), *ReasonTag.ToString())
1076   Завершает вызов без значения
1080 Вызывает SmartObjectRuntime.SetEnabled(bEnabled, ReasonFlag)
1081 Если (!OldFlags == !SmartObjectRuntime.DisableFlags)
1084   Завершает вызов без значения
1088 Если (SmartObjectRuntime.OnEvent.IsBound())
1090   Объявляет — FSmartObjectEventData Data;
1091   Записывает в Data.SmartObjectHandle значение SmartObjectRuntime.GetRegisteredHandle()
1092   Записывает в Data.Reason значение bEnabled ? ESmartObjectChangeReason::OnObjectEnabled : ESmartObjectChangeReason::OnObjectDisabled
1093   Вызывает SmartObjectRuntime.OnEvent.Broadcast(Data)
1097 Перебор — for (TEnumerateRef<FSmartObjectRuntimeSlot> RuntimeSlot : EnumerateRange(SmartObjectRuntime.Slots))
1099   Объявляет — const FSmartObjectSlotHandle SlotHandle(Handle, RuntimeSlot.GetIndex());
1102   Объявляет — const bool bSlotPreviousValue = RuntimeSlot->IsEnabled();
1105   Записывает в RuntimeSlot->bObjectEnabled значение bEnabled
1108   Если (RuntimeSlot->IsEnabled() != bSlotPreviousValue)
1110     Вызывает OnSlotChangedInternal( SmartObjectRuntime, *RuntimeSlot, SlotHandle, RuntimeSlot->IsEnabled() ? ESmartObjectChangeReason::OnSlotEnabled : ESmartObjectChangeReason::OnSlotDisabled, RuntimeSlot->UserData)
```

<a id="sym-745756"></a>

## USmartObjectSubsystem::IsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1121 · function

```
bool USmartObjectSubsystem::IsEnabled(const FSmartObjectHandle Handle) const
```

AST · строки 1121–1131

```
1123 Объявляет — bool bOutIsEnabled = false;
1124 Вызывает ExecuteOnValidatedRuntime(Handle, [&bOutIsEnabled](const FSmartObjectRuntime& SmartObjectRuntime) { bOutIsEnabled = SmartObjectRuntime.IsEnabled(); }, __FUNCTION__)
1130 Возвращает bOutIsEnabled
```

<a id="sym-745757"></a>

## USmartObjectSubsystem::IsEnabled::__anonaecdb9770802

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1126 · function

```
USmartObjectSubsystem::IsEnabled::__anonaecdb9770802(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1126–1128

```
1125 Захват лямбды — [&bOutIsEnabled]
1127 Записывает в bOutIsEnabled значение SmartObjectRuntime.IsEnabled()
```

<a id="sym-745758"></a>

## USmartObjectSubsystem::IsEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1133 · function

```
bool USmartObjectSubsystem::IsEnabledForReason(const FSmartObjectHandle Handle,const FGameplayTag ReasonTag) const
```

AST · строки 1133–1143

```
1135 Объявляет — bool bOutIsEnabled = false;
1136 Вызывает ExecuteOnValidatedRuntime(Handle, [&bOutIsEnabled, ReasonTag](const FSmartObjectRuntime& SmartObjectRuntime) { bOutIsEnabled = SmartObjectRuntime.IsEnabledForReason(ReasonTag); }, __FUNCTION__)
1142 Возвращает bOutIsEnabled
```

<a id="sym-745759"></a>

## USmartObjectSubsystem::IsEnabledForReason::__anonaecdb9770902

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1138 · function

```
USmartObjectSubsystem::IsEnabledForReason::__anonaecdb9770902(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1138–1140

```
1137 Захват лямбды — [&bOutIsEnabled, ReasonTag]
1139 Записывает в bOutIsEnabled значение SmartObjectRuntime.IsEnabledForReason(ReasonTag)
```

<a id="sym-745760"></a>

## USmartObjectSubsystem::SetupConditionContextCommonDataInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1145 · function

```
void USmartObjectSubsystem::SetupConditionContextCommonDataInternal(FWorldConditionContextData & ContextData,const FSmartObjectRuntime & SmartObjectRuntime) const
```

AST · строки 1145–1154

```
1147 Объявляет — const USmartObjectWorldConditionSchema* DefaultSchema = GetDefault<USmartObjectWorldConditionSchema>();
1148 Вызывает ensureMsgf(ContextData.SetContextData(DefaultSchema->GetSmartObjectActorRef(), SmartObjectRuntime.GetOwnerActor()), TEXT("Expecting USmartObjectWorldConditionSchema::GetSmartObjectActorRef to be valid."))
1150 Вызывает ensureMsgf(ContextData.SetContextData(DefaultSchema->GetSmartObjectHandleRef(), &SmartObjectRuntime.RegisteredHandle), TEXT("Expecting USmartObjectWorldConditionSchema::SmartObjectHandleRef to be valid."))
1152 Вызывает ensureMsgf(ContextData.SetContextData(DefaultSchema->GetSubsystemRef(), this), TEXT("Expecting USmartObjectWorldConditionSchema::SubsystemRef to be valid."))
```

<a id="sym-745761"></a>

## USmartObjectSubsystem::BindPropertiesFromStructInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1156 · function

```
void USmartObjectSubsystem::BindPropertiesFromStructInternal(FWorldConditionContextData & ContextData,const FConstStructView & UserData,UE::SmartObject::FPropertyBindingCache * PropertyCache) const
```

AST · строки 1156–1231

```
1158 Объявляет — const UWorldConditionSchema* Schema = ContextData.GetSchema();
1159 Вызывает check(Schema)
1160 Объявляет — const UScriptStruct* ScriptStruct = UserData.GetScriptStruct();
1161 Объявляет — const uint8* Memory = UserData.GetMemory();
1164 Если (PropertyCache)
1166   Если (TArray<UE::SmartObject::FPropertyBindingCache::FPropertyMapping>* CachedMappings = PropertyCache->Cache.Find(MakeTuple(ScriptStruct, Schema)))
1169     Перебор — for (const UE::SmartObject::FPropertyBindingCache::FPropertyMapping& Mapping : *CachedMappings)
1171       Если (Mapping.bIsStructProperty)
1173         Объявляет — const FConstStructView StructView(Mapping.StructType, Memory + Mapping.Property->GetOffset_ForInternal());
1174         Вызывает ContextData.SetContextData(Mapping.ContextRef, StructView)
1176       Иначе
1178         Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Mapping.Property);
1179         Объявляет — const UObject* Object = ObjectProperty->GetObjectPropertyValue(Memory + Mapping.Property->GetOffset_ForInternal());
1180         Вызывает ContextData.SetContextData(Mapping.ContextRef, Object)
1184     Завершает вызов без значения
1190 Объявляет — TArray<UE::SmartObject::FPropertyBindingCache::FPropertyMapping> NewMappings;
1191 Цикл — for (TFieldIterator<FProperty> It(UserData.GetScriptStruct()); It; ++It)
1193   Объявляет — const FProperty* Property = *It;
1194   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1196     Объявляет — const FWorldConditionContextDataRef Ref = Schema->GetContextDataRefByName(Property->GetFName(), StructProperty->Struct);
1197     Если (Ref.IsValid())
1199       Объявляет — const FConstStructView StructView(StructProperty->Struct, Memory + Property->GetOffset_ForInternal());
1200       Вызывает ContextData.SetContextData(Ref, StructView)
1202       Если (PropertyCache)
1204         Вызывает NewMappings.Add( { .Property = Property, .ContextRef = Ref, .bIsStructProperty = true, .StructType = StructProperty->Struct })
1209   Иначе
1209     Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
1211       Объявляет — const FWorldConditionContextDataRef Ref = Schema->GetContextDataRefByName(Property->GetFName(), ObjectProperty->PropertyClass);
1212       Если (Ref.IsValid())
1214         Объявляет — const UObject* Object = ObjectProperty->GetObjectPropertyValue(Memory + Property->GetOffset_ForInternal());
1215         Вызывает ContextData.SetContextData(Ref, Object)
1217         Если (PropertyCache)
1219           Вызывает NewMappings.Add( { .Property = Property, .ContextRef = Ref, .bIsStructProperty = false, .StructType = nullptr })
1227 Если (PropertyCache)
1229   Вызывает PropertyCache->Cache.Add(MakeTuple(ScriptStruct, Schema), MoveTemp(NewMappings))
```

<a id="sym-745762"></a>

## USmartObjectSubsystem::ActivateObjectPreconditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1233 · function

```
bool USmartObjectSubsystem::ActivateObjectPreconditionsInternal(const FWorldConditionContextData & ContextData,const FSmartObjectRuntime & SmartObjectRuntime) const
```

AST · строки 1233–1251

```
1235 Если (SmartObjectRuntime.PreconditionState.GetNumConditions() == 0)
1238   Вызывает SmartObjectRuntime.PreconditionState.SetConditionsActivated(true)
1239   Возвращает true
1242 Объявляет — const FWorldConditionContext ObjectContext(SmartObjectRuntime.PreconditionState, ContextData);
1243 Если (!ObjectContext.Activate())
1245   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Failed to activate Preconditions on SmartObject '%s'."), *LexToString(SmartObjectRuntime.GetRegisteredHandle()))
1247   Возвращает false
1250 Возвращает true
```

<a id="sym-745763"></a>

## USmartObjectSubsystem::ActivateSlotPreconditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1253 · function

```
bool USmartObjectSubsystem::ActivateSlotPreconditionsInternal(FWorldConditionContextData & ContextData,const FSmartObjectRuntimeSlot & Slot,const FSmartObjectSlotHandle & SlotHandle) const
```

AST · строки 1253–1275

```
1255 Если (Slot.PreconditionState.GetNumConditions() == 0)
1258   Вызывает Slot.PreconditionState.SetConditionsActivated(true)
1259   Возвращает true
1263 Вызывает ensureMsgf(ContextData.SetContextData(CastChecked<const USmartObjectWorldConditionSchema>(ContextData.GetSchema())->GetSlotHandleRef(), &SlotHandle), TEXT("Expecting USmartObjectWorldConditionSchema::SlotHandleRef to be valid."))
1266 Объявляет — const FWorldConditionContext SlotContext(Slot.PreconditionState, ContextData);
1267 Если (!SlotContext.Activate())
1269   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Failed to activate Preconditions on SmartObject '%s' slot '%s'."), *LexToString(SlotHandle.GetSmartObjectHandle()), *LexToString(SlotHandle))
1271   Возвращает false
1274 Возвращает true
```

<a id="sym-745764"></a>

## USmartObjectSubsystem::TryActivatePreconditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1277 · function

```
bool USmartObjectSubsystem::TryActivatePreconditionsInternal(const FSmartObjectRuntime & SmartObjectRuntime) const
```

AST · строки 1277–1312

```
1279 Если (SmartObjectRuntime.PreconditionState.AreConditionsActivated())
1281   Возвращает true
1284 Если (!SmartObjectRuntime.ResolveOwnerActor())
1286   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Warning, TEXT("Preconditions for owning SmartObject '%s' can't be activated: no owner actor"), *LexToString(SmartObjectRuntime.GetRegisteredHandle()))
1288   Возвращает false
1291 Объявляет — FWorldConditionContextData ContextData(*SmartObjectRuntime.GetDefinition().GetWorldConditionSchema());
1292 Вызывает SetupConditionContextCommonDataInternal(ContextData, SmartObjectRuntime)
1294 Если (!ActivateObjectPreconditionsInternal(ContextData, SmartObjectRuntime))
1297   Возвращает false
1300 Объявляет — int32 SlotIndex = 0;
1301 Перебор — for (const FSmartObjectRuntimeSlot& Slot : SmartObjectRuntime.Slots)
1303   Если (!ActivateSlotPreconditionsInternal(ContextData, Slot, FSmartObjectSlotHandle(SmartObjectRuntime.GetRegisteredHandle(), SlotIndex)))
1306     Возвращает false
1308   Операция — SlotIndex++
1311 Возвращает true
```

<a id="sym-745765"></a>

## USmartObjectSubsystem::EvaluateObjectConditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1314 · function

```
bool USmartObjectSubsystem::EvaluateObjectConditionsInternal(const FWorldConditionContextData & ConditionContextData,const FSmartObjectRuntime & SmartObjectRuntime) const
```

AST · строки 1314–1344

```
1324 Если (!IsRunningOnServer() || SmartObjectRuntime.PreconditionState.GetNumConditions() == 0)
1326   Возвращает true
1330 Если (!TryActivatePreconditionsInternal(SmartObjectRuntime))
1333   Возвращает false
1336 Объявляет — const FWorldConditionContext Context(SmartObjectRuntime.PreconditionState, ConditionContextData);
1337 Если (!Context.IsTrue())
1339   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Preconditions for owning SmartObject '%s' failed."), *LexToString(SmartObjectRuntime.GetRegisteredHandle()))
1340   Возвращает false
1343 Возвращает true
```

<a id="sym-745766"></a>

## USmartObjectSubsystem::EvaluateSlotConditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1346 · function

```
bool USmartObjectSubsystem::EvaluateSlotConditionsInternal(FWorldConditionContextData & ConditionContextData,const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectSlotHandle & SlotHandle) const
```

AST · строки 1346–1381

```
1352 Объявляет — FWorldConditionQueryState& QueryState = SmartObjectRuntime.Slots[SlotHandle.GetSlotIndex()].PreconditionState;
1354 Если (!IsRunningOnServer() || QueryState.GetNumConditions() == 0)
1356   Возвращает true
1361 Если (!TryActivatePreconditionsInternal(SmartObjectRuntime))
1363   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Warning, TEXT("Preconditions for owning SmartObject '%s' can't be activated."), *LexToString(SmartObjectRuntime.GetRegisteredHandle()))
1364   Возвращает false
1368 Объявляет — const USmartObjectWorldConditionSchema* DefaultSchema = GetDefault<USmartObjectWorldConditionSchema>();
1369 Вызывает ensureMsgf(ConditionContextData.SetContextData(DefaultSchema->GetSlotHandleRef(), &SlotHandle), TEXT("Expecting USmartObjectWorldConditionSchema::SlotHandleRef to be valid."))
1373 Объявляет — const FWorldConditionContext Context(QueryState, ConditionContextData);
1374 Если (!Context.IsTrue())
1376   Вызывает UE_VLOG_UELOG(this, LogSmartObject, VeryVerbose, TEXT("Preconditions for slot '%s' failed."), *LexToString(SlotHandle))
1377   Возвращает false
1380 Возвращает true
```

<a id="sym-745767"></a>

## USmartObjectSubsystem::MarkSlotAsClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1383 · function

```
FSmartObjectClaimHandle USmartObjectSubsystem::MarkSlotAsClaimed(const FSmartObjectSlotHandle & SlotHandle,ESmartObjectClaimPriority ClaimPriority,const FConstStructView UserData)
```

AST · строки 1383–1439

```
1385 Если (!SlotHandle.IsValid())
1387   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Claiming using an unset SmartObject slot handle. Returning invalid FSmartObjectClaimHandle."))
1388   Возвращает FSmartObjectClaimHandle::InvalidHandle
1391 Объявляет — FSmartObjectClaimHandle OutClaimHandle(FSmartObjectClaimHandle::InvalidHandle);
1393 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(SlotHandle, [&OutClaimHandle, this, SlotHandle, ClaimPriority, UserData](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { // Fast test to see if slot can be claimed (Parent smart object is enabled AND slot is free and enabled) if (!Slot.CanBeClaimed(ClaimPriority)) { UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Can't claim slot handle '%s' since it is, or its owning SmartObject '%s', disabled or not free."), *LexToString(SlotHandle), *LexToString(SlotHandle.GetSmartObjectHandle())); return; } // We're overriding a claim, notify current listeners about the release.
			bool bIsClaimOverridden = false;
			if (Slot.GetState() == ESmartObjectSlotState::Claimed)
			{
				const FInstancedStruct Payload(MoveTemp(Slot.UserData));
				const FSmartObjectClaimHandle ExistingClaim(SlotHandle.SmartObjectHandle, SlotHandle, Slot.User);

				ensureMsgf(Slot.Release(ExistingClaim, /*bAborted*/ true), TEXT("Expecting the release to always succeed, since the slot can be claimed based on earlier check."));

				UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Released using handle '%s' due to claim override"), *LexToString(ExistingClaim));
				UE_VLOG_LOCATION(this, LogSmartObject, Display, GetSlotLocation(ExistingClaim).GetValue(), 50, FColor::White, TEXT("Released (Override)"));
				OnSlotChangedInternal(SmartObjectRuntime, Slot, ExistingClaim.SlotHandle, ESmartObjectChangeReason::OnReleased, Payload);

				bIsClaimOverridden = true;
			}

			const FSmartObjectUserHandle User(NextFreeUserID++);
			const bool bClaimed = Slot.Claim(User, ClaimPriority);

			const FSmartObjectClaimHandle ClaimHandle(SlotHandle.GetSmartObjectHandle(), SlotHandle, User);
			UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Claim %s for handle '%s'. Slot State is '%s'"),
				bClaimed ? TEXT("SUCCEEDED") : TEXT("FAILED"),
				*LexToString(ClaimHandle),
				*UEnum::GetValueAsString(Slot.GetState()));
			UE_CVLOG_LOCATION(bClaimed, this, LogSmartObject, Display, GetSlotLocation(ClaimHandle).GetValue(), 50, FColor::Yellow, TEXT("Claim %s"), bIsClaimOverridden ? TEXT("[Override]") : TEXT("")); if (bClaimed) { Slot.UserData = UserData; OnSlotChangedInternal(SmartObjectRuntime, Slot, SlotHandle, ESmartObjectChangeReason::OnClaimed, Slot.UserData); OutClaimHandle = ClaimHandle; } }, __FUNCTION__)
1438 Возвращает OutClaimHandle
```

<a id="sym-745768"></a>

## USmartObjectSubsystem::MarkSlotAsClaimed::__anonaecdb9770a02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1395 · function

```
USmartObjectSubsystem::MarkSlotAsClaimed::__anonaecdb9770a02(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1395–1436

```
1394 Захват лямбды — [&OutClaimHandle, this, SlotHandle, ClaimPriority, UserData]
1397 Если (!Slot.CanBeClaimed(ClaimPriority))
1399   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Can't claim slot handle '%s' since it is, or its owning SmartObject '%s', disabled or not free."), *LexToString(SlotHandle), *LexToString(SlotHandle.GetSmartObjectHandle()))
1401   Завершает вызов без значения
1405 Объявляет — bool bIsClaimOverridden = false;
1406 Если (Slot.GetState() == ESmartObjectSlotState::Claimed)
1408   Объявляет — const FInstancedStruct Payload(MoveTemp(Slot.UserData));
1409   Объявляет — const FSmartObjectClaimHandle ExistingClaim(SlotHandle.SmartObjectHandle, SlotHandle, Slot.User);
1411   Вызывает ensureMsgf(Slot.Release(ExistingClaim, /*bAborted*/ true), TEXT("Expecting the release to always succeed, since the slot can be claimed based on earlier check."))
1413   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Released using handle '%s' due to claim override"), *LexToString(ExistingClaim))
1414   Вызывает UE_VLOG_LOCATION(this, LogSmartObject, Display, GetSlotLocation(ExistingClaim).GetValue(), 50, FColor::White, TEXT("Released (Override)"))
1415   Вызывает OnSlotChangedInternal(SmartObjectRuntime, Slot, ExistingClaim.SlotHandle, ESmartObjectChangeReason::OnReleased, Payload)
1417   Записывает в bIsClaimOverridden значение true
1420 Объявляет — const FSmartObjectUserHandle User(NextFreeUserID++);
1421 Объявляет — const bool bClaimed = Slot.Claim(User, ClaimPriority);
1423 Объявляет — const FSmartObjectClaimHandle ClaimHandle(SlotHandle.GetSmartObjectHandle(), SlotHandle, User);
1424 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Claim %s for handle '%s'. Slot State is '%s'"), bClaimed ? TEXT("SUCCEEDED") : TEXT("FAILED"), *LexToString(ClaimHandle), *UEnum::GetValueAsString(Slot.GetState()))
1428 Вызывает UE_CVLOG_LOCATION(bClaimed, this, LogSmartObject, Display, GetSlotLocation(ClaimHandle).GetValue(), 50, FColor::Yellow, TEXT("Claim %s"), bIsClaimOverridden ? TEXT("[Override]") : TEXT(""))
1430 Если (bClaimed)
1432   Записывает в Slot.UserData значение UserData
1433   Вызывает OnSlotChangedInternal(SmartObjectRuntime, Slot, SlotHandle, ESmartObjectChangeReason::OnClaimed, Slot.UserData)
1434   Записывает в OutClaimHandle значение ClaimHandle
```

<a id="sym-745769"></a>

## USmartObjectSubsystem::CanBeClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1441 · function

```
bool USmartObjectSubsystem::CanBeClaimed(const FSmartObjectSlotHandle & SlotHandle,ESmartObjectClaimPriority ClaimPriority) const
```

AST · строки 1441–1451

```
1443 Объявляет — bool bOutCanBeClaimed = false;
1444 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&bOutCanBeClaimed, ClaimPriority](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { bOutCanBeClaimed = Slot.CanBeClaimed(ClaimPriority); }, __FUNCTION__)
1450 Возвращает bOutCanBeClaimed
```

<a id="sym-745770"></a>

## USmartObjectSubsystem::CanBeClaimed::__anonaecdb9770b02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1446 · function

```
USmartObjectSubsystem::CanBeClaimed::__anonaecdb9770b02(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1446–1448

```
1445 Захват лямбды — [&bOutCanBeClaimed, ClaimPriority]
1447 Записывает в bOutCanBeClaimed значение Slot.CanBeClaimed(ClaimPriority)
```

<a id="sym-745771"></a>

## USmartObjectSubsystem::IsSmartObjectValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1453 · function

```
bool USmartObjectSubsystem::IsSmartObjectValid(const FSmartObjectHandle SmartObjectHandle) const
```

AST · строки 1453–1463

```
1455 Объявляет — bool bOutIsValid = false;
1456 Вызывает ExecuteOnValidatedRuntime(SmartObjectHandle, [&bOutIsValid](const FSmartObjectRuntime& SmartObjectRuntime) { bOutIsValid = true; }, __FUNCTION__)
1462 Возвращает bOutIsValid
```

<a id="sym-745772"></a>

## USmartObjectSubsystem::IsSmartObjectValid::__anonaecdb9770c02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1458 · function

```
USmartObjectSubsystem::IsSmartObjectValid::__anonaecdb9770c02(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1458–1460

```
1457 Захват лямбды — [&bOutIsValid]
1459 Записывает в bOutIsValid значение true
```

<a id="sym-745773"></a>

## USmartObjectSubsystem::IsClaimedSmartObjectValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1465 · function

```
bool USmartObjectSubsystem::IsClaimedSmartObjectValid(const FSmartObjectClaimHandle & ClaimHandle) const
```

AST · строки 1465–1468

```
1467 Возвращает ClaimHandle.IsValid() && IsSmartObjectValid(ClaimHandle.SmartObjectHandle)
```

<a id="sym-745774"></a>

## USmartObjectSubsystem::IsSlotValidVerbose

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1470 · function

```
bool USmartObjectSubsystem::IsSlotValidVerbose(const FSmartObjectSlotHandle & SlotHandle,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1470–1475

```
1472 Вызывает UE_CVLOG_UELOG(!SlotHandle.IsValid(), this, LogSmartObject, Log, TEXT("%hs failed. SlotHandle is not set."), CallingFunctionName)
1474 Возвращает IsSmartObjectSlotValid(SlotHandle)
```

<a id="sym-745775"></a>

## USmartObjectSubsystem::IsSmartObjectSlotValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1477 · function

```
bool USmartObjectSubsystem::IsSmartObjectSlotValid(const FSmartObjectSlotHandle & SlotHandle) const
```

AST · строки 1477–1492

```
1479 Если (!SlotHandle.IsValid())
1481   Возвращает false
1484 Объявляет — bool bOutIsValid = false;
1485 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&bOutIsValid](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { bOutIsValid = true; }, __FUNCTION__)
1491 Возвращает bOutIsValid
```

<a id="sym-745776"></a>

## USmartObjectSubsystem::IsSmartObjectSlotValid::__anonaecdb9770d02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1487 · function

```
USmartObjectSubsystem::IsSmartObjectSlotValid::__anonaecdb9770d02(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1487–1489

```
1486 Захват лямбды — [&bOutIsValid]
1488 Записывает в bOutIsValid значение true
```

<a id="sym-745777"></a>

## USmartObjectSubsystem::GetBehaviorDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1494 · function

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::GetBehaviorDefinition(const FSmartObjectClaimHandle & ClaimHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

AST · строки 1494–1506

```
1499 Объявляет — const USmartObjectBehaviorDefinition* OutDefinition = nullptr;
1500 Вызывает ExecuteOnValidatedRuntime(ClaimHandle.SmartObjectHandle, [&OutDefinition, &ClaimHandle, &DefinitionClass](const FSmartObjectRuntime& SmartObjectRuntime) { OutDefinition = GetBehaviorDefinitionInternal(SmartObjectRuntime, ClaimHandle.SlotHandle, DefinitionClass); }, __FUNCTION__)
1505 Возвращает OutDefinition
```

<a id="sym-745778"></a>

## USmartObjectSubsystem::GetBehaviorDefinition::__anonaecdb9770e02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1502 · function

```
USmartObjectSubsystem::GetBehaviorDefinition::__anonaecdb9770e02(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1502–1504

```
1501 Захват лямбды — [&OutDefinition, &ClaimHandle, &DefinitionClass]
1503 Записывает в OutDefinition значение GetBehaviorDefinitionInternal(SmartObjectRuntime, ClaimHandle.SlotHandle, DefinitionClass)
```

<a id="sym-745779"></a>

## USmartObjectSubsystem::GetBehaviorDefinitionByRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1508 · function

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::GetBehaviorDefinitionByRequestResult(const FSmartObjectRequestResult & RequestResult,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

AST · строки 1508–1520

```
1513 Объявляет — const USmartObjectBehaviorDefinition* OutDefinition = nullptr;
1514 Вызывает ExecuteOnValidatedRuntime(RequestResult.SmartObjectHandle, [&OutDefinition, &RequestResult, &DefinitionClass](const FSmartObjectRuntime& SmartObjectRuntime) { OutDefinition = GetBehaviorDefinitionInternal(SmartObjectRuntime, RequestResult.SlotHandle, DefinitionClass); }, __FUNCTION__)
1519 Возвращает OutDefinition
```

<a id="sym-745780"></a>

## USmartObjectSubsystem::GetBehaviorDefinitionByRequestResult::__anonaecdb9770f02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1516 · function

```
USmartObjectSubsystem::GetBehaviorDefinitionByRequestResult::__anonaecdb9770f02(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1516–1518

```
1515 Захват лямбды — [&OutDefinition, &RequestResult, &DefinitionClass]
1517 Записывает в OutDefinition значение GetBehaviorDefinitionInternal(SmartObjectRuntime, RequestResult.SlotHandle, DefinitionClass)
```

<a id="sym-745781"></a>

## USmartObjectSubsystem::GetBehaviorDefinitionInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1522 · function

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::GetBehaviorDefinitionInternal(const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectSlotHandle & SlotHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

AST · строки 1522–1530

```
1528 Объявляет — const USmartObjectDefinition& Definition = SmartObjectRuntime.GetDefinition();
1529 Возвращает Definition.GetBehaviorDefinition(SlotHandle.GetSlotIndex(), DefinitionClass)
```

<a id="sym-745782"></a>

## USmartObjectSubsystem::MarkSlotAsOccupied

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1532 · function

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::MarkSlotAsOccupied(const FSmartObjectClaimHandle & ClaimHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

AST · строки 1532–1544

```
1537 Объявляет — const USmartObjectBehaviorDefinition* OutDefinition = nullptr;
1538 Вызывает ExecuteOnValidatedMutableRuntime(ClaimHandle.SmartObjectHandle, [this, &OutDefinition, &ClaimHandle, &DefinitionClass](FSmartObjectRuntime& SmartObjectRuntime) { OutDefinition = MarkSlotAsOccupiedInternal(SmartObjectRuntime, ClaimHandle, DefinitionClass); }, __FUNCTION__)
1543 Возвращает OutDefinition
```

<a id="sym-745783"></a>

## USmartObjectSubsystem::MarkSlotAsOccupied::__anonaecdb9771002

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1540 · function

```
USmartObjectSubsystem::MarkSlotAsOccupied::__anonaecdb9771002(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1540–1542

```
1539 Захват лямбды — [this, &OutDefinition, &ClaimHandle, &DefinitionClass]
1541 Записывает в OutDefinition значение MarkSlotAsOccupiedInternal(SmartObjectRuntime, ClaimHandle, DefinitionClass)
```

<a id="sym-745784"></a>

## USmartObjectSubsystem::MarkSlotAsOccupiedInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1546 · function

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::MarkSlotAsOccupiedInternal(FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectClaimHandle & ClaimHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

AST · строки 1546–1593

```
1552 Вызывает checkf(ClaimHandle.IsValid(), TEXT("This is an internal method that should only be called with an assigned claim handle"))
1554 Если (!SmartObjectRuntime.IsEnabled())
1556   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Can't use handle '%s' since associated object is disabled."), *LexToString(ClaimHandle))
1557   Возвращает nullptr
1560 Объявляет — const USmartObjectBehaviorDefinition* BehaviorDefinition = GetBehaviorDefinitionInternal(SmartObjectRuntime, ClaimHandle.SlotHandle, DefinitionClass);
1561 Если (BehaviorDefinition == nullptr)
1563   Объявляет — const UClass* ClassPtr = DefinitionClass.Get();
1564   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Warning, TEXT("Unable to find a behavior definition of type '%s' in '%s'"), ClassPtr != nullptr ? *ClassPtr->GetName(): TEXT("Null"), *SmartObjectRuntime.GetDefinition().GetPathName())
1566   Возвращает nullptr
1569 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Start using handle '%s'"), *LexToString(ClaimHandle))
1570 Вызывает UE_VLOG_LOCATION(this, LogSmartObject, Display, GetSlotLocation(ClaimHandle).GetValue(), 50, FColor::Green, TEXT("Use"))
1572 Объявляет — FSmartObjectRuntimeSlot& Slot = SmartObjectRuntime.Slots[ClaimHandle.SlotHandle.GetSlotIndex()];
1574 Если (Slot.GetState() == ESmartObjectSlotState::Claimed)
1576   Если (Slot.User == ClaimHandle.UserHandle)
1578     Записывает в Slot.State значение ESmartObjectSlotState::Occupied
1579     Вызывает OnSlotChangedInternal(SmartObjectRuntime, Slot, ClaimHandle.SlotHandle, ESmartObjectChangeReason::OnOccupied, Slot.UserData)
1580     Возвращает BehaviorDefinition
1583   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Fail to occupy slot '%s' for handle '%s': slot is s already assigned to '%s'"), *LexToString(Slot), *LexToString(ClaimHandle), *LexToString(Slot.User))
1586 Иначе
1588   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Fail to occupy slot '%s' for handle '%s': state is expected to be 'Claimed', but it is currently '%s'"), *LexToString(Slot), *LexToString(ClaimHandle), *UEnum::GetValueAsString(Slot.GetState()))
1592 Возвращает nullptr
```

<a id="sym-745785"></a>

## USmartObjectSubsystem::MarkSlotAsFree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1595 · function

```
bool USmartObjectSubsystem::MarkSlotAsFree(const FSmartObjectClaimHandle & ClaimHandle)
```

AST · строки 1595–1614

```
1597 Объявляет — bool bOutReleased = false;
1598 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(ClaimHandle.SlotHandle, [&bOutReleased, this, &ClaimHandle](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { // Keep user data to be used as payload in the notification event // since it will be released by the following call to Slot.Release const FInstancedStruct Payload(MoveTemp(Slot.UserData)); bOutReleased = Slot.Release(ClaimHandle, /*bAborted*/ false); if (bOutReleased) { UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Released using handle '%s'"), *LexToString(ClaimHandle)); UE_VLOG_LOCATION(this, LogSmartObject, Display, GetSlotLocation(ClaimHandle).GetValue(), 50, FColor::White, TEXT("Released")); OnSlotChangedInternal(SmartObjectRuntime, Slot, ClaimHandle.SlotHandle, ESmartObjectChangeReason::OnReleased, Payload); } }, __FUNCTION__)
1613 Возвращает bOutReleased
```

<a id="sym-745786"></a>

## USmartObjectSubsystem::MarkSlotAsFree::__anonaecdb9771102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1600 · function

```
USmartObjectSubsystem::MarkSlotAsFree::__anonaecdb9771102(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1600–1611

```
1599 Захват лямбды — [&bOutReleased, this, &ClaimHandle]
1603 Объявляет — const FInstancedStruct Payload(MoveTemp(Slot.UserData));
1604 Записывает в bOutReleased значение Slot.Release(ClaimHandle, /*bAborted*/ false)
1605 Если (bOutReleased)
1607   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Released using handle '%s'"), *LexToString(ClaimHandle))
1608   Вызывает UE_VLOG_LOCATION(this, LogSmartObject, Display, GetSlotLocation(ClaimHandle).GetValue(), 50, FColor::White, TEXT("Released"))
1609   Вызывает OnSlotChangedInternal(SmartObjectRuntime, Slot, ClaimHandle.SlotHandle, ESmartObjectChangeReason::OnReleased, Payload)
```

<a id="sym-745787"></a>

## USmartObjectSubsystem::ReadInstanceData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1616 · function

```
bool USmartObjectSubsystem::ReadInstanceData(const FSmartObjectHandle & Handle,TFunctionRef<void (FConstSmartObjectView)> Function) const
```

AST · строки 1616–1631

```
1618 Объявляет — bool bExecuted = false;
1619 Вызывает ExecuteOnValidatedRuntime(Handle, [Function, &Handle, &bExecuted](const FSmartObjectRuntime& SmartObjectRuntime) { FConstSmartObjectView ConstInstanceView(Handle, SmartObjectRuntime); if (ConstInstanceView.IsValid()) { Function(ConstInstanceView); bExecuted = true; } }, __FUNCTION__)
1630 Возвращает bExecuted
```

<a id="sym-745788"></a>

## USmartObjectSubsystem::ReadInstanceData::__anonaecdb9771202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1621 · function

```
USmartObjectSubsystem::ReadInstanceData::__anonaecdb9771202(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1621–1628

```
1620 Захват лямбды — [Function, &Handle, &bExecuted]
1622 Объявляет — FConstSmartObjectView ConstInstanceView(Handle, SmartObjectRuntime);
1623 Если (ConstInstanceView.IsValid())
1625   Вызывает Function(ConstInstanceView)
1626   Записывает в bExecuted значение true
```

<a id="sym-745789"></a>

## USmartObjectSubsystem::GetSlotState

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1633 · function

```
ESmartObjectSlotState USmartObjectSubsystem::GetSlotState(const FSmartObjectSlotHandle SlotHandle) const
```

AST · строки 1633–1642

```
1635 Объявляет — ESmartObjectSlotState OutSlotState = ESmartObjectSlotState::Invalid;
1636 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&OutSlotState](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { OutSlotState = Slot.GetState(); }, __FUNCTION__)
1641 Возвращает OutSlotState
```

<a id="sym-745790"></a>

## USmartObjectSubsystem::GetSlotState::__anonaecdb9771302

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1638 · function

```
USmartObjectSubsystem::GetSlotState::__anonaecdb9771302(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1638–1640

```
1637 Захват лямбды — [&OutSlotState]
1639 Записывает в OutSlotState значение Slot.GetState()
```

<a id="sym-745791"></a>

## USmartObjectSubsystem::GetSlotLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1644 · function

```
bool USmartObjectSubsystem::GetSlotLocation(const FSmartObjectClaimHandle & ClaimHandle,FVector & OutSlotLocation) const
```

AST · строки 1644–1649

```
1646 Объявляет — const TOptional<FVector> OptionalLocation = GetSlotLocation(ClaimHandle);
1647 Записывает в OutSlotLocation значение OptionalLocation.Get(FVector::ZeroVector)
1648 Возвращает OptionalLocation.IsSet()
```

<a id="sym-745792"></a>

## USmartObjectSubsystem::GetSlotLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1651 · function

```
TOptional<FVector> USmartObjectSubsystem::GetSlotLocation(const FSmartObjectRequestResult & Result) const
```

Возвращает результат GetSlotLocation с аргументами Result.SlotHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1651–1654

```
1653 Возвращает GetSlotLocation(Result.SlotHandle)
```

<a id="sym-745793"></a>

## USmartObjectSubsystem::GetSlotLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1656 · function

```
TOptional<FVector> USmartObjectSubsystem::GetSlotLocation(const FSmartObjectSlotHandle & SlotHandle) const
```

AST · строки 1656–1665

```
1658 Объявляет — TOptional<FVector> OutLocation;
1659 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&OutLocation](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { OutLocation = SmartObjectRuntime.Transform.TransformPosition(FVector(Slot.Offset)); }, __FUNCTION__)
1664 Возвращает OutLocation
```

<a id="sym-745794"></a>

## USmartObjectSubsystem::GetSlotLocation::__anonaecdb9771402

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1661 · function

```
USmartObjectSubsystem::GetSlotLocation::__anonaecdb9771402(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1661–1663

```
1660 Захват лямбды — [&OutLocation]
1662 Записывает в OutLocation значение SmartObjectRuntime.Transform.TransformPosition(FVector(Slot.Offset))
```

<a id="sym-745795"></a>

## USmartObjectSubsystem::GetSlotTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1667 · function

```
bool USmartObjectSubsystem::GetSlotTransform(const FSmartObjectClaimHandle & ClaimHandle,FTransform & OutSlotTransform) const
```

AST · строки 1667–1672

```
1669 Объявляет — const TOptional<FTransform> OptionalTransform = GetSlotTransform(ClaimHandle);
1670 Записывает в OutSlotTransform значение OptionalTransform.Get(FTransform::Identity)
1671 Возвращает OptionalTransform.IsSet()
```

<a id="sym-745796"></a>

## USmartObjectSubsystem::GetSlotTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1674 · function

```
TOptional<FTransform> USmartObjectSubsystem::GetSlotTransform(const FSmartObjectRequestResult & Result) const
```

Возвращает результат GetSlotTransform с аргументами Result.SlotHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1674–1677

```
1676 Возвращает GetSlotTransform(Result.SlotHandle)
```

<a id="sym-745797"></a>

## USmartObjectSubsystem::GetSlotTransformFromRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1679 · function

```
bool USmartObjectSubsystem::GetSlotTransformFromRequestResult(const FSmartObjectRequestResult & RequestResult,FTransform & OutSlotTransform) const
```

AST · строки 1679–1684

```
1681 Объявляет — const TOptional<FTransform> OptionalTransform = GetSlotTransform(RequestResult);
1682 Записывает в OutSlotTransform значение OptionalTransform.Get(FTransform::Identity)
1683 Возвращает OptionalTransform.IsSet()
```

<a id="sym-745798"></a>

## USmartObjectSubsystem::GetSlotTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1686 · function

```
TOptional<FTransform> USmartObjectSubsystem::GetSlotTransform(const FSmartObjectSlotHandle & SlotHandle) const
```

AST · строки 1686–1695

```
1688 Объявляет — TOptional<FTransform> OutTransform;
1689 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&OutTransform](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { OutTransform = Slot.GetSlotWorldTransform(SmartObjectRuntime.Transform); }, __FUNCTION__)
1694 Возвращает OutTransform
```

<a id="sym-745799"></a>

## USmartObjectSubsystem::GetSlotTransform::__anonaecdb9771502

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1691 · function

```
USmartObjectSubsystem::GetSlotTransform::__anonaecdb9771502(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1691–1693

```
1690 Захват лямбды — [&OutTransform]
1692 Записывает в OutTransform значение Slot.GetSlotWorldTransform(SmartObjectRuntime.Transform)
```

<a id="sym-745800"></a>

## USmartObjectSubsystem::GetSlotTransformChecked

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1697 · function

```
FTransform USmartObjectSubsystem::GetSlotTransformChecked(const FSmartObjectSlotHandle & SlotHandle) const
```

AST · строки 1697–1706

```
1699 Объявляет — FTransform OutTransform;
1700 Вызывает verify(ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&OutTransform](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { OutTransform = Slot.GetSlotWorldTransform(SmartObjectRuntime.Transform); }, __FUNCTION__))
1705 Возвращает OutTransform
```

<a id="sym-745801"></a>

## USmartObjectSubsystem::GetSlotTransformChecked::__anonaecdb9771602

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1702 · function

```
USmartObjectSubsystem::GetSlotTransformChecked::__anonaecdb9771602(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1702–1704

```
1701 Захват лямбды — [&OutTransform]
1703 Записывает в OutTransform значение Slot.GetSlotWorldTransform(SmartObjectRuntime.Transform)
```

<a id="sym-745802"></a>

## USmartObjectSubsystem::GetOwnerData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1708 · function

```
FConstStructView USmartObjectSubsystem::GetOwnerData(const FSmartObjectHandle Handle) const
```

AST · строки 1708–1721

```
1714 Объявляет — FConstStructView OutOwnerData;
1715 Вызывает verify(ExecuteOnValidatedRuntime(Handle, [&OutOwnerData](const FSmartObjectRuntime& SmartObjectRuntime) { OutOwnerData = SmartObjectRuntime.OwnerData; }, __FUNCTION__))
1720 Возвращает OutOwnerData
```

<a id="sym-745803"></a>

## USmartObjectSubsystem::GetOwnerData::__anonaecdb9771702

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1717 · function

```
USmartObjectSubsystem::GetOwnerData::__anonaecdb9771702(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1717–1719

```
1716 Захват лямбды — [&OutOwnerData]
1718 Записывает в OutOwnerData значение SmartObjectRuntime.OwnerData
```

<a id="sym-745804"></a>

## USmartObjectSubsystem::GetValidatedMutableRuntimeAndSlotInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1723 · function

```
bool USmartObjectSubsystem::GetValidatedMutableRuntimeAndSlotInternal(const FSmartObjectSlotHandle & SlotHandle,FSmartObjectRuntime * & OutSmartObjectRuntime,FSmartObjectRuntimeSlot * & OutSlot,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1723–1738

```
1725 Объявляет — const FSmartObjectRuntime* ConstSmartObjectRuntime = nullptr;
1726 Объявляет — const FSmartObjectRuntimeSlot* ConstSlot = nullptr;
1728 Если (GetValidatedRuntimeAndSlotInternal(SlotHandle, ConstSmartObjectRuntime, ConstSlot, CallingFunctionName))
1730   Записывает в OutSmartObjectRuntime значение const_cast<FSmartObjectRuntime*>(ConstSmartObjectRuntime)
1731   Записывает в OutSlot значение const_cast<FSmartObjectRuntimeSlot*>(ConstSlot)
1732   Возвращает true
1735 Записывает в OutSmartObjectRuntime значение nullptr
1736 Записывает в OutSlot значение nullptr
1737 Возвращает false
```

<a id="sym-745805"></a>

## USmartObjectSubsystem::ExecuteOnValidatedMutableRuntimeAndSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1740 · function

```
bool USmartObjectSubsystem::ExecuteOnValidatedMutableRuntimeAndSlot(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (FSmartObjectRuntime &,FSmartObjectRuntimeSlot &)> ExecFunction,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1740–1754

```
1742 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
1744 Объявляет — FSmartObjectRuntime* SmartObjectRuntime = nullptr;
1745 Объявляет — FSmartObjectRuntimeSlot* Slot = nullptr;
1746 Если (GetValidatedMutableRuntimeAndSlotInternal(SlotHandle, SmartObjectRuntime, Slot, CallingFunctionName))
1748   Вызывает UE_MT_SCOPED_INSTANCE_WRITE_LOCK()
1749   Вызывает UE_MT_SCOPED_INSTANCE_WRITE_ACCESS_DETECTOR()
1750   Вызывает ExecFunction(*SmartObjectRuntime, *Slot)
1751   Возвращает true
1753 Возвращает false
```

<a id="sym-745806"></a>

## USmartObjectSubsystem::GetValidatedRuntimeAndSlotInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1756 · function

```
bool USmartObjectSubsystem::GetValidatedRuntimeAndSlotInternal(const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectRuntime * & OutSmartObjectRuntime,const FSmartObjectRuntimeSlot * & OutSlot,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1756–1784

```
1758 Если (SlotHandle.IsValid())
1760   Если (const FSmartObjectRuntime* SmartObjectRuntime = GetRuntimeInstanceInternal(SlotHandle.GetSmartObjectHandle()))
1762     Если (SmartObjectRuntime->Slots.IsValidIndex(SlotHandle.GetSlotIndex()))
1764       Записывает в OutSmartObjectRuntime значение SmartObjectRuntime
1765       Записывает в OutSlot значение SmartObjectRuntime != nullptr ? &SmartObjectRuntime->Slots[SlotHandle.GetSlotIndex()] : nullptr
1766       Возвращает true
1769     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("%hs Invalid slot index %d (%d slots)."), CallingFunctionName, SlotHandle.GetSlotIndex(), SmartObjectRuntime->Slots.Num())
1771   Иначе
1773     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("%hs failed using handle '%s'. SmartObject is no longer part of the simulation."), CallingFunctionName, *LexToString(SlotHandle))
1776 Иначе
1778   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("%hs failed. Handle is not set."), CallingFunctionName)
1781 Записывает в OutSmartObjectRuntime значение nullptr
1782 Записывает в OutSlot значение nullptr
1783 Возвращает false
```

<a id="sym-745807"></a>

## USmartObjectSubsystem::ExecuteOnValidatedRuntimeAndSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1786 · function

```
bool USmartObjectSubsystem::ExecuteOnValidatedRuntimeAndSlot(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (const FSmartObjectRuntime &,const FSmartObjectRuntimeSlot &)> ExecFunction,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1786–1800

```
1788 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
1790 Объявляет — const FSmartObjectRuntime* SmartObjectRuntime = nullptr;
1791 Объявляет — const FSmartObjectRuntimeSlot* Slot = nullptr;
1792 Если (GetValidatedRuntimeAndSlotInternal(SlotHandle, SmartObjectRuntime, Slot, CallingFunctionName))
1794   Вызывает UE_MT_SCOPED_INSTANCE_READ_LOCK()
1795   Вызывает UE_MT_SCOPED_INSTANCE_READ_ACCESS_DETECTOR()
1796   Вызывает ExecFunction(*SmartObjectRuntime, *Slot)
1797   Возвращает true
1799 Возвращает false
```

<a id="sym-745808"></a>

## USmartObjectSubsystem::GetValidatedMutableRuntimeInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1802 · function

```
FSmartObjectRuntime * USmartObjectSubsystem::GetValidatedMutableRuntimeInternal(const FSmartObjectHandle Handle,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1802–1805

```
1804 Возвращает const_cast<FSmartObjectRuntime*>(GetValidatedRuntimeInternal(Handle, CallingFunctionName))
```

<a id="sym-745809"></a>

## USmartObjectSubsystem::ExecuteOnValidatedMutableRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1807 · function

```
bool USmartObjectSubsystem::ExecuteOnValidatedMutableRuntime(const FSmartObjectHandle Handle,TFunctionRef<void (FSmartObjectRuntime &)> ExecFunction,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1807–1818

```
1809 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
1810 Если (FSmartObjectRuntime* SmartObjectRuntime = GetValidatedMutableRuntimeInternal(Handle, CallingFunctionName))
1812   Вызывает UE_MT_SCOPED_INSTANCE_WRITE_LOCK()
1813   Вызывает UE_MT_SCOPED_INSTANCE_WRITE_ACCESS_DETECTOR()
1814   Вызывает ExecFunction(*SmartObjectRuntime)
1815   Возвращает true
1817 Возвращает false
```

<a id="sym-745810"></a>

## USmartObjectSubsystem::GetValidatedRuntimeInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1820 · function

```
const FSmartObjectRuntime * USmartObjectSubsystem::GetValidatedRuntimeInternal(const FSmartObjectHandle Handle,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1820–1828

```
1822 Объявляет — const FSmartObjectRuntime* SmartObjectRuntime = RuntimeSmartObjects.Find(Handle);
1823 Вызывает UE_CVLOG_UELOG(!Handle.IsValid(), this, LogSmartObject, Log, TEXT("%hs failed. Handle is not set."), CallingFunctionName)
1824 Вызывает UE_CVLOG_UELOG(Handle.IsValid() && SmartObjectRuntime == nullptr, this, LogSmartObject, Log, TEXT("%hs failed using handle '%s'. SmartObject is no longer part of the simulation."), CallingFunctionName, *LexToString(Handle))
1827 Возвращает SmartObjectRuntime
```

<a id="sym-745811"></a>

## USmartObjectSubsystem::ExecuteOnValidatedRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1830 · function

```
bool USmartObjectSubsystem::ExecuteOnValidatedRuntime(const FSmartObjectHandle Handle,TFunctionRef<void (const FSmartObjectRuntime &)> ExecFunction,const ANSICHAR * CallingFunctionName) const
```

AST · строки 1830–1841

```
1832 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
1833 Если (const FSmartObjectRuntime* SmartObjectRuntime = GetValidatedRuntimeInternal(Handle, CallingFunctionName))
1835   Вызывает UE_MT_SCOPED_INSTANCE_READ_LOCK()
1836   Вызывает UE_MT_SCOPED_INSTANCE_READ_ACCESS_DETECTOR()
1837   Вызывает ExecFunction(*SmartObjectRuntime)
1838   Возвращает true
1840 Возвращает false
```

<a id="sym-745812"></a>

## USmartObjectSubsystem::GetEventDelegate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1843 · function

```
FOnSmartObjectEvent * USmartObjectSubsystem::GetEventDelegate(const FSmartObjectHandle SmartObjectHandle)
```

AST · строки 1843–1852

```
1845 Объявляет — FOnSmartObjectEvent* OutEvent = nullptr;
1846 Вызывает ExecuteOnValidatedMutableRuntime(SmartObjectHandle, [&OutEvent](FSmartObjectRuntime& SmartObjectRuntime) { OutEvent = &SmartObjectRuntime.GetMutableEventDelegate(); }, __FUNCTION__)
1851 Возвращает OutEvent
```

<a id="sym-745813"></a>

## USmartObjectSubsystem::GetEventDelegate::__anonaecdb9771802

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1848 · function

```
USmartObjectSubsystem::GetEventDelegate::__anonaecdb9771802(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1848–1850

```
1847 Захват лямбды — [&OutEvent]
1849 Записывает в OutEvent значение &SmartObjectRuntime.GetMutableEventDelegate()
```

<a id="sym-745814"></a>

## USmartObjectSubsystem::GetInstanceTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1854 · function

```
const FGameplayTagContainer & USmartObjectSubsystem::GetInstanceTags(const FSmartObjectHandle Handle) const
```

Границы Ctags · строки 1854–1863

```
1856 Объявляет — const FGameplayTagContainer* OutTagContainer = nullptr;
1857 Вызывает ExecuteOnValidatedRuntime(Handle, [&OutTagContainer](const FSmartObjectRuntime& SmartObjectRuntime) { OutTagContainer = &SmartObjectRuntime.GetTags(); }, __FUNCTION__)
1862 Возвращает OutTagContainer ? *OutTagContainer : FGameplayTagContainer::EmptyContainer
```

<a id="sym-745815"></a>

## USmartObjectSubsystem::GetInstanceTags::__anonaecdb9771902

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1859 · function

```
USmartObjectSubsystem::GetInstanceTags::__anonaecdb9771902(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1859–1861

```
1858 Захват лямбды — [&OutTagContainer]
1860 Записывает в OutTagContainer значение &SmartObjectRuntime.GetTags()
```

<a id="sym-745816"></a>

## USmartObjectSubsystem::AddTagToInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1865 · function

```
void USmartObjectSubsystem::AddTagToInstance(const FSmartObjectHandle Handle,const FGameplayTag & Tag)
```

AST · строки 1865–1872

```
1867 Вызывает ExecuteOnValidatedMutableRuntime(Handle, [&Tag](FSmartObjectRuntime& SmartObjectRuntime) { AddTagToInstanceInternal(SmartObjectRuntime, Tag); }, __FUNCTION__)
```

<a id="sym-745817"></a>

## USmartObjectSubsystem::AddTagToInstance::__anonaecdb9771a02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1869 · function

```
USmartObjectSubsystem::AddTagToInstance::__anonaecdb9771a02(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1869–1871

```
1868 Захват лямбды — [&Tag]
1870 Вызывает AddTagToInstanceInternal(SmartObjectRuntime, Tag)
```

<a id="sym-745818"></a>

## USmartObjectSubsystem::RemoveTagFromInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1874 · function

```
void USmartObjectSubsystem::RemoveTagFromInstance(const FSmartObjectHandle Handle,const FGameplayTag & Tag)
```

AST · строки 1874–1881

```
1876 Вызывает ExecuteOnValidatedMutableRuntime(Handle, [&Tag](FSmartObjectRuntime& SmartObjectRuntime) { RemoveTagFromInstanceInternal(SmartObjectRuntime, Tag); }, __FUNCTION__)
```

<a id="sym-745819"></a>

## USmartObjectSubsystem::RemoveTagFromInstance::__anonaecdb9771b02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1878 · function

```
USmartObjectSubsystem::RemoveTagFromInstance::__anonaecdb9771b02(FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 1878–1880

```
1877 Захват лямбды — [&Tag]
1879 Вызывает RemoveTagFromInstanceInternal(SmartObjectRuntime, Tag)
```

<a id="sym-745820"></a>

## USmartObjectSubsystem::GetSlotTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1883 · function

```
const FGameplayTagContainer & USmartObjectSubsystem::GetSlotTags(const FSmartObjectSlotHandle SlotHandle) const
```

Границы Ctags · строки 1883–1892

```
1885 Объявляет — const FGameplayTagContainer* OutTagContainer = nullptr;
1886 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&OutTagContainer](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { OutTagContainer = &Slot.Tags; }, __FUNCTION__)
1891 Возвращает OutTagContainer ? *OutTagContainer : FGameplayTagContainer::EmptyContainer
```

<a id="sym-745821"></a>

## USmartObjectSubsystem::GetSlotTags::__anonaecdb9771c02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1888 · function

```
USmartObjectSubsystem::GetSlotTags::__anonaecdb9771c02(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1888–1890

```
1887 Захват лямбды — [&OutTagContainer]
1889 Записывает в OutTagContainer значение &Slot.Tags
```

<a id="sym-745822"></a>

## USmartObjectSubsystem::AddTagToSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1894 · function

```
void USmartObjectSubsystem::AddTagToSlot(const FSmartObjectSlotHandle SlotHandle,const FGameplayTag & Tag)
```

AST · строки 1894–1910

```
1896 Если (!Tag.IsValid())
1898   Завершает вызов без значения
1901 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(SlotHandle, [&Tag, &SlotHandle](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { if (!Slot.Tags.HasTag(Tag)) { Slot.Tags.AddTagFast(Tag); OnSlotChangedInternal(SmartObjectRuntime, Slot, SlotHandle, ESmartObjectChangeReason::OnTagAdded, Slot.GetUserData(), Tag); } }, __FUNCTION__)
```

<a id="sym-745823"></a>

## USmartObjectSubsystem::AddTagToSlot::__anonaecdb9771d02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1903 · function

```
USmartObjectSubsystem::AddTagToSlot::__anonaecdb9771d02(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1903–1909

```
1902 Захват лямбды — [&Tag, &SlotHandle]
1904 Если (!Slot.Tags.HasTag(Tag))
1906   Вызывает Slot.Tags.AddTagFast(Tag)
1907   Вызывает OnSlotChangedInternal(SmartObjectRuntime, Slot, SlotHandle, ESmartObjectChangeReason::OnTagAdded, Slot.GetUserData(), Tag)
```

<a id="sym-745824"></a>

## USmartObjectSubsystem::RemoveTagFromSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1912 · function

```
bool USmartObjectSubsystem::RemoveTagFromSlot(const FSmartObjectSlotHandle SlotHandle,const FGameplayTag & Tag)
```

AST · строки 1912–1931

```
1914 Если (!Tag.IsValid())
1916   Возвращает false
1919 Объявляет — bool bOutTagRemoved = false;
1920 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(SlotHandle, [&bOutTagRemoved, Tag, &SlotHandle](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { if (Slot.Tags.RemoveTag(Tag)) { OnSlotChangedInternal(SmartObjectRuntime, Slot, SlotHandle, ESmartObjectChangeReason::OnTagRemoved, Slot.GetUserData(), Tag); bOutTagRemoved = true; } }, __FUNCTION__)
1930 Возвращает bOutTagRemoved
```

<a id="sym-745825"></a>

## USmartObjectSubsystem::RemoveTagFromSlot::__anonaecdb9771e02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1922 · function

```
USmartObjectSubsystem::RemoveTagFromSlot::__anonaecdb9771e02(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1922–1928

```
1921 Захват лямбды — [&bOutTagRemoved, Tag, &SlotHandle]
1923 Если (Slot.Tags.RemoveTag(Tag))
1925   Вызывает OnSlotChangedInternal(SmartObjectRuntime, Slot, SlotHandle, ESmartObjectChangeReason::OnTagRemoved, Slot.GetUserData(), Tag)
1926   Записывает в bOutTagRemoved значение true
```

<a id="sym-745826"></a>

## USmartObjectSubsystem::SetSlotEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1933 · function

```
bool USmartObjectSubsystem::SetSlotEnabled(const FSmartObjectSlotHandle SlotHandle,const bool bEnabled)
```

AST · строки 1933–1958

```
1935 Объявляет — bool bOutPreviousValue = false;
1936 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(SlotHandle, [&bOutPreviousValue, bEnabled, &SlotHandle](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { // Using 'IsEnabled' that combines both slot and smart object enabled state bOutPreviousValue = Slot.IsEnabled(); // Always set slot enabled state even if combined result might not be affected Slot.bSlotEnabled = bEnabled; // Using new combined value to detect changes if (Slot.IsEnabled() != bOutPreviousValue) { OnSlotChangedInternal( SmartObjectRuntime, Slot, SlotHandle, Slot.IsEnabled() ? ESmartObjectChangeReason::OnSlotEnabled : ESmartObjectChangeReason::OnSlotDisabled, Slot.UserData); } }, __FUNCTION__)
1957 Возвращает bOutPreviousValue
```

<a id="sym-745827"></a>

## USmartObjectSubsystem::SetSlotEnabled::__anonaecdb9771f02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1938 · function

```
USmartObjectSubsystem::SetSlotEnabled::__anonaecdb9771f02(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1938–1955

```
1937 Захват лямбды — [&bOutPreviousValue, bEnabled, &SlotHandle]
1940 Записывает в bOutPreviousValue значение Slot.IsEnabled()
1943 Записывает в Slot.bSlotEnabled значение bEnabled
1946 Если (Slot.IsEnabled() != bOutPreviousValue)
1948   Вызывает OnSlotChangedInternal( SmartObjectRuntime, Slot, SlotHandle, Slot.IsEnabled() ? ESmartObjectChangeReason::OnSlotEnabled : ESmartObjectChangeReason::OnSlotDisabled, Slot.UserData)
```

<a id="sym-745828"></a>

## USmartObjectSubsystem::SendSlotEvent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1960 · function

```
bool USmartObjectSubsystem::SendSlotEvent(const FSmartObjectSlotHandle & SlotHandle,const FGameplayTag EventTag,const FConstStructView Payload)
```

AST · строки 1960–1980

```
1962 Объявляет — bool bOutEventSent = false;
1963 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(SlotHandle, [&bOutEventSent, &SlotHandle, &EventTag, Payload](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { // Runtime slot lifetime is bound to the runtime smart object, so it should always be available. if (SmartObjectRuntime.GetEventDelegate().IsBound()) { FSmartObjectEventData Data; Data.SmartObjectHandle = SlotHandle.GetSmartObjectHandle(); Data.SlotHandle = SlotHandle; Data.Reason = ESmartObjectChangeReason::OnEvent; Data.Tag = EventTag; Data.EventPayload = Payload; SmartObjectRuntime.GetEventDelegate().Broadcast(Data); bOutEventSent = true; } }, __FUNCTION__)
1979 Возвращает bOutEventSent
```

<a id="sym-745829"></a>

## USmartObjectSubsystem::SendSlotEvent::__anonaecdb9772002

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1965 · function

```
USmartObjectSubsystem::SendSlotEvent::__anonaecdb9772002(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 1965–1978

```
1964 Захват лямбды — [&bOutEventSent, &SlotHandle, &EventTag, Payload]
1967 Если (SmartObjectRuntime.GetEventDelegate().IsBound())
1969   Объявляет — FSmartObjectEventData Data;
1970   Записывает в Data.SmartObjectHandle значение SlotHandle.GetSmartObjectHandle()
1971   Записывает в Data.SlotHandle значение SlotHandle
1972   Записывает в Data.Reason значение ESmartObjectChangeReason::OnEvent
1973   Записывает в Data.Tag значение EventTag
1974   Записывает в Data.EventPayload значение Payload
1975   Вызывает SmartObjectRuntime.GetEventDelegate().Broadcast(Data)
1976   Записывает в bOutEventSent значение true
```

<a id="sym-745830"></a>

## USmartObjectSubsystem::AddTagToInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1982 · function

```
void USmartObjectSubsystem::AddTagToInstanceInternal(FSmartObjectRuntime & SmartObjectRuntime,const FGameplayTag & Tag)
```

AST · строки 1982–1994

```
1984 Если (!SmartObjectRuntime.Tags.HasTag(Tag))
1986   Вызывает SmartObjectRuntime.Tags.AddTagFast(Tag)
1988   Объявляет — FSmartObjectEventData Data;
1989   Записывает в Data.SmartObjectHandle значение SmartObjectRuntime.GetRegisteredHandle()
1990   Записывает в Data.Reason значение ESmartObjectChangeReason::OnTagAdded
1991   Записывает в Data.Tag значение Tag
1992   Вызывает SmartObjectRuntime.OnEvent.Broadcast(Data)
```

<a id="sym-745831"></a>

## USmartObjectSubsystem::RemoveTagFromInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 1996 · function

```
void USmartObjectSubsystem::RemoveTagFromInstanceInternal(FSmartObjectRuntime & SmartObjectRuntime,const FGameplayTag & Tag)
```

AST · строки 1996–2006

```
1998 Если (SmartObjectRuntime.Tags.RemoveTag(Tag))
2000   Объявляет — FSmartObjectEventData Data;
2001   Записывает в Data.SmartObjectHandle значение SmartObjectRuntime.GetRegisteredHandle()
2002   Записывает в Data.Reason значение ESmartObjectChangeReason::OnTagRemoved
2003   Записывает в Data.Tag значение Tag
2004   Вызывает SmartObjectRuntime.OnEvent.Broadcast(Data)
```

<a id="sym-745832"></a>

## USmartObjectSubsystem::OnSlotChangedInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2008 · function

```
void USmartObjectSubsystem::OnSlotChangedInternal(const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectRuntimeSlot & Slot,const FSmartObjectSlotHandle & SlotHandle,const ESmartObjectChangeReason Reason,const FConstStructView Payload,const FGameplayTag ChangedTag)
```

AST · строки 2008–2027

```
2017 Если (SmartObjectRuntime.GetEventDelegate().IsBound())
2019   Объявляет — FSmartObjectEventData Data;
2020   Записывает в Data.SmartObjectHandle значение SlotHandle.GetSmartObjectHandle()
2021   Записывает в Data.SlotHandle значение SlotHandle
2022   Записывает в Data.Reason значение Reason
2023   Записывает в Data.Tag значение ChangedTag
2024   Записывает в Data.EventPayload значение Payload
2025   Вызывает SmartObjectRuntime.GetEventDelegate().Broadcast(Data)
```

<a id="sym-745833"></a>

## USmartObjectSubsystem::RegisterSlotInvalidationCallback

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2029 · function

```
void USmartObjectSubsystem::RegisterSlotInvalidationCallback(const FSmartObjectClaimHandle & ClaimHandle,const FOnSlotInvalidated & Callback)
```

AST · строки 2029–2036

```
2031 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(ClaimHandle.SlotHandle, [&Callback](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { Slot.OnSlotInvalidatedDelegate = Callback; }, __FUNCTION__)
```

<a id="sym-745834"></a>

## USmartObjectSubsystem::RegisterSlotInvalidationCallback::__anonaecdb9772102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2033 · function

```
USmartObjectSubsystem::RegisterSlotInvalidationCallback::__anonaecdb9772102(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2033–2035

```
2032 Захват лямбды — [&Callback]
2034 Записывает в Slot.OnSlotInvalidatedDelegate значение Callback
```

<a id="sym-745835"></a>

## USmartObjectSubsystem::UnregisterSlotInvalidationCallback

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2038 · function

```
void USmartObjectSubsystem::UnregisterSlotInvalidationCallback(const FSmartObjectClaimHandle & ClaimHandle)
```

AST · строки 2038–2045

```
2040 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(ClaimHandle.SlotHandle, [](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { Slot.OnSlotInvalidatedDelegate.Unbind(); }, __FUNCTION__)
```

<a id="sym-745836"></a>

## USmartObjectSubsystem::UnregisterSlotInvalidationCallback::__anonaecdb9772202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2042 · function

```
USmartObjectSubsystem::UnregisterSlotInvalidationCallback::__anonaecdb9772202(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2042–2044

```
2041 Захват лямбды — []
2043 Вызывает Slot.OnSlotInvalidatedDelegate.Unbind()
```

<a id="sym-745837"></a>

## USmartObjectSubsystem::GetSlotEventDelegate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2047 · function

```
FOnSmartObjectEvent * USmartObjectSubsystem::GetSlotEventDelegate(const FSmartObjectSlotHandle & SlotHandle)
```

AST · строки 2047–2056

```
2049 Объявляет — FOnSmartObjectEvent* OutEventDelegate = nullptr;
2050 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(SlotHandle, [&OutEventDelegate](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { OutEventDelegate = &SmartObjectRuntime.GetMutableEventDelegate(); }, __FUNCTION__)
2055 Возвращает OutEventDelegate
```

<a id="sym-745838"></a>

## USmartObjectSubsystem::GetSlotEventDelegate::__anonaecdb9772302

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2052 · function

```
USmartObjectSubsystem::GetSlotEventDelegate::__anonaecdb9772302(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2052–2054

```
2051 Захват лямбды — [&OutEventDelegate]
2053 Записывает в OutEventDelegate значение &SmartObjectRuntime.GetMutableEventDelegate()
```

<a id="sym-745839"></a>

## USmartObjectSubsystem::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2059 · function

```
void USmartObjectSubsystem::DebugDraw(FDebugRenderSceneProxy * DebugProxy) const
```

AST · строки 2059–2074

```
2061 Если (!bRuntimeInitialized)
2063   Завершает вызов без значения
2066 Вызывает checkfSlow(SpacePartition != nullptr, TEXT("Space partition is expected to be valid since we use the plugins default in OnWorldComponentsUpdated."))
2067 Вызывает SpacePartition->Draw(DebugProxy)
2069 Цикл — for (auto It(RuntimeSmartObjects.CreateConstIterator()); It; ++It)
2071   Объявляет — const FSmartObjectRuntime& Runtime = It.Value();
2072   Вызывает DebugProxy->Boxes.Emplace(Runtime.Bounds, GColorList.Blue)
```

<a id="sym-745840"></a>

## USmartObjectSubsystem::AddSlotData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2077 · function

```
void USmartObjectSubsystem::AddSlotData(const FSmartObjectClaimHandle & ClaimHandle,const FConstStructView InData)
```

AST · строки 2077–2099

```
2079 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(ClaimHandle.SlotHandle, [InData](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { // If we have a data of same type, override, else add. bool bFound = false; for (FStructView Data : Slot.StateData) { if (Data.GetScriptStruct() == InData.GetScriptStruct()) { Data.GetScriptStruct()->CopyScriptStruct(Data.GetMemory(), InData.GetMemory()); bFound = true; break; } } if (!bFound) { Slot.StateData.Append({ InData }); } }, __FUNCTION__)
```

<a id="sym-745841"></a>

## USmartObjectSubsystem::AddSlotData::__anonaecdb9772402

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2081 · function

```
USmartObjectSubsystem::AddSlotData::__anonaecdb9772402(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2081–2098

```
2080 Захват лямбды — [InData]
2083 Объявляет — bool bFound = false;
2084 Перебор — for (FStructView Data : Slot.StateData)
2086   Если (Data.GetScriptStruct() == InData.GetScriptStruct())
2088     Вызывает Data.GetScriptStruct()->CopyScriptStruct(Data.GetMemory(), InData.GetMemory())
2089     Записывает в bFound значение true
2090     Выходит из ближайшего цикла или switch — break;
2094 Если (!bFound)
2096   Вызывает Slot.StateData.Append({ InData })
```

<a id="sym-745842"></a>

## USmartObjectSubsystem::ReadSlotData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2101 · function

```
bool USmartObjectSubsystem::ReadSlotData(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (FConstSmartObjectSlotView)> Function) const
```

AST · строки 2101–2116

```
2103 Объявляет — bool bExecuted = false;
2104 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [Function, &SlotHandle, &bExecuted](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { FConstSmartObjectSlotView ConstSlotView(SlotHandle, SmartObjectRuntime, Slot); if (ConstSlotView.IsValid()) { Function(ConstSlotView); bExecuted = true; } }, __FUNCTION__)
2115 Возвращает bExecuted
```

<a id="sym-745843"></a>

## USmartObjectSubsystem::ReadSlotData::__anonaecdb9772502

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2106 · function

```
USmartObjectSubsystem::ReadSlotData::__anonaecdb9772502(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2106–2113

```
2105 Захват лямбды — [Function, &SlotHandle, &bExecuted]
2107 Объявляет — FConstSmartObjectSlotView ConstSlotView(SlotHandle, SmartObjectRuntime, Slot);
2108 Если (ConstSlotView.IsValid())
2110   Вызывает Function(ConstSlotView)
2111   Записывает в bExecuted значение true
```

<a id="sym-745844"></a>

## USmartObjectSubsystem::MutateSlotData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2118 · function

```
bool USmartObjectSubsystem::MutateSlotData(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (const FSmartObjectSlotView &)> Function) const
```

AST · строки 2118–2133

```
2120 Объявляет — bool bExecuted = false;
2121 Вызывает ExecuteOnValidatedMutableRuntimeAndSlot(SlotHandle, [Function, &SlotHandle, &bExecuted](FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot) { FSmartObjectSlotView SlotView(SlotHandle, SmartObjectRuntime, Slot); if (SlotView.IsValid()) { Function(SlotView); bExecuted = true; } }, __FUNCTION__)
2132 Возвращает bExecuted
```

<a id="sym-745845"></a>

## USmartObjectSubsystem::MutateSlotData::__anonaecdb9772602

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2123 · function

```
USmartObjectSubsystem::MutateSlotData::__anonaecdb9772602(FSmartObjectRuntime& SmartObjectRuntime, FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2123–2130

```
2122 Захват лямбды — [Function, &SlotHandle, &bExecuted]
2124 Объявляет — FSmartObjectSlotView SlotView(SlotHandle, SmartObjectRuntime, Slot);
2125 Если (SlotView.IsValid())
2127   Вызывает Function(SlotView)
2128   Записывает в bExecuted значение true
```

<a id="sym-745846"></a>

## USmartObjectSubsystem::FindSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2135 · function

```
void USmartObjectSubsystem::FindSlots(const FSmartObjectHandle Handle,const FSmartObjectRequestFilter & Filter,TArray<FSmartObjectSlotHandle> & OutSlots,const FConstStructView UserData) const
```

AST · строки 2135–2142

```
2137 Вызывает ExecuteOnValidatedRuntime(Handle, [this, &Handle, &Filter, &OutSlots, UserData](const FSmartObjectRuntime& SmartObjectRuntime) { FindSlotsInternal(Handle, SmartObjectRuntime, Filter, OutSlots, UserData); }, __FUNCTION__)
```

<a id="sym-745847"></a>

## USmartObjectSubsystem::FindSlots::__anonaecdb9772702

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2139 · function

```
USmartObjectSubsystem::FindSlots::__anonaecdb9772702(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 2139–2141

```
2138 Захват лямбды — [this, &Handle, &Filter, &OutSlots, UserData]
2140 Вызывает FindSlotsInternal(Handle, SmartObjectRuntime, Filter, OutSlots, UserData)
```

<a id="sym-745848"></a>

## USmartObjectSubsystem::GetAllSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2144 · function

```
void USmartObjectSubsystem::GetAllSlots(const FSmartObjectHandle Handle,TArray<FSmartObjectSlotHandle> & OutSlots) const
```

AST · строки 2144–2155

```
2146 Вызывает ExecuteOnValidatedRuntime(Handle, [&OutSlots, &Handle](const FSmartObjectRuntime& SmartObjectRuntime) { OutSlots.Reserve(SmartObjectRuntime.Slots.Num()); for (int32 Index = 0; Index < SmartObjectRuntime.Slots.Num(); Index++) { OutSlots.Add(FSmartObjectSlotHandle(Handle, Index)); } }, __FUNCTION__)
```

<a id="sym-745849"></a>

## USmartObjectSubsystem::GetAllSlots::__anonaecdb9772802

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2148 · function

```
USmartObjectSubsystem::GetAllSlots::__anonaecdb9772802(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 2148–2154

```
2147 Захват лямбды — [&OutSlots, &Handle]
2149 Вызывает OutSlots.Reserve(SmartObjectRuntime.Slots.Num())
2150 Цикл — for (int32 Index = 0; Index < SmartObjectRuntime.Slots.Num(); Index++)
2152   Вызывает OutSlots.Add(FSmartObjectSlotHandle(Handle, Index))
```

<a id="sym-745850"></a>

## USmartObjectSubsystem::EvaluateConditionsForFilteringInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2157 · function

```
bool USmartObjectSubsystem::EvaluateConditionsForFilteringInternal(const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectSlotHandle & SlotHandle,FWorldConditionContextData & ContextData,const FConstStructView UserData,TPair<const FSmartObjectRuntime *,bool> & LastEvaluatedRuntime) const
```

AST · строки 2157–2189

```
2166 Если (&SmartObjectRuntime != LastEvaluatedRuntime.Key)
2168   Записывает в LastEvaluatedRuntime.Key значение &SmartObjectRuntime
2171   Объявляет — const UWorldConditionSchema* PrevSchema = ContextData.GetSchema();
2172   Если (PrevSchema == nullptr || PrevSchema != SmartObjectRuntime.GetDefinition().GetWorldConditionSchema())
2174     Вызывает ContextData.SetSchema(*SmartObjectRuntime.GetDefinition().GetWorldConditionSchema())
2177     Вызывает BindPropertiesFromStructInternal(ContextData, UserData)
2181   Вызывает SetupConditionContextCommonDataInternal(ContextData, SmartObjectRuntime)
2184   Записывает в LastEvaluatedRuntime.Value значение EvaluateObjectConditionsInternal(ContextData, SmartObjectRuntime)
2188 Возвращает LastEvaluatedRuntime.Value ? EvaluateSlotConditionsInternal(ContextData, SmartObjectRuntime, SlotHandle) : false
```

<a id="sym-745851"></a>

## USmartObjectSubsystem::ExecuteOnSlotFilteredBySelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2191 · function

```
void USmartObjectSubsystem::ExecuteOnSlotFilteredBySelectionConditions(const TConstStridedView<FSmartObjectSlotHandle> SlotsToFilter,const FConstStructView UserData,TFunctionRef<void (const int32 Index)> ExecFunction) const
```

AST · строки 2191–2235

```
2197 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
2199 Объявляет — FWorldConditionContextData ContextData;
2200 Объявляет — TPair<const FSmartObjectRuntime*, bool> LastEvaluatedSmartObjectRuntime = {nullptr, false};
2202 Объявляет — const FSmartObjectRuntime* CurrentRuntime = nullptr;
2203 Объявляет — FSmartObjectHandle CurrentRuntimeHandle = {};
2206 Объявляет — int32 Index = 0;
2208 Перебор — for (const FSmartObjectSlotHandle& SlotHandle : SlotsToFilter)
2210   Объявляет — const FSmartObjectHandle ObjectHandle = SlotHandle.GetSmartObjectHandle();
2211   Если (!CurrentRuntime || CurrentRuntimeHandle != ObjectHandle)
2213     Записывает в CurrentRuntimeHandle значение ObjectHandle
2214     Записывает в CurrentRuntime значение GetValidatedRuntimeInternal(CurrentRuntimeHandle, __FUNCTION__)
2217   Если (CurrentRuntime && CurrentRuntime->Slots.IsValidIndex(SlotHandle.GetSlotIndex()))
2219     Вызывает UE_MT_SCOPED_INSTANCE_READ_LOCK()
2220     Вызывает UE_MT_SCOPED_INSTANCE_READ_ACCESS_DETECTOR()
2221     Если (EvaluateConditionsForFilteringInternal(*CurrentRuntime, SlotHandle, ContextData, UserData, LastEvaluatedSmartObjectRuntime))
2223       Вызывает ExecFunction(Index)
2226   Иначе
2228     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("%hs failed using handle '%s'. Slot is no longer part of the simulation. Consider calling IsSmartObjectSlotValid to avoid this message."), __FUNCTION__, *LexToString(SlotHandle))
2233   Операция — Index++
```

<a id="sym-745852"></a>

## USmartObjectSubsystem::FilterSlotsBySelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2237 · function

```
TArray<FSmartObjectSlotHandle> USmartObjectSubsystem::FilterSlotsBySelectionConditions(const TConstArrayView<FSmartObjectSlotHandle> & SlotsToFilter,const FConstStructView UserData) const
```

AST · строки 2237–2253

```
2242 Объявляет — TArray<FSmartObjectSlotHandle> OutResults;
2243 Вызывает OutResults.Reserve(SlotsToFilter.Num())
2245 Вызывает ExecuteOnSlotFilteredBySelectionConditions(MakeConstStridedView(SlotsToFilter), UserData, [&OutResults, SlotsToFilter](const int32 Index) { OutResults.Add(SlotsToFilter[Index]); })
2251 Вызывает OutResults.Shrink()
2252 Возвращает MoveTemp(OutResults)
```

<a id="sym-745853"></a>

## USmartObjectSubsystem::FilterSlotsBySelectionConditions::__anonaecdb9772902

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2247 · function

```
USmartObjectSubsystem::FilterSlotsBySelectionConditions::__anonaecdb9772902(const int32 Index)
```

Лямбда AST · строки 2247–2249

```
2246 Захват лямбды — [&OutResults, SlotsToFilter]
2248 Вызывает OutResults.Add(SlotsToFilter[Index])
```

<a id="sym-745854"></a>

## USmartObjectSubsystem::FilterResultsBySelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2255 · function

```
TArray<FSmartObjectRequestResult> USmartObjectSubsystem::FilterResultsBySelectionConditions(const TConstArrayView<FSmartObjectRequestResult> & ResultsToFilter,const FConstStructView UserData) const
```

AST · строки 2255–2271

```
2260 Объявляет — TArray<FSmartObjectRequestResult> OutResults;
2261 Вызывает OutResults.Reserve(ResultsToFilter.Num())
2263 Вызывает ExecuteOnSlotFilteredBySelectionConditions(MakeConstStridedView(ResultsToFilter, &FSmartObjectRequestResult::SlotHandle), UserData, [&OutResults, ResultsToFilter](const int32 Index) { OutResults.Add(ResultsToFilter[Index]); })
2269 Вызывает OutResults.Shrink()
2270 Возвращает MoveTemp(OutResults)
```

<a id="sym-745855"></a>

## USmartObjectSubsystem::FilterResultsBySelectionConditions::__anonaecdb9772a02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2265 · function

```
USmartObjectSubsystem::FilterResultsBySelectionConditions::__anonaecdb9772a02(const int32 Index)
```

Лямбда AST · строки 2265–2267

```
2264 Захват лямбды — [&OutResults, ResultsToFilter]
2266 Вызывает OutResults.Add(ResultsToFilter[Index])
```

<a id="sym-745856"></a>

## USmartObjectSubsystem::EvaluateSelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2273 · function

```
bool USmartObjectSubsystem::EvaluateSelectionConditions(const FSmartObjectSlotHandle & SlotHandle,const FConstStructView UserData) const
```

AST · строки 2273–2287

```
2275 Объявляет — FWorldConditionContextData ContextData;
2276 Объявляет — TPair<const FSmartObjectRuntime*, bool> LastEvaluatedSmartObjectRuntime = {nullptr, false};
2278 Объявляет — bool bOutConditionsPassed = false;
2279 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&bOutConditionsPassed, this, &SlotHandle, &ContextData, UserData, &LastEvaluatedSmartObjectRuntime] (const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { bOutConditionsPassed = EvaluateConditionsForFilteringInternal(SmartObjectRuntime, SlotHandle, ContextData, UserData, LastEvaluatedSmartObjectRuntime); }, __FUNCTION__)
2286 Возвращает bOutConditionsPassed
```

<a id="sym-745857"></a>

## USmartObjectSubsystem::EvaluateSelectionConditions::__anonaecdb9772b02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2282 · function

```
USmartObjectSubsystem::EvaluateSelectionConditions::__anonaecdb9772b02(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2282–2284

```
2280 Захват лямбды — [&bOutConditionsPassed, this, &SlotHandle, &ContextData, UserData, &LastEvaluatedSmartObjectRuntime]
2283 Записывает в bOutConditionsPassed значение EvaluateConditionsForFilteringInternal(SmartObjectRuntime, SlotHandle, ContextData, UserData, LastEvaluatedSmartObjectRuntime)
```

<a id="sym-745858"></a>

## USmartObjectSubsystem::FindEntranceLocationForSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2289 · function

```
bool USmartObjectSubsystem::FindEntranceLocationForSlot(const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectSlotEntranceLocationRequest & Request,FSmartObjectSlotEntranceLocationResult & Result) const
```

AST · строки 2289–2292

```
2291 Возвращает FindEntranceLocationInternal(SlotHandle, FSmartObjectSlotEntranceHandle(), Request, Result)
```

<a id="sym-745859"></a>

## USmartObjectSubsystem::UpdateEntranceLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2294 · function

```
bool USmartObjectSubsystem::UpdateEntranceLocation(const FSmartObjectSlotEntranceHandle & EntranceHandle,const FSmartObjectSlotEntranceLocationRequest & Request,FSmartObjectSlotEntranceLocationResult & Result) const
```

AST · строки 2294–2297

```
2296 Возвращает FindEntranceLocationInternal(EntranceHandle.GetSlotHandle(), EntranceHandle, Request, Result)
```

<a id="sym-745860"></a>

## USmartObjectSubsystem::FindEntranceLocationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2299 · function

```
bool USmartObjectSubsystem::FindEntranceLocationInternal(const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectSlotEntranceHandle & SlotEntranceHandle,const FSmartObjectSlotEntranceLocationRequest & Request,FSmartObjectSlotEntranceLocationResult & OutResult) const
```

AST · строки 2299–2338

```
2306 Записывает в OutResult значение {}
2307 Объявляет — bool bOutHasResult = false;
2309 Вызывает ExecuteOnValidatedRuntimeAndSlot(SlotHandle, [&bOutHasResult, this, &Request, &SlotHandle, &SlotEntranceHandle, &OutResult](const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot) { UWorld* World = GetWorld(); FSmartObjectValidationContext ValidationContext; if (!ValidationContext.Init(World, Request, SmartObjectRuntime.GetOwnerActor())) { return; } const FSmartObjectSlotDefinition& SlotDefinition = SmartObjectRuntime.GetDefinition().GetSlot(SlotHandle.GetSlotIndex()); const FTransform& SlotTransform = Slot.GetSlotWorldTransform(SmartObjectRuntime.Transform); QueryValidatedSlotEntranceLocationsInternal( World, ValidationContext, Request, SlotHandle, SlotDefinition, SlotTransform, SlotEntranceHandle, [&OutResult = OutResult, &bOutHasResult](const FSmartObjectSlotEntranceLocationResult& Result) { if (Result.bIsValid) { OutResult = Result; bOutHasResult = true; return false; // Stop iterating } return true; // Continue }); }, __FUNCTION__)
2337 Возвращает bOutHasResult
```

<a id="sym-745861"></a>

## USmartObjectSubsystem::FindEntranceLocationInternal::__anonaecdb9772c02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2311 · function

```
USmartObjectSubsystem::FindEntranceLocationInternal::__anonaecdb9772c02(const FSmartObjectRuntime& SmartObjectRuntime, const FSmartObjectRuntimeSlot& Slot)
```

Лямбда AST · строки 2311–2335

```
2310 Захват лямбды — [&bOutHasResult, this, &Request, &SlotHandle, &SlotEntranceHandle, &OutResult]
2312 Объявляет — UWorld* World = GetWorld();
2314 Объявляет — FSmartObjectValidationContext ValidationContext;
2315 Если (!ValidationContext.Init(World, Request, SmartObjectRuntime.GetOwnerActor()))
2317   Завершает вызов без значения
2320 Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = SmartObjectRuntime.GetDefinition().GetSlot(SlotHandle.GetSlotIndex());
2321 Объявляет — const FTransform& SlotTransform = Slot.GetSlotWorldTransform(SmartObjectRuntime.Transform);
2323 Вызывает QueryValidatedSlotEntranceLocationsInternal( World, ValidationContext, Request, SlotHandle, SlotDefinition, SlotTransform, SlotEntranceHandle, [&OutResult = OutResult, &bOutHasResult](const FSmartObjectSlotEntranceLocationResult& Result) { if (Result.bIsValid) { OutResult = Result; bOutHasResult = true; return false; // Stop iterating } return true; // Continue })
```

<a id="sym-745862"></a>

## USmartObjectSubsystem::FindEntranceLocationInternal::__anonaecdb9772c02::__anonaecdb9772d02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2326 · function

```
USmartObjectSubsystem::FindEntranceLocationInternal::__anonaecdb9772c02::__anonaecdb9772d02(const FSmartObjectSlotEntranceLocationResult& Result)
```

Лямбда AST · строки 2326–2334

```
2325 Захват лямбды — [&OutResult = OutResult, &bOutHasResult]
2327 Если (Result.bIsValid)
2329   Записывает в OutResult значение Result
2330   Записывает в bOutHasResult значение true
2331   Возвращает false
2333 Возвращает true
```

<a id="sym-745863"></a>

## USmartObjectSubsystem::QueryAllValidatedEntranceLocations

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2340 · function

```
bool USmartObjectSubsystem::QueryAllValidatedEntranceLocations(const UWorld * World,const USmartObjectDefinition & SmartObjectDefinition,const FTransform & SmartObjectTransform,const AActor * SkipActor,const FSmartObjectSlotEntranceLocationRequest & Request,TArray<FSmartObjectSlotEntranceLocationResult> & Results)
```

AST · строки 2340–2371

```
2349 Объявляет — FSmartObjectValidationContext ValidationContext;
2350 Если (!ValidationContext.Init(World, Request, SkipActor))
2352   Возвращает false
2355 Объявляет — TConstArrayView<FSmartObjectSlotDefinition> SlotDefinitions = SmartObjectDefinition.GetSlots();
2356 Перебор — for (TConstEnumerateRef<const FSmartObjectSlotDefinition> SlotDefinition : EnumerateRange(SlotDefinitions))
2358   Объявляет — const FTransform& SlotTransform = SmartObjectDefinition.GetSlotWorldTransform(SlotDefinition.GetIndex(), SmartObjectTransform);
2359   Объявляет — const FSmartObjectSlotHandle SlotHandle({}, SlotDefinition.GetIndex());
2361   Вызывает QueryValidatedSlotEntranceLocationsInternal( World, ValidationContext, Request, SlotHandle, *SlotDefinition, SlotTransform, {}, [&Results](const FSmartObjectSlotEntranceLocationResult& Result) { Results.Add(Result); return true; // Continue })
2370 Возвращает Results.Num() > 0
```

<a id="sym-745864"></a>

## USmartObjectSubsystem::QueryAllValidatedEntranceLocations::__anonaecdb9772e02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2364 · function

```
USmartObjectSubsystem::QueryAllValidatedEntranceLocations::__anonaecdb9772e02(const FSmartObjectSlotEntranceLocationResult& Result)
```

Лямбда AST · строки 2364–2367

```
2363 Захват лямбды — [&Results]
2365 Вызывает Results.Add(Result)
2366 Возвращает true
```

<a id="sym-745865"></a>

## USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2373 · function

```
void USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal(const UWorld * World,FSmartObjectValidationContext & ValidationContext,const FSmartObjectSlotEntranceLocationRequest & Request,const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectSlotDefinition & SlotDefinition,const FTransform & SlotTransform,const FSmartObjectSlotEntranceHandle & SlotEntranceHandle,TFunctionRef<bool (const FSmartObjectSlotEntranceLocationResult &)> ResultFunc)
```

AST · строки 2373–2594

```
2384 Операция — struct FSmartObjectSlotEntranceCandidate { FVector Location; FRotator Rotation; NavNodeRef NodeRef; FVector::FReal DistanceSqr = 0.0; const FSmartObjectSlotEntranceAnnotation* EntranceAnnotation = nullptr; ESmartObjectEntrancePriority SelectionPriority = ESmartObjectEntrancePriority::Normal; bool bTraceGroundLocation = false; bool bCheckTransitionTrajectory = false; FSmartObjectSlotEntranceHandle Handle; }
2397 Объявляет — TArray<FSmartObjectAnnotationCollider> SlotColliders;
2398 Объявляет — TArray<FSmartObjectSlotEntranceCandidate, TInlineAllocator<8>> Candidates;
2400 Объявляет — const bool bIncludeEntries = Request.LocationType == ESmartObjectSlotNavigationLocationType::Entry;
2401 Объявляет — const bool bIncludeExits = Request.LocationType == ESmartObjectSlotNavigationLocationType::Exit;
2403 Перебор — for (TConstEnumerateRef<const FSmartObjectDefinitionDataProxy> DataProxy : EnumerateRange(SlotDefinition.DefinitionData))
2405   Если (const FSmartObjectSlotEntranceAnnotation* EntranceAnnotation = DataProxy->Data.GetPtr<FSmartObjectSlotEntranceAnnotation>())
2408     Если (SlotEntranceHandle.Type == FSmartObjectSlotEntranceHandle::EType::Entrance && SlotEntranceHandle.Index != DataProxy.GetIndex())
2411       Переходит к следующей итерации — continue;
2414     Если ((EntranceAnnotation->bIsEntry == bIncludeEntries || EntranceAnnotation->bIsExit == bIncludeExits) && EntranceAnnotation->HasTransform())
2418       Объявляет — const FTransform EntryTransform = EntranceAnnotation->GetAnnotationWorldTransform(SlotTransform);
2419       Объявляет — FSmartObjectSlotEntranceCandidate& Candidate = Candidates.AddDefaulted_GetRef();
2420       Записывает в Candidate.Location значение EntryTransform.GetLocation()
2421       Записывает в Candidate.Rotation значение EntryTransform.GetRotation().Rotator()
2422       Записывает в Candidate.EntranceAnnotation значение EntranceAnnotation
2423       Записывает в Candidate.bTraceGroundLocation значение EntranceAnnotation->bTraceGroundLocation
2424       Записывает в Candidate.bCheckTransitionTrajectory значение EntranceAnnotation->bCheckTransitionTrajectory
2425       Записывает в Candidate.SelectionPriority значение EntranceAnnotation->SelectionPriority
2426       Записывает в Candidate.Handle значение FSmartObjectSlotEntranceHandle(SlotHandle, FSmartObjectSlotEntranceHandle::EType::Entrance, DataProxy.GetIndex())
2429   Иначе
2429     Если (const FSmartObjectAnnotation_SlotUserCollision* UserCollisionAnnotation = DataProxy->Data.GetPtr<FSmartObjectAnnotation_SlotUserCollision>())
2431       Вызывает UserCollisionAnnotation->GetColliders(ValidationContext.UserCapsuleParams, SlotTransform, SlotColliders)
2435 Если ((Candidates.IsEmpty() && Request.bUseSlotLocationAsFallback) || SlotEntranceHandle.Type == FSmartObjectSlotEntranceHandle::EType::Slot)
2438   Объявляет — FSmartObjectSlotEntranceCandidate& Candidate = Candidates.AddDefaulted_GetRef();
2439   Записывает в Candidate.Location значение SlotTransform.GetLocation()
2440   Записывает в Candidate.Rotation значение SlotTransform.GetRotation().Rotator()
2441   Записывает в Candidate.bTraceGroundLocation значение true
2442   Записывает в Candidate.Handle значение FSmartObjectSlotEntranceHandle(SlotHandle, FSmartObjectSlotEntranceHandle::EType::Slot)
2446 Если (Candidates.IsEmpty())
2448   Завершает вызов без значения
2452 Если (Candidates.Num() > 1)
2454   Если (Request.SelectMethod == FSmartObjectSlotEntrySelectionMethod::NearestToSearchLocation)
2456     Перебор — for (FSmartObjectSlotEntranceCandidate& Candidate : Candidates)
2458       Записывает в Candidate.DistanceSqr значение FVector::DistSquared(Request.SearchLocation, Candidate.Location)
2461     Вызывает Candidates.Sort([](const FSmartObjectSlotEntranceCandidate& A, const FSmartObjectSlotEntranceCandidate& B) { if (A.SelectionPriority == B.SelectionPriority) { return A.DistanceSqr < B.DistanceSqr; } return A.SelectionPriority > B.SelectionPriority; })
2470   Иначе
2473     Вызывает Candidates.StableSort([](const FSmartObjectSlotEntranceCandidate& A, const FSmartObjectSlotEntranceCandidate& B) { return A.SelectionPriority > B.SelectionPriority; })
2480 Вызывает check(Candidates.Num() > 0)
2483 Объявляет — bool bIsSlotCollisionsValid = true;
2484 Если (Request.bCheckSlotLocationOverlap && !SlotColliders.IsEmpty())
2487   Если (UE::SmartObject::Annotations::TestCollidersOverlap(*World, SlotColliders, ValidationContext.TransitionTraceParams, ValidationContext.TransitionTraceQueryParams))
2489     Записывает в bIsSlotCollisionsValid значение false
2497 Перебор — for (FSmartObjectSlotEntranceCandidate& Candidate : Candidates)
2499   Объявляет — const FBox SearchBounds(Candidate.Location - ValidationContext.NavigationSearchExtents, Candidate.Location + ValidationContext.NavigationSearchExtents);
2501   Объявляет — bool bIsValid = bIsSlotCollisionsValid;
2504   Если (bIsValid && Request.bProjectNavigationLocation)
2507     Объявляет — FNavLocation NavLocation;
2508     Если (!UE::SmartObject::Annotations::ProjectNavigationLocation(*ValidationContext.NavigationData, Candidate.Location, SearchBounds, ValidationContext.NavigationFilter, Request.UserActor, NavLocation))
2511       Записывает в bIsValid значение false
2513     Иначе
2515       Записывает в Candidate.Location значение NavLocation.Location
2516       Записывает в Candidate.NodeRef значение NavLocation.NodeRef
2521   Если (bIsValid && Request.bTraceGroundLocation && Candidate.bTraceGroundLocation)
2525     Объявляет — FVector GroundLocation;
2526     Если (!UE::SmartObject::Annotations::TraceGroundLocation(*World, Candidate.Location, SearchBounds, ValidationContext.GroundTraceParams, ValidationContext.GroundTraceQueryParams, GroundLocation))
2529       Записывает в bIsValid значение false
2531     Иначе
2533       Записывает в Candidate.Location значение GroundLocation
2540   Если (bIsValid && Request.bCheckEntranceLocationOverlap)
2543     Объявляет — const FSmartObjectAnnotationCollider Collider = ValidationContext.UserCapsuleParams.GetAsCollider(Candidate.Location, Candidate.Rotation.Quaternion());
2544     Если (UE::SmartObject::Annotations::TestCollidersOverlap(*World, { Collider }, ValidationContext.TransitionTraceParams, ValidationContext.TransitionTraceQueryParams))
2547       Записывает в bIsValid значение false
2552   Если (bIsValid && Request.bCheckTransitionTrajectory && Candidate.bCheckTransitionTrajectory && Candidate.EntranceAnnotation)
2558     Объявляет — TArray<FSmartObjectAnnotationCollider> Colliders;
2559     Вызывает Candidate.EntranceAnnotation->GetTrajectoryColliders(SlotTransform, Colliders)
2561     Если (UE::SmartObject::Annotations::TestCollidersOverlap(*World, Colliders, ValidationContext.TransitionTraceParams, ValidationContext.TransitionTraceQueryParams))
2564       Записывает в bIsValid значение false
2569   Объявляет — FSmartObjectSlotEntranceLocationResult Result;
2571   Записывает в Result.Location значение Candidate.Location
2572   Записывает в Result.Rotation значение Candidate.Rotation
2573   Записывает в Result.NodeRef значение Request.bProjectNavigationLocation ? Candidate.NodeRef : INVALID_NAVNODEREF
2574   Если (Candidate.EntranceAnnotation)
2576     Записывает в Result.Tags значение Candidate.EntranceAnnotation->Tags
2579   Если (Request.LocationType == ESmartObjectSlotNavigationLocationType::Exit)
2582     Записывает в Result.Rotation значение Result.Rotation.Add(0.0, 180.0, 0.0).Clamp()
2585   Записывает в Result.EntranceHandle значение Candidate.Handle
2586   Записывает в Result.bIsValid значение bIsValid
2588   Объявляет — const bool bShouldContinue = ResultFunc(Result);
2589   Если (!bShouldContinue)
2591     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-745866"></a>

## USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal::__anonaecdb9772f02

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2462 · function

```
USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal::__anonaecdb9772f02(const FSmartObjectSlotEntranceCandidate& A, const FSmartObjectSlotEntranceCandidate& B)
```

Лямбда AST · строки 2462–2468

```
2461 Захват лямбды — []
2463 Если (A.SelectionPriority == B.SelectionPriority)
2465   Возвращает A.DistanceSqr < B.DistanceSqr
2467 Возвращает A.SelectionPriority > B.SelectionPriority
```

<a id="sym-745867"></a>

## USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal::__anonaecdb9773002

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2474 · function

```
USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal::__anonaecdb9773002(const FSmartObjectSlotEntranceCandidate& A, const FSmartObjectSlotEntranceCandidate& B)
```

Лямбда AST · строки 2474–2476

```
2473 Захват лямбды — []
2475 Возвращает A.SelectionPriority > B.SelectionPriority
```

<a id="sym-745868"></a>

## USmartObjectSubsystem::FindSlotsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2596 · function

```
void USmartObjectSubsystem::FindSlotsInternal(const FSmartObjectHandle Handle,const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectRequestFilter & Filter,TArray<FSmartObjectSlotHandle> & OutResults,const FConstStructView UserData,UE::SmartObject::FDefinitionFilterCache * DefinitionFilterCache,UE::SmartObject::FPropertyBindingCache * PropertyCache) const
```

AST с фрагментами · строки 2596–2721

```
2598 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SmartObject_FilterSlots")
2600 Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2601   Объявляет — auto RecordObjectRejection = [&Filter, Handle](ESmartObjectFilterRejection Reason) { if (Filter.DebugRejections) { FSmartObjectDebugObjectRejection& Rejection = Filter.DebugRejections->ObjectRejections.AddDefaulted_GetRef(); Rejection.SmartObjectHandle = Handle; Rejection.Reason = Reason; } };
2611   Объявляет — auto RecordSlotRejection = [&Filter, Handle](int32 SlotIndex, ESmartObjectSlotFilterRejection Reason) { if (Filter.DebugRejections) { FSmartObjectDebugSlotRejection& Rejection = Filter.DebugRejections->SlotRejections.AddDefaulted_GetRef(); Rejection.SmartObjectHandle = Handle; Rejection.SlotIndex = SlotIndex; Rejection.Reason = Reason; } };
2624 Если (!SmartObjectRuntime.IsEnabled())
2626   Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2627     Вызывает RecordObjectRejection(ESmartObjectFilterRejection::SmartObjectDisabled)
2629   Завершает вызов без значения
2632 Объявляет — const USmartObjectDefinition& Definition = SmartObjectRuntime.GetDefinition();
2633 Объявляет — const int32 NumSlots = Definition.GetSlots().Num();
2634 Вызывает checkf(NumSlots > 0, TEXT("Definition should contain slot definitions at this point"))
2635 Вызывает checkf(SmartObjectRuntime.Slots.Num() == NumSlots, TEXT("Number of runtime slot handles should match number of slot definitions"))
2638 Если (Filter.Predicate && !Filter.Predicate(SmartObjectRuntime.GetRegisteredHandle()))
2640   Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2641     Вызывает RecordObjectRejection(ESmartObjectFilterRejection::PredicateRejected)
2643   Завершает вызов без значения
2647 Объявляет — UE::SmartObject::FSlotIndicesArray ValidSlotIndices;
2648 Если (DefinitionFilterCache)
2650   Если (UE::SmartObject::FSlotIndicesArray* CachedIndices = DefinitionFilterCache->Find(&Definition))
2652     Записывает в ValidSlotIndices значение *CachedIndices
2654   Иначе
2656     Вызывает FindMatchingSlotDefinitionIndicesInternal(Definition, Filter, ValidSlotIndices)
2657     Вызывает DefinitionFilterCache->Add(&Definition, { ValidSlotIndices })
2660 Иначе
2662   Вызывает FindMatchingSlotDefinitionIndicesInternal(Definition, Filter, ValidSlotIndices)
2665 Объявляет — FWorldConditionContextData ConditionContextData;
2666 Вызывает ConditionContextData.SetSchema(*Definition.GetWorldConditionSchema())
2669 Вызывает SetupConditionContextCommonDataInternal(ConditionContextData, SmartObjectRuntime)
2672 Вызывает BindPropertiesFromStructInternal(ConditionContextData, UserData, PropertyCache)
2675 Если (Filter.bShouldEvaluateConditions && !EvaluateObjectConditionsInternal(ConditionContextData, SmartObjectRuntime))
2677   Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2678     Вызывает RecordObjectRejection(ESmartObjectFilterRejection::ObjectPreconditionsFailed)
2680   Завершает вызов без значения
2684 Перебор — for (const int32 SlotIndex : ValidSlotIndices)
2686   Объявляет — const FSmartObjectRuntimeSlot& RuntimeSlot = SmartObjectRuntime.GetSlot(SlotIndex);
2688   Если (!Filter.bShouldIncludeDisabledSlots && !RuntimeSlot.IsEnabled())
2690     Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2691       Вызывает RecordSlotRejection(SlotIndex, ESmartObjectSlotFilterRejection::SlotDisabled)
2693     Переходит к следующей итерации — continue;
2696   Если (Filter.bShouldIncludeClaimedSlots || RuntimeSlot.State == ESmartObjectSlotState::Free || (RuntimeSlot.State == ESmartObjectSlotState::Claimed && RuntimeSlot.ClaimedPriority < Filter.ClaimPriority))
2701     Объявляет — const FSmartObjectSlotHandle SlotHandle(Handle, SlotIndex);
2704     Если (Filter.bShouldEvaluateConditions && !EvaluateSlotConditionsInternal(ConditionContextData, SmartObjectRuntime, SlotHandle))
2706       Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2707         Вызывает RecordSlotRejection(SlotIndex, ESmartObjectSlotFilterRejection::SlotPreconditionsFailed)
2709       Переходит к следующей итерации — continue;
2712     Вызывает OutResults.Add(SlotHandle)
2714   Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2715     Операция — else { RecordSlotRejection(SlotIndex, ESmartObjectSlotFilterRejection::SlotClaimedByHigherPriority); }
```

<a id="sym-745869"></a>

## USmartObjectSubsystem::FindSlotsInternal::__anonaecdb9773102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2602 · function

```
USmartObjectSubsystem::FindSlotsInternal::__anonaecdb9773102(ESmartObjectFilterRejection Reason)
```

Лямбда AST · строки 2602–2609

```
2601 Захват лямбды — [&Filter, Handle]
2603 Если (Filter.DebugRejections)
2605   Объявляет — FSmartObjectDebugObjectRejection& Rejection = Filter.DebugRejections->ObjectRejections.AddDefaulted_GetRef();
2606   Записывает в Rejection.SmartObjectHandle значение Handle
2607   Записывает в Rejection.Reason значение Reason
```

<a id="sym-745870"></a>

## USmartObjectSubsystem::FindSlotsInternal::__anonaecdb9773202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2612 · function

```
USmartObjectSubsystem::FindSlotsInternal::__anonaecdb9773202(int32 SlotIndex, ESmartObjectSlotFilterRejection Reason)
```

Лямбда AST · строки 2612–2620

```
2611 Захват лямбды — [&Filter, Handle]
2613 Если (Filter.DebugRejections)
2615   Объявляет — FSmartObjectDebugSlotRejection& Rejection = Filter.DebugRejections->SlotRejections.AddDefaulted_GetRef();
2616   Записывает в Rejection.SmartObjectHandle значение Handle
2617   Записывает в Rejection.SlotIndex значение SlotIndex
2618   Записывает в Rejection.Reason значение Reason
```

<a id="sym-745871"></a>

## USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2723 · function

```
void USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal(const USmartObjectDefinition & Definition,const FSmartObjectRequestFilter & Filter,UE::SmartObject::FSlotIndicesArray & OutValidIndices)
```

AST · строки 2723–2825

```
2725 Объявляет — const ESmartObjectTagFilteringPolicy UserTagsFilteringPolicy = Definition.GetUserTagsFilteringPolicy();
2727 Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2728   Объявляет — auto RecordDefinitionRejection = [&Filter, &Definition](int32 SlotIndex, ESmartObjectDefinitionFilterRejection Reason) { if (Filter.DebugRejections) { FSmartObjectDebugDefinitionRejection& Rejection = Filter.DebugRejections->DefinitionRejections.AddDefaulted_GetRef(); Rejection.Definition = &Definition; Rejection.SlotIndex = SlotIndex; Rejection.Reason = Reason; } };
2741 Объявляет — auto MatchesTagQueryFunc = [](const FGameplayTagQuery& Query, const FGameplayTagContainer& Tags){ return Query.IsEmpty() || Query.Matches(Tags); };
2746 Если (UserTagsFilteringPolicy == ESmartObjectTagFilteringPolicy::Combine && !MatchesTagQueryFunc(Definition.GetUserTagFilter(), Filter.UserTags))
2749   Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2750     Если (Filter.DebugRejections)
2752       Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> SlotDefinitions = Definition.GetSlots();
2753       Цикл — for (int32 SlotIndex = 0; SlotIndex < SlotDefinitions.Num(); ++SlotIndex)
2755         Вызывает RecordDefinitionRejection(SlotIndex, ESmartObjectDefinitionFilterRejection::CombinedUserTagMismatch)
2759   Завершает вызов без значения
2763 Объявляет — const TConstArrayView<FSmartObjectSlotDefinition> SlotDefinitions = Definition.GetSlots();
2764 Вызывает OutValidIndices.Reserve(SlotDefinitions.Num())
2765 Цикл — for (int32 SlotIndex = 0; SlotIndex < SlotDefinitions.Num(); ++SlotIndex)
2767   Объявляет — const FSmartObjectSlotDefinition& Slot = SlotDefinitions[SlotIndex];
2770   Если (!Filter.BehaviorDefinitionClasses.IsEmpty())
2772     Объявляет — bool bMatchesAny = false;
2773     Перебор — for (const TSubclassOf<USmartObjectBehaviorDefinition>& BehaviorDefinitionClass : Filter.BehaviorDefinitionClasses)
2775       Если (Definition.GetBehaviorDefinition(SlotIndex, BehaviorDefinitionClass) != nullptr)
2777         Записывает в bMatchesAny значение true
2778         Выходит из ближайшего цикла или switch — break;
2782     Если (!bMatchesAny)
2784       Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2785         Вызывает RecordDefinitionRejection(SlotIndex, ESmartObjectDefinitionFilterRejection::BehaviorDefinitionMismatch)
2787       Переходит к следующей итерации — continue;
2792   Объявляет — FGameplayTagContainer ActivityTags;
2793   Вызывает Definition.GetSlotActivityTags(Slot, ActivityTags)
2794   Если (!MatchesTagQueryFunc(Filter.ActivityRequirements, ActivityTags))
2796     Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2797       Вызывает RecordDefinitionRejection(SlotIndex, ESmartObjectDefinitionFilterRejection::ActivityTagMismatch)
2799     Переходит к следующей итерации — continue;
2805   Если (UserTagsFilteringPolicy == ESmartObjectTagFilteringPolicy::Combine && !MatchesTagQueryFunc(Slot.UserTagFilter, Filter.UserTags))
2808     Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2809       Вызывает RecordDefinitionRejection(SlotIndex, ESmartObjectDefinitionFilterRejection::UserTagMismatch)
2811     Переходит к следующей итерации — continue;
2814   Если (UserTagsFilteringPolicy == ESmartObjectTagFilteringPolicy::Override && !MatchesTagQueryFunc((Slot.UserTagFilter.IsEmpty() ? Definition.GetUserTagFilter() : Slot.UserTagFilter), Filter.UserTags))
2817     Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2818       Вызывает RecordDefinitionRejection(SlotIndex, ESmartObjectDefinitionFilterRejection::UserTagMismatch)
2820     Переходит к следующей итерации — continue;
2823   Вызывает OutValidIndices.Add(SlotIndex)
```

<a id="sym-745872"></a>

## USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal::__anonaecdb9773302

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2729 · function

```
USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal::__anonaecdb9773302(int32 SlotIndex, ESmartObjectDefinitionFilterRejection Reason)
```

Лямбда AST · строки 2729–2737

```
2728 Захват лямбды — [&Filter, &Definition]
2730 Если (Filter.DebugRejections)
2732   Объявляет — FSmartObjectDebugDefinitionRejection& Rejection = Filter.DebugRejections->DefinitionRejections.AddDefaulted_GetRef();
2733   Записывает в Rejection.Definition значение &Definition
2734   Записывает в Rejection.SlotIndex значение SlotIndex
2735   Записывает в Rejection.Reason значение Reason
```

<a id="sym-745873"></a>

## USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal::__anonaecdb9773402

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2741 · function

```
USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal::__anonaecdb9773402(const FGameplayTagQuery& Query, const FGameplayTagContainer& Tags)
```

Лямбда AST · строки 2741–2741

```
2741 Захват лямбды — []
2741 Возвращает Query.IsEmpty() || Query.Matches(Tags)
```

<a id="sym-745874"></a>

## USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2827 · function

```
void USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal(const USmartObjectDefinition & Definition,const FSmartObjectRequestFilter & Filter,TArray<int32> & OutValidIndices)
```

AST · строки 2827–2833

```
2829 Объявляет — UE::SmartObject::FSlotIndicesArray InlineValidIndices;
2830 Вызывает FindMatchingSlotDefinitionIndicesInternal(Definition, Filter, InlineValidIndices)
2832 Записывает в OutValidIndices значение InlineValidIndices
```

<a id="sym-745875"></a>

## USmartObjectSubsystem::FindSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2835 · function

```
FSmartObjectRequestResult USmartObjectSubsystem::FindSmartObject(const FSmartObjectRequest & Request,const FConstStructView UserData) const
```

AST · строки 2835–2841

```
2837 Объявляет — TArray<FSmartObjectRequestResult> Results;
2838 Вызывает FindSmartObjects(Request, Results, UserData)
2840 Возвращает Results.Num() ? Results.Top() : FSmartObjectRequestResult()
```

<a id="sym-745876"></a>

## USmartObjectSubsystem::FindSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2843 · function

```
FSmartObjectRequestResult USmartObjectSubsystem::FindSmartObject(const FSmartObjectRequest & Request,const AActor * UserActor) const
```

AST · строки 2843–2846

```
2845 Возвращает FindSmartObject(Request, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
```

<a id="sym-745877"></a>

## USmartObjectSubsystem::FindSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2848 · function

```
bool USmartObjectSubsystem::FindSmartObjects(const FSmartObjectRequest & Request,TArray<FSmartObjectRequestResult> & OutResults,const FConstStructView UserData) const
```

AST · строки 2848–2903

```
2850 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SmartObject_FindAllResults")
2851 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
2856 Вызывает UE_MT_SCOPED_INSTANCE_READ_ACCESS_DETECTOR()
2858 Если (!bRuntimeInitialized)
2861   Вызывает UE_CVLOG_UELOG(!UE::SmartObject::bDisableRuntime, this, LogSmartObject, Warning, TEXT("Can't find smart objet before runtime gets initialized (i.e. InitializeRuntime gets called)."))
2863   Возвращает false
2866 Объявляет — const FSmartObjectRequestFilter& Filter = Request.Filter;
2867 Объявляет — TArray<FSmartObjectHandle> QueryResults;
2869 Вызывает checkf(SpacePartition != nullptr, TEXT("Space partition is expected to be valid since we use the plugins default in OnWorldComponentsUpdated."))
2870 Вызывает SpacePartition->Find(Request.QueryBox, QueryResults)
2872 Объявляет — TArray<FSmartObjectSlotHandle> SlotHandles;
2873 Объявляет — UE::SmartObject::FDefinitionFilterCache DefinitionFilterCache;
2874 Объявляет — UE::SmartObject::FPropertyBindingCache PropertyBindingCache;
2875 Перебор — for (const FSmartObjectHandle SmartObjectHandle : QueryResults)
2877   Объявляет — const FSmartObjectRuntime* SmartObjectRuntime = GetRuntimeInstanceInternal(SmartObjectHandle);
2878   Вызывает checkf(SmartObjectRuntime != nullptr, TEXT("Results returned by the space partition are expected to be valid."))
2880   Если (!Request.QueryBox.IsInside(SmartObjectRuntime->GetTransform().GetLocation()))
2882     Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
2883       Если (Filter.DebugRejections)
2885         Объявляет — FSmartObjectDebugObjectRejection& Rejection = Filter.DebugRejections->ObjectRejections.AddDefaulted_GetRef();
2886         Записывает в Rejection.SmartObjectHandle значение SmartObjectHandle
2887         Записывает в Rejection.Reason значение ESmartObjectFilterRejection::OutsideSpatialBounds
2890     Переходит к следующей итерации — continue;
2893   Вызывает FindSlotsInternal(SmartObjectHandle, *SmartObjectRuntime, Filter, SlotHandles, UserData, &DefinitionFilterCache, &PropertyBindingCache)
2894   Вызывает OutResults.Reserve(OutResults.Num() + SlotHandles.Num())
2895   Перебор — for (FSmartObjectSlotHandle SlotHandle: SlotHandles)
2897     Вызывает OutResults.Emplace(SmartObjectHandle, SlotHandle)
2899   Вызывает SlotHandles.Reset()
2902 Возвращает (OutResults.Num() > 0)
```

<a id="sym-745878"></a>

## USmartObjectSubsystem::FindSmartObjectsInList

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2905 · function

```
bool USmartObjectSubsystem::FindSmartObjectsInList(const FSmartObjectRequestFilter & Filter,TConstArrayView<AActor * > ActorList,TArray<FSmartObjectRequestResult> & OutResults,const FConstStructView UserData) const
```

AST · строки 2905–2949

```
2907 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
2912 Вызывает UE_MT_SCOPED_INSTANCE_READ_ACCESS_DETECTOR()
2916 Перебор — for (const AActor* SearchActor : ActorList)
2918   Если (!SearchActor)
2920     Переходит к следующей итерации — continue;
2923   Объявляет — const USmartObjectComponent* FoundComponent = SearchActor->GetComponentByClass<USmartObjectComponent>();
2924   Если (!FoundComponent)
2926     Переходит к следующей итерации — continue;
2929   Объявляет — const FSmartObjectHandle SmartObjectHandle = FoundComponent->GetRegisteredHandle();
2930   Объявляет — const FSmartObjectRuntime* SmartObjectRuntime = SmartObjectHandle.IsValid() ? GetRuntimeInstanceInternal(SmartObjectHandle) : nullptr;
2931   Если (!SmartObjectRuntime)
2933     Переходит к следующей итерации — continue;
2937   Объявляет — TArray<FSmartObjectSlotHandle> SlotHandles;
2938   Вызывает FindSlotsInternal(SmartObjectHandle, *SmartObjectRuntime, Filter, SlotHandles, UserData)
2939   Вызывает OutResults.Reserve(OutResults.Num() + SlotHandles.Num())
2941   Перебор — for (FSmartObjectSlotHandle SlotHandle : SlotHandles)
2943     Вызывает OutResults.Emplace(SmartObjectHandle, SlotHandle)
2948 Возвращает (OutResults.Num() > 0)
```

<a id="sym-745879"></a>

## USmartObjectSubsystem::FindSmartObjectsInTargetingRequest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2951 · function

```
bool USmartObjectSubsystem::FindSmartObjectsInTargetingRequest(const FSmartObjectRequestFilter & Filter,const FTargetingRequestHandle TargetingHandle,TArray<FSmartObjectRequestResult> & OutResults,const FConstStructView UserData) const
```

AST · строки 2951–2997

```
2953 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
2958 Вызывает UE_MT_SCOPED_INSTANCE_READ_ACCESS_DETECTOR()
2960 Если (FTargetingDefaultResultsSet* Results = FTargetingDefaultResultsSet::Find(TargetingHandle))
2962   Перебор — for (const FTargetingDefaultResultData& Data : Results->TargetResults)
2964     Объявляет — AActor* ResultActor = Data.HitResult.GetActor();
2965     Если (!ResultActor)
2967       Переходит к следующей итерации — continue;
2970     Объявляет — const USmartObjectComponent* FoundComponent = ResultActor->GetComponentByClass<USmartObjectComponent>();
2971     Если (!FoundComponent)
2973       Переходит к следующей итерации — continue;
2976     Объявляет — const FSmartObjectHandle SmartObjectHandle = FoundComponent->GetRegisteredHandle();
2977     Объявляет — const FSmartObjectRuntime* SmartObjectRuntime = SmartObjectHandle.IsValid() ? GetRuntimeInstanceInternal(SmartObjectHandle) : nullptr;
2978     Если (!SmartObjectRuntime)
2980       Переходит к следующей итерации — continue;
2984     Объявляет — TArray<FSmartObjectSlotHandle> SlotHandles;
2985     Вызывает FindSlotsInternal(SmartObjectHandle, *SmartObjectRuntime, Filter, SlotHandles, UserData)
2986     Вызывает OutResults.Reserve(OutResults.Num() + SlotHandles.Num())
2988     Перебор — for (FSmartObjectSlotHandle SlotHandle : SlotHandles)
2990       Вызывает OutResults.Emplace(SmartObjectHandle, SlotHandle)
2996 Возвращает (OutResults.Num() > 0)
```

<a id="sym-745880"></a>

## USmartObjectSubsystem::RegisterCollectionInstances

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 2999 · function

```
void USmartObjectSubsystem::RegisterCollectionInstances()
```

AST · строки 2999–3011

```
3001 Цикл — for (TActorIterator<ASmartObjectPersistentCollection> It(GetWorld()); It; ++It)
3003   Объявляет — ASmartObjectPersistentCollection* Collection = (*It);
3004   Если (IsValid(Collection) && Collection->IsRegistered() == false)
3006     Объявляет — const ESmartObjectCollectionRegistrationResult Result = RegisterCollection(*Collection);
3007     Вызывает UE_VLOG_UELOG(Collection, LogSmartObject, Log, TEXT("Collection '%s' registration from USmartObjectSubsystem initialization - %s"), *Collection->GetPathName(), *UEnum::GetValueAsString(Result))
```

<a id="sym-745881"></a>

## USmartObjectSubsystem::RegisterCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3013 · function

```
ESmartObjectCollectionRegistrationResult USmartObjectSubsystem::RegisterCollection(ASmartObjectPersistentCollection & InCollection)
```

AST · строки 3013–3051

```
3015 Если (!IsValid(&InCollection))
3017   Возвращает ESmartObjectCollectionRegistrationResult::Failed_InvalidCollection
3020 Если (InCollection.IsRegistered())
3022   Вызывает UE_VLOG_UELOG(&InCollection, LogSmartObject, Error, TEXT("Trying to register collection '%s' more than once"), *InCollection.GetPathName())
3023   Возвращает ESmartObjectCollectionRegistrationResult::Failed_AlreadyRegistered
3026 Объявляет — ESmartObjectCollectionRegistrationResult Result = ESmartObjectCollectionRegistrationResult::Succeeded;
3028 Вызывает UE_VLOG_UELOG(&InCollection, LogSmartObject, Log, TEXT("Adding collection '%s' registered with %d entries"), *InCollection.GetName(), InCollection.GetEntries().Num())
3030 Вызывает InCollection.GetMutableSmartObjectContainer().ValidateDefinitions()
3032 Вызывает SmartObjectContainer.Append(InCollection.GetSmartObjectContainer())
3033 Вызывает RegisteredCollections.Add(&InCollection)
3037 Если (bRuntimeInitialized)
3039   Вызывает AddContainerToSimulation(InCollection.GetSmartObjectContainer())
3042 Ветка препроцессора — #if WITH_EDITOR
3044   Вызывает OnMainCollectionChanged.Broadcast()
3047 Вызывает InCollection.OnRegistered()
3048 Записывает в Result значение ESmartObjectCollectionRegistrationResult::Succeeded
3050 Возвращает Result
```

<a id="sym-745882"></a>

## USmartObjectSubsystem::UnregisterCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3053 · function

```
void USmartObjectSubsystem::UnregisterCollection(ASmartObjectPersistentCollection & InCollection)
```

AST · строки 3053–3084

```
3055 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
3057 Если (RegisteredCollections.Remove(&InCollection))
3059   Вызывает SmartObjectContainer.Remove(InCollection.GetSmartObjectContainer())
3061   Перебор — for (const FSmartObjectCollectionEntry& Entry : InCollection.GetSmartObjectContainer().GetEntries())
3063     Объявляет — FSmartObjectRuntime SORuntime;
3066     Если (RuntimeSmartObjects.RemoveAndCopyValue(Entry.GetHandle(), SORuntime))
3068       Если (USmartObjectComponent* SOComponent = SORuntime.GetOwnerComponent(ETrySpawnActorIfDehydrated::No))
3070         Вызывает UnbindComponentFromSimulationInternal(SOComponent, SORuntime)
3072       Вызывает DestroyRuntimeInstanceInternal(Entry.GetHandle(), SORuntime)
3076   Вызывает InCollection.OnUnregistered()
3078 Иначе
3080   Вызывает UE_VLOG_UELOG(&InCollection, LogSmartObject, Verbose, TEXT("Ignoring unregistration of collection '%s' since this is not one of the previously registered collections."), *InCollection.GetPathName())
3082   Завершает вызов без значения
```

<a id="sym-745883"></a>

## USmartObjectSubsystem::AddContainerToSimulation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3086 · function

```
void USmartObjectSubsystem::AddContainerToSimulation(const FSmartObjectContainer & InSmartObjectContainer)
```

AST · строки 3086–3131

```
3088 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
3090 Если (!ensureMsgf(bRuntimeInitialized, TEXT("%hs called before InitializeRuntime, this is not expected to happen."), __FUNCTION__))
3092   Завершает вызов без значения
3095 Перебор — for (const FSmartObjectCollectionEntry& Entry : InSmartObjectContainer.GetEntries())
3097   Объявляет — const USmartObjectDefinition* Definition = InSmartObjectContainer.GetDefinitionForEntry(Entry, GetWorld());
3098   Объявляет — USmartObjectComponent* Component = Entry.GetComponent();
3100   Если (Definition == nullptr || Definition->IsDefinitionValid() == false)
3102     Вызывает UE_CVLOG_UELOG(Component != nullptr, Component->GetOwner(), LogSmartObject, Error, TEXT("Skipped runtime data creation for SmartObject %s: Invalid definition"), *GetNameSafe(Component->GetOwner()))
3104     Переходит к следующей итерации — continue;
3107   Если (Component != nullptr)
3109     Если (const USmartObjectDefinition* ComponentDefinition = Component->GetDefinition())
3111       Вызывает UE_CVLOG_UELOG(ComponentDefinition != Definition, this, LogSmartObject, Warning, TEXT("Definition '%s' specified in component for '%s' differs from '%s' specified in the collection entry. Collection should be rebuild."), *ComponentDefinition->GetPathName(), *UE::SmartObject::DebugGetComponentName(Component), *Definition->GetFullName())
3118       Вызывает Component->SetRegisteredHandle(Entry.GetHandle(), ESmartObjectRegistrationType::BindToExistingInstance)
3119       Вызывает AddComponentToSimulationInternal(Component, Entry)
3120       Переходит к следующей итерации — continue;
3123     Вызывает UE_VLOG_UELOG(Component->GetOwner(), LogSmartObject, Error, TEXT("Component in '%s' doesn't have a valid definition. Adding based on the collection entry but collection should be rebuild."), *UE::SmartObject::DebugGetComponentName(Component))
3129   Вызывает AddCollectionEntryToSimulationInternal(Entry, *Definition, nullptr)
```

<a id="sym-745884"></a>

## USmartObjectSubsystem::GetSmartObjectComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3133 · function

```
USmartObjectComponent * USmartObjectSubsystem::GetSmartObjectComponent(const FSmartObjectClaimHandle & ClaimHandle,const ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated) const
```

AST · строки 3133–3143

```
3135 Объявляет — USmartObjectComponent* OutComponent = nullptr;
3136 Вызывает ExecuteOnValidatedRuntime(ClaimHandle.SmartObjectHandle, [&OutComponent, TrySpawnActorIfDehydrated](const FSmartObjectRuntime& SmartObjectRuntime) { OutComponent = SmartObjectRuntime.GetOwnerComponent(TrySpawnActorIfDehydrated); }, __FUNCTION__)
3142 Возвращает OutComponent
```

<a id="sym-745885"></a>

## USmartObjectSubsystem::GetSmartObjectComponent::__anonaecdb9773502

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3138 · function

```
USmartObjectSubsystem::GetSmartObjectComponent::__anonaecdb9773502(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 3138–3140

```
3137 Захват лямбды — [&OutComponent, TrySpawnActorIfDehydrated]
3139 Записывает в OutComponent значение SmartObjectRuntime.GetOwnerComponent(TrySpawnActorIfDehydrated)
```

<a id="sym-745886"></a>

## USmartObjectSubsystem::GetSmartObjectComponentByRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3145 · function

```
USmartObjectComponent * USmartObjectSubsystem::GetSmartObjectComponentByRequestResult(const FSmartObjectRequestResult & Result,const ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated) const
```

AST · строки 3145–3155

```
3147 Объявляет — USmartObjectComponent* OutComponent = nullptr;
3148 Вызывает ExecuteOnValidatedRuntime(Result.SmartObjectHandle, [&OutComponent, TrySpawnActorIfDehydrated](const FSmartObjectRuntime& SmartObjectRuntime) { OutComponent = SmartObjectRuntime.GetOwnerComponent(TrySpawnActorIfDehydrated); }, __FUNCTION__)
3154 Возвращает OutComponent
```

<a id="sym-745887"></a>

## USmartObjectSubsystem::GetSmartObjectComponentByRequestResult::__anonaecdb9773602

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3150 · function

```
USmartObjectSubsystem::GetSmartObjectComponentByRequestResult::__anonaecdb9773602(const FSmartObjectRuntime& SmartObjectRuntime)
```

Лямбда AST · строки 3150–3152

```
3149 Захват лямбды — [&OutComponent, TrySpawnActorIfDehydrated]
3151 Записывает в OutComponent значение SmartObjectRuntime.GetOwnerComponent(TrySpawnActorIfDehydrated)
```

<a id="sym-745888"></a>

## USmartObjectSubsystem::InitializeRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3157 · function

```
void USmartObjectSubsystem::InitializeRuntime()
```

AST · строки 3157–3198

```
3159 Если (UE::SmartObject::bDisableRuntime)
3161   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Runtime explicitly disabled by CVar. Initialization skipped in %hs."), __FUNCTION__)
3162   Завершает вызов без значения
3166 Вызывает checkfSlow(*SpacePartitionClass != nullptr, TEXT("Partition class is expected to be valid since we use the plugins default in OnWorldComponentsUpdated."))
3167 Записывает в SpacePartition значение NewObject<USmartObjectSpacePartition>(this, SpacePartitionClass)
3168 Вызывает SpacePartition->SetBounds(SmartObjectContainer.GetBounds())
3174 Записывает в bRuntimeInitialized значение true
3176 Вызывает AddContainerToSimulation(SmartObjectContainer)
3178 Вызывает UE_CVLOG_UELOG(PendingSmartObjectRegistration.Num() > 0, this, LogSmartObject, VeryVerbose, TEXT("SmartObjectSubsystem: Handling %d pending registrations during runtime initialization."), PendingSmartObjectRegistration.Num())
3181 Перебор — for (TObjectPtr<USmartObjectComponent>& SOComponent : PendingSmartObjectRegistration)
3184   Если (SOComponent && IsValid(SOComponent))
3186     Вызывает RegisterSmartObject(SOComponent)
3189 Вызывает PendingSmartObjectRegistration.Empty()
3191 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
3193   Если (RenderingActor != nullptr)
3195     Вызывает RenderingActor->MarkComponentsRenderStateDirty()
```

<a id="sym-745889"></a>

## USmartObjectSubsystem::CleanupRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3200 · function

```
void USmartObjectSubsystem::CleanupRuntime()
```

AST · строки 3200–3233

```
3202 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
3205 Перебор — for (USmartObjectComponent* Component : RegisteredSOComponents)
3208   Если (Component != nullptr && Component->IsBoundToSimulation())
3210     Вызывает RemoveComponentFromSimulation(Component)
3215 Цикл — for (auto It(RuntimeSmartObjects.CreateIterator()); It; ++It)
3217   Вызывает DestroyRuntimeInstanceInternal(It.Key(), It.Value())
3220 Вызывает RuntimeSmartObjects.Reset()
3222 Записывает в bRuntimeInitialized значение false
3224 Вызывает RegisteredCollections.Reset()
3226 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
3228   Если (RenderingActor != nullptr)
3230     Вызывает RenderingActor->MarkComponentsRenderStateDirty()
```

<a id="sym-745890"></a>

## USmartObjectSubsystem::OnWorldBeginPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3235 · function

```
void USmartObjectSubsystem::OnWorldBeginPlay(UWorld & World)
```

AST · строки 3235–3240

```
3237 Вызывает Super::OnWorldBeginPlay(World)
3239 Вызывает InitializeRuntime()
```

<a id="sym-745891"></a>

## USmartObjectSubsystem::Deinitialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3242 · function

```
void USmartObjectSubsystem::Deinitialize()
```

AST · строки 3242–3246

```
3244 Вызывает CleanupRuntime()
3245 Вызывает Super::Deinitialize()
```

<a id="sym-745892"></a>

## USmartObjectSubsystem::ShouldCreateSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3248 · function

```
bool USmartObjectSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 3248–3259

```
3250 Если (Super::ShouldCreateSubsystem(Outer))
3252   Если (const UWorld* OuterWorld = Cast<UWorld>(Outer))
3254     Возвращает OuterWorld->IsNetMode(NM_Client) == false
3258 Возвращает false
```

<a id="sym-745893"></a>

## USmartObjectSubsystem::IsRunningOnServer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3261 · function

```
bool USmartObjectSubsystem::IsRunningOnServer() const
```

AST · строки 3261–3269

```
3263 Если (const UWorld* World = GetWorld())
3265   Возвращает World->GetNetMode() < NM_Client
3268 Возвращает false
```

<a id="sym-745894"></a>

## USmartObjectSubsystem::ComputeBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3272 · function

```
FBox USmartObjectSubsystem::ComputeBounds(const UWorld & World) const
```

AST · строки 3272–3297

```
3274 Объявляет — FBox Bounds(ForceInitToZero);
3276 Если (const UWorldPartition* WorldPartition = World.GetWorldPartition())
3278   Записывает в Bounds значение WorldPartition->GetRuntimeWorldBounds()
3280 Иначе
3280   Если (const ULevel* PersistentLevel = World.PersistentLevel.Get())
3282     Если (PersistentLevel->LevelBoundsActor.IsValid())
3284       Записывает в Bounds значение PersistentLevel->LevelBoundsActor.Get()->GetComponentsBoundingBox()
3286     Иначе
3288       Записывает в Bounds значение ALevelBounds::CalculateLevelBounds(PersistentLevel)
3291   Иначе
3293     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Unable to determine world bounds: no world partition or persistent level."))
3296 Возвращает Bounds
```

<a id="sym-745895"></a>

## USmartObjectSubsystem::PopulateCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3299 · function

```
void USmartObjectSubsystem::PopulateCollection(ASmartObjectPersistentCollection & InCollection) const
```

AST · строки 3299–3306

```
3301 Объявляет — TArray<USmartObjectComponent*> RelevantComponents;
3302 Если (GetRegisteredSmartObjectsCompatibleWithCollection(InCollection, RelevantComponents) > 0)
3304   Вызывает InCollection.AppendToCollection(RelevantComponents)
```

<a id="sym-745896"></a>

## USmartObjectSubsystem::GetRegisteredSmartObjectsCompatibleWithCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3308 · function

```
int32 USmartObjectSubsystem::GetRegisteredSmartObjectsCompatibleWithCollection(const ASmartObjectPersistentCollection & InCollection,TArray<USmartObjectComponent * > & OutRelevantComponents) const
```

AST · строки 3308–3393

```
3313 Вызывает UE_MT_SCOPED_INSTANCES_LIST_READ_ACCESS_DETECTOR()
3314 Вызывает ensureMsgf(IsInGameThread(), TEXT("%hs expected to be called from the game thread."), __FUNCTION__)
3316 Объявляет — const int32 InitialCount = OutRelevantComponents.Num();
3318 Если (bIsPartitionedWorld == false)
3320   Объявляет — const ULevel* MyLevel = InCollection.GetLevel();
3321   Объявляет — const ULevelStreaming* MyLevelStreaming = ULevelStreaming::FindStreamingLevel(MyLevel);
3322   Объявляет — const bool bCollectionShouldAlwaysBeLoaded = (MyLevelStreaming == nullptr) || MyLevelStreaming->ShouldBeAlwaysLoaded();
3324   Объявляет — const ULevel* PreviousLevel = nullptr;
3325   Объявляет — bool bPreviousLevelValid = false;
3326   Перебор — for (const TObjectPtr<USmartObjectComponent>& Component : RegisteredSOComponents)
3328     Вызывает check(Component)
3329     Если (Component->GetCanBePartOfCollection() == false)
3331       Переходит к следующей итерации — continue;
3334     Объявляет — const ULevel* OwnerLevel = Component->GetComponentLevel();
3335     Объявляет — bool bValid = bPreviousLevelValid;
3337     Если (OwnerLevel != PreviousLevel)
3339       Объявляет — const ULevelStreaming* LevelStreaming = ULevelStreaming::FindStreamingLevel(OwnerLevel);
3340       Записывает в bValid значение (MyLevelStreaming == LevelStreaming) || (bCollectionShouldAlwaysBeLoaded && LevelStreaming && LevelStreaming->ShouldBeAlwaysLoaded())
3344     Если (bValid)
3346       Вызывает OutRelevantComponents.Add(Component)
3348     Записывает в bPreviousLevelValid значение bValid
3349     Записывает в PreviousLevel значение OwnerLevel
3352 Иначе
3354   Объявляет — TArray<const UDataLayerInstance*> DataLayers = InCollection.GetDataLayerInstances();
3355   Объявляет — const bool bPersistentLevelCollection = (DataLayers.Num() == 0);
3357   Перебор — for (const TObjectPtr<USmartObjectComponent>& Component : RegisteredSOComponents)
3359     Вызывает check(Component)
3360     Если (Component->GetCanBePartOfCollection() == false)
3362       Переходит к следующей итерации — continue;
3365     Если (const AActor* Owner = Component->GetOwner())
3367       Объявляет — const bool bInPersistentLayer = (Owner->HasDataLayers() == false);
3368       Если (bPersistentLevelCollection == bInPersistentLayer)
3370         Если (bPersistentLevelCollection)
3372           Вызывает OutRelevantComponents.Add(Component)
3374         Иначе
3376           Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayers)
3378             Если (Owner->ContainsDataLayer(DataLayerInstance))
3380               Вызывает OutRelevantComponents.Add(Component)
3383               Выходит из ближайшего цикла или switch — break;
3392 Возвращает (OutRelevantComponents.Num() - InitialCount)
```

<a id="sym-745897"></a>

## USmartObjectSubsystem::IterativelyBuildCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3395 · function

```
void USmartObjectSubsystem::IterativelyBuildCollections()
```

AST · строки 3395–3431

```
3397 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
3398 Вызывает ensureMsgf(bIsPartitionedWorld, TEXT("%hs expected to be called in World Partitioned worlds"), __FUNCTION__)
3399 Вызывает ensureMsgf(IsInGameThread(), TEXT("%hs expected to be called from the game thread."), __FUNCTION__)
3401 Если (RegisteredSOComponents.Num() == 0)
3403   Завершает вызов без значения
3406 Объявляет — TArray<USmartObjectComponent*> ComponentsToRestore = RegisteredSOComponents;
3407 Объявляет — TArray<USmartObjectComponent*> RelevantComponents;
3408 Перебор — for (TWeakObjectPtr<ASmartObjectPersistentCollection>& WeakCollection : RegisteredCollections)
3410   Если (ASmartObjectPersistentCollection* Collection = WeakCollection.Get())
3412     Вызывает RelevantComponents.Reset()
3414     Если (GetRegisteredSmartObjectsCompatibleWithCollection(*Collection, RelevantComponents) > 0)
3416       Вызывает Collection->AppendToCollection(RelevantComponents)
3421       Перебор — for (USmartObjectComponent* SOComponent : RelevantComponents)
3423         Вызывает RegisteredSOComponents.RemoveSingleSwap(SOComponent)
3430 Записывает в RegisteredSOComponents значение MoveTemp(ComponentsToRestore)
```

<a id="sym-745898"></a>

## USmartObjectSubsystem::CreatePersistentCollectionFromDeprecatedData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3436 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void USmartObjectSubsystem::CreatePersistentCollectionFromDeprecatedData(UWorld & World,const ADEPRECATED_SmartObjectCollection & DeprecatedCollection)
```

AST · строки 3436–3463

```
3438 Если (DeprecatedCollection.CollectionEntries.Num() == 0)
3442   Завершает вызов без значения
3445 Объявляет — FActorSpawnParameters SpawnParams;
3446 Записывает в SpawnParams.OverrideLevel значение DeprecatedCollection.GetLevel()
3448 Если (ASmartObjectPersistentCollection* NewCollection = World.SpawnActor<ASmartObjectPersistentCollection>(SpawnParams))
3450   Записывает в NewCollection->SmartObjectContainer.Bounds значение DeprecatedCollection.Bounds
3451   Записывает в NewCollection->SmartObjectContainer.CollectionEntries значение DeprecatedCollection.CollectionEntries
3452   Записывает в NewCollection->SmartObjectContainer.RegisteredIdToObjectMap_DEPRECATED значение DeprecatedCollection.RegisteredIdToObjectMap
3453   Вызывает NewCollection->SmartObjectContainer.DefinitionReferences.Reserve(DeprecatedCollection.Definitions.Num())
3454   Перебор — for (const USmartObjectDefinition* SmartObjectDefinition : DeprecatedCollection.Definitions)
3456     Вызывает NewCollection->SmartObjectContainer.DefinitionReferences.Add(FSmartObjectDefinitionReference(SmartObjectDefinition))
3458   Записывает в NewCollection->bUpdateCollectionOnSmartObjectsChange значение DeprecatedCollection.bBuildCollectionAutomatically
3460   Вызывает NewCollection->SmartObjectContainer.ConvertDeprecatedDefinitionsToReferences()
3461   Вызывает NewCollection->SmartObjectContainer.ConvertDeprecatedEntries()
```

<a id="sym-745899"></a>

## USmartObjectSubsystem::DebugUnregisterAllSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3468 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USmartObjectSubsystem::DebugUnregisterAllSmartObjects()
```

AST · строки 3468–3477

```
3470 Перебор — for (USmartObjectComponent* Cmp : RegisteredSOComponents)
3472   Если (Cmp != nullptr && GetRuntimeInstanceInternal(Cmp->GetRegisteredHandle()) != nullptr)
3474     Вызывает RemoveComponentFromSimulation(Cmp)
```

<a id="sym-745900"></a>

## USmartObjectSubsystem::DebugRegisterAllSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3479 · function

```
void USmartObjectSubsystem::DebugRegisterAllSmartObjects()
```

AST · строки 3479–3502

```
3481 Вызывает UE_MT_SCOPED_INSTANCES_LIST_WRITE_ACCESS_DETECTOR()
3483 Перебор — for (USmartObjectComponent* Cmp : RegisteredSOComponents)
3485   Если (Cmp != nullptr)
3487     Объявляет — const FSmartObjectCollectionEntry* Entry = SmartObjectContainer.GetEntries().FindByPredicate( [Handle=Cmp->GetRegisteredHandle()](const FSmartObjectCollectionEntry& CollectionEntry) { return CollectionEntry.GetHandle() == Handle; });
3496     Если (Entry && GetRuntimeInstanceInternal(Entry->GetHandle()) == nullptr)
3498       Вызывает AddComponentToSimulationInternal(Cmp, *Entry)
```

<a id="sym-745901"></a>

## USmartObjectSubsystem::DebugRegisterAllSmartObjects::__anonaecdb9773702

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3489 · function

```
USmartObjectSubsystem::DebugRegisterAllSmartObjects::__anonaecdb9773702(const FSmartObjectCollectionEntry& CollectionEntry)
```

Лямбда AST · строки 3489–3491

```
3488 Захват лямбды — [Handle=Cmp->GetRegisteredHandle()]
3490 Возвращает CollectionEntry.GetHandle() == Handle
```

<a id="sym-745902"></a>

## USmartObjectSubsystem::DebugInitializeRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3504 · function

```
void USmartObjectSubsystem::DebugInitializeRuntime()
```

AST · строки 3504–3512

```
3507 Если (bRuntimeInitialized || GetWorldRef().IsGameWorld())
3509   Завершает вызов без значения
3511 Вызывает InitializeRuntime()
```

<a id="sym-745903"></a>

## USmartObjectSubsystem::DebugCleanupRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystem.cpp, строка 3514 · function

```
void USmartObjectSubsystem::DebugCleanupRuntime()
```

AST · строки 3514–3522

```
3517 Если (!bRuntimeInitialized || GetWorldRef().IsGameWorld())
3519   Завершает вызов без значения
3521 Вызывает CleanupRuntime()
```

<a id="sym-745904"></a>

## USmartObjectSubsystemRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.cpp, строка 13 · function

```
FBoxSphereBounds USmartObjectSubsystemRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 13–20

```
15 Если (const USmartObjectSubsystem* Subsystem = UWorld::GetSubsystem<USmartObjectSubsystem>(GetWorld()))
17   Возвращает Subsystem->GetSmartObjectContainer().GetBounds()
19 Возвращает FBox(ForceInit)
```

<a id="sym-745905"></a>

## USmartObjectSubsystemRenderingComponent::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.cpp, строка 23 · function

```
void USmartObjectSubsystemRenderingComponent::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 23–29

```
25 Если (const USmartObjectSubsystem* Subsystem = UWorld::GetSubsystem<USmartObjectSubsystem>(GetWorld()))
27   Вызывает Subsystem->DebugDraw(DebugProxy)
```

<a id="sym-745906"></a>

## USmartObjectSubsystemRenderingComponent::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.cpp, строка 31 · function

```
void USmartObjectSubsystemRenderingComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 31–37

```
33 Если (const USmartObjectSubsystem* Subsystem = UWorld::GetSubsystem<USmartObjectSubsystem>(GetWorld()))
35   Вызывает Subsystem->DebugDrawCanvas(Canvas, PlayerController)
```

<a id="sym-745907"></a>

## ASmartObjectSubsystemRenderingActor::ASmartObjectSubsystemRenderingActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.cpp, строка 44 · function

```
ASmartObjectSubsystemRenderingActor::ASmartObjectSubsystemRenderingActor()
```

AST · строки 44–52

```
46 Записывает в RenderingComponent значение CreateDefaultSubobject<USmartObjectSubsystemRenderingComponent>(TEXT("RenderingComp"))
47 Записывает в RootComponent значение RenderingComponent
49 Ветка препроцессора — #if WITH_EDITORONLY_DATA
50   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-745908"></a>

## USmartObjectSubsystemRenderingComponent::USmartObjectSubsystemRenderingComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.h, строка 17 · function

```
USmartObjectSubsystemRenderingComponent::USmartObjectSubsystemRenderingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : USmartObjectDebugRenderingComponent(ObjectInitializer)
20 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
21   Записывает в ViewFlagName значение TEXT("SmartObjects")
```

<a id="sym-745909"></a>

## USmartObjectSubsystemRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.h, строка 26 · prototype

```
UE_API FBoxSphereBounds USmartObjectSubsystemRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745904)

<a id="sym-745910"></a>

## USmartObjectSubsystemRenderingComponent::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.h, строка 29 · prototype

```
UE_API void USmartObjectSubsystemRenderingComponent::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0746.md#sym-745905)

<a id="sym-745911"></a>

## USmartObjectSubsystemRenderingComponent::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.h, строка 30 · prototype

```
UE_API void USmartObjectSubsystemRenderingComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-0746.md#sym-745906)

<a id="sym-745912"></a>

## ASmartObjectSubsystemRenderingActor::ASmartObjectSubsystemRenderingActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.h, строка 40 · prototype

```
UE_API ASmartObjectSubsystemRenderingActor::ASmartObjectSubsystemRenderingActor()
```

[Разбор связанной реализации](symbols-0746.md#sym-745907)

<a id="sym-745913"></a>

## ASmartObjectSubsystemRenderingActor::ShouldExport

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.h, строка 43 · function

```
bool ASmartObjectSubsystemRenderingActor::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-745914"></a>

## ASmartObjectSubsystemRenderingActor::CanDeleteSelectedActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectSubsystemRenderingActor.h, строка 44 · function

```
bool ASmartObjectSubsystemRenderingActor::CanDeleteSelectedActor(FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-745915"></a>

## USmartObjectTest::PostInitProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 12 · function

```
void USmartObjectTest::PostInitProperties()
```

AST · строки 12–21

```
14 Вызывает UObject::PostInitProperties()
16 Если (!HasAnyFlags(RF_ClassDefaultObject))
18   Записывает в SmartObjectTestingActor значение GetTypedOuter<ASmartObjectTestingActor>()
19   Вызывает checkf(SmartObjectTestingActor, TEXT("SmartObjectTest are expected to be used only in ASmartObjectTestingActor"))
```

<a id="sym-745916"></a>

## USmartObjectTest::RunTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 23 · function

```
bool USmartObjectTest::RunTest()
```

AST · строки 23–30

```
25 Если (SmartObjectTestingActor != nullptr && SmartObjectTestingActor->GetSubsystem() != nullptr)
27   Возвращает Run(*SmartObjectTestingActor)
29 Возвращает false
```

<a id="sym-745917"></a>

## USmartObjectTest::ResetTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 32 · function

```
bool USmartObjectTest::ResetTest()
```

AST · строки 32–39

```
34 Если (SmartObjectTestingActor != nullptr && SmartObjectTestingActor->GetSubsystem() != nullptr)
36   Возвращает Reset(*SmartObjectTestingActor)
38 Возвращает false
```

<a id="sym-745918"></a>

## USmartObjectTest::CalcTestBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 41 · function

```
FBox USmartObjectTest::CalcTestBounds() const
```

AST · строки 41–48

```
43 Если (SmartObjectTestingActor != nullptr && SmartObjectTestingActor->GetSubsystem() != nullptr)
45   Возвращает CalcBounds(*SmartObjectTestingActor)
47 Возвращает FBox(ForceInit)
```

<a id="sym-745919"></a>

## USmartObjectTest::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 51 · function

```
void USmartObjectTest::DebugDraw(FDebugRenderSceneProxy * DebugProxy) const
```

AST · строки 51–57

```
53 Если (SmartObjectTestingActor != nullptr && SmartObjectTestingActor->GetSubsystem() != nullptr)
55   Вызывает DebugDraw(*SmartObjectTestingActor, DebugProxy)
```

<a id="sym-745920"></a>

## USmartObjectTest::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 59 · function

```
void USmartObjectTest::DebugDrawCanvas(UCanvas * Canvas,APlayerController * PlayerController) const
```

AST · строки 59–65

```
61 Если (SmartObjectTestingActor != nullptr && SmartObjectTestingActor->GetSubsystem() != nullptr)
63   Вызывает DebugDrawCanvas(*SmartObjectTestingActor, Canvas, PlayerController)
```

<a id="sym-745921"></a>

## USmartObjectSimpleQueryTest::Run

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 72 · function

```
bool USmartObjectSimpleQueryTest::Run(ASmartObjectTestingActor & TestingActor)
```

AST · строки 72–100

```
74 Объявляет — FSmartObjectRequest RequestWithTransformedBox = Request;
75 Записывает в RequestWithTransformedBox.QueryBox значение Request.QueryBox.ShiftBy(TestingActor.GetActorLocation())
77 Объявляет — TArray<FSmartObjectRequestResult> NewResults;
78 Вызывает TestingActor.GetSubsystemRef().FindSmartObjects(RequestWithTransformedBox, NewResults, FConstStructView::Make(FSmartObjectActorUserData(&TestingActor)))
81 Объявляет — bool bResultsChanged = false;
82 Если (NewResults.Num() != Results.Num())
84   Записывает в bResultsChanged значение true
86 Иначе
88   Цикл — for (int32 i = 0; i < NewResults.Num(); ++i)
90     Если (NewResults[i] != Results[i])
92       Записывает в bResultsChanged значение true
93       Выходит из ближайшего цикла или switch — break;
98 Записывает в Results значение MoveTemp(NewResults)
99 Возвращает bResultsChanged
```

<a id="sym-745922"></a>

## USmartObjectSimpleQueryTest::Reset

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 102 · function

```
bool USmartObjectSimpleQueryTest::Reset(ASmartObjectTestingActor & TestingActor)
```

AST · строки 102–107

```
104 Объявляет — const bool bResultsChanged = Results.Num() > 0;
105 Вызывает Results.Reset()
106 Возвращает bResultsChanged
```

<a id="sym-745923"></a>

## USmartObjectSimpleQueryTest::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 109 · function

```
FBox USmartObjectSimpleQueryTest::CalcBounds(ASmartObjectTestingActor & TestingActor) const
```

AST · строки 109–124

```
111 Объявляет — FBox BoundingBox(EForceInit::ForceInitToZero);
112 Обновляет BoundingBox операцией += с Request.QueryBox.ShiftBy(TestingActor.GetActorLocation())
114 Перебор — for (const FSmartObjectRequestResult& Result : Results)
116   Если (Result.IsValid())
118     Объявляет — TOptional<FVector> Location = TestingActor.GetSubsystemRef().GetSlotLocation(Result);
119     Обновляет BoundingBox операцией += с Location.GetValue()
123 Возвращает BoundingBox
```

<a id="sym-745924"></a>

## USmartObjectSimpleQueryTest::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 127 · function

```
void USmartObjectSimpleQueryTest::DebugDraw(ASmartObjectTestingActor & TestingActor,FDebugRenderSceneProxy * DebugProxy) const
```

AST · строки 127–140

```
129 Объявляет — FVector TestLocation = TestingActor.GetActorLocation();
130 Вызывает DebugProxy->Boxes.Emplace(Request.QueryBox.ShiftBy(TestLocation), FColor::Yellow)
132 Объявляет — const FVector Extent(10.f);
133 Перебор — for (const FSmartObjectRequestResult& Result : Results)
135   Объявляет — FVector Location = TestingActor.GetSubsystemRef().GetSlotLocation(Result).GetValue();
137   Вызывает DebugProxy->Boxes.Emplace(FBox(Location - Extent, Location + Extent), FColor::Yellow)
138   Вызывает DebugProxy->Lines.Emplace(Location, TestLocation, FColor::Orange)
```

<a id="sym-745925"></a>

## USmartObjectTestRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 147 · function

```
FBoxSphereBounds USmartObjectTestRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 147–154

```
149 Если (const ASmartObjectTestingActor* TestingActor = Cast<ASmartObjectTestingActor>(GetOwner()))
151   Возвращает TestingActor->CalcTestsBounds()
153 Возвращает FBox(ForceInit)
```

<a id="sym-745926"></a>

## USmartObjectTestRenderingComponent::PostInitProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 156 · function

```
void USmartObjectTestRenderingComponent::PostInitProperties()
```

AST · строки 156–164

```
158 Вызывает Super::PostInitProperties()
160 Если (!HasAnyFlags(RF_ClassDefaultObject))
162   Вызывает ensureMsgf(Cast<ASmartObjectTestingActor>(GetOwner()), TEXT("SmartObjectTestRenderingComponent is expected to be used only by SmartObjectTestingActor"))
```

<a id="sym-745927"></a>

## USmartObjectTestRenderingComponent::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 167 · function

```
void USmartObjectTestRenderingComponent::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 167–173

```
169 Если (ASmartObjectTestingActor* TestingActor = Cast<ASmartObjectTestingActor>(GetOwner()))
171   Вызывает TestingActor->ExecuteOnEachTest([DebugProxy](const USmartObjectTest& Test) { Test.DebugDraw(DebugProxy); })
```

<a id="sym-745928"></a>

## USmartObjectTestRenderingComponent::DebugDraw::__anon818cc57f0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 171 · function

```
USmartObjectTestRenderingComponent::DebugDraw::__anon818cc57f0102(const USmartObjectTest& Test)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [DebugProxy]
171 Вызывает Test.DebugDraw(DebugProxy)
```

<a id="sym-745929"></a>

## USmartObjectTestRenderingComponent::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 175 · function

```
void USmartObjectTestRenderingComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 175–181

```
177 Если (ASmartObjectTestingActor* TestingActor = Cast<ASmartObjectTestingActor>(GetOwner()))
179   Вызывает TestingActor->ExecuteOnEachTest([Canvas, PlayerController](const USmartObjectTest& Test) { Test.DebugDrawCanvas(Canvas, PlayerController); })
```

<a id="sym-745930"></a>

## USmartObjectTestRenderingComponent::DebugDrawCanvas::__anon818cc57f0202

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 179 · function

```
USmartObjectTestRenderingComponent::DebugDrawCanvas::__anon818cc57f0202(const USmartObjectTest& Test)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [Canvas, PlayerController]
179 Вызывает Test.DebugDrawCanvas(Canvas, PlayerController)
```

<a id="sym-745931"></a>

## ASmartObjectTestingActor::ASmartObjectTestingActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 188 · function

```
ASmartObjectTestingActor::ASmartObjectTestingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–198

```
189 Инициализирует — : Super(ObjectInitializer)
191 Записывает в RenderingComponent значение CreateDefaultSubobject<USmartObjectTestRenderingComponent>(TEXT("RenderingComp"))
192 Записывает в RootComponent значение RenderingComponent
194 Записывает в PrimaryActorTick.bCanEverTick значение true
195 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
197 Вызывает SetCanBeDamaged(false)
```

<a id="sym-745932"></a>

## ASmartObjectTestingActor::PostRegisterAllComponents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 200 · function

```
void ASmartObjectTestingActor::PostRegisterAllComponents()
```

AST · строки 200–205

```
202 Вызывает Super::PostRegisterAllComponents()
204 Записывает в SmartObjectSubsystem значение UWorld::GetSubsystem<USmartObjectSubsystem>(GetWorld())
```

<a id="sym-745933"></a>

## ASmartObjectTestingActor::ExecuteOnEachTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 207 · function

```
void ASmartObjectTestingActor::ExecuteOnEachTest(const TFunctionRef<void (USmartObjectTest &)> ExecFunc)
```

AST · строки 207–216

```
209 Перебор — for (USmartObjectTest* Test : Tests)
211   Если (Test != nullptr)
213     Вызывает ExecFunc(*Test)
```

<a id="sym-745934"></a>

## ASmartObjectTestingActor::ExecuteOnEachTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 218 · function

```
void ASmartObjectTestingActor::ExecuteOnEachTest(const TFunctionRef<void (const USmartObjectTest &)> ExecFunc) const
```

AST · строки 218–227

```
220 Перебор — for (const USmartObjectTest* Test : Tests)
222   Если (Test != nullptr)
224     Вызывает ExecFunc(*Test)
```

<a id="sym-745935"></a>

## ASmartObjectTestingActor::RunTests

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 229 · function

```
void ASmartObjectTestingActor::RunTests()
```

AST · строки 229–238

```
231 Объявляет — bool bRedrawRequired = false;
232 Вызывает ExecuteOnEachTest([&bRedrawRequired](USmartObjectTest& Test) { bRedrawRequired = Test.RunTest() || bRedrawRequired; })
234 Если (bRedrawRequired)
236   Вызывает RenderingComponent->MarkRenderStateDirty()
```

<a id="sym-745936"></a>

## ASmartObjectTestingActor::RunTests::__anon818cc57f0302

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 232 · function

```
ASmartObjectTestingActor::RunTests::__anon818cc57f0302(USmartObjectTest& Test)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — [&bRedrawRequired]
232 Записывает в bRedrawRequired значение Test.RunTest() || bRedrawRequired
```

<a id="sym-745937"></a>

## ASmartObjectTestingActor::ResetTests

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 240 · function

```
void ASmartObjectTestingActor::ResetTests()
```

AST · строки 240–249

```
242 Объявляет — bool bRedrawRequired = false;
243 Вызывает ExecuteOnEachTest([&bRedrawRequired](USmartObjectTest& Test) { bRedrawRequired = Test.ResetTest() || bRedrawRequired; })
245 Если (bRedrawRequired)
247   Вызывает RenderingComponent->MarkRenderStateDirty()
```

<a id="sym-745938"></a>

## ASmartObjectTestingActor::ResetTests::__anon818cc57f0402

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 243 · function

```
ASmartObjectTestingActor::ResetTests::__anon818cc57f0402(USmartObjectTest& Test)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [&bRedrawRequired]
243 Записывает в bRedrawRequired значение Test.ResetTest() || bRedrawRequired
```

<a id="sym-745939"></a>

## ASmartObjectTestingActor::ShouldTickIfViewportsOnly

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 251 · function

```
bool ASmartObjectTestingActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–255

```
254 Возвращает true
```

<a id="sym-745940"></a>

## ASmartObjectTestingActor::Tick

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 257 · function

```
void ASmartObjectTestingActor::Tick(const float DeltaTime)
```

AST · строки 257–265

```
259 Вызывает Super::Tick(DeltaTime)
261 Если (bRunTestsEachFrame)
263   Вызывает RunTests()
```

<a id="sym-745941"></a>

## ASmartObjectTestingActor::CalcTestsBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 267 · function

```
FBox ASmartObjectTestingActor::CalcTestsBounds() const
```

AST · строки 267–273

```
269 Объявляет — FBox CombinedBounds(ForceInit);
270 Вызывает ExecuteOnEachTest([&CombinedBounds](const USmartObjectTest& Test) { CombinedBounds += Test.CalcTestBounds(); })
272 Возвращает CombinedBounds
```

<a id="sym-745942"></a>

## ASmartObjectTestingActor::CalcTestsBounds::__anon818cc57f0502

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 270 · function

```
ASmartObjectTestingActor::CalcTestsBounds::__anon818cc57f0502(const USmartObjectTest& Test)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [&CombinedBounds]
270 Обновляет CombinedBounds операцией += с Test.CalcTestBounds()
```

<a id="sym-745943"></a>

## ASmartObjectTestingActor::PostEditMove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 276 · function

```
void ASmartObjectTestingActor::PostEditMove(const bool bFinished)
```

AST · строки 276–284

```
278 Вызывает Super::PostEditMove(bFinished)
280 Вызывает RunTests()
283 Вызывает RenderingComponent->MarkRenderStateDirty()
```

<a id="sym-745944"></a>

## ASmartObjectTestingActor::PostEditChangeChainProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 286 · function

```
void ASmartObjectTestingActor::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 286–292

```
288 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
291 Вызывает RenderingComponent->MarkRenderStateDirty()
```

<a id="sym-745945"></a>

## ASmartObjectTestingActor::DebugInitializeSubsystemRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 294 · function

```
void ASmartObjectTestingActor::DebugInitializeSubsystemRuntime()
```

AST · строки 294–304

```
296 Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
297   Если (SmartObjectSubsystem != nullptr)
299     Вызывает SmartObjectSubsystem->DebugInitializeRuntime()
302   Вызывает ResetTests()
```

<a id="sym-745946"></a>

## ASmartObjectTestingActor::DebugCleanupSubsystemRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.cpp, строка 306 · function

```
void ASmartObjectTestingActor::DebugCleanupSubsystemRuntime()
```

AST · строки 306–316

```
308 Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
309   Если (SmartObjectSubsystem != nullptr)
311     Вызывает SmartObjectSubsystem->DebugCleanupRuntime()
314   Вызывает ResetTests()
```

<a id="sym-745947"></a>

## USmartObjectTest::RunTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 24 · prototype

```
bool USmartObjectTest::RunTest()
```

[Разбор связанной реализации](symbols-0746.md#sym-745916)

Комментарий исходника

```
Calls 'Run' method if both Testing actor and SmartObject subsystem are valid.
@return True if a redraw is required; false otherwise
```

<a id="sym-745948"></a>

## USmartObjectTest::ResetTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 30 · prototype

```
bool USmartObjectTest::ResetTest()
```

[Разбор связанной реализации](symbols-0746.md#sym-745917)

Комментарий исходника

```
Calls 'Reset' method if both Testing actor and SmartObject subsystem are valid.
@return True if a redraw is required; false otherwise.
```

<a id="sym-745949"></a>

## USmartObjectTest::CalcTestBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 36 · prototype

```
FBox USmartObjectTest::CalcTestBounds() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745918)

Комментарий исходника

```
Calls 'CalcBounds' method if both Testing actor and SmartObject subsystem are valid.
@return The box representing the bounds encapsulating all elements of the test.
```

<a id="sym-745950"></a>

## USmartObjectTest::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 39 · prototype

```
void USmartObjectTest::DebugDraw(FDebugRenderSceneProxy * DebugProxy) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745919)

<a id="sym-745951"></a>

## USmartObjectTest::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 40 · prototype

```
void USmartObjectTest::DebugDrawCanvas(UCanvas * Canvas,APlayerController *) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745920)

<a id="sym-745952"></a>

## USmartObjectTest::PostInitProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 44 · prototype

```
void USmartObjectTest::PostInitProperties()
```

[Разбор связанной реализации](symbols-0746.md#sym-745915)

<a id="sym-745953"></a>

## USmartObjectTest::Run

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 51 · function

```
bool USmartObjectTest::Run(ASmartObjectTestingActor & TestingActor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-745954"></a>

## USmartObjectTest::Reset

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 58 · function

```
bool USmartObjectTest::Reset(ASmartObjectTestingActor & TestingActor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-745955"></a>

## USmartObjectTest::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 65 · function

```
FBox USmartObjectTest::CalcBounds(ASmartObjectTestingActor & TestingActor) const
```

Возвращает результат FBox с аргументами ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает FBox(ForceInit)
```

<a id="sym-745956"></a>

## USmartObjectTest::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 73 · function

```
void USmartObjectTest::DebugDraw(ASmartObjectTestingActor & TestingActor,FDebugRenderSceneProxy * DebugProxy) const
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-745957"></a>

## USmartObjectTest::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 81 · function

```
void USmartObjectTest::DebugDrawCanvas(ASmartObjectTestingActor & TestingActor,UCanvas * Canvas,APlayerController * PlayerController) const
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-745958"></a>

## USmartObjectSimpleQueryTest::Run

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 97 · prototype

```
bool USmartObjectSimpleQueryTest::Run(ASmartObjectTestingActor & TestingActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745921)

<a id="sym-745959"></a>

## USmartObjectSimpleQueryTest::Reset

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 98 · prototype

```
bool USmartObjectSimpleQueryTest::Reset(ASmartObjectTestingActor & TestingActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745922)

<a id="sym-745960"></a>

## USmartObjectSimpleQueryTest::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 99 · prototype

```
FBox USmartObjectSimpleQueryTest::CalcBounds(ASmartObjectTestingActor & TestingActor) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745923)

<a id="sym-745961"></a>

## USmartObjectSimpleQueryTest::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 102 · prototype

```
void USmartObjectSimpleQueryTest::DebugDraw(ASmartObjectTestingActor & TestingActor,FDebugRenderSceneProxy * DebugProxy) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745924)

<a id="sym-745962"></a>

## USmartObjectTestRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 119 · prototype

```
FBoxSphereBounds USmartObjectTestRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745925)

<a id="sym-745963"></a>

## USmartObjectTestRenderingComponent::PostInitProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 120 · prototype

```
void USmartObjectTestRenderingComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0746.md#sym-745926)

<a id="sym-745964"></a>

## USmartObjectTestRenderingComponent::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 123 · prototype

```
void USmartObjectTestRenderingComponent::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0746.md#sym-745927)

<a id="sym-745965"></a>

## USmartObjectTestRenderingComponent::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 124 · prototype

```
void USmartObjectTestRenderingComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-0746.md#sym-745929)

<a id="sym-745966"></a>

## ASmartObjectTestingActor::ASmartObjectTestingActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 135 · prototype

```
ASmartObjectTestingActor::ASmartObjectTestingActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745931)

<a id="sym-745967"></a>

## ASmartObjectTestingActor::CalcTestsBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 137 · prototype

```
FBox ASmartObjectTestingActor::CalcTestsBounds() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745941)

<a id="sym-745968"></a>

## ASmartObjectTestingActor::GetSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 138 · function

```
USmartObjectSubsystem * ASmartObjectTestingActor::GetSubsystem() const
```

AST · строки 138–138

```
138 Возвращает SmartObjectSubsystem
```

<a id="sym-745969"></a>

## ASmartObjectTestingActor::GetSubsystemRef

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 139 · function

```
USmartObjectSubsystem & ASmartObjectTestingActor::GetSubsystemRef() const
```

Границы Ctags с фрагментами · строки 139–139

```
139 Операция — check(SmartObjectSubsystem) return *SmartObjectSubsystem
```

<a id="sym-745970"></a>

## ASmartObjectTestingActor::ExecuteOnEachTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 141 · prototype

```
void ASmartObjectTestingActor::ExecuteOnEachTest(TFunctionRef<void (USmartObjectTest &)> ExecFunc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 232](symbols-0746.md#sym-745935) · [строка 243](symbols-0746.md#sym-745937) · [строка 270](symbols-0746.md#sym-745941)

<a id="sym-745971"></a>

## ASmartObjectTestingActor::ExecuteOnEachTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 142 · prototype

```
void ASmartObjectTestingActor::ExecuteOnEachTest(TFunctionRef<void (const USmartObjectTest &)> ExecFunc) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 232](symbols-0746.md#sym-745935) · [строка 243](symbols-0746.md#sym-745937) · [строка 270](symbols-0746.md#sym-745941)

<a id="sym-745972"></a>

## ASmartObjectTestingActor::PostEditMove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 147 · prototype

```
void ASmartObjectTestingActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0746.md#sym-745943)

<a id="sym-745973"></a>

## ASmartObjectTestingActor::PostEditChangeChainProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 148 · prototype

```
void ASmartObjectTestingActor::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745944)

<a id="sym-745974"></a>

## ASmartObjectTestingActor::DebugInitializeSubsystemRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 152 · prototype

```
void ASmartObjectTestingActor::DebugInitializeSubsystemRuntime()
```

[Разбор связанной реализации](symbols-0746.md#sym-745945)

Комментарий исходника

```
Can be used in Editor world to initialize SmartObject runtime with running the simulation
```

<a id="sym-745975"></a>

## ASmartObjectTestingActor::DebugCleanupSubsystemRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 156 · prototype

```
void ASmartObjectTestingActor::DebugCleanupSubsystemRuntime()
```

[Разбор связанной реализации](symbols-0746.md#sym-745946)

Комментарий исходника

```
Can be used in Editor world to cleanup SmartObject runtime after using debug initialization
```

<a id="sym-745976"></a>

## ASmartObjectTestingActor::PostRegisterAllComponents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 159 · prototype

```
void ASmartObjectTestingActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0746.md#sym-745932)

<a id="sym-745977"></a>

## ASmartObjectTestingActor::ShouldTickIfViewportsOnly

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 160 · prototype

```
bool ASmartObjectTestingActor::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745939)

<a id="sym-745978"></a>

## ASmartObjectTestingActor::Tick

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 161 · prototype

```
void ASmartObjectTestingActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0746.md#sym-745940)

<a id="sym-745979"></a>

## ASmartObjectTestingActor::RunTests

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 164 · prototype

```
void ASmartObjectTestingActor::RunTests()
```

[Разбор связанной реализации](symbols-0746.md#sym-745935)

<a id="sym-745980"></a>

## ASmartObjectTestingActor::ResetTests

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTestingActor.h, строка 167 · prototype

```
void ASmartObjectTestingActor::ResetTests()
```

[Разбор связанной реализации](symbols-0746.md#sym-745937)

<a id="sym-745981"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogSmartObject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-745982"></a>

## UE::SmartObject::EnabledReason::FNativeGameplayTags::~FNativeGameplayTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 28 · function

```
UE::SmartObject::EnabledReason::FNativeGameplayTags::~FNativeGameplayTags()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-745983"></a>

## UE::SmartObject::EnabledReason::FNativeGameplayTags::AddTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 30 · function

```
void UE::SmartObject::EnabledReason::FNativeGameplayTags::AddTags()
```

AST · строки 30–34

```
32 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
33 Записывает в Gameplay значение Manager.AddNativeGameplayTag(TEXT("SmartObject.EnabledReason.Gameplay"))
```

<a id="sym-745984"></a>

## UE::SmartObject::EnabledReason::FNativeGameplayTags::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 36 · function

```
const FNativeGameplayTags & UE::SmartObject::EnabledReason::FNativeGameplayTags::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает StaticInstance
```

<a id="sym-745985"></a>

## FSmartObjectUserCapsuleParams::GetAsCollider

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 52 · function

```
FSmartObjectAnnotationCollider FSmartObjectUserCapsuleParams::GetAsCollider(const FVector & Location,const FQuat & Rotation) const
```

AST · строки 52–66

```
54 Объявляет — const float ConstrainedRadius = Radius;
55 Объявляет — const float ConstrainedHeight = FMath::Max(ConstrainedRadius * 2.0f, Height);
56 Объявляет — const float ConstrainedStepHeight = FMath::Min(StepHeight, ConstrainedHeight - (ConstrainedRadius * 2.0f));
57 Объявляет — const float ConstrainedHalfHeight = (ConstrainedHeight - ConstrainedStepHeight) * 0.5f;
58 Объявляет — const float ConstrainedCenter = ConstrainedStepHeight + ConstrainedHalfHeight;
60 Объявляет — FSmartObjectAnnotationCollider Collider;
61 Записывает в Collider.Location значение Location + Rotation.GetAxisZ() * ConstrainedCenter
62 Записывает в Collider.Rotation значение Rotation
63 Записывает в Collider.CollisionShape значение FCollisionShape::MakeCapsule(ConstrainedRadius, ConstrainedHalfHeight)
65 Возвращает Collider
```

<a id="sym-745986"></a>

## FSmartObjectSlotValidationParams::GetUserCapsule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 71 · function

```
const FSmartObjectUserCapsuleParams & FSmartObjectSlotValidationParams::GetUserCapsule(const FSmartObjectUserCapsuleParams & NavigationCapsule) const
```

Границы Ctags · строки 71–78

```
73 Если (bUseNavigationCapsuleSize)
75   Возвращает NavigationCapsule
77 Возвращает UserCapsule
```

<a id="sym-745987"></a>

## FSmartObjectSlotValidationParams::GetUserCapsuleForActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 80 · function

```
bool FSmartObjectSlotValidationParams::GetUserCapsuleForActor(const AActor & UserActor,FSmartObjectUserCapsuleParams & OutCapsule) const
```

AST · строки 80–122

```
82 Если (bUseNavigationCapsuleSize)
84   Объявляет — const INavAgentInterface* NavAgent = Cast<INavAgentInterface>(&UserActor);
85   Если (!NavAgent)
87     Возвращает false
90   Объявляет — const FNavAgentProperties& NavAgentProps = NavAgent->GetNavAgentPropertiesRef();
91   Если (NavAgentProps.AgentRadius < 0.0f || NavAgentProps.AgentHeight < 0.0f)
94     Возвращает false
97   Записывает в OutCapsule.Radius значение NavAgentProps.AgentRadius
98   Записывает в OutCapsule.Height значение NavAgentProps.AgentHeight
99   Если (NavAgentProps.HasStepHeightOverride())
101     Записывает в OutCapsule.StepHeight значение NavAgentProps.AgentStepHeight
103   Иначе
106     Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(UserActor.GetWorld());
107     Объявляет — const ANavigationData* NavData = NavSys ? NavSys->GetNavDataForProps(NavAgentProps, NavAgent->GetNavAgentLocation()) : nullptr;
108     Если (!NavData)
110       Возвращает false
112     Объявляет — const FNavDataConfig& Config = NavData->GetConfig();
113     Записывает в OutCapsule.StepHeight значение FMath::Max(0.0f, Config.AgentStepHeight)
116 Иначе
118   Записывает в OutCapsule значение UserCapsule
121 Возвращает true
```

<a id="sym-745988"></a>

## FSmartObjectSlotValidationParams::GetPreviewUserCapsule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 124 · function

```
bool FSmartObjectSlotValidationParams::GetPreviewUserCapsule(const UWorld & World,FSmartObjectUserCapsuleParams & OutCapsule) const
```

AST · строки 124–151

```
126 Если (bUseNavigationCapsuleSize)
128   Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
129   Если (!NavSys)
131     Возвращает false
134   Объявляет — const TArray<FNavDataConfig>& SupportedAgents = NavSys->GetSupportedAgents();
135   Если (SupportedAgents.IsEmpty())
137     Возвращает false
140   Объявляет — const FNavDataConfig& Config = SupportedAgents[0];
141   Записывает в OutCapsule.Radius значение Config.AgentRadius
142   Записывает в OutCapsule.Height значение Config.AgentHeight
143   Записывает в OutCapsule.StepHeight значение Config.AgentStepHeight
145 Иначе
147   Записывает в OutCapsule значение UserCapsule
150 Возвращает true
```

<a id="sym-745989"></a>

## FSmartObjectActorUserData::FSmartObjectActorUserData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 156 · function

```
FSmartObjectActorUserData::FSmartObjectActorUserData(const AActor * InUserActor)
```

AST · строки 156–159

```
157 Инициализирует — : UserActor(InUserActor)
158 Пустое тело функции.
```

<a id="sym-745990"></a>

## FSmartObjectHandleFactory::CreateHandleGuidFromComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectTypes.cpp, строка 164 · function

```
FGuid FSmartObjectHandleFactory::CreateHandleGuidFromComponent(TNotNull<const USmartObjectComponent * > Component)
```

AST · строки 164–205

```
170 Если (Component->GetCanBePartOfCollection() == false)
172   Возвращает FGuid::NewGuid()
175 Объявляет — const FGuid ComponentGuid = Component->GetComponentGuid();
176 Вызывает ensureMsgf(ComponentGuid.IsValid(), TEXT("Component always need an ID at this point, please verify the current code path."))
178 Ветка препроцессора — #if WITH_EDITOR
179   Объявляет — const AActor* Owner = Component->GetOwner();
182   Если (Owner == nullptr)
184     Возвращает FGuid()
187   Объявляет — const FGuid OwnerGuid = FActorInstanceGuid::GetActorInstanceGuid(*Owner);
188   Вызывает ensureMsgf(OwnerGuid.IsValid(), TEXT("Actor unique ID is expected to be accessible in Editor."))
189   Объявляет — const FGuid HandleGuid = FGuid::Combine(ComponentGuid, OwnerGuid);
191   Вызывает UE_VLOG_UELOG(Component, LogSmartObject, Verbose, TEXT("Create Handle: A:%s + C:%s = %s (%s)") , *OwnerGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *ComponentGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *HandleGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *FPackageName::ObjectPathToSubObjectPath(Component->GetPathName()))
196   Ветка препроцессора — #else
198     Объявляет — const FGuid HandleGuid = ComponentGuid;
199     Вызывает UE_VLOG_UELOG(Component, LogSmartObject, Verbose, TEXT("Create Handle: A + C = %s (%s)") , *HandleGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces) , *FPackageName::ObjectPathToSubObjectPath(Component->GetPathName()))
204 Возвращает HandleGuid
```

<a id="sym-745991"></a>

## USmartObjectUserComponent::USmartObjectUserComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectUserComponent.cpp, строка 7 · function

```
USmartObjectUserComponent::USmartObjectUserComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-745992"></a>

## FSmartObjectVisualizationContext::FSmartObjectVisualizationContext

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 12 · function

```
FSmartObjectVisualizationContext::FSmartObjectVisualizationContext(const USmartObjectDefinition & InDefinition,const UWorld & InWorld)
```

AST · строки 12–21

```
13 Инициализирует — : Definition(InDefinition) , World(InWorld)
16 Записывает в PreviewValidationFilterClass значение InDefinition.GetPreviewValidationFilterClass()
17 Если (PreviewValidationFilterClass.Get() == nullptr)
19   Записывает в PreviewValidationFilterClass значение USmartObjectSlotValidationFilter::StaticClass()
```

<a id="sym-745993"></a>

## FSmartObjectVisualizationContext::IsValidForDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 23 · function

```
bool FSmartObjectVisualizationContext::IsValidForDraw() const
```

AST · строки 23–28

```
25 Возвращает View != nullptr && PDI != nullptr && Font != nullptr
```

<a id="sym-745994"></a>

## FSmartObjectVisualizationContext::IsValidForDrawHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 30 · function

```
bool FSmartObjectVisualizationContext::IsValidForDrawHUD() const
```

AST · строки 30–35

```
32 Возвращает View != nullptr && Canvas != nullptr && Font != nullptr
```

<a id="sym-745995"></a>

## FSmartObjectVisualizationContext::Project

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 37 · function

```
FVector2D FSmartObjectVisualizationContext::Project(const FVector & Location) const
```

AST · строки 37–47

```
39 Если (View != nullptr && Canvas != nullptr)
41   Вызывает Location.DiagnosticCheckNaN()
42   Объявляет — const FVector3f ScreenLocation = UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(View, *Canvas, Location);
43   Возвращает {ScreenLocation.X, ScreenLocation.Y}
46 Возвращает FVector2D::ZeroVector
```

<a id="sym-745996"></a>

## FSmartObjectVisualizationContext::IsLocationVisible

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 49 · function

```
bool FSmartObjectVisualizationContext::IsLocationVisible(const FVector & Location) const
```

AST · строки 49–52

```
51 Возвращает View != nullptr && View->ViewFrustum.IntersectPoint(Location)
```

<a id="sym-745997"></a>

## FSmartObjectVisualizationContext::GetDistanceToCamera

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 54 · function

```
FVector::FReal FSmartObjectVisualizationContext::GetDistanceToCamera(const FVector & Location) const
```

AST · строки 54–61

```
56 Если (View)
58   Возвращает FVector::Distance(Location, View->ViewLocation)
60 Возвращает UE_DOUBLE_BIG_NUMBER
```

<a id="sym-745998"></a>

## FSmartObjectVisualizationContext::DrawString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 63 · function

```
void FSmartObjectVisualizationContext::DrawString(const float StartX,const float StartY,const TCHAR * Text,const FLinearColor & Color,const FLinearColor & ShadowColor) const
```

AST · строки 63–69

```
65 Если (Canvas && Font)
67   Вызывает Canvas->DrawShadowedString(StartX, StartY, Text, Font, Color, ShadowColor)
```

<a id="sym-745999"></a>

## FSmartObjectVisualizationContext::DrawString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 71 · function

```
void FSmartObjectVisualizationContext::DrawString(const FVector & Location,const TCHAR * Text,const FLinearColor & Color,const FLinearColor & ShadowColor) const
```

AST · строки 71–85

```
73 Если (Canvas && Font && IsLocationVisible(Location))
77   Объявляет — const FVector2D ScreenPos = Project(Location);
79   Объявляет — int32 SizeX = 0;
80   Объявляет — int32 SizeY = 0;
81   Вызывает StringSize(Font, SizeX, SizeY, Text)
83   Вызывает Canvas->DrawShadowedString(ScreenPos.X - SizeX/2, ScreenPos.Y - SizeY/2, Text, Font, Color, ShadowColor)
```

<a id="sym-746000"></a>

## FSmartObjectVisualizationContext::DrawArrow

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectVisualizationContext.cpp, строка 87 · function

```
void FSmartObjectVisualizationContext::DrawArrow(const FVector & Start,const FVector & End,const FLinearColor & Color,const float ArrowHeadLength,const float EndLocationInset,const uint8 DepthPriorityGroup,const float Thickness,const float DepthBias,bool bScreenSpace) const
```

AST · строки 87–109

```
90 Если (PDI == nullptr)
92   Завершает вызов без значения
95 Объявляет — const FVector Diff = End - Start;
96 Объявляет — const FVector::FReal Length = Diff.Size();
97 Объявляет — const FVector Dir = Length > UE_KINDA_SMALL_NUMBER ? (Diff / Length) : FVector::ForwardVector;
98 Объявляет — const FVector Side = FVector::CrossProduct(Dir, FVector::UpVector);
100 Объявляет — const FVector::FReal StartLen = FMath::Min(EndLocationInset, Length / 2.0);
101 Объявляет — const FVector::FReal EndLen = FMath::Max(Length - EndLocationInset, Length / 2.0);
103 Объявляет — const FVector StartLoc = Start + Dir * StartLen;
104 Объявляет — const FVector EndLoc = Start + Dir * EndLen;
106 Вызывает PDI->DrawTranslucentLine(StartLoc, EndLoc, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace)
107 Вызывает PDI->DrawTranslucentLine(EndLoc, EndLoc - Dir * ArrowHeadLength + Side * ArrowHeadLength * 0.5f, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace)
108 Вызывает PDI->DrawTranslucentLine(EndLoc, EndLoc - Dir * ArrowHeadLength - Side * ArrowHeadLength * 0.5f, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace)
```

