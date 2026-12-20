# Записи 320001–321000

[По модулям](README.md) · [Предыдущий том](symbols-0320.md) · [Следующий том](symbols-0322.md)

<a id="sym-320001"></a>

## URenderGrid::SetDefaultOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 670 · prototype

```
void URenderGrid::SetDefaultOutputDirectory(const FString & NewOutputDirectory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319673)

<a id="sym-320002"></a>

## URenderGrid::SetDefaultOutputDirectoryRaw

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 671 · function

```
void URenderGrid::SetDefaultOutputDirectoryRaw(const FString & NewOutputDirectory)
```

Выполняет присваивание Defaults->OutputDirectory из NewOutputDirectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 671–671

```
671 Записывает в Defaults->OutputDirectory значение NewOutputDirectory
```

<a id="sym-320003"></a>

## URenderGrid::ClearRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 675 · prototype

```
void URenderGrid::ClearRenderGridJobs()
```

[Разбор связанной реализации](symbols-0320.md#sym-319674)

<a id="sym-320004"></a>

## URenderGrid::SetRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 678 · prototype

```
void URenderGrid::SetRenderGridJobs(const TArray<URenderGridJob * > & Jobs)
```

[Разбор связанной реализации](symbols-0320.md#sym-319675)

<a id="sym-320005"></a>

## URenderGrid::AddRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 681 · prototype

```
void URenderGrid::AddRenderGridJob(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319676)

<a id="sym-320006"></a>

## URenderGrid::RemoveRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 684 · prototype

```
void URenderGrid::RemoveRenderGridJob(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319677)

<a id="sym-320007"></a>

## URenderGrid::InsertRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 687 · prototype

```
void URenderGrid::InsertRenderGridJob(URenderGridJob * Job,int32 Index)
```

[Разбор связанной реализации](symbols-0320.md#sym-319678)

<a id="sym-320008"></a>

## URenderGrid::HasAnyRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 690 · function

```
bool URenderGrid::HasAnyRenderGridJobs() const
```

AST · строки 690–690

```
690 Возвращает !RenderGridJobs.IsEmpty()
```

<a id="sym-320009"></a>

## URenderGrid::HasRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 693 · prototype

```
bool URenderGrid::HasRenderGridJob(URenderGridJob * Job) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319679)

<a id="sym-320010"></a>

## URenderGrid::GetIndexOfRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 696 · prototype

```
int32 URenderGrid::GetIndexOfRenderGridJob(URenderGridJob * Job) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319680)

<a id="sym-320011"></a>

## URenderGrid::GetRenderGridJobsRef

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 698 · function

```
TArray<TObjectPtr<URenderGridJob>> & URenderGrid::GetRenderGridJobsRef()
```

Границы Ctags · строки 698–698

```
698 Возвращает RenderGridJobs
```

<a id="sym-320012"></a>

## URenderGrid::GetRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 701 · prototype

```
TArray<URenderGridJob * > URenderGrid::GetRenderGridJobs() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319681)

<a id="sym-320013"></a>

## URenderGrid::GetEnabledRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 704 · prototype

```
TArray<URenderGridJob * > URenderGrid::GetEnabledRenderGridJobs() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319682)

<a id="sym-320014"></a>

## URenderGrid::GetDisabledRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 707 · prototype

```
TArray<URenderGridJob * > URenderGrid::GetDisabledRenderGridJobs() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319683)

<a id="sym-320015"></a>

## URenderGrid::InsertRenderGridJobBefore

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 710 · prototype

```
void URenderGrid::InsertRenderGridJobBefore(URenderGridJob * Job,URenderGridJob * BeforeJob)
```

[Разбор связанной реализации](symbols-0320.md#sym-319684)

<a id="sym-320016"></a>

## URenderGrid::InsertRenderGridJobAfter

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 713 · prototype

```
void URenderGrid::InsertRenderGridJobAfter(URenderGridJob * Job,URenderGridJob * AfterJob)
```

[Разбор связанной реализации](symbols-0320.md#sym-319685)

<a id="sym-320017"></a>

## URenderGrid::GenerateUniqueRandomJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 718 · prototype

```
FString URenderGrid::GenerateUniqueRandomJobId()
```

[Разбор связанной реализации](symbols-0320.md#sym-319686)

Комментарий исходника

```
Generates a unique job ID by grabbing the current time, as well as 16 random bytes, and converting that to a base64 string. *
```

<a id="sym-320018"></a>

## URenderGrid::GenerateNextJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 722 · prototype

```
FString URenderGrid::GenerateNextJobId()
```

[Разбор связанной реализации](symbols-0320.md#sym-319687)

Комментарий исходника

```
Generates a unique job ID by finding the currently highest job ID and increasing it by one. *
```

<a id="sym-320019"></a>

## URenderGrid::DoesJobIdExist

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 726 · prototype

```
bool URenderGrid::DoesJobIdExist(const FString & JobId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319688)

Комментарий исходника

```
Finds whether given job ID already exists in this grid. *
```

<a id="sym-320020"></a>

## URenderGrid::CreateTempRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 730 · prototype

```
URenderGridJob * URenderGrid::CreateTempRenderGridJob()
```

[Разбор связанной реализации](symbols-0320.md#sym-319689)

Комментарий исходника

```
Creates a new job. This job won't be added to the grid, so it will eventually be garbage collected. *
```

<a id="sym-320021"></a>

## URenderGrid::CreateAndAddNewRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 734 · prototype

```
URenderGridJob * URenderGrid::CreateAndAddNewRenderGridJob()
```

[Разбор связанной реализации](symbols-0320.md#sym-319690)

Комментарий исходника

```
Creates a new job and adds it to this grid. *
```

<a id="sym-320022"></a>

## URenderGrid::DuplicateAndAddRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 738 · prototype

```
URenderGridJob * URenderGrid::DuplicateAndAddRenderGridJob(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319691)

Комментарий исходника

```
Copy the given job in this grid. *
```

<a id="sym-320023"></a>

## URenderGrid::ReorderRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 742 · prototype

```
bool URenderGrid::ReorderRenderGridJob(URenderGridJob * Job,URenderGridJob * DroppedOnJob,const bool bAfter=true)
```

[Разбор связанной реализации](symbols-0320.md#sym-319692)

Комментарий исходника

```
Relocates the given job in this grid to the position of the given dropped-on job. *
```

<a id="sym-320024"></a>

## URenderGrid::IsCurrentlyExecutingUserCode

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 746 · function

```
bool URenderGrid::IsCurrentlyExecutingUserCode() const
```

AST · строки 746–746

```
746 Возвращает bExecutingBlueprintEvent
```

<a id="sym-320025"></a>

## URenderGridBlueprintGeneratedClass::GetPersistentUberGraphFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridBlueprintGeneratedClass.h, строка 21 · prototype

```
uint8 * URenderGridBlueprintGeneratedClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319693)

Комментарий исходника

```
~ Begin UBlueprintGeneratedClass interface
```

<a id="sym-320026"></a>

## FRenderGridManagerPreviousPropValues::FRenderGridManagerPreviousPropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 27 · prototype

```
FRenderGridManagerPreviousPropValues::FRenderGridManagerPreviousPropValues()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-320027"></a>

## FRenderGridManagerPreviousPropValues::FRenderGridManagerPreviousPropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 28 · function

```
FRenderGridManagerPreviousPropValues::FRenderGridManagerPreviousPropValues(const TMap<TObjectPtr<URenderGridPropRemoteControl>,FRenderGridRemoteControlPropertyData> & InRemoteControlData)
```

AST · строки 28–30

```
29 Инициализирует — : RemoteControlData(InRemoteControlData)
30 Пустое тело функции.
```

<a id="sym-320028"></a>

## FRenderGridManagerPreviousPropValues::IsEmpty

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 33 · function

```
bool FRenderGridManagerPreviousPropValues::IsEmpty() const
```

Возвращает результат RemoteControlData.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает RemoteControlData.IsEmpty()
```

<a id="sym-320029"></a>

## UE::RenderGrid::DECLARE_DELEGATE_OneParam

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 45 · prototype

```
UE::RenderGrid::DECLARE_DELEGATE_OneParam(FRenderGridManagerRenderPreviewFrameArgsCallback,bool)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FRenderGridManagerRenderPreviewFrameArgsCallback,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-320030"></a>

## UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 90 · prototype

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueue(URenderGrid * Grid,const TArray<URenderGridJob * > & Jobs)
```

[Разбор связанной реализации](symbols-0320.md#sym-319694)

Комментарий исходника

```
Batch render the given render grid job(s) of the given render grid.
```

<a id="sym-320031"></a>

## UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 93 · prototype

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFrame(URenderGrid * Grid,const TArray<URenderGridJob * > & Jobs,const int32 Frame)
```

[Разбор связанной реализации](symbols-0320.md#sym-319695)

Комментарий исходника

```
Batch render the given render grid job(s) of the given render grid. Only renders a single frame of each job.
```

<a id="sym-320032"></a>

## UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 96 · prototype

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFramePosition(URenderGrid * Grid,const TArray<URenderGridJob * > & Jobs,const double FramePosition)
```

[Разбор связанной реализации](symbols-0320.md#sym-319696)

Комментарий исходника

```
Batch render the given render grid job(s) of the given render grid. Only renders a single frame of each job. The frame number it renders is based on the given FramePosition (0.0 is the first frame, 1.0 is the last frame, 0.5 is the frame in the middle, etc).
```

<a id="sym-320033"></a>

## UE::RenderGrid::FRenderGridManager::RenderPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 100 · prototype

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::RenderPreviewFrame(const FRenderGridManagerRenderPreviewFrameArgs & Args)
```

[Разбор связанной реализации](symbols-0320.md#sym-319697)

Комментарий исходника

```
Render a preview frame (or multiple if no frame number is specified) of the given render grid job.
```

<a id="sym-320034"></a>

## UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 103 · prototype

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame(URenderGridJob * Job,UTexture2D * ReusingTexture2D,bool & bOutReusedGivenTexture2D)
```

[Разбор связанной реализации](symbols-0320.md#sym-319699)

Комментарий исходника

```
Gets the rendered preview frame (of a rendering in which the frame number was specified).
```

<a id="sym-320035"></a>

## UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 106 · prototype

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319700)

Комментарий исходника

```
Gets the rendered preview frame (of a rendering in which the frame number was specified).
```

<a id="sym-320036"></a>

## UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 109 · prototype

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame(URenderGridJob * Job,const int32 Frame,UTexture2D * ReusingTexture2D,bool & bOutReusedGivenTexture2D)
```

[Разбор связанной реализации](symbols-0320.md#sym-319701)

Комментарий исходника

```
Gets the rendered preview frame of the given frame number (of a rendering in which the frame number was not specified).
```

<a id="sym-320037"></a>

## UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 112 · prototype

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame(URenderGridJob * Job,const int32 Frame)
```

[Разбор связанной реализации](symbols-0320.md#sym-319702)

Комментарий исходника

```
Gets the rendered preview frame of the given frame number (of a rendering in which the frame number was not specified).
```

<a id="sym-320038"></a>

## UE::RenderGrid::FRenderGridManager::UpdateStoredRenderGridJobsPropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 116 · prototype

```
void UE::RenderGrid::FRenderGridManager::UpdateStoredRenderGridJobsPropValues(URenderGrid * Grid)
```

[Разбор связанной реализации](symbols-0320.md#sym-319703)

Комментарий исходника

```
Makes sure that all the data from the current props source is stored in all of the render grid jobs of this render grid.
```

<a id="sym-320039"></a>

## UE::RenderGrid::FRenderGridManager::ApplyJobPropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 119 · prototype

```
FRenderGridManagerPreviousPropValues UE::RenderGrid::FRenderGridManager::ApplyJobPropValues(const URenderGrid * Grid,const URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319704)

Комментарий исходника

```
Applies the props of the given render grid job, also requires the render grid to be given as well (to know what props the render grid job is using).
```

<a id="sym-320040"></a>

## UE::RenderGrid::FRenderGridManager::RestorePropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridManager.h, строка 122 · prototype

```
void UE::RenderGrid::FRenderGridManager::RestorePropValues(const FRenderGridManagerPreviousPropValues & PreviousPropValues)
```

[Разбор связанной реализации](symbols-0320.md#sym-319705)

Комментарий исходника

```
Restores the props that were previously applied, to the values that they were before.
```

<a id="sym-320041"></a>

## URenderGridPropsBase::GetAll

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 47 · function

```
TArray<URenderGridPropBase * > URenderGridPropsBase::GetAll() const
```

AST · строки 47–47

```
47 Возвращает TArray<URenderGridPropBase*>()
```

<a id="sym-320042"></a>

## URenderGridPropsSourceBase::GetGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 60 · function

```
FGuid URenderGridPropsSourceBase::GetGuid() const
```

AST · строки 60–60

```
60 Возвращает Guid
```

<a id="sym-320043"></a>

## URenderGridPropsSourceBase::GenerateNewGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 63 · function

```
void URenderGridPropsSourceBase::GenerateNewGuid()
```

AST · строки 63–63

```
63 Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-320044"></a>

## URenderGridPropsSourceBase::GetType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 67 · function

```
ERenderGridPropsSourceType URenderGridPropsSourceBase::GetType() const
```

AST · строки 67–67

```
67 Возвращает ERenderGridPropsSourceType::Local
```

<a id="sym-320045"></a>

## URenderGridPropsSourceBase::SetSourceOrigin

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 70 · function

```
void URenderGridPropsSourceBase::SetSourceOrigin(UObject * SourceOrigin)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-320046"></a>

## URenderGridPropsSourceBase::GetProps

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 73 · function

```
URenderGridPropsBase * URenderGridPropsSourceBase::GetProps() const
```

AST · строки 73–73

```
73 Возвращает NewObject<URenderGridPropsBase>(const_cast<URenderGridPropsSourceBase*>(this))
```

<a id="sym-320047"></a>

## URenderGridPropsSourceLocal::GetType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 112 · function

```
ERenderGridPropsSourceType URenderGridPropsSourceLocal::GetType() const
```

AST · строки 112–112

```
112 Возвращает ERenderGridPropsSourceType::Local
```

<a id="sym-320048"></a>

## URenderGridPropsSourceLocal::GetProps

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 113 · function

```
URenderGridPropsBase * URenderGridPropsSourceLocal::GetProps() const
```

AST · строки 113–113

```
113 Возвращает NewObject<URenderGridPropsLocal>(const_cast<URenderGridPropsSourceLocal*>(this))
```

<a id="sym-320049"></a>

## URenderGridPropRemoteControl::GetValueOfEntity

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 131 · prototype

```
bool URenderGridPropRemoteControl::GetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-0320.md#sym-319707)

Комментарий исходника

```
Gets the value (as bytes) of the given property (remote control entity). Returns true if the operation was successful, false otherwise.
```

<a id="sym-320050"></a>

## URenderGridPropRemoteControl::SetValueOfEntity

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 134 · prototype

```
bool URenderGridPropRemoteControl::SetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0320.md#sym-319708)

Комментарий исходника

```
Set the value (as bytes) of the given property (remote control entity). Returns true if the operation was successful, false otherwise.
```

<a id="sym-320051"></a>

## URenderGridPropRemoteControl::CanSetValueOfEntity

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 137 · prototype

```
bool URenderGridPropRemoteControl::CanSetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0320.md#sym-319709)

Комментарий исходника

```
Tests if it can set the value (as bytes) of the given property (remote control entity). Returns true if the set operation would likely be successful, false otherwise.
```

<a id="sym-320052"></a>

## URenderGridPropRemoteControl::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 141 · prototype

```
void URenderGridPropRemoteControl::Initialize(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity)
```

[Разбор связанной реализации](symbols-0320.md#sym-319710)

Комментарий исходника

```
Sets the initial values of this instance.
```

<a id="sym-320053"></a>

## URenderGridPropRemoteControl::GetRemoteControlEntity

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 144 · function

```
TSharedPtr<FRemoteControlEntity> URenderGridPropRemoteControl::GetRemoteControlEntity() const
```

AST · строки 144–144

```
144 Возвращает RemoteControlEntity
```

<a id="sym-320054"></a>

## URenderGridPropRemoteControl::GetValue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 147 · function

```
bool URenderGridPropRemoteControl::GetValue(TArray<uint8> & OutBytes) const
```

Возвращает результат GetValueOfEntity с аргументами RemoteControlEntity, OutBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает GetValueOfEntity(RemoteControlEntity, OutBytes)
```

<a id="sym-320055"></a>

## URenderGridPropRemoteControl::SetValue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 150 · function

```
bool URenderGridPropRemoteControl::SetValue(const TArray<uint8> & Bytes)
```

Возвращает результат SetValueOfEntity с аргументами RemoteControlEntity, Bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает SetValueOfEntity(RemoteControlEntity, Bytes)
```

<a id="sym-320056"></a>

## URenderGridPropRemoteControl::CanSetValue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 153 · function

```
bool URenderGridPropRemoteControl::CanSetValue(const TArray<uint8> & Bytes)
```

Возвращает результат CanSetValueOfEntity с аргументами RemoteControlEntity, Bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает CanSetValueOfEntity(RemoteControlEntity, Bytes)
```

<a id="sym-320057"></a>

## URenderGridPropsRemoteControl::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 170 · prototype

```
void URenderGridPropsRemoteControl::Initialize(URemoteControlPreset * InRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0320.md#sym-319711)

Комментарий исходника

```
Sets the initial values of this instance.
```

<a id="sym-320058"></a>

## URenderGridPropsRemoteControl::GetAll

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 173 · prototype

```
TArray<URenderGridPropBase * > URenderGridPropsRemoteControl::GetAll() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319712)

Комментарий исходника

```
~ Begin URenderGridPropsBase interface
```

<a id="sym-320059"></a>

## URenderGridPropsRemoteControl::GetAllCasted

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 177 · prototype

```
TArray<URenderGridPropRemoteControl * > URenderGridPropsRemoteControl::GetAllCasted() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319713)

Комментарий исходника

```
Returns all props, casted to URenderGridPropRemoteControl, for ease of use.
```

<a id="sym-320060"></a>

## URenderGridPropsRemoteControl::GetById

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 180 · prototype

```
URenderGridPropRemoteControl * URenderGridPropsRemoteControl::GetById(const FGuid & Id) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319714)

Комментарий исходника

```
Returns the prop with the given ID, or NULL if not found.
```

<a id="sym-320061"></a>

## URenderGridPropsRemoteControl::GetByLabel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 183 · prototype

```
URenderGridPropRemoteControl * URenderGridPropsRemoteControl::GetByLabel(const FString & Label) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319715)

Комментарий исходника

```
Returns the prop with the given label, or NULL if not found.
```

<a id="sym-320062"></a>

## URenderGridPropsRemoteControl::GetRemoteControlPreset

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 186 · function

```
URemoteControlPreset * URenderGridPropsRemoteControl::GetRemoteControlPreset() const
```

AST · строки 186–186

```
186 Возвращает (IsValid(RemoteControlPreset) ? RemoteControlPreset : nullptr)
```

<a id="sym-320063"></a>

## URenderGridPropsSourceRemoteControl::GetType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 204 · function

```
ERenderGridPropsSourceType URenderGridPropsSourceRemoteControl::GetType() const
```

AST · строки 204–204

```
204 Возвращает ERenderGridPropsSourceType::RemoteControl
```

<a id="sym-320064"></a>

## URenderGridPropsSourceRemoteControl::SetSourceOrigin

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 205 · prototype

```
void URenderGridPropsSourceRemoteControl::SetSourceOrigin(UObject * SourceOrigin)
```

[Разбор связанной реализации](symbols-0320.md#sym-319716)

<a id="sym-320065"></a>

## URenderGridPropsSourceRemoteControl::GetProps

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 206 · prototype

```
URenderGridPropsRemoteControl * URenderGridPropsSourceRemoteControl::GetProps() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319717)

<a id="sym-320066"></a>

## URenderGridPropsSourceRemoteControl::GetAvailablePresetGroups

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 210 · prototype

```
void URenderGridPropsSourceRemoteControl::GetAvailablePresetGroups(TArray<FName> & OutPresetGroups) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319718)

Комментарий исходника

```
Returns (in the out parameter) the preset groups that are available in this remote control preset.
```

<a id="sym-320067"></a>

## URenderGridPropsSourceRemoteControl::GetRemoteControlPreset

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridPropsSource.h, строка 213 · function

```
URemoteControlPreset * URenderGridPropsSourceRemoteControl::GetRemoteControlPreset() const
```

AST · строки 213–213

```
213 Возвращает (IsValid(RemoteControlPreset) ? RemoteControlPreset : nullptr)
```

<a id="sym-320068"></a>

## UE::RenderGrid::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 33 · prototype

```
UE::RenderGrid::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRenderGridQueueStarted,URenderGridQueue *)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderGridQueueStarted,URenderGridQueue *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-320069"></a>

## UE::RenderGrid::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 36 · prototype

```
UE::RenderGrid::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRenderGridQueueFinished,URenderGridQueue *,bool)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderGridQueueFinished,URenderGridQueue *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-320070"></a>

## URenderGridMoviePipelineRenderJob::Create

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 93 · prototype

```
URenderGridMoviePipelineRenderJob * URenderGridMoviePipelineRenderJob::Create(URenderGridQueue * Queue,URenderGridJob * Job,const UE::RenderGrid::FRenderGridQueueCreateArgs & Args)
```

[Разбор связанной реализации](symbols-0320.md#sym-319719)

Комментарий исходника

```
Creates a new render job, it won't be started right away.
```

<a id="sym-320071"></a>

## URenderGridMoviePipelineRenderJob::BeginDestroy

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 96 · prototype

```
void URenderGridMoviePipelineRenderJob::BeginDestroy()
```

[Разбор связанной реализации](symbols-0320.md#sym-319720)

Комментарий исходника

```
The destructor, cleans up the TPromise (if it's set).
```

<a id="sym-320072"></a>

## URenderGridMoviePipelineRenderJob::Execute

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 99 · prototype

```
TSharedFuture<void> URenderGridMoviePipelineRenderJob::Execute()
```

[Разбор связанной реализации](symbols-0320.md#sym-319721)

Комментарий исходника

```
Starts this render job.
```

<a id="sym-320073"></a>

## URenderGridMoviePipelineRenderJob::Cancel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 102 · prototype

```
void URenderGridMoviePipelineRenderJob::Cancel()
```

[Разбор связанной реализации](symbols-0320.md#sym-319722)

Комментарий исходника

```
Cancels this render job. Relies on the internal movie pipeline implementation of job canceling on whether this will do anything or not.
```

<a id="sym-320074"></a>

## URenderGridMoviePipelineRenderJob::GetStatus

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 105 · prototype

```
FString URenderGridMoviePipelineRenderJob::GetStatus() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319723)

Комментарий исходника

```
Retrieves the rendering status of the given render grid job.
```

<a id="sym-320075"></a>

## URenderGridMoviePipelineRenderJob::GetStatusPercentage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 108 · prototype

```
float URenderGridMoviePipelineRenderJob::GetStatusPercentage() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319724)

Комментарий исходника

```
Retrieves the rendering status of the given render grid job.
```

<a id="sym-320076"></a>

## URenderGridMoviePipelineRenderJob::GetEngineWarmUpCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 111 · prototype

```
int32 URenderGridMoviePipelineRenderJob::GetEngineWarmUpCount() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319725)

Комментарий исходника

```
Retrieves the "Engine Warm Up Count" value from the AntiAliasingSettings from the render preset that this render grid job uses.
```

<a id="sym-320077"></a>

## URenderGridMoviePipelineRenderJob::OnWaitForEngineWarmUpCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 115 · prototype

```
void URenderGridMoviePipelineRenderJob::OnWaitForEngineWarmUpCount()
```

[Разбор связанной реализации](symbols-0320.md#sym-319726)

Комментарий исходника

```
An event that will be fired when the rendering process is waiting for this job's engine warm up.
```

<a id="sym-320078"></a>

## URenderGridMoviePipelineRenderJob::OnPreRenderEvent

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 118 · prototype

```
void URenderGridMoviePipelineRenderJob::OnPreRenderEvent()
```

[Разбор связанной реализации](symbols-0320.md#sym-319727)

Комментарий исходника

```
An event that will be fired when the rendering process is executing the BeginJobRender event for this job.
```

<a id="sym-320079"></a>

## URenderGridMoviePipelineRenderJob::OnPostRenderEvent

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 121 · prototype

```
void URenderGridMoviePipelineRenderJob::OnPostRenderEvent()
```

[Разбор связанной реализации](symbols-0320.md#sym-319728)

Комментарий исходника

```
An event that will be fired when the rendering process is executing the EndJobRender event for this job.
```

<a id="sym-320080"></a>

## URenderGridMoviePipelineRenderJob::IsCanceled

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 125 · function

```
bool URenderGridMoviePipelineRenderJob::IsCanceled() const
```

AST · строки 125–125

```
125 Возвращает bCanceled
```

<a id="sym-320081"></a>

## URenderGridMoviePipelineRenderJob::CanExecute

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 128 · function

```
bool URenderGridMoviePipelineRenderJob::CanExecute() const
```

AST · строки 128–128

```
128 Возвращает bCanExecute
```

<a id="sym-320082"></a>

## URenderGridMoviePipelineRenderJob::ComputePlaybackContext

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 131 · prototype

```
void URenderGridMoviePipelineRenderJob::ComputePlaybackContext(bool & bOutAllowBinding)
```

[Разбор связанной реализации](symbols-0320.md#sym-319729)

<a id="sym-320083"></a>

## URenderGridMoviePipelineRenderJob::ExecuteFinished

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 132 · prototype

```
void URenderGridMoviePipelineRenderJob::ExecuteFinished(UMoviePipelineExecutorBase * InPipelineExecutor,const bool bSuccess)
```

[Разбор связанной реализации](symbols-0320.md#sym-319730)

<a id="sym-320084"></a>

## URenderGridQueue::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 188 · prototype

```
URenderGridQueue::DECLARE_MULTICAST_DELEGATE(FOnRenderingQueueChanged)
```

Явное объявление · строки 188–188

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderingQueueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-320085"></a>

## URenderGridQueue::OnRenderingQueueChanged

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 190 · function

```
FOnRenderingQueueChanged & URenderGridQueue::OnRenderingQueueChanged()
```

Границы Ctags · строки 190–190

```
190 Возвращает OnRenderingQueueChangedDelegate
```

<a id="sym-320086"></a>

## URenderGridQueue::CloseEditorOnCompletion

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 194 · prototype

```
void URenderGridQueue::CloseEditorOnCompletion()
```

[Разбор связанной реализации](symbols-0320.md#sym-319731)

Комментарий исходника

```
Call this function to make it so that the editor will be closed when all rendering queues have finished. This function has to only be called once.
```

<a id="sym-320087"></a>

## URenderGridQueue::RequestAppExitIfSetToExitOnCompletion

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 198 · prototype

```
void URenderGridQueue::RequestAppExitIfSetToExitOnCompletion()
```

[Разбор связанной реализации](symbols-0320.md#sym-319732)

Комментарий исходника

```
Closes the editor, but only if CloseEditorOnCompletion has been called.
```

<a id="sym-320088"></a>

## URenderGridQueue::IsRenderingAny

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 202 · prototype

```
bool URenderGridQueue::IsRenderingAny()
```

[Разбор связанной реализации](symbols-0320.md#sym-319733)

Комментарий исходника

```
Returns true if it's currently rendering any queues.
```

<a id="sym-320089"></a>

## URenderGridQueue::GetCurrentlyRenderingQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 206 · prototype

```
URenderGridQueue * URenderGridQueue::GetCurrentlyRenderingQueue()
```

[Разбор связанной реализации](symbols-0320.md#sym-319734)

Комментарий исходника

```
Returns the currently rendering queue, or NULL if there isn't any currently rendering.
```

<a id="sym-320090"></a>

## URenderGridQueue::GetRemainingRenderingQueuesCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 210 · prototype

```
int32 URenderGridQueue::GetRemainingRenderingQueuesCount()
```

[Разбор связанной реализации](symbols-0320.md#sym-319735)

Комментарий исходника

```
Returns the number of rendering queues that are currently queued up. This also includes the currently rendering queue.
```

<a id="sym-320091"></a>

## URenderGridQueue::AddRenderingQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 214 · prototype

```
void URenderGridQueue::AddRenderingQueue(URenderGridQueue * Queue)
```

[Разбор связанной реализации](symbols-0320.md#sym-319736)

Комментарий исходника

```
Adds the given queue. Will automatically start rendering it if it's the only one currently.
```

<a id="sym-320092"></a>

## URenderGridQueue::DoNextRenderingQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 217 · prototype

```
void URenderGridQueue::DoNextRenderingQueue()
```

[Разбор связанной реализации](symbols-0320.md#sym-319737)

Комментарий исходника

```
Starts the next rendering queue, if there is one. Nothing will happen until the next tick.
```

<a id="sym-320093"></a>

## URenderGridQueue::Tick

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 231 · prototype

```
void URenderGridQueue::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319738)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-320094"></a>

## URenderGridQueue::GetTickableTickType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 232 · function

```
ETickableTickType URenderGridQueue::GetTickableTickType() const
```

AST · строки 232–232

```
232 Возвращает ETickableTickType::Always
```

<a id="sym-320095"></a>

## URenderGridQueue::IsTickableWhenPaused

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 233 · function

```
bool URenderGridQueue::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–233

```
233 Возвращает true
```

<a id="sym-320096"></a>

## URenderGridQueue::IsTickableInEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 234 · function

```
bool URenderGridQueue::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–234

```
234 Возвращает true
```

<a id="sym-320097"></a>

## URenderGridQueue::GetStatId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 235 · function

```
TStatId URenderGridQueue::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRenderGridQueue, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRenderGridQueue, STATGROUP_Tickables)
```

<a id="sym-320098"></a>

## URenderGridQueue::Create

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 243 · prototype

```
URenderGridQueue * URenderGridQueue::Create(const UE::RenderGrid::FRenderGridQueueCreateArgs & Args)
```

[Разбор связанной реализации](symbols-0320.md#sym-319739)

Комментарий исходника

```
Creates a new render queue, it won't be started right away.
```

<a id="sym-320099"></a>

## URenderGridQueue::ToDebugString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 247 · prototype

```
FString URenderGridQueue::ToDebugString() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319740)

Комментарий исходника

```
Obtains a string representation of this object. Shouldn't be used for anything other than logging/debugging.
```

<a id="sym-320100"></a>

## URenderGridQueue::ToDebugJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 250 · prototype

```
TSharedPtr<FJsonValue> URenderGridQueue::ToDebugJson() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319741)

Комментарий исходника

```
Obtains a JSON representation of this object. Shouldn't be used for anything other than logging/debugging.
```

<a id="sym-320101"></a>

## URenderGridQueue::Execute

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 253 · prototype

```
void URenderGridQueue::Execute()
```

[Разбор связанной реализации](symbols-0320.md#sym-319742)

Комментарий исходника

```
Starts this render queue.
```

<a id="sym-320102"></a>

## URenderGridQueue::GetGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 258 · function

```
FGuid URenderGridQueue::GetGuid() const
```

AST · строки 258–258

```
258 Возвращает Guid
```

<a id="sym-320103"></a>

## URenderGridQueue::GenerateNewGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 262 · function

```
void URenderGridQueue::GenerateNewGuid()
```

AST · строки 262–262

```
262 Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-320104"></a>

## URenderGridQueue::AddJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 266 · prototype

```
void URenderGridQueue::AddJob(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319743)

Комментарий исходника

```
Queues the given job.
```

<a id="sym-320105"></a>

## URenderGridQueue::Pause

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 270 · prototype

```
void URenderGridQueue::Pause()
```

[Разбор связанной реализации](symbols-0320.md#sym-319744)

Комментарий исходника

```
Pauses the queue.
```

<a id="sym-320106"></a>

## URenderGridQueue::Resume

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 274 · prototype

```
void URenderGridQueue::Resume()
```

[Разбор связанной реализации](symbols-0320.md#sym-319745)

Комментарий исходника

```
Resumes the queue.
```

<a id="sym-320107"></a>

## URenderGridQueue::Cancel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 278 · prototype

```
void URenderGridQueue::Cancel()
```

[Разбор связанной реализации](symbols-0320.md#sym-319746)

Комментарий исходника

```
Cancels the current and the remaining queued jobs. Relies on the internal movie pipeline implementation of job canceling on whether this will stop the current render grid job from rendering or not. Will always prevent new render grid jobs from rendering.
```

<a id="sym-320108"></a>

## URenderGridQueue::IsStarted

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 282 · function

```
bool URenderGridQueue::IsStarted() const
```

AST · строки 282–282

```
282 Возвращает bStarted
```

<a id="sym-320109"></a>

## URenderGridQueue::IsPaused

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 286 · function

```
bool URenderGridQueue::IsPaused() const
```

AST · строки 286–286

```
286 Возвращает (bPaused && !bCanceled && !bFinished)
```

<a id="sym-320110"></a>

## URenderGridQueue::IsCanceled

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 290 · function

```
bool URenderGridQueue::IsCanceled() const
```

AST · строки 290–290

```
290 Возвращает bCanceled
```

<a id="sym-320111"></a>

## URenderGridQueue::IsFinished

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 294 · function

```
bool URenderGridQueue::IsFinished() const
```

AST · строки 294–294

```
294 Возвращает bFinished
```

<a id="sym-320112"></a>

## URenderGridQueue::IsCurrentlyRendering

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 298 · function

```
bool URenderGridQueue::IsCurrentlyRendering() const
```

AST · строки 298–298

```
298 Возвращает (GetCurrentlyRenderingQueue() == this)
```

<a id="sym-320113"></a>

## URenderGridQueue::GetRenderGrid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 302 · function

```
URenderGrid * URenderGridQueue::GetRenderGrid() const
```

AST · строки 302–302

```
302 Возвращает RenderGrid
```

<a id="sym-320114"></a>

## URenderGridQueue::GetCurrentlyRenderingJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 306 · prototype

```
URenderGridJob * URenderGridQueue::GetCurrentlyRenderingJob() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319747)

Комментарий исходника

```
Retrieves the currently rendering render grid job, can return NULL.
```

<a id="sym-320115"></a>

## URenderGridQueue::GetJobStatus

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 310 · prototype

```
FString URenderGridQueue::GetJobStatus(URenderGridJob * Job) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319748)

Комментарий исходника

```
Retrieves the rendering status of the given render grid job. Will return an empty string if this job wasn't found in this queue.
```

<a id="sym-320116"></a>

## URenderGridQueue::GetJobStatusPercentage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 314 · prototype

```
float URenderGridQueue::GetJobStatusPercentage(URenderGridJob * Job) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319749)

Комментарий исходника

```
Returns the percentage of the rendering status of the given render grid job. Will return 0 if this job wasn't found in this queue.
```

<a id="sym-320117"></a>

## URenderGridQueue::GetJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 318 · prototype

```
TArray<URenderGridJob * > URenderGridQueue::GetJobs() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319750)

Комментарий исходника

```
Returns all the jobs that have been and will be rendered.
```

<a id="sym-320118"></a>

## URenderGridQueue::GetJobsCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 322 · prototype

```
int32 URenderGridQueue::GetJobsCount() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319751)

Комментарий исходника

```
Returns the number of jobs that have been and will be rendered.
```

<a id="sym-320119"></a>

## URenderGridQueue::GetJobsRemainingCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 326 · prototype

```
int32 URenderGridQueue::GetJobsRemainingCount() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319752)

Комментарий исходника

```
Returns the number of jobs that are still left to render, includes the job that is currently rendering.
```

<a id="sym-320120"></a>

## URenderGridQueue::GetJobsCompletedCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 330 · prototype

```
int32 URenderGridQueue::GetJobsCompletedCount() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319753)

Комментарий исходника

```
Returns the number of jobs that have finished rendering. Basically just returns [Get Jobs Count] minus [Get Jobs Remaining Count].
```

<a id="sym-320121"></a>

## URenderGridQueue::GetStatus

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 334 · prototype

```
FString URenderGridQueue::GetStatus() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319754)

Комментарий исходника

```
Returns the status of the rendering process.
```

<a id="sym-320122"></a>

## URenderGridQueue::GetStatusPercentage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 338 · prototype

```
float URenderGridQueue::GetStatusPercentage() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319755)

Комментарий исходника

```
Returns the percentage of jobs finished, this includes the progression of the job that is currently rendering.
```

<a id="sym-320123"></a>

## URenderGridQueue::OnStart

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 341 · prototype

```
void URenderGridQueue::OnStart()
```

[Разбор связанной реализации](symbols-0320.md#sym-319756)

<a id="sym-320124"></a>

## URenderGridQueue::OnProcessJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 342 · prototype

```
void URenderGridQueue::OnProcessJob(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319760)

<a id="sym-320125"></a>

## URenderGridQueue::OnFinish

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 343 · prototype

```
void URenderGridQueue::OnFinish()
```

[Разбор связанной реализации](symbols-0320.md#sym-319769)

<a id="sym-320126"></a>

## URenderGridQueue::OnExecuteStarted

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 402 · function

```
UE::RenderGrid::FOnRenderGridQueueStarted & URenderGridQueue::OnExecuteStarted()
```

Границы Ctags · строки 402–402

```
402 Возвращает OnExecuteStartedDelegate
```

<a id="sym-320127"></a>

## URenderGridQueue::OnExecuteFinished

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGridQueue.h, строка 405 · function

```
UE::RenderGrid::FOnRenderGridQueueFinished & URenderGridQueue::OnExecuteFinished()
```

Границы Ctags · строки 405–405

```
405 Возвращает OnExecuteFinishedDelegate
```

<a id="sym-320128"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGridLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogRenderGrid,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-320129"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Frames

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 19 · function

```
FRenderGridGenericExecutionQueueDelay UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Frames(const int64 Frames)
```

Возвращает результат FRenderGridGenericExecutionQueueDelay с аргументами Frames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FRenderGridGenericExecutionQueueDelay(Frames)
```

<a id="sym-320130"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Seconds

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 20 · function

```
FRenderGridGenericExecutionQueueDelay UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Seconds(const double Seconds)
```

Возвращает результат FRenderGridGenericExecutionQueueDelay с аргументами Seconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FRenderGridGenericExecutionQueueDelay(Seconds)
```

<a id="sym-320131"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FramesOrSeconds

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 21 · function

```
FRenderGridGenericExecutionQueueDelay UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FramesOrSeconds(const int64 Frames,const double Seconds)
```

Возвращает результат FRenderGridGenericExecutionQueueDelay с аргументами Frames, Seconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FRenderGridGenericExecutionQueueDelay(Frames, Seconds)
```

<a id="sym-320132"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 24 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay(TYPE_OF_NULLPTR)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-320133"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 28 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-320134"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 31 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay(const int64 Frames)
```

AST · строки 31–33

```
32 Инициализирует — : MinimumFrames(Frames)
33 Пустое тело функции.
```

<a id="sym-320135"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 35 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay(const double Seconds)
```

AST · строки 35–37

```
36 Инициализирует — : MinimumSeconds(Seconds)
37 Пустое тело функции.
```

<a id="sym-320136"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 39 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::FRenderGridGenericExecutionQueueDelay(const int64 Frames,const double Seconds)
```

AST · строки 39–42

```
40 Инициализирует — : MinimumFrames(Frames) , MinimumSeconds(Seconds)
42 Пустое тело функции.
```

<a id="sym-320137"></a>

## UE::RenderGrid::Private::DECLARE_DELEGATE

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 51 · prototype

```
UE::RenderGrid::Private::DECLARE_DELEGATE(FRenderGridGenericExecutionQueueAction)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FRenderGridGenericExecutionQueueAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-320138"></a>

## UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 54 · prototype

```
UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal(FRenderGridGenericExecutionQueueDelay,FRenderGridGenericExecutionQueueActionReturningDelay)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FRenderGridGenericExecutionQueueDelay,FRenderGridGenericExecutionQueueActionReturningDelay). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-320139"></a>

## UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 57 · prototype

```
UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal(TSharedFuture<void>,FRenderGridGenericExecutionQueueActionReturningDelayFuture)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedFuture<void>,FRenderGridGenericExecutionQueueActionReturningDelayFuture). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-320140"></a>

## UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 60 · prototype

```
UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal(TSharedFuture<FRenderGridGenericExecutionQueueDelay>,FRenderGridGenericExecutionQueueActionReturningDelayFutureReturningDelay)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedFuture<FRenderGridGenericExecutionQueueDelay>,FRenderGridGenericExecutionQueueActionReturningDelayFutureReturningDelay). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-320141"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 68 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry(const FRenderGridGenericExecutionQueueAction & Action)
```

AST · строки 68–70

```
69 Инициализирует — : ActionRegular(Action)
70 Пустое тело функции.
```

<a id="sym-320142"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 72 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry(const FRenderGridGenericExecutionQueueActionReturningDelay & Action)
```

AST · строки 72–74

```
73 Инициализирует — : ActionReturningDelay(Action)
74 Пустое тело функции.
```

<a id="sym-320143"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 76 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry(const FRenderGridGenericExecutionQueueActionReturningDelayFuture & Action)
```

AST · строки 76–78

```
77 Инициализирует — : ActionReturningDelayFuture(Action)
78 Пустое тело функции.
```

<a id="sym-320144"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 80 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueEntry::FRenderGridGenericExecutionQueueEntry(const FRenderGridGenericExecutionQueueActionReturningDelayFutureReturningDelay & Action)
```

AST · строки 80–82

```
81 Инициализирует — : ActionReturningDelayFutureReturningDelay(Action)
82 Пустое тело функции.
```

<a id="sym-320145"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Tick

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 99 · prototype

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319791)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-320146"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::GetTickableTickType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 100 · function

```
ETickableTickType UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::GetTickableTickType() const
```

AST · строки 100–100

```
100 Возвращает ETickableTickType::Always
```

<a id="sym-320147"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::IsTickableWhenPaused

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 101 · function

```
bool UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-320148"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::IsTickableInEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 102 · function

```
bool UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-320149"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::GetStatId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 103 · function

```
TStatId UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRenderGridGenericExecutionQueue, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRenderGridGenericExecutionQueue, STATGROUP_Tickables)
```

<a id="sym-320150"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Add

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 111 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Add(const FRenderGridGenericExecutionQueueEntry & Entry)
```

Передаёт управление QueuedEntries.AddTail с аргументами Entry. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает QueuedEntries.AddTail(Entry)
```

<a id="sym-320151"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Delay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 114 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Delay(const FRenderGridGenericExecutionQueueDelay & Delay)
```

AST · строки 114–114

```
114 Вызывает Add(FRenderGridGenericExecutionQueueActionReturningDelay::CreateLambda([Delay]() -> FRenderGridGenericExecutionQueueDelay { return Delay; }))
```

<a id="sym-320152"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Delay::__anon2de94bbd0102

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 114 · function

```
FRenderGridGenericExecutionQueueDelay UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Delay::__anon2de94bbd0102()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [Delay]
114 Возвращает Delay
```

<a id="sym-320153"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::DelayFrames

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 117 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::DelayFrames(const int64 Frames)
```

AST · строки 117–117

```
117 Вызывает Delay(FRenderGridGenericExecutionQueueDelay::Frames(Frames))
```

<a id="sym-320154"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::DelaySeconds

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 120 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::DelaySeconds(const double Seconds)
```

AST · строки 120–120

```
120 Вызывает Delay(FRenderGridGenericExecutionQueueDelay::Seconds(Seconds))
```

<a id="sym-320155"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::DelayFramesOrSeconds

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 123 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::DelayFramesOrSeconds(const int64 Frames,const double Seconds)
```

AST · строки 123–123

```
123 Вызывает Delay(FRenderGridGenericExecutionQueueDelay::FramesOrSeconds(Frames, Seconds))
```

<a id="sym-320156"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Start

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 126 · prototype

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Start()
```

[Разбор связанной реализации](symbols-0320.md#sym-319792)

Комментарий исходника

```
Starts the execution of this queue.
```

<a id="sym-320157"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Stop

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 129 · prototype

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Stop()
```

[Разбор связанной реализации](symbols-0320.md#sym-319793)

Комментарий исходника

```
Stops (pauses) the execution of this queue, this can be resumed by calling the Start function again. Currently queued up delays will continue to run/expire.
```

<a id="sym-320158"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::IsRunning

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 132 · function

```
bool UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::IsRunning()
```

AST · строки 132–132

```
132 Возвращает bRunning
```

<a id="sym-320159"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNext

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 136 · prototype

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNext()
```

[Разбор связанной реализации](symbols-0320.md#sym-319794)

Комментарий исходника

```
Executes the next delay (if there are any), otherwise it executes the next entry (action).
```

<a id="sym-320160"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 139 · prototype

```
bool UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextDelay()
```

[Разбор связанной реализации](symbols-0320.md#sym-319795)

Комментарий исходника

```
Executes the next delay, returns true if it found any, returns false if there were no queued up delays.
```

<a id="sym-320161"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextEntry

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 142 · prototype

```
bool UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextEntry()
```

[Разбор связанной реализации](symbols-0320.md#sym-319796)

Комментарий исходника

```
Executes the next entry (action), returns true if it found and executed an entry, returns false if there were no queued up entries.
```

<a id="sym-320162"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::QueueDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridGenericExecutionQueue.h, строка 145 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::QueueDelay(const FRenderGridGenericExecutionQueueDelay & Delay)
```

Передаёт управление QueuedDelays.AddTail с аргументами Delay. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает QueuedDelays.AddTail(Delay)
```

<a id="sym-320163"></a>

## URenderGridRemoteControlUtils::ParseJsonAsByte

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 19 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsByte(const FString & Json,const uint8 DefaultValue,bool & bSuccess,uint8 & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319803)

<a id="sym-320164"></a>

## URenderGridRemoteControlUtils::ParseJsonAsInt32

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 22 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsInt32(const FString & Json,const int32 DefaultValue,bool & bSuccess,int32 & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319804)

<a id="sym-320165"></a>

## URenderGridRemoteControlUtils::ParseJsonAsInt64

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 25 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsInt64(const FString & Json,const int64 DefaultValue,bool & bSuccess,int64 & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319805)

<a id="sym-320166"></a>

## URenderGridRemoteControlUtils::ParseJsonAsFloat

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 28 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsFloat(const FString & Json,const double DefaultValue,bool & bSuccess,double & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319806)

<a id="sym-320167"></a>

## URenderGridRemoteControlUtils::ParseJsonAsBoolean

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 31 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsBoolean(const FString & Json,bool DefaultValue,bool & bSuccess,bool & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319807)

<a id="sym-320168"></a>

## URenderGridRemoteControlUtils::ParseJsonAsString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 34 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsString(const FString & Json,const FString & DefaultValue,bool & bSuccess,FString & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319808)

<a id="sym-320169"></a>

## URenderGridRemoteControlUtils::ParseJsonAsName

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 37 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsName(const FString & Json,const FName & DefaultValue,bool & bSuccess,FName & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319809)

<a id="sym-320170"></a>

## URenderGridRemoteControlUtils::ParseJsonAsText

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 40 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsText(const FString & Json,const FText & DefaultValue,bool & bSuccess,FText & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319810)

<a id="sym-320171"></a>

## URenderGridRemoteControlUtils::ParseJsonAsObjectReference

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 43 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsObjectReference(const FString & Json,UObject * DefaultValue,bool & bSuccess,UObject * & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319811)

<a id="sym-320172"></a>

## URenderGridRemoteControlUtils::ParseJsonAsClassReference

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 46 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsClassReference(const FString & Json,UClass * DefaultValue,bool & bSuccess,UClass * & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319812)

<a id="sym-320173"></a>

## URenderGridRemoteControlUtils::ParseJsonAsStruct

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 49 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsStruct(const FString & Json,const FInstancedStruct & DefaultValue,bool & bSuccess,FInstancedStruct & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319813)

<a id="sym-320174"></a>

## URenderGridRemoteControlUtils::ParseJsonAsVector

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 52 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsVector(const FString & Json,const FVector & DefaultValue,bool & bSuccess,FVector & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319814)

<a id="sym-320175"></a>

## URenderGridRemoteControlUtils::ParseJsonAsRotator

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 55 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsRotator(const FString & Json,const FRotator & DefaultValue,bool & bSuccess,FRotator & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319815)

<a id="sym-320176"></a>

## URenderGridRemoteControlUtils::ParseJsonAsTransform

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 58 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsTransform(const FString & Json,const FTransform & DefaultValue,bool & bSuccess,FTransform & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319816)

<a id="sym-320177"></a>

## URenderGridRemoteControlUtils::ParseJsonAsColor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 61 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsColor(const FString & Json,const FColor & DefaultValue,bool & bSuccess,FColor & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319817)

<a id="sym-320178"></a>

## URenderGridRemoteControlUtils::ParseJsonAsLinearColor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 64 · prototype

```
void URenderGridRemoteControlUtils::ParseJsonAsLinearColor(const FString & Json,const FLinearColor & DefaultValue,bool & bSuccess,FLinearColor & Value)
```

[Разбор связанной реализации](symbols-0320.md#sym-319818)

<a id="sym-320179"></a>

## URenderGridRemoteControlUtils::ByteToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 68 · prototype

```
void URenderGridRemoteControlUtils::ByteToJson(uint8 Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319822)

<a id="sym-320180"></a>

## URenderGridRemoteControlUtils::Int32ToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 71 · prototype

```
void URenderGridRemoteControlUtils::Int32ToJson(int32 Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319823)

<a id="sym-320181"></a>

## URenderGridRemoteControlUtils::Int64ToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 74 · prototype

```
void URenderGridRemoteControlUtils::Int64ToJson(int64 Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319824)

<a id="sym-320182"></a>

## URenderGridRemoteControlUtils::FloatToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 77 · prototype

```
void URenderGridRemoteControlUtils::FloatToJson(double Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319825)

<a id="sym-320183"></a>

## URenderGridRemoteControlUtils::BooleanToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 80 · prototype

```
void URenderGridRemoteControlUtils::BooleanToJson(bool Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319826)

<a id="sym-320184"></a>

## URenderGridRemoteControlUtils::StringToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 83 · prototype

```
void URenderGridRemoteControlUtils::StringToJson(const FString & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319827)

<a id="sym-320185"></a>

## URenderGridRemoteControlUtils::NameToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 86 · prototype

```
void URenderGridRemoteControlUtils::NameToJson(const FName & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319828)

<a id="sym-320186"></a>

## URenderGridRemoteControlUtils::TextToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 89 · prototype

```
void URenderGridRemoteControlUtils::TextToJson(const FText & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319829)

<a id="sym-320187"></a>

## URenderGridRemoteControlUtils::ObjectReferenceToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 92 · prototype

```
void URenderGridRemoteControlUtils::ObjectReferenceToJson(UObject * Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319830)

<a id="sym-320188"></a>

## URenderGridRemoteControlUtils::ClassReferenceToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 95 · prototype

```
void URenderGridRemoteControlUtils::ClassReferenceToJson(UClass * Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319831)

<a id="sym-320189"></a>

## URenderGridRemoteControlUtils::StructToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 98 · prototype

```
void URenderGridRemoteControlUtils::StructToJson(const FInstancedStruct & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319832)

<a id="sym-320190"></a>

## URenderGridRemoteControlUtils::VectorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 101 · prototype

```
void URenderGridRemoteControlUtils::VectorToJson(const FVector & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319833)

<a id="sym-320191"></a>

## URenderGridRemoteControlUtils::RotatorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 104 · prototype

```
void URenderGridRemoteControlUtils::RotatorToJson(const FRotator & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319834)

<a id="sym-320192"></a>

## URenderGridRemoteControlUtils::TransformToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 107 · prototype

```
void URenderGridRemoteControlUtils::TransformToJson(const FTransform & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319835)

<a id="sym-320193"></a>

## URenderGridRemoteControlUtils::ColorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 110 · prototype

```
void URenderGridRemoteControlUtils::ColorToJson(const FColor & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319836)

<a id="sym-320194"></a>

## URenderGridRemoteControlUtils::LinearColorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridRemoteControlUtils.h, строка 113 · prototype

```
void URenderGridRemoteControlUtils::LinearColorToJson(const FLinearColor & Value,FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319837)

<a id="sym-320195"></a>

## UE::RenderGrid::Private::FRenderGridUtils::IsImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 65 · prototype

```
bool UE::RenderGrid::Private::FRenderGridUtils::IsImage(const FString & ImagePath)
```

[Разбор связанной реализации](symbols-0320.md#sym-319838)

Комментарий исходника

```
Returns true if the given file is likely a valid image.
```

<a id="sym-320196"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 74 · prototype

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::GetImage(const FString & ImagePath,UTexture2D * Texture2D,bool & bOutReusedGivenTexture2D)
```

[Разбор связанной реализации](symbols-0320.md#sym-319839)

Комментарий исходника

```
Loads an image from the disk, tries to automatically figure out the correct image format.

Returns NULL if it fails.

Will re-use the given Texture2D if possible, bOutReusedGivenTexture2D will be true if it was possible.
```

<a id="sym-320197"></a>

## UE::RenderGrid::Private::FRenderGridUtils::BytesToImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 82 · prototype

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::BytesToImage(const TArray<uint8> & ByteArray,const EImageFormat ImageFormat)
```

[Разбор связанной реализации](symbols-0320.md#sym-319840)

Комментарий исходника

```
Converts bytes into a texture.

Returns NULL if it fails.
```

<a id="sym-320198"></a>

## UE::RenderGrid::Private::FRenderGridUtils::BytesToExistingImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 91 · prototype

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::BytesToExistingImage(const TArray<uint8> & ByteArray,const EImageFormat ImageFormat,UTexture2D * Texture2D,bool & bOutReusedGivenTexture2D)
```

[Разбор связанной реализации](symbols-0320.md#sym-319841)

Комментарий исходника

```
Converts bytes into an texture.

Returns NULL if it fails.

Will re-use the given Texture2D if possible, bOutReusedGivenTexture2D will be true if it was possible.
```

<a id="sym-320199"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DataToTexture2D

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 98 · prototype

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::DataToTexture2D(int32 Width,int32 Height,const void * Src,SIZE_T Count)
```

[Разбор связанной реализации](symbols-0320.md#sym-319842)

Комментарий исходника

```
Converts texture data into a texture.

Returns NULL if it fails.
```

<a id="sym-320200"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DataToExistingTexture2D

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 107 · prototype

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::DataToExistingTexture2D(int32 Width,int32 Height,const void * Src,SIZE_T Count,UTexture2D * Texture2D,bool & bOutReusedGivenTexture2D)
```

[Разбор связанной реализации](symbols-0320.md#sym-319843)

Комментарий исходника

```
Converts texture data into an texture.

Returns NULL if it fails.

Will re-use the given Texture2D if possible, bOutReusedGivenTexture2D will be true if it was possible.
```

<a id="sym-320201"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetFiles

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 113 · prototype

```
TArray<FString> UE::RenderGrid::Private::FRenderGridUtils::GetFiles(const FString & Directory,const bool bRecursive=false)
```

[Разбор связанной реализации](symbols-0320.md#sym-319844)

Комментарий исходника

```
Returns the paths of the files that exist in the given directory path.
```

<a id="sym-320202"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetFileData

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 120 · prototype

```
TArray<uint8> UE::RenderGrid::Private::FRenderGridUtils::GetFileData(const FString & File)
```

[Разбор связанной реализации](symbols-0320.md#sym-319846)

Комментарий исходника

```
Returns the data of the file, returns an empty byte array if the file doesn't exist.

Note: Can only open files of 2GB and smaller, will return an empty byte array if it is bigger than 2GB.
```

<a id="sym-320203"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DeleteDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 126 · prototype

```
void UE::RenderGrid::Private::FRenderGridUtils::DeleteDirectory(const FString & Directory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319847)

Комментарий исходника

```
Deletes all files and directories in the given directory, including the given directory.
```

<a id="sym-320204"></a>

## UE::RenderGrid::Private::FRenderGridUtils::EmptyDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 131 · prototype

```
void UE::RenderGrid::Private::FRenderGridUtils::EmptyDirectory(const FString & Directory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319848)

Комментарий исходника

```
Deletes all files and directories in the given directory, won't delete the given directory.
```

<a id="sym-320205"></a>

## UE::RenderGrid::Private::FRenderGridUtils::NormalizeOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 137 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::NormalizeOutputDirectory(const FString & OutputDirectory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319850)

Комментарий исходника

```
Returns a normalized directory path.
```

<a id="sym-320206"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrReturnEmptyString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 143 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrReturnEmptyString(const FString & JobId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319851)

Комментарий исходника

```
Returns a job ID with all invalid characters removed from it. Returns an empty string if it contains no valid characters.
```

<a id="sym-320207"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 148 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobId(const FString & JobId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319852)

Комментарий исходника

```
Returns a job ID with all invalid characters removed from it. Returns string "0" if it contains no valid characters.
```

<a id="sym-320208"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrGenerateUniqueId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 154 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrGenerateUniqueId(URenderGrid * Grid,const FString & JobId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319853)

Комментарий исходника

```
Returns a job ID with all invalid characters removed from it. Returns a newly generated unique ID if it contains no valid characters.
The generated string is only unique relative to the job IDs that currently exist in the given RenderGrid.
```

<a id="sym-320209"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobName

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 159 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobName(const FString & JobName)
```

[Разбор связанной реализации](symbols-0320.md#sym-319854)

Комментарий исходника

```
Returns a job name with all invalid characters removed from it. Returns an empty string if it contains no valid characters.
```

<a id="sym-320210"></a>

## UE::RenderGrid::Private::FRenderGridUtils::NormalizeJobOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 164 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::NormalizeJobOutputDirectory(const FString & NewOutputDirectory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319855)

Комментарий исходника

```
Returns a job output directory that's converted to a full path (if it's currently relative) and that also has the project directory path replaced by "{project_dir}" (if the given path contains that string).
```

<a id="sym-320211"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 169 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory(const FString & NormalizedOutputDirectory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319856)

Комментарий исходника

```
Returns a job output directory that's a usable valid filesystem path. Replaces string "{project_dir}" by the project directory.
```

<a id="sym-320212"></a>

## UE::RenderGrid::Private::FRenderGridUtils::ToJsonString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 175 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(const TSharedPtr<FJsonValue> & Value,const bool PrettyPrint=false)
```

[Разбор связанной реализации](symbols-0320.md#sym-319857)

Комментарий исходника

```
Converts the given FJsonValue to a string.
```

<a id="sym-320213"></a>

## UE::RenderGrid::Private::FRenderGridUtils::ParseJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 180 · prototype

```
TSharedPtr<FJsonValue> UE::RenderGrid::Private::FRenderGridUtils::ParseJson(const FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319858)

Комментарий исходника

```
Parses the given JSON string and returns the FJsonValue. Will return an invalid pointer if the given JSON couldn't be parsed.
```

<a id="sym-320214"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueJsonFromBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 186 · prototype

```
FString UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueJsonFromBytes(const TArray<uint8> & ValueBytes,const bool PrettyPrint=false)
```

[Разбор связанной реализации](symbols-0320.md#sym-319859)

Комментарий исходника

```
Converts the low-level FProperty binary data to a clean JSON string.
```

<a id="sym-320215"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueBytesFromJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 191 · prototype

```
TArray<uint8> UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueBytesFromJson(const TArray<uint8> & OldValueBytes,const FString & NewValueJson)
```

[Разбор связанной реализации](symbols-0320.md#sym-319860)

Комментарий исходника

```
Converts a clean JSON string to low-level FProperty binary data.
```

<a id="sym-320216"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DisableFpsLimit

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 197 · prototype

```
FRenderGridPreviousEngineFpsSettings UE::RenderGrid::Private::FRenderGridUtils::DisableFpsLimit()
```

[Разбор связанной реализации](symbols-0320.md#sym-319861)

Комментарий исходника

```
Disables the current FPS limiting, returns the previous settings which allow you to revert back to the previous state.
```

<a id="sym-320217"></a>

## UE::RenderGrid::Private::FRenderGridUtils::RestoreFpsLimit

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Utils/RenderGridUtils.h, строка 202 · prototype

```
void UE::RenderGrid::Private::FRenderGridUtils::RestoreFpsLimit(const FRenderGridPreviousEngineFpsSettings & Settings)
```

[Разбор связанной реализации](symbols-0320.md#sym-319862)

Комментарий исходника

```
Reverts back to the previous (given) state.
```

<a id="sym-320218"></a>

## URenderGridBlueprint::URenderGridBlueprint

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 12 · function

```
URenderGridBlueprint::URenderGridBlueprint()
```

AST · строки 12–16

```
14 Записывает в RenderGrid значение CreateDefaultSubobject<URenderGrid>("RenderGrid")
15 Вызывает RenderGrid->SetFlags(RF_DefaultSubObject | RF_Transactional)
```

<a id="sym-320219"></a>

## URenderGridBlueprint::GetBlueprintClass

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 18 · function

```
UClass * URenderGridBlueprint::GetBlueprintClass() const
```

Возвращает результат URenderGridBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает URenderGridBlueprintGeneratedClass::StaticClass()
```

<a id="sym-320220"></a>

## URenderGridBlueprint::PostLoad

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 23 · function

```
void URenderGridBlueprint::PostLoad()
```

AST · строки 23–65

```
25 Вызывает Super::PostLoad()
27 Вызывает PropagateAllPropertiesToInstances()
29 Если (UbergraphPages.IsEmpty() || ((UbergraphPages.Num() == 1) && UbergraphPages[0]->Nodes.IsEmpty()))
31   Если (!UbergraphPages.IsEmpty())
33     Перебор — for (const TObjectPtr<UEdGraph>& Graph : UbergraphPages)
35       Вызывает Graph->MarkAsGarbage()
36       Вызывает Graph->Rename(nullptr, GetTransientPackage())
38     Вызывает UbergraphPages.Empty()
41   Объявляет — UEdGraph* NewGraph = FBlueprintEditorUtils::CreateNewGraph(this, UEdGraphSchema_K2::GN_EventGraph, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
42   Записывает в NewGraph->bAllowDeletion значение false
45   Объявляет — int32 i = 0;
46   Перебор — for (const FString& Event : URenderGrid::GetBlueprintImplementableEvents())
48     Объявляет — int32 InOutNodePosY = (i * 256) - 48;
49     Вызывает FKismetEditorUtilities::AddDefaultEventNode(this, NewGraph, FName(Event), URenderGrid::StaticClass(), InOutNodePosY)
50     Операция — i++
54   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(this)
55   Вызывает FBlueprintEditorUtils::AddUbergraphPage(this, NewGraph)
56   Вызывает LastEditedDocuments.AddUnique(NewGraph)
58   Вызывает FKismetEditorUtilities::CompileBlueprint(this, EBlueprintCompileOptions::SkipGarbageCollection)
61 Вызывает OnChanged().RemoveAll(this)
62 Вызывает OnChanged().AddUObject(this, &URenderGridBlueprint::OnPostVariablesChange)
64 Вызывает OnPostVariablesChange(this)
```

<a id="sym-320221"></a>

## URenderGridBlueprint::RunOnInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 67 · function

```
void URenderGridBlueprint::RunOnInstances(const FRenderGridBlueprintRunOnInstancesCallback & Callback)
```

AST · строки 67–86

```
69 Если (UClass* MyRenderGridClass = GeneratedClass; IsValid(MyRenderGridClass))
71   Если (URenderGrid* DefaultObject = Cast<URenderGrid>(MyRenderGridClass->GetDefaultObject(true)); IsValid(DefaultObject))
73     Вызывает Callback.ExecuteIfBound(DefaultObject)
75     Объявляет — TArray<UObject*> ArchetypeInstances;
76     Вызывает DefaultObject->GetArchetypeInstances(ArchetypeInstances)
77     Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
79       Если (URenderGrid* InstanceGrid = Cast<URenderGrid>(ArchetypeInstance); IsValid(InstanceGrid))
81         Вызывает Callback.ExecuteIfBound(InstanceGrid)
```

<a id="sym-320222"></a>

## URenderGridBlueprint::Load

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 88 · function

```
void URenderGridBlueprint::Load()
```

AST · строки 88–94

```
90 Перебор — for (URenderGridJob* Job : RenderGrid->GetRenderGridJobsRef())
92   Вызывает Job->Rename(nullptr, RenderGrid)
```

<a id="sym-320223"></a>

## URenderGridBlueprint::Save

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 96 · function

```
void URenderGridBlueprint::Save()
```

AST · строки 96–108

```
98 Если (UClass* MyRenderGridClass = GeneratedClass; IsValid(MyRenderGridClass))
100   Если (URenderGrid* DefaultObject = Cast<URenderGrid>(MyRenderGridClass->GetDefaultObject(true)); IsValid(DefaultObject))
102     Перебор — for (URenderGridJob* Job : DefaultObject->GetRenderGridJobsRef())
104       Вызывает Job->Rename(nullptr, DefaultObject)
```

<a id="sym-320224"></a>

## URenderGridBlueprint::PropagateJobsToInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 110 · function

```
void URenderGridBlueprint::PropagateJobsToInstances()
```

AST · строки 110–116

```
112 Вызывает RunOnInstances(FRenderGridBlueprintRunOnInstancesCallback::CreateLambda([this](URenderGrid* Instance) { Instance->CopyJobs(RenderGrid); }))
```

<a id="sym-320225"></a>

## URenderGridBlueprint::PropagateJobsToInstances::__anon0bb074b00102

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 113 · function

```
URenderGridBlueprint::PropagateJobsToInstances::__anon0bb074b00102(URenderGrid* Instance)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Вызывает Instance->CopyJobs(RenderGrid)
```

<a id="sym-320226"></a>

## URenderGridBlueprint::PropagateAllPropertiesExceptJobsToInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 118 · function

```
void URenderGridBlueprint::PropagateAllPropertiesExceptJobsToInstances()
```

AST · строки 118–129

```
120 Объявляет — URenderGrid* CDO = GetRenderGridClassDefaultObject();
121 Вызывает RunOnInstances(FRenderGridBlueprintRunOnInstancesCallback::CreateLambda([this, CDO](URenderGrid* Instance) { Instance->CopyAllPropertiesExceptJobs(RenderGrid); if (IsValid(CDO)) { Instance->CopyAllUserVariables(CDO); } }))
```

<a id="sym-320227"></a>

## URenderGridBlueprint::PropagateAllPropertiesExceptJobsToInstances::__anon0bb074b00202

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 122 · function

```
URenderGridBlueprint::PropagateAllPropertiesExceptJobsToInstances::__anon0bb074b00202(URenderGrid* Instance)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [this, CDO]
123 Вызывает Instance->CopyAllPropertiesExceptJobs(RenderGrid)
124 Если (IsValid(CDO))
126   Вызывает Instance->CopyAllUserVariables(CDO)
```

<a id="sym-320228"></a>

## URenderGridBlueprint::PropagateAllPropertiesToInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 131 · function

```
void URenderGridBlueprint::PropagateAllPropertiesToInstances()
```

AST · строки 131–142

```
133 Объявляет — URenderGrid* CDO = GetRenderGridClassDefaultObject();
134 Вызывает RunOnInstances(FRenderGridBlueprintRunOnInstancesCallback::CreateLambda([this, CDO](URenderGrid* Instance) { Instance->CopyAllProperties(RenderGrid); if (IsValid(CDO)) { Instance->CopyAllUserVariables(CDO); } }))
```

<a id="sym-320229"></a>

## URenderGridBlueprint::PropagateAllPropertiesToInstances::__anon0bb074b00302

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 135 · function

```
URenderGridBlueprint::PropagateAllPropertiesToInstances::__anon0bb074b00302(URenderGrid* Instance)
```

Лямбда AST · строки 135–141

```
134 Захват лямбды — [this, CDO]
136 Вызывает Instance->CopyAllProperties(RenderGrid)
137 Если (IsValid(CDO))
139   Вызывает Instance->CopyAllUserVariables(CDO)
```

<a id="sym-320230"></a>

## URenderGridBlueprint::PropagateJobsToAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 144 · function

```
void URenderGridBlueprint::PropagateJobsToAsset(URenderGrid * Instance)
```

AST · строки 144–149

```
146 Вызывает check(IsValid(Instance))
148 Вызывает RenderGrid->CopyJobs(Instance)
```

<a id="sym-320231"></a>

## URenderGridBlueprint::PropagateAllPropertiesExceptJobsToAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 151 · function

```
void URenderGridBlueprint::PropagateAllPropertiesExceptJobsToAsset(URenderGrid * Instance)
```

AST · строки 151–160

```
153 Вызывает check(IsValid(Instance))
155 Вызывает RenderGrid->CopyAllPropertiesExceptJobs(Instance)
156 Если (URenderGrid* CDO = GetRenderGridClassDefaultObject(); IsValid(CDO))
158   Вызывает CDO->CopyAllUserVariables(Instance)
```

<a id="sym-320232"></a>

## URenderGridBlueprint::PropagateAllPropertiesToAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 162 · function

```
void URenderGridBlueprint::PropagateAllPropertiesToAsset(URenderGrid * Instance)
```

AST · строки 162–171

```
164 Вызывает check(IsValid(Instance))
166 Вызывает RenderGrid->CopyAllProperties(Instance)
167 Если (URenderGrid* CDO = GetRenderGridClassDefaultObject(); IsValid(CDO))
169   Вызывает CDO->CopyAllUserVariables(Instance)
```

<a id="sym-320233"></a>

## URenderGridBlueprint::GetRenderGridWithBlueprintGraph

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 173 · function

```
URenderGrid * URenderGridBlueprint::GetRenderGridWithBlueprintGraph() const
```

AST · строки 173–184

```
175 Объявляет — URenderGrid* Result = GetRenderGrid();
176 Вызывает const_cast<URenderGridBlueprint*>(this)->RunOnInstances(FRenderGridBlueprintRunOnInstancesCallback::CreateLambda([&Result](URenderGrid* Instance) { if (!IsValid(Result) || Result->HasAnyFlags(RF_ClassDefaultObject | RF_DefaultSubObject)) { Result = Instance; } }))
183 Возвращает Result
```

<a id="sym-320234"></a>

## URenderGridBlueprint::GetRenderGridWithBlueprintGraph::__anon0bb074b00402

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 177 · function

```
URenderGridBlueprint::GetRenderGridWithBlueprintGraph::__anon0bb074b00402(URenderGrid* Instance)
```

Лямбда AST · строки 177–182

```
176 Захват лямбды — [&Result]
178 Если (!IsValid(Result) || Result->HasAnyFlags(RF_ClassDefaultObject | RF_DefaultSubObject))
180   Записывает в Result значение Instance
```

<a id="sym-320235"></a>

## URenderGridBlueprint::GetRenderGridClassDefaultObject

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 186 · function

```
URenderGrid * URenderGridBlueprint::GetRenderGridClassDefaultObject() const
```

AST · строки 186–196

```
188 Если (UClass* MyRenderGridClass = GeneratedClass; IsValid(MyRenderGridClass))
190   Если (URenderGrid* DefaultObject = Cast<URenderGrid>(MyRenderGridClass->GetDefaultObject(true)); IsValid(DefaultObject))
192     Возвращает DefaultObject
195 Возвращает nullptr
```

<a id="sym-320236"></a>

## URenderGridBlueprint::OnPostVariablesChange

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprint.cpp, строка 198 · function

```
void URenderGridBlueprint::OnPostVariablesChange(UBlueprint * InBlueprint)
```

AST · строки 198–226

```
200 Если (InBlueprint != this)
202   Завершает вызов без значения
205 Объявляет — bool bFoundChange = false;
206 Перебор — for (FBPVariableDescription& NewVariable : NewVariables)
208   Объявляет — uint64 PreviousPropertyFlags = NewVariable.PropertyFlags;
209   Записывает в bFoundChange значение bFoundChange || NewVariable.HasMetaData(FBlueprintMetadata::MD_ExposeOnSpawn)
211   Если ((NewVariable.PropertyFlags & CPF_DisableEditOnInstance) == 0)
213     Обновляет NewVariable.PropertyFlags операцией |= с CPF_BlueprintReadOnly
215   Обновляет NewVariable.PropertyFlags операцией &= с ~CPF_ExposeOnSpawn
216   Обновляет NewVariable.PropertyFlags операцией |= с CPF_Transient
217   Вызывает NewVariable.RemoveMetaData(FBlueprintMetadata::MD_ExposeOnSpawn)
219   Записывает в bFoundChange значение bFoundChange || (NewVariable.PropertyFlags != PreviousPropertyFlags)
222 Если (bFoundChange)
224   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(this)
```

<a id="sym-320237"></a>

## UE::RenderGrid::FRenderGridBlueprintCompiler::CanCompile

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprintCompiler.cpp, строка 11 · function

```
bool UE::RenderGrid::FRenderGridBlueprintCompiler::CanCompile(const UBlueprint * Blueprint)
```

Границы Ctags с фрагментами · строки 11–16

```
13 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() return (Blueprint && Blueprint->ParentClass && Blueprint->ParentClass->IsChildOf(URenderGrid::StaticClass()))
```

<a id="sym-320238"></a>

## UE::RenderGrid::FRenderGridBlueprintCompiler::Compile

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/Blueprints/RenderGridBlueprintCompiler.cpp, строка 18 · function

```
void UE::RenderGrid::FRenderGridBlueprintCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

Границы Ctags с фрагментами · строки 18–24

```
20 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
22 Объявляет — FRenderGridBlueprintCompilerContext Compiler(Blueprint, Results, CompileOptions);
23 Вызывает Compiler.Compile()
```

<a id="sym-320239"></a>

## URenderGridDeveloperLibrary::GetAllRenderGridBlueprintAssets

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperLibrary.cpp, строка 11 · function

```
TArray<URenderGridBlueprint * > URenderGridDeveloperLibrary::GetAllRenderGridBlueprintAssets()
```

AST · строки 11–31

```
13 Объявляет — FARFilter Filter;
14 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
15 Записывает в Filter.ClassPaths значение {URenderGridBlueprint::StaticClass()->GetClassPathName()}
16 Записывает в Filter.bRecursivePaths значение true
18 Объявляет — TArray<FAssetData> AssetsData;
19 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
20 Вызывает AssetRegistry.GetAssets(Filter, AssetsData)
22 Объявляет — TArray<URenderGridBlueprint*> Result;
23 Перебор — for (const FAssetData& AssetData : AssetsData)
25   Если (URenderGridBlueprint* RenderGridBlueprint = Cast<URenderGridBlueprint>(AssetData.GetAsset()); IsValid(RenderGridBlueprint))
27     Вызывает Result.Add(RenderGridBlueprint)
30 Возвращает Result
```

<a id="sym-320240"></a>

## URenderGridDeveloperLibrary::GetAllRenderGridAssets

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperLibrary.cpp, строка 33 · function

```
TArray<URenderGrid * > URenderGridDeveloperLibrary::GetAllRenderGridAssets()
```

AST · строки 33–44

```
35 Объявляет — TArray<URenderGrid*> Result;
36 Перебор — for (URenderGridBlueprint* RenderGridBlueprint : GetAllRenderGridBlueprintAssets())
38   Если (URenderGrid* RenderGrid = RenderGridBlueprint->GetRenderGridWithBlueprintGraph(); IsValid(RenderGrid))
40     Вызывает Result.Add(RenderGrid)
43 Возвращает Result
```

<a id="sym-320241"></a>

## URenderGridDeveloperLibrary::GetRenderGridBlueprintAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperLibrary.cpp, строка 47 · function

```
URenderGridBlueprint * URenderGridDeveloperLibrary::GetRenderGridBlueprintAsset(const FString & ObjectPath)
```

AST · строки 47–57

```
49 Если (FSoftObjectPath AssetPath = FSoftObjectPath(ObjectPath); AssetPath.IsValid())
51   Если (URenderGridBlueprint* RenderGridBlueprint = Cast<URenderGridBlueprint>(AssetPath.TryLoad()); IsValid(RenderGridBlueprint))
53     Возвращает RenderGridBlueprint
56 Возвращает nullptr
```

<a id="sym-320242"></a>

## URenderGridDeveloperLibrary::GetRenderGridAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperLibrary.cpp, строка 59 · function

```
URenderGrid * URenderGridDeveloperLibrary::GetRenderGridAsset(const FString & ObjectPath)
```

AST · строки 59–69

```
61 Если (URenderGridBlueprint* RenderGridBlueprint = GetRenderGridBlueprintAsset(ObjectPath); IsValid(RenderGridBlueprint))
63   Если (URenderGrid* RenderGrid = RenderGridBlueprint->GetRenderGridWithBlueprintGraph(); IsValid(RenderGrid))
65     Возвращает RenderGrid
68 Возвращает nullptr
```

<a id="sym-320243"></a>

## UE::RenderGrid::Private::FRenderGridDeveloperModule::StartupModule

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperModule.cpp, строка 8 · function

```
void UE::RenderGrid::Private::FRenderGridDeveloperModule::StartupModule()
```

Границы Ctags · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-320244"></a>

## UE::RenderGrid::Private::FRenderGridDeveloperModule::ShutdownModule

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperModule.cpp, строка 9 · function

```
void UE::RenderGrid::Private::FRenderGridDeveloperModule::ShutdownModule()
```

Границы Ctags · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-320245"></a>

## UE::RenderGrid::Private::FRenderGridDeveloperModule::StartupModule

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperModule.h, строка 18 · prototype

```
void UE::RenderGrid::Private::FRenderGridDeveloperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320243)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-320246"></a>

## UE::RenderGrid::Private::FRenderGridDeveloperModule::ShutdownModule

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Private/RenderGridDeveloperModule.h, строка 19 · prototype

```
void UE::RenderGrid::Private::FRenderGridDeveloperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320244)

<a id="sym-320247"></a>

## URenderGridBlueprint::URenderGridBlueprint

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 22 · prototype

```
URenderGridBlueprint::URenderGridBlueprint()
```

[Разбор связанной реализации](symbols-0321.md#sym-320218)

<a id="sym-320248"></a>

## URenderGridBlueprint::SupportedByDefaultBlueprintFactory

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 25 · function

```
bool URenderGridBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-320249"></a>

## URenderGridBlueprint::AlwaysCompileOnLoad

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 26 · function

```
bool URenderGridBlueprint::AlwaysCompileOnLoad() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-320250"></a>

## URenderGridBlueprint::IsValidForBytecodeOnlyRecompile

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 27 · function

```
bool URenderGridBlueprint::IsValidForBytecodeOnlyRecompile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-320251"></a>

## URenderGridBlueprint::SupportsGlobalVariables

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 28 · function

```
bool URenderGridBlueprint::SupportsGlobalVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-320252"></a>

## URenderGridBlueprint::SupportsLocalVariables

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 29 · function

```
bool URenderGridBlueprint::SupportsLocalVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-320253"></a>

## URenderGridBlueprint::SupportsFunctions

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 30 · function

```
bool URenderGridBlueprint::SupportsFunctions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-320254"></a>

## URenderGridBlueprint::SupportsMacros

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 31 · function

```
bool URenderGridBlueprint::SupportsMacros() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-320255"></a>

## URenderGridBlueprint::SupportsDelegates

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 32 · function

```
bool URenderGridBlueprint::SupportsDelegates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-320256"></a>

## URenderGridBlueprint::SupportsEventGraphs

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 33 · function

```
bool URenderGridBlueprint::SupportsEventGraphs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-320257"></a>

## URenderGridBlueprint::SupportsAnimLayers

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 34 · function

```
bool URenderGridBlueprint::SupportsAnimLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-320258"></a>

## URenderGridBlueprint::ShouldBeMarkedDirtyUponTransaction

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 35 · function

```
bool URenderGridBlueprint::ShouldBeMarkedDirtyUponTransaction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-320259"></a>

## URenderGridBlueprint::GetBlueprintClass

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 36 · prototype

```
UClass * URenderGridBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320219)

<a id="sym-320260"></a>

## URenderGridBlueprint::PostLoad

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 37 · prototype

```
void URenderGridBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-0321.md#sym-320220)

<a id="sym-320261"></a>

## URenderGridBlueprint::DECLARE_DELEGATE_OneParam

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 41 · prototype

```
URenderGridBlueprint::DECLARE_DELEGATE_OneParam(FRenderGridBlueprintRunOnInstancesCallback,URenderGrid *)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FRenderGridBlueprintRunOnInstancesCallback,URenderGrid *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-320262"></a>

## URenderGridBlueprint::RunOnInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 42 · prototype

```
void URenderGridBlueprint::RunOnInstances(const FRenderGridBlueprintRunOnInstancesCallback & Callback)
```

[Разбор связанной реализации](symbols-0321.md#sym-320221)

<a id="sym-320263"></a>

## URenderGridBlueprint::Load

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 45 · prototype

```
void URenderGridBlueprint::Load()
```

[Разбор связанной реализации](symbols-0321.md#sym-320222)

<a id="sym-320264"></a>

## URenderGridBlueprint::Save

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 46 · prototype

```
void URenderGridBlueprint::Save()
```

[Разбор связанной реализации](symbols-0321.md#sym-320223)

<a id="sym-320265"></a>

## URenderGridBlueprint::PropagateJobsToInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 48 · prototype

```
void URenderGridBlueprint::PropagateJobsToInstances()
```

[Разбор связанной реализации](symbols-0321.md#sym-320224)

<a id="sym-320266"></a>

## URenderGridBlueprint::PropagateAllPropertiesExceptJobsToInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 49 · prototype

```
void URenderGridBlueprint::PropagateAllPropertiesExceptJobsToInstances()
```

[Разбор связанной реализации](symbols-0321.md#sym-320226)

<a id="sym-320267"></a>

## URenderGridBlueprint::PropagateAllPropertiesToInstances

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 50 · prototype

```
void URenderGridBlueprint::PropagateAllPropertiesToInstances()
```

[Разбор связанной реализации](symbols-0321.md#sym-320228)

<a id="sym-320268"></a>

## URenderGridBlueprint::PropagateJobsToAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 52 · prototype

```
void URenderGridBlueprint::PropagateJobsToAsset(URenderGrid * Instance)
```

[Разбор связанной реализации](symbols-0321.md#sym-320230)

<a id="sym-320269"></a>

## URenderGridBlueprint::PropagateAllPropertiesExceptJobsToAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 53 · prototype

```
void URenderGridBlueprint::PropagateAllPropertiesExceptJobsToAsset(URenderGrid * Instance)
```

[Разбор связанной реализации](symbols-0321.md#sym-320231)

<a id="sym-320270"></a>

## URenderGridBlueprint::PropagateAllPropertiesToAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 54 · prototype

```
void URenderGridBlueprint::PropagateAllPropertiesToAsset(URenderGrid * Instance)
```

[Разбор связанной реализации](symbols-0321.md#sym-320232)

<a id="sym-320271"></a>

## URenderGridBlueprint::GetRenderGrid

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 59 · function

```
URenderGrid * URenderGridBlueprint::GetRenderGrid() const
```

AST · строки 59–59

```
59 Возвращает RenderGrid
```

<a id="sym-320272"></a>

## URenderGridBlueprint::GetRenderGridWithBlueprintGraph

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 63 · prototype

```
URenderGrid * URenderGridBlueprint::GetRenderGridWithBlueprintGraph() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320233)

Комментарий исходника

```
Returns the RenderGrid reference that this RenderGrid asset contains. This will be the subclass of the blueprint class, meaning it will contain a blueprint graph.
```

<a id="sym-320273"></a>

## URenderGridBlueprint::GetRenderGridClassDefaultObject

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 67 · prototype

```
URenderGrid * URenderGridBlueprint::GetRenderGridClassDefaultObject() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320235)

Комментарий исходника

```
Returns the RenderGrid reference that this RenderGrid asset contains. This will be the default object of the subclass of the blueprint class, meaning it will contain a blueprint graph.
```

<a id="sym-320274"></a>

## URenderGridBlueprint::OnPostVariablesChange

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprint.h, строка 70 · prototype

```
void URenderGridBlueprint::OnPostVariablesChange(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0321.md#sym-320236)

<a id="sym-320275"></a>

## UE::RenderGrid::FRenderGridBlueprintCompiler::CanCompile

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprintCompiler.h, строка 20 · prototype

```
bool UE::RenderGrid::FRenderGridBlueprintCompiler::CanCompile(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0321.md#sym-320237)

Комментарий исходника

```
~ Begin IBlueprintCompiler Interface
```

<a id="sym-320276"></a>

## UE::RenderGrid::FRenderGridBlueprintCompiler::Compile

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprintCompiler.h, строка 21 · prototype

```
void UE::RenderGrid::FRenderGridBlueprintCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

[Разбор связанной реализации](symbols-0321.md#sym-320238)

<a id="sym-320277"></a>

## UE::RenderGrid::FRenderGridBlueprintCompilerContext::FRenderGridBlueprintCompilerContext

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/Blueprints/RenderGridBlueprintCompiler.h, строка 29 · function

```
UE::RenderGrid::FRenderGridBlueprintCompilerContext::FRenderGridBlueprintCompilerContext(UBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 29–31

```
30 Инициализирует — : FKismetCompilerContext(SourceSketch, InMessageLog, InCompilerOptions)
31 Пустое тело функции.
```

<a id="sym-320278"></a>

## URenderGridDeveloperLibrary::GetAllRenderGridBlueprintAssets

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/RenderGridDeveloperLibrary.h, строка 26 · prototype

```
TArray<URenderGridBlueprint * > URenderGridDeveloperLibrary::GetAllRenderGridBlueprintAssets()
```

[Разбор связанной реализации](symbols-0321.md#sym-320239)

Комментарий исходника

```
Returns all render grid assets that currently exist in the project (on disk and in memory).
Will load the render grid assets in that are currently unloaded.

This is a slow operation, so avoid doing this every tick.
```

<a id="sym-320279"></a>

## URenderGridDeveloperLibrary::GetAllRenderGridAssets

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/RenderGridDeveloperLibrary.h, строка 35 · prototype

```
TArray<URenderGrid * > URenderGridDeveloperLibrary::GetAllRenderGridAssets()
```

[Разбор связанной реализации](symbols-0321.md#sym-320240)

Комментарий исходника

```
Returns all render grid assets that currently exist in the project (on disk and in memory).
Will load the render grid assets in that are currently unloaded.

This is a slow operation, so avoid doing this every tick.
```

<a id="sym-320280"></a>

## URenderGridDeveloperLibrary::GetRenderGridBlueprintAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/RenderGridDeveloperLibrary.h, строка 44 · prototype

```
URenderGridBlueprint * URenderGridDeveloperLibrary::GetRenderGridBlueprintAsset(const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-0321.md#sym-320241)

Комментарий исходника

```
Returns the given render grid asset that exists at the given object path (whether it's on disk or in memory).
Will load the render grid asset if it's currently unloaded.

This is a potentially slow operation, so avoid doing this every tick.
```

<a id="sym-320281"></a>

## URenderGridDeveloperLibrary::GetRenderGridAsset

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/RenderGridDeveloperLibrary.h, строка 53 · prototype

```
URenderGrid * URenderGridDeveloperLibrary::GetRenderGridAsset(const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-0321.md#sym-320242)

Комментарий исходника

```
Returns the given render grid asset that exists at the given object path (whether it's on disk or in memory).
Will load the render grid asset if it's currently unloaded.

This is a potentially slow operation, so avoid doing this every tick.
```

<a id="sym-320282"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/Public/RenderGridDeveloperLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogRenderGridDeveloper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-320283"></a>

## URenderGridBlueprintAssetDefinition::GetAssetDisplayName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.cpp, строка 11 · function

```
FText URenderGridBlueprintAssetDefinition::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDefinition_DisplayName_RenderGrid", "Render Grid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("AssetDefinition_DisplayName_RenderGrid", "Render Grid")
```

<a id="sym-320284"></a>

## URenderGridBlueprintAssetDefinition::GetAssetColor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.cpp, строка 16 · function

```
FLinearColor URenderGridBlueprintAssetDefinition::GetAssetColor() const
```

AST · строки 16–19

```
18 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-320285"></a>

## URenderGridBlueprintAssetDefinition::GetAssetClass

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.cpp, строка 21 · function

```
TSoftClassPtr<UObject> URenderGridBlueprintAssetDefinition::GetAssetClass() const
```

Возвращает результат URenderGridBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает URenderGridBlueprint::StaticClass()
```

<a id="sym-320286"></a>

## URenderGridBlueprintAssetDefinition::GetAssetCategories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> URenderGridBlueprintAssetDefinition::GetAssetCategories() const
```

AST · строки 26–30

```
28 Объявляет — static const auto Categories = {EAssetCategoryPaths::Misc};
29 Возвращает Categories
```

<a id="sym-320287"></a>

## URenderGridBlueprintAssetDefinition::CanLocalize

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.cpp, строка 32 · function

```
FAssetSupportResponse URenderGridBlueprintAssetDefinition::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-320288"></a>

## URenderGridBlueprintAssetDefinition::OpenAssets

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.cpp, строка 37 · function

```
EAssetCommandResult URenderGridBlueprintAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 37–64

```
39 Объявляет — TArray<FAssetData> OutAssetsThatFailedToLoad;
40 Перебор — for (URenderGridBlueprint* RenderGridBlueprint : OpenArgs.LoadObjects<URenderGridBlueprint>({}, &OutAssetsThatFailedToLoad))
42   Объявляет — bool bLetOpen = true;
43   Если (!RenderGridBlueprint->SkeletonGeneratedClass || !RenderGridBlueprint->GeneratedClass)
45     Записывает в bLetOpen значение EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("FailedToLoadBlueprintWithContinue", "Blueprint could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed! Do you want to continue (it can crash the editor)?"))
47   Если (bLetOpen)
49     Вызывает UE::RenderGrid::IRenderGridEditorModule::Get().CreateRenderGridEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, RenderGridBlueprint)
53 Перебор — for (const FAssetData& UnableToLoadAsset : OutAssetsThatFailedToLoad)
55   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("FailedToLoadBlueprint", "Blueprint '{0}' could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed!"), FText::FromName(UnableToLoadAsset.PackagePath) ) )
63 Возвращает EAssetCommandResult::Handled
```

<a id="sym-320289"></a>

## URenderGridBlueprintAssetDefinition::GetAssetDisplayName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.h, строка 19 · prototype

```
FText URenderGridBlueprintAssetDefinition::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320283)

Комментарий исходника

```
~ Begin UAssetDefinition Interface
```

<a id="sym-320290"></a>

## URenderGridBlueprintAssetDefinition::GetAssetColor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.h, строка 20 · prototype

```
FLinearColor URenderGridBlueprintAssetDefinition::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320284)

<a id="sym-320291"></a>

## URenderGridBlueprintAssetDefinition::GetAssetClass

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.h, строка 21 · prototype

```
TSoftClassPtr<UObject> URenderGridBlueprintAssetDefinition::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320285)

<a id="sym-320292"></a>

## URenderGridBlueprintAssetDefinition::GetAssetCategories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.h, строка 22 · prototype

```
TConstArrayView<FAssetCategoryPath> URenderGridBlueprintAssetDefinition::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320286)

<a id="sym-320293"></a>

## URenderGridBlueprintAssetDefinition::CanLocalize

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.h, строка 23 · prototype

```
FAssetSupportResponse URenderGridBlueprintAssetDefinition::CanLocalize(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320287)

<a id="sym-320294"></a>

## URenderGridBlueprintAssetDefinition::OpenAssets

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/AssetDefinition/RenderGridBlueprintAssetDefinition.h, строка 24 · prototype

```
EAssetCommandResult URenderGridBlueprintAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320288)

<a id="sym-320295"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeBase::FRenderGridApplicationModeBase

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeBase.cpp, строка 8 · function

```
UE::RenderGrid::Private::FRenderGridApplicationModeBase::FRenderGridApplicationModeBase(TSharedPtr<IRenderGridEditor> InRenderGridEditor,FName InModeName)
```

Границы Ctags · строки 8–11

```
11 Пустое тело функции.
```

<a id="sym-320296"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprint

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeBase.cpp, строка 13 · function

```
URenderGridBlueprint * UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprint() const
```

Границы Ctags · строки 13–20

```
15 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
17   Возвращает BlueprintEditor->GetRenderGridBlueprint()
19 Возвращает nullptr
```

<a id="sym-320297"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprintEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeBase.cpp, строка 22 · function

```
TSharedPtr<UE::RenderGrid::IRenderGridEditor> UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprintEditor() const
```

Возвращает результат BlueprintEditorWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–25

```
24 Возвращает BlueprintEditorWeakPtr.Pin()
```

<a id="sym-320298"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeBase::FRenderGridApplicationModeBase

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeBase.h, строка 28 · prototype

```
UE::RenderGrid::Private::FRenderGridApplicationModeBase::FRenderGridApplicationModeBase(TSharedPtr<IRenderGridEditor> InRenderGridEditor,FName InModeName)
```

[Разбор связанной реализации](symbols-0321.md#sym-320295)

<a id="sym-320299"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprint

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeBase.h, строка 32 · prototype

```
URenderGridBlueprint * UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320296)

Комментарий исходника

```
Returns the RenderGridBlueprint of the editor that was given to the constructor.
```

<a id="sym-320300"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprintEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeBase.h, строка 35 · prototype

```
TSharedPtr<IRenderGridEditor> UE::RenderGrid::Private::FRenderGridApplicationModeBase::GetBlueprintEditor() const
```

Комментарий исходника

```
Returns the editor that was given to the constructor.
```

<a id="sym-320301"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::FRenderGridApplicationModeListing

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.cpp, строка 24 · function

```
UE::RenderGrid::Private::FRenderGridApplicationModeListing::FRenderGridApplicationModeListing(TSharedPtr<IRenderGridEditor> InRenderGridEditor)
```

Границы Ctags · строки 24–92

```
28 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_RenderGridListing", "Render Grid Listing"))
30 Записывает в TabLayout значение FTabManager::NewLayout("RenderGridBlueprintEditor_Listing_Layout_v1_000") ->AddArea( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split( FTabManager::NewSplitter() ->SetSizeCoefficient(0.5f) ->SetOrientation(Orient_Horizontal) ->Split( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(1.f) ->SetForegroundTab(FRenderGridJobListTabSummoner::TabID) ->AddTab(FRenderGridJobListTabSummoner::TabID, ETabState::OpenedTab) ) ) ->Split( FTabManager::NewSplitter() ->SetSizeCoefficient(0.5f) ->SetOrientation(Orient_Horizontal) ->Split( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.25f) ->SetForegroundTab(FRenderGridPropertiesTabSummoner::TabID) ->AddTab(FRenderGridPropertiesTabSummoner::TabID, ETabState::OpenedTab) ) ->Split( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.5f) ->SetForegroundTab(FRenderGridViewerTabSummoner::TabID) ->AddTab(FRenderGridViewerTabSummoner::TabID, ETabState::OpenedTab) ) ->Split( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.25f) ->SetForegroundTab(FRenderGridJobPropertiesTabSummoner::TabID) ->AddTab(FRenderGridJobPropertiesTabSummoner::TabID, ETabState::OpenedTab) ) ) )
75 Вызывает TabFactories.RegisterFactory(MakeShareable(new FRenderGridJobListTabSummoner(InRenderGridEditor)))
76 Вызывает TabFactories.RegisterFactory(MakeShareable(new FRenderGridPropertiesTabSummoner(InRenderGridEditor)))
77 Вызывает TabFactories.RegisterFactory(MakeShareable(new FRenderGridViewerTabSummoner(InRenderGridEditor)))
78 Вызывает TabFactories.RegisterFactory(MakeShareable(new FRenderGridJobPropertiesTabSummoner(InRenderGridEditor)))
81 Объявляет — IRenderGridEditorModule& RenderGridEditorModule = IRenderGridEditorModule::Get();
82 Записывает в ToolbarExtender значение RenderGridEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders()
84 Вызывает InRenderGridEditor->GetRenderGridToolbarBuilder()->AddRenderGridBlueprintEditorModesToolbar(ToolbarExtender)
86 Если (UToolMenu* Toolbar = InRenderGridEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
88   Вызывает InRenderGridEditor->GetRenderGridToolbarBuilder()->AddListingModeToolbar(Toolbar)
90   Вызывает InRenderGridEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
```

<a id="sym-320302"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::RegisterTabFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.cpp, строка 94 · function

```
void UE::RenderGrid::Private::FRenderGridApplicationModeListing::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

Границы Ctags · строки 94–100

```
96 Объявляет — TSharedPtr<IRenderGridEditor> BP = GetBlueprintEditor();
98 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
99 Вызывает BP->PushTabFactories(TabFactories)
```

<a id="sym-320303"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::PreDeactivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.cpp, строка 102 · function

```
void UE::RenderGrid::Private::FRenderGridApplicationModeListing::PreDeactivateMode()
```

Границы Ctags · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-320304"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::PostActivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.cpp, строка 107 · function

```
void UE::RenderGrid::Private::FRenderGridApplicationModeListing::PostActivateMode()
```

Границы Ctags · строки 107–110

```
108 Пустое тело функции.
```

<a id="sym-320305"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::FRenderGridApplicationModeListing

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.h, строка 17 · prototype

```
UE::RenderGrid::Private::FRenderGridApplicationModeListing::FRenderGridApplicationModeListing(TSharedPtr<IRenderGridEditor> InRenderGridEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320301)

<a id="sym-320306"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::RegisterTabFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.h, строка 20 · prototype

```
void UE::RenderGrid::Private::FRenderGridApplicationModeListing::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0321.md#sym-320302)

Комментарий исходника

```
~ Begin FApplicationMode interface
```

<a id="sym-320307"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::PreDeactivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.h, строка 21 · prototype

```
void UE::RenderGrid::Private::FRenderGridApplicationModeListing::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0321.md#sym-320303)

<a id="sym-320308"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeListing::PostActivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeListing.h, строка 22 · prototype

```
void UE::RenderGrid::Private::FRenderGridApplicationModeListing::PostActivateMode()
```

[Разбор связанной реализации](symbols-0321.md#sym-320304)

<a id="sym-320309"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::FRenderGridApplicationModeLogic

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.cpp, строка 14 · function

```
UE::RenderGrid::Private::FRenderGridApplicationModeLogic::FRenderGridApplicationModeLogic(TSharedPtr<IRenderGridEditor> InRenderGridEditor)
```

Границы Ctags · строки 14–76

```
18 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_RenderGridLogic", "Render Grid Logic"))
20 Записывает в TabLayout значение FTabManager::NewLayout("RenderGridBlueprintEditor_Logic_Layout_v1") ->AddArea( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split( FTabManager::NewStack()->SetSizeCoefficient(0.5f) ->AddTab(FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab) ) ->Split( FTabManager::NewStack()->SetSizeCoefficient(0.5f) ->AddTab(FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab) ) ) ->Split( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.70f) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.80f) ->AddTab("Document", ETabState::ClosedTab) ) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.20f) ->AddTab(FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab) ->AddTab(FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab) ) ) ->Split( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split( FTabManager::NewStack() ->AddTab(FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab) ) ) ) )
64 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
66 Вызывает InRenderGridEditor->GetRenderGridToolbarBuilder()->AddRenderGridBlueprintEditorModesToolbar(ToolbarExtender)
68 Если (UToolMenu* Toolbar = InRenderGridEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
70   Вызывает InRenderGridEditor->GetRenderGridToolbarBuilder()->AddLogicModeToolbar(Toolbar)
72   Вызывает InRenderGridEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
73   Вызывает InRenderGridEditor->GetToolbarBuilder()->AddScriptingToolbar(Toolbar)
```

<a id="sym-320310"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::RegisterTabFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.cpp, строка 78 · function

```
void UE::RenderGrid::Private::FRenderGridApplicationModeLogic::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

Границы Ctags · строки 78–86

```
80 Объявляет — TSharedPtr<FBlueprintEditor> BP = GetBlueprintEditor();
82 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
83 Вызывает BP->PushTabFactories(CoreTabFactories)
84 Вызывает BP->PushTabFactories(BlueprintEditorTabFactories)
85 Вызывает BP->PushTabFactories(TabFactories)
```

<a id="sym-320311"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PreDeactivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.cpp, строка 88 · function

```
void UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PreDeactivateMode()
```

Границы Ctags · строки 88–91

```
89 Пустое тело функции.
```

<a id="sym-320312"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PostActivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.cpp, строка 93 · function

```
void UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PostActivateMode()
```

Передаёт управление FRenderGridApplicationModeBase::PostActivateMode без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 93–96

```
95 Вызывает FRenderGridApplicationModeBase::PostActivateMode()
```

<a id="sym-320313"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::FRenderGridApplicationModeLogic

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.h, строка 18 · prototype

```
UE::RenderGrid::Private::FRenderGridApplicationModeLogic::FRenderGridApplicationModeLogic(TSharedPtr<IRenderGridEditor> InRenderGridEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320309)

<a id="sym-320314"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::RegisterTabFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.h, строка 21 · prototype

```
void UE::RenderGrid::Private::FRenderGridApplicationModeLogic::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0321.md#sym-320310)

Комментарий исходника

```
~ Begin FApplicationMode interface
```

<a id="sym-320315"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PreDeactivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.h, строка 22 · prototype

```
void UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0321.md#sym-320311)

<a id="sym-320316"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PostActivateMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModeLogic.h, строка 23 · prototype

```
void UE::RenderGrid::Private::FRenderGridApplicationModeLogic::PostActivateMode()
```

[Разбор связанной реализации](symbols-0321.md#sym-320312)

<a id="sym-320317"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModes::GetLocalizedMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModes.cpp, строка 11 · function

```
FText UE::RenderGrid::Private::FRenderGridApplicationModes::GetLocalizedMode(const FName InMode)
```

Границы Ctags · строки 11–25

```
13 Объявляет — static TMap<FName, FText> LocModes;
14 Если (LocModes.Num() == 0)
16   Вызывает LocModes.Add(ListingMode, NSLOCTEXT("RenderGridBlueprintModes", "ListingMode", "Listing"))
17   Вызывает LocModes.Add(LogicMode, NSLOCTEXT("RenderGridBlueprintModes", "LogicMode", "Logic"))
20 Вызывает check(InMode != NAME_None)
21 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
22 Вызывает check(OutDesc)
24 Возвращает *OutDesc
```

<a id="sym-320318"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModes::GetLocalizedMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModes.h, строка 24 · prototype

```
FText UE::RenderGrid::Private::FRenderGridApplicationModes::GetLocalizedMode(const FName InMode)
```

[Разбор связанной реализации](symbols-0321.md#sym-320317)

Комментарий исходника

```
Returns the localized text for the given render grid editor application mode.
```

<a id="sym-320319"></a>

## UE::RenderGrid::Private::FRenderGridApplicationModes::FRenderGridApplicationModes

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/BlueprintModes/RenderGridApplicationModes.h, строка 27 · prototype

```
UE::RenderGrid::Private::FRenderGridApplicationModes::FRenderGridApplicationModes()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-320320"></a>

## UE::RenderGrid::Private::FRenderGridEditorCommands::RegisterCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Commands/RenderGridEditorCommands.cpp, строка 8 · function

```
void UE::RenderGrid::Private::FRenderGridEditorCommands::RegisterCommands()
```

Границы Ctags · строки 8–15

```
10 Вызывает UI_COMMAND(AddJob, "Add", "Creates and adds a new job instance to the grid.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::N))
11 Вызывает UI_COMMAND(DuplicateJob, "Duplicate", "Duplicates the selected job instances and adds them to the grid.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::D))
12 Вызывает UI_COMMAND(DeleteJob, "Delete", "Deletes the selected job instances from the grid.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::None, EKeys::Delete))
14 Вызывает UI_COMMAND(BatchRenderList, "Render", "Renders the enabled job instances of the grid.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-320321"></a>

## UE::RenderGrid::Private::FRenderGridEditorCommands::FRenderGridEditorCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Commands/RenderGridEditorCommands.h, строка 18 · function

```
UE::RenderGrid::Private::FRenderGridEditorCommands::FRenderGridEditorCommands()
```

AST · строки 18–23

```
19 Инициализирует — : TCommands<FRenderGridEditorCommands>(TEXT("RenderGridEditor"), NSLOCTEXT("Contexts", "RenderGridEditor", "Render Grid Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
23 Пустое тело функции.
```

<a id="sym-320322"></a>

## UE::RenderGrid::Private::FRenderGridEditorCommands::RegisterCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Commands/RenderGridEditorCommands.h, строка 25 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0321.md#sym-320320)

<a id="sym-320323"></a>

## URenderGridBlueprintFactory::URenderGridBlueprintFactory

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.cpp, строка 15 · function

```
URenderGridBlueprintFactory::URenderGridBlueprintFactory()
```

AST · строки 15–21

```
17 Записывает в ParentClass значение URenderGrid::StaticClass()
18 Записывает в SupportedClass значение URenderGridBlueprint::StaticClass()
19 Записывает в bCreateNew значение true
20 Записывает в bEditAfterNew значение true
```

<a id="sym-320324"></a>

## URenderGridBlueprintFactory::FactoryCreateNew

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.cpp, строка 23 · function

```
UObject * URenderGridBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 23–42

```
26 Вызывает check(InClass->IsChildOf(URenderGridBlueprint::StaticClass()))
28 Если ((ParentClass == nullptr) || !FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass) || !ParentClass->IsChildOf(URenderGrid::StaticClass()))
30   Объявляет — FFormatNamedArguments Args;
31   Вызывает Args.Add(TEXT("ClassName"), (ParentClass != nullptr) ? FText::FromString(ParentClass->GetName()) : LOCTEXT("Null", "(null)"))
32   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("CannotCreateRenderGridBlueprint", "Cannot create an Render Grid Blueprint based on the class '{0}'."), Args))
33   Возвращает nullptr
36 Если (URenderGridBlueprint* RenderGridBlueprint = CastChecked<URenderGridBlueprint>(FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, InName, BPTYPE_Normal, URenderGridBlueprint::StaticClass(), URenderGridBlueprintGeneratedClass::StaticClass(), CallingContext)))
38   Вызывает RenderGridBlueprint->PostLoad()
39   Возвращает RenderGridBlueprint
41 Возвращает nullptr
```

<a id="sym-320325"></a>

## URenderGridBlueprintFactory::FactoryCreateNew

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.cpp, строка 44 · function

```
UObject * URenderGridBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами InClass, InParent, InName, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FactoryCreateNew(InClass, InParent, InName, Flags, Context, Warn, NAME_None)
```

<a id="sym-320326"></a>

## URenderGridBlueprintFactory::ShouldShowInNewMenu

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.cpp, строка 49 · function

```
bool URenderGridBlueprintFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-320327"></a>

## URenderGridBlueprintFactory::GetMenuCategories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.cpp, строка 54 · function

```
uint32 URenderGridBlueprintFactory::GetMenuCategories() const
```

AST · строки 54–61

```
60 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-320328"></a>

## URenderGridBlueprintFactory::URenderGridBlueprintFactory

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.h, строка 24 · prototype

```
URenderGridBlueprintFactory::URenderGridBlueprintFactory()
```

[Разбор связанной реализации](symbols-0321.md#sym-320323)

<a id="sym-320329"></a>

## URenderGridBlueprintFactory::FactoryCreateNew

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.h, строка 26 · prototype

```
UObject * URenderGridBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0321.md#sym-320324)

<a id="sym-320330"></a>

## URenderGridBlueprintFactory::FactoryCreateNew

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.h, строка 27 · prototype

```
UObject * URenderGridBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0321.md#sym-320325)

<a id="sym-320331"></a>

## URenderGridBlueprintFactory::ShouldShowInNewMenu

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.h, строка 28 · prototype

```
bool URenderGridBlueprintFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320326)

<a id="sym-320332"></a>

## URenderGridBlueprintFactory::GetMenuCategories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridBlueprintFactory.h, строка 29 · prototype

```
uint32 URenderGridBlueprintFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320327)

<a id="sym-320333"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryLocal::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridPropsSourceWidgetFactoryLocal.cpp, строка 8 · function

```
TSharedPtr<UE::RenderGrid::Private::SRenderGridPropsBase> UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryLocal::CreateInstance(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Границы Ctags · строки 8–15

```
10 Если (URenderGridPropsSourceLocal* InPropsSource = Cast<URenderGridPropsSourceLocal>(PropsSource))
12   Возвращает SNew(SRenderGridPropsLocal, BlueprintEditor, InPropsSource)
14 Возвращает nullptr
```

<a id="sym-320334"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryLocal::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridPropsSourceWidgetFactoryLocal.h, строка 17 · prototype

```
TSharedPtr<SRenderGridPropsBase> UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryLocal::CreateInstance(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320335"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryRemoteControl::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridPropsSourceWidgetFactoryRemoteControl.cpp, строка 8 · function

```
TSharedPtr<UE::RenderGrid::Private::SRenderGridPropsBase> UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryRemoteControl::CreateInstance(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Границы Ctags · строки 8–15

```
10 Если (URenderGridPropsSourceRemoteControl* InPropsSource = Cast<URenderGridPropsSourceRemoteControl>(PropsSource))
12   Возвращает SNew(SRenderGridPropsRemoteControl, BlueprintEditor, InPropsSource)
14 Возвращает nullptr
```

<a id="sym-320336"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryRemoteControl::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Factories/RenderGridPropsSourceWidgetFactoryRemoteControl.h, строка 17 · prototype

```
TSharedPtr<SRenderGridPropsBase> UE::RenderGrid::Private::FRenderGridPropsSourceWidgetFactoryRemoteControl::CreateInstance(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320337"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::StartupModule

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 17 · function

```
void UE::RenderGrid::Private::FRenderGridEditorModule::StartupModule()
```

Границы Ctags · строки 17–30

```
19 Вызывает FRenderGridEditorStyle::Initialize()
20 Вызывает FRenderGridEditorStyle::ReloadTextures()
21 Вызывает FRenderGridEditorCommands::Register()
23 Записывает в MenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
24 Записывает в ToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
26 Вызывает RegisterPropsSourceWidgetFactories()
29 Вызывает FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback(this, URenderGrid::StaticClass(), FKismetEditorUtilities::FOnBlueprintCreated::CreateRaw(this, &FRenderGridEditorModule::HandleNewBlueprintCreated))
```

<a id="sym-320338"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::ShutdownModule

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 32 · function

```
void UE::RenderGrid::Private::FRenderGridEditorModule::ShutdownModule()
```

Границы Ctags · строки 32–41

```
34 Вызывает UnregisterPropsSourceWidgetFactories()
36 Вызывает MenuExtensibilityManager.Reset()
37 Вызывает ToolBarExtensibilityManager.Reset()
39 Вызывает FRenderGridEditorCommands::Unregister()
40 Вызывает FRenderGridEditorStyle::Shutdown()
```

<a id="sym-320339"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 43 · function

```
void UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactories()
```

Границы Ctags · строки 43–47

```
45 Вызывает RegisterPropsSourceWidgetFactory(ERenderGridPropsSourceType::Local, MakeShared<FRenderGridPropsSourceWidgetFactoryLocal>())
46 Вызывает RegisterPropsSourceWidgetFactory(ERenderGridPropsSourceType::RemoteControl, MakeShared<FRenderGridPropsSourceWidgetFactoryRemoteControl>())
```

<a id="sym-320340"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 49 · function

```
void UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactories()
```

Границы Ctags · строки 49–53

```
51 Вызывает UnregisterPropsSourceWidgetFactory(ERenderGridPropsSourceType::Local)
52 Вызывает UnregisterPropsSourceWidgetFactory(ERenderGridPropsSourceType::RemoteControl)
```

<a id="sym-320341"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactory

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 55 · function

```
void UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactory(const ERenderGridPropsSourceType PropsSourceType,const TSharedPtr<IRenderGridPropsSourceWidgetFactory> & InFactory)
```

Передаёт управление PropsSourceWidgetFactories.Add с аргументами PropsSourceType, InFactory. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 55–58

```
57 Вызывает PropsSourceWidgetFactories.Add(PropsSourceType, InFactory)
```

<a id="sym-320342"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactory

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 60 · function

```
void UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactory(const ERenderGridPropsSourceType PropsSourceType)
```

Передаёт управление PropsSourceWidgetFactories.Remove с аргументами PropsSourceType. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 60–63

```
62 Вызывает PropsSourceWidgetFactories.Remove(PropsSourceType)
```

<a id="sym-320343"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::CreatePropsSourceWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 65 · function

```
TSharedPtr<UE::RenderGrid::Private::SRenderGridPropsBase> UE::RenderGrid::Private::FRenderGridEditorModule::CreatePropsSourceWidget(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Границы Ctags · строки 65–85

```
67 Если (!PropsSource)
69   Возвращает nullptr
72 Объявляет — TSharedPtr<IRenderGridPropsSourceWidgetFactory>* FactoryPtr = PropsSourceWidgetFactories.Find(PropsSource->GetType());
73 Если (!FactoryPtr)
75   Возвращает nullptr
78 Объявляет — TSharedPtr<IRenderGridPropsSourceWidgetFactory> Factory = *FactoryPtr;
79 Если (!Factory)
81   Возвращает nullptr
84 Возвращает Factory->CreateInstance(PropsSource, BlueprintEditor)
```

<a id="sym-320344"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::CreateRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 87 · function

```
TSharedRef<UE::RenderGrid::IRenderGridEditor> UE::RenderGrid::Private::FRenderGridEditorModule::CreateRenderGridEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,URenderGridBlueprint * InBlueprint)
```

Границы Ctags · строки 87–92

```
89 Объявляет — TSharedRef<FRenderGridEditor> NewRenderGridEditor = MakeShared<FRenderGridEditor>();
90 Вызывает NewRenderGridEditor->InitRenderGridEditor(Mode, InitToolkitHost, InBlueprint)
91 Возвращает NewRenderGridEditor
```

<a id="sym-320345"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::HandleNewBlueprintCreated

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.cpp, строка 94 · function

```
void UE::RenderGrid::Private::FRenderGridEditorModule::HandleNewBlueprintCreated(UBlueprint * InBlueprint)
```

Границы Ctags · строки 94–100

```
96 Если (URenderGridBlueprint* RenderGridBlueprint = Cast<URenderGridBlueprint>(InBlueprint))
98   Вызывает RenderGridBlueprint->PostLoad()
```

<a id="sym-320346"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::StartupModule

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 20 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320337)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-320347"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::ShutdownModule

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 21 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320338)

<a id="sym-320348"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::CreateRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 25 · prototype

```
TSharedRef<IRenderGridEditor> UE::RenderGrid::Private::FRenderGridEditorModule::CreateRenderGridEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,URenderGridBlueprint * InBlueprint)
```

Комментарий исходника

```
~ Begin IRenderGridEditorModule interface
```

<a id="sym-320349"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::CreatePropsSourceWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 27 · prototype

```
TSharedPtr<SRenderGridPropsBase> UE::RenderGrid::Private::FRenderGridEditorModule::CreatePropsSourceWidget(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320350"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::GetPropsSourceWidgetFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 28 · function

```
const TMap<ERenderGridPropsSourceType,TSharedPtr<IRenderGridPropsSourceWidgetFactory>> & UE::RenderGrid::Private::FRenderGridEditorModule::GetPropsSourceWidgetFactories() const
```

Границы Ctags · строки 28–28

```
28 Возвращает PropsSourceWidgetFactories
```

<a id="sym-320351"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::GetMenuExtensibilityManager

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 32 · function

```
TSharedPtr<FExtensibilityManager> UE::RenderGrid::Private::FRenderGridEditorModule::GetMenuExtensibilityManager()
```

AST · строки 32–32

```
32 Возвращает MenuExtensibilityManager
```

<a id="sym-320352"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::GetToolBarExtensibilityManager

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 35 · function

```
TSharedPtr<FExtensibilityManager> UE::RenderGrid::Private::FRenderGridEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 35–35

```
35 Возвращает ToolBarExtensibilityManager
```

<a id="sym-320353"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::HandleNewBlueprintCreated

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 39 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorModule::HandleNewBlueprintCreated(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0321.md#sym-320345)

Комментарий исходника

```
Handle a new render grid blueprint being created.
```

<a id="sym-320354"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 41 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactories()
```

[Разбор связанной реализации](symbols-0321.md#sym-320339)

<a id="sym-320355"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 42 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactories()
```

[Разбор связанной реализации](symbols-0321.md#sym-320340)

<a id="sym-320356"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactory

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 43 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorModule::RegisterPropsSourceWidgetFactory(const ERenderGridPropsSourceType PropsSourceType,const TSharedPtr<IRenderGridPropsSourceWidgetFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0321.md#sym-320341)

<a id="sym-320357"></a>

## UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactory

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/RenderGridEditorModule.h, строка 44 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorModule::UnregisterPropsSourceWidgetFactory(const ERenderGridPropsSourceType PropsSourceType)
```

[Разбор связанной реализации](symbols-0321.md#sym-320342)

<a id="sym-320358"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Get

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 16 · function

```
const ISlateStyle & UE::RenderGrid::Private::FRenderGridEditorStyle::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает *StyleInstance
```

<a id="sym-320359"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 21 · function

```
void UE::RenderGrid::Private::FRenderGridEditorStyle::Initialize()
```

Границы Ctags · строки 21–28

```
23 Если (!StyleInstance.IsValid())
25   Записывает в StyleInstance значение Create()
26   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-320360"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Shutdown

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 30 · function

```
void UE::RenderGrid::Private::FRenderGridEditorStyle::Shutdown()
```

Границы Ctags · строки 30–35

```
32 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
33 Вызывает ensure(StyleInstance.IsUnique())
34 Вызывает StyleInstance.Reset()
```

<a id="sym-320361"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::ReloadTextures

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 37 · function

```
void UE::RenderGrid::Private::FRenderGridEditorStyle::ReloadTextures()
```

Границы Ctags · строки 37–46

```
39 Если (FSlateApplication::IsInitialized())
41   Если (FSlateRenderer* SlateRenderer = FSlateApplication::Get().GetRenderer())
43     Вызывает SlateRenderer->ReloadTextureResources()
```

<a id="sym-320362"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::GetStyleSetName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 48 · function

```
FName UE::RenderGrid::Private::FRenderGridEditorStyle::GetStyleSetName()
```

Границы Ctags · строки 48–52

```
50 Объявляет — static FName StyleSetName(TEXT("RenderGridEditorStyle"));
51 Возвращает StyleSetName
```

<a id="sym-320363"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::GetColor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 54 · function

```
const FLinearColor & UE::RenderGrid::Private::FRenderGridEditorStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier)
```

Возвращает результат StyleInstance->GetColor с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–57

```
56 Возвращает StyleInstance->GetColor(PropertyName, Specifier)
```

<a id="sym-320364"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::GetBrush

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 60 · function

```
const FSlateBrush * UE::RenderGrid::Private::FRenderGridEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier)
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–63

```
62 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-320365"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Create

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.cpp, строка 81 · function

```
TSharedRef<FSlateStyleSet> UE::RenderGrid::Private::FRenderGridEditorStyle::Create()
```

Границы Ctags · строки 81–115

```
83 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>("RenderGridEditor");
85 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("RenderGrid"));
86 Вызывает check(Plugin.IsValid())
87 Если (Plugin.IsValid())
89   Вызывает Style->SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
92 Вызывает Style->Set("ClassIcon.RenderGrid", new IMAGE_BRUSH_SVG("Icons/RenderGrid_16", Icon16x16))
93 Вызывает Style->Set("ClassIcon.RenderGridBlueprint", new IMAGE_BRUSH_SVG("Icons/RenderGrid_16", Icon16x16))
94 Вызывает Style->Set("ClassThumbnail.RenderGrid", new IMAGE_BRUSH_SVG("Icons/RenderGrid_64", Icon64x64))
95 Вызывает Style->Set("ClassThumbnail.RenderGridBlueprint", new IMAGE_BRUSH_SVG("Icons/RenderGrid_64", Icon64x64))
97 Вызывает Style->Set("Invisible", FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetNormalPadding(FMargin()) .SetPressedPadding(FMargin()) )
105 Вызывает Style->Set("HoverHintOnly", FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4/16.0f), FLinearColor(1,1,1,0.05f))) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4/16.0f), FLinearColor(1,1,1,0.15f))) .SetNormalPadding(FMargin()) .SetPressedPadding(FMargin()) )
114 Возвращает Style
```

<a id="sym-320366"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Get

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 17 · prototype

```
const ISlateStyle & UE::RenderGrid::Private::FRenderGridEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0321.md#sym-320358)

<a id="sym-320367"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 19 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0321.md#sym-320359)

<a id="sym-320368"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Shutdown

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 20 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0321.md#sym-320360)

<a id="sym-320369"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::ReloadTextures

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 21 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0321.md#sym-320361)

<a id="sym-320370"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::GetStyleSetName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 23 · prototype

```
FName UE::RenderGrid::Private::FRenderGridEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0321.md#sym-320362)

<a id="sym-320371"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::GetColor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 24 · prototype

```
const FLinearColor & UE::RenderGrid::Private::FRenderGridEditorStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

[Разбор связанной реализации](symbols-0321.md#sym-320363)

<a id="sym-320372"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::GetBrush

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 25 · prototype

```
const FSlateBrush * UE::RenderGrid::Private::FRenderGridEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

[Разбор связанной реализации](symbols-0321.md#sym-320364)

<a id="sym-320373"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::GetWidgetStyle

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 28 · function

```
const WidgetStyleType & UE::RenderGrid::Private::FRenderGridEditorStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Границы Ctags · строки 28–31

```
30 Возвращает StyleInstance->GetWidgetStyle<WidgetStyleType>(PropertyName, Specifier)
```

<a id="sym-320374"></a>

## UE::RenderGrid::Private::FRenderGridEditorStyle::Create

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Styles/RenderGridEditorStyle.h, строка 34 · prototype

```
TSharedRef<FSlateStyleSet> UE::RenderGrid::Private::FRenderGridEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0321.md#sym-320365)

<a id="sym-320375"></a>

## UE::RenderGrid::Private::FRenderGridJobListTabSummoner::FRenderGridJobListTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobListTabSummoner.cpp, строка 14 · function

```
UE::RenderGrid::Private::FRenderGridJobListTabSummoner::FRenderGridJobListTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 14–23

```
18 Записывает в TabLabel значение LOCTEXT("RenderGridJobList_TabLabel", "Jobs")
19 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.All")
20 Записывает в bIsSingleton значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("RenderGridJobList_ViewMenu_Desc", "Jobs")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RenderGridJobList_ViewMenu_ToolTip", "Show the job list.")
```

<a id="sym-320376"></a>

## UE::RenderGrid::Private::FRenderGridJobListTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobListTabSummoner.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridJobListTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 25–29

```
27 Возвращает SNew(SRenderGridJobListTab, BlueprintEditorWeakPtr.Pin()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Job List")))
```

<a id="sym-320377"></a>

## UE::RenderGrid::Private::FRenderGridJobListTabSummoner::FRenderGridJobListTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobListTabSummoner.h, строка 27 · prototype

```
UE::RenderGrid::Private::FRenderGridJobListTabSummoner::FRenderGridJobListTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320375)

<a id="sym-320378"></a>

## UE::RenderGrid::Private::FRenderGridJobListTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobListTabSummoner.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridJobListTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320376)

<a id="sym-320379"></a>

## UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::FRenderGridJobPropertiesTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobPropertiesTabSummoner.cpp, строка 14 · function

```
UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::FRenderGridJobPropertiesTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 14–23

```
18 Записывает в TabLabel значение LOCTEXT("RenderGridJobProperties_TabLabel", "Job")
19 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon")
20 Записывает в bIsSingleton значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("RenderGridJobProperties_ViewMenu_Desc", "Job")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RenderGridJobProperties_ViewMenu_ToolTip", "Show the job properties.")
```

<a id="sym-320380"></a>

## UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobPropertiesTabSummoner.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 25–29

```
27 Возвращает SNew(SRenderGridJobPropertiesTab, BlueprintEditorWeakPtr.Pin()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Job")))
```

<a id="sym-320381"></a>

## UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::FRenderGridJobPropertiesTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobPropertiesTabSummoner.h, строка 27 · prototype

```
UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::FRenderGridJobPropertiesTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320379)

<a id="sym-320382"></a>

## UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridJobPropertiesTabSummoner.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridJobPropertiesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320380)

<a id="sym-320383"></a>

## UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::FRenderGridPropertiesTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridPropertiesTabSummoner.cpp, строка 14 · function

```
UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::FRenderGridPropertiesTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 14–23

```
18 Записывает в TabLabel значение LOCTEXT("RenderGridProperties_TabLabel", "Grid")
19 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.ShowSourcesView")
20 Записывает в bIsSingleton значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("RenderGridProperties_ViewMenu_Desc", "Grid")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RenderGridProperties_ViewMenu_ToolTip", "Show the grid properties.")
```

<a id="sym-320384"></a>

## UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridPropertiesTabSummoner.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 25–29

```
27 Возвращает SNew(SRenderGridPropertiesTab, BlueprintEditorWeakPtr.Pin()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Grid")))
```

<a id="sym-320385"></a>

## UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::FRenderGridPropertiesTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridPropertiesTabSummoner.h, строка 27 · prototype

```
UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::FRenderGridPropertiesTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320383)

<a id="sym-320386"></a>

## UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridPropertiesTabSummoner.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridPropertiesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320384)

<a id="sym-320387"></a>

## UE::RenderGrid::Private::FRenderGridViewerTabSummoner::FRenderGridViewerTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridViewerTabSummoner.cpp, строка 14 · function

```
UE::RenderGrid::Private::FRenderGridViewerTabSummoner::FRenderGridViewerTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 14–23

```
18 Записывает в TabLabel значение LOCTEXT("RenderGridViewer_TabLabel", "Viewer")
19 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
20 Записывает в bIsSingleton значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("RenderGridViewer_ViewMenu_Desc", "Viewer")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RenderGridViewer_ViewMenu_ToolTip", "Show the viewer.")
```

<a id="sym-320388"></a>

## UE::RenderGrid::Private::FRenderGridViewerTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridViewerTabSummoner.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridViewerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 25–29

```
27 Возвращает SNew(SRenderGridViewerTab, BlueprintEditorWeakPtr.Pin()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Viewer")))
```

<a id="sym-320389"></a>

## UE::RenderGrid::Private::FRenderGridViewerTabSummoner::FRenderGridViewerTabSummoner

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridViewerTabSummoner.h, строка 27 · prototype

```
UE::RenderGrid::Private::FRenderGridViewerTabSummoner::FRenderGridViewerTabSummoner(TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320387)

<a id="sym-320390"></a>

## UE::RenderGrid::Private::FRenderGridViewerTabSummoner::CreateTabBody

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/TabFactory/RenderGridViewerTabSummoner.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::FRenderGridViewerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320388)

<a id="sym-320391"></a>

## URenderGridJobSelection::URenderGridJobSelection

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 41 · function

```
URenderGridJobSelection::URenderGridJobSelection()
```

Передаёт управление SetFlags с аргументами RF_Public | RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает SetFlags(RF_Public | RF_Transactional)
```

<a id="sym-320392"></a>

## URenderGridJobSelection::SetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 46 · function

```
bool URenderGridJobSelection::SetSelectedRenderGridJobs(const TArray<URenderGridJob * > & Jobs)
```

AST · строки 46–72

```
48 Объявляет — TSet<FGuid> PreviouslySelectedJobIds;
49 Вызывает PreviouslySelectedJobIds.Append(SelectedRenderGridJobIds)
51 Вызывает SelectedRenderGridJobIds.Empty()
52 Перебор — for (URenderGridJob* Job : Jobs)
54   Если (!IsValid(Job))
56     Переходит к следующей итерации — continue;
58   Вызывает SelectedRenderGridJobIds.Add(Job->GetGuid())
60 Если (SelectedRenderGridJobIds.Num() != PreviouslySelectedJobIds.Num())
62   Возвращает true
64 Перебор — for (const FGuid& JobId : SelectedRenderGridJobIds)
66   Если (!PreviouslySelectedJobIds.Contains(JobId))
68     Возвращает true
71 Возвращает false
```

<a id="sym-320393"></a>

## UE::RenderGrid::Private::FRenderGridEditor::InitRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 77 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::InitRenderGridEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,URenderGridBlueprint * InRenderGridBlueprint)
```

Границы Ctags · строки 77–124

```
79 Вызывает check(InRenderGridBlueprint)
81 Вызывает FBlueprintCompilationManager::FlushCompilationQueue(nullptr)
83 Объявляет — TSharedPtr<IRenderGridEditor> ThisPtr(SharedThis(this));
85 Если (!Toolbar.IsValid())
87   Записывает в Toolbar значение MakeShareable(new FBlueprintEditorToolbar(SharedThis(this)))
90 Записывает в RenderGridToolbar значение MakeShared<FRenderGridBlueprintEditorToolbar>(ThisPtr)
93 Объявляет — TArray<UObject*> ObjectsBeingEdited;
94 Вызывает ObjectsBeingEdited.Add(InRenderGridBlueprint)
97 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
98 Объявляет — constexpr bool bCreateDefaultToolbar = true;
99 Вызывает InitAssetEditor(Mode, InitToolkitHost, RenderGridEditorAppName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsBeingEdited)
101 Вызывает CreateDefaultCommands()
103 Объявляет — TArray<UBlueprint*> RenderGridBlueprints;
104 Вызывает RenderGridBlueprints.Add(InRenderGridBlueprint)
106 Вызывает CommonInitialization(RenderGridBlueprints, false)
108 Вызывает BindCommands()
110 Вызывает ExtendMenu()
111 Вызывает ExtendToolbar()
112 Вызывает RegenerateMenusAndToolbars()
114 Вызывает UpdateInstance(GetRenderGridBlueprint(), true)
115 Если (URenderGridBlueprint* RenderGridBlueprint = GetRenderGridBlueprint())
117   Вызывает RenderGridBlueprint->PropagateAllPropertiesToInstances()
119 Объявляет — constexpr bool bShouldOpenInDefaultsMode = true;
120 Вызывает RegisterApplicationModes(RenderGridBlueprints, bShouldOpenInDefaultsMode, InRenderGridBlueprint->bIsNewlyCreated)
123 Вызывает PostLayoutBlueprintEditorInitialization()
```

<a id="sym-320394"></a>

## UE::RenderGrid::Private::FRenderGridEditor::FRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 126 · function

```
UE::RenderGrid::Private::FRenderGridEditor::FRenderGridEditor()
```

Границы Ctags · строки 126–134

```
134 Пустое тело функции.
```

<a id="sym-320395"></a>

## UE::RenderGrid::Private::FRenderGridEditor::~FRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 136 · function

```
UE::RenderGrid::Private::FRenderGridEditor::~FRenderGridEditor()
```

Передаёт управление DestroyInstance без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 136–139

```
138 Вызывает DestroyInstance()
```

<a id="sym-320396"></a>

## UE::RenderGrid::Private::FRenderGridEditor::CreateDefaultCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 141 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::CreateDefaultCommands()
```

Границы Ctags · строки 141–152

```
143 Если (GetBlueprintObj())
145   Вызывает FBlueprintEditor::CreateDefaultCommands()
147 Иначе
149   Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &FRenderGridEditor::UndoAction))
150   Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &FRenderGridEditor::RedoAction))
```

<a id="sym-320397"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetBlueprintObj

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 154 · function

```
UBlueprint * UE::RenderGrid::Private::FRenderGridEditor::GetBlueprintObj() const
```

Границы Ctags · строки 154–168

```
156 Перебор — for (UObject* Obj : GetEditingObjects())
158   Если (!IsValid(Obj))
160     Переходит к следующей итерации — continue;
162   Если (UBlueprint* Result = Cast<UBlueprint>(Obj))
164     Возвращает Result
167 Возвращает nullptr
```

<a id="sym-320398"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetGraphAppearance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 170 · function

```
FGraphAppearanceInfo UE::RenderGrid::Private::FRenderGridEditor::GetGraphAppearance(UEdGraph * InGraph) const
```

Границы Ctags · строки 170–178

```
172 Объявляет — FGraphAppearanceInfo AppearanceInfo = FBlueprintEditor::GetGraphAppearance(InGraph);
173 Если (GetBlueprintObj()->IsA(URenderGridBlueprint::StaticClass()))
175   Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_RenderGrid", "RENDER GRID")
177 Возвращает AppearanceInfo
```

<a id="sym-320399"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnActiveTabChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 180 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

Границы Ctags · строки 180–191

```
182 Если (!NewlyActivated.IsValid())
184   Объявляет — TArray<UObject*> ObjArray;
185   Вызывает Inspector->ShowDetailsForObjects(ObjArray)
187 Иначе
189   Вызывает FBlueprintEditor::OnActiveTabChanged(PreviouslyActive, NewlyActivated)
```

<a id="sym-320400"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetupGraphEditorEvents

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 193 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::SetupGraphEditorEvents(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

Границы Ctags · строки 193–198

```
195 Вызывает FBlueprintEditor::SetupGraphEditorEvents(InGraph, InEvents)
197 Записывает в InEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &FRenderGridEditor::HandleCreateGraphActionMenu)
```

<a id="sym-320401"></a>

## UE::RenderGrid::Private::FRenderGridEditor::RegisterApplicationModes

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 200 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,bool bNewlyCreated)
```

Границы Ctags · строки 200–222

```
202 Если (InBlueprints.Num() == 1)
204   Объявляет — TSharedPtr<FRenderGridEditor> ThisPtr(SharedThis(this));
207   Объявляет — TArray<TSharedRef<FApplicationMode>> TempModeList;
208   Вызывает TempModeList.Add(MakeShareable(new FRenderGridApplicationModeListing(ThisPtr)))
209   Вызывает TempModeList.Add(MakeShareable(new FRenderGridApplicationModeLogic(ThisPtr)))
211   Перебор — for (TSharedRef<FApplicationMode>& AppMode : TempModeList)
213     Вызывает AddApplicationMode(AppMode->GetModeName(), AppMode)
216   Вызывает SetCurrentMode(FRenderGridApplicationModes::ListingMode)
219   Вызывает GetEditorModeManager().SetDefaultMode(FRenderGridApplicationModes::ListingMode)
220   Вызывает GetEditorModeManager().ActivateMode(FRenderGridApplicationModes::ListingMode)
```

<a id="sym-320402"></a>

## UE::RenderGrid::Private::FRenderGridEditor::PostUndo

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 224 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::PostUndo(bool bSuccessful)
```

Границы Ctags · строки 224–235

```
226 Вызывает FBlueprintEditor::PostUndo(bSuccessful)
228 Если (URenderGridBlueprint* PreviewBlueprint = PreviewBlueprintWeakPtr.Get(); IsValid(PreviewBlueprint))
230   Вызывает PreviewBlueprint->PropagateAllPropertiesToInstances()
233 Вызывает OnRenderGridChanged().Broadcast()
234 Вызывает OnRenderGridJobsSelectionChanged().Broadcast()
```

<a id="sym-320403"></a>

## UE::RenderGrid::Private::FRenderGridEditor::PostRedo

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 237 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::PostRedo(bool bSuccessful)
```

Границы Ctags · строки 237–248

```
239 Вызывает FBlueprintEditor::PostRedo(bSuccessful)
241 Если (URenderGridBlueprint* PreviewBlueprint = PreviewBlueprintWeakPtr.Get(); IsValid(PreviewBlueprint))
243   Вызывает PreviewBlueprint->PropagateAllPropertiesToInstances()
246 Вызывает OnRenderGridChanged().Broadcast()
247 Вызывает OnRenderGridJobsSelectionChanged().Broadcast()
```

<a id="sym-320404"></a>

## UE::RenderGrid::Private::FRenderGridEditor::Compile

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 250 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::Compile()
```

Границы Ctags · строки 250–254

```
252 Вызывает DestroyInstance()
253 Вызывает FBlueprintEditor::Compile()
```

<a id="sym-320405"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetRenderGridBlueprint

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 256 · function

```
URenderGridBlueprint * UE::RenderGrid::Private::FRenderGridEditor::GetRenderGridBlueprint() const
```

Границы Ctags · строки 256–259

```
258 Возвращает Cast<URenderGridBlueprint>(GetBlueprintObj())
```

<a id="sym-320406"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 261 · function

```
URenderGrid * UE::RenderGrid::Private::FRenderGridEditor::GetInstance() const
```

Возвращает результат RenderGridWeakPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–264

```
263 Возвращает RenderGridWeakPtr.Get()
```

<a id="sym-320407"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetIsDebugging

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 266 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::SetIsDebugging(const bool bInIsDebugging)
```

Границы Ctags · строки 266–278

```
268 Если (bInIsDebugging)
270   Записывает в bIsDebugging значение true
271   Записывает в DebuggingTimeInSecondsRemaining значение TimeInSecondsToRemainDebugging
272   Вызывает GetBlueprintObj()->SetObjectBeingDebugged(GetInstance())
274 Иначе
276   Записывает в bIsDebugging значение false
```

<a id="sym-320408"></a>

## UE::RenderGrid::Private::FRenderGridEditor::IsBatchRendering

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 280 · function

```
bool UE::RenderGrid::Private::FRenderGridEditor::IsBatchRendering() const
```

Границы Ctags · строки 280–287

```
282 Если (URenderGridQueue* Queue = BatchRenderQueue.Get(); IsValid(Queue))
284   Возвращает Queue->IsCurrentlyRendering()
286 Возвращает false
```

<a id="sym-320409"></a>

## UE::RenderGrid::Private::FRenderGridEditor::IsPreviewRendering

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 289 · function

```
bool UE::RenderGrid::Private::FRenderGridEditor::IsPreviewRendering() const
```

Границы Ctags · строки 289–296

```
291 Если (URenderGridQueue* Queue = PreviewRenderQueue.Get(); IsValid(Queue))
293   Возвращает Queue->IsCurrentlyRendering()
295 Возвращает false
```

<a id="sym-320410"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetPreviewRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 298 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::SetPreviewRenderQueue(URenderGridQueue * Queue)
```

Границы Ctags · строки 298–302

```
300 Записывает в PreviewRenderQueue значение TStrongObjectPtr(Queue)
301 Вызывает SetIsDebugging(IsValid(Queue))
```

<a id="sym-320411"></a>

## UE::RenderGrid::Private::FRenderGridEditor::MarkAsModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 304 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::MarkAsModified()
```

Границы Ctags · строки 304–311

```
306 Если (URenderGridBlueprint* BlueprintObj = Cast<URenderGridBlueprint>(GetBlueprintObj()); IsValid(BlueprintObj))
308   Вызывает BlueprintObj->Modify()
309   Вызывает BlueprintObj->GetRenderGrid()->Modify()
```

<a id="sym-320412"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 313 · function

```
TArray<URenderGridJob * > UE::RenderGrid::Private::FRenderGridEditor::GetSelectedRenderGridJobs() const
```

Границы Ctags · строки 313–335

```
315 Объявляет — TArray<URenderGridJob*> SelectedJobs;
316 Если (ShouldHideUI())
318   Возвращает SelectedJobs
321 Если (URenderGrid* Grid = GetInstance(); IsValid(Grid))
323   Если (URenderGridJobSelection* JobSelection = RenderGridJobSelection.Get(); IsValid(JobSelection))
325     Перебор — for (URenderGridJob* Job : Grid->GetRenderGridJobs())
327       Если (JobSelection->SelectedRenderGridJobIds.Contains(Job->GetGuid()))
329         Вызывает SelectedJobs.Add(Job)
334 Возвращает SelectedJobs
```

<a id="sym-320413"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 337 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::SetSelectedRenderGridJobs(const TArray<URenderGridJob * > & Jobs)
```

Границы Ctags · строки 337–344

```
339 Если (URenderGridJobSelection* JobSelection = RenderGridJobSelection.Get(); IsValid(JobSelection))
341   Вызывает JobSelection->Modify()
342   Вызывает JobSelection->SetSelectedRenderGridJobs(Jobs)
```

<a id="sym-320414"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetToolkitFName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 346 · function

```
FName UE::RenderGrid::Private::FRenderGridEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "RenderGridEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–349

```
348 Возвращает FName("RenderGridEditor")
```

<a id="sym-320415"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetBaseToolkitName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 351 · function

```
FText UE::RenderGrid::Private::FRenderGridEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Render Grid Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–354

```
353 Возвращает LOCTEXT("AppLabel", "Render Grid Editor")
```

<a id="sym-320416"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetDocumentationLink

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 356 · function

```
FString UE::RenderGrid::Private::FRenderGridEditor::GetDocumentationLink() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 356–359

```
358 Возвращает FString()
```

<a id="sym-320417"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetToolkitToolTipText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 361 · function

```
FText UE::RenderGrid::Private::FRenderGridEditor::GetToolkitToolTipText() const
```

Границы Ctags · строки 361–364

```
363 Возвращает GetToolTipTextForObject(GetBlueprintObj())
```

<a id="sym-320418"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabColorScale

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 366 · function

```
FLinearColor UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.25f, 0.35f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 366–369

```
368 Возвращает FLinearColor(0.5f, 0.25f, 0.35f, 0.5f)
```

<a id="sym-320419"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabPrefix

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 371 · function

```
FString UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabPrefix() const
```

Границы Ctags · строки 371–374

```
373 Возвращает LOCTEXT("WorldCentricTabPrefix", "Render Grid ").ToString()
```

<a id="sym-320420"></a>

## UE::RenderGrid::Private::FRenderGridEditor::InitToolMenuContext

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 376 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

Передаёт управление FBlueprintEditor::InitToolMenuContext с аргументами MenuContext. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 376–379

```
378 Вызывает FBlueprintEditor::InitToolMenuContext(MenuContext)
```

<a id="sym-320421"></a>

## UE::RenderGrid::Private::FRenderGridEditor::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 381 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::Tick(float DeltaTime)
```

Границы Ctags · строки 381–434

```
383 Вызывает FBlueprintEditor::Tick(DeltaTime)
387 Если (RenderGridWeakPtr.IsStale(true))
389   Вызывает RefreshInstance()
392 Если (bRunRenderNewBatch)
394   Записывает в bRunRenderNewBatch значение false
395   Вызывает BatchRenderListAction()
398 Если (ShouldHideUI() != bPreviousShouldHideUI)
400   Записывает в bPreviousShouldHideUI значение !bPreviousShouldHideUI
401   Вызывает OnRenderGridShouldHideUIChanged().Broadcast()
404 Если (URenderGridJobSelection* JobSelection = RenderGridJobSelection.Get(); IsValid(JobSelection))
406   Если (bPreviousShouldHideUI && !PreviousSelectedRenderGridJobIds.IsEmpty())
408     Вызывает PreviousSelectedRenderGridJobIds.Empty()
409     Вызывает OnRenderGridJobsSelectionChanged().Broadcast()
411   Иначе
413     Если ((JobSelection->SelectedRenderGridJobIds.Num() != PreviousSelectedRenderGridJobIds.Num()) || (JobSelection->SelectedRenderGridJobIds.Intersect(PreviousSelectedRenderGridJobIds).Num() != PreviousSelectedRenderGridJobIds.Num()))
415       Записывает в PreviousSelectedRenderGridJobIds значение JobSelection->SelectedRenderGridJobIds
416       Вызывает OnRenderGridJobsSelectionChanged().Broadcast()
421 Если ((DebuggingTimeInSecondsRemaining > 0) && !bIsDebugging)
423   Обновляет DebuggingTimeInSecondsRemaining операцией -= с DeltaTime
424   Если (DebuggingTimeInSecondsRemaining <= 0)
426     Вызывает GetBlueprintObj()->SetObjectBeingDebugged(nullptr)
430 Если (URenderGrid* Instance = GetInstance(); IsValid(Instance))
432   Вызывает Instance->Tick(DeltaTime)
```

<a id="sym-320422"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetStatId

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 436 · function

```
TStatId UE::RenderGrid::Private::FRenderGridEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRenderGridEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 436–439

```
438 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRenderGridEditor, STATGROUP_Tickables)
```

<a id="sym-320423"></a>

## UE::RenderGrid::Private::FRenderGridEditor::RefreshInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 441 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::RefreshInstance()
```

Границы Ctags · строки 441–444

```
443 Вызывает UpdateInstance(GetRenderGridBlueprint(), true)
```

<a id="sym-320424"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnBlueprintChangedImpl

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 446 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled)
```

Границы Ctags · строки 446–460

```
448 Вызывает DestroyInstance()
450 Вызывает FBlueprintEditor::OnBlueprintChangedImpl(InBlueprint, bIsJustBeingCompiled)
452 Если (InBlueprint)
454   Вызывает RefreshInstance()
455   Если (URenderGridBlueprint* RenderGridBlueprint = Cast<URenderGridBlueprint>(InBlueprint); IsValid(RenderGridBlueprint))
457     Вызывает RenderGridBlueprint->PropagateAllPropertiesToInstances()
```

<a id="sym-320425"></a>

## UE::RenderGrid::Private::FRenderGridEditor::AddReferencedObjects

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 462 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 462–470

```
464 Вызывает FBlueprintEditor::AddReferencedObjects(Collector)
466 Если (URenderGrid* Instance = RenderGridWeakPtr.Get(); IsValid(Instance))
468   Вызывает Collector.AddReferencedObject(RenderGridWeakPtr)
```

<a id="sym-320426"></a>

## UE::RenderGrid::Private::FRenderGridEditor::NotifyPreChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 472 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

Границы Ctags · строки 472–480

```
474 Вызывает FBlueprintEditor::NotifyPreChange(PropertyAboutToChange)
476 Если (URenderGridBlueprint* RenderGridBlueprint = GetRenderGridBlueprint())
478   Вызывает RenderGridBlueprint->Modify()
```

<a id="sym-320427"></a>

## UE::RenderGrid::Private::FRenderGridEditor::NotifyPostChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 482 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Передаёт управление FBlueprintEditor::NotifyPostChange с аргументами PropertyChangedEvent, PropertyThatChanged. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 482–485

```
484 Вызывает FBlueprintEditor::NotifyPostChange(PropertyChangedEvent, PropertyThatChanged)
```

<a id="sym-320428"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnFinishedChangingProperties

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 487 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Границы Ctags · строки 487–487

```
487 Пустое тело функции.
```

<a id="sym-320429"></a>

## UE::RenderGrid::Private::FRenderGridEditor::BindCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 489 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::BindCommands()
```

Границы Ctags · строки 489–497

```
491 Объявляет — const FRenderGridEditorCommands& Commands = FRenderGridEditorCommands::Get();
493 Вызывает ToolkitCommands->MapAction(Commands.AddJob, FExecuteAction::CreateSP(this, &FRenderGridEditor::AddJobAction))
494 Вызывает ToolkitCommands->MapAction(Commands.DuplicateJob, FExecuteAction::CreateSP(this, &FRenderGridEditor::DuplicateJobAction))
495 Вызывает ToolkitCommands->MapAction(Commands.DeleteJob, FExecuteAction::CreateSP(this, &FRenderGridEditor::DeleteJobAction))
496 Вызывает ToolkitCommands->MapAction(Commands.BatchRenderList, FExecuteAction::CreateSP(this, &FRenderGridEditor::BatchRenderListAction))
```

<a id="sym-320430"></a>

## UE::RenderGrid::Private::FRenderGridEditor::AddJobAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 499 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::AddJobAction()
```

Границы Ctags · строки 499–516

```
501 Если (URenderGrid* Instance = GetInstance(); IsValid(Instance))
503   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddJob", "Add Job"));
504   Вызывает MarkAsModified()
506   Если (URenderGridBlueprint* PreviewBlueprint = PreviewBlueprintWeakPtr.Get(); IsValid(PreviewBlueprint))
508     Если (URenderGridJob* Job = PreviewBlueprint->GetRenderGrid()->CreateAndAddNewRenderGridJob(); IsValid(Job))
510       Вызывает PreviewBlueprint->PropagateJobsToInstances()
511       Вызывает OnRenderGridJobCreated().Broadcast(Job)
512       Вызывает OnRenderGridChanged().Broadcast()
```

<a id="sym-320431"></a>

## UE::RenderGrid::Private::FRenderGridEditor::DuplicateJobAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 518 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::DuplicateJobAction()
```

Границы Ctags · строки 518–541

```
520 Объявляет — TArray<URenderGridJob*> SelectedJobs = GetSelectedRenderGridJobs();
521 Если (SelectedJobs.Num() <= 0)
523   Завершает вызов без значения
526 Если (URenderGrid* Instance = GetInstance(); IsValid(Instance))
528   Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateJob", "Duplicate Job"));
529   Вызывает MarkAsModified()
531   Если (URenderGridBlueprint* PreviewBlueprint = PreviewBlueprintWeakPtr.Get(); IsValid(PreviewBlueprint))
533     Перебор — for (URenderGridJob* SelectedJob : SelectedJobs)
535       Вызывает PreviewBlueprint->GetRenderGrid()->DuplicateAndAddRenderGridJob(SelectedJob)
537     Вызывает PreviewBlueprint->PropagateJobsToInstances()
538     Вызывает OnRenderGridChanged().Broadcast()
```

<a id="sym-320432"></a>

## UE::RenderGrid::Private::FRenderGridEditor::DeleteJobAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 543 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::DeleteJobAction()
```

Границы Ctags · строки 543–566

```
545 Объявляет — TArray<URenderGridJob*> SelectedJobs = GetSelectedRenderGridJobs();
546 Если (SelectedJobs.Num() <= 0)
548   Завершает вызов без значения
551 Если (URenderGrid* Instance = GetInstance(); IsValid(Instance))
553   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteJob", "Delete Job"));
554   Вызывает MarkAsModified()
556   Если (URenderGridBlueprint* PreviewBlueprint = PreviewBlueprintWeakPtr.Get(); IsValid(PreviewBlueprint))
558     Перебор — for (URenderGridJob* SelectedJob : SelectedJobs)
560       Вызывает PreviewBlueprint->GetRenderGrid()->RemoveRenderGridJob(SelectedJob)
562     Вызывает PreviewBlueprint->PropagateJobsToInstances()
563     Вызывает OnRenderGridChanged().Broadcast()
```

<a id="sym-320433"></a>

## UE::RenderGrid::Private::FRenderGridEditor::BatchRenderListAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 568 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::BatchRenderListAction()
```

Границы Ctags · строки 568–594

```
570 Если (!CanCurrentlyRender())
572   Записывает в bRunRenderNewBatch значение true
573   Завершает вызов без значения
576 Если (URenderGrid* Instance = GetInstance(); IsValid(Instance))
578   Если (URenderGridQueue* RenderQueue = Instance->Render(); IsValid(RenderQueue))
580     Записывает в BatchRenderQueue значение TStrongObjectPtr(RenderQueue)
582     Объявляет — TWeakPtr<FRenderGridEditor> ThisWeakPtr = SharedThis(this);
583     Вызывает RenderQueue->OnExecuteFinished().AddLambda([ThisWeakPtr](URenderGridQueue* Queue, bool bSuccess) { if (const TSharedPtr<FRenderGridEditor> This = ThisWeakPtr.Pin()) { This->OnBatchRenderListActionFinished(); } })
591     Вызывает SetIsDebugging(true)
```

<a id="sym-320434"></a>

## UE::RenderGrid::Private::FRenderGridEditor::BatchRenderListAction::__anon68d98b410102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 584 · function

```
UE::RenderGrid::Private::FRenderGridEditor::BatchRenderListAction::__anon68d98b410102(URenderGridQueue* Queue, bool bSuccess)
```

Лямбда AST · строки 584–589

```
583 Захват лямбды — [ThisWeakPtr]
585 Если (const TSharedPtr<FRenderGridEditor> This = ThisWeakPtr.Pin())
587   Вызывает This->OnBatchRenderListActionFinished()
```

<a id="sym-320435"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnBatchRenderListActionFinished

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 596 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::OnBatchRenderListActionFinished()
```

Границы Ctags · строки 596–600

```
598 Записывает в BatchRenderQueue значение nullptr
599 Вызывает SetIsDebugging(false)
```

<a id="sym-320436"></a>

## UE::RenderGrid::Private::FRenderGridEditor::UndoAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 602 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::UndoAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 602–605

```
604 Вызывает GEditor->UndoTransaction()
```

<a id="sym-320437"></a>

## UE::RenderGrid::Private::FRenderGridEditor::RedoAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 607 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::RedoAction()
```

Передаёт управление GEditor->RedoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 607–610

```
609 Вызывает GEditor->RedoTransaction()
```

<a id="sym-320438"></a>

## UE::RenderGrid::Private::FRenderGridEditor::ExtendMenu

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 612 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::ExtendMenu()
```

Границы Ctags · строки 612–627

```
614 Если (MenuExtender.IsValid())
616   Вызывает RemoveMenuExtender(MenuExtender)
617   Вызывает MenuExtender.Reset()
620 Записывает в MenuExtender значение MakeShareable(new FExtender)
622 Вызывает AddMenuExtender(MenuExtender)
625 Объявляет — IRenderGridEditorModule& RenderGridEditorModule = IRenderGridEditorModule::Get();
626 Вызывает AddMenuExtender(RenderGridEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-320439"></a>

## UE::RenderGrid::Private::FRenderGridEditor::ExtendToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 629 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::ExtendToolbar()
```

Границы Ctags · строки 629–651

```
632 Если (ToolbarExtender.IsValid())
634   Вызывает RemoveToolbarExtender(ToolbarExtender)
635   Вызывает ToolbarExtender.Reset()
638 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
640 Вызывает AddToolbarExtender(ToolbarExtender)
642 Объявляет — IRenderGridEditorModule& RenderGridEditorModule = IRenderGridEditorModule::Get();
643 Вызывает AddToolbarExtender(RenderGridEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
645 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FRenderGridEditor::FillToolbar) )
```

<a id="sym-320440"></a>

## UE::RenderGrid::Private::FRenderGridEditor::FillToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 653 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

Границы Ctags · строки 653–660

```
655 Вызывает ToolbarBuilder.BeginSection("Common")
657 Вызывает ToolbarBuilder.AddToolBarButton(FRenderGridEditorCommands::Get().BatchRenderList, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.OpenCinematic"))
659 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-320441"></a>

## UE::RenderGrid::Private::FRenderGridEditor::DestroyInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 662 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::DestroyInstance()
```

Границы Ctags · строки 662–677

```
664 Если (URenderGrid* Instance = RenderGridWeakPtr.Get(); IsValid(Instance))
667   Вызывает Instance->EndEditor()
670 Если (URenderGridBlueprint* PreviewBlueprint = PreviewBlueprintWeakPtr.Get(); IsValid(PreviewBlueprint))
672   Вызывает PreviewBlueprint->Save()
675 Вызывает RenderGridWeakPtr.Reset()
676 Вызывает PreviewBlueprintWeakPtr.Reset()
```

<a id="sym-320442"></a>

## UE::RenderGrid::Private::FRenderGridEditor::UpdateInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 679 · function

```
void UE::RenderGrid::Private::FRenderGridEditor::UpdateInstance(UBlueprint * InBlueprint,bool bInForceFullUpdate)
```

Границы Ctags · строки 679–714

```
682 Если ((InBlueprint != PreviewBlueprintWeakPtr.Get()) || bInForceFullUpdate)
685   Вызывает DestroyInstance()
688   Записывает в PreviewBlueprintWeakPtr значение Cast<URenderGridBlueprint>(InBlueprint)
690   Объявляет — URenderGrid* RenderGrid = nullptr;
691   Если (URenderGridBlueprint* PreviewBlueprint = PreviewBlueprintWeakPtr.Get(); IsValid(PreviewBlueprint) && IsValid(PreviewBlueprint->GeneratedClass))
693     Вызывает PreviewBlueprint->Load()
694     Объявляет — FMakeClassSpawnableOnScope TemporarilySpawnable(PreviewBlueprint->GeneratedClass);
695     Записывает в RenderGrid значение NewObject<URenderGrid>(PreviewScene.GetWorld(), PreviewBlueprint->GeneratedClass)
699   Вызывает GetBlueprintObj()->SetObjectBeingDebugged(bIsDebugging ? RenderGrid : nullptr)
702   Записывает в RenderGridWeakPtr значение RenderGrid
705   Вызывает OnRenderGridChanged().Broadcast()
706   Вызывает OnRenderGridJobsSelectionChanged().Broadcast()
709   Если (IsValid(RenderGrid))
711     Вызывает RenderGrid->BeginEditor()
```

<a id="sym-320443"></a>

## UE::RenderGrid::Private::FRenderGridEditor::HandleCreateGraphActionMenu

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.cpp, строка 716 · function

```
FActionMenuContent UE::RenderGrid::Private::FRenderGridEditor::HandleCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

Возвращает результат OnCreateGraphActionMenu с аргументами InGraph, InNodePosition, InDraggedPins, bAutoExpand, InOnMenuClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 716–719

```
718 Возвращает OnCreateGraphActionMenu(InGraph, InNodePosition, InDraggedPins, bAutoExpand, InOnMenuClosed)
```

<a id="sym-320444"></a>

## URenderGridJobSelection::URenderGridJobSelection

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 34 · prototype

```
URenderGridJobSelection::URenderGridJobSelection()
```

[Разбор связанной реализации](symbols-0321.md#sym-320391)

<a id="sym-320445"></a>

## URenderGridJobSelection::SetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 37 · prototype

```
bool URenderGridJobSelection::SetSelectedRenderGridJobs(const TArray<URenderGridJob * > & Jobs)
```

[Разбор связанной реализации](symbols-0321.md#sym-320392)

Комментарий исходника

```
Sets the new job selection. Returns true if it is different from the previous selection, returns false if it was exactly the same.
```

<a id="sym-320446"></a>

## UE::RenderGrid::Private::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 48 · prototype

```
UE::RenderGrid::Private::DECLARE_MULTICAST_DELEGATE_TwoParams(FRenderGridEditorClosed,const UE::RenderGrid::IRenderGridEditor *,URenderGridBlueprint *)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FRenderGridEditorClosed,const UE::RenderGrid::IRenderGridEditor *,URenderGridBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-320447"></a>

## UE::RenderGrid::Private::FRenderGridEditor::InitRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 66 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::InitRenderGridEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,URenderGridBlueprint * InRenderGridBlueprint)
```

[Разбор связанной реализации](symbols-0321.md#sym-320393)

<a id="sym-320448"></a>

## UE::RenderGrid::Private::FRenderGridEditor::FRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 69 · prototype

```
UE::RenderGrid::Private::FRenderGridEditor::FRenderGridEditor()
```

[Разбор связанной реализации](symbols-0321.md#sym-320394)

<a id="sym-320449"></a>

## UE::RenderGrid::Private::FRenderGridEditor::CreateDefaultCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 73 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-0321.md#sym-320396)

Комментарий исходника

```
~ Begin FBlueprintEditor Interface
```

<a id="sym-320450"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetBlueprintObj

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 74 · prototype

```
UBlueprint * UE::RenderGrid::Private::FRenderGridEditor::GetBlueprintObj() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320397)

<a id="sym-320451"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetGraphAppearance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 75 · prototype

```
FGraphAppearanceInfo UE::RenderGrid::Private::FRenderGridEditor::GetGraphAppearance(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320398)

<a id="sym-320452"></a>

## UE::RenderGrid::Private::FRenderGridEditor::IsInAScriptingMode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 76 · function

```
bool UE::RenderGrid::Private::FRenderGridEditor::IsInAScriptingMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-320453"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnActiveTabChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 77 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-0321.md#sym-320399)

<a id="sym-320454"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetupGraphEditorEvents

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 78 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::SetupGraphEditorEvents(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

[Разбор связанной реализации](symbols-0321.md#sym-320400)

<a id="sym-320455"></a>

## UE::RenderGrid::Private::FRenderGridEditor::RegisterApplicationModes

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 79 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,bool bNewlyCreated=false)
```

[Разбор связанной реализации](symbols-0321.md#sym-320401)

<a id="sym-320456"></a>

## UE::RenderGrid::Private::FRenderGridEditor::PostUndo

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 80 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::PostUndo(bool bSuccessful)
```

[Разбор связанной реализации](symbols-0321.md#sym-320402)

<a id="sym-320457"></a>

## UE::RenderGrid::Private::FRenderGridEditor::PostRedo

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 81 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::PostRedo(bool bSuccessful)
```

[Разбор связанной реализации](symbols-0321.md#sym-320403)

<a id="sym-320458"></a>

## UE::RenderGrid::Private::FRenderGridEditor::Compile

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 82 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::Compile()
```

[Разбор связанной реализации](symbols-0321.md#sym-320404)

<a id="sym-320459"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetRenderGridBlueprint

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 86 · prototype

```
URenderGridBlueprint * UE::RenderGrid::Private::FRenderGridEditor::GetRenderGridBlueprint() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320405)

Комментарий исходника

```
~ Begin IRenderGridEditor Interface
```

<a id="sym-320460"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 87 · prototype

```
URenderGrid * UE::RenderGrid::Private::FRenderGridEditor::GetInstance() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320406)

<a id="sym-320461"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetIsDebugging

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 88 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::SetIsDebugging(const bool bInIsDebugging)
```

[Разбор связанной реализации](symbols-0321.md#sym-320407)

<a id="sym-320462"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetRenderGridToolbarBuilder

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 89 · function

```
TSharedPtr<FRenderGridBlueprintEditorToolbar> UE::RenderGrid::Private::FRenderGridEditor::GetRenderGridToolbarBuilder()
```

AST · строки 89–89

```
89 Возвращает RenderGridToolbar
```

<a id="sym-320463"></a>

## UE::RenderGrid::Private::FRenderGridEditor::IsBatchRendering

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 90 · prototype

```
bool UE::RenderGrid::Private::FRenderGridEditor::IsBatchRendering() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320408)

<a id="sym-320464"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetBatchRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 91 · function

```
URenderGridQueue * UE::RenderGrid::Private::FRenderGridEditor::GetBatchRenderQueue() const
```

Возвращает результат BatchRenderQueue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает BatchRenderQueue.Get()
```

<a id="sym-320465"></a>

## UE::RenderGrid::Private::FRenderGridEditor::IsPreviewRendering

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 92 · prototype

```
bool UE::RenderGrid::Private::FRenderGridEditor::IsPreviewRendering() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320409)

<a id="sym-320466"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetPreviewRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 93 · function

```
URenderGridQueue * UE::RenderGrid::Private::FRenderGridEditor::GetPreviewRenderQueue() const
```

Возвращает результат PreviewRenderQueue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает PreviewRenderQueue.Get()
```

<a id="sym-320467"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetPreviewRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 94 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::SetPreviewRenderQueue(URenderGridQueue * Queue)
```

[Разбор связанной реализации](symbols-0321.md#sym-320410)

<a id="sym-320468"></a>

## UE::RenderGrid::Private::FRenderGridEditor::MarkAsModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 95 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::MarkAsModified()
```

[Разбор связанной реализации](symbols-0321.md#sym-320411)

<a id="sym-320469"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 96 · prototype

```
TArray<URenderGridJob * > UE::RenderGrid::Private::FRenderGridEditor::GetSelectedRenderGridJobs() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320412)

<a id="sym-320470"></a>

## UE::RenderGrid::Private::FRenderGridEditor::SetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 97 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::SetSelectedRenderGridJobs(const TArray<URenderGridJob * > & Jobs)
```

[Разбор связанной реализации](symbols-0321.md#sym-320413)

<a id="sym-320471"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetToolkitFName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 101 · prototype

```
FName UE::RenderGrid::Private::FRenderGridEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320414)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-320472"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetBaseToolkitName

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 102 · prototype

```
FText UE::RenderGrid::Private::FRenderGridEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320415)

<a id="sym-320473"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetDocumentationLink

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 103 · prototype

```
FString UE::RenderGrid::Private::FRenderGridEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320416)

<a id="sym-320474"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetToolkitToolTipText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 104 · prototype

```
FText UE::RenderGrid::Private::FRenderGridEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320417)

<a id="sym-320475"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabColorScale

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 105 · prototype

```
FLinearColor UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320418)

<a id="sym-320476"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabPrefix

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 106 · prototype

```
FString UE::RenderGrid::Private::FRenderGridEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320419)

<a id="sym-320477"></a>

## UE::RenderGrid::Private::FRenderGridEditor::InitToolMenuContext

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 107 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0321.md#sym-320420)

<a id="sym-320478"></a>

## UE::RenderGrid::Private::FRenderGridEditor::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 111 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0321.md#sym-320421)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-320479"></a>

## UE::RenderGrid::Private::FRenderGridEditor::GetStatId

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 112 · prototype

```
TStatId UE::RenderGrid::Private::FRenderGridEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320422)

<a id="sym-320480"></a>

## UE::RenderGrid::Private::FRenderGridEditor::RefreshInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 116 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::RefreshInstance()
```

[Разбор связанной реализации](symbols-0321.md#sym-320423)

Комментарий исходника

```
Immediately rebuilds the render grid instance that is being shown in the editor.
```

<a id="sym-320481"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnBlueprintChangedImpl

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 120 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled=false)
```

[Разбор связанной реализации](symbols-0321.md#sym-320424)

Комментарий исходника

```
Called whenever the blueprint is structurally changed.
```

<a id="sym-320482"></a>

## UE::RenderGrid::Private::FRenderGridEditor::AddReferencedObjects

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 124 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0321.md#sym-320425)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-320483"></a>

## UE::RenderGrid::Private::FRenderGridEditor::NotifyPreChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 128 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0321.md#sym-320426)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-320484"></a>

## UE::RenderGrid::Private::FRenderGridEditor::NotifyPostChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 129 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0321.md#sym-320427)

<a id="sym-320485"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnFinishedChangingProperties

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 130 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0321.md#sym-320428)

<a id="sym-320486"></a>

## UE::RenderGrid::Private::FRenderGridEditor::BindCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 135 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0321.md#sym-320429)

Комментарий исходника

```
Binds the FRenderGridEditorCommands commands to functions in this editor.
```

<a id="sym-320487"></a>

## UE::RenderGrid::Private::FRenderGridEditor::AddJobAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 138 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::AddJobAction()
```

[Разбор связанной реализации](symbols-0321.md#sym-320430)

Комментарий исходника

```
Creates and adds a new render grid job.
```

<a id="sym-320488"></a>

## UE::RenderGrid::Private::FRenderGridEditor::DuplicateJobAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 141 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::DuplicateJobAction()
```

[Разбор связанной реализации](symbols-0321.md#sym-320431)

Комментарий исходника

```
Duplicates the selected render grid job(s).
```

<a id="sym-320489"></a>

## UE::RenderGrid::Private::FRenderGridEditor::DeleteJobAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 144 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::DeleteJobAction()
```

[Разбор связанной реализации](symbols-0321.md#sym-320432)

Комментарий исходника

```
Removes the currently selected render grid job(s).
```

<a id="sym-320490"></a>

## UE::RenderGrid::Private::FRenderGridEditor::BatchRenderListAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 147 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::BatchRenderListAction()
```

[Разбор связанной реализации](symbols-0321.md#sym-320433)

Комментарий исходника

```
Renders all the currently enabled render grid jobs.
```

<a id="sym-320491"></a>

## UE::RenderGrid::Private::FRenderGridEditor::OnBatchRenderListActionFinished

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 150 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::OnBatchRenderListActionFinished()
```

[Разбор связанной реализации](symbols-0321.md#sym-320435)

Комментарий исходника

```
The callback for when the batch render list action finishes.
```

<a id="sym-320492"></a>

## UE::RenderGrid::Private::FRenderGridEditor::UndoAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 153 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::UndoAction()
```

[Разбор связанной реализации](symbols-0321.md#sym-320436)

Комментарий исходника

```
Undo the last action.
```

<a id="sym-320493"></a>

## UE::RenderGrid::Private::FRenderGridEditor::RedoAction

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 156 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::RedoAction()
```

[Разбор связанной реализации](symbols-0321.md#sym-320437)

Комментарий исходника

```
Redo the last action that was undone.
```

<a id="sym-320494"></a>

## UE::RenderGrid::Private::FRenderGridEditor::ExtendMenu

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 160 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0321.md#sym-320438)

Комментарий исходника

```
Extends the menu.
```

<a id="sym-320495"></a>

## UE::RenderGrid::Private::FRenderGridEditor::ExtendToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 163 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0321.md#sym-320439)

Комментарий исходника

```
Extends the toolbar.
```

<a id="sym-320496"></a>

## UE::RenderGrid::Private::FRenderGridEditor::FillToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 166 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0321.md#sym-320440)

Комментарий исходника

```
Fills the toolbar with content.
```

<a id="sym-320497"></a>

## UE::RenderGrid::Private::FRenderGridEditor::DestroyInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 169 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::DestroyInstance()
```

[Разбор связанной реализации](symbols-0321.md#sym-320441)

Комментарий исходника

```
Destroy the render grid instance that is currently visible in the editor.
```

<a id="sym-320498"></a>

## UE::RenderGrid::Private::FRenderGridEditor::UpdateInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 172 · prototype

```
void UE::RenderGrid::Private::FRenderGridEditor::UpdateInstance(UBlueprint * InBlueprint,bool bInForceFullUpdate)
```

[Разбор связанной реализации](symbols-0321.md#sym-320442)

Комментарий исходника

```
Makes a newly compiled/opened render grid instance visible in the editor.
```

<a id="sym-320499"></a>

## UE::RenderGrid::Private::FRenderGridEditor::HandleCreateGraphActionMenu

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditor.h, строка 175 · prototype

```
FActionMenuContent UE::RenderGrid::Private::FRenderGridEditor::HandleCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0321.md#sym-320443)

Комментарий исходника

```
Wraps the normal blueprint editor's action menu creation callback.
```

<a id="sym-320500"></a>

## SBlueprintModeSeparator::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 26 · function

```
SBlueprintModeSeparator::SLATE_BEGIN_ARGS(SBlueprintModeSeparator)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-320501"></a>

## SBlueprintModeSeparator::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 27 · function

```
SBlueprintModeSeparator::SLATE_END_ARGS()
```

Границы Ctags · строки 27–36

```
31 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("BlueprintEditor.PipelineSeparator")) .Padding(0.0f) )
```

<a id="sym-320502"></a>

## SBlueprintModeSeparator::ComputeDesiredSize

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 39 · function

```
FVector2D SBlueprintModeSeparator::ComputeDesiredSize(float) const
```

AST · строки 39–44

```
41 Объявляет — constexpr float Height = 20.0f;
42 Объявляет — constexpr float Thickness = 16.0f;
43 Возвращает FVector2D(Thickness, Height)
```

<a id="sym-320503"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FRenderGridBlueprintEditorToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 51 · function

```
UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FRenderGridBlueprintEditorToolbar(TSharedPtr<IRenderGridEditor> & InRenderGridEditor)
```

Границы Ctags · строки 51–53

```
53 Пустое тело функции.
```

<a id="sym-320504"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddRenderGridBlueprintEditorModesToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 55 · function

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddRenderGridBlueprintEditorModesToolbar(TSharedPtr<FExtender> Extender)
```

Границы Ctags · строки 55–65

```
57 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
59   Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, BlueprintEditor->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FRenderGridBlueprintEditorToolbar::FillRenderGridBlueprintEditorModesToolbar))
```

<a id="sym-320505"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddListingModeToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 67 · function

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddListingModeToolbar(UToolMenu * InMenu)
```

Границы Ctags · строки 67–93

```
69 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Tools");
71 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
73 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( FRenderGridEditorCommands::Get().AddJob, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") ))
80 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( FRenderGridEditorCommands::Get().DuplicateJob, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate") ))
87 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( FRenderGridEditorCommands::Get().DeleteJob, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Minus") ))
```

<a id="sym-320506"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddLogicModeToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 95 · function

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddLogicModeToolbar(UToolMenu * InMenu)
```

Границы Ctags · строки 95–100

```
97 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Tools");
99 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
```

<a id="sym-320507"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FillRenderGridBlueprintEditorModesToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.cpp, строка 102 · function

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FillRenderGridBlueprintEditorModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

Границы Ctags · строки 102–148

```
104 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
106   Объявляет — UBlueprint* BlueprintObj = BlueprintEditor->GetBlueprintObj();
107   Если (!BlueprintObj || (!FBlueprintEditorUtils::IsLevelScriptBlueprint(BlueprintObj) && !FBlueprintEditorUtils::IsInterfaceBlueprint(BlueprintObj) && !BlueprintObj->bIsNewlyCreated))
109     Объявляет — TAttribute<FName> GetActiveMode(BlueprintEditor.ToSharedRef(), &FBlueprintEditor::GetCurrentMode);
110     Объявляет — FOnModeChangeRequested SetActiveMode = FOnModeChangeRequested::CreateSP(BlueprintEditor.ToSharedRef(), &FBlueprintEditor::SetCurrentMode);
113     Вызывает BlueprintEditor->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(4.0f, 1.0f)))
115     Вызывает BlueprintEditor->AddToolbarWidget( SNew(SModeWidget, FRenderGridApplicationModes::GetLocalizedMode(FRenderGridApplicationModes::ListingMode), FRenderGridApplicationModes::ListingMode) .OnGetActiveMode(GetActiveMode) .OnSetActiveMode(SetActiveMode) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("ListingModeButtonTooltip", "Switch to Job Listing Mode"), nullptr, TEXT("Shared/Editors/BlueprintEditor"), TEXT("ListingMode"))) .IconImage(FAppStyle::GetBrush("BTEditor.Graph.NewTask")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ListingMode"))) )
128     Вызывает BlueprintEditor->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(10.0f, 1.0f)))
130     Вызывает BlueprintEditor->AddToolbarWidget( SNew(SModeWidget, FRenderGridApplicationModes::GetLocalizedMode(FRenderGridApplicationModes::LogicMode), FRenderGridApplicationModes::LogicMode) .OnGetActiveMode(GetActiveMode) .OnSetActiveMode(SetActiveMode) .CanBeSelected(BlueprintEditor.Get(), &FBlueprintEditor::IsEditingSingleBlueprint) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("LogicModeButtonTooltip", "Switch to Logic Editing Mode"), nullptr, TEXT("Shared/Editors/BlueprintEditor"), TEXT("GraphMode"))) .IconImage(FAppStyle::GetBrush("Icons.Blueprint")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("LogicMode"))) )
145     Вызывает BlueprintEditor->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(10.0f, 1.0f)))
```

<a id="sym-320508"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FRenderGridBlueprintEditorToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.h, строка 26 · prototype

```
UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FRenderGridBlueprintEditorToolbar(TSharedPtr<IRenderGridEditor> & InRenderGridEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320503)

<a id="sym-320509"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddRenderGridBlueprintEditorModesToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.h, строка 29 · prototype

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddRenderGridBlueprintEditorModesToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0321.md#sym-320504)

Комментарий исходника

```
Adds the mode-switch UI to the editor.
```

<a id="sym-320510"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddListingModeToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.h, строка 32 · prototype

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddListingModeToolbar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0321.md#sym-320505)

Комментарий исходника

```
Adds the toolbar for the listing mode to the editor.
```

<a id="sym-320511"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddLogicModeToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.h, строка 35 · prototype

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::AddLogicModeToolbar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0321.md#sym-320506)

Комментарий исходника

```
Adds the toolbar for the logic mode to the editor.
```

<a id="sym-320512"></a>

## UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FillRenderGridBlueprintEditorModesToolbar

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/Toolkit/RenderGridEditorToolbar.h, строка 39 · prototype

```
void UE::RenderGrid::Private::FRenderGridBlueprintEditorToolbar::FillRenderGridBlueprintEditorModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0321.md#sym-320507)

Комментарий исходника

```
Creates the mode-switch UI.
```

<a id="sym-320513"></a>

## SRenderGridDragHandle::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridDragHandle.h, строка 23 · function

```
SRenderGridDragHandle::SLATE_BEGIN_ARGS(SRenderGridDragHandle)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-320514"></a>

## SRenderGridDragHandle::SLATE_ARGUMENT

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridDragHandle.h, строка 24 · function

```
SRenderGridDragHandle::SLATE_ARGUMENT(TSharedPtr<DragDropWidgetType>,Widget)
```

Границы Ctags · строки 24–46

```
29 Записывает в WidgetWeakPtr значение InArgs._Widget
30 Записывает в Item значение MoveTemp(InItem)
31 Операция — ChildSlot [ SNew(SBox) .WidthOverride(25.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] ]
```

<a id="sym-320515"></a>

## SRenderGridDragHandle::OnMouseButtonDown

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridDragHandle.h, строка 48 · function

```
FReply SRenderGridDragHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 48–51

```
50 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-320516"></a>

## SRenderGridDragHandle::OnDragDetected

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridDragHandle.h, строка 53 · function

```
FReply SRenderGridDragHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 53–63

```
55 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
57   Если (const TSharedPtr<FDragDropOperation> DragDropOp = CreateDragDropOperation())
59     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
62 Возвращает FReply::Unhandled()
```

<a id="sym-320517"></a>

## SRenderGridDragHandle::CreateDragDropOperation

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridDragHandle.h, строка 65 · function

```
TSharedPtr<FDragDropOperation> SRenderGridDragHandle::CreateDragDropOperation()
```

AST · строки 65–74

```
67 Если (const TSharedPtr<DragDropWidgetType> Widget = WidgetWeakPtr.Pin())
69   Объявляет — TSharedPtr<DragDropType> DragDropOperation = MakeShared<DragDropType>(Widget, Item);
70   Вызывает DragDropOperation->Construct()
71   Возвращает DragDropOperation
73 Возвращает nullptr
```

<a id="sym-320518"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.cpp, строка 15 · function

```
void UE::RenderGrid::Private::SRenderGridEditableTextBlock::Tick(const FGeometry &,const double,const float)
```

Границы Ctags · строки 15–25

```
17 Если (bNeedsRename)
19   Если (TextBlock)
21     Вызывает TextBlock->EnterEditingMode()
23   Записывает в bNeedsRename значение false
```

<a id="sym-320519"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.cpp, строка 29 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridEditableTextBlock::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 29–69

```
31 Записывает в bNeedsRename значение false
32 Записывает в OnTextCommittedDelegate значение InArgs._OnTextCommitted
34 Вызывает SetText(InArgs._Text)
36 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Text block .FillWidth(1.f) .VAlign(VAlign_Fill) .Padding(2.f) [ SAssignNew(TextBlock, SInlineEditableTextBlock) .Text(Text) .OnTextCommitted(this, &SRenderGridEditableTextBlock::OnTextBlockCommitted) ] + SHorizontalBox::Slot() // Button .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .OnClicked_Lambda([this]() { bNeedsRename = true; return FReply::Handled(); }) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Pencil /*fa-pencil*/) ] ] ]
```

<a id="sym-320520"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::Construct::__anonc6b8de040102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.cpp, строка 58 · function

```
UE::RenderGrid::Private::SRenderGridEditableTextBlock::Construct::__anonc6b8de040102()
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [this]
59 Записывает в bNeedsRename значение true
60 Возвращает FReply::Handled()
```

<a id="sym-320521"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.cpp, строка 73 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText(TAttribute<FText> InText)
```

Границы Ctags · строки 73–76

```
75 Вызывает SetText(InText.IsSet() ? InText.Get() : FText())
```

<a id="sym-320522"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.cpp, строка 78 · function

```
void UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText(const FText & InText)
```

Границы Ctags · строки 78–86

```
80 Записывает в Text значение InText
82 Если (TextBlock.IsValid())
84   Вызывает TextBlock->SetText(Text)
```

<a id="sym-320523"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::OnTextBlockCommitted

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.cpp, строка 88 · function

```
void UE::RenderGrid::Private::SRenderGridEditableTextBlock::OnTextBlockCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

Границы Ctags · строки 88–95

```
90 Вызывает SetText(InLabel)
91 Если (OnTextCommittedDelegate.IsBound())
93   Вызывает SetText(OnTextCommittedDelegate.Execute(InLabel, InCommitInfo))
```

<a id="sym-320524"></a>

## UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 12 · prototype

```
UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnRenderGridEditableTextBlockTextCommitted,const FText &,ETextCommit::Type)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnRenderGridEditableTextBlockTextCommitted,const FText &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-320525"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 20 · function

```
UE::RenderGrid::Private::SRenderGridEditableTextBlock::SLATE_BEGIN_ARGS(SRenderGridEditableTextBlock)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-320526"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::SLATE_ATTRIBUTE

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 21 · prototype

```
UE::RenderGrid::Private::SRenderGridEditableTextBlock::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-320527"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 26 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditableTextBlock::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-320528"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::GetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 33 · function

```
const FText & UE::RenderGrid::Private::SRenderGridEditableTextBlock::GetText() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Text
```

<a id="sym-320529"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 37 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText(TAttribute<FText> InText)
```

Комментарий исходника

```
Sets the text for this text block
```

<a id="sym-320530"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 40 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditableTextBlock::SetText(const FText & InText)
```

[Разбор связанной реализации](symbols-0321.md#sym-320522)

Комментарий исходника

```
Sets the text for this text block
```

<a id="sym-320531"></a>

## UE::RenderGrid::Private::SRenderGridEditableTextBlock::OnTextBlockCommitted

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridEditableTextBlock.h, строка 43 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditableTextBlock::OnTextBlockCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0321.md#sym-320523)

<a id="sym-320532"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.cpp, строка 19 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 19–55

```
21 Записывает в FolderPath значение InArgs._FolderPath
22 Записывает в OnTextCommittedDelegate значение InArgs._OnTextCommitted
24 Вызывает SetText(InArgs._Text)
26 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Text block .FillWidth(1.f) .VAlign(VAlign_Fill) .Padding(2.f) [ SAssignNew(TextBlock, SInlineEditableTextBlock) .IsEnabled(false) .Text(Text) ] + SHorizontalBox::Slot() // Button .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .OnClicked(this, &SRenderGridFileSelectorTextBlock::OnOpenDirectoryDialog) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Folder_Open /*fa-folder-open*/) ] ] ]
```

<a id="sym-320533"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.cpp, строка 59 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText(TAttribute<FText> InText)
```

Границы Ctags · строки 59–62

```
61 Вызывает SetText(InText.IsSet() ? InText.Get() : FText())
```

<a id="sym-320534"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.cpp, строка 64 · function

```
void UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText(const FText & InText)
```

Границы Ctags · строки 64–72

```
66 Записывает в Text значение InText
68 Если (TextBlock.IsValid())
70   Вызывает TextBlock->SetText(Text)
```

<a id="sym-320535"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::OnOpenDirectoryDialog

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.cpp, строка 74 · function

```
FReply UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::OnOpenDirectoryDialog()
```

Границы Ctags · строки 74–103

```
76 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
78   Если (FSlateApplication::IsInitialized())
80     Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
81     Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
83     Объявляет — FString OutFolderPath;
84     Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( ParentWindowHandle, LOCTEXT("Title_OpenDirectoryDialog", "Choose a directory").ToString(), FolderPath.Get(FPaths::ProjectDir() / TEXT("Saved/MovieRenders/")), OutFolderPath );
91     Если (bFolderSelected)
93       Объявляет — const FText NewText = FText::FromString(OutFolderPath);
94       Вызывает SetText(NewText)
95       Если (OnTextCommittedDelegate.IsBound())
97         Вызывает SetText(OnTextCommittedDelegate.Execute(NewText, ETextCommit::Type::OnEnter))
102 Возвращает FReply::Handled()
```

<a id="sym-320536"></a>

## UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.h, строка 12 · prototype

```
UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnRenderGridFileSelectorTextBlockTextCommitted,const FText &,ETextCommit::Type)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnRenderGridFileSelectorTextBlockTextCommitted,const FText &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-320537"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.h, строка 20 · function

```
UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SLATE_BEGIN_ARGS(SRenderGridFileSelectorTextBlock)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-320538"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SLATE_ATTRIBUTE

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.h, строка 21 · prototype

```
UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-320539"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::GetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.h, строка 33 · function

```
const FText & UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::GetText() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Text
```

<a id="sym-320540"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.h, строка 37 · prototype

```
void UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText(TAttribute<FText> InText)
```

Комментарий исходника

```
Sets the text for this text block
```

<a id="sym-320541"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.h, строка 40 · prototype

```
void UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::SetText(const FText & InText)
```

[Разбор связанной реализации](symbols-0321.md#sym-320534)

Комментарий исходника

```
Sets the text for this text block
```

<a id="sym-320542"></a>

## UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::OnOpenDirectoryDialog

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridFileSelectorTextBlock.h, строка 43 · prototype

```
FReply UE::RenderGrid::Private::SRenderGridFileSelectorTextBlock::OnOpenDirectoryDialog()
```

[Разбор связанной реализации](symbols-0321.md#sym-320535)

<a id="sym-320543"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlEntity::GetEntity

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlEntity.cpp, строка 15 · function

```
TSharedPtr<FRemoteControlEntity> UE::RenderGrid::Private::SRenderGridRemoteControlEntity::GetEntity() const
```

Границы Ctags · строки 15–22

```
17 Если (const TSharedPtr<FRemoteControlEntity> Entity = PresetWeakPtr->GetExposedEntity(EntityId).Pin())
19   Возвращает Entity
21 Возвращает nullptr
```

<a id="sym-320544"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlEntity::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlEntity.cpp, строка 24 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlEntity::Initialize(const FGuid & InEntityId,URemoteControlPreset * InPreset)
```

Границы Ctags · строки 24–36

```
26 Записывает в EntityId значение InEntityId
27 Записывает в PresetWeakPtr значение InPreset
29 Если (ensure(InPreset))
31   Если (const TSharedPtr<FRemoteControlEntity> RCEntity = InPreset->GetExposedEntity(InEntityId).Pin())
33     Записывает в CachedLabel значение RCEntity->GetLabel()
```

<a id="sym-320545"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlEntity::CreateEntityWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlEntity.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlEntity::CreateEntityWidget(const TSharedPtr<SWidget> ValueWidget)
```

Границы Ctags · строки 38–60

```
40 Объявляет — FRenderGridMakeNodeWidgetArgs Args;
42 Объявляет — TSharedRef<SBorder> Widget = SNew(SBorder) .Padding(0.0f) .BorderImage(new FSlateNoResource());
46 Записывает в Args.NameWidget значение SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SInlineEditableTextBlock) .Text(FText::FromName(CachedLabel)) .IsReadOnly(true) ]
56 Записывает в Args.ValueWidget значение ValueWidget
58 Вызывает Widget->SetContent(MakeNodeWidget(Args))
59 Возвращает Widget
```

<a id="sym-320546"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlEntity::GetEntity

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlEntity.h, строка 23 · prototype

```
TSharedPtr<FRemoteControlEntity> UE::RenderGrid::Private::SRenderGridRemoteControlEntity::GetEntity() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320543)

Комментарий исходника

```
~ SRenderGridTreeNode interface
```

<a id="sym-320547"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlEntity::GetRCId

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlEntity.h, строка 24 · function

```
FGuid UE::RenderGrid::Private::SRenderGridRemoteControlEntity::GetRCId() const
```

AST · строки 24–24

```
24 Возвращает EntityId
```

<a id="sym-320548"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlEntity::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlEntity.h, строка 28 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlEntity::Initialize(const FGuid & InEntityId,URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0321.md#sym-320544)

<a id="sym-320549"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlEntity::CreateEntityWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlEntity.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlEntity::CreateEntityWidget(const TSharedPtr<SWidget> ValueWidget)
```

[Разбор связанной реализации](symbols-0321.md#sym-320545)

Комментарий исходника

```
Create an exposed entity widget.
```

<a id="sym-320550"></a>

## ExposedFieldUtils::CreateNodeValueWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 20 · function

```
TSharedRef<SWidget> ExposedFieldUtils::CreateNodeValueWidget(const FNodeWidgets & NodeWidgets)
```

AST · строки 20–45

```
22 Объявляет — TSharedRef<SHorizontalBox> FieldWidget = SNew(SHorizontalBox);
24 Если (NodeWidgets.ValueWidget)
26   Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .HAlign(HAlign_Right) .FillWidth(1.0f) [ NodeWidgets.ValueWidget.ToSharedRef() ]
34 Иначе
34   Если (NodeWidgets.WholeRowWidget)
36     Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .FillWidth(1.0f) [ NodeWidgets.WholeRowWidget.ToSharedRef() ]
44 Возвращает FieldWidget
```

<a id="sym-320551"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::MakeInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 48 · function

```
TSharedPtr<UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode> UE::RenderGrid::Private::SRenderGridRemoteControlField::MakeInstance(const FRenderGridRemoteControlGenerateWidgetArgs & Args)
```

Границы Ctags · строки 48–51

```
50 Возвращает SNew(SRenderGridRemoteControlField, StaticCastSharedPtr<FRemoteControlField>(Args.Entity), Args.ColumnSizeData).Preset(Args.Preset)
```

<a id="sym-320552"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 53 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::Tick(const FGeometry &,const double,const float)
```

Границы Ctags · строки 53–63

```
55 Если (FramesUntilRerender > 0)
57   Операция — FramesUntilRerender--
58   Если (FramesUntilRerender <= 0)
60     Вызывает Refresh()
```

<a id="sym-320553"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 65 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::Construct(const FArguments & InArgs,TWeakPtr<FRemoteControlField> InField,FRenderGridRemoteControlColumnSizeData InColumnSizeData)
```

Границы Ctags · строки 65–93

```
67 Записывает в FieldWeakPtr значение MoveTemp(InField)
68 Записывает в ColumnSizeData значение MoveTemp(InColumnSizeData)
69 Записывает в FramesUntilRerender значение 0
71 Если (const TSharedPtr<FRemoteControlField> Field = FieldWeakPtr.Pin())
73   Вызывает Initialize(Field->GetId(), InArgs._Preset.Get())
75   Записывает в CachedLabel значение Field->GetLabel()
76   Записывает в EntityId значение Field->GetId()
78   Если (Field->FieldType == EExposedFieldType::Property)
80     Вызывает ConstructPropertyWidget()
82     Если (Generator.IsValid())
84       Вызывает Generator.Get()->OnRowsRefreshed().RemoveAll(this)
85       Вызывает Generator.Get()->OnRowsRefreshed().AddLambda([this]() { Generator.Get()->OnRowsRefreshed().RemoveAll(this); FramesUntilRerender = 2; })
```

<a id="sym-320554"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::Construct::__anonaebcc52b0102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 86 · function

```
UE::RenderGrid::Private::SRenderGridRemoteControlField::Construct::__anonaebcc52b0102()
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [this]
87 Вызывает Generator.Get()->OnRowsRefreshed().RemoveAll(this)
88 Записывает в FramesUntilRerender значение 2
```

<a id="sym-320555"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetNodeChildren

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 95 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::GetNodeChildren(TArray<TSharedPtr<SRenderGridRemoteControlTreeNode>> & OutChildren) const
```

Передаёт управление OutChildren.Append с аргументами ChildWidgets. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 95–98

```
97 Вызывает OutChildren.Append(ChildWidgets)
```

<a id="sym-320556"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetRCType

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 100 · function

```
UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::ENodeType UE::RenderGrid::Private::SRenderGridRemoteControlField::GetRCType() const
```

Границы Ctags · строки 100–103

```
102 Возвращает ENodeType::Field
```

<a id="sym-320557"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldLabel

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 105 · function

```
FName UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldLabel() const
```

Границы Ctags · строки 105–108

```
107 Возвращает CachedLabel
```

<a id="sym-320558"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldType

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 110 · function

```
EExposedFieldType UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldType() const
```

Границы Ctags · строки 110–117

```
112 Если (const TSharedPtr<FRemoteControlField> Field = FieldWeakPtr.Pin())
114   Возвращает Field->FieldType
116 Возвращает EExposedFieldType::Invalid
```

<a id="sym-320559"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 119 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::Refresh()
```

Границы Ctags · строки 119–130

```
121 Если (const TSharedPtr<FRemoteControlField> Field = FieldWeakPtr.Pin())
123   Записывает в CachedLabel значение Field->GetLabel()
125   Если (Field->FieldType == EExposedFieldType::Property)
127     Вызывает ConstructPropertyWidget()
```

<a id="sym-320560"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::RefreshValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 132 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::RefreshValue()
```

Границы Ctags · строки 132–138

```
134 Если (!Generator.IsValid() || (GetFieldType() != EExposedFieldType::Property))
136   Вызывает Refresh()
```

<a id="sym-320561"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetBoundObjects

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 140 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::GetBoundObjects(TSet<UObject * > & OutBoundObjects) const
```

Границы Ctags · строки 140–146

```
142 Если (const TSharedPtr<FRemoteControlField> Field = FieldWeakPtr.Pin())
144   Вызывает OutBoundObjects.Append(Field->GetBoundObjects())
```

<a id="sym-320562"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 148 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructWidget()
```

Границы Ctags · строки 148–177

```
150 Если (const TSharedPtr<FRemoteControlField> Field = FieldWeakPtr.Pin())
153   Объявляет — TArray<UObject*> Objects = Field->GetBoundObjects();
154   Если ((GetFieldType() == EExposedFieldType::Property) && (Objects.Num() > 0))
156     Объявляет — FPropertyRowGeneratorArgs Args;
157     Записывает в Generator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
158     Вызывает Generator->SetObjects({Objects[0]})
160     Если (const TSharedPtr<IDetailTreeNode> Node = RenderGridWidgetUtils::FindNode(Generator->GetRootTreeNodes(), Field->FieldPathInfo.ToPathPropertyString(), RenderGridWidgetUtils::ERenderGridFindNodeMethod::Path))
162       Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
163       Вызывает Node->GetChildren(ChildNodes)
164       Вызывает ChildWidgets.Reset(ChildNodes.Num())
166       Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
168         Вызывает ChildWidgets.Add(SNew(SRenderGridRemoteControlFieldChildNode, ChildNode, ColumnSizeData))
171       Возвращает MakeFieldWidget(ExposedFieldUtils::CreateNodeValueWidget(Node->CreateNodeWidgets()))
176 Возвращает MakeFieldWidget(SNullWidget::NullWidget)
```

<a id="sym-320563"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::MakeFieldWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 179 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlField::MakeFieldWidget(const TSharedRef<SWidget> & InWidget)
```

Возвращает результат CreateEntityWidget с аргументами InWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179–182

```
181 Возвращает CreateEntityWidget(InWidget)
```

<a id="sym-320564"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructPropertyWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 184 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructPropertyWidget()
```

Границы Ctags · строки 184–187

```
186 Вызывает ChildSlot.AttachWidget(ConstructWidget())
```

<a id="sym-320565"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 190 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::Construct(const FArguments & InArgs,const TSharedRef<IDetailTreeNode> & InNode,FRenderGridRemoteControlColumnSizeData InColumnSizeData)
```

Границы Ctags · строки 190–208

```
192 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
193 Вызывает InNode->GetChildren(ChildNodes)
195 Вызывает Algo::Transform(ChildNodes, ChildrenNodes, [InColumnSizeData](const TSharedRef<IDetailTreeNode>& ChildNode) { return SNew(SRenderGridRemoteControlFieldChildNode, ChildNode, InColumnSizeData); })
197 Записывает в ColumnSizeData значение InColumnSizeData
199 Объявляет — FNodeWidgets Widgets = InNode->CreateNodeWidgets();
200 Объявляет — FRenderGridMakeNodeWidgetArgs Args;
201 Записывает в Args.NameWidget значение Widgets.NameWidget
202 Записывает в Args.ValueWidget значение ExposedFieldUtils::CreateNodeValueWidget(Widgets)
204 Операция — ChildSlot [ MakeNodeWidget(Args) ]
```

<a id="sym-320566"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::Construct::__anonaebcc52b0202

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.cpp, строка 195 · function

```
UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::Construct::__anonaebcc52b0202(const TSharedRef<IDetailTreeNode>& ChildNode)
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [InColumnSizeData]
195 Возвращает SNew(SRenderGridRemoteControlFieldChildNode, ChildNode, InColumnSizeData)
```

<a id="sym-320567"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 30 · function

```
UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::SLATE_BEGIN_ARGS(SRenderGridRemoteControlFieldChildNode)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-320568"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 31 · prototype

```
UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320569"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::GetNodeChildren

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 34 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::GetNodeChildren(TArray<TSharedPtr<SRenderGridRemoteControlTreeNode>> & OutChildren) const
```

Возвращает результат OutChildren.Append с аргументами ChildrenNodes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает OutChildren.Append(ChildrenNodes)
```

<a id="sym-320570"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::GetRCId

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 35 · function

```
FGuid UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::GetRCId() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FGuid()
```

<a id="sym-320571"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::GetRCType

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 36 · function

```
ENodeType UE::RenderGrid::Private::SRenderGridRemoteControlFieldChildNode::GetRCType() const
```

AST · строки 36–36

```
36 Возвращает ENodeType::FieldChild
```

<a id="sym-320572"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 49 · function

```
UE::RenderGrid::Private::SRenderGridRemoteControlField::SLATE_BEGIN_ARGS(SRenderGridRemoteControlField)
```

AST · строки 49–50

```
50 Инициализирует — : _Preset(nullptr)
50 Пустое тело функции.
```

<a id="sym-320573"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::SLATE_ATTRIBUTE

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 51 · prototype

```
UE::RenderGrid::Private::SRenderGridRemoteControlField::SLATE_ATTRIBUTE(URemoteControlPreset *,Preset)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-320574"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 56 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0321.md#sym-320552)

<a id="sym-320575"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 57 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::Construct(const FArguments & InArgs,TWeakPtr<FRemoteControlField> Field,FRenderGridRemoteControlColumnSizeData ColumnSizeData)
```

[Разбор связанной реализации](symbols-0321.md#sym-320553)

<a id="sym-320576"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetNodeChildren

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 60 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::GetNodeChildren(TArray<TSharedPtr<SRenderGridRemoteControlTreeNode>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320555)

Комментарий исходника

```
~ SRenderGridTreeNode Interface
```

<a id="sym-320577"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetRCType

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 61 · prototype

```
ENodeType UE::RenderGrid::Private::SRenderGridRemoteControlField::GetRCType() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320556)

<a id="sym-320578"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 62 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::Refresh()
```

[Разбор связанной реализации](symbols-0321.md#sym-320559)

<a id="sym-320579"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::RefreshValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 63 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::RefreshValue()
```

[Разбор связанной реализации](symbols-0321.md#sym-320560)

<a id="sym-320580"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetRemoteControlField

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 67 · function

```
TWeakPtr<FRemoteControlField> UE::RenderGrid::Private::SRenderGridRemoteControlField::GetRemoteControlField() const
```

AST · строки 67–67

```
67 Возвращает FieldWeakPtr
```

<a id="sym-320581"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldLabel

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 70 · prototype

```
FName UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldLabel() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320557)

Комментарий исходника

```
Get this field's label.
```

<a id="sym-320582"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldType

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 73 · prototype

```
EExposedFieldType UE::RenderGrid::Private::SRenderGridRemoteControlField::GetFieldType() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320558)

Комментарий исходника

```
Get this field's type.
```

<a id="sym-320583"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::GetBoundObjects

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 76 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::GetBoundObjects(TSet<UObject * > & OutBoundObjects) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320561)

Комментарий исходника

```
Returns this widget's underlying objects.
```

<a id="sym-320584"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 80 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructWidget()
```

[Разбор связанной реализации](symbols-0321.md#sym-320562)

Комментарий исходника

```
Construct a property widget.
```

<a id="sym-320585"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::MakeFieldWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 83 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlField::MakeFieldWidget(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0321.md#sym-320563)

Комментарий исходника

```
Create the wrapper around the field value widget.
```

<a id="sym-320586"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructPropertyWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlField.h, строка 86 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlField::ConstructPropertyWidget()
```

[Разбор связанной реализации](symbols-0321.md#sym-320564)

Комментарий исходника

```
Construct this field widget as a property widget.
```

<a id="sym-320587"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeSplitRow

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.cpp, строка 12 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeSplitRow(TSharedRef<SWidget> LeftColumn,TSharedRef<SWidget> RightColumn)
```

Границы Ctags · строки 12–35

```
14 Объявляет — TAttribute<float> LeftColumnAttribute;
15 Вызывает LeftColumnAttribute.BindRaw(this, &SRenderGridRemoteControlTreeNode::GetLeftColumnWidth)
16 Объявляет — TAttribute<float> RightColumnAttribute;
17 Вызывает RightColumnAttribute.BindRaw(this, &SRenderGridRemoteControlTreeNode::GetRightColumnWidth)
19 Возвращает SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() .Value(MoveTemp(LeftColumnAttribute)) .OnSlotResized(SSplitter::FOnSlotResized::CreateRaw(this, &SRenderGridRemoteControlTreeNode::OnLeftColumnResized)) [ LeftColumn ] + SSplitter::Slot() .Value(MoveTemp(RightColumnAttribute)) .OnSlotResized(SSplitter::FOnSlotResized::CreateRaw(this, &SRenderGridRemoteControlTreeNode::SetColumnWidth)) [ RightColumn ]
```

<a id="sym-320588"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeNodeWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.cpp, строка 37 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeNodeWidget(const FRenderGridMakeNodeWidgetArgs & Args)
```

Границы Ctags · строки 37–67

```
39 Объявляет — auto WidgetOrNull = [](const TSharedPtr<SWidget>& Widget) { return Widget ? Widget.ToSharedRef() : SNullWidget::NullWidget; };
41 Объявляет — TSharedRef<SWidget> LeftColumn = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Name + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ WidgetOrNull(Args.NameWidget) ];
52 Объявляет — TSharedRef<SWidget> RightColumn = SNew(SOverlay) // Value + SOverlay::Slot() .HAlign(HAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ WidgetOrNull(Args.ValueWidget) ] ];
66 Возвращает MakeSplitRow(LeftColumn, RightColumn)
```

<a id="sym-320589"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeNodeWidget::__anonded15c9d0102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.cpp, строка 39 · function

```
UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeNodeWidget::__anonded15c9d0102(const TSharedPtr<SWidget>& Widget)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает Widget ? Widget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-320590"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::OnLeftColumnResized

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.cpp, строка 69 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::OnLeftColumnResized(float) const
```

Границы Ctags · строки 69–73

```
70 Пустое тело функции.
```

<a id="sym-320591"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetLeftColumnWidth

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.cpp, строка 75 · function

```
float UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetLeftColumnWidth() const
```

Границы Ctags · строки 75–79

```
77 Объявляет — const float Offset = (GetRCType() == ENodeType::Group) ? SplitterOffset : 0;
78 Возвращает FMath::Clamp(ColumnSizeData.LeftColumnWidth.Get() + Offset, 0.f, 1.f)
```

<a id="sym-320592"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRightColumnWidth

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.cpp, строка 81 · function

```
float UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRightColumnWidth() const
```

Границы Ctags · строки 81–85

```
83 Объявляет — const float Offset = (GetRCType() == ENodeType::Group) ? SplitterOffset : 0;
84 Возвращает FMath::Clamp(ColumnSizeData.RightColumnWidth.Get() - Offset, 0.f, 1.f)
```

<a id="sym-320593"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::SetColumnWidth

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.cpp, строка 87 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::SetColumnWidth(float InWidth)
```

Границы Ctags · строки 87–90

```
89 Вызывает ColumnSizeData.SetColumnWidth(FMath::Clamp(InWidth + SplitterOffset, 0.f, 1.f))
```

<a id="sym-320594"></a>

## UE::RenderGrid::Private::FRenderGridRemoteControlColumnSizeData::SetColumnWidth

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 28 · function

```
void UE::RenderGrid::Private::FRenderGridRemoteControlColumnSizeData::SetColumnWidth(const float InWidth)
```

Передаёт управление OnWidthChanged.ExecuteIfBound с аргументами InWidth. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает OnWidthChanged.ExecuteIfBound(InWidth)
```

<a id="sym-320595"></a>

## UE::RenderGrid::Private::FRenderGridRemoteControlColumnSizeData::operator !=

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 33 · function

```
bool UE::RenderGrid::Private::FRenderGridRemoteControlColumnSizeData::operator !=(const FRenderGridRemoteControlColumnSizeData & RHS) const
```

AST · строки 33–33

```
33 Возвращает !(*this == RHS)
```

<a id="sym-320596"></a>

## UE::RenderGrid::Private::FRenderGridRemoteControlColumnSizeData::operator ==

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 34 · function

```
bool UE::RenderGrid::Private::FRenderGridRemoteControlColumnSizeData::operator ==(const FRenderGridRemoteControlColumnSizeData & RHS) const
```

AST · строки 34–37

```
36 Возвращает LeftColumnWidth.IdenticalTo(RHS.LeftColumnWidth) && RightColumnWidth.IdenticalTo(RHS.RightColumnWidth)
```

<a id="sym-320597"></a>

## UE::RenderGrid::Private::FRenderGridRemoteControlGenerateWidgetArgs::operator !=

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 50 · function

```
bool UE::RenderGrid::Private::FRenderGridRemoteControlGenerateWidgetArgs::operator !=(const FRenderGridRemoteControlGenerateWidgetArgs & RHS) const
```

AST · строки 50–50

```
50 Возвращает !(*this == RHS)
```

<a id="sym-320598"></a>

## UE::RenderGrid::Private::FRenderGridRemoteControlGenerateWidgetArgs::operator ==

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 51 · function

```
bool UE::RenderGrid::Private::FRenderGridRemoteControlGenerateWidgetArgs::operator ==(const FRenderGridRemoteControlGenerateWidgetArgs & RHS) const
```

AST · строки 51–54

```
53 Возвращает (Preset == RHS.Preset) && (ColumnSizeData == RHS.ColumnSizeData) && (Entity == RHS.Entity) && (EntityFieldLabel == RHS.EntityFieldLabel)
```

<a id="sym-320599"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetNodeChildren

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 76 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetNodeChildren(TArray<TSharedPtr<SRenderGridRemoteControlTreeNode>> & OutChildren) const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-320600"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRCId

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 79 · function

```
FGuid UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRCId() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает FGuid()
```

<a id="sym-320601"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRCType

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 82 · function

```
ENodeType UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRCType() const
```

AST · строки 82–82

```
82 Возвращает ENodeType::Invalid
```

<a id="sym-320602"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 85 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::Refresh()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-320603"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::RefreshValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 88 · function

```
void UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::RefreshValue()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-320604"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeSplitRow

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 101 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeSplitRow(TSharedRef<SWidget> LeftColumn,TSharedRef<SWidget> RightColumn)
```

[Разбор связанной реализации](symbols-0321.md#sym-320587)

Комментарий исходника

```
Create a widget that represents a row with a splitter.
```

<a id="sym-320605"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeNodeWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 104 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::MakeNodeWidget(const FRenderGridMakeNodeWidgetArgs & Args)
```

[Разбор связанной реализации](symbols-0321.md#sym-320588)

Комментарий исходника

```
Create a widget that represents a node in the panel tree hierarchy.
```

<a id="sym-320606"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::OnLeftColumnResized

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 108 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::OnLeftColumnResized(float) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320590)

Комментарий исходника

```
Stub handler for column resize callback to prevent the splitter from handling it internally.
```

<a id="sym-320607"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetLeftColumnWidth

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 111 · prototype

```
float UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetLeftColumnWidth() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320591)

Комментарий исходника

```
~ Wrappers around ColumnSizeData's delegate needed in order to offset the splitter for RC Groups.
```

<a id="sym-320608"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRightColumnWidth

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 112 · prototype

```
float UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::GetRightColumnWidth() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320592)

<a id="sym-320609"></a>

## UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::SetColumnWidth

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridRemoteControlTreeNode.h, строка 113 · prototype

```
void UE::RenderGrid::Private::SRenderGridRemoteControlTreeNode::SetColumnWidth(float InWidth)
```

[Разбор связанной реализации](symbols-0321.md#sym-320593)

<a id="sym-320610"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 18 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 18–88

```
20 Записывает в OnValueChanged значение InArgs._OnValueChanged
21 Записывает в OnCaptureEnd значение InArgs._OnCaptureEnd
23 Вызывает SAssignNew(FrameSlider, SSlider) .IndentHandle(true) .MouseUsesStep(false) .StepSize(0.0001) .MinValue(0) .MaxValue(1) .Value(FrameSliderValue) .OnValueChanged(this, &SRenderGridViewerFrameSlider::FrameSliderValueChanged) .OnMouseCaptureEnd(this, &SRenderGridViewerFrameSlider::FrameSliderValueChangedEnd) .OnControllerCaptureEnd(this, &SRenderGridViewerFrameSlider::FrameSliderValueChangedEnd)
34 Вызывает SAssignNew(FrameSliderStartFrameText, STextBlock)
35 Вызывает SAssignNew(FrameSliderSelectedFrameText, STextBlock)
36 Вызывает SAssignNew(FrameSliderEndFrameText, STextBlock)
38 Операция — ChildSlot [ SNew(SVerticalBox) // slider + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .HeightOverride(39.0f) [ FrameSlider.ToSharedRef() ] ] // slider text + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f, -14.0f, 5.0f, 3.0f) [ SNew(SHorizontalBox) // start frame + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) [ FrameSliderStartFrameText.ToSharedRef() ] // selected frame + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) [ FrameSliderSelectedFrameText.ToSharedRef() ] // end frame + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ FrameSliderEndFrameText.ToSharedRef() ] ] ]
```

<a id="sym-320611"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 92 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChanged(const float NewValue)
```

Границы Ctags · строки 92–96

```
94 Записывает в FrameSliderValue значение NewValue
95 Вызывает OnValueChanged.ExecuteIfBound(FrameSliderValue)
```

<a id="sym-320612"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChangedEnd

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 98 · function

```
void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChangedEnd()
```

Передаёт управление OnCaptureEnd.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 98–101

```
100 Вызывает OnCaptureEnd.ExecuteIfBound()
```

<a id="sym-320613"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::ClearFramesText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 104 · function

```
void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::ClearFramesText()
```

Границы Ctags · строки 104–118

```
106 Если (FrameSliderStartFrameText.IsValid())
108   Вызывает FrameSliderStartFrameText->SetText(FText())
110 Если (FrameSliderSelectedFrameText.IsValid())
112   Вызывает FrameSliderSelectedFrameText->SetText(FText())
114 Если (FrameSliderEndFrameText.IsValid())
116   Вызывает FrameSliderEndFrameText->SetText(FText())
```

<a id="sym-320614"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 120 · function

```
void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText(const int32 StartFrame,const int32 SelectedFrame,const int32 EndFrame)
```

Границы Ctags · строки 120–138

```
122 Объявляет — static const FNumberFormattingOptions FrameNumberFormat = FNumberFormattingOptions() .SetUseGrouping(false) .SetMinimumIntegralDigits(4);
126 Если (FrameSliderStartFrameText.IsValid())
128   Вызывает FrameSliderStartFrameText->SetText(FText::AsNumber(StartFrame, &FrameNumberFormat))
130 Если (FrameSliderSelectedFrameText.IsValid())
132   Вызывает FrameSliderSelectedFrameText->SetText(FText::AsNumber(SelectedFrame, &FrameNumberFormat))
134 Если (FrameSliderEndFrameText.IsValid())
136   Вызывает FrameSliderEndFrameText->SetText(FText::AsNumber(EndFrame, &FrameNumberFormat))
```

<a id="sym-320615"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 140 · function

```
bool UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText(URenderGridJob * Job)
```

Границы Ctags · строки 140–161

```
142 Если (!IsValid(Job) || !FrameSlider.IsValid())
144   Возвращает false
147 Объявляет — TOptional<int32> SelectedFrame = GetSelectedFrame(Job);
148 Объявляет — TOptional<int32> StartFrame = Job->GetStartFrame();
149 Объявляет — TOptional<int32> EndFrame = Job->GetEndFrame();
150 Если (!SelectedFrame.IsSet() || !StartFrame.IsSet() || !EndFrame.IsSet() || (StartFrame.Get(0) >= EndFrame.Get(0)))
152   Возвращает false
155 Вызывает SetFramesText( StartFrame.Get(0), SelectedFrame.Get(0), EndFrame.Get(0) - 1 )
160 Возвращает true
```

<a id="sym-320616"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedSequenceFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 163 · function

```
TOptional<int32> UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedSequenceFrame(URenderGridJob * Job)
```

Границы Ctags · строки 163–180

```
165 Если (!IsValid(Job) || !FrameSlider.IsValid())
167   Возвращает TOptional<int32>()
170 Объявляет — TOptional<int32> OptionalStartFrame = Job->GetSequenceStartFrame();
171 Объявляет — TOptional<int32> OptionalEndFrame = Job->GetSequenceEndFrame();
172 Объявляет — int32 StartFrame = OptionalStartFrame.Get(0);
173 Объявляет — int32 EndFrame = OptionalEndFrame.Get(0) - 1;
174 Если (!OptionalStartFrame.IsSet() || !OptionalEndFrame.IsSet() || (StartFrame >= EndFrame))
176   Возвращает TOptional<int32>()
179 Возвращает FMath::RoundToInt(FMath::Lerp(static_cast<double>(StartFrame), static_cast<double>(EndFrame), FrameSlider->GetValue()))
```

<a id="sym-320617"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.cpp, строка 182 · function

```
TOptional<int32> UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedFrame(URenderGridJob * Job)
```

Границы Ctags · строки 182–199

```
184 Если (!IsValid(Job) || !FrameSlider.IsValid())
186   Возвращает TOptional<int32>()
189 Объявляет — TOptional<int32> OptionalStartFrame = Job->GetStartFrame();
190 Объявляет — TOptional<int32> OptionalEndFrame = Job->GetEndFrame();
191 Объявляет — int32 StartFrame = OptionalStartFrame.Get(0);
192 Объявляет — int32 EndFrame = OptionalEndFrame.Get(0) - 1;
193 Если (!OptionalStartFrame.IsSet() || !OptionalEndFrame.IsSet() || (StartFrame >= EndFrame))
195   Возвращает TOptional<int32>()
198 Возвращает FMath::RoundToInt(FMath::Lerp(static_cast<double>(StartFrame), static_cast<double>(EndFrame), FrameSlider->GetValue()))
```

<a id="sym-320618"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 24 · function

```
UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SLATE_BEGIN_ARGS(SRenderGridViewerFrameSlider)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-320619"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SLATE_EVENT

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 25 · prototype

```
UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SLATE_EVENT(FOnFloatValueChanged,OnValueChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-320620"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 32 · function

```
float UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetValue()
```

AST · строки 32–32

```
32 Возвращает FrameSliderValue
```

<a id="sym-320621"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::ClearFramesText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 35 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::ClearFramesText()
```

[Разбор связанной реализации](symbols-0321.md#sym-320613)

Комментарий исходника

```
Clears the text of the start, current and end frame.
```

<a id="sym-320622"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 38 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText(const int32 StartFrame,const int32 SelectedFrame,const int32 EndFrame)
```

[Разбор связанной реализации](symbols-0321.md#sym-320614)

Комментарий исходника

```
Sets the text of the start, current and end frame.
```

<a id="sym-320623"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 41 · prototype

```
bool UE::RenderGrid::Private::SRenderGridViewerFrameSlider::SetFramesText(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0321.md#sym-320615)

Комментарий исходника

```
Sets the text of the start, current and end frame according to the start and end frame of the given render grid job, figures out the selected frame with the current value of the frame slider.
```

<a id="sym-320624"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedSequenceFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 44 · prototype

```
TOptional<int32> UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedSequenceFrame(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0321.md#sym-320616)

Комментарий исходника

```
Gets the selected sequence frame of the given render grid job, based on the current value of the frame slider.
```

<a id="sym-320625"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 47 · prototype

```
TOptional<int32> UE::RenderGrid::Private::SRenderGridViewerFrameSlider::GetSelectedFrame(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0321.md#sym-320617)

Комментарий исходника

```
Gets the selected frame (that will be output) of the given render grid job, based on the current value of the frame slider.
```

<a id="sym-320626"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 50 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChanged(const float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-320627"></a>

## UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChangedEnd

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Components/SRenderGridViewerFrameSlider.h, строка 51 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerFrameSlider::FrameSliderValueChangedEnd()
```

[Разбор связанной реализации](symbols-0321.md#sym-320612)

<a id="sym-320628"></a>

## UE::RenderGrid::Private::SRenderGrid::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.cpp, строка 14 · function

```
void UE::RenderGrid::Private::SRenderGrid::Tick(const FGeometry &,const double,const float)
```

Границы Ctags · строки 14–33

```
16 Если (RenderGridDetailsView.IsValid())
18   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
20     Если (URenderGrid* Grid = BlueprintEditor->GetInstance())
22       Если (!IsValid(Grid) || BlueprintEditor->ShouldHideUI())
24         Записывает в Grid значение nullptr
26       Если (RenderGridWeakPtr != Grid)
28         Вызывает SetRenderGrid(Grid)
```

<a id="sym-320629"></a>

## UE::RenderGrid::Private::SRenderGrid::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.cpp, строка 37 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGrid::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 37–78

```
39 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
40 Записывает в RenderGridWeakPtr значение nullptr
42 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
44 Объявляет — FDetailsViewArgs DetailsViewArgs;
45 Записывает в DetailsViewArgs.bAllowSearch значение false
46 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
47 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
48 Записывает в DetailsViewArgs.NotifyHook значение this
50 Записывает в RenderGridDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
51 Записывает в RenderGridSettingsDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
52 Записывает в RenderGridDefaultsDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
54 Вызывает SetRenderGrid(InBlueprintEditor->GetInstance())
56 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ RenderGridDetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() [ RenderGridSettingsDetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() [ RenderGridDefaultsDetailsView->AsShared() ] ]
```

<a id="sym-320630"></a>

## UE::RenderGrid::Private::SRenderGrid::NotifyPreChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.cpp, строка 82 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGrid::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

Границы Ctags · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-320631"></a>

## UE::RenderGrid::Private::SRenderGrid::NotifyPostChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.cpp, строка 84 · function

```
void UE::RenderGrid::Private::SRenderGrid::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

Границы Ctags · строки 84–93

```
86 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
88   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenderGridParameterChanged", "RenderGrid Parameter Changed"));
89   Вызывает BlueprintEditor->MarkAsModified()
90   Вызывает BlueprintEditor->GetRenderGridBlueprint()->PropagateAllPropertiesExceptJobsToAsset(BlueprintEditor->GetInstance())
91   Вызывает BlueprintEditor->OnRenderGridChanged().Broadcast()
```

<a id="sym-320632"></a>

## UE::RenderGrid::Private::SRenderGrid::SetRenderGrid

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.cpp, строка 95 · function

```
void UE::RenderGrid::Private::SRenderGrid::SetRenderGrid(URenderGrid * RenderGrid)
```

Границы Ctags · строки 95–101

```
97 Записывает в RenderGridWeakPtr значение RenderGrid
98 Вызывает RenderGridDetailsView->SetObject(RenderGrid)
99 Вызывает RenderGridSettingsDetailsView->SetObject(IsValid(RenderGrid) ? RenderGrid->GetSettingsObject() : nullptr)
100 Вызывает RenderGridDefaultsDetailsView->SetObject(IsValid(RenderGrid) ? RenderGrid->GetDefaultsObject() : nullptr)
```

<a id="sym-320633"></a>

## UE::RenderGrid::Private::SRenderGrid::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.h, строка 29 · function

```
UE::RenderGrid::Private::SRenderGrid::SLATE_BEGIN_ARGS(SRenderGrid)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-320634"></a>

## UE::RenderGrid::Private::SRenderGrid::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.h, строка 30 · prototype

```
UE::RenderGrid::Private::SRenderGrid::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320635"></a>

## UE::RenderGrid::Private::SRenderGrid::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.h, строка 33 · prototype

```
void UE::RenderGrid::Private::SRenderGrid::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320636"></a>

## UE::RenderGrid::Private::SRenderGrid::NotifyPreChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.h, строка 36 · prototype

```
void UE::RenderGrid::Private::SRenderGrid::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-320637"></a>

## UE::RenderGrid::Private::SRenderGrid::NotifyPostChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.h, строка 37 · prototype

```
void UE::RenderGrid::Private::SRenderGrid::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0321.md#sym-320631)

<a id="sym-320638"></a>

## UE::RenderGrid::Private::SRenderGrid::SetRenderGrid

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGrid.h, строка 41 · prototype

```
void UE::RenderGrid::Private::SRenderGrid::SetRenderGrid(URenderGrid * RenderGrid)
```

[Разбор связанной реализации](symbols-0321.md#sym-320632)

<a id="sym-320639"></a>

## UE::RenderGrid::Private::SRenderGridJob::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.cpp, строка 15 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridJob::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 15–35

```
17 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
19 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Объявляет — FDetailsViewArgs DetailsViewArgs;
21 Записывает в DetailsViewArgs.bAllowSearch значение false
22 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
23 Записывает в DetailsViewArgs.NotifyHook значение this
24 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
25 Вызывает DetailsView->SetObject(nullptr)
27 Вызывает Refresh()
28 Вызывает InBlueprintEditor->OnRenderGridShouldHideUIChanged().AddSP(this, &SRenderGridJob::Refresh)
29 Вызывает InBlueprintEditor->OnRenderGridJobsSelectionChanged().AddSP(this, &SRenderGridJob::Refresh)
31 Операция — ChildSlot [ DetailsView->AsShared() ]
```

<a id="sym-320640"></a>

## UE::RenderGrid::Private::SRenderGridJob::NotifyPreChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.cpp, строка 39 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridJob::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-320641"></a>

## UE::RenderGrid::Private::SRenderGridJob::NotifyPostChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.cpp, строка 41 · function

```
void UE::RenderGrid::Private::SRenderGridJob::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

Границы Ctags · строки 41–48

```
43 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
45   Вызывает BlueprintEditor->MarkAsModified()
46   Вызывает BlueprintEditor->OnRenderGridChanged().Broadcast()
```

<a id="sym-320642"></a>

## UE::RenderGrid::Private::SRenderGridJob::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.cpp, строка 50 · function

```
void UE::RenderGrid::Private::SRenderGridJob::Refresh()
```

Границы Ctags · строки 50–67

```
52 Если (DetailsView.IsValid())
54   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
56     Объявляет — TArray<TWeakObjectPtr<UObject>> WeakSelectedJobs;
57     Если (!BlueprintEditor->ShouldHideUI())
59       Если (const TArray<URenderGridJob*> SelectedJobs = BlueprintEditor->GetSelectedRenderGridJobs(); (SelectedJobs.Num() == 1))
61         Вызывает WeakSelectedJobs.Add(SelectedJobs[0])
64     Вызывает DetailsView->SetObjects(WeakSelectedJobs)
```

<a id="sym-320643"></a>

## UE::RenderGrid::Private::SRenderGridJob::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.h, строка 29 · function

```
UE::RenderGrid::Private::SRenderGridJob::SLATE_BEGIN_ARGS(SRenderGridJob)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-320644"></a>

## UE::RenderGrid::Private::SRenderGridJob::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.h, строка 30 · prototype

```
UE::RenderGrid::Private::SRenderGridJob::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320645"></a>

## UE::RenderGrid::Private::SRenderGridJob::NotifyPreChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.h, строка 35 · prototype

```
void UE::RenderGrid::Private::SRenderGridJob::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-320646"></a>

## UE::RenderGrid::Private::SRenderGridJob::NotifyPostChange

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.h, строка 36 · prototype

```
void UE::RenderGrid::Private::SRenderGridJob::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0321.md#sym-320641)

<a id="sym-320647"></a>

## UE::RenderGrid::Private::SRenderGridJob::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJob.h, строка 41 · prototype

```
void UE::RenderGrid::Private::SRenderGridJob::Refresh()
```

[Разбор связанной реализации](symbols-0321.md#sym-320642)

Комментарий исходника

```
Updates the details view.
```

<a id="sym-320648"></a>

## UE::RenderGrid::Private::SRenderGridJobList::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 53 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::Tick(const FGeometry &,const double,const float)
```

Границы Ctags · строки 53–62

```
55 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
57   Если ((RenderGridWeakPtr != BlueprintEditor->GetInstance()) || (BlueprintEditor->IsBatchRendering() != bPreviousIsBatchRendering))
59     Вызывает Refresh()
```

<a id="sym-320649"></a>

## UE::RenderGrid::Private::SRenderGridJobList::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 66 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridJobList::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 66–182

```
68 Объявляет — TSharedPtr<SWidget> BaseThis = AsShared();
69 Объявляет — TSharedPtr<SRenderGridJobList> This = StaticCastSharedPtr<SRenderGridJobList>(BaseThis);
71 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
73 Вызывает Refresh()
74 Вызывает InBlueprintEditor->OnRenderGridJobCreated().AddSP(this, &SRenderGridJobList::OnRenderGridJobCreated)
75 Вызывает InBlueprintEditor->OnRenderGridChanged().AddSP(this, &SRenderGridJobList::Refresh)
76 Вызывает InBlueprintEditor->OnRenderGridJobsSelectionChanged().AddSP(this, &SRenderGridJobList::Refresh)
77 Вызывает FCoreUObjectDelegates::OnObjectModified.AddSP(this, &SRenderGridJobList::OnObjectModified)
79 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(SHorizontalBox) // Search Box + SHorizontalBox::Slot() .Padding(4.f, 2.f) [ SAssignNew(RenderGridSearchBox, SSearchBox) .HintText(LOCTEXT("Search_HintText", "Search Tags | Text")) .OnTextChanged(this, &SRenderGridJobList::OnSearchBarTextChanged) ] /* // Filters + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 2.f, 2.f, 2.f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "GenericFilters.ComboButtonStyle") .ForegroundColor(FLinearColor::White) .ToolTipText(LOCTEXT("Filters_Tooltip", "Filter options for the Job List.")) .HasDownArrow(true) .ContentPadding(0.f) .ButtonContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.12")) .Text(FText::FromString(FString(TEXT("\xf0b0")))) // fa-filter ] ] */ ] // Job List + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.f) [ SAssignNew(RenderGridJobListWidget, SRenderGridJobListTable, BlueprintEditorWeakPtr, This) .ListItemsSource(&RenderGridJobs) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(FRenderGridJobListColumns::DragDropHandle) .DefaultLabel(FText()) .FixedWidth(36.0f) + SHeaderRow::Column(FRenderGridJobListColumns::IsEnabled) .DefaultLabel(LOCTEXT("JobListIsEnabledColumnHeader", "Enabled")) .FixedWidth(30.0f) //55.0f for text : "Enabled" [ SAssignNew(RenderGridJobEnabledHeaderCheckbox, SCheckBox) .IsChecked(true) .OnCheckStateChanged(this, &SRenderGridJobList::OnHeaderCheckboxToggled) ] + SHeaderRow::Column(FRenderGridJobListColumns::JobId) .DefaultLabel(LOCTEXT("JobListIDColumnHeader", "Job ID")) .FillWidth(0.3f) + SHeaderRow::Column(FRenderGridJobListColumns::JobName) .DefaultLabel(LOCTEXT("JobListNameColumnHeader", "Job Name")) .FillWidth(0.3f) + SHeaderRow::Column(FRenderGridJobListColumns::OutputDirectory) .DefaultLabel(LOCTEXT("JobListOutDirColumnHeader", "Output Directory")) .FillWidth(0.7f) + SHeaderRow::Column(FRenderGridJobListColumns::RenderPreset) .DefaultLabel(LOCTEXT("JobListRenderPresetColumnHeader", "Render Preset")) .FillWidth(0.5f) + SHeaderRow::Column(FRenderGridJobListColumns::StartFrame) .DefaultLabel(LOCTEXT("JobListStartFrameColumnHeader", "Start Frame")) .FixedWidth(80.0f) + SHeaderRow::Column(FRenderGridJobListColumns::EndFrame) .DefaultLabel(LOCTEXT("JobListEndFrameColumnHeader", "End Frame")) .FixedWidth(80.0f) + SHeaderRow::Column(FRenderGridJobListColumns::Resolution) .DefaultLabel(LOCTEXT("JobListResolutionColumnHeader", "Resolution")) .FillWidth(0.7f) + SHeaderRow::Column(FRenderGridJobListColumns::Duration) .DefaultLabel(LOCTEXT("JobListEstDurColumnHeader", "Est Duration")) .FixedWidth(120.0f) ) ] ] ]
181 Вызывает Refresh()
```

<a id="sym-320650"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnMouseButtonUp

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 186 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::RenderGrid::Private::SRenderGridJobList::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 186–239

```
188 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
190   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
192     Объявляет — FMenuBuilder MenuBuilder(true, BlueprintEditor->GetToolkitCommands());
194     Вызывает MenuBuilder.BeginSection("RenderGridJobListRowContextMenuSection", LOCTEXT("RenderGridJobListRowContextMenuHeading", "Options"))
196     Вызывает MenuBuilder.AddMenuEntry( FRenderGridEditorCommands::Get().AddJob, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") )
204     Если (!BlueprintEditor->GetSelectedRenderGridJobs().IsEmpty())
206       Вызывает MenuBuilder.AddMenuEntry( FRenderGridEditorCommands::Get().DuplicateJob, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate") )
214       Вызывает MenuBuilder.AddMenuEntry( FRenderGridEditorCommands::Get().DeleteJob, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete") )
223     Вызывает MenuBuilder.EndSection()
225     Объявляет — TSharedPtr<SWidget> MenuContent = MenuBuilder.MakeWidget();
227     Если (MenuContent.IsValid() && (MouseEvent.GetEventPath() != nullptr))
229       Объявляет — FWidgetPath WidgetPath = *MouseEvent.GetEventPath();
230       Если (FSlateApplication::IsInitialized())
232         Вызывает FSlateApplication::Get().PushMenu(WidgetPath.Widgets.Last().Widget, WidgetPath, MenuContent.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
235     Возвращает FReply::Handled()
238 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-320651"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnRenderGridJobCreated

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 241 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::OnRenderGridJobCreated(URenderGridJob * Job)
```

Границы Ctags · строки 241–248

```
243 Если (!RenderGridJobEnabledHeaderCheckbox.IsValid())
245   Завершает вызов без значения
247 Вызывает Job->SetIsEnabled(RenderGridJobEnabledHeaderCheckbox->GetCheckedState() != ECheckBoxState::Unchecked)
```

<a id="sym-320652"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnHeaderCheckboxToggled

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 250 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::OnHeaderCheckboxToggled(ECheckBoxState State)
```

Границы Ctags · строки 250–264

```
252 Объявляет — bool bRefresh = false;
254 Перебор — for (URenderGridJob* Job : RenderGridJobs)
256   Вызывает Job->SetIsEnabled(State == ECheckBoxState::Checked)
257   Записывает в bRefresh значение true
260 Если (bRefresh)
262   Вызывает Refresh()
```

<a id="sym-320653"></a>

## UE::RenderGrid::Private::SRenderGridJobList::GetDesiredHeaderEnabledCheckboxState

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 266 · function

```
ECheckBoxState UE::RenderGrid::Private::SRenderGridJobList::GetDesiredHeaderEnabledCheckboxState()
```

Границы Ctags · строки 266–284

```
268 Объявляет — ECheckBoxState State = ECheckBoxState::Checked;
269 Объявляет — bool bFirstJob = true;
270 Перебор — for (URenderGridJob* Job : RenderGridJobs)
272   Объявляет — ECheckBoxState JobState = (Job->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked);
273   Если (bFirstJob)
275     Записывает в State значение JobState
276     Записывает в bFirstJob значение false
278   Иначе
278     Если (State != JobState)
280       Возвращает ECheckBoxState::Undetermined
283 Возвращает State
```

<a id="sym-320654"></a>

## UE::RenderGrid::Private::SRenderGridJobList::AddRenderStatusColumn

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 286 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::AddRenderStatusColumn()
```

Границы Ctags · строки 286–295

```
288 Если (!RenderGridJobListWidget.IsValid())
290   Завершает вызов без значения
292 Вызывает RenderGridJobListWidget->GetHeaderRow()->AddColumn(SHeaderRow::Column(FRenderGridJobListColumns::RenderingStatus) .DefaultLabel(LOCTEXT("JobListRenderStatusColumnHeader", "Render Status")) .FixedWidth(110.0f))
```

<a id="sym-320655"></a>

## UE::RenderGrid::Private::SRenderGridJobList::RemoveRenderStatusColumn

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 297 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::RemoveRenderStatusColumn()
```

Границы Ctags · строки 297–304

```
299 Если (!RenderGridJobListWidget.IsValid())
301   Завершает вызов без значения
303 Вызывает RenderGridJobListWidget->GetHeaderRow()->RemoveColumn(FRenderGridJobListColumns::RenderingStatus)
```

<a id="sym-320656"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnObjectModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 306 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::OnObjectModified(UObject * Object)
```

Границы Ctags · строки 306–312

```
308 Если (Cast<UMoviePipelineOutputSetting>(Object) || Cast<UMovieSceneSequence>(Object) || Cast<UMovieScene>(Object) || Cast<UMovieSceneTrack>(Object) || Cast<UMovieSceneSection>(Object) || Cast<UMovieSceneSubTrack>(Object) || Cast<UMovieSceneSubSection>(Object))
310   Вызывает Refresh()
```

<a id="sym-320657"></a>

## UE::RenderGrid::Private::SRenderGridJobList::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 314 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::Refresh()
```

Границы Ctags · строки 314–354

```
316 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
318   Записывает в bPreviousIsBatchRendering значение BlueprintEditor->IsBatchRendering()
319   Объявляет — const FString SearchBarContent = (!RenderGridSearchBox.IsValid() ? TEXT("") : RenderGridSearchBox->GetText().ToString());
321   Вызывает RenderGridJobs.Empty()
322   Записывает в RenderGridWeakPtr значение BlueprintEditor->GetInstance()
323   Если (URenderGrid* Grid = RenderGridWeakPtr.Get(); IsValid(Grid))
325     Перебор — for (URenderGridJob* Job : Grid->GetRenderGridJobs())
327       Если (bPreviousIsBatchRendering || Job->MatchesSearchTerm(SearchBarContent))
329         Вызывает RenderGridJobs.Add(Job)
334   Вызывает RefreshHeaderEnabledCheckbox()
336   Вызывает RemoveRenderStatusColumn()
337   Если (bPreviousIsBatchRendering)
339     Вызывает AddRenderStatusColumn()
342   Если (RenderGridJobListWidget.IsValid())
344     Вызывает RenderGridJobListWidget->RebuildList()
346     Объявляет — TArray<URenderGridJob*> SelectedJobs = BlueprintEditor->GetSelectedRenderGridJobs().FilterByPredicate([this](URenderGridJob* Job) { return IsValid(Job) && RenderGridJobs.Contains(Job); });
350     Вызывает RenderGridJobListWidget->ClearSelection()
351     Вызывает RenderGridJobListWidget->SetItemSelection(SelectedJobs, true)
```

<a id="sym-320658"></a>

## UE::RenderGrid::Private::SRenderGridJobList::Refresh::__anon15a90f3c0102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 347 · function

```
UE::RenderGrid::Private::SRenderGridJobList::Refresh::__anon15a90f3c0102(URenderGridJob* Job)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Возвращает IsValid(Job) && RenderGridJobs.Contains(Job)
```

<a id="sym-320659"></a>

## UE::RenderGrid::Private::SRenderGridJobList::RefreshHeaderEnabledCheckbox

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 356 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::RefreshHeaderEnabledCheckbox()
```

Границы Ctags · строки 356–363

```
358 Если (!RenderGridJobEnabledHeaderCheckbox.IsValid())
360   Завершает вызов без значения
362 Вызывает RenderGridJobEnabledHeaderCheckbox->SetIsChecked(GetDesiredHeaderEnabledCheckboxState())
```

<a id="sym-320660"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 366 · function

```
void UE::RenderGrid::Private::SRenderGridJobListTable::Construct(const FArguments & InArgs,TWeakPtr<IRenderGridEditor> InBlueprintEditor,const TSharedPtr<SRenderGridJobList> & InJobListWidget)
```

Границы Ctags · строки 366–380

```
368 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
369 Записывает в JobListWidget значение InJobListWidget
371 Вызывает SListView::Construct( SListView::FArguments() .ListItemsSource(InArgs._ListItemsSource) .HeaderRow(InArgs._HeaderRow) .OnGenerateRow(this, &SRenderGridJobListTable::HandleJobListGenerateRow) .OnSelectionChanged(this, &SRenderGridJobListTable::HandleJobListSelectionChanged) .SelectionMode(ESelectionMode::Multi) .ClearSelectionOnClick(false) )
```

<a id="sym-320661"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::OnMouseButtonUp

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 382 · function

```
FReply UE::RenderGrid::Private::SRenderGridJobListTable::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 382–389

```
384 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
386   Возвращает JobListWidget->OnMouseButtonUp(MyGeometry, MouseEvent)
388 Возвращает SListView<URenderGridJob*>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-320662"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListGenerateRow

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 391 · function

```
TSharedRef<ITableRow> UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListGenerateRow(URenderGridJob * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SRenderGridJobListTableRow, OwnerTable, BlueprintEditorWeakPtr, Item, JobListWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 391–394

```
393 Возвращает SNew(SRenderGridJobListTableRow, OwnerTable, BlueprintEditorWeakPtr, Item, JobListWidget)
```

<a id="sym-320663"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListSelectionChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 396 · function

```
void UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListSelectionChanged(URenderGridJob * Item,ESelectInfo::Type SelectInfo)
```

Границы Ctags · строки 396–407

```
398 Если (SelectInfo == ESelectInfo::Type::Direct)
400   Завершает вызов без значения
402 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
404   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeJobSelection", "Change Job Selection"));
405   Вызывает BlueprintEditor->SetSelectedRenderGridJobs(GetSelectedItems())
```

<a id="sym-320664"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 410 · function

```
void UE::RenderGrid::Private::SRenderGridJobListTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<IRenderGridEditor> InBlueprintEditor,URenderGridJob * InRenderGridJob,const TSharedPtr<SRenderGridJobList> & InJobListWidget)
```

Границы Ctags · строки 410–420

```
412 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
413 Записывает в RenderGridJobWeakPtr значение InRenderGridJob
414 Записывает в JobListWidget значение InJobListWidget
416 Вызывает SMultiColumnTableRow<URenderGridJob*>::Construct(FSuperRowType::FArguments() .OnCanAcceptDrop(this, &SRenderGridJobListTableRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SRenderGridJobListTableRow::OnAcceptDrop), InOwnerTableView)
```

<a id="sym-320665"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::OnMouseButtonUp

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 422 · function

```
FReply UE::RenderGrid::Private::SRenderGridJobListTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 422–429

```
424 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
426   Возвращает JobListWidget->OnMouseButtonUp(MyGeometry, MouseEvent)
428 Возвращает SMultiColumnTableRow<URenderGridJob*>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-320666"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::OnCanAcceptDrop

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 431 · function

```
TOptional<EItemDropZone> UE::RenderGrid::Private::SRenderGridJobListTableRow::OnCanAcceptDrop(const FDragDropEvent & InEvent,EItemDropZone InItemDropZone,URenderGridJob * InJob)
```

Границы Ctags · строки 431–442

```
433 Если (BlueprintEditorWeakPtr.IsValid() && InEvent.GetOperationAs<FRenderGridJobListTableRowDragDropOp>())
435   Если (InItemDropZone == EItemDropZone::OntoItem)
437     Возвращает EItemDropZone::BelowItem
439   Возвращает InItemDropZone
441 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-320667"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::OnAcceptDrop

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 444 · function

```
FReply UE::RenderGrid::Private::SRenderGridJobListTableRow::OnAcceptDrop(const FDragDropEvent & InEvent,EItemDropZone InItemDropZone,URenderGridJob * InJob)
```

Границы Ctags · строки 444–464

```
446 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
448   Если (const TSharedPtr<FRenderGridJobListTableRowDragDropOp> DragDropOp = InEvent.GetOperationAs<FRenderGridJobListTableRowDragDropOp>())
450     Если (URenderGrid* Instance = BlueprintEditor->GetInstance(); IsValid(Instance))
452       Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveJob", "Move Job"));
453       Вызывает BlueprintEditor->MarkAsModified()
454       Если (Instance->ReorderRenderGridJob(DragDropOp->GetJob(), InJob, (InItemDropZone != EItemDropZone::AboveItem)))
456         Вызывает BlueprintEditor->GetRenderGridBlueprint()->PropagateJobsToAsset(Instance)
457         Вызывает BlueprintEditor->OnRenderGridChanged().Broadcast()
458         Возвращает FReply::Handled()
463 Возвращает FReply::Unhandled()
```

<a id="sym-320668"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 466 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Границы Ctags · строки 466–735

```
468 Если (URenderGridJob* Job = RenderGridJobWeakPtr.Get(); IsValid(Job))
470   Если (ColumnName == FRenderGridJobListColumns::DragDropHandle)
472     Возвращает SNew(SBox) .Padding(FMargin(0.0f, 2.0f, 2.0f, 2.0f)) [ SNew(SScaleBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) [ SNew(SRenderGridDragHandle<FRenderGridJobListTableRowDragDropOp>, Job) .Widget(SharedThis(this)) ] ]
486   Иначе
486     Если (ColumnName == FRenderGridJobListColumns::IsEnabled)
488       Возвращает SNew(SBox) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(Job->GetIsEnabled()) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob)) { { FScopedTransaction Transaction(LOCTEXT("ChangeJobId", "Change Job Id")); if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { BlueprintEditor->MarkAsModified(); } RenderGridJob->Modify(); RenderGridJob->SetIsEnabled(State == ECheckBoxState::Checked); } if (JobListWidget.IsValid()) { JobListWidget->RefreshHeaderEnabledCheckbox(); } } }) ]
516     Иначе
516       Если (ColumnName == FRenderGridJobListColumns::JobId)
518         Возвращает SNew(SRenderGridEditableTextBlock) .Text(FText::FromString(Job->GetJobId())) .OnTextCommitted_Lambda([this](const FText& InLabel, ETextCommit::Type InCommitInfo) -> FText { if (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob)) { const FString OldJobId = RenderGridJob->GetJobId(); const FString NewJobId = FRenderGridUtils::PurgeJobIdOrReturnEmptyString(InLabel.ToString()); if (NewJobId.IsEmpty() || (RenderGridJob->GetJobId() == NewJobId)) { return FText::FromString(OldJobId); } if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { if (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid)) { if (Grid->DoesJobIdExist(NewJobId)) { FMessageDialog::Open( EAppMsgType::Ok, FText::Format(LOCTEXT("JobIdNotUniqueMessage", "Job ID \"{0}\" is not unique."), FText::FromString(NewJobId)), LOCTEXT("JobIdNotUniqueTitle", "Duplicate Job IDs")); return FText::FromString(OldJobId); } FScopedTransaction Transaction(LOCTEXT("ChangeJobId", "Change Job Id")); BlueprintEditor->MarkAsModified(); RenderGridJob->Modify(); RenderGridJob->SetJobId(NewJobId); return FText::FromString(RenderGridJob->GetJobId()); } } return FText::FromString(OldJobId); } return FText(); })
557       Иначе
557         Если (ColumnName == FRenderGridJobListColumns::JobName)
559           Возвращает SNew(SRenderGridEditableTextBlock) .Text(FText::FromString(Job->GetJobName())) .OnTextCommitted_Lambda([this](const FText& InLabel, ETextCommit::Type InCommitInfo) -> FText { if (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob)) { FScopedTransaction Transaction(LOCTEXT("ChangeJobName", "Change Job Name")); if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { BlueprintEditor->MarkAsModified(); } RenderGridJob->Modify(); RenderGridJob->SetJobName(InLabel.ToString()); return FText::FromString(RenderGridJob->GetJobName()); } return FText(); })
578         Иначе
578           Если (ColumnName == FRenderGridJobListColumns::OutputDirectory)
580             Возвращает SNew(SRenderGridFileSelectorTextBlock) .Text(FText::FromString(Job->GetOutputDirectoryForDisplay())) .FolderPath_Lambda([this]() -> FString { if (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob)) { return RenderGridJob->GetOutputDirectory(); } return FString(); }) .OnTextCommitted_Lambda([this](const FText& InLabel, ETextCommit::Type InCommitInfo) -> FText { if (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob)) { FScopedTransaction Transaction(LOCTEXT("ChangeJobOutputDirectory", "Change Job Output Directory")); if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { BlueprintEditor->MarkAsModified(); } RenderGridJob->Modify(); RenderGridJob->SetOutputDirectory(InLabel.ToString()); return FText::FromString(RenderGridJob->GetOutputDirectoryForDisplay()); } return FText(); })
607           Иначе
607             Если (ColumnName == FRenderGridJobListColumns::RenderPreset)
609               Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UMoviePipelinePrimaryConfig::StaticClass()) .ObjectPath_Lambda([this]() -> FString { if (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob)) { if (UMoviePipelinePrimaryConfig* Preset = RenderGridJob->GetRenderPreset(); IsValid(Preset)) { return Preset->GetPathName(); } } return FString(); }) .OnObjectChanged_Lambda([this](const FAssetData& AssetData) -> void { if (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob)) { { FScopedTransaction Transaction(LOCTEXT("ChangeJobRenderPreset", "Change Job Render Preset")); if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { BlueprintEditor->MarkAsModified(); } RenderGridJob->Modify(); RenderGridJob->SetRenderPreset(nullptr); if (UObject* AssetDataAsset = AssetData.GetAsset(); IsValid(AssetDataAsset)) { if (UMoviePipelinePrimaryConfig* Preset = Cast<UMoviePipelinePrimaryConfig>(AssetDataAsset)) { RenderGridJob->SetRenderPreset(Preset); } } } if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { BlueprintEditor->OnRenderGridChanged().Broadcast(); } } }) .AllowClear(true) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(false)
655             Иначе
655               Если ((ColumnName == FRenderGridJobListColumns::StartFrame) || (ColumnName == FRenderGridJobListColumns::EndFrame))
657                 Объявляет — FText Text;
658                 Если (TOptional<int32> Frame = ((ColumnName == FRenderGridJobListColumns::StartFrame) ? Job->GetStartFrame() : Job->GetEndFrame()))
660                   Записывает в Text значение FText::AsNumber(*Frame)
662                 Возвращает SNew(SBox) .VAlign(VAlign_Center) //.HAlign(HAlign_Right) .Padding(FMargin(10, 0)) [ SNew(STextBlock).Text(Text) ]
670               Иначе
670                 Если (ColumnName == FRenderGridJobListColumns::Tags)
674                 Иначе
674                   Если (ColumnName == FRenderGridJobListColumns::Resolution)
676                     Объявляет — FIntPoint Resolution = Job->GetOutputResolution();
678                     Объявляет — FNumberFormattingOptions NumberFormattingOptions;
679                     Записывает в NumberFormattingOptions.UseGrouping значение false
681                     Объявляет — FText ResolutionFormat = LOCTEXT("Resolution", "{Width} x {Height}");
682                     Объявляет — FFormatNamedArguments ResolutionArguments;
683                     Вызывает ResolutionArguments.Add(TEXT("Width"), FText::AsNumber(Resolution.X, &NumberFormattingOptions))
684                     Вызывает ResolutionArguments.Add(TEXT("Height"), FText::AsNumber(Resolution.Y, &NumberFormattingOptions))
685                     Объявляет — FText Text = FText::Format(ResolutionFormat, ResolutionArguments);
687                     Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(10, 0)) [ SNew(STextBlock).Text(Text) ]
694                   Иначе
694                     Если (ColumnName == FRenderGridJobListColumns::Duration)
696                       Объявляет — FText Text;
697                       Если (TOptional<double> Duration = Job->GetDuration())
699                         Объявляет — FTimespan Timespan = FTimespan::FromSeconds(*Duration);
700                         Объявляет — int32 Hours = static_cast<int32>(Timespan.GetTotalHours());
701                         Объявляет — int32 Minutes = Timespan.GetMinutes();
702                         Объявляет — int32 Seconds = Timespan.GetSeconds();
704                         Объявляет — FNumberFormattingOptions NumberFormattingOptions;
705                         Записывает в NumberFormattingOptions.MinimumIntegralDigits значение 2
706                         Записывает в NumberFormattingOptions.MaximumIntegralDigits значение 2
708                         Объявляет — FText TimespanFormat = NSLOCTEXT("Timespan", "Format_HoursMinutesSeconds", "{Hours}:{Minutes}:{Seconds}");
709                         Объявляет — FFormatNamedArguments TimeArguments;
710                         Вызывает TimeArguments.Add(TEXT("Hours"), Hours)
711                         Вызывает TimeArguments.Add(TEXT("Minutes"), FText::AsNumber(Minutes, &NumberFormattingOptions))
712                         Вызывает TimeArguments.Add(TEXT("Seconds"), FText::AsNumber(Seconds, &NumberFormattingOptions))
713                         Записывает в Text значение FText::Format(TimespanFormat, TimeArguments)
715                       Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(Text) ]
721                     Иначе
721                       Если (ColumnName == FRenderGridJobListColumns::RenderingStatus)
723                         Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { return GetRenderStatusText(); }) ]
734 Возвращает SNullWidget::NullWidget
```

<a id="sym-320669"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0202

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 494 · function

```
UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0202(ECheckBoxState State)
```

Лямбда AST · строки 494–513

```
493 Захват лямбды — [this]
495 Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
498   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeJobId", "Change Job Id"));
499   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
501     Вызывает BlueprintEditor->MarkAsModified()
503   Вызывает RenderGridJob->Modify()
505   Вызывает RenderGridJob->SetIsEnabled(State == ECheckBoxState::Checked)
508   Если (JobListWidget.IsValid())
510     Вызывает JobListWidget->RefreshHeaderEnabledCheckbox()
```

<a id="sym-320670"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0302

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 521 · function

```
FText UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0302(const FText& InLabel, ETextCommit::Type InCommitInfo)
```

Лямбда AST · строки 521–555

```
520 Захват лямбды — [this]
522 Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
524   Объявляет — const FString OldJobId = RenderGridJob->GetJobId();
525   Объявляет — const FString NewJobId = FRenderGridUtils::PurgeJobIdOrReturnEmptyString(InLabel.ToString());
526   Если (NewJobId.IsEmpty() || (RenderGridJob->GetJobId() == NewJobId))
528     Возвращает FText::FromString(OldJobId)
531   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
533     Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
535       Если (Grid->DoesJobIdExist(NewJobId))
537         Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format(LOCTEXT("JobIdNotUniqueMessage", "Job ID \"{0}\" is not unique."), FText::FromString(NewJobId)), LOCTEXT("JobIdNotUniqueTitle", "Duplicate Job IDs"))
541         Возвращает FText::FromString(OldJobId)
544       Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeJobId", "Change Job Id"));
545       Вызывает BlueprintEditor->MarkAsModified()
546       Вызывает RenderGridJob->Modify()
548       Вызывает RenderGridJob->SetJobId(NewJobId)
549       Возвращает FText::FromString(RenderGridJob->GetJobId())
552   Возвращает FText::FromString(OldJobId)
554 Возвращает FText()
```

<a id="sym-320671"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0402

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 562 · function

```
FText UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0402(const FText& InLabel, ETextCommit::Type InCommitInfo)
```

Лямбда AST · строки 562–576

```
561 Захват лямбды — [this]
563 Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
565   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeJobName", "Change Job Name"));
566   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
568     Вызывает BlueprintEditor->MarkAsModified()
570   Вызывает RenderGridJob->Modify()
572   Вызывает RenderGridJob->SetJobName(InLabel.ToString())
573   Возвращает FText::FromString(RenderGridJob->GetJobName())
575 Возвращает FText()
```

<a id="sym-320672"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0502

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 583 · function

```
FString UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0502()
```

Лямбда AST · строки 583–589

```
582 Захват лямбды — [this]
584 Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
586   Возвращает RenderGridJob->GetOutputDirectory()
588 Возвращает FString()
```

<a id="sym-320673"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0602

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 591 · function

```
FText UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0602(const FText& InLabel, ETextCommit::Type InCommitInfo)
```

Лямбда AST · строки 591–605

```
590 Захват лямбды — [this]
592 Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
594   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeJobOutputDirectory", "Change Job Output Directory"));
595   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
597     Вызывает BlueprintEditor->MarkAsModified()
599   Вызывает RenderGridJob->Modify()
601   Вызывает RenderGridJob->SetOutputDirectory(InLabel.ToString())
602   Возвращает FText::FromString(RenderGridJob->GetOutputDirectoryForDisplay())
604 Возвращает FText()
```

<a id="sym-320674"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0702

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 612 · function

```
FString UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0702()
```

Лямбда AST · строки 612–621

```
611 Захват лямбды — [this]
613 Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
615   Если (UMoviePipelinePrimaryConfig* Preset = RenderGridJob->GetRenderPreset(); IsValid(Preset))
617     Возвращает Preset->GetPathName()
620 Возвращает FString()
```

<a id="sym-320675"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0802

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 623 · function

```
void UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0802(const FAssetData& AssetData)
```

Лямбда AST · строки 623–649

```
622 Захват лямбды — [this]
624 Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
627   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeJobRenderPreset", "Change Job Render Preset"));
628   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
630     Вызывает BlueprintEditor->MarkAsModified()
632   Вызывает RenderGridJob->Modify()
634   Вызывает RenderGridJob->SetRenderPreset(nullptr)
635   Если (UObject* AssetDataAsset = AssetData.GetAsset(); IsValid(AssetDataAsset))
637     Если (UMoviePipelinePrimaryConfig* Preset = Cast<UMoviePipelinePrimaryConfig>(AssetDataAsset))
639       Вызывает RenderGridJob->SetRenderPreset(Preset)
644   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
646     Вызывает BlueprintEditor->OnRenderGridChanged().Broadcast()
```

<a id="sym-320676"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0902

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 728 · function

```
FText UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn::__anon15a90f3c0902()
```

Лямбда AST · строки 728–730

```
727 Захват лямбды — [this]
729 Возвращает GetRenderStatusText()
```

<a id="sym-320677"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GetRenderStatusText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.cpp, строка 737 · function

```
FText UE::RenderGrid::Private::SRenderGridJobListTableRow::GetRenderStatusText() const
```

Границы Ctags · строки 737–750

```
739 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
741   Если (URenderGridQueue* RenderQueue = BlueprintEditor->GetBatchRenderQueue(); IsValid(RenderQueue))
743     Если (URenderGridJob* RenderGridJob = RenderGridJobWeakPtr.Get(); IsValid(RenderGridJob))
745       Возвращает FText::FromString(RenderQueue->GetJobStatus(RenderGridJob))
749 Возвращает FText()
```

<a id="sym-320678"></a>

## UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 34 · prototype

```
UE::RenderGrid::Private::DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnRenderGridJobListEditableTextBlockTextCommitted,const FText &,ETextCommit::Type)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnRenderGridJobListEditableTextBlockTextCommitted,const FText &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-320679"></a>

## UE::RenderGrid::Private::SRenderGridJobList::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 43 · function

```
UE::RenderGrid::Private::SRenderGridJobList::SLATE_BEGIN_ARGS(SRenderGridJobList)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-320680"></a>

## UE::RenderGrid::Private::SRenderGridJobList::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 44 · prototype

```
UE::RenderGrid::Private::SRenderGridJobList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320681"></a>

## UE::RenderGrid::Private::SRenderGridJobList::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 47 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320682"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnMouseButtonUp

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 50 · prototype

```
FReply UE::RenderGrid::Private::SRenderGridJobList::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-320683"></a>

## UE::RenderGrid::Private::SRenderGridJobList::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 54 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::Refresh()
```

[Разбор связанной реализации](symbols-0321.md#sym-320657)

Комментарий исходника

```
Refreshes the content of this widget.
```

<a id="sym-320684"></a>

## UE::RenderGrid::Private::SRenderGridJobList::RefreshHeaderEnabledCheckbox

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 57 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::RefreshHeaderEnabledCheckbox()
```

[Разбор связанной реализации](symbols-0321.md#sym-320659)

Комментарий исходника

```
Refreshes the state of the header is-job-enabled checkbox.
```

<a id="sym-320685"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnRenderGridJobCreated

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 61 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::OnRenderGridJobCreated(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0321.md#sym-320651)

Комментарий исходника

```
Gets called when a render grid job is created.
```

<a id="sym-320686"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnHeaderCheckboxToggled

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 64 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::OnHeaderCheckboxToggled(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0321.md#sym-320652)

Комментарий исходника

```
Gets called when the header is-job-enabled checkbox is toggled.
```

<a id="sym-320687"></a>

## UE::RenderGrid::Private::SRenderGridJobList::GetDesiredHeaderEnabledCheckboxState

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 67 · prototype

```
ECheckBoxState UE::RenderGrid::Private::SRenderGridJobList::GetDesiredHeaderEnabledCheckboxState()
```

[Разбор связанной реализации](symbols-0321.md#sym-320653)

Комментарий исходника

```
Gets the desired state of the header is-job-enabled checkbox.
```

<a id="sym-320688"></a>

## UE::RenderGrid::Private::SRenderGridJobList::AddRenderStatusColumn

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 70 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::AddRenderStatusColumn()
```

[Разбор связанной реализации](symbols-0321.md#sym-320654)

Комментарий исходника

```
Adds the render status column to the job list.
```

<a id="sym-320689"></a>

## UE::RenderGrid::Private::SRenderGridJobList::RemoveRenderStatusColumn

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 73 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::RemoveRenderStatusColumn()
```

[Разбор связанной реализации](symbols-0321.md#sym-320655)

Комментарий исходника

```
Removes the render status column from the job list.
```

<a id="sym-320690"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnObjectModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 76 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobList::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0321.md#sym-320656)

<a id="sym-320691"></a>

## UE::RenderGrid::Private::SRenderGridJobList::OnSearchBarTextChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 77 · function

```
void UE::RenderGrid::Private::SRenderGridJobList::OnSearchBarTextChanged(const FText & Text)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает Refresh()
```

<a id="sym-320692"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 109 · function

```
UE::RenderGrid::Private::SRenderGridJobListTable::SLATE_BEGIN_ARGS(SRenderGridJobListTable)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-320693"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::SLATE_ARGUMENT

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 110 · prototype

```
UE::RenderGrid::Private::SRenderGridJobListTable::SLATE_ARGUMENT(const TArray<URenderGridJob * > *,ListItemsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-320694"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::OnMouseButtonUp

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 117 · prototype

```
FReply UE::RenderGrid::Private::SRenderGridJobListTable::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0321.md#sym-320661)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-320695"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListGenerateRow

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 122 · prototype

```
TSharedRef<ITableRow> UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListGenerateRow(URenderGridJob * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0321.md#sym-320662)

Комментарий исходника

```
Callback for generating a row widget in the session tree view.
```

<a id="sym-320696"></a>

## UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListSelectionChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 125 · prototype

```
void UE::RenderGrid::Private::SRenderGridJobListTable::HandleJobListSelectionChanged(URenderGridJob * Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0321.md#sym-320663)

Комментарий исходника

```
Callback for session tree view selection changes.
```

<a id="sym-320697"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 142 · function

```
UE::RenderGrid::Private::SRenderGridJobListTableRow::SLATE_BEGIN_ARGS(SRenderGridJobListTableRow)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-320698"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 143 · prototype

```
UE::RenderGrid::Private::SRenderGridJobListTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320699"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::OnMouseButtonUp

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 148 · prototype

```
FReply UE::RenderGrid::Private::SRenderGridJobListTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0321.md#sym-320665)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-320700"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::OnCanAcceptDrop

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 151 · prototype

```
TOptional<EItemDropZone> UE::RenderGrid::Private::SRenderGridJobListTableRow::OnCanAcceptDrop(const FDragDropEvent & InEvent,EItemDropZone InItemDropZone,URenderGridJob * InJob)
```

[Разбор связанной реализации](symbols-0321.md#sym-320666)

<a id="sym-320701"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::OnAcceptDrop

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 152 · prototype

```
FReply UE::RenderGrid::Private::SRenderGridJobListTableRow::OnAcceptDrop(const FDragDropEvent & InEvent,EItemDropZone InItemDropZone,URenderGridJob * InJob)
```

[Разбор связанной реализации](symbols-0321.md#sym-320667)

<a id="sym-320702"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 153 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridJobListTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0321.md#sym-320668)

<a id="sym-320703"></a>

## UE::RenderGrid::Private::SRenderGridJobListTableRow::GetRenderStatusText

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 155 · prototype

```
FText UE::RenderGrid::Private::SRenderGridJobListTableRow::GetRenderStatusText() const
```

[Разбор связанной реализации](symbols-0321.md#sym-320677)

<a id="sym-320704"></a>

## UE::RenderGrid::Private::FRenderGridJobListTableRowDragDropOp::FRenderGridJobListTableRowDragDropOp

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 180 · function

```
UE::RenderGrid::Private::FRenderGridJobListTableRowDragDropOp::FRenderGridJobListTableRowDragDropOp(const TSharedPtr<WidgetType> InWidget,const HeldItemType InJob)
```

AST · строки 180–190

```
181 Инициализирует — : Job(InJob)
183 Записывает в DecoratorWidget значение SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ InWidget.ToSharedRef() ]
```

<a id="sym-320705"></a>

## UE::RenderGrid::Private::FRenderGridJobListTableRowDragDropOp::GetJob

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 192 · function

```
HeldItemType UE::RenderGrid::Private::FRenderGridJobListTableRowDragDropOp::GetJob() const
```

AST · строки 192–195

```
194 Возвращает Job
```

<a id="sym-320706"></a>

## UE::RenderGrid::Private::FRenderGridJobListTableRowDragDropOp::GetDefaultDecorator

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridJobList.h, строка 197 · function

```
TSharedPtr<SWidget> UE::RenderGrid::Private::FRenderGridJobListTableRowDragDropOp::GetDefaultDecorator() const
```

AST · строки 197–200

```
199 Возвращает DecoratorWidget
```

<a id="sym-320707"></a>

## UE::RenderGrid::Private::SRenderGridProps::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridProps.cpp, строка 14 · function

```
void UE::RenderGrid::Private::SRenderGridProps::Tick(const FGeometry &,const double,const float)
```

Границы Ctags · строки 14–26

```
16 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
18   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
20     Если (WidgetPropsSourceWeakPtr != Grid->GetPropsSource())
22       Вызывает Refresh()
```

<a id="sym-320708"></a>

## UE::RenderGrid::Private::SRenderGridProps::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridProps.cpp, строка 30 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridProps::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 30–48

```
32 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
34 Вызывает SAssignNew(WidgetContainer, SBorder) .Padding(8.0f) .BorderImage(new FSlateNoResource())
38 Вызывает Refresh()
40 Вызывает InBlueprintEditor->OnRenderGridPreviewRenderedFirstTimeSinceAppStart().AddSP(this, &SRenderGridProps::Refresh)
41 Вызывает InBlueprintEditor->OnRenderGridShouldHideUIChanged().AddSP(this, &SRenderGridProps::Refresh)
42 Вызывает InBlueprintEditor->OnRenderGridJobsSelectionChanged().AddSP(this, &SRenderGridProps::Refresh)
44 Операция — ChildSlot [ WidgetContainer.ToSharedRef() ]
```

<a id="sym-320709"></a>

## UE::RenderGrid::Private::SRenderGridProps::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridProps.cpp, строка 52 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridProps::Refresh()
```

Границы Ctags · строки 52–77

```
54 Если (!WidgetContainer.IsValid())
56   Завершает вызов без значения
58 Вызывает WidgetContainer->ClearContent()
60 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
62   Если (!BlueprintEditor->ShouldHideUI())
64     Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
66       Записывает в WidgetPropsSourceWeakPtr значение Grid->GetPropsSource()
67       Если (URenderGridPropsSourceBase* WidgetPropsSource = WidgetPropsSourceWeakPtr.Get(); IsValid(WidgetPropsSource))
69         Если (const TSharedPtr<SRenderGridPropsBase> Widget = IRenderGridEditorModule::Get().CreatePropsSourceWidget(WidgetPropsSource, BlueprintEditor))
71           Вызывает WidgetContainer->SetContent(Widget.ToSharedRef())
```

<a id="sym-320710"></a>

## UE::RenderGrid::Private::SRenderGridProps::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridProps.h, строка 29 · function

```
UE::RenderGrid::Private::SRenderGridProps::SLATE_BEGIN_ARGS(SRenderGridProps)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-320711"></a>

## UE::RenderGrid::Private::SRenderGridProps::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridProps.h, строка 30 · prototype

```
UE::RenderGrid::Private::SRenderGridProps::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320712"></a>

## UE::RenderGrid::Private::SRenderGridProps::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridProps.h, строка 33 · prototype

```
void UE::RenderGrid::Private::SRenderGridProps::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320713"></a>

## UE::RenderGrid::Private::SRenderGridProps::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridProps.h, строка 36 · prototype

```
void UE::RenderGrid::Private::SRenderGridProps::Refresh()
```

Комментарий исходника

```
Refreshes the content of this widget.
```

<a id="sym-320714"></a>

## UE::RenderGrid::Private::SRenderGridPropsLocal::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsLocal.cpp, строка 13 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridPropsLocal::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor,URenderGridPropsSourceLocal * InPropsSource)
```

Границы Ctags · строки 13–17

```
15 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
16 Записывает в PropsSourceWeakPtr значение InPropsSource
```

<a id="sym-320715"></a>

## UE::RenderGrid::Private::SRenderGridPropsLocal::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsLocal.h, строка 24 · function

```
UE::RenderGrid::Private::SRenderGridPropsLocal::SLATE_BEGIN_ARGS(SRenderGridPropsLocal)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-320716"></a>

## UE::RenderGrid::Private::SRenderGridPropsLocal::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsLocal.h, строка 25 · prototype

```
UE::RenderGrid::Private::SRenderGridPropsLocal::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320717"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.cpp, строка 18 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor,URenderGridPropsSourceRemoteControl * InPropsSource)
```

Границы Ctags · строки 18–48

```
20 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
21 Записывает в PropsSourceWeakPtr значение InPropsSource
23 Вызывает SAssignNew(RowWidgetsContainer, SVerticalBox)
24 Вызывает UpdateStoredValuesAndRefresh(true)
26 Вызывает InBlueprintEditor->OnRenderGridJobsSelectionChanged().AddSP(this, &SRenderGridPropsRemoteControl::OnRenderGridJobsSelectionChanged)
27 Если (IsValid(InPropsSource))
29   Если (TObjectPtr<URemoteControlPreset> Preset = InPropsSource->GetProps()->GetRemoteControlPreset())
31     Вызывает Preset->OnEntityExposed().AddSP(this, &SRenderGridPropsRemoteControl::OnRemoteControlEntitiesExposed)
32     Вызывает Preset->OnEntityUnexposed().AddSP(this, &SRenderGridPropsRemoteControl::OnRemoteControlEntitiesUnexposed)
33     Вызывает Preset->OnEntitiesUpdated().AddSP(this, &SRenderGridPropsRemoteControl::OnRemoteControlEntitiesUpdated)
34     Вызывает Preset->OnPresetLayoutModified().AddSP(this, &SRenderGridPropsRemoteControl::OnRemoteControlPresetLayoutModified)
35     Вызывает Preset->OnExposedPropertiesModified().AddSP(this, &SRenderGridPropsRemoteControl::OnRemoteControlExposedPropertiesModified)
39 Операция — ChildSlot [ SNew(SBorder) .Padding(8.0f) .BorderImage(new FSlateNoResource()) [ RowWidgetsContainer.ToSharedRef() ] ]
```

<a id="sym-320718"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::UpdateStoredValuesAndRefresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.cpp, строка 53 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::UpdateStoredValuesAndRefresh(const bool bForce)
```

Границы Ctags · строки 53–60

```
55 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
57   Вызывает IRenderGridModule::Get().GetManager().UpdateStoredRenderGridJobsPropValues(BlueprintEditor->GetInstance())
58   Вызывает Refresh(bForce)
```

<a id="sym-320719"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.cpp, строка 62 · function

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::Refresh(const bool bForce)
```

Границы Ctags · строки 62–134

```
64 Если (!RowWidgetsContainer.IsValid())
66   Завершает вызов без значения
69 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
71   Объявляет — TArray<FRenderGridRemoteControlGenerateWidgetArgs> NewRowWidgetsArgs;
72   Если (URenderGridPropsSourceRemoteControl* PropsSource = PropsSourceWeakPtr.Get(); IsValid(PropsSource))
74     Объявляет — URenderGridPropsRemoteControl* Props = PropsSource->GetProps();
75     Перебор — for (URenderGridPropRemoteControl* Prop : Props->GetAllCasted())
77       Объявляет — TArray<uint8> PropData;
78       Если (!GetSelectedJobFieldValue(Prop->GetRemoteControlEntity(), PropData))
80         Переходит к следующей итерации — continue;
83       Если (!BlueprintEditor->IsCurrentlyRenderingOrPlaying())
85         Если (!Prop->SetValue(PropData))
87           Переходит к следующей итерации — continue;
90       Иначе
90         Если (!Prop->CanSetValue(PropData))
92           Переходит к следующей итерации — continue;
95       Если (URemoteControlPreset* Preset = Props->GetRemoteControlPreset(); IsValid(Preset))
97         Объявляет — TSharedPtr<FRemoteControlField> EntityField = StaticCastSharedPtr<FRemoteControlField>(Prop->GetRemoteControlEntity());
98         Объявляет — FRenderGridRemoteControlGenerateWidgetArgs Args;
99         Записывает в Args.Preset значение Preset
100         Записывает в Args.Entity значение Prop->GetRemoteControlEntity()
101         Записывает в Args.EntityFieldLabel значение EntityField.IsValid() ? EntityField->GetLabel() : FName()
102         Записывает в Args.ColumnSizeData.LeftColumnWidth значение 0.3
103         Записывает в Args.ColumnSizeData.RightColumnWidth значение 0.7
104         Вызывает NewRowWidgetsArgs.Add(Args)
109   Если (bForce || (RowWidgetsArgs != NewRowWidgetsArgs))
111     Записывает в RowWidgetsArgs значение NewRowWidgetsArgs
112     Вызывает RowWidgetsContainer->ClearChildren()
113     Вызывает RowWidgets.Empty()
114     Перебор — for (const FRenderGridRemoteControlGenerateWidgetArgs& RowWidgetArgs : RowWidgetsArgs)
116       Объявляет — TSharedPtr<SRenderGridRemoteControlTreeNode> RowWidget = SRenderGridRemoteControlField::MakeInstance(RowWidgetArgs);
117       Вызывает RowWidgets.Add(RowWidget)
118       Операция — RowWidgetsContainer->AddSlot() .Padding(0.0f) .AutoHeight() [ RowWidget.ToSharedRef() ]
126   Иначе
128     Перебор — for (const TSharedPtr<SRenderGridRemoteControlTreeNode>& RowWidget : RowWidgets)
130       Вызывает RowWidget->RefreshValue()
```

<a id="sym-320720"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlExposedPropertiesModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.cpp, строка 137 · function

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlExposedPropertiesModified(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedProperties)
```

Границы Ctags · строки 137–193

```
139 Если (!IsValid(Preset))
141   Завершает вызов без значения
143 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
145   Если (BlueprintEditor->IsCurrentlyRenderingOrPlaying())
147     Завершает вызов без значения
150   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
152     Если (Grid->IsCurrentlyExecutingUserCode())
154       Завершает вызов без значения
157     Объявляет — bool bModified = false;
158     Перебор — for (const FGuid& Id : ModifiedProperties)
160       Если (const TSharedPtr<FRemoteControlEntity> Entity = Preset->GetExposedEntity<FRemoteControlEntity>(Id).Pin())
162         Объявляет — TArray<uint8> Bytes;
163         Если (!URenderGridPropRemoteControl::GetValueOfEntity(Entity, Bytes))
165           Переходит к следующей итерации — continue;
167         Объявляет — TArray<uint8> StoredBytes;
168         Если (!GetSelectedJobFieldValue(Entity, StoredBytes))
170           Переходит к следующей итерации — continue;
172         Если (Bytes == StoredBytes)
174           Переходит к следующей итерации — continue;
177         Если (!SetSelectedJobFieldValue(Entity, Bytes))
179           Переходит к следующей итерации — continue;
181         Записывает в bModified значение true
185     Если (bModified)
187       Вызывает BlueprintEditor->MarkAsModified()
188       Вызывает BlueprintEditor->OnRenderGridChanged().Broadcast()
189       Вызывает Refresh()
```

<a id="sym-320721"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJob

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.cpp, строка 196 · function

```
URenderGridJob * UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJob()
```

Границы Ctags · строки 196–206

```
198 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
200   Если (const TArray<URenderGridJob*> SelectedJobs = BlueprintEditor->GetSelectedRenderGridJobs(); (SelectedJobs.Num() == 1))
202     Возвращает SelectedJobs[0]
205 Возвращает nullptr
```

<a id="sym-320722"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJobFieldValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.cpp, строка 208 · function

```
bool UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJobFieldValue(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,TArray<uint8> & OutBytes)
```

Границы Ctags · строки 208–219

```
210 Вызывает OutBytes.Empty()
211 Если (RemoteControlEntity.IsValid())
213   Если (URenderGridJob* SelectedJob = GetSelectedJob(); IsValid(SelectedJob))
215     Возвращает SelectedJob->GetRemoteControlValueBytes(RemoteControlEntity, OutBytes)
218 Возвращает false
```

<a id="sym-320723"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SetSelectedJobFieldValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.cpp, строка 221 · function

```
bool UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SetSelectedJobFieldValue(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

Границы Ctags · строки 221–233

```
223 Если (RemoteControlEntity.IsValid())
225   Если (URenderGridJob* SelectedJob = GetSelectedJob(); IsValid(SelectedJob))
227     Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeJobProperty", "Change Job Property"));
228     Вызывает SelectedJob->Modify()
229     Возвращает SelectedJob->SetRemoteControlValueBytes(RemoteControlEntity, Bytes)
232 Возвращает false
```

<a id="sym-320724"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 28 · function

```
UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SLATE_BEGIN_ARGS(SRenderGridPropsRemoteControl)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-320725"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 29 · prototype

```
UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320726"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::UpdateStoredValuesAndRefresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 34 · prototype

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::UpdateStoredValuesAndRefresh(const bool bForce=false)
```

Комментарий исходника

```
Obtain the latest prop values and refreshes the content of this widget.
```

<a id="sym-320727"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 37 · prototype

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::Refresh(const bool bForce=false)
```

[Разбор связанной реализации](symbols-0321.md#sym-320719)

Комментарий исходника

```
Refreshes the content of this widget.
```

<a id="sym-320728"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRenderGridJobsSelectionChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 40 · function

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRenderGridJobsSelectionChanged()
```

Передаёт управление Refresh с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает Refresh(true)
```

<a id="sym-320729"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlEntitiesExposed

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 41 · function

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlEntitiesExposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

Передаёт управление UpdateStoredValuesAndRefresh с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает UpdateStoredValuesAndRefresh(true)
```

<a id="sym-320730"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlEntitiesUnexposed

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 42 · function

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlEntitiesUnexposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

Передаёт управление UpdateStoredValuesAndRefresh с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает UpdateStoredValuesAndRefresh(true)
```

<a id="sym-320731"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlEntitiesUpdated

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 43 · function

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlEntitiesUpdated(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedEntities)
```

Передаёт управление UpdateStoredValuesAndRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает UpdateStoredValuesAndRefresh()
```

<a id="sym-320732"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlPresetLayoutModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 44 · function

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlPresetLayoutModified(URemoteControlPreset * Preset)
```

Передаёт управление UpdateStoredValuesAndRefresh с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает UpdateStoredValuesAndRefresh(true)
```

<a id="sym-320733"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlExposedPropertiesModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 45 · prototype

```
void UE::RenderGrid::Private::SRenderGridPropsRemoteControl::OnRemoteControlExposedPropertiesModified(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedProperties)
```

[Разбор связанной реализации](symbols-0321.md#sym-320720)

<a id="sym-320734"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJob

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 49 · prototype

```
URenderGridJob * UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJob()
```

[Разбор связанной реализации](symbols-0321.md#sym-320721)

Комментарий исходника

```
Returns the currently selected render grid job if 1 render grid job is currently selected, returns nullptr otherwise.
```

<a id="sym-320735"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJobFieldValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 52 · prototype

```
bool UE::RenderGrid::Private::SRenderGridPropsRemoteControl::GetSelectedJobFieldValue(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-0321.md#sym-320722)

Комментарий исходника

```
Obtains the value (as bytes) of the given prop (the given remote control entity), returns true if it succeeded, returns false otherwise.
```

<a id="sym-320736"></a>

## UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SetSelectedJobFieldValue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridPropsRemoteControl.h, строка 55 · prototype

```
bool UE::RenderGrid::Private::SRenderGridPropsRemoteControl::SetSelectedJobFieldValue(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0321.md#sym-320723)

Комментарий исходника

```
Sets the value of the given prop (the given remote control entity) with the given value (as bytes), returns true if it succeeded, returns false otherwise.
```

<a id="sym-320737"></a>

## UE::RenderGrid::Private::SRenderGridViewer::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.cpp, строка 16 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridViewer::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 16–61

```
18 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
19 Записывает в ViewerMode значение ERenderGridViewerMode::Live
20 Записывает в CachedViewerMode значение ERenderGridViewerMode::None
22 Вызывает SAssignNew(WidgetContainer, SBorder) .Padding(0.0f) .BorderImage(new FSlateNoResource())
26 Вызывает Refresh()
27 Вызывает InBlueprintEditor->OnRenderGridShouldHideUIChanged().AddSP(this, &SRenderGridViewer::Refresh)
29 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(27.5f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ CreateViewerModeButton(LOCTEXT("Viewport", "Viewport"), ERenderGridViewerMode::Live) ] + SHorizontalBox::Slot() [ CreateViewerModeButton(LOCTEXT("Preview Frame", "Preview Frame"), ERenderGridViewerMode::Preview) ] + SHorizontalBox::Slot() [ CreateViewerModeButton(LOCTEXT("Rendered", "Rendered"), ERenderGridViewerMode::Rendered) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ WidgetContainer.ToSharedRef() ] ]
```

<a id="sym-320738"></a>

## UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.cpp, строка 63 · function

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton(const FText & ButtonText,const ERenderGridViewerMode ButtonViewerMode)
```

Границы Ctags · строки 63–89

```
65 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "PlacementBrowser.Tab") .IsChecked_Lambda([this, ButtonViewerMode]() -> ECheckBoxState { return (ViewerMode == ButtonViewerMode) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, ButtonViewerMode](ECheckBoxState State) { if (State != ECheckBoxState::Checked) { return; } ViewerMode = ButtonViewerMode; Refresh(); }) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ButtonText) ] ]
```

<a id="sym-320739"></a>

## UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton::__anonf0f205770102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.cpp, строка 68 · function

```
ECheckBoxState UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton::__anonf0f205770102()
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this, ButtonViewerMode]
69 Возвращает (ViewerMode == ButtonViewerMode) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-320740"></a>

## UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton::__anonf0f205770202

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.cpp, строка 72 · function

```
UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton::__anonf0f205770202(ECheckBoxState State)
```

Лямбда AST · строки 72–79

```
71 Захват лямбды — [this, ButtonViewerMode]
73 Если (State != ECheckBoxState::Checked)
75   Завершает вызов без значения
77 Записывает в ViewerMode значение ButtonViewerMode
78 Вызывает Refresh()
```

<a id="sym-320741"></a>

## UE::RenderGrid::Private::SRenderGridViewer::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.cpp, строка 93 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridViewer::Refresh()
```

Границы Ctags · строки 93–129

```
95 Если (!WidgetContainer.IsValid())
97   Завершает вызов без значения
99 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
101   Объявляет — ERenderGridViewerMode CurrentViewerMode = (BlueprintEditor->ShouldHideUI() ? ERenderGridViewerMode::None : ViewerMode);
102   Если (CurrentViewerMode == CachedViewerMode)
104     Завершает вызов без значения
107   Записывает в CachedViewerMode значение CurrentViewerMode
108   Вызывает WidgetContainer->ClearContent()
110   Выбор ветви — switch (CachedViewerMode)
112     Ветка ERenderGridViewerMode::Preview
113       Вызывает WidgetContainer->SetContent(SNew(SRenderGridViewerPreview, BlueprintEditor))
114       Выходит из ближайшего цикла или switch — break;
116     Ветка ERenderGridViewerMode::Rendered
117       Вызывает WidgetContainer->SetContent(SNew(SRenderGridViewerRendered, BlueprintEditor))
118       Выходит из ближайшего цикла или switch — break;
120     Ветка ERenderGridViewerMode::None
121       Выходит из ближайшего цикла или switch — break;
123     Ветка ERenderGridViewerMode::Live
124     Ветка default
125       Вызывает WidgetContainer->SetContent(SNew(SRenderGridViewerLive, BlueprintEditor))
126       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-320742"></a>

## UE::RenderGrid::Private::SRenderGridViewer::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.h, строка 38 · function

```
UE::RenderGrid::Private::SRenderGridViewer::SLATE_BEGIN_ARGS(SRenderGridViewer)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-320743"></a>

## UE::RenderGrid::Private::SRenderGridViewer::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.h, строка 39 · prototype

```
UE::RenderGrid::Private::SRenderGridViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320744"></a>

## UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::SRenderGridViewer::CreateViewerModeButton(const FText & ButtonText,const ERenderGridViewerMode ButtonViewerMode)
```

[Разбор связанной реализации](symbols-0321.md#sym-320738)

Комментарий исходника

```
Creates a tab button for a viewer mode.
```

<a id="sym-320745"></a>

## UE::RenderGrid::Private::SRenderGridViewer::Refresh

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewer.h, строка 49 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewer::Refresh()
```

Комментарий исходника

```
Refreshes the content of this widget.
```

<a id="sym-320746"></a>

## UE::RenderGrid::Private::FRenderGridEditorViewportClient::FRenderGridEditorViewportClient

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 22 · function

```
UE::RenderGrid::Private::FRenderGridEditorViewportClient::FRenderGridEditorViewportClient(FPreviewScene * PreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget)
```

Границы Ctags · строки 22–32

```
25 Записывает в FOVAngle значение 90
26 Записывает в ViewFOV значение 90
27 Вызывает Invalidate()
29 Записывает в bDisableInput значение true
30 Вызывает SetGameView(true)
31 Вызывает SetRealtime(false)
```

<a id="sym-320747"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 35 · function

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::Tick(const FGeometry &,const double,const float)
```

Передаёт управление Render без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 35–38

```
37 Вызывает Render()
```

<a id="sym-320748"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 40 · function

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 40–53

```
42 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
43 Записывает в ViewportClient значение MakeShareable(new FRenderGridEditorViewportClient(nullptr, SharedThis(this)))
44 Записывает в LevelSequencePlayerWorld значение nullptr
45 Записывает в LevelSequencePlayerActor значение nullptr
46 Записывает в LevelSequencePlayer значение nullptr
47 Записывает в LevelSequence значение nullptr
48 Записывает в RenderGridJob значение nullptr
49 Записывает в LevelSequenceTime значение 0.0f
50 Записывает в bRenderedLastAttempt значение false
52 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
```

<a id="sym-320749"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::~SRenderGridEditorViewport

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 55 · function

```
UE::RenderGrid::Private::SRenderGridEditorViewport::~SRenderGridEditorViewport()
```

Границы Ctags · строки 55–59

```
57 Вызывает DestroySequencePlayer()
58 Вызывает ViewportClient.Reset()
```

<a id="sym-320750"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::Render

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 61 · function

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::Render()
```

Границы Ctags · строки 61–136

```
63 Записывает в bRenderedLastAttempt значение false
65 Если (!ViewportClient.IsValid() || !IsValid(RenderGridJob))
67   Завершает вызов без значения
70 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
72   Если (BlueprintEditor->IsCurrentlyRenderingOrPlaying())
74     Завершает вызов без значения
77   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
79     Если (!Grid->GetLevel().IsValid() || (Grid->GetLevel().Get() != GetWorld()))
81       Завершает вызов без значения
84     Если (ULevelSequencePlayer* SequencePlayer = GetSequencePlayer(); IsValid(SequencePlayer))
86       Если (!Grid->HasRenderGridJob(RenderGridJob))
88         Завершает вызов без значения
90       Записывает в bRenderedLastAttempt значение true
92       Вызывает BlueprintEditor->SetIsDebugging(true)
94       Вызывает SequencePlayer->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(LevelSequenceTime, EUpdatePositionMethod::Play))
95       Вызывает Grid->BeginViewportRender(RenderGridJob)
97       Если (UCameraComponent* Camera = SequencePlayer->GetActiveCameraComponent(); IsValid(Camera))
99         Вызывает ViewportClient->SetViewLocation(Camera->GetComponentLocation())
100         Вызывает ViewportClient->SetViewRotation(Camera->GetComponentRotation())
101         Записывает в ViewportClient->ViewFOV значение Camera->FieldOfView
103       Иначе
103         Если (UWorld* World = GetWorld(); IsValid(World))
105           Если (APlayerController* LocalPlayerController = World->GetFirstPlayerController(); IsValid(LocalPlayerController))
107             Объявляет — FVector ViewLocation;
108             Объявляет — FRotator ViewRotation;
109             Вызывает LocalPlayerController->GetPlayerViewPoint(ViewLocation, ViewRotation)
110             Вызывает ViewportClient->SetViewLocation(ViewLocation)
111             Вызывает ViewportClient->SetViewRotation(ViewRotation)
112             Записывает в ViewportClient->ViewFOV значение 90
114           Иначе
116             Цикл — for (TActorIterator<APlayerStart> It(World); It; ++It)
118               Если (APlayerStart* PlayerStart = *It; IsValid(PlayerStart))
120                 Вызывает ViewportClient->SetViewLocation(PlayerStart->GetActorLocation())
121                 Вызывает ViewportClient->SetViewRotation(PlayerStart->GetActorRotation())
122                 Записывает в ViewportClient->ViewFOV значение 90
123                 Выходит из ближайшего цикла или switch — break;
129       Вызывает ViewportClient->Viewport->Draw()
130       Вызывает Grid->EndViewportRender(RenderGridJob)
132       Вызывает BlueprintEditor->SetIsDebugging(false)
```

<a id="sym-320751"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::ClearSequenceFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 138 · function

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::ClearSequenceFrame()
```

Передаёт управление ShowSequenceFrame с аргументами nullptr, nullptr, 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 138–141

```
140 Вызывает ShowSequenceFrame(nullptr, nullptr, 0)
```

<a id="sym-320752"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::ShowSequenceFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 143 · function

```
bool UE::RenderGrid::Private::SRenderGridEditorViewport::ShowSequenceFrame(URenderGridJob * InJob,ULevelSequence * InSequence,const float InTime)
```

Границы Ctags · строки 143–159

```
145 Записывает в RenderGridJob значение InJob
146 Записывает в LevelSequenceTime значение InTime
147 Если (!IsValid(InSequence))
149   Записывает в LevelSequence значение nullptr
150   Вызывает DestroySequencePlayer()
151   Возвращает false
153 Если (!IsValid(LevelSequence) || (LevelSequence != InSequence))
155   Записывает в LevelSequence значение InSequence
156   Вызывает DestroySequencePlayer()
158 Возвращает true
```

<a id="sym-320753"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::GetSequencePlayer

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 161 · function

```
ULevelSequencePlayer * UE::RenderGrid::Private::SRenderGridEditorViewport::GetSequencePlayer()
```

Границы Ctags · строки 161–197

```
163 Если (!IsValid(LevelSequence))
165   Возвращает nullptr
167 Если (UWorld* World = GetWorld(); IsValid(World))
169   Если (IsValid(LevelSequencePlayer) && LevelSequencePlayerWorld.IsValid() && (World == LevelSequencePlayerWorld))
171     Возвращает LevelSequencePlayer
174   Записывает в LevelSequencePlayerWorld значение nullptr
175   Записывает в LevelSequencePlayerActor значение nullptr
176   Записывает в LevelSequencePlayer значение nullptr
178   Объявляет — FMovieSceneSequencePlaybackSettings PlaybackSettings;
179   Записывает в PlaybackSettings.LoopCount.Value значение 0
180   Записывает в PlaybackSettings.bAutoPlay значение false
181   Записывает в PlaybackSettings.bPauseAtEnd значение true
182   Записывает в PlaybackSettings.FinishCompletionStateOverride значение EMovieSceneCompletionModeOverride::ForceRestoreState
184   Объявляет — ALevelSequenceActor* PlayerActor = nullptr;
185   Если (ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(World, LevelSequence, PlaybackSettings, PlayerActor); IsValid(Player))
187     Если (IsValid(PlayerActor))
189       Записывает в LevelSequencePlayerWorld значение World
190       Записывает в LevelSequencePlayerActor значение PlayerActor
191       Записывает в LevelSequencePlayer значение Player
192       Возвращает Player
196 Возвращает nullptr
```

<a id="sym-320754"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::DestroySequencePlayer

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 199 · function

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::DestroySequencePlayer()
```

Границы Ctags · строки 199–217

```
204 Записывает в LevelSequencePlayerWorld значение nullptr
205 Записывает в LevelSequencePlayerActor значение nullptr
206 Записывает в LevelSequencePlayer значение nullptr
```

<a id="sym-320755"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 220 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::Tick(const FGeometry &,const double,const float)
```

Границы Ctags · строки 220–226

```
222 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
224   Вызывает UpdateActionButton()
```

<a id="sym-320756"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 230 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridViewerLive::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 230–376

```
232 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
233 Записывает в SelectedJobWeakPtr значение nullptr
235 Вызывает SAssignNew(ViewportWidget, SRenderGridEditorViewport, InBlueprintEditor)
237 Вызывает SAssignNew(FrameSlider, SRenderGridViewerFrameSlider) .Visibility(EVisibility::Hidden) .OnValueChanged(this, &SRenderGridViewerLive::FrameSliderValueChanged)
241 Вызывает SelectedJobChanged()
242 Вызывает ViewportWidget->Render()
244 Вызывает InBlueprintEditor->OnRenderGridChanged().AddSP(this, &SRenderGridViewerLive::RenderGridJobDataChanged)
245 Вызывает InBlueprintEditor->OnRenderGridJobsSelectionChanged().AddSP(this, &SRenderGridViewerLive::SelectedJobChanged)
246 Вызывает FCoreUObjectDelegates::OnObjectModified.AddSP(this, &SRenderGridViewerLive::OnObjectModified)
248 Операция — ChildSlot [ SNew(SVerticalBox) // viewport & waiting text + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SOverlay) // black background + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(FAppStyle::GetBrush("Brushes.White")) .ColorAndOpacity(FLinearColor(0, 0, 0, 1)) ] // viewport + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SScaleBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .WidthOverride(1.0f) .HeightOverride_Lambda([this]() -> float { return 1.0 / (SelectedJobWeakPtr.IsValid() ? SelectedJobWeakPtr->GetOutputAspectRatio() : 1.0); }) [ ViewportWidget.ToSharedRef() ] ] ] // waiting text & background + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SOverlay) .Visibility_Lambda([this]() -> EVisibility { return (ViewportWidget->HasRenderedLastAttempt() ? EVisibility::Hidden : EVisibility::Visible); }) // waiting text background (hides the viewport) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(FAppStyle::GetBrush("Brushes.White")) .ColorAndOpacity(FLinearColor(0, 0, 0, 1)) ] // waiting text button + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ActionButton, SButton) .ContentPadding(0.0f) .ButtonStyle(FRenderGridEditorStyle::Get(), TEXT("Invisible")) .IsFocusable(false) .OnClicked(this, &SRenderGridViewerLive::OnClicked) [ SNew(SOverlay) // waiting text + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { if (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid)) { if (Grid->GetLevel().IsNull()) { return LOCTEXT("PleaseSelectLevelForGrid", "Please select a level for this grid"); } if (!Grid->GetLevel().IsValid()) { return LOCTEXT("ClickToOpenLevelOfGrid", "Click here to open the level of this grid"); } if (Grid->GetLevel().Get() != ViewportWidget->GetWorldPublic()) { return LOCTEXT("ViewerWrongWorldPleaseTryReopening", "The viewer is currently trying to view the incorrect world, please try reopening the RenderGrid"); } if (!Grid->HasAnyRenderGridJobs()) { return LOCTEXT("PleaseAddJob", "Please add a job"); } } } if (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob)) { if (ULevelSequence* Sequence = SelectedJob->GetLevelSequence(); IsValid(Sequence)) { return LOCTEXT("WaitingForRenderer", "Waiting for renderer..."); } return LOCTEXT("PleaseSelectLevelSequenceForJob", "Please select a level sequence for this job"); } return LOCTEXT("PleaseSelectJob", "Please select a job"); }) ] ] ] ] ] // slider + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ FrameSlider.ToSharedRef() ] ]
```

<a id="sym-320757"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::Construct::__anon07bd1b870102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 284 · function

```
float UE::RenderGrid::Private::SRenderGridViewerLive::Construct::__anon07bd1b870102()
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [this]
284 Возвращает 1.0 / (SelectedJobWeakPtr.IsValid() ? SelectedJobWeakPtr->GetOutputAspectRatio() : 1.0)
```

<a id="sym-320758"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::Construct::__anon07bd1b870202

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 297 · function

```
EVisibility UE::RenderGrid::Private::SRenderGridViewerLive::Construct::__anon07bd1b870202()
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [this]
297 Возвращает (ViewportWidget->HasRenderedLastAttempt() ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-320759"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::Construct::__anon07bd1b870302

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 329 · function

```
FText UE::RenderGrid::Private::SRenderGridViewerLive::Construct::__anon07bd1b870302()
```

Лямбда AST · строки 329–361

```
328 Захват лямбды — [this]
330 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
332   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
334     Если (Grid->GetLevel().IsNull())
336       Возвращает LOCTEXT("PleaseSelectLevelForGrid", "Please select a level for this grid")
338     Если (!Grid->GetLevel().IsValid())
340       Возвращает LOCTEXT("ClickToOpenLevelOfGrid", "Click here to open the level of this grid")
342     Если (Grid->GetLevel().Get() != ViewportWidget->GetWorldPublic())
344       Возвращает LOCTEXT("ViewerWrongWorldPleaseTryReopening", "The viewer is currently trying to view the incorrect world, please try reopening the RenderGrid")
346     Если (!Grid->HasAnyRenderGridJobs())
348       Возвращает LOCTEXT("PleaseAddJob", "Please add a job")
352 Если (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob))
354   Если (ULevelSequence* Sequence = SelectedJob->GetLevelSequence(); IsValid(Sequence))
356     Возвращает LOCTEXT("WaitingForRenderer", "Waiting for renderer...")
358   Возвращает LOCTEXT("PleaseSelectLevelSequenceForJob", "Please select a level sequence for this job")
360 Возвращает LOCTEXT("PleaseSelectJob", "Please select a job")
```

<a id="sym-320760"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::OnClicked

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 380 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::RenderGrid::Private::SRenderGridViewerLive::OnClicked()
```

Границы Ctags · строки 380–394

```
382 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
384   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
386     Если (!Grid->GetLevel().IsNull() && !Grid->GetLevel().IsValid())
388       Вызывает FEditorFileUtils::LoadMap(Grid->GetLevel().ToString(), false, true)
389       Возвращает FReply::Handled()
393 Возвращает FReply::Handled()
```

<a id="sym-320761"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::OnObjectModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 396 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::OnObjectModified(UObject * Object)
```

Границы Ctags · строки 396–411

```
398 Если (SelectedJobWeakPtr.IsValid() && (Object == SelectedJobWeakPtr))
401   Вызывает SelectedJobChanged()
403 Иначе
403   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
405     Если (Object == BlueprintEditor->GetInstance())
408       Вызывает RenderGridJobDataChanged()
```

<a id="sym-320762"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::RenderGridJobDataChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 413 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::RenderGridJobDataChanged()
```

Границы Ctags · строки 413–417

```
415 Вызывает UpdateViewport()
416 Вызывает UpdateFrameSlider()
```

<a id="sym-320763"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::SelectedJobChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 419 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::SelectedJobChanged()
```

Границы Ctags · строки 419–432

```
421 Записывает в SelectedJobWeakPtr значение nullptr
422 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
424   Если (const TArray<URenderGridJob*> SelectedJobs = BlueprintEditor->GetSelectedRenderGridJobs(); (SelectedJobs.Num() == 1))
426     Записывает в SelectedJobWeakPtr значение SelectedJobs[0]
430 Вызывает UpdateViewport()
431 Вызывает UpdateFrameSlider()
```

<a id="sym-320764"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::FrameSliderValueChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 434 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::FrameSliderValueChanged(const float NewValue)
```

Границы Ctags · строки 434–438

```
436 Вызывает UpdateViewport()
437 Вызывает UpdateFrameSlider()
```

<a id="sym-320765"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::UpdateViewport

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 441 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::UpdateViewport()
```

Границы Ctags · строки 441–465

```
443 Если (!ViewportWidget.IsValid() || !FrameSlider.IsValid())
445   Завершает вызов без значения
448 Если (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob))
450   Если (ULevelSequence* Sequence = SelectedJob->GetLevelSequence(); IsValid(Sequence))
452     Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
454       Объявляет — TOptional<double> StartTime = SelectedJob->GetStartTime();
455       Объявляет — TOptional<double> EndTime = SelectedJob->GetEndTime();
456       Если (StartTime.IsSet() && EndTime.IsSet() && (StartTime.Get(0) <= EndTime.Get(0)))
458         Вызывает ViewportWidget->ShowSequenceFrame(SelectedJob, Sequence, FMath::Lerp(StartTime.Get(0), EndTime.Get(0), FrameSlider->GetValue()))
459         Завершает вызов без значения
464 Вызывает ViewportWidget->ClearSequenceFrame()
```

<a id="sym-320766"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::UpdateActionButton

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 467 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::UpdateActionButton()
```

Границы Ctags · строки 467–489

```
469 Если (!ActionButton.IsValid())
471   Завершает вызов без значения
474 Объявляет — bool bIsUsable = false;
476 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
478   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
480     Если (!Grid->GetLevel().IsNull() && !Grid->GetLevel().IsValid())
482       Записывает в bIsUsable значение true
487 Вызывает ActionButton->SetButtonStyle(&FRenderGridEditorStyle::Get().GetWidgetStyle<FButtonStyle>(bIsUsable ? TEXT("HoverHintOnly") : TEXT("Invisible")))
488 Вызывает ActionButton->SetCursor(bIsUsable ? EMouseCursor::Type::Hand : EMouseCursor::Type::Default)
```

<a id="sym-320767"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::UpdateFrameSlider

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.cpp, строка 491 · function

```
void UE::RenderGrid::Private::SRenderGridViewerLive::UpdateFrameSlider()
```

Границы Ctags · строки 491–508

```
493 Если (!FrameSlider.IsValid())
495   Завершает вызов без значения
497 Вызывает FrameSlider->SetVisibility(EVisibility::Hidden)
499 Если (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob))
501   Если (!FrameSlider->SetFramesText(SelectedJob))
503     Завершает вызов без значения
506   Вызывает FrameSlider->SetVisibility(EVisibility::Visible)
```

<a id="sym-320768"></a>

## UE::RenderGrid::Private::FRenderGridEditorViewportClient::FRenderGridEditorViewportClient

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 37 · prototype

```
UE::RenderGrid::Private::FRenderGridEditorViewportClient::FRenderGridEditorViewportClient(FPreviewScene * PreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-0321.md#sym-320746)

<a id="sym-320769"></a>

## UE::RenderGrid::Private::FRenderGridEditorViewportClient::GetCursor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 41 · function

```
EMouseCursor::Type UE::RenderGrid::Private::FRenderGridEditorViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 41–41

```
41 Возвращает EMouseCursor::Default
```

<a id="sym-320770"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 52 · function

```
UE::RenderGrid::Private::SRenderGridEditorViewport::SLATE_BEGIN_ARGS(SRenderGridEditorViewport)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-320771"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 53 · prototype

```
UE::RenderGrid::Private::SRenderGridEditorViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320772"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 56 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0321.md#sym-320748)

<a id="sym-320773"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::Render

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 59 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::Render()
```

[Разбор связанной реализации](symbols-0321.md#sym-320750)

<a id="sym-320774"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::ClearSequenceFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 60 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::ClearSequenceFrame()
```

[Разбор связанной реализации](symbols-0321.md#sym-320751)

<a id="sym-320775"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::ShowSequenceFrame

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 61 · prototype

```
bool UE::RenderGrid::Private::SRenderGridEditorViewport::ShowSequenceFrame(URenderGridJob * InJob,ULevelSequence * InSequence,const float InTime)
```

[Разбор связанной реализации](symbols-0321.md#sym-320752)

<a id="sym-320776"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::HasRenderedLastAttempt

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 62 · function

```
bool UE::RenderGrid::Private::SRenderGridEditorViewport::HasRenderedLastAttempt() const
```

AST · строки 62–62

```
62 Возвращает bRenderedLastAttempt
```

<a id="sym-320777"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::GetWorldPublic

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 63 · function

```
UWorld * UE::RenderGrid::Private::SRenderGridEditorViewport::GetWorldPublic() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает GetWorld()
```

<a id="sym-320778"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::MakeEditorViewportClient

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 67 · function

```
TSharedRef<FEditorViewportClient> UE::RenderGrid::Private::SRenderGridEditorViewport::MakeEditorViewportClient()
```

Возвращает результат ViewportClient.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-320779"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::BindCommands

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 68 · function

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::BindCommands()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-320780"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::SupportsKeyboardFocus

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 69 · function

```
bool UE::RenderGrid::Private::SRenderGridEditorViewport::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-320781"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::GetSequencePlayer

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 72 · prototype

```
ULevelSequencePlayer * UE::RenderGrid::Private::SRenderGridEditorViewport::GetSequencePlayer()
```

[Разбор связанной реализации](symbols-0321.md#sym-320753)

<a id="sym-320782"></a>

## UE::RenderGrid::Private::SRenderGridEditorViewport::DestroySequencePlayer

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 73 · prototype

```
void UE::RenderGrid::Private::SRenderGridEditorViewport::DestroySequencePlayer()
```

[Разбор связанной реализации](symbols-0321.md#sym-320754)

<a id="sym-320783"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 118 · function

```
UE::RenderGrid::Private::SRenderGridViewerLive::SLATE_BEGIN_ARGS(SRenderGridViewerLive)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-320784"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 119 · prototype

```
UE::RenderGrid::Private::SRenderGridViewerLive::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320785"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 122 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320786"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::OnClicked

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 125 · prototype

```
FReply UE::RenderGrid::Private::SRenderGridViewerLive::OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-320787"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::OnObjectModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 126 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0321.md#sym-320761)

<a id="sym-320788"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::RenderGridJobDataChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 127 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::RenderGridJobDataChanged()
```

[Разбор связанной реализации](symbols-0321.md#sym-320762)

<a id="sym-320789"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::SelectedJobChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 128 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::SelectedJobChanged()
```

[Разбор связанной реализации](symbols-0321.md#sym-320763)

<a id="sym-320790"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::FrameSliderValueChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 129 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::FrameSliderValueChanged(const float NewValue)
```

[Разбор связанной реализации](symbols-0321.md#sym-320764)

<a id="sym-320791"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::UpdateViewport

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 131 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::UpdateViewport()
```

[Разбор связанной реализации](symbols-0321.md#sym-320765)

<a id="sym-320792"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::UpdateActionButton

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 132 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::UpdateActionButton()
```

[Разбор связанной реализации](symbols-0321.md#sym-320766)

<a id="sym-320793"></a>

## UE::RenderGrid::Private::SRenderGridViewerLive::UpdateFrameSlider

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerLive.h, строка 133 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerLive::UpdateFrameSlider()
```

[Разбор связанной реализации](symbols-0321.md#sym-320767)

<a id="sym-320794"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::Tick

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 30 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::Tick(const FGeometry &,const double,const float)
```

Границы Ctags · строки 30–50

```
32 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
34   Вызывает UpdateActionButton()
36   Если (BlueprintEditor->CanCurrentlyRender() && !CurrentRenderQueueWeakPtr.IsValid())
38     Вызывает UpdateFrameSlider()
40     Если (FramesUntilRenderNewPreview > 0)
42       Операция — FramesUntilRenderNewPreview--
43       Если (FramesUntilRenderNewPreview <= 0)
45         Вызывает InternalRenderNewPreview()
```

<a id="sym-320795"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 54 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridViewerPreview::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 54–202

```
56 Записывает в BlueprintEditorWeakPtr значение InBlueprintEditor
57 Записывает в SelectedJobWeakPtr значение nullptr
58 Записывает в CurrentRenderQueueWeakPtr значение nullptr
59 Записывает в FramesUntilRenderNewPreview значение 0
60 Записывает в ImageBrushEmpty значение FSlateBrush()
61 Записывает в ImageBrushEmpty.DrawAs значение ESlateBrushDrawType::Type::NoDrawType
62 Записывает в ImageBrush значение FSlateBrush()
63 Записывает в ImageTexture значение nullptr
64 Записывает в LastUpdateImageTextureSelectedJobWeakPtr значение nullptr
66 Вызывает SAssignNew(Image, SImage) .Image(&ImageBrushEmpty)
69 Вызывает SAssignNew(ImageBackground, SImage) .Image(&ImageBrushEmpty)
72 Вызывает SAssignNew(FrameSlider, SRenderGridViewerFrameSlider) .Visibility(EVisibility::Hidden) .OnValueChanged(this, &SRenderGridViewerPreview::FrameSliderValueChanged) .OnCaptureEnd(this, &SRenderGridViewerPreview::FrameSliderValueChangedEnd)
77 Вызывает SelectedJobChanged()
79 Вызывает InBlueprintEditor->OnRenderGridChanged().AddSP(this, &SRenderGridViewerPreview::GridDataChanged)
80 Вызывает InBlueprintEditor->OnRenderGridJobsSelectionChanged().AddSP(this, &SRenderGridViewerPreview::SelectedJobChanged)
81 Вызывает FCoreUObjectDelegates::OnObjectModified.AddSP(this, &SRenderGridViewerPreview::OnObjectModified)
83 Операция — ChildSlot [ SNew(SVerticalBox) .Visibility_Lambda([this]() -> EVisibility { return (!IsPreviewWidget() && CurrentRenderQueueWeakPtr.IsValid()) ? EVisibility::Hidden : EVisibility::Visible; }) // image + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SOverlay) // black background + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(FAppStyle::GetBrush("Brushes.White")) .ColorAndOpacity(FLinearColor(0, 0, 0, 1)) ] // image button + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ActionButton, SButton) .ContentPadding(0.0f) .ButtonStyle(FRenderGridEditorStyle::Get(), TEXT("Invisible")) .IsFocusable(false) .OnClicked(this, &SRenderGridViewerPreview::OnClicked) [ SNew(SOverlay) // waiting text + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { if (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin()) { if (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid)) { if (Grid->GetLevel().IsNull()) { return LOCTEXT("PleaseSelectLevelForGrid", "Please select a level for this grid"); } if (!Grid->GetLevel().IsValid()) { return LOCTEXT("ClickToOpenLevelOfGrid", "Click here to open the level of this grid"); } if (!Grid->HasAnyRenderGridJobs()) { return LOCTEXT("PleaseAddJob", "Please add a job"); } } } if (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob)) { if (ULevelSequence* Sequence = SelectedJob->GetLevelSequence(); IsValid(Sequence)) { if (IsPreviewWidget() || !FrameSlider.IsValid() || (FrameSlider->GetVisibility() != EVisibility::Visible)) { return LOCTEXT("WaitingForRenderer", "Waiting for renderer..."); } return LOCTEXT("ClickToStartRendering", "Click here to start rendering"); } return LOCTEXT("PleaseSelectLevelSequenceForJob", "Please select a level sequence for this job"); } return LOCTEXT("PleaseSelectJob", "Please select a job"); }) ] // image & background + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SScaleBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) [ SNew(SOverlay) // background + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ ImageBackground.ToSharedRef() ] // image + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Image.ToSharedRef() ] ] ] ] ] ] // slider + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ FrameSlider.ToSharedRef() ] ]
```

<a id="sym-320796"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::Construct::__anon4a5553790102

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 86 · function

```
EVisibility UE::RenderGrid::Private::SRenderGridViewerPreview::Construct::__anon4a5553790102()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [this]
86 Возвращает (!IsPreviewWidget() && CurrentRenderQueueWeakPtr.IsValid()) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-320797"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::Construct::__anon4a5553790202

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 125 · function

```
FText UE::RenderGrid::Private::SRenderGridViewerPreview::Construct::__anon4a5553790202()
```

Лямбда AST · строки 125–157

```
124 Захват лямбды — [this]
126 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
128   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
130     Если (Grid->GetLevel().IsNull())
132       Возвращает LOCTEXT("PleaseSelectLevelForGrid", "Please select a level for this grid")
134     Если (!Grid->GetLevel().IsValid())
136       Возвращает LOCTEXT("ClickToOpenLevelOfGrid", "Click here to open the level of this grid")
138     Если (!Grid->HasAnyRenderGridJobs())
140       Возвращает LOCTEXT("PleaseAddJob", "Please add a job")
144 Если (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob))
146   Если (ULevelSequence* Sequence = SelectedJob->GetLevelSequence(); IsValid(Sequence))
148     Если (IsPreviewWidget() || !FrameSlider.IsValid() || (FrameSlider->GetVisibility() != EVisibility::Visible))
150       Возвращает LOCTEXT("WaitingForRenderer", "Waiting for renderer...")
152     Возвращает LOCTEXT("ClickToStartRendering", "Click here to start rendering")
154   Возвращает LOCTEXT("PleaseSelectLevelSequenceForJob", "Please select a level sequence for this job")
156 Возвращает LOCTEXT("PleaseSelectJob", "Please select a job")
```

<a id="sym-320798"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::OnClicked

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 207 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::RenderGrid::Private::SRenderGridViewerPreview::OnClicked()
```

Границы Ctags · строки 207–226

```
209 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
211   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
213     Если (!Grid->GetLevel().IsNull() && !Grid->GetLevel().IsValid())
215       Вызывает FEditorFileUtils::LoadMap(Grid->GetLevel().ToString(), false, true)
216       Возвращает FReply::Handled()
221 Если (!IsPreviewWidget())
223   Вызывает RenderNewPreview()
225 Возвращает FReply::Handled()
```

<a id="sym-320799"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::OnObjectModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 228 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::OnObjectModified(UObject * Object)
```

Границы Ctags · строки 228–260

```
230 Если (SelectedJobWeakPtr.IsValid() && (Object == SelectedJobWeakPtr.Get()))
233   Вызывает SelectedJobChanged()
235 Иначе
235   Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
237     Если (Object == BlueprintEditor->GetInstance())
240       Вызывает GridDataChanged()
243   Иначе
243     Если (UMoviePipelineOutputSetting* Settings = Cast<UMoviePipelineOutputSetting>(Object))
245       Если (SelectedJobWeakPtr.IsValid() && (Settings == SelectedJobWeakPtr->GetRenderPresetOutputSettings()))
248         Вызывает GridDataChanged()
251     Иначе
251       Если (SelectedJobWeakPtr.IsValid() && SelectedJobWeakPtr->GetLevelSequence() && (Cast<UMovieSceneSequence>(Object) || Cast<UMovieScene>(Object) || Cast<UMovieSceneTrack>(Object) || Cast<UMovieSceneSection>(Object) || Cast<UMovieSceneSubTrack>(Object) || Cast<UMovieSceneSubSection>(Object)))
253         Объявляет — ULevelSequence* Sequence = SelectedJobWeakPtr->GetLevelSequence();
254         Если ((Object == Sequence) || (Object == Sequence->GetMovieScene()) || (Object->GetTypedOuter<UMovieScene>() == Sequence->GetMovieScene()))
257           Вызывает GridDataChanged()
```

<a id="sym-320800"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::GridDataChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 263 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::GridDataChanged()
```

Границы Ctags · строки 263–274

```
265 Если (IsPreviewWidget())
267   Вызывает UpdateImageTexture()
268   Вызывает RenderNewPreview()
270 Иначе
272   Вызывает UpdateImageTexture()
```

<a id="sym-320801"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::SelectedJobChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 276 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::SelectedJobChanged()
```

Границы Ctags · строки 276–296

```
278 Записывает в SelectedJobWeakPtr значение nullptr
279 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
281   Если (const TArray<URenderGridJob*> SelectedJobs = BlueprintEditor->GetSelectedRenderGridJobs(); (SelectedJobs.Num() == 1))
283     Записывает в SelectedJobWeakPtr значение SelectedJobs[0]
287 Если (IsPreviewWidget())
289   Вызывает UpdateImageTexture()
290   Вызывает RenderNewPreview()
292 Иначе
294   Вызывает UpdateImageTexture()
```

<a id="sym-320802"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 298 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChanged(const float NewValue)
```

Границы Ctags · строки 298–304

```
300 Если (!IsPreviewWidget())
302   Вызывает UpdateImageTexture(false)
```

<a id="sym-320803"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChangedEnd

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 306 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChangedEnd()
```

Границы Ctags · строки 306–316

```
308 Если (IsPreviewWidget())
310   Вызывает RenderNewPreview()
312 Иначе
314   Вызывает UpdateImageTexture()
```

<a id="sym-320804"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreview

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 319 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreview()
```

Выполняет присваивание FramesUntilRenderNewPreview из 1. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 319–322

```
321 Записывает в FramesUntilRenderNewPreview значение 1
```

<a id="sym-320805"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreview

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 324 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreview()
```

Границы Ctags · строки 324–327

```
326 Вызывает InternalRenderNewPreviewOfRenderGridJob(SelectedJobWeakPtr.Get())
```

<a id="sym-320806"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreviewOfRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 329 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreviewOfRenderGridJob(URenderGridJob * Job)
```

Границы Ctags · строки 329–399

```
331 Если ((GetTickSpaceGeometry().Size.X <= 0) || (IsPreviewWidget() && (GetColorPicker() != nullptr)))
334   Вызывает RenderNewPreview()
335   Завершает вызов без значения
338 Если (!IsValid(Job))
340   Вызывает SetImageTexture(nullptr)
341   Завершает вызов без значения
344 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
346   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
348     Если (Grid->GetLevel().IsNull() || !Grid->GetLevel().IsValid())
351       Вызывает SetImageTexture(nullptr)
352       Вызывает RenderNewPreview()
353       Завершает вызов без значения
357   Объявляет — double WidgetWidth = FMath::Max(120.0, FMath::Min(GetTickSpaceGeometry().Size.X, GetTickSpaceGeometry().Size.Y * Job->GetOutputAspectRatio()));
358   Объявляет — double RenderResolution = WidgetWidth * (IsPreviewWidget() ? 1.25 : 0.75);
360   Объявляет — FRenderGridManagerRenderPreviewFrameArgs JobArgs;
361   Если (IsPreviewWidget())
363     Объявляет — TOptional<int32> SelectedFrame = (!FrameSlider.IsValid() ? TOptional<int32>() : FrameSlider->GetSelectedFrame(Job));
364     Если (!SelectedFrame.IsSet())
366       Вызывает SetImageTexture(nullptr)
367       Завершает вызов без значения
370     Записывает в JobArgs.bHeadless значение bHasRenderedSinceAppStart
371     Записывает в JobArgs.Frame значение SelectedFrame.Get(0)
373   Записывает в JobArgs.RenderGrid значение TStrongObjectPtr(BlueprintEditor->GetInstance())
374   Записывает в JobArgs.RenderGridJob значение TStrongObjectPtr(Job)
375   Записывает в JobArgs.Resolution значение FIntPoint(FMath::RoundToInt32(RenderResolution), FMath::RoundToInt32(RenderResolution / Job->GetOutputAspectRatio()))
377   Объявляет — const TSharedPtr<SWidget> BaseThis = AsShared();
378   Объявляет — const TSharedPtr<SRenderGridViewerPreview> This = StaticCastSharedPtr<SRenderGridViewerPreview>(BaseThis);
379   Записывает в JobArgs.Callback значение FRenderGridManagerRenderPreviewFrameArgsCallback::CreateLambda([This, BlueprintEditor](const bool bSuccess) { if (This.IsValid()) { This->RenderNewPreviewCallback(bSuccess); } else if (BlueprintEditor.IsValid()) { BlueprintEditor->SetPreviewRenderQueue(nullptr); } })
391   Если (URenderGridQueue* NewRenderQueue = IRenderGridModule::Get().GetManager().RenderPreviewFrame(JobArgs))
393     Записывает в CurrentRenderQueueWeakPtr значение NewRenderQueue
394     Вызывает BlueprintEditor->SetPreviewRenderQueue(NewRenderQueue)
395     Завершает вызов без значения
398 Вызывает SetImageTexture(nullptr)
```

<a id="sym-320807"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreviewOfRenderGridJob::__anon4a5553790302

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 380 · function

```
UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreviewOfRenderGridJob::__anon4a5553790302(const bool bSuccess)
```

Лямбда AST · строки 380–389

```
379 Захват лямбды — [This, BlueprintEditor]
381 Если (This.IsValid())
383   Вызывает This->RenderNewPreviewCallback(bSuccess)
385 Иначе
385   Если (BlueprintEditor.IsValid())
387     Вызывает BlueprintEditor->SetPreviewRenderQueue(nullptr)
```

<a id="sym-320808"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreviewCallback

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 401 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreviewCallback(const bool bSuccess)
```

Границы Ctags · строки 401–415

```
403 Вызывает UpdateImageTexture()
405 Записывает в CurrentRenderQueueWeakPtr значение nullptr
406 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
408   Вызывает BlueprintEditor->SetPreviewRenderQueue(nullptr)
409   Если (!bHasRenderedSinceAppStart)
411     Вызывает BlueprintEditor->OnRenderGridPreviewRenderedFirstTimeSinceAppStart().Broadcast()
414 Записывает в bHasRenderedSinceAppStart значение true
```

<a id="sym-320809"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateImageTexture

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 417 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateImageTexture(const bool bForce)
```

Границы Ctags · строки 417–467

```
419 Если (!FrameSlider.IsValid())
421   Вызывает SetImageTexture(nullptr)
422   Записывает в LastUpdateImageTextureSelectedJobWeakPtr значение nullptr
423   Записывает в LastUpdateImageTextureFrame значение TOptional<int32>()
424   Завершает вызов без значения
427 Если (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob))
429   Если (!bForce && LastUpdateImageTextureSelectedJobWeakPtr.IsValid() && (LastUpdateImageTextureSelectedJobWeakPtr == SelectedJob))
431     Если (IsPreviewWidget() || (LastUpdateImageTextureFrame == FrameSlider->GetSelectedFrame(SelectedJob)))
433       Завершает вызов без значения
436   Записывает в LastUpdateImageTextureSelectedJobWeakPtr значение SelectedJob
438   Если (IsPreviewWidget())
440     Если (!FrameSlider->GetSelectedFrame(SelectedJob).IsSet())
442       Вызывает SetImageTexture(nullptr)
443       Завершает вызов без значения
445     Вызывает SetImageTexture(IRenderGridModule::Get().GetManager().GetSingleRenderedPreviewFrame(SelectedJob))
446     Завершает вызов без значения
449   Объявляет — TOptional<int32> Frame = FrameSlider->GetSelectedFrame(SelectedJob);
450   Если (!Frame.IsSet())
452     Записывает в LastUpdateImageTextureFrame значение Frame
453     Вызывает SetImageTexture(nullptr)
454     Завершает вызов без значения
457   Если (UTexture2D* Texture = IRenderGridModule::Get().GetManager().GetRenderedPreviewFrame(SelectedJob, Frame.Get(0)); IsValid(Texture))
459     Записывает в LastUpdateImageTextureFrame значение Frame
460     Вызывает SetImageTexture(Texture)
461     Завершает вызов без значения
464   Записывает в LastUpdateImageTextureFrame значение TOptional<int32>()
465   Вызывает SetImageTexture(nullptr)
```

<a id="sym-320810"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::SetImageTexture

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 469 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::SetImageTexture(UTexture2D * Texture)
```

Границы Ctags · строки 469–514

```
472 Если (Image.IsValid())
474   Вызывает Image->SetImage(&ImageBrushEmpty)
475   Вызывает ImageBackground->SetImage(&ImageBrushEmpty)
477 Вызывает ImageBrush.SetResourceObject(nullptr)
478 Вызывает ImageBrush.SetImageSize(FVector2D(0, 0))
479 Записывает в ImageTexture значение nullptr
483 Если (IsValid(Texture) && Texture->GetResource())
485   Записывает в ImageTexture значение TStrongObjectPtr(Texture)
486   Если (Image.IsValid())
488     Объявляет — static constexpr double PreviewTabAspectRatio = 1.96875;
490     Объявляет — double ImageWidth = ImageTexture->GetResource()->GetSizeX();
491     Объявляет — double ImageHeight = ImageTexture->GetResource()->GetSizeY();
492     Объявляет — const double ImageAspectRatio = ImageWidth / ImageHeight;
493     Если (ImageAspectRatio > PreviewTabAspectRatio)
495       Записывает в ImageWidth значение 1280.0
496       Записывает в ImageHeight значение ImageWidth / ImageAspectRatio
498     Иначе
500       Записывает в ImageHeight значение 1280.0 / PreviewTabAspectRatio
501       Записывает в ImageWidth значение ImageHeight * ImageAspectRatio
504     Записывает в ImageBrush значение FSlateBrush()
505     Записывает в ImageBrush.DrawAs значение ESlateBrushDrawType::Type::Image
506     Записывает в ImageBrush.ImageType значение ESlateBrushImageType::Type::FullColor
507     Вызывает ImageBrush.SetResourceObject(ImageTexture.Get())
508     Вызывает ImageBrush.SetImageSize(FVector2D(ImageWidth, ImageHeight))
509     Вызывает Image->SetImage(&ImageBrush)
510     Вызывает ImageBackground->SetImage(FCoreStyle::Get().GetBrush("Checkerboard"))
```

<a id="sym-320811"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateActionButton

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 517 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateActionButton()
```

Границы Ctags · строки 517–539

```
519 Если (!ActionButton.IsValid())
521   Завершает вызов без значения
524 Объявляет — bool bIsUsable = (!IsPreviewWidget() && SelectedJobWeakPtr.IsValid());
526 Если (const TSharedPtr<IRenderGridEditor> BlueprintEditor = BlueprintEditorWeakPtr.Pin())
528   Если (URenderGrid* Grid = BlueprintEditor->GetInstance(); IsValid(Grid))
530     Если (!Grid->GetLevel().IsNull() && !Grid->GetLevel().IsValid())
532       Записывает в bIsUsable значение true
537 Вызывает ActionButton->SetButtonStyle(&FRenderGridEditorStyle::Get().GetWidgetStyle<FButtonStyle>(bIsUsable ? TEXT("HoverHintOnly") : TEXT("Invisible")))
538 Вызывает ActionButton->SetCursor(bIsUsable ? EMouseCursor::Type::Hand : EMouseCursor::Type::Default)
```

<a id="sym-320812"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateFrameSlider

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.cpp, строка 541 · function

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateFrameSlider()
```

Границы Ctags · строки 541–568

```
543 Если (!FrameSlider.IsValid())
545   Завершает вызов без значения
547 Объявляет — EVisibility LastVisibility = FrameSlider->GetVisibility();
548 Вызывает FrameSlider->SetVisibility(EVisibility::Hidden)
550 Если (URenderGridJob* SelectedJob = SelectedJobWeakPtr.Get(); IsValid(SelectedJob))
552   Если (IsPreviewWidget() && !FrameSlider->GetSelectedSequenceFrame(SelectedJob).IsSet())
554     Завершает вызов без значения
557   Если (!FrameSlider->SetFramesText(SelectedJob))
559     Завершает вызов без значения
562   Вызывает FrameSlider->SetVisibility(EVisibility::Visible)
563   Если (!IsPreviewWidget() && (LastVisibility != EVisibility::Visible))
565     Вызывает UpdateImageTexture()
```

<a id="sym-320813"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 39 · function

```
UE::RenderGrid::Private::SRenderGridViewerPreview::SLATE_BEGIN_ARGS(SRenderGridViewerPreview)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-320814"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 40 · prototype

```
UE::RenderGrid::Private::SRenderGridViewerPreview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320815"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 43 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-320816"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreview

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 46 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreview()
```

[Разбор связанной реализации](symbols-0321.md#sym-320804)

Комментарий исходника

```
Queues a new render action (if it isn't yet queued already). This is basically the Refresh() function of this widget.
```

<a id="sym-320817"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateImageTexture

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 49 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateImageTexture(const bool bForce=true)
```

[Разбор связанной реализации](symbols-0321.md#sym-320809)

Комментарий исходника

```
Retrieves the rendered output from disk and shows it in the UI.
```

<a id="sym-320818"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::SetImageTexture

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 52 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::SetImageTexture(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0321.md#sym-320810)

Комментарий исходника

```
Shows the given texture, this is normally the output of a render.
```

<a id="sym-320819"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::IsPreviewWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 56 · function

```
bool UE::RenderGrid::Private::SRenderGridViewerPreview::IsPreviewWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-320820"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::OnClicked

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 59 · prototype

```
FReply UE::RenderGrid::Private::SRenderGridViewerPreview::OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-320821"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::OnObjectModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 60 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0321.md#sym-320799)

<a id="sym-320822"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::GridDataChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 61 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::GridDataChanged()
```

[Разбор связанной реализации](symbols-0321.md#sym-320800)

<a id="sym-320823"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::SelectedJobChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 62 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::SelectedJobChanged()
```

[Разбор связанной реализации](symbols-0321.md#sym-320801)

<a id="sym-320824"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 63 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChanged(const float NewValue)
```

[Разбор связанной реализации](symbols-0321.md#sym-320802)

<a id="sym-320825"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChangedEnd

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 64 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::FrameSliderValueChangedEnd()
```

[Разбор связанной реализации](symbols-0321.md#sym-320803)

<a id="sym-320826"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreview

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 66 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreview()
```

[Разбор связанной реализации](symbols-0321.md#sym-320805)

<a id="sym-320827"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreviewOfRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 67 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::InternalRenderNewPreviewOfRenderGridJob(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0321.md#sym-320806)

<a id="sym-320828"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreviewCallback

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 68 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::RenderNewPreviewCallback(const bool bSuccess)
```

[Разбор связанной реализации](symbols-0321.md#sym-320808)

<a id="sym-320829"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateActionButton

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 70 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateActionButton()
```

[Разбор связанной реализации](symbols-0321.md#sym-320811)

<a id="sym-320830"></a>

## UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateFrameSlider

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerPreview.h, строка 71 · prototype

```
void UE::RenderGrid::Private::SRenderGridViewerPreview::UpdateFrameSlider()
```

[Разбор связанной реализации](symbols-0321.md#sym-320812)

<a id="sym-320831"></a>

## UE::RenderGrid::Private::SRenderGridViewerRendered::IsPreviewWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/SRenderGridViewerRendered.h, строка 16 · function

```
bool UE::RenderGrid::Private::SRenderGridViewerRendered::IsPreviewWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-320832"></a>

## UE::RenderGrid::Private::SRenderGridJobListTab::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridJobListTab.cpp, строка 13 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridJobListTab::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 13–19

```
15 Операция — ChildSlot [ SNew(SRenderGridJobList, InBlueprintEditor) ]
```

<a id="sym-320833"></a>

## UE::RenderGrid::Private::SRenderGridJobListTab::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridJobListTab.h, строка 23 · function

```
UE::RenderGrid::Private::SRenderGridJobListTab::SLATE_BEGIN_ARGS(SRenderGridJobListTab)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-320834"></a>

## UE::RenderGrid::Private::SRenderGridJobListTab::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridJobListTab.h, строка 24 · prototype

```
UE::RenderGrid::Private::SRenderGridJobListTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320835"></a>

## UE::RenderGrid::Private::SRenderGridJobPropertiesTab::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridJobPropertiesTab.cpp, строка 15 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridJobPropertiesTab::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 15–41

```
17 Операция — ChildSlot [ SNew(SScrollBox) .Style(FAppStyle::Get(), "ScrollBox") + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SRenderGridJob, InBlueprintEditor) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SRenderGridProps, InBlueprintEditor) ] ] ]
```

<a id="sym-320836"></a>

## UE::RenderGrid::Private::SRenderGridJobPropertiesTab::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridJobPropertiesTab.h, строка 23 · function

```
UE::RenderGrid::Private::SRenderGridJobPropertiesTab::SLATE_BEGIN_ARGS(SRenderGridJobPropertiesTab)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-320837"></a>

## UE::RenderGrid::Private::SRenderGridJobPropertiesTab::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridJobPropertiesTab.h, строка 24 · prototype

```
UE::RenderGrid::Private::SRenderGridJobPropertiesTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320838"></a>

## UE::RenderGrid::Private::SRenderGridPropertiesTab::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridPropertiesTab.cpp, строка 14 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridPropertiesTab::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 14–33

```
16 Операция — ChildSlot [ SNew(SScrollBox) .Style(FAppStyle::Get(), "ScrollBox") + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SRenderGrid, InBlueprintEditor) ] ] ]
```

<a id="sym-320839"></a>

## UE::RenderGrid::Private::SRenderGridPropertiesTab::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridPropertiesTab.h, строка 23 · function

```
UE::RenderGrid::Private::SRenderGridPropertiesTab::SLATE_BEGIN_ARGS(SRenderGridPropertiesTab)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-320840"></a>

## UE::RenderGrid::Private::SRenderGridPropertiesTab::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridPropertiesTab.h, строка 24 · prototype

```
UE::RenderGrid::Private::SRenderGridPropertiesTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320841"></a>

## UE::RenderGrid::Private::SRenderGridViewerTab::Construct

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridViewerTab.cpp, строка 13 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::RenderGrid::Private::SRenderGridViewerTab::Construct(const FArguments & InArgs,TSharedPtr<IRenderGridEditor> InBlueprintEditor)
```

Границы Ctags · строки 13–19

```
15 Операция — ChildSlot [ SNew(SRenderGridViewer, InBlueprintEditor) ]
```

<a id="sym-320842"></a>

## UE::RenderGrid::Private::SRenderGridViewerTab::SLATE_BEGIN_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridViewerTab.h, строка 23 · function

```
UE::RenderGrid::Private::SRenderGridViewerTab::SLATE_BEGIN_ARGS(SRenderGridViewerTab)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-320843"></a>

## UE::RenderGrid::Private::SRenderGridViewerTab::SLATE_END_ARGS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Tabs/SRenderGridViewerTab.h, строка 24 · prototype

```
UE::RenderGrid::Private::SRenderGridViewerTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-320844"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::CreateNodeValueWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.cpp, строка 14 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::RenderGrid::Private::RenderGridWidgetUtils::CreateNodeValueWidget(const TSharedPtr<IDetailTreeNode> & Node)
```

Границы Ctags · строки 14–41

```
16 Объявляет — FNodeWidgets NodeWidgets = Node->CreateNodeWidgets();
18 Объявляет — TSharedRef<SHorizontalBox> FieldWidget = SNew(SHorizontalBox);
20 Если (NodeWidgets.ValueWidget)
22   Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .HAlign(HAlign_Right) .FillWidth(1.0f) [ NodeWidgets.ValueWidget.ToSharedRef() ]
30 Иначе
30   Если (NodeWidgets.WholeRowWidget)
32     Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .FillWidth(1.0f) [ NodeWidgets.WholeRowWidget.ToSharedRef() ]
40 Возвращает FieldWidget
```

<a id="sym-320845"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::FindPropertyHandleRecursive

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.cpp, строка 43 · function

```
bool UE::RenderGrid::Private::RenderGridWidgetUtils::FindPropertyHandleRecursive(const TSharedPtr<IPropertyHandle> & PropertyHandle,const FString & PropertyNameOrPath,ERenderGridFindNodeMethod FindMethod)
```

Границы Ctags · строки 43–75

```
45 Если (PropertyHandle && PropertyHandle->IsValidHandle())
47   Объявляет — uint32 ChildrenCount = 0;
48   Вызывает PropertyHandle->GetNumChildren(ChildrenCount)
49   Цикл — for (uint32 Index = 0; Index < ChildrenCount; ++Index)
51     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(Index);
52     Если (FindPropertyHandleRecursive(ChildHandle, PropertyNameOrPath, FindMethod))
54       Возвращает true
58   Если (PropertyHandle->GetProperty())
60     Если (FindMethod == ERenderGridFindNodeMethod::Path)
62       Если (PropertyHandle->GeneratePathToProperty() == PropertyNameOrPath)
64         Возвращает true
67     Иначе
67       Если (PropertyHandle->GetProperty()->GetName() == PropertyNameOrPath)
69         Возвращает true
74 Возвращает false
```

<a id="sym-320846"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::FindTreeNodeRecursive

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.cpp, строка 77 · function

```
TSharedPtr<IDetailTreeNode> UE::RenderGrid::Private::RenderGridWidgetUtils::FindTreeNodeRecursive(const TSharedRef<IDetailTreeNode> & RootNode,const FString & PropertyNameOrPath,ERenderGridFindNodeMethod FindMethod)
```

Границы Ctags · строки 77–97

```
79 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
80 Вызывает RootNode->GetChildren(Children)
81 Перебор — for (TSharedRef<IDetailTreeNode>& Child : Children)
83   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = FindTreeNodeRecursive(Child, PropertyNameOrPath, FindMethod);
84   Если (FoundNode.IsValid())
86     Возвращает FoundNode
90 Объявляет — TSharedPtr<IPropertyHandle> Handle = RootNode->CreatePropertyHandle();
91 Если (FindPropertyHandleRecursive(Handle, PropertyNameOrPath, FindMethod))
93   Возвращает RootNode
96 Возвращает nullptr
```

<a id="sym-320847"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::FindNode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.cpp, строка 99 · function

```
TSharedPtr<IDetailTreeNode> UE::RenderGrid::Private::RenderGridWidgetUtils::FindNode(const TArray<TSharedRef<IDetailTreeNode>> & RootNodes,const FString & QualifiedPropertyName,ERenderGridFindNodeMethod FindMethod)
```

Границы Ctags · строки 99–111

```
101 Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : RootNodes)
103   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = FindTreeNodeRecursive(CategoryNode, QualifiedPropertyName, FindMethod);
104   Если (FoundNode.IsValid())
106     Возвращает FoundNode
110 Возвращает nullptr
```

<a id="sym-320848"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::CreateNodeValueWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::RenderGrid::Private::RenderGridWidgetUtils::CreateNodeValueWidget(const TSharedPtr<IDetailTreeNode> & Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-320849"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::FindPropertyHandleRecursive

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.h, строка 29 · prototype

```
bool UE::RenderGrid::Private::RenderGridWidgetUtils::FindPropertyHandleRecursive(const TSharedPtr<IPropertyHandle> & PropertyHandle,const FString & PropertyNameOrPath,ERenderGridFindNodeMethod FindMethod)
```

[Разбор связанной реализации](symbols-0321.md#sym-320845)

<a id="sym-320850"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::FindTreeNodeRecursive

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.h, строка 30 · prototype

```
TSharedPtr<IDetailTreeNode> UE::RenderGrid::Private::RenderGridWidgetUtils::FindTreeNodeRecursive(const TSharedRef<IDetailTreeNode> & RootNode,const FString & PropertyNameOrPath,ERenderGridFindNodeMethod FindMethod)
```

[Разбор связанной реализации](symbols-0321.md#sym-320846)

<a id="sym-320851"></a>

## UE::RenderGrid::Private::RenderGridWidgetUtils::FindNode

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Private/UI/Utils/RenderGridWidgetUtils.h, строка 31 · prototype

```
TSharedPtr<IDetailTreeNode> UE::RenderGrid::Private::RenderGridWidgetUtils::FindNode(const TArray<TSharedRef<IDetailTreeNode>> & RootNodes,const FString & QualifiedPropertyName,ERenderGridFindNodeMethod FindMethod)
```

[Разбор связанной реализации](symbols-0321.md#sym-320847)

<a id="sym-320852"></a>

## UE::RenderGrid::IRenderGridPropsSourceWidgetFactory::~IRenderGridPropsSourceWidgetFactory

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/Factories/IRenderGridPropsSourceWidgetFactory.h, строка 26 · prototype

```
UE::RenderGrid::IRenderGridPropsSourceWidgetFactory::~IRenderGridPropsSourceWidgetFactory()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-320853"></a>

## UE::RenderGrid::IRenderGridPropsSourceWidgetFactory::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/Factories/IRenderGridPropsSourceWidgetFactory.h, строка 27 · function

```
TSharedPtr<Private::SRenderGridPropsBase> UE::RenderGrid::IRenderGridPropsSourceWidgetFactory::CreateInstance(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-320854"></a>

## UE::RenderGrid::IRenderGridEditor::GetRenderGridBlueprint

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 30 · prototype

```
URenderGridBlueprint * UE::RenderGrid::IRenderGridEditor::GetRenderGridBlueprint() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320855"></a>

## UE::RenderGrid::IRenderGridEditor::GetInstance

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 33 · prototype

```
URenderGrid * UE::RenderGrid::IRenderGridEditor::GetInstance() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320856"></a>

## UE::RenderGrid::IRenderGridEditor::SetIsDebugging

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 36 · prototype

```
void UE::RenderGrid::IRenderGridEditor::SetIsDebugging(const bool bInIsDebugging)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320857"></a>

## UE::RenderGrid::IRenderGridEditor::GetRenderGridToolbarBuilder

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 39 · prototype

```
TSharedPtr<Private::FRenderGridBlueprintEditorToolbar> UE::RenderGrid::IRenderGridEditor::GetRenderGridToolbarBuilder()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320858"></a>

## UE::RenderGrid::IRenderGridEditor::IsCurrentlyRenderingOrPlaying

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 42 · function

```
bool UE::RenderGrid::IRenderGridEditor::IsCurrentlyRenderingOrPlaying() const
```

AST · строки 42–42

```
42 Возвращает IsBatchRendering() || IsPreviewRendering() || URenderGridQueue::IsRenderingAny() || IsValid(GEditor->PlayWorld)
```

<a id="sym-320859"></a>

## UE::RenderGrid::IRenderGridEditor::CanCurrentlyRender

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 45 · function

```
bool UE::RenderGrid::IRenderGridEditor::CanCurrentlyRender() const
```

AST · строки 45–45

```
45 Возвращает !IsCurrentlyRenderingOrPlaying()
```

<a id="sym-320860"></a>

## UE::RenderGrid::IRenderGridEditor::ShouldHideUI

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 48 · function

```
bool UE::RenderGrid::IRenderGridEditor::ShouldHideUI() const
```

AST · строки 48–48

```
48 Возвращает (IsCurrentlyRenderingOrPlaying() && !IsPreviewRendering())
```

<a id="sym-320861"></a>

## UE::RenderGrid::IRenderGridEditor::IsBatchRendering

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 51 · prototype

```
bool UE::RenderGrid::IRenderGridEditor::IsBatchRendering() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320862"></a>

## UE::RenderGrid::IRenderGridEditor::GetBatchRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 54 · prototype

```
URenderGridQueue * UE::RenderGrid::IRenderGridEditor::GetBatchRenderQueue() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320863"></a>

## UE::RenderGrid::IRenderGridEditor::IsPreviewRendering

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 57 · prototype

```
bool UE::RenderGrid::IRenderGridEditor::IsPreviewRendering() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320864"></a>

## UE::RenderGrid::IRenderGridEditor::GetPreviewRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 60 · prototype

```
URenderGridQueue * UE::RenderGrid::IRenderGridEditor::GetPreviewRenderQueue() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320865"></a>

## UE::RenderGrid::IRenderGridEditor::SetPreviewRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 63 · prototype

```
void UE::RenderGrid::IRenderGridEditor::SetPreviewRenderQueue(URenderGridQueue * Queue)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320866"></a>

## UE::RenderGrid::IRenderGridEditor::MarkAsModified

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 66 · prototype

```
void UE::RenderGrid::IRenderGridEditor::MarkAsModified()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320867"></a>

## UE::RenderGrid::IRenderGridEditor::GetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 69 · prototype

```
TArray<URenderGridJob * > UE::RenderGrid::IRenderGridEditor::GetSelectedRenderGridJobs() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320868"></a>

## UE::RenderGrid::IRenderGridEditor::SetSelectedRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 72 · prototype

```
void UE::RenderGrid::IRenderGridEditor::SetSelectedRenderGridJobs(const TArray<URenderGridJob * > & Jobs)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320869"></a>

## UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 74 · prototype

```
UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE(FOnRenderGridChanged)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderGridChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-320870"></a>

## UE::RenderGrid::IRenderGridEditor::OnRenderGridChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 75 · function

```
FOnRenderGridChanged & UE::RenderGrid::IRenderGridEditor::OnRenderGridChanged()
```

Границы Ctags · строки 75–75

```
75 Возвращает OnRenderGridChangedDelegate
```

<a id="sym-320871"></a>

## UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 77 · prototype

```
UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRenderGridJobCreated,URenderGridJob *)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderGridJobCreated,URenderGridJob *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-320872"></a>

## UE::RenderGrid::IRenderGridEditor::OnRenderGridJobCreated

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 78 · function

```
FOnRenderGridJobCreated & UE::RenderGrid::IRenderGridEditor::OnRenderGridJobCreated()
```

Границы Ctags · строки 78–78

```
78 Возвращает OnRenderGridJobCreatedDelegate
```

<a id="sym-320873"></a>

## UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 80 · prototype

```
UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE(FOnRenderGridJobsSelectionChanged)
```

Явное объявление · строки 80–80

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderGridJobsSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-320874"></a>

## UE::RenderGrid::IRenderGridEditor::OnRenderGridJobsSelectionChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 81 · function

```
FOnRenderGridJobsSelectionChanged & UE::RenderGrid::IRenderGridEditor::OnRenderGridJobsSelectionChanged()
```

Границы Ctags · строки 81–81

```
81 Возвращает OnRenderGridJobsSelectionChangedDelegate
```

<a id="sym-320875"></a>

## UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 83 · prototype

```
UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE(FOnRenderGridShouldHideUIChanged)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderGridShouldHideUIChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-320876"></a>

## UE::RenderGrid::IRenderGridEditor::OnRenderGridShouldHideUIChanged

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 84 · function

```
FOnRenderGridShouldHideUIChanged & UE::RenderGrid::IRenderGridEditor::OnRenderGridShouldHideUIChanged()
```

Границы Ctags · строки 84–84

```
84 Возвращает OnRenderGridShouldHideUIChangedDelegate
```

<a id="sym-320877"></a>

## UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditor.h, строка 86 · function

```
UE::RenderGrid::IRenderGridEditor::DECLARE_MULTICAST_DELEGATE(FOnRenderGridPreviewRenderedFirstTimeSinceAppStart)
```

Границы Ctags · строки 86–87

```
87 Возвращает OnRenderGridPreviewRenderedFirstTimeSinceAppStartDelegate
```

<a id="sym-320878"></a>

## UE::RenderGrid::IRenderGridEditorModule::Get

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditorModule.h, строка 39 · function

```
IRenderGridEditorModule & UE::RenderGrid::IRenderGridEditorModule::Get()
```

Границы Ctags · строки 39–42

```
41 Возвращает FModuleManager::LoadModuleChecked<IRenderGridEditorModule>(TEXT("RenderGridEditor"))
```

<a id="sym-320879"></a>

## UE::RenderGrid::IRenderGridEditorModule::CreateRenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditorModule.h, строка 45 · prototype

```
TSharedRef<IRenderGridEditor> UE::RenderGrid::IRenderGridEditorModule::CreateRenderGridEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,URenderGridBlueprint * InBlueprint)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320880"></a>

## UE::RenderGrid::IRenderGridEditorModule::CreatePropsSourceWidget

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditorModule.h, строка 48 · prototype

```
TSharedPtr<Private::SRenderGridPropsBase> UE::RenderGrid::IRenderGridEditorModule::CreatePropsSourceWidget(URenderGridPropsSourceBase * PropsSource,TSharedPtr<IRenderGridEditor> BlueprintEditor)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320881"></a>

## UE::RenderGrid::IRenderGridEditorModule::GetPropsSourceWidgetFactories

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/IRenderGridEditorModule.h, строка 51 · prototype

```
const TMap<ERenderGridPropsSourceType,TSharedPtr<IRenderGridPropsSourceWidgetFactory>> & UE::RenderGrid::IRenderGridEditorModule::GetPropsSourceWidgetFactories() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-320882"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/Public/RenderGridEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogRenderGridEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-320883"></a>

## UE::UAF::FRigLogicInstanceData::Init

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicInstanceData.cpp, строка 16 · function

```
void UE::UAF::FRigLogicInstanceData::Init(const UE::UAF::FReferencePose * ReferencePose)
```

AST · строки 16–71

```
18 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
20 Если (!ReferencePose)
22   Вызывает UE_LOGF(LogRigLogicUAF, Error, "Reference pose invalid.")
23   Завершает вызов без значения
26 Объявляет — USkeletalMesh* SkeletalMesh = const_cast<USkeletalMesh*>(ReferencePose->SkeletalMesh.Get());
27 Если (!SkeletalMesh)
29   Вызывает UE_LOGF(LogRigLogicUAF, Error, "No skeletal mesh assigned to reference pose.")
30   Завершает вызов без значения
33 Объявляет — const USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
34 Если (!Skeleton)
36   Вызывает UE_LOGF(LogRigLogicUAF, Error, "No skeleton assigned to the skeletal mesh.")
37   Завершает вызов без значения
41 Объявляет — TSharedPtr<FSharedRigRuntimeContext> SharedRigRuntimeContext;
42 Если (UDNAAssetUserData* DNAUserData = Cast<UDNAAssetUserData>(SkeletalMesh->GetAssetUserDataOfClass(UDNAAssetUserData::StaticClass())))
44   Если (UDNA* DNA = DNAUserData->DNAAsset)
46     Записывает в SharedRigRuntimeContext значение DNA->GetRigRuntimeContext()
47     Записывает в CachedDNAIndexMapping значение DNA->GetDNAIndexMapping(Skeleton, SkeletalMesh)
50 Иначе
50   Если (UDNAAsset* DNAAsset = Cast<UDNAAsset>(SkeletalMesh->GetAssetUserDataOfClass(UDNAAsset::StaticClass())))
52     Записывает в SharedRigRuntimeContext значение DNAAsset->GetRigRuntimeContext()
53     Записывает в CachedDNAIndexMapping значение DNAAsset->GetDNAIndexMapping(Skeleton, SkeletalMesh)
56 Если (!SharedRigRuntimeContext.IsValid())
58   Вызывает UE_LOGF(LogRigLogicUAF, Warning, "No DNA asset assigned to the skeletal mesh.")
59   Завершает вызов без значения
62 Если (CachedRigRuntimeContext != SharedRigRuntimeContext)
64   Записывает в CachedRigRuntimeContext значение SharedRigRuntimeContext
67 Записывает в NumLODs значение CachedRigRuntimeContext->VariableJointIndicesPerLOD.Num()
69 Вызывает InitBoneIndexMapping(ReferencePose)
70 Вызывает InitSparseAndDenseDriverJointMapping(ReferencePose)
```

<a id="sym-320884"></a>

## UE::UAF::FRigLogicInstanceData::InitBoneIndexMapping

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicInstanceData.cpp, строка 73 · function

```
void UE::UAF::FRigLogicInstanceData::InitBoneIndexMapping(const UE::UAF::FReferencePose * ReferencePose)
```

AST · строки 73–106

```
75 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
77 Вызывает RigLogicToSkeletonBoneIndexMappingPerLOD.Empty()
78 Вызывает RigLogicToSkeletonBoneIndexMappingPerLOD.SetNum(NumLODs)
80 Объявляет — const TArrayView<const FBoneIndexType> MeshToPoseBoneIndexMap = ReferencePose->GetMeshBoneIndexToLODBoneIndexMap();
82 Цикл — for (uint32 LODLevel = 0; LODLevel < NumLODs; ++LODLevel)
84   Объявляет — const TArray<uint16>& VariableJointIndices = CachedRigRuntimeContext->VariableJointIndicesPerLOD[LODLevel].Values;
85   Вызывает RigLogicToSkeletonBoneIndexMappingPerLOD[LODLevel].Reserve(VariableJointIndices.Num())
87   Перебор — for (const uint16 RigLogicJointIndex : VariableJointIndices)
90     Объявляет — const FMeshPoseBoneIndex MeshBoneIndex = CachedDNAIndexMapping->JointsMapDNAIndicesToMeshPoseBoneIndices[RigLogicJointIndex];
91     Если (MeshBoneIndex.IsValid())
94       Объявляет — const int32 PoseBoneIndex = MeshToPoseBoneIndexMap[MeshBoneIndex.GetInt()];
95       Если (ReferencePose->IsBoneEnabled(PoseBoneIndex, LODLevel))
97         Вызывает RigLogicToSkeletonBoneIndexMappingPerLOD[LODLevel].Add({ RigLogicJointIndex, PoseBoneIndex })
100     Иначе
102       Вызывает UE_LOGF(LogTemp, Warning, "Could not find bone in skeleton for RigLogic joint with index %i.", RigLogicJointIndex)
```

<a id="sym-320885"></a>

## UE::UAF::FRigLogicInstanceData::InitSparseAndDenseDriverJointMapping

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicInstanceData.cpp, строка 108 · function

```
void UE::UAF::FRigLogicInstanceData::InitSparseAndDenseDriverJointMapping(const UE::UAF::FReferencePose * ReferencePose)
```

AST · строки 108–145

```
110 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
113 Вызывает SparseDriverJointsToControlAttributesMapPerLOD.Empty()
114 Вызывает DenseDriverJointsToControlAttributesMapPerLOD.Empty()
116 Вызывает SparseDriverJointsToControlAttributesMapPerLOD.SetNum(NumLODs)
117 Вызывает DenseDriverJointsToControlAttributesMapPerLOD.SetNum(NumLODs)
119 Объявляет — const TArrayView<const FBoneIndexType> MeshToPoseBoneIndexMap = ReferencePose->GetMeshBoneIndexToLODBoneIndexMap();
121 Цикл — for (uint32 LODLevel = 0; LODLevel < NumLODs; ++LODLevel)
124   Перебор — for (const auto& Mapping : CachedDNAIndexMapping->DriverJointsToControlAttributesMap)
126     Объявляет — const FMeshPoseBoneIndex MeshBoneIndex = Mapping.MeshPoseBoneIndex;
127     Если (MeshBoneIndex.IsValid())
130       Объявляет — const int32 PoseBoneIndex = MeshToPoseBoneIndexMap[MeshBoneIndex.GetInt()];
131       Если (ReferencePose->IsBoneEnabled(PoseBoneIndex, LODLevel))
133         Если ((Mapping.RotationX != INDEX_NONE) && (Mapping.RotationY != INDEX_NONE) && (Mapping.RotationZ != INDEX_NONE) && (Mapping.RotationW != INDEX_NONE))
135           Вызывает DenseDriverJointsToControlAttributesMapPerLOD[LODLevel].Add({ PoseBoneIndex, Mapping.DNAJointIndex, Mapping.RotationX, Mapping.RotationY, Mapping.RotationZ, Mapping.RotationW })
137         Иначе
139           Вызывает SparseDriverJointsToControlAttributesMapPerLOD[LODLevel].Add({ PoseBoneIndex, Mapping.DNAJointIndex, Mapping.RotationX, Mapping.RotationY, Mapping.RotationZ, Mapping.RotationW })
```

<a id="sym-320886"></a>

## UE::UAF::FRigLogicInstanceDataPool::RequestData

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicInstanceDataPool.cpp, строка 8 · function

```
TSharedPtr<FRigLogicInstanceData> UE::UAF::FRigLogicInstanceDataPool::RequestData(const UE::UAF::FReferencePose * InReferencePose)
```

AST · строки 8–32

```
10 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
14 Объявляет — FScopeLock Lock(&PoolAccessCriticalSection);
16 Если (TArray<TSharedPtr<FRigLogicInstanceData>>* Found = Datas.Find(InReferencePose->SkeletalMesh))
18   Если (!Found->IsEmpty())
21     Возвращает Found->Pop()
29 Объявляет — TSharedPtr<FRigLogicInstanceData> NewObject = TSharedPtr<FRigLogicInstanceData>(new FRigLogicInstanceData());
30 Вызывает NewObject->Init(InReferencePose)
31 Возвращает NewObject
```

<a id="sym-320887"></a>

## UE::UAF::FRigLogicInstanceDataPool::FreeData

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicInstanceDataPool.cpp, строка 34 · function

```
void UE::UAF::FRigLogicInstanceDataPool::FreeData(TWeakObjectPtr<const USkeletalMesh> SkeletalMesh,TSharedPtr<FRigLogicInstanceData> InData)
```

AST · строки 34–53

```
36 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
37 Объявляет — FScopeLock Lock(&PoolAccessCriticalSection);
40 Объявляет — TArray<TSharedPtr<FRigLogicInstanceData>>* Found = Datas.Find(SkeletalMesh);
41 Если (!Found)
44   Объявляет — TArray<TSharedPtr<FRigLogicInstanceData>> NewArray;
45   Вызывает NewArray.Add(InData)
46   Вызывает Datas.Add(SkeletalMesh, NewArray)
48 Иначе
51   Вызывает Found->Add(InData)
```

<a id="sym-320888"></a>

## UE::UAF::FRigLogicInstanceDataPool::GarbageCollect

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicInstanceDataPool.cpp, строка 55 · function

```
void UE::UAF::FRigLogicInstanceDataPool::GarbageCollect()
```

AST · строки 55–68

```
57 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
58 Объявляет — FScopeLock Lock(&PoolAccessCriticalSection);
60 Цикл — for (auto Iterator = Datas.CreateIterator(); Iterator; ++Iterator)
63   Если (!Iterator->Key.IsValid())
65     Вызывает Iterator.RemoveCurrent()
```

<a id="sym-320889"></a>

## UE::UAF::FRigLogicInstanceDataPool::Log

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicInstanceDataPool.cpp, строка 70 · function

```
void UE::UAF::FRigLogicInstanceDataPool::Log()
```

AST · строки 70–95

```
72 Объявляет — FScopeLock Lock(&PoolAccessCriticalSection);
74 Вызывает UE_LOGF(LogRigLogicUAF, Display, "Pool data:")
75 Объявляет — uint32 Counter = 0;
76 Цикл — for (auto Iterator = Datas.CreateIterator(); Iterator; ++Iterator)
78   Если (Iterator->Key.IsValid())
80     Объявляет — const USkeletalMesh* SkeletalMesh = Iterator->Key.Get();
81     Вызывает UE_LOGF(LogRigLogicUAF, Display, "   - Skeletal Mesh %ls:", *SkeletalMesh->GetPathName())
83     Объявляет — const TArray<TSharedPtr<FRigLogicInstanceData>>& InstanceDataArray = Iterator->Value;
84     Цикл — for (int32 i = 0; i < InstanceDataArray.Num(); ++i)
86       Вызывает UE_LOGF(LogRigLogicUAF, Display, "      + InstanceData %i (0x%lld):", i, InstanceDataArray[i].Get())
89   Иначе
91     Вызывает UE_LOGF(LogRigLogicUAF, Warning, "Entry %i linked to an invalid skeletal mesh.", Counter)
93   Операция — Counter++
```

<a id="sym-320890"></a>

## DEFINE_STAT

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_UAF_Task_RigLogic)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-320891"></a>

## FUAFRigLogicTask::Make

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 20 · function

```
FUAFRigLogicTask FUAFRigLogicTask::Make(UE::UAF::FRigLogicTrait::FInstanceData * InstanceData)
```

AST · строки 20–25

```
22 Объявляет — FUAFRigLogicTask Result;
23 Записывает в Result.TraitInstanceData значение InstanceData
24 Возвращает Result
```

<a id="sym-320892"></a>

## FUAFRigLogicTask::Execute

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 27 · function

```
void FUAFRigLogicTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 27–100

```
29 Вызывает SCOPE_CYCLE_COUNTER(STAT_UAF_Task_RigLogic)
31 Если (VM.GetActiveNamedSet())
34   Завершает вызов без значения
38 Объявляет — TUniquePtr<UE::UAF::FKeyframeState> Keyframe;
39 Если (!VM.PopValue(UE::UAF::KEYFRAME_STACK_NAME, Keyframe))
42   Завершает вызов без значения
46 Объявляет — UE::UAF::FRigLogicModule& Module = FModuleManager::GetModuleChecked<UE::UAF::FRigLogicModule>("RigLogicUAF");
47 Объявляет — TSharedPtr<UE::UAF::FRigLogicInstanceData> PoolInstanceData = Module.DataPool.RequestData(Keyframe->Pose.RefPose);
49 Если (const FSharedRigRuntimeContext* RigRuntimeContext = PoolInstanceData->CachedRigRuntimeContext.Get())
51   Если (!TraitInstanceData->RigInstance)
53     Записывает в TraitInstanceData->RigInstance значение TUniquePtr<FRigInstance>(new FRigInstance(RigRuntimeContext->RigLogic.Get()))
55   Объявляет — FRigInstance* RigInstance = TraitInstanceData->RigInstance.Get();
57   Объявляет — const FDNAIndexMapping* DNAIndexMapping = PoolInstanceData->CachedDNAIndexMapping.Get();
58   Если (RigInstance && RigRuntimeContext && DNAIndexMapping)
60     Если (const FRigLogic* RigLogic = RigRuntimeContext->RigLogic.Get())
62       Объявляет — const int32 LODLevel = FMath::Clamp(Keyframe->Pose.LODLevel, 0, (int32)PoolInstanceData->NumLODs - 1);
65       Объявляет — FBlendedCurve& Curves = Keyframe->Curves;
66       Объявляет — const TArrayView<const float> NeutralJointValues = PoolInstanceData->CachedRigRuntimeContext->RigLogic->GetNeutralJointValues();
68       Вызывает UpdateControlCurves(RigInstance, Curves, DNAIndexMapping->ControlAttributeCurves, DNAIndexMapping->MLMaskCurves, NeutralJointValues, PoolInstanceData->SparseDriverJointsToControlAttributesMapPerLOD[LODLevel], PoolInstanceData->DenseDriverJointsToControlAttributesMapPerLOD[LODLevel], Keyframe->Pose)
78       Вызывает RigInstance->SetLOD(LODLevel)
79       Вызывает RigLogic->Calculate(RigInstance)
82       Объявляет — TArrayView<const uint16> VariableJointIndices = RigRuntimeContext->VariableJointIndicesPerLOD[LODLevel].Values;
83       Объявляет — const TArrayView<const UE::UAF::FRigLogicBoneMapping> RigLogicIndexToMeshIndexMapping = PoolInstanceData->RigLogicToSkeletonBoneIndexMappingPerLOD[LODLevel];
84       Вызывает UpdateJoints(RigLogicIndexToMeshIndexMapping, VariableJointIndices, NeutralJointValues, RigInstance->GetJointOutputs(), Keyframe->Pose)
90       Вызывает UpdateBlendShapeCurves(DNAIndexMapping->MorphTargetCurvesPerLOD[LODLevel], RigInstance->GetBlendShapeOutputs(), Curves)
91       Вызывает UpdateAnimMapCurves(DNAIndexMapping->MaskMultiplierCurvesPerLOD[LODLevel], RigInstance->GetAnimatedMapOutputs(), Curves)
96 Вызывает Module.DataPool.FreeData(Keyframe->Pose.RefPose->SkeletalMesh, PoolInstanceData)
99 Вызывает VM.PushValue(UE::UAF::KEYFRAME_STACK_NAME, MoveTemp(Keyframe))
```

<a id="sym-320893"></a>

## FUAFRigLogicTask::UpdateControlCurves

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 102 · function

```
void FUAFRigLogicTask::UpdateControlCurves(FRigInstance * InRigInstance,const FBlendedCurve & Curves,const FCachedIndexedCurve & ControlAttributeCurves,const FCachedIndexedCurve & MLMaskCurves,const TArrayView<const float> NeutralJointValues,const TArrayView<const UE::UAF::FPoseBoneControlAttributeMapping> SparseDriverJointsToControlAttributesMap,const TArrayView<const UE::UAF::FPoseBoneControlAttributeMapping> DenseDriverJointsToControlAttributesMap,const UE::UAF::FLODPoseStack & InputPose) const
```

AST · строки 102–205

```
113 Вызывает UE::Anim::FNamedValueArrayUtils::Union(Curves, ControlAttributeCurves, [this, InRigInstance](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InControlAttributeCurveElement.Index != INDEX_NONE) { InRigInstance->SetRawControl(InControlAttributeCurveElement.Index, InCurveElement.Value); } })
124 Вызывает UE::Anim::FNamedValueArrayUtils::Union(Curves, ControlAttributeCurves, [this, InRigInstance](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InControlAttributeCurveElement.Index != INDEX_NONE) { InRigInstance->SetRawControl(InControlAttributeCurveElement.Index, InCurveElement.Value); } })
133 Объявляет — const uint16 LODLevel = InRigInstance->GetLOD();
136 Цикл — for (int32 MappingIndex = 0; MappingIndex < SparseDriverJointsToControlAttributesMap.Num(); ++MappingIndex)
138   Объявляет — const UE::UAF::FPoseBoneControlAttributeMapping& Mapping = SparseDriverJointsToControlAttributesMap[MappingIndex];
139   Объявляет — const int32 PoseBoneIndex = Mapping.PoseBoneIndex;
141   Объявляет — const UE::UAF::FTransformSoAAdapterConst TransformAdapter = InputPose.LocalTransforms[PoseBoneIndex];
145   Объявляет — const FQuat Rotation = TransformAdapter.GetRotation();
146   Объявляет — const int32 AttrIndex = Mapping.DNAJointIndex * ATTR_COUNT_PER_JOINT;
148   Объявляет — const tdm::fquat NeutralRotation{ NeutralJointValues[AttrIndex + 3], NeutralJointValues[AttrIndex + 4], NeutralJointValues[AttrIndex + 5], NeutralJointValues[AttrIndex + 6] };
149   Объявляет — const tdm::fquat AbsPoseRotation{ static_cast<float>(Rotation.X), static_cast<float>(Rotation.Y), static_cast<float>(Rotation.Z), static_cast<float>(Rotation.W) };
150   Объявляет — const tdm::fquat DeltaPoseRotation = tdm::inverse(NeutralRotation) * AbsPoseRotation;
152   Если (Mapping.RotationX != INDEX_NONE)
154     Вызывает InRigInstance->SetRawControl(Mapping.RotationX, DeltaPoseRotation.x)
156   Если (Mapping.RotationY != INDEX_NONE)
158     Вызывает InRigInstance->SetRawControl(Mapping.RotationY, DeltaPoseRotation.y)
160   Если (Mapping.RotationZ != INDEX_NONE)
162     Вызывает InRigInstance->SetRawControl(Mapping.RotationZ, DeltaPoseRotation.z)
164   Если (Mapping.RotationW != INDEX_NONE)
166     Вызывает InRigInstance->SetRawControl(Mapping.RotationW, DeltaPoseRotation.w)
171 Цикл — for (int32 MappingIndex = 0; MappingIndex < DenseDriverJointsToControlAttributesMap.Num(); ++MappingIndex)
173   Объявляет — const UE::UAF::FPoseBoneControlAttributeMapping& Mapping = DenseDriverJointsToControlAttributesMap[MappingIndex];
174   Объявляет — const int32 PoseBoneIndex = Mapping.PoseBoneIndex;
176   Объявляет — const UE::UAF::FTransformSoAAdapterConst TransformAdapter = InputPose.LocalTransforms[PoseBoneIndex];
180   Объявляет — const FQuat Rotation = TransformAdapter.GetRotation();
181   Объявляет — const int32 AttrIndex = Mapping.DNAJointIndex * ATTR_COUNT_PER_JOINT;
183   Объявляет — const tdm::fquat NeutralRotation{ NeutralJointValues[AttrIndex + 3], NeutralJointValues[AttrIndex + 4], NeutralJointValues[AttrIndex + 5], NeutralJointValues[AttrIndex + 6] };
184   Объявляет — const tdm::fquat AbsPoseRotation{ static_cast<float>(Rotation.X), static_cast<float>(Rotation.Y), static_cast<float>(Rotation.Z), static_cast<float>(Rotation.W) };
185   Объявляет — const tdm::fquat DeltaPoseRotation = tdm::inverse(NeutralRotation) * AbsPoseRotation;
187   Вызывает InRigInstance->SetRawControl(Mapping.RotationX, DeltaPoseRotation.x)
188   Вызывает InRigInstance->SetRawControl(Mapping.RotationY, DeltaPoseRotation.y)
189   Вызывает InRigInstance->SetRawControl(Mapping.RotationZ, DeltaPoseRotation.z)
190   Вызывает InRigInstance->SetRawControl(Mapping.RotationW, DeltaPoseRotation.w)
193 Если (MLMaskCurves.Num() != 0)
195   Объявляет — TArrayView<float> MaskBuffer = InRigInstance->GetMLMaskValues();
196   Вызывает UE::Anim::FNamedValueArrayUtils::Union(Curves, MLMaskCurves, [this, MaskBuffer](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InControlAttributeCurveElement.Index != INDEX_NONE) { MaskBuffer[InControlAttributeCurveElement.Index] = InCurveElement.Value; } })
```

<a id="sym-320894"></a>

## FUAFRigLogicTask::UpdateControlCurves::__anonf28bd6870102

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 115 · function

```
FUAFRigLogicTask::UpdateControlCurves::__anonf28bd6870102(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [this, InRigInstance]
116 Если (InControlAttributeCurveElement.Index != INDEX_NONE)
118   Вызывает InRigInstance->SetRawControl(InControlAttributeCurveElement.Index, InCurveElement.Value)
```

<a id="sym-320895"></a>

## FUAFRigLogicTask::UpdateControlCurves::__anonf28bd6870202

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 126 · function

```
FUAFRigLogicTask::UpdateControlCurves::__anonf28bd6870202(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — [this, InRigInstance]
127 Если (InControlAttributeCurveElement.Index != INDEX_NONE)
129   Вызывает InRigInstance->SetRawControl(InControlAttributeCurveElement.Index, InCurveElement.Value)
```

<a id="sym-320896"></a>

## FUAFRigLogicTask::UpdateControlCurves::__anonf28bd6870302

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 198 · function

```
FUAFRigLogicTask::UpdateControlCurves::__anonf28bd6870302(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 198–203

```
197 Захват лямбды — [this, MaskBuffer]
199 Если (InControlAttributeCurveElement.Index != INDEX_NONE)
201   Записывает в MaskBuffer[InControlAttributeCurveElement.Index] значение InCurveElement.Value
```

<a id="sym-320897"></a>

## FUAFRigLogicTask::UpdateJoints

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 207 · function

```
void FUAFRigLogicTask::UpdateJoints(const TArrayView<const UE::UAF::FRigLogicBoneMapping> RigLogicIndexToMeshIndexMapping,const TArrayView<const uint16> VariableJointIndices,const TArrayView<const float> NeutralJointValues,const TArrayView<const float> DeltaJointValues,UE::UAF::FLODPoseStack & OutputPose)
```

AST · строки 207–228

```
213 Объявляет — const float* N = NeutralJointValues.GetData();
214 Объявляет — const float* D = DeltaJointValues.GetData();
216 Перебор — for (const UE::UAF::FRigLogicBoneMapping& Mapping : RigLogicIndexToMeshIndexMapping)
218   Объявляет — const uint16 RigLogicJointIndex = Mapping.RigLogicJointIndex;
219   Объявляет — const int32 PoseBoneIndex = Mapping.PoseBoneIndex;
220   Объявляет — const uint16 AttrIndex = RigLogicJointIndex * ATTR_COUNT_PER_JOINT;
222   Объявляет — UE::UAF::FTransformSoAAdapter TransformAdapter = OutputPose.LocalTransforms[PoseBoneIndex];
224   Вызывает TransformAdapter.SetTranslation(FVector((N[AttrIndex + 0] + D[AttrIndex + 0]), (N[AttrIndex + 1] + D[AttrIndex + 1]), (N[AttrIndex + 2] + D[AttrIndex + 2])))
225   Вызывает TransformAdapter.SetRotation(FQuat(N[AttrIndex + 3], N[AttrIndex + 4], N[AttrIndex + 5], N[AttrIndex + 6]) * FQuat(D[AttrIndex + 3], D[AttrIndex + 4], D[AttrIndex + 5], D[AttrIndex + 6]))
226   Вызывает TransformAdapter.SetScale3D(FVector((N[AttrIndex + 7] + D[AttrIndex + 7]), (N[AttrIndex + 8] + D[AttrIndex + 8]), (N[AttrIndex + 9] + D[AttrIndex + 9])))
```

<a id="sym-320898"></a>

## FUAFRigLogicTask::UpdateBlendShapeCurves

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 230 · function

```
void FUAFRigLogicTask::UpdateBlendShapeCurves(const FCachedIndexedCurve & MorphTargetCurves,const TArrayView<const float> BlendShapeValues,FBlendedCurve & OutputCurves)
```

AST · строки 230–240

```
232 Вызывает UE::Anim::FNamedValueArrayUtils::Union(OutputCurves, MorphTargetCurves, [&BlendShapeValues](UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags) { if (BlendShapeValues.IsValidIndex(InSource.Index)) { InOutResult.Value = BlendShapeValues[InSource.Index]; InOutResult.Flags |= UE::Anim::ECurveElementFlags::MorphTarget; } })
```

<a id="sym-320899"></a>

## FUAFRigLogicTask::UpdateBlendShapeCurves::__anonf28bd6870402

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 233 · function

```
FUAFRigLogicTask::UpdateBlendShapeCurves::__anonf28bd6870402(UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 233–239

```
232 Захват лямбды — [&BlendShapeValues]
234 Если (BlendShapeValues.IsValidIndex(InSource.Index))
236   Записывает в InOutResult.Value значение BlendShapeValues[InSource.Index]
237   Обновляет InOutResult.Flags операцией |= с UE::Anim::ECurveElementFlags::MorphTarget
```

<a id="sym-320900"></a>

## FUAFRigLogicTask::UpdateAnimMapCurves

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 242 · function

```
void FUAFRigLogicTask::UpdateAnimMapCurves(const FCachedIndexedCurve & MaskMultiplierCurves,const TArrayView<const float> AnimMapOutputs,FBlendedCurve & OutputCurves)
```

AST · строки 242–252

```
244 Вызывает UE::Anim::FNamedValueArrayUtils::Union(OutputCurves, MaskMultiplierCurves, [&AnimMapOutputs](UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags) { if (AnimMapOutputs.IsValidIndex(InSource.Index)) { InOutResult.Value = AnimMapOutputs[InSource.Index]; InOutResult.Flags |= UE::Anim::ECurveElementFlags::Material; } })
```

<a id="sym-320901"></a>

## FUAFRigLogicTask::UpdateAnimMapCurves::__anonf28bd6870502

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTask.cpp, строка 245 · function

```
FUAFRigLogicTask::UpdateAnimMapCurves::__anonf28bd6870502(UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — [&AnimMapOutputs]
246 Если (AnimMapOutputs.IsValidIndex(InSource.Index))
248   Записывает в InOutResult.Value значение AnimMapOutputs[InSource.Index]
249   Обновляет InOutResult.Flags операцией |= с UE::Anim::ECurveElementFlags::Material
```

<a id="sym-320902"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTrait.cpp, строка 20 · function

```
FRigLogicTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FRigLogicTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 20–37

```
25 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
27 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
28 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
30 Если (!InstanceData->Input.IsValid())
32   Записывает в InstanceData->Input значение Context.AllocateNodeInstance(Binding, SharedData->Input)
35 Объявляет — FRigLogicModule& Module = FModuleManager::GetModuleChecked<FRigLogicModule>("RigLogicUAF");
36 Вызывает Module.DataPool.GarbageCollect()
```

<a id="sym-320903"></a>

## UE::UAF::FRigLogicTrait::PostEvaluate

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTrait.cpp, строка 39 · function

```
void UE::UAF::FRigLogicTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 39–51

```
41 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
43 Если (InstanceData->Input.IsValid())
48   Вызывает Context.AppendTask(FUAFRigLogicTask::Make(InstanceData))
```

<a id="sym-320904"></a>

## UE::UAF::FRigLogicTrait::QueueChildrenForTraversal

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTrait.cpp, строка 53 · function

```
void UE::UAF::FRigLogicTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 53–61

```
55 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
57 Если (InstanceData->Input.IsValid())
59   Вызывает TraversalQueue.Push(InstanceData->Input, TraitState)
```

<a id="sym-320905"></a>

## UE::UAF::FRigLogicTrait::GetNumChildren

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTrait.cpp, строка 63 · function

```
uint32 UE::UAF::FRigLogicTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 63–66

```
65 Возвращает 1
```

<a id="sym-320906"></a>

## UE::UAF::FRigLogicTrait::GetChildren

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicTrait.cpp, строка 68 · function

```
void UE::UAF::FRigLogicTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 68–72

```
70 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
71 Вызывает Children.Add(InstanceData->Input)
```

<a id="sym-320907"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicUAF.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogicUAF)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-320908"></a>

## UE::UAF::FRigLogicModule::StartupModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicUAF.cpp, строка 9 · function

```
void UE::UAF::FRigLogicModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-320909"></a>

## UE::UAF::FRigLogicModule::ShutdownModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/RigLogicUAF.cpp, строка 13 · function

```
void UE::UAF::FRigLogicModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-320910"></a>

## UE::UAF::Tests::GetTestDNAFilePath

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 47 · function

```
FString UE::UAF::Tests::GetTestDNAFilePath()
```

AST · строки 47–51

```
49 Объявляет — const FString PluginDir = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Animation"), TEXT("RigLogic"));
50 Возвращает FPaths::Combine(PluginDir, TEXT("Content"), TEXT("Test"), TEXT("DNA"), TEXT("rl_unit_behavior_test.dna"))
```

<a id="sym-320911"></a>

## UE::UAF::Tests::BuildSkeletonForDNA

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 57 · function

```
USkeleton * UE::UAF::Tests::BuildSkeletonForDNA(const IDNAReader & DNAReader)
```

AST · строки 57–79

```
59 Объявляет — USkeleton* Skeleton = NewObject<USkeleton>(GetTransientPackage(), NAME_None, RF_Transient);
60 Вызывает check(Skeleton != nullptr)
61 Объявляет — FReferenceSkeletonModifier Modifier(Skeleton);
63 Объявляет — const uint16 JointCount = DNAReader.GetJointCount();
64 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
66   Объявляет — const FString JointName = DNAReader.GetJointName(JointIndex);
67   Объявляет — const uint16 ParentIndex = DNAReader.GetJointParentIndex(JointIndex);
69   Объявляет — int32 ParentBoneIndex = INDEX_NONE;
70   Если (ParentIndex != JointIndex)
72     Объявляет — const FString ParentName = DNAReader.GetJointName(ParentIndex);
73     Записывает в ParentBoneIndex значение Modifier.FindBoneIndex(FName(*ParentName))
75   Объявляет — const FMeshBoneInfo Info(FName(*JointName), JointName, ParentBoneIndex);
76   Вызывает Modifier.Add(Info, FTransform::Identity)
78 Возвращает Skeleton
```

<a id="sym-320912"></a>

## UE::UAF::Tests::BuildSkeletalMeshForDNA

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 86 · function

```
USkeletalMesh * UE::UAF::Tests::BuildSkeletalMeshForDNA(USkeleton * Skeleton,const IDNAReader & DNAReader)
```

AST · строки 86–117

```
88 Объявляет — USkeletalMesh* Mesh = NewObject<USkeletalMesh>(GetTransientPackage(), NAME_None, RF_Transient);
89 Вызывает check(Mesh != nullptr)
90 Вызывает Mesh->SetSkeleton(Skeleton)
91 Вызывает Mesh->SetRefSkeleton(Skeleton->GetReferenceSkeleton())
93 Объявляет — const uint16 LODCount = DNAReader.GetLODCount();
94 Объявляет — TSet<FName> RegisteredNames;
95 Объявляет — TArray<UMorphTarget*> MorphTargetList = Mesh->GetMorphTargets();
96 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
98   Объявляет — TArrayView<const uint16> Mappings = DNAReader.GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
99   Перебор — for (const uint16 MappingIndex : Mappings)
101     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader.GetMeshBlendShapeChannelMapping(MappingIndex);
102     Объявляет — const FString MeshName = DNAReader.GetMeshName(Mapping.MeshIndex);
103     Объявляет — const FString BlendShapeName = DNAReader.GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
104     Объявляет — const FName MorphTargetName(*(MeshName + TEXT("__") + BlendShapeName));
106     Если (!RegisteredNames.Contains(MorphTargetName))
108       Объявляет — UMorphTarget* MorphTarget = NewObject<UMorphTarget>(Mesh, MorphTargetName, RF_Transient);
109       Вызывает MorphTargetList.Add(MorphTarget)
110       Вызывает RegisteredNames.Add(MorphTargetName)
114 Вызывает Mesh->SetMorphTargets(MorphTargetList)
115 Вызывает Mesh->InitMorphTargets(/*bInKeepEmptyMorphTargets=*/true)
116 Возвращает Mesh
```

<a id="sym-320913"></a>

## UE::UAF::Tests::AttachDNAToMesh

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 119 · function

```
UDNA * UE::UAF::Tests::AttachDNAToMesh(USkeletalMesh * Mesh,const FString & DNAFilePath)
```

AST · строки 119–131

```
123 Объявляет — UDNA* DNA = ReadDNAAssetFromFile(DNAFilePath, Mesh);
124 Если (DNA)
126   Объявляет — UDNAAssetUserData* UserData = NewObject<UDNAAssetUserData>(Mesh, NAME_None, RF_Transient);
127   Записывает в UserData->DNAAsset значение DNA
128   Вызывает Mesh->AddAssetUserData(UserData)
130 Возвращает DNA
```

<a id="sym-320914"></a>

## UE::UAF::Tests::AttachLegacyDNAToMesh

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 133 · function

```
UDNAAsset * UE::UAF::Tests::AttachLegacyDNAToMesh(USkeletalMesh * Mesh,const FString & DNAFilePath)
```

AST · строки 133–141

```
135 Объявляет — UDNAAsset* DNAAsset = NewObject<UDNAAsset>(Mesh, NAME_None, RF_Transient);
136 Если (DNAAsset && DNAAsset->Init(DNAFilePath))
138   Вызывает Mesh->AddAssetUserData(Cast<UAssetUserData>(DNAAsset))
140 Возвращает DNAAsset
```

<a id="sym-320915"></a>

## UE::UAF::Tests::BuildSetBinding

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 151 · function

```
UAbstractSkeletonSetBinding * UE::UAF::Tests::BuildSetBinding(USkeleton * Skeleton,const IDNAReader & DNAReader)
```

AST · строки 151–242

```
153 Объявляет — UAbstractSkeletonSetCollection* SetCollection = NewObject<UAbstractSkeletonSetCollection>(GetTransientPackage(), NAME_None, RF_Transient);
154 Вызывает check(SetCollection != nullptr)
155 Объявляет — UAbstractSkeletonSetBinding* Binding = NewObject<UAbstractSkeletonSetBinding>(GetTransientPackage(), NAME_None, RF_Transient);
156 Вызывает check(Binding != nullptr)
157 Вызывает Binding->SetSetCollection(SetCollection)
158 Если (!Binding->SetSkeleton(Skeleton))
160   Возвращает nullptr
164 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
165 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
166 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
168   Вызывает Binding->AddBoneToSet(RefSkeleton.GetBoneName(BoneIndex), NAME_None)
175 Объявляет — UScriptStruct* FloatType = FFloatAnimationAttribute::StaticStruct();
176 Объявляет — auto AddFloatAttr = [Binding, FloatType](const FName Name) { Binding->AddAttributeToSet(FAnimationAttributeIdentifier(Name, INDEX_NONE, NAME_None, FloatType), NAME_None); };
183 Объявляет — const uint16 RawControlCount = DNAReader.GetRawControlCount();
184 Цикл — for (uint16 ControlIndex = 0; ControlIndex < RawControlCount; ++ControlIndex)
186   Объявляет — const FString ControlName = DNAReader.GetRawControlName(ControlIndex);
187   Объявляет — FString ObjectName, AttrName;
188   Если (ControlName.Split(TEXT("."), &ObjectName, &AttrName))
190     Вызывает AddFloatAttr(FName(*(ObjectName + TEXT("_") + AttrName)))
192   Иначе
194     Вызывает AddFloatAttr(FName(*ControlName))
199 Объявляет — const uint16 LODCount = DNAReader.GetLODCount();
200 Объявляет — TSet<FName> SeenMorphs;
201 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
203   Объявляет — const TArrayView<const uint16> MappingIndicesForLOD = DNAReader.GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
204   Перебор — for (const uint16 MappingIndex : MappingIndicesForLOD)
206     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader.GetMeshBlendShapeChannelMapping(MappingIndex);
207     Объявляет — const FString MeshName = DNAReader.GetMeshName(Mapping.MeshIndex);
208     Объявляет — const FString ChannelName = DNAReader.GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
209     Объявляет — const FName MorphName(*(MeshName + TEXT("__") + ChannelName));
210     Объявляет — bool bAlreadyIn = false;
211     Вызывает SeenMorphs.Add(MorphName, &bAlreadyIn)
212     Если (!bAlreadyIn)
214       Вызывает AddFloatAttr(MorphName)
220 Объявляет — TSet<FName> SeenAnimMaps;
221 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
223   Объявляет — const TArrayView<const uint16> AnimMapIndicesForLOD = DNAReader.GetAnimatedMapIndicesForLOD(LODIndex);
224   Перебор — for (const uint16 AnimMapIndex : AnimMapIndicesForLOD)
226     Объявляет — const FString AnimMapName = DNAReader.GetAnimatedMapName(AnimMapIndex);
227     Объявляет — FString ObjectName, AttrName;
228     Если (AnimMapName.Split(TEXT("."), &ObjectName, &AttrName))
230       Объявляет — const FName CurveName(*(ObjectName + TEXT("_") + AttrName));
231       Объявляет — bool bAlreadyIn = false;
232       Вызывает SeenAnimMaps.Add(CurveName, &bAlreadyIn)
233       Если (!bAlreadyIn)
235         Вызывает AddFloatAttr(CurveName)
241 Возвращает Binding
```

<a id="sym-320916"></a>

## UE::UAF::Tests::BuildSetBinding::__anon2a5bf2b90102

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 177 · function

```
UE::UAF::Tests::BuildSetBinding::__anon2a5bf2b90102(const FName Name)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [Binding, FloatType]
178 Вызывает Binding->AddAttributeToSet(FAnimationAttributeIdentifier(Name, INDEX_NONE, NAME_None, FloatType), NAME_None)
```

<a id="sym-320917"></a>

## UE::UAF::Tests::PushIdentityPose

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 252 · function

```
void UE::UAF::Tests::PushIdentityPose(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 252–278

```
254 Объявляет — FPoseValueBundleStack Bundle(Evaluator.GetActiveNamedSet());
255 Вызывает Bundle.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
256 Операция — (void)Bundle.GetBoundValueMaps().FindOrAdd<FBoneTransformAnimationAttribute>(FAttributeMappingKey::MakeFromTo<FBoneTransformAnimationAttribute>())
257 Операция — (void)Bundle.GetBoundValueMaps().FindOrAdd<FFloatAnimationAttribute>(FAttributeMappingKey::MakeFromTo<FFloatAnimationAttribute>())
258 Если (TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Bundle.FindBoneTransforms())
260   Объявляет — const int32 NumBones = BoneTransforms->Num();
261   Объявляет — FBoneTransformAnimationAttribute* BoneData = BoneTransforms->GetData();
262   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
264     Записывает в BoneData[BoneIndex].Value значение FTransform::Identity
267 Если (TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Bundle.FindFloatCurves())
269   Объявляет — const int32 NumCurves = FloatCurves->Num();
270   Объявляет — FFloatAnimationAttribute* CurveData = FloatCurves->GetData();
271   Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
273     Записывает в CurveData[CurveIndex].Value значение 0.f
276 Объявляет — FPoseValueBundleCoWRef Ref = FPoseValueBundleCoWRef::MakeFrom(static_cast<FPoseValueBundle&&>(Bundle));
277 Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(Ref))
```

<a id="sym-320918"></a>

## UE::UAF::Tests::TopBundle

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 282 · function

```
FPoseValueBundle & UE::UAF::Tests::TopBundle(FUAFAnimOpValueEvaluator & Evaluator)
```

Границы Ctags · строки 282–287

```
284 Объявляет — FPoseValueBundleCoWRef* Ref = Evaluator.GetEvaluationStack().PeekMutable(0);
285 Вызывает check(Ref != nullptr)
286 Возвращает *FPoseValueBundle::AsMutable(*Ref)
```

<a id="sym-320919"></a>

## UE::UAF::Tests::SnapshotCurves

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 289 · function

```
TMap<FName,float> UE::UAF::Tests::SnapshotCurves(const FPoseValueBundle & Bundle)
```

AST · строки 289–312

```
291 Объявляет — TMap<FName, float> Result;
292 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Bundle.FindFloatCurves();
293 Если (FloatCurves == nullptr)
295   Возвращает Result
298 Объявляет — const FAttributeTypedSetPtr TypedSet = FloatCurves->GetTypedSet();
299 Если (!TypedSet.IsValid())
301   Возвращает Result
304 Объявляет — const int32 Num = FloatCurves->Num();
305 Объявляет — const FFloatAnimationAttribute* CurveData = FloatCurves->GetData();
306 Цикл — for (int32 i = 0; i < Num; ++i)
308   Объявляет — const FName Name = TypedSet->GetName(FAttributeSetIndex(i));
309   Вызывает Result.Add(Name, CurveData[i].Value)
311 Возвращает Result
```

<a id="sym-320920"></a>

## UE::UAF::Tests::SetRawControlCurve

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 314 · function

```
void UE::UAF::Tests::SetRawControlCurve(FPoseValueBundle & Bundle,FName CurveName,float Value)
```

AST · строки 314–328

```
316 Если (TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Bundle.FindFloatCurves())
318   Объявляет — const FAttributeTypedSetPtr TypedSet = FloatCurves->GetTypedSet();
319   Если (TypedSet.IsValid())
321     Объявляет — const FAttributeSetIndex Index = TypedSet->FindIndex(CurveName);
322     Если (Index.IsValid())
324       Записывает в (*FloatCurves)[Index].Value значение Value
```

<a id="sym-320921"></a>

## UE::UAF::Tests::FAnimOpFixture::FAnimOpFixture

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 350 · function

```
UE::UAF::Tests::FAnimOpFixture::FAnimOpFixture()
```

AST · строки 350–352

```
350 Инициализирует — : MemMark(FMemStack::Get())
351 Пустое тело функции.
```

<a id="sym-320922"></a>

## UE::UAF::Tests::FAnimOpFixture::Setup

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 357 · function

```
bool UE::UAF::Tests::FAnimOpFixture::Setup(FAutomationTestBase & Test,bool bUseLegacyDNA)
```

AST · строки 357–413

```
359 Объявляет — const FString DNAFilePath = GetTestDNAFilePath();
360 Если (!FPaths::FileExists(DNAFilePath))
362   Вызывает Test.AddError(FString::Printf(TEXT("Test DNA not found at %s"), *DNAFilePath))
363   Возвращает false
366 Записывает в DNAReader значение LoadDNAFromFile(DNAFilePath)
367 Если (!DNAReader.IsValid())
369   Вызывает Test.AddError(FString::Printf(TEXT("LoadDNAFromFile returned an invalid reader for %s"), *DNAFilePath))
370   Возвращает false
373 Вызывает Skeleton.Reset(BuildSkeletonForDNA(*DNAReader))
374 Вызывает Mesh.Reset(BuildSkeletalMeshForDNA(Skeleton.Get(), *DNAReader))
376 Если (bUseLegacyDNA)
378   Если (AttachLegacyDNAToMesh(Mesh.Get(), DNAFilePath) == nullptr)
380     Вызывает Test.AddError(FString::Printf(TEXT("Failed to attach legacy UDNAAsset to mesh from %s"), *DNAFilePath))
381     Возвращает false
384 Иначе
386   Вызывает DNA.Reset(AttachDNAToMesh(Mesh.Get(), DNAFilePath))
387   Если (!DNA.IsValid())
389     Вызывает Test.AddError(FString::Printf(TEXT("Failed to attach UDNA to mesh from %s"), *DNAFilePath))
390     Возвращает false
394 Вызывает Binding.Reset(BuildSetBinding(Skeleton.Get(), *DNAReader))
395 Если (!Binding.IsValid())
397   Вызывает Test.AddError(TEXT("Failed to build set binding"))
398   Возвращает false
400 Вызывает SetCollection.Reset(const_cast<UAbstractSkeletonSetCollection*>(Binding->GetSetCollection().Get()))
402 Записывает в Evaluator значение MakeUnique<FUAFAnimOpValueEvaluator>(Mesh.Get(), Binding.Get(), Mesh.Get(), NAME_None, 0)
403 Если (!Evaluator->GetActiveEvaluationContext().IsValid())
405   Вызывает Test.AddError(TEXT("Evaluator context is invalid -- check binding/mesh/named-set wiring"))
406   Возвращает false
409 Вызывает CacheDNAJointMapping()
410 Вызывает CacheExpectedCurveNames()
411 Вызывает CacheRawControlNames()
412 Возвращает true
```

<a id="sym-320923"></a>

## UE::UAF::Tests::FAnimOpFixture::CacheDNAJointMapping

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 415 · function

```
void UE::UAF::Tests::FAnimOpFixture::CacheDNAJointMapping()
```

AST · строки 415–437

```
417 Вызывает DNAJointToSetIndex.Reset()
418 Объявляет — const FAttributeNamedSetPtr& NamedSet = Evaluator->GetActiveNamedSet();
419 Если (!NamedSet.IsValid())
421   Завершает вызов без значения
424 Объявляет — const FAttributeTypedSetPtr BoneTypedSet = NamedSet->FindTypedSet(FBoneTransformAnimationAttribute::StaticStruct());
425 Если (!BoneTypedSet.IsValid())
427   Завершает вызов без значения
430 Объявляет — const uint16 JointCount = DNAReader->GetJointCount();
431 Вызывает DNAJointToSetIndex.Reserve(JointCount)
432 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
434   Объявляет — const FName JointName(*DNAReader->GetJointName(JointIndex));
435   Вызывает DNAJointToSetIndex.Add(BoneTypedSet->FindIndex(JointName))
```

<a id="sym-320924"></a>

## UE::UAF::Tests::FAnimOpFixture::CacheExpectedCurveNames

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 439 · function

```
void UE::UAF::Tests::FAnimOpFixture::CacheExpectedCurveNames()
```

AST · строки 439–463

```
441 Объявляет — const uint16 LODIndex = 0;
442 Вызывает ExpectedMorphCurveNames.Reset()
443 Объявляет — TArrayView<const uint16> Mappings = DNAReader->GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
444 Перебор — for (const uint16 MappingIndex : Mappings)
446   Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader->GetMeshBlendShapeChannelMapping(MappingIndex);
447   Объявляет — const FString MeshName = DNAReader->GetMeshName(Mapping.MeshIndex);
448   Объявляет — const FString BlendShapeName = DNAReader->GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
449   Вызывает ExpectedMorphCurveNames.Add(FName(*(MeshName + TEXT("__") + BlendShapeName)))
452 Вызывает ExpectedAnimMapCurveNames.Reset()
453 Объявляет — TArrayView<const uint16> AnimMapIndices = DNAReader->GetAnimatedMapIndicesForLOD(LODIndex);
454 Перебор — for (const uint16 AnimMapIndex : AnimMapIndices)
456   Объявляет — const FString AnimMapName = DNAReader->GetAnimatedMapName(AnimMapIndex);
457   Объявляет — FString ObjectName, AttrName;
458   Если (AnimMapName.Split(TEXT("."), &ObjectName, &AttrName))
460     Вызывает ExpectedAnimMapCurveNames.Add(FName(*(ObjectName + TEXT("_") + AttrName)))
```

<a id="sym-320925"></a>

## UE::UAF::Tests::FAnimOpFixture::CacheRawControlNames

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 465 · function

```
void UE::UAF::Tests::FAnimOpFixture::CacheRawControlNames()
```

AST · строки 465–482

```
467 Объявляет — const uint16 ControlCount = DNAReader->GetRawControlCount();
468 Вызывает RawControlNames.Reset(ControlCount)
469 Цикл — for (uint16 ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
471   Объявляет — const FString ControlName = DNAReader->GetRawControlName(ControlIndex);
472   Объявляет — FString ObjectName, AttrName;
473   Если (ControlName.Split(TEXT("."), &ObjectName, &AttrName))
475     Вызывает RawControlNames.Add(FName(*(ObjectName + TEXT("_") + AttrName)))
477   Иначе
479     Вызывает RawControlNames.Add(FName(*ControlName))
```

<a id="sym-320926"></a>

## UE::UAF::Tests::FAnimOpFixture::DidJointMove

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 484 · function

```
bool UE::UAF::Tests::FAnimOpFixture::DidJointMove(const FPoseValueBundle & Bundle,uint16 DNAJointIndex,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 484–505

```
486 Если (!DNAJointToSetIndex.IsValidIndex(DNAJointIndex))
488   Возвращает false
491 Объявляет — const FAttributeSetIndex SetIndex = DNAJointToSetIndex[DNAJointIndex];
492 Если (!SetIndex.IsValid())
494   Возвращает false
497 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Bundle.FindBoneTransforms();
498 Если (BoneTransforms == nullptr)
500   Возвращает false
503 Объявляет — const FTransform& T = (*BoneTransforms)[SetIndex].Value;
504 Возвращает !T.Equals(FTransform::Identity, Tolerance)
```

<a id="sym-320927"></a>

## UE::UAF::Tests::FAnimOpFixture::CollectMovedJoints

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 507 · function

```
TArray<uint16> UE::UAF::Tests::FAnimOpFixture::CollectMovedJoints(const FPoseValueBundle & Bundle,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 507–518

```
509 Объявляет — TArray<uint16> Moved;
510 Цикл — for (uint16 JointIndex = 0; JointIndex < static_cast<uint16>(DNAJointToSetIndex.Num()); ++JointIndex)
512   Если (DidJointMove(Bundle, JointIndex, Tolerance))
514     Вызывает Moved.Add(JointIndex)
517 Возвращает Moved
```

<a id="sym-320928"></a>

## UE::UAF::Tests::SeedAllRawControlsZero

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 524 · function

```
void UE::UAF::Tests::SeedAllRawControlsZero(FPoseValueBundle & Bundle,const FAnimOpFixture & Fixture)
```

AST · строки 524–530

```
526 Перебор — for (const FName& Name : Fixture.RawControlNames)
528   Вызывает SetRawControlCurve(Bundle, Name, 0.0f)
```

<a id="sym-320929"></a>

## UE::UAF::Tests::AssertJoint

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 542 · function

```
void UE::UAF::Tests::AssertJoint(FAutomationTestBase & Test,const FPoseValueBundle & Bundle,const FAnimOpFixture & Fixture,const FExpectedJoint & Expected,const TCHAR * ScenarioTag,float Tolerance=1.e-3f)
```

AST · строки 542–581

```
544 Если (!Fixture.DNAJointToSetIndex.IsValidIndex(Expected.JointIndex))
546   Вызывает Test.AddError(FString::Printf(TEXT("%s J%u: out-of-range JointIndex"), ScenarioTag, Expected.JointIndex))
547   Завершает вызов без значения
550 Объявляет — const FAttributeSetIndex SetIndex = Fixture.DNAJointToSetIndex[Expected.JointIndex];
551 Если (!SetIndex.IsValid())
553   Вызывает Test.AddError(FString::Printf(TEXT("%s J%u: not in named set"), ScenarioTag, Expected.JointIndex))
554   Завершает вызов без значения
557 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Bundle.FindBoneTransforms();
558 Если (BoneTransforms == nullptr)
560   Вызывает Test.AddError(FString::Printf(TEXT("%s J%u: bundle has no bone transforms"), ScenarioTag, Expected.JointIndex))
561   Завершает вызов без значения
564 Объявляет — const FTransform Posed = (*BoneTransforms)[SetIndex].Value;
565 Объявляет — const FVector T = Posed.GetTranslation();
566 Объявляет — const FQuat R = Posed.GetRotation();
567 Объявляет — const float QuatLength = static_cast<float>(R.Size());
568 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u rotation must be a unit quaternion"), ScenarioTag, Expected.JointIndex), QuatLength, 1.0f, 1.e-3f)
569 Объявляет — const FVector S = Posed.GetScale3D();
571 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TX"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.X), static_cast<float>(Expected.Translation.X), Tolerance)
572 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TY"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.Y), static_cast<float>(Expected.Translation.Y), Tolerance)
573 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.Z), static_cast<float>(Expected.Translation.Z), Tolerance)
574 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RX"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.X), static_cast<float>(Expected.Rotation.X), Tolerance)
575 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RY"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.Y), static_cast<float>(Expected.Rotation.Y), Tolerance)
576 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.Z), static_cast<float>(Expected.Rotation.Z), Tolerance)
577 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RW"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.W), static_cast<float>(Expected.Rotation.W), Tolerance)
578 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SX"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.X), static_cast<float>(Expected.Scale.X), Tolerance)
579 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SY"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.Y), static_cast<float>(Expected.Scale.Y), Tolerance)
580 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.Z), static_cast<float>(Expected.Scale.Z), Tolerance)
```

<a id="sym-320930"></a>

## UE::UAF::Tests::RunCacheBonesResolutionTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 601 · function

```
void UE::UAF::Tests::RunCacheBonesResolutionTest(FAutomationTestBase & Test,bool bUseLegacyDNA)
```

AST · строки 601–626

```
603 Объявляет — FAnimOpFixture Fixture;
604 Если (!Fixture.Setup(Test, bUseLegacyDNA))
606   Завершает вызов без значения
609 Объявляет — FRigLogicAnimOp Op;
610 Вызывает PushIdentityPose(*Fixture.Evaluator)
611 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
612 Вызывает SeedAllRawControlsZero(Input, Fixture)
613 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
614 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
618 Вызывает Test.TestFalse(TEXT("Some DNA joints should be written by Evaluate"), Fixture.CollectMovedJoints(Output).IsEmpty())
621 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
622 Перебор — for (const FName& Expected : Fixture.ExpectedMorphCurveNames)
624   Вызывает Test.TestTrue(*FString::Printf(TEXT("Morph curve missing: %s"), *Expected.ToString()), Curves.Contains(Expected))
```

<a id="sym-320931"></a>

## FRigLogicAnimOp_CacheBones_ResolvesDNAFromAssetUserData::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 630 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_CacheBones_ResolvesDNAFromAssetUserData,"RigLogic.RigLogicUAF.CacheBones.ResolvesDNAFromAssetUserData",GTestFlags)bool FRigLogicAnimOp_CacheBones_ResolvesDNAFromAssetUserData::RunTest(const FString &)
```

AST · строки 630–634

```
632 Вызывает UE::UAF::Tests::RunCacheBonesResolutionTest(*this, /*bUseLegacyDNA=*/false)
633 Возвращает true
```

<a id="sym-320932"></a>

## FRigLogicAnimOp_CacheBones_ResolvesDNAFromLegacyAssetUserData::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 637 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_CacheBones_ResolvesDNAFromLegacyAssetUserData,"RigLogic.RigLogicUAF.CacheBones.ResolvesDNAFromLegacyAssetUserData",GTestFlags)bool FRigLogicAnimOp_CacheBones_ResolvesDNAFromLegacyAssetUserData::RunTest(const FString &)
```

AST · строки 637–641

```
639 Вызывает UE::UAF::Tests::RunCacheBonesResolutionTest(*this, /*bUseLegacyDNA=*/true)
640 Возвращает true
```

<a id="sym-320933"></a>

## FRigLogicAnimOp_Evaluate_WritesNoNaN::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 648 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Evaluate_WritesNoNaN,"RigLogic.RigLogicUAF.Evaluate.WritesNoNaN",GTestFlags)bool FRigLogicAnimOp_Evaluate_WritesNoNaN::RunTest(const FString &)
```

AST · строки 648–704

```
650 Объявляет — using namespace UE::UAF::Tests;
651 Объявляет — using namespace UE::UAF;
653 Объявляет — FAnimOpFixture Fixture;
654 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
656   Возвращает false
659 Объявляет — FRigLogicAnimOp Op;
660 Вызывает PushIdentityPose(*Fixture.Evaluator)
661 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
662 Вызывает SeedAllRawControlsZero(Input, Fixture)
663 Перебор — for (const FName& ControlName : Fixture.RawControlNames)
665   Вызывает SetRawControlCurve(Input, ControlName, 1.0e6f)
667 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
668 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
670 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Output.FindBoneTransforms();
671 Если (BoneTransforms != nullptr)
673   Объявляет — const int32 Num = BoneTransforms->Num();
674   Объявляет — const FBoneTransformAnimationAttribute* Data = BoneTransforms->GetData();
675   Объявляет — const FAttributeTypedSetPtr TypedSet = BoneTransforms->GetTypedSet();
676   Цикл — for (int32 i = 0; i < Num; ++i)
678     Если (Data[i].Value.ContainsNaN())
680       Объявляет — const FName BoneName = TypedSet.IsValid() ? TypedSet->GetName(FAttributeSetIndex(i)) : NAME_None;
681       Вызывает AddError(FString::Printf(TEXT("Bone transform contains NaN: %s"), *BoneName.ToString()))
682       Возвращает false
687 Объявляет — bool bCurveNaN = false;
688 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Output.FindFloatCurves();
689 Если (FloatCurves != nullptr)
691   Объявляет — const int32 Num = FloatCurves->Num();
692   Объявляет — const FFloatAnimationAttribute* Data = FloatCurves->GetData();
693   Цикл — for (int32 i = 0; i < Num; ++i)
695     Если (FMath::IsNaN(Data[i].Value))
697       Записывает в bCurveNaN значение true
698       Выходит из ближайшего цикла или switch — break;
702 Вызывает TestFalse(TEXT("No output curve should be NaN"), bCurveNaN)
703 Возвращает true
```

<a id="sym-320934"></a>

## FRigLogicAnimOp_Fixtures_AnimMapCurvesAtZero::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 760 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Fixtures_AnimMapCurvesAtZero,"RigLogic.RigLogicUAF.Fixtures.AnimMapCurvesAtZero",GTestFlags)bool FRigLogicAnimOp_Fixtures_AnimMapCurvesAtZero::RunTest(const FString &)
```

AST · строки 760–792

```
762 Объявляет — using namespace UE::UAF::Tests;
763 Объявляет — using namespace UE::UAF;
765 Объявляет — FAnimOpFixture Fixture;
766 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
768   Возвращает false
771 Объявляет — FRigLogicAnimOp Op;
772 Вызывает PushIdentityPose(*Fixture.Evaluator)
773 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
774 Вызывает SeedAllRawControlsZero(Input, Fixture)
776 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
777 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
779 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
780 Перебор — for (const TPair<const TCHAR*, float>& Expected : Fixtures::ExpectedAnimMapCurvesAtZero)
782   Объявляет — const FName Name(Expected.Key);
783   Объявляет — const float* ActualPtr = Curves.Find(Name);
784   Если (ActualPtr == nullptr)
786     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), Expected.Key))
787     Переходит к следующей итерации — continue;
789   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s value"), Expected.Key), *ActualPtr, Expected.Value, 1.e-4f)
791 Возвращает true
```

<a id="sym-320935"></a>

## FRigLogicAnimOp_Fixtures_BlendShapeCurvesAtZero::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 795 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Fixtures_BlendShapeCurvesAtZero,"RigLogic.RigLogicUAF.Fixtures.BlendShapeCurvesAtZero",GTestFlags)bool FRigLogicAnimOp_Fixtures_BlendShapeCurvesAtZero::RunTest(const FString &)
```

AST · строки 795–829

```
797 Объявляет — using namespace UE::UAF::Tests;
798 Объявляет — using namespace UE::UAF;
804 Объявляет — FAnimOpFixture Fixture;
805 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
807   Возвращает false
810 Объявляет — FRigLogicAnimOp Op;
811 Вызывает PushIdentityPose(*Fixture.Evaluator)
812 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
813 Вызывает SeedAllRawControlsZero(Input, Fixture)
814 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
815 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
817 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
818 Перебор — for (const FName& Name : Fixture.ExpectedMorphCurveNames)
820   Объявляет — const float* ActualPtr = Curves.Find(Name);
821   Если (ActualPtr == nullptr)
823     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), *Name.ToString()))
824     Переходит к следующей итерации — continue;
826   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s should be zero at zero input"), *Name.ToString()), *ActualPtr, 0.0f, 1.e-4f)
828 Возвращает true
```

<a id="sym-320936"></a>

## FRigLogicAnimOp_Fixtures_JointsAtZero::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 832 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Fixtures_JointsAtZero,"RigLogic.RigLogicUAF.Fixtures.JointsAtZero",GTestFlags)bool FRigLogicAnimOp_Fixtures_JointsAtZero::RunTest(const FString &)
```

AST · строки 832–864

```
834 Объявляет — using namespace UE::UAF::Tests;
835 Объявляет — using namespace UE::UAF;
846 Объявляет — FAnimOpFixture Fixture;
847 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
849   Возвращает false
852 Объявляет — FRigLogicAnimOp Op;
853 Вызывает PushIdentityPose(*Fixture.Evaluator)
854 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
855 Вызывает SeedAllRawControlsZero(Input, Fixture)
856 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
857 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
859 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtZero)
861   Вызывает AssertJoint(*this, Output, Fixture, Expected, TEXT("Zero"))
863 Возвращает true
```

<a id="sym-320937"></a>

## FRigLogicAnimOp_Fixtures_SingleControlAtRB1::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 950 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Fixtures_SingleControlAtRB1,"RigLogic.RigLogicUAF.Fixtures.SingleControlAtRB1",GTestFlags)bool FRigLogicAnimOp_Fixtures_SingleControlAtRB1::RunTest(const FString &)
```

AST · строки 950–1003

```
952 Объявляет — using namespace UE::UAF::Tests;
953 Объявляет — using namespace UE::UAF;
959 Объявляет — FAnimOpFixture Fixture;
960 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
962   Возвращает false
965 Объявляет — FRigLogicAnimOp Op;
966 Вызывает PushIdentityPose(*Fixture.Evaluator)
967 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
968 Вызывает SeedAllRawControlsZero(Input, Fixture)
969 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[1], 1.0f)
970 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
971 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
973 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtRB1)
975   Вызывает AssertJoint(*this, Output, Fixture, Expected, TEXT("RB1"))
978 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
979 Перебор — for (const TPair<const TCHAR*, float>& Expected : Fixtures::ExpectedMorphCurves_RB1)
981   Объявляет — const FName Name(Expected.Key);
982   Объявляет — const float* ActualPtr = Curves.Find(Name);
983   Если (ActualPtr == nullptr)
985     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), Expected.Key))
986     Переходит к следующей итерации — continue;
988   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s value at R.B=1"), Expected.Key), *ActualPtr, Expected.Value, 1.e-4f)
990 Перебор — for (const TPair<const TCHAR*, float>& Expected : Fixtures::ExpectedAnimMapCurves_RB1)
992   Объявляет — const FName Name(Expected.Key);
993   Объявляет — const float* ActualPtr = Curves.Find(Name);
994   Если (ActualPtr == nullptr)
996     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), Expected.Key))
997     Переходит к следующей итерации — continue;
999   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s value at R.B=1"), Expected.Key), *ActualPtr, Expected.Value, 1.e-4f)
1002 Возвращает true
```

<a id="sym-320938"></a>

## FRigLogicAnimOp_Fixtures_RawControlScalesLinearly::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1006 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Fixtures_RawControlScalesLinearly,"RigLogic.RigLogicUAF.Fixtures.RawControlScalesLinearly",GTestFlags)bool FRigLogicAnimOp_Fixtures_RawControlScalesLinearly::RunTest(const FString &)
```

AST · строки 1006–1052

```
1008 Объявляет — using namespace UE::UAF::Tests;
1009 Объявляет — using namespace UE::UAF;
1014 Объявляет — FAnimOpFixture Fixture;
1015 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1017   Возвращает false
1020 Объявляет — FRigLogicAnimOp Op;
1022 Вызывает PushIdentityPose(*Fixture.Evaluator)
1023 Объявляет — FPoseValueBundle& NeutralIn = TopBundle(*Fixture.Evaluator);
1024 Вызывает SeedAllRawControlsZero(NeutralIn, Fixture)
1025 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1026 Объявляет — const FTransform Neutral = (*TopBundle(*Fixture.Evaluator).FindBoneTransforms())[Fixture.DNAJointToSetIndex[0]].Value;
1028 Вызывает PushIdentityPose(*Fixture.Evaluator)
1029 Объявляет — FPoseValueBundle& HalfIn = TopBundle(*Fixture.Evaluator);
1030 Вызывает SeedAllRawControlsZero(HalfIn, Fixture)
1031 Вызывает SetRawControlCurve(HalfIn, Fixture.RawControlNames[1], 0.5f)
1032 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1033 Объявляет — const FTransform Half = (*TopBundle(*Fixture.Evaluator).FindBoneTransforms())[Fixture.DNAJointToSetIndex[0]].Value;
1035 Вызывает PushIdentityPose(*Fixture.Evaluator)
1036 Объявляет — FPoseValueBundle& FullIn = TopBundle(*Fixture.Evaluator);
1037 Вызывает SeedAllRawControlsZero(FullIn, Fixture)
1038 Вызывает SetRawControlCurve(FullIn, Fixture.RawControlNames[1], 1.0f)
1039 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1040 Объявляет — const FTransform Full = (*TopBundle(*Fixture.Evaluator).FindBoneTransforms())[Fixture.DNAJointToSetIndex[0]].Value;
1042 Объявляет — const FVector NeutralT = Neutral.GetTranslation();
1043 Объявляет — const FVector HalfDelta = Half.GetTranslation() - NeutralT;
1044 Объявляет — const FVector FullDelta = Full.GetTranslation() - NeutralT;
1046 Вызывает TestEqual(TEXT("Joint 0 dTx scales linearly"), static_cast<float>(HalfDelta.X) * 2.0f, static_cast<float>(FullDelta.X), 1.e-3f)
1047 Вызывает TestEqual(TEXT("Joint 0 dTy scales linearly"), static_cast<float>(HalfDelta.Y) * 2.0f, static_cast<float>(FullDelta.Y), 1.e-3f)
1048 Вызывает TestEqual(TEXT("Joint 0 dTz scales linearly"), static_cast<float>(HalfDelta.Z) * 2.0f, static_cast<float>(FullDelta.Z), 1.e-3f)
1050 Вызывает TestEqual(TEXT("Joint 0 dTz at R.B=1 equals expected value 0.05f"), static_cast<float>(FullDelta.Z), 0.05f, 1.e-3f)
1051 Возвращает true
```

<a id="sym-320939"></a>

## FRigLogicAnimOp_Fixtures_MultiControlPSDActivation::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1163 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Fixtures_MultiControlPSDActivation,"RigLogic.RigLogicUAF.Fixtures.MultiControlPSDActivation",GTestFlags)bool FRigLogicAnimOp_Fixtures_MultiControlPSDActivation::RunTest(const FString &)
```

AST · строки 1163–1215

```
1165 Объявляет — using namespace UE::UAF::Tests;
1166 Объявляет — using namespace UE::UAF;
1169 Объявляет — FAnimOpFixture Fixture;
1170 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1172   Возвращает false
1175 Объявляет — FRigLogicAnimOp Op;
1176 Вызывает PushIdentityPose(*Fixture.Evaluator)
1177 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
1178 Вызывает SeedAllRawControlsZero(Input, Fixture)
1179 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[0], 1.0f)
1180 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[3], 1.0f)
1181 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[6], 1.0f)
1182 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1183 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
1186 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtRABDG1)
1188   Вызывает AssertJoint(*this, Output, Fixture, Expected, TEXT("RABDG1"))
1192 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1193 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedMorphCurves_RABDG1)
1195   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
1196   Если (Actual == nullptr)
1198     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), E.Key))
1199     Переходит к следующей итерации — continue;
1201   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s"), E.Key), *Actual, E.Value, 1.e-4f)
1203 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedAnimMapCurves_RABDG1)
1205   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
1206   Если (Actual == nullptr)
1208     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), E.Key))
1209     Переходит к следующей итерации — continue;
1211   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s"), E.Key), *Actual, E.Value, 1.e-4f)
1214 Возвращает true
```

<a id="sym-320940"></a>

## FRigLogicAnimOp_Fixtures_ConditionalAtNonZeroInput::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Fixtures_ConditionalAtNonZeroInput,"RigLogic.RigLogicUAF.Fixtures.ConditionalAtNonZeroInput",GTestFlags)bool FRigLogicAnimOp_Fixtures_ConditionalAtNonZeroInput::RunTest(const FString &)
```

AST · строки 1230–1258

```
1232 Объявляет — using namespace UE::UAF::Tests;
1233 Объявляет — using namespace UE::UAF;
1235 Объявляет — FAnimOpFixture Fixture;
1236 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1238   Возвращает false
1241 Объявляет — FRigLogicAnimOp Op;
1242 Вызывает PushIdentityPose(*Fixture.Evaluator)
1243 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
1244 Вызывает SeedAllRawControlsZero(Input, Fixture)
1245 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[1], 0.5f)
1246 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1247 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
1249 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1250 Объявляет — const float* AB = Curves.Find(FName(TEXT("A_B")));
1251 Если (AB == nullptr)
1253   Вызывает AddError(TEXT("A_B animated-map curve missing"))
1254   Возвращает false
1256 Вызывает TestEqual(TEXT("A_B at R.B=0.5 hits conditional in active region (slope*0.5 + cut = 0.95)"), *AB, 0.95f, 1.e-4f)
1257 Возвращает true
```

<a id="sym-320941"></a>

## UE::UAF::Tests::OverrideRigLogicConfig

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1274 · function

```
void UE::UAF::Tests::OverrideRigLogicConfig(UDNA * DNA,TFunctionRef<void (FRigLogicConfiguration &)> Mutator)
```

AST · строки 1274–1280

```
1276 Вызывает Mutator(DNA->RigLogicConfiguration)
1277 Объявляет — FProperty* Prop = FindFProperty<FProperty>(UDNA::StaticClass(), GET_MEMBER_NAME_CHECKED(UDNA, RigLogicConfiguration));
1278 Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ValueSet);
1279 Вызывает DNA->PostEditChangeProperty(Event)
```

<a id="sym-320942"></a>

## FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1284 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints,"RigLogic.RigLogicUAF.Config.LoadJointsFalseSkipsJoints",GTestFlags)bool FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest(const FString &)
```

AST · строки 1284–1373

```
1286 Объявляет — using namespace UE::UAF::Tests;
1287 Объявляет — using namespace UE::UAF;
1297 Объявляет — auto EvaluateWith = [this](TFunctionRef<void(FRigLogicConfiguration&)> ConfigMutator) -> TTuple<bool, TArray<FTransform>, TMap<FName, float>> { FAnimOpFixture Fixture; if (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false)) { return {}; } if (!Fixture.DNA.IsValid()) { return {}; } OverrideRigLogicConfig(Fixture.DNA.Get(), ConfigMutator); FRigLogicAnimOp Op; PushIdentityPose(*Fixture.Evaluator); FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator); SeedAllRawControlsZero(Input, Fixture); SetRawControlCurve(Input, Fixture.RawControlNames[0], 1.0f); SetRawControlCurve(Input, Fixture.RawControlNames[3], 1.0f); SetRawControlCurve(Input, Fixture.RawControlNames[6], 1.0f); Op.EvaluateValues(*Fixture.Evaluator); const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator); TArray<FTransform> JointTransforms; // Snapshot the variable joints' transforms (in DNA-joint-index order). static const uint16 VariableJoints[] = { 0, 2, 4, 5, 6, 7 }; for (const uint16 J : VariableJoints) { const FAttributeSetIndex SetIndex = Fixture.DNAJointToSetIndex[J]; if (!SetIndex.IsValid()) { JointTransforms.Add(FTransform::Identity); continue; } JointTransforms.Add((*Output.FindBoneTransforms())[SetIndex].Value); } return MakeTuple(true, JointTransforms, SnapshotCurves(Output)); };
1338 Объявляет — auto Default = EvaluateWith([](FRigLogicConfiguration&) { /* leave defaults */ });
1339 Объявляет — auto NoJoints = EvaluateWith([](FRigLogicConfiguration& Cfg) { Cfg.LoadJoints = false; });
1343 Если (!Default.Get<0>() || !NoJoints.Get<0>())
1345   Вызывает AddError(TEXT("Fixture setup failed"))
1346   Возвращает false
1349 Объявляет — const TArray<FTransform>& DefaultJoints = Default.Get<1>();
1350 Объявляет — const TArray<FTransform>& NoJointsJoints = NoJoints.Get<1>();
1353 Объявляет — bool bAnyDiffer = false;
1354 Цикл — for (int32 i = 0; i < DefaultJoints.Num(); ++i)
1356   Если (!DefaultJoints[i].Equals(NoJointsJoints[i], 1.e-3f))
1358     Записывает в bAnyDiffer значение true
1359     Выходит из ближайшего цикла или switch — break;
1362 Вызывает TestTrue(TEXT("Variable joint transforms must differ between LoadJoints=true and LoadJoints=false"), bAnyDiffer)
1365 Цикл — for (int32 i = 0; i < NoJointsJoints.Num(); ++i)
1367   Вызывает TestTrue(*FString::Printf(TEXT("Variable joint #%d should equal input pose with LoadJoints=false"), i), NoJointsJoints[i].Equals(FTransform::Identity, 1.e-3f))
1371 Вызывает TestTrue(TEXT("Morph curves should still be emitted with LoadJoints=false"), NoJoints.Get<2>().Contains(FName(TEXT("MA__BA"))))
1372 Возвращает true
```

<a id="sym-320943"></a>

## FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest::__anon2a5bf2b90302

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1299 · function

```
TTuple<bool,TArray<FTransform>,TMap<FName,float>> FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest::__anon2a5bf2b90302(TFunctionRef<void(FRigLogicConfiguration&)> ConfigMutator)
```

Лямбда AST · строки 1299–1336

```
1297 Захват лямбды — [this]
1300 Объявляет — FAnimOpFixture Fixture;
1301 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1303   Возвращает {}
1305 Если (!Fixture.DNA.IsValid())
1307   Возвращает {}
1310 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), ConfigMutator)
1312 Объявляет — FRigLogicAnimOp Op;
1313 Вызывает PushIdentityPose(*Fixture.Evaluator)
1314 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
1315 Вызывает SeedAllRawControlsZero(Input, Fixture)
1316 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[0], 1.0f)
1317 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[3], 1.0f)
1318 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[6], 1.0f)
1319 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1320 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
1322 Объявляет — TArray<FTransform> JointTransforms;
1324 Объявляет — static const uint16 VariableJoints[] = { 0, 2, 4, 5, 6, 7 };
1325 Перебор — for (const uint16 J : VariableJoints)
1327   Объявляет — const FAttributeSetIndex SetIndex = Fixture.DNAJointToSetIndex[J];
1328   Если (!SetIndex.IsValid())
1330     Вызывает JointTransforms.Add(FTransform::Identity)
1331     Переходит к следующей итерации — continue;
1333   Вызывает JointTransforms.Add((*Output.FindBoneTransforms())[SetIndex].Value)
1335 Возвращает MakeTuple(true, JointTransforms, SnapshotCurves(Output))
```

<a id="sym-320944"></a>

## FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest::__anon2a5bf2b90402

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1338 · function

```
FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest::__anon2a5bf2b90402(FRigLogicConfiguration&)
```

Лямбда AST · строки 1338–1338

```
1338 Захват лямбды — []
1338 Пустое тело функции.
```

<a id="sym-320945"></a>

## FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest::__anon2a5bf2b90502

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1340 · function

```
FRigLogicAnimOp_Config_LoadJointsFalseSkipsJoints::RunTest::__anon2a5bf2b90502(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1340–1342

```
1339 Захват лямбды — []
1341 Записывает в Cfg.LoadJoints значение false
```

<a id="sym-320946"></a>

## FRigLogicAnimOp_Config_LoadBlendShapesFalseSkipsMorphs::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1376 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Config_LoadBlendShapesFalseSkipsMorphs,"RigLogic.RigLogicUAF.Config.LoadBlendShapesFalseSkipsMorphs",GTestFlags)bool FRigLogicAnimOp_Config_LoadBlendShapesFalseSkipsMorphs::RunTest(const FString &)
```

AST · строки 1376–1415

```
1378 Объявляет — using namespace UE::UAF::Tests;
1379 Объявляет — using namespace UE::UAF;
1381 Объявляет — FAnimOpFixture Fixture;
1382 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1384   Возвращает false
1387 Если (!Fixture.DNA.IsValid())
1389   Вызывает AddError(TEXT("UDNA path required for this test"))
1390   Возвращает false
1393 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), [](FRigLogicConfiguration& Cfg) { Cfg.LoadBlendShapes = false; })
1398 Объявляет — FRigLogicAnimOp Op;
1399 Вызывает PushIdentityPose(*Fixture.Evaluator)
1400 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
1401 Вызывает SeedAllRawControlsZero(Input, Fixture)
1402 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[0], 1.0f)
1403 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1404 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
1406 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1407 Перебор — for (const FName& MorphName : Fixture.ExpectedMorphCurveNames)
1409   Объявляет — const float* Value = Curves.Find(MorphName);
1412   Вызывает TestFalse(*FString::Printf(TEXT("Morph curve %s should NOT be written with LoadBlendShapes=false"), *MorphName.ToString()), Value != nullptr && !FMath::IsNearlyZero(*Value, 1.e-4f))
1414 Возвращает true
```

<a id="sym-320947"></a>

## FRigLogicAnimOp_Config_LoadBlendShapesFalseSkipsMorphs::RunTest::__anon2a5bf2b90602

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1394 · function

```
FRigLogicAnimOp_Config_LoadBlendShapesFalseSkipsMorphs::RunTest::__anon2a5bf2b90602(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1394–1396

```
1393 Захват лямбды — []
1395 Записывает в Cfg.LoadBlendShapes значение false
```

<a id="sym-320948"></a>

## FRigLogicAnimOp_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1418 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_Config_LoadAnimatedMapsFalseSkipsAnimMaps,"RigLogic.RigLogicUAF.Config.LoadAnimatedMapsFalseSkipsAnimMaps",GTestFlags)bool FRigLogicAnimOp_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest(const FString &)
```

AST · строки 1418–1454

```
1420 Объявляет — using namespace UE::UAF::Tests;
1421 Объявляет — using namespace UE::UAF;
1423 Объявляет — FAnimOpFixture Fixture;
1424 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1426   Возвращает false
1429 Если (!Fixture.DNA.IsValid())
1431   Вызывает AddError(TEXT("UDNA path required for this test"))
1432   Возвращает false
1435 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), [](FRigLogicConfiguration& Cfg) { Cfg.LoadAnimatedMaps = false; })
1440 Объявляет — FRigLogicAnimOp Op;
1441 Вызывает PushIdentityPose(*Fixture.Evaluator)
1442 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
1443 Вызывает SeedAllRawControlsZero(Input, Fixture)
1444 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1445 Объявляет — const FPoseValueBundle& Output = TopBundle(*Fixture.Evaluator);
1447 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1448 Перебор — for (const FName& AnimMapName : Fixture.ExpectedAnimMapCurveNames)
1450   Объявляет — const float* Value = Curves.Find(AnimMapName);
1451   Вызывает TestFalse(*FString::Printf(TEXT("Animated-map curve %s should NOT be written with LoadAnimatedMaps=false"), *AnimMapName.ToString()), Value != nullptr && !FMath::IsNearlyZero(*Value, 1.e-4f))
1453 Возвращает true
```

<a id="sym-320949"></a>

## FRigLogicAnimOp_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest::__anon2a5bf2b90702

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1436 · function

```
FRigLogicAnimOp_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest::__anon2a5bf2b90702(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1436–1438

```
1435 Захват лямбды — []
1437 Записывает в Cfg.LoadAnimatedMaps значение false
```

<a id="sym-320950"></a>

## FRigLogicAnimOp_NoInputClamping::RunTest

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1470 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigLogicAnimOp_NoInputClamping,"RigLogic.RigLogicUAF.NoInputClamping",GTestFlags)bool FRigLogicAnimOp_NoInputClamping::RunTest(const FString &)
```

AST · строки 1470–1502

```
1472 Объявляет — using namespace UE::UAF::Tests;
1473 Объявляет — using namespace UE::UAF;
1475 Объявляет — FAnimOpFixture Fixture;
1476 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1478   Возвращает false
1484 Объявляет — auto MaBb = [&](float ControlValue) -> float { FRigLogicAnimOp Op; PushIdentityPose(*Fixture.Evaluator); FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator); SeedAllRawControlsZero(Input, Fixture); SetRawControlCurve(Input, Fixture.RawControlNames[1], ControlValue); Op.EvaluateValues(*Fixture.Evaluator); const TMap<FName, float> Curves = SnapshotCurves(TopBundle(*Fixture.Evaluator)); const float* Ptr = Curves.Find(FName(TEXT("MA__BB"))); return Ptr ? *Ptr : 0.0f; };
1497 Вызывает TestEqual(TEXT("R.B=1.0 should pass through to MA__BB unchanged"), MaBb(1.0f), 1.0f, 1.e-4f)
1498 Вызывает TestEqual(TEXT("R.B=2.0 should pass through to MA__BB without clamping"), MaBb(2.0f), 2.0f, 1.e-4f)
1499 Вызывает TestEqual(TEXT("R.B=0 should produce zero on MA__BB"), MaBb(0.0f), 0.0f, 1.e-4f)
1500 Вызывает TestEqual(TEXT("R.B=-0.5 should pass through to MA__BB without clamping"), MaBb(-0.5f), -0.5f, 1.e-4f)
1501 Возвращает true
```

<a id="sym-320951"></a>

## FRigLogicAnimOp_NoInputClamping::RunTest::__anon2a5bf2b90802

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Private/Tests/RigLogicAnimOp_Test.cpp, строка 1485 · function

```
float FRigLogicAnimOp_NoInputClamping::RunTest::__anon2a5bf2b90802(float ControlValue)
```

Лямбда AST · строки 1485–1495

```
1484 Захват лямбды — [&]
1486 Объявляет — FRigLogicAnimOp Op;
1487 Вызывает PushIdentityPose(*Fixture.Evaluator)
1488 Объявляет — FPoseValueBundle& Input = TopBundle(*Fixture.Evaluator);
1489 Вызывает SeedAllRawControlsZero(Input, Fixture)
1490 Вызывает SetRawControlCurve(Input, Fixture.RawControlNames[1], ControlValue)
1491 Вызывает Op.EvaluateValues(*Fixture.Evaluator)
1492 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(TopBundle(*Fixture.Evaluator));
1493 Объявляет — const float* Ptr = Curves.Find(FName(TEXT("MA__BB")));
1494 Возвращает Ptr ? *Ptr : 0.0f
```

<a id="sym-320952"></a>

## UE::UAF::FRigLogicInstanceData::Init

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicInstanceData.h, строка 48 · prototype

```
void UE::UAF::FRigLogicInstanceData::Init(const UE::UAF::FReferencePose * ReferencePose)
```

[Разбор связанной реализации](symbols-0321.md#sym-320883)

<a id="sym-320953"></a>

## UE::UAF::FRigLogicInstanceData::InitBoneIndexMapping

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicInstanceData.h, строка 51 · prototype

```
void UE::UAF::FRigLogicInstanceData::InitBoneIndexMapping(const UE::UAF::FReferencePose * ReferencePose)
```

[Разбор связанной реализации](symbols-0321.md#sym-320884)

<a id="sym-320954"></a>

## UE::UAF::FRigLogicInstanceData::InitSparseAndDenseDriverJointMapping

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicInstanceData.h, строка 52 · prototype

```
void UE::UAF::FRigLogicInstanceData::InitSparseAndDenseDriverJointMapping(const UE::UAF::FReferencePose * ReferencePose)
```

[Разбор связанной реализации](symbols-0321.md#sym-320885)

<a id="sym-320955"></a>

## UE::UAF::FRigLogicInstanceDataPool::RequestData

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicInstanceDataPool.h, строка 16 · prototype

```
TSharedPtr<FRigLogicInstanceData> UE::UAF::FRigLogicInstanceDataPool::RequestData(const UE::UAF::FReferencePose * InReferencePose)
```

[Разбор связанной реализации](symbols-0321.md#sym-320886)

<a id="sym-320956"></a>

## UE::UAF::FRigLogicInstanceDataPool::FreeData

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicInstanceDataPool.h, строка 17 · prototype

```
void UE::UAF::FRigLogicInstanceDataPool::FreeData(TWeakObjectPtr<const USkeletalMesh> SkeletalMesh,TSharedPtr<FRigLogicInstanceData> InData)
```

[Разбор связанной реализации](symbols-0321.md#sym-320887)

<a id="sym-320957"></a>

## UE::UAF::FRigLogicInstanceDataPool::GarbageCollect

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicInstanceDataPool.h, строка 19 · prototype

```
void UE::UAF::FRigLogicInstanceDataPool::GarbageCollect()
```

[Разбор связанной реализации](symbols-0321.md#sym-320888)

<a id="sym-320958"></a>

## UE::UAF::FRigLogicInstanceDataPool::Log

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicInstanceDataPool.h, строка 20 · prototype

```
void UE::UAF::FRigLogicInstanceDataPool::Log()
```

[Разбор связанной реализации](symbols-0321.md#sym-320889)

<a id="sym-320959"></a>

## FUAFRigLogicTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTask.h, строка 28 · prototype

```
FUAFRigLogicTask::DECLARE_ANIM_EVALUATION_TASK(FUAFRigLogicTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-320960"></a>

## FUAFRigLogicTask::Execute

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTask.h, строка 33 · prototype

```
void FUAFRigLogicTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320892)

Комментарий исходника

```
Task entry point
```

<a id="sym-320961"></a>

## FUAFRigLogicTask::UpdateControlCurves

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTask.h, строка 38 · prototype

```
void FUAFRigLogicTask::UpdateControlCurves(FRigInstance * InRigInstance,const FBlendedCurve & Curves,const FCachedIndexedCurve & ControlAttributeCurves,const FCachedIndexedCurve & MLMaskCurves,const TArrayView<const float> NeutralJointValues,const TArrayView<const UE::UAF::FPoseBoneControlAttributeMapping> SparseDriverJointsToControlAttributesMap,const TArrayView<const UE::UAF::FPoseBoneControlAttributeMapping> DenseDriverJointsToControlAttributesMap,const UE::UAF::FLODPoseStack & InputPose) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320893)

<a id="sym-320962"></a>

## FUAFRigLogicTask::UpdateJoints

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTask.h, строка 47 · prototype

```
void FUAFRigLogicTask::UpdateJoints(const TArrayView<const UE::UAF::FRigLogicBoneMapping> RigLogicIndexToMeshIndexMapping,const TArrayView<const uint16> VariableJointIndices,const TArrayView<const float> NeutralJointValues,const TArrayView<const float> DeltaJointValues,UE::UAF::FLODPoseStack & OutputPose)
```

[Разбор связанной реализации](symbols-0321.md#sym-320897)

<a id="sym-320963"></a>

## FUAFRigLogicTask::UpdateBlendShapeCurves

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTask.h, строка 53 · prototype

```
void FUAFRigLogicTask::UpdateBlendShapeCurves(const FCachedIndexedCurve & MorphTargetCurves,const TArrayView<const float> BlendShapeValues,FBlendedCurve & OutputCurves)
```

[Разбор связанной реализации](symbols-0321.md#sym-320898)

<a id="sym-320964"></a>

## FUAFRigLogicTask::UpdateAnimMapCurves

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTask.h, строка 54 · prototype

```
void FUAFRigLogicTask::UpdateAnimMapCurves(const FCachedIndexedCurve & MaskMultiplierCurves,const TArrayView<const float> AnimMapOutputs,FBlendedCurve & OutputCurves)
```

[Разбор связанной реализации](symbols-0321.md#sym-320900)

<a id="sym-320965"></a>

## UE::UAF::FRigLogicTrait::PostEvaluate

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTrait.h, строка 64 · prototype

```
void UE::UAF::FRigLogicTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320903)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-320966"></a>

## UE::UAF::FRigLogicTrait::OnBecomeRelevant

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTrait.h, строка 68 · prototype

```
void UE::UAF::FRigLogicTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

Комментарий исходника

```
IUpdate impl
Called before the first update when a trait stack becomes relevant
```

<a id="sym-320967"></a>

## UE::UAF::FRigLogicTrait::QueueChildrenForTraversal

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTrait.h, строка 71 · prototype

```
void UE::UAF::FRigLogicTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320904)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-320968"></a>

## UE::UAF::FRigLogicTrait::GetNumChildren

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTrait.h, строка 74 · prototype

```
uint32 UE::UAF::FRigLogicTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320905)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-320969"></a>

## UE::UAF::FRigLogicTrait::GetChildren

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicTrait.h, строка 75 · prototype

```
void UE::UAF::FRigLogicTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0321.md#sym-320906)

<a id="sym-320970"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicUAF.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogicUAF,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-320971"></a>

## UE::UAF::FRigLogicModule::StartupModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicUAF.h, строка 16 · prototype

```
void UE::UAF::FRigLogicModule::StartupModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320908)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-320972"></a>

## UE::UAF::FRigLogicModule::ShutdownModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/Public/RigLogicUAF.h, строка 17 · prototype

```
void UE::UAF::FRigLogicModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320909)

<a id="sym-320973"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Private/RigLogicUAFUncookedOnly.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogicUAFUncookedOnly)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-320974"></a>

## UE::UAF::FRigLogicModuleUncookedOnly::StartupModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Private/RigLogicUAFUncookedOnly.cpp, строка 14 · function

```
void UE::UAF::FRigLogicModuleUncookedOnly::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-320975"></a>

## UE::UAF::FRigLogicModuleUncookedOnly::ShutdownModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Private/RigLogicUAFUncookedOnly.cpp, строка 18 · function

```
void UE::UAF::FRigLogicModuleUncookedOnly::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-320976"></a>

## UE::UAF::FRigLogicModuleUncookedOnly::GetIcon

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Private/RigLogicUAFUncookedOnly.cpp, строка 22 · function

```
const FSlateBrush & UE::UAF::FRigLogicModuleUncookedOnly::GetIcon()
```

Границы Ctags · строки 22–42

```
24 Объявляет — static TSharedPtr<FSlateStyleSet> StyleSet = nullptr;
25 Объявляет — static const FSlateBrush* RegisteredBrush = nullptr;
27 Если (!StyleSet.IsValid())
29   Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("RigLogicStyleUAF"))
31   Объявляет — const FString PluginPath = IPluginManager::Get().FindPlugin("RigLogicUAF")->GetBaseDir();
32   Вызывает StyleSet->SetContentRoot(PluginPath / TEXT("Resources"))
34   Объявляет — const FName BrushName = "RigLogicUAF_Icon";
35   Вызывает StyleSet->Set(BrushName, new FSlateImageBrush(StyleSet->RootToContentDir(TEXT("Icon128"), TEXT(".png")), FVector2D(16, 16)))
37   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet)
38   Записывает в RegisteredBrush значение StyleSet->GetBrush(BrushName)
41 Возвращает *RegisteredBrush
```

<a id="sym-320977"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Public/RigLogicUAFUncookedOnly.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogicUAFUncookedOnly,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-320978"></a>

## UE::UAF::FRigLogicModuleUncookedOnly::StartupModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Public/RigLogicUAFUncookedOnly.h, строка 16 · prototype

```
void UE::UAF::FRigLogicModuleUncookedOnly::StartupModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320974)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-320979"></a>

## UE::UAF::FRigLogicModuleUncookedOnly::ShutdownModule

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Public/RigLogicUAFUncookedOnly.h, строка 17 · prototype

```
void UE::UAF::FRigLogicModuleUncookedOnly::ShutdownModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320975)

<a id="sym-320980"></a>

## UE::UAF::FRigLogicModuleUncookedOnly::GetIcon

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Public/RigLogicUAFUncookedOnly.h, строка 19 · prototype

```
const FSlateBrush & UE::UAF::FRigLogicModuleUncookedOnly::GetIcon()
```

[Разбор связанной реализации](symbols-0321.md#sym-320976)

<a id="sym-320981"></a>

## UUAFGraphNodeTemplate_RigLogic::UUAFGraphNodeTemplate_RigLogic

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/Public/UAFGraphNodeTemplate_RigLogic.h, строка 20 · function

```
UUAFGraphNodeTemplate_RigLogic::UUAFGraphNodeTemplate_RigLogic()
```

AST · строки 20–50

```
22 Записывает в Title значение LOCTEXT("RigLogicUAFTitle", "RigLogic")
23 Записывает в TooltipText значение LOCTEXT("RigLogicUAFTooltip", "RigLogic\n" "Performs facial animation and drives body correctives where applicable.\n" "Input: Input Pose\n" "Output: Overwritten joint transforms, and curves to drive blend shapes and animated maps.")
27 Записывает в Category значение LOCTEXT("RigLogicUAFCategory", "UAF")
28 Записывает в MenuDescription значение LOCTEXT("RigLogicUAFMenuDesc", "RigLogic")
29 Записывает в Color значение FLinearColor(FColor(38, 187, 255))
30 Записывает в Icon значение UE::UAF::FRigLogicModuleUncookedOnly::GetIcon()
32 Объявляет — FPassthroughBlendTraitSharedData PassthroughData;
33 Записывает в PassthroughData.AlphaInputType значение EAnimAlphaInputType::Bool
35 Записывает в Traits значение { TInstancedStruct<FUAFRigLogicTraitSharedData>::Make(), TInstancedStruct<FPassthroughBlendTraitSharedData>::Make(PassthroughData) }
40 Вызывает SetCategoryForPinsInLayout( { GET_PIN_PATH_STRING_CHECKED(FUAFRigLogicTraitSharedData, Input), GET_PIN_PATH_STRING_CHECKED(FPassthroughBlendTraitSharedData, bAlphaBoolEnabled) }, TEXT("Default"), NodeLayout, true)
48 Вызывает SetDisplayNameForPinInLayout(GET_PIN_PATH_STRING_CHECKED(FUAFRigLogicTraitSharedData, Input), TEXT("Input"), NodeLayout)
49 Вызывает SetDisplayNameForPinInLayout(GET_PIN_PATH_STRING_CHECKED(FPassthroughBlendTraitSharedData, bAlphaBoolEnabled), TEXT("Enabled"), NodeLayout)
```

<a id="sym-320982"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogRuntimeTelemetry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-320983"></a>

## FRuntimeTelemetry::Get

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 12 · function

```
FRuntimeTelemetry & FRuntimeTelemetry::Get()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FRuntimeTelemetry RuntimeTelemetryInstance;
15 Возвращает RuntimeTelemetryInstance
```

<a id="sym-320984"></a>

## FRuntimeTelemetry::RecordEvent_IoStoreOnDemand

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 18 · function

```
void FRuntimeTelemetry::RecordEvent_IoStoreOnDemand(const FString & Context,TArray<FAnalyticsEventAttribute> Attributes)
```

AST · строки 18–41

```
20 Если (FStudioTelemetry::Get().IsSessionRunning())
22   Если (UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore())
25     Если (IoStore->IsOnDemandStreamingEnabled())
27       Объявляет — const int SchemaVersion = 1;
29       Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
31       Вызывает IoStore->ReportAnalytics(EventAttributes)
33       Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
34       Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
36       Вызывает FStudioTelemetry::Get().RecordEvent("Core.IoStoreOnDemand", EventAttributes)
37       Вызывает FStudioTelemetry::Get().FlushEvents()
```

<a id="sym-320985"></a>

## FRuntimeTelemetry::RecordEvent_MemoryLLM

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 44 · function

```
void FRuntimeTelemetry::RecordEvent_MemoryLLM(const FString & Context,TArray<FAnalyticsEventAttribute> Attributes)
```

AST · строки 44–83

```
46 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
47   Если (FStudioTelemetry::Get().IsSessionRunning())
49     Объявляет — auto RecordLLMMemoryEvent = [&Attributes](const FString& Context, const FString& TagSet, TMap<FName, uint64>& LLMTrackedMemoryMap) { for (TMap<FName, uint64>::TConstIterator It(LLMTrackedMemoryMap); It; ++It) { const int SchemaVersion = 2; TArray<FAnalyticsEventAttribute> EventAttributes = Attributes; EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion); EventAttributes.Emplace(TEXT("Context"), Context); EventAttributes.Emplace(TEXT("TagSet"), TagSet); EventAttributes.Emplace(TEXT("Name"), It->Key); EventAttributes.Emplace(TEXT("Size"), It->Value); FStudioTelemetry::Get().RecordEvent("Core.Memory.LLM", EventAttributes); } };
68     Объявляет — TMap<FName, uint64> LLMTrackedNoneMemory;
69     Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmount(LLMTrackedNoneMemory, ELLMTracker::Default, ELLMTagSet::None)
70     Вызывает RecordLLMMemoryEvent(Context, TEXT("None"), LLMTrackedNoneMemory)
73     Объявляет — TMap<FName, uint64> LLMTrackedAssetClassesMemory;
74     Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmount(LLMTrackedAssetClassesMemory, ELLMTracker::Default, ELLMTagSet::AssetClasses)
75     Вызывает RecordLLMMemoryEvent(Context, TEXT("AssetClasses"), LLMTrackedAssetClassesMemory)
78     Объявляет — TMap<FName, uint64> LLMTrackedAssetMemory;
79     Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmount(LLMTrackedAssetMemory, ELLMTracker::Default, ELLMTagSet::Assets)
80     Вызывает RecordLLMMemoryEvent(Context, TEXT("Assets"), LLMTrackedAssetMemory)
```

<a id="sym-320986"></a>

## FRuntimeTelemetry::RecordEvent_MemoryLLM::__anon668d353b0102

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 50 · function

```
FRuntimeTelemetry::RecordEvent_MemoryLLM::__anon668d353b0102(const FString& Context, const FString& TagSet, TMap<FName, uint64>& LLMTrackedMemoryMap)
```

Лямбда AST · строки 50–65

```
49 Захват лямбды — [&Attributes]
51 Цикл — for (TMap<FName, uint64>::TConstIterator It(LLMTrackedMemoryMap); It; ++It)
53   Объявляет — const int SchemaVersion = 2;
55   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
57   Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
58   Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
59   Вызывает EventAttributes.Emplace(TEXT("TagSet"), TagSet)
60   Вызывает EventAttributes.Emplace(TEXT("Name"), It->Key)
61   Вызывает EventAttributes.Emplace(TEXT("Size"), It->Value)
63   Вызывает FStudioTelemetry::Get().RecordEvent("Core.Memory.LLM", EventAttributes)
```

<a id="sym-320987"></a>

## FRuntimeTelemetry::StartSession

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 84 · function

```
void FRuntimeTelemetry::StartSession()
```

AST · строки 84–95

```
87 Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([this]() { UE_LOGF(LogRuntimeTelemetry, Log, "Recording EnginePreExit events"); RecordEvent_IoStoreOnDemand(TEXT("EnginePreExit")); RecordEvent_MemoryLLM(TEXT("EnginePreExit")); } )
```

<a id="sym-320988"></a>

## FRuntimeTelemetry::StartSession::__anon668d353b0202

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 88 · function

```
FRuntimeTelemetry::StartSession::__anon668d353b0202()
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — [this]
89 Вызывает UE_LOGF(LogRuntimeTelemetry, Log, "Recording EnginePreExit events")
91 Вызывает RecordEvent_IoStoreOnDemand(TEXT("EnginePreExit"))
92 Вызывает RecordEvent_MemoryLLM(TEXT("EnginePreExit"))
```

<a id="sym-320989"></a>

## FRuntimeTelemetry::EndSession

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetry.cpp, строка 97 · function

```
void FRuntimeTelemetry::EndSession()
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-320990"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetryModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FRuntimeTelemetryModule,RuntimeTelemetry)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-320991"></a>

## FRuntimeTelemetryModule::StartupModule

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetryModule.cpp, строка 10 · function

```
void FRuntimeTelemetryModule::StartupModule()
```

AST · строки 10–16

```
12 Ветка препроцессора — #if !UE_BUILD_SHIPPING
13   Вызывает FStudioTelemetry::Get().StartSession()
14   Вызывает FRuntimeTelemetry::Get().StartSession()
```

<a id="sym-320992"></a>

## FRuntimeTelemetryModule::ShutdownModule

Plugins/Experimental/RuntimeTelemetry/Source/Private/RuntimeTelemetryModule.cpp, строка 18 · function

```
void FRuntimeTelemetryModule::ShutdownModule()
```

AST · строки 18–24

```
20 Ветка препроцессора — #if !UE_BUILD_SHIPPING
21   Вызывает FRuntimeTelemetry::Get().EndSession()
22   Вызывает FStudioTelemetry::Get().EndSession()
```

<a id="sym-320993"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRuntimeTelemetry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-320994"></a>

## FRuntimeTelemetry::FRuntimeTelemetry

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 20 · prototype

```
FRuntimeTelemetry::FRuntimeTelemetry()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-320995"></a>

## FRuntimeTelemetry::~FRuntimeTelemetry

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 21 · prototype

```
FRuntimeTelemetry::~FRuntimeTelemetry()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-320996"></a>

## FRuntimeTelemetry::Get

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 23 · prototype

```
UE_API FRuntimeTelemetry & FRuntimeTelemetry::Get()
```

[Разбор связанной реализации](symbols-0321.md#sym-320983)

<a id="sym-320997"></a>

## FRuntimeTelemetry::StartSession

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 25 · prototype

```
UE_API void FRuntimeTelemetry::StartSession()
```

[Разбор связанной реализации](symbols-0321.md#sym-320987)

<a id="sym-320998"></a>

## FRuntimeTelemetry::EndSession

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 26 · prototype

```
UE_API void FRuntimeTelemetry::EndSession()
```

[Разбор связанной реализации](symbols-0321.md#sym-320989)

<a id="sym-320999"></a>

## FRuntimeTelemetry::RecordEvent_IoStoreOnDemand

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 29 · prototype

```
UE_API void FRuntimeTelemetry::RecordEvent_IoStoreOnDemand(const FString & Context,TArray<FAnalyticsEventAttribute> Attributes={})
```

[Разбор связанной реализации](symbols-0321.md#sym-320984)

Комментарий исходника

```
Useful event recording functions
```

<a id="sym-321000"></a>

## FRuntimeTelemetry::RecordEvent_MemoryLLM

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetry.h, строка 30 · prototype

```
UE_API void FRuntimeTelemetry::RecordEvent_MemoryLLM(const FString & Context,TArray<FAnalyticsEventAttribute> Attributes={})
```

[Разбор связанной реализации](symbols-0321.md#sym-320985)

