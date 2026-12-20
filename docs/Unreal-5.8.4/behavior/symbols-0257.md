# Записи 256001–257000

[По модулям](README.md) · [Предыдущий том](symbols-0256.md) · [Следующий том](symbols-0258.md)

<a id="sym-256001"></a>

## UE::Learning::FSocketTrainer::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 427 · prototype

```
UE_API ETrainerResponse UE::Learning::FSocketTrainer::Wait()
```

[Разбор связанной реализации](symbols-0256.md#sym-255818)

<a id="sym-256002"></a>

## UE::Learning::FSocketTrainer::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 429 · prototype

```
UE_API bool UE::Learning::FSocketTrainer::HasNetworkOrCompleted()
```

[Разбор связанной реализации](symbols-0256.md#sym-255819)

<a id="sym-256003"></a>

## UE::Learning::FSocketTrainer::SendConfigs

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 431 · prototype

```
UE_API ETrainerResponse UE::Learning::FSocketTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255822)

<a id="sym-256004"></a>

## UE::Learning::FSocketTrainer::AddNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 437 · prototype

```
UE_API int32 UE::Learning::FSocketTrainer::AddNetwork(const ULearningNeuralNetworkData & Network)
```

[Разбор связанной реализации](symbols-0256.md#sym-255823)

<a id="sym-256005"></a>

## UE::Learning::FSocketTrainer::ReceiveNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 439 · prototype

```
UE_API ETrainerResponse UE::Learning::FSocketTrainer::ReceiveNetwork(const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255828)

<a id="sym-256006"></a>

## UE::Learning::FSocketTrainer::ReceiveNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 445 · prototype

```
UE_API TArray<ETrainerResponse> UE::Learning::FSocketTrainer::ReceiveNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks=TArray<FRWLock * > (),const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255824)

<a id="sym-256007"></a>

## UE::Learning::FSocketTrainer::ReceiveQueuedNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 451 · prototype

```
UE_API TArray<ETrainerResponse> UE::Learning::FSocketTrainer::ReceiveQueuedNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks=TArray<FRWLock * > (),const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255826)

<a id="sym-256008"></a>

## UE::Learning::FSocketTrainer::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 457 · prototype

```
UE_API ETrainerResponse UE::Learning::FSocketTrainer::SendNetwork(const int32 NetworkId,const ULearningNeuralNetworkData & Network,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255829)

<a id="sym-256009"></a>

## UE::Learning::FSocketTrainer::AddReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 463 · prototype

```
UE_API int32 UE::Learning::FSocketTrainer::AddReplayBuffer(const FReplayBuffer & ReplayBuffer)
```

[Разбор связанной реализации](symbols-0256.md#sym-255830)

<a id="sym-256010"></a>

## UE::Learning::FSocketTrainer::SendReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 465 · prototype

```
UE_API ETrainerResponse UE::Learning::FSocketTrainer::SendReplayBuffer(const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255831)

<a id="sym-256011"></a>

## UE::Learning::FFileTrainer::FFileTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 494 · prototype

```
UE_API UE::Learning::FFileTrainer::FFileTrainer(const FString & InIntermediatePath=FString (),ETrainerExportFlags InExportFlags=ETrainerExportFlags::All)
```

[Разбор связанной реализации](symbols-0256.md#sym-255832)

Комментарий исходника

```
Creates a new trainer that dumps training materials to file.

@param InIntermediatePath				The Intermediate Path - for writing temporary files.
@param InExportFlags					Which sections to export (defaults to All).
```

<a id="sym-256012"></a>

## UE::Learning::FFileTrainer::~FFileTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 496 · prototype

```
UE_API UE::Learning::FFileTrainer::~FFileTrainer()
```

[Разбор связанной реализации](symbols-0256.md#sym-255833)

<a id="sym-256013"></a>

## UE::Learning::FFileTrainer::IsValid

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 498 · function

```
bool UE::Learning::FFileTrainer::IsValid()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 498–498

```
498 Возвращает true
```

<a id="sym-256014"></a>

## UE::Learning::FFileTrainer::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 500 · function

```
void UE::Learning::FFileTrainer::Terminate()
```

AST · строки 500–500

```
500 Пустое тело функции.
```

<a id="sym-256015"></a>

## UE::Learning::FFileTrainer::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 502 · function

```
ETrainerResponse UE::Learning::FFileTrainer::SendStop()
```

AST · строки 502–502

```
502 Возвращает ETrainerResponse::Success
```

<a id="sym-256016"></a>

## UE::Learning::FFileTrainer::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 504 · function

```
ETrainerResponse UE::Learning::FFileTrainer::Wait()
```

AST · строки 504–504

```
504 Возвращает ETrainerResponse::Success
```

<a id="sym-256017"></a>

## UE::Learning::FFileTrainer::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 506 · function

```
bool UE::Learning::FFileTrainer::HasNetworkOrCompleted()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 506–506

```
506 Возвращает true
```

<a id="sym-256018"></a>

## UE::Learning::FFileTrainer::SendConfigs

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 508 · prototype

```
UE_API ETrainerResponse UE::Learning::FFileTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255834)

<a id="sym-256019"></a>

## UE::Learning::FFileTrainer::AddNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 514 · prototype

```
UE_API int32 UE::Learning::FFileTrainer::AddNetwork(const ULearningNeuralNetworkData & Network)
```

[Разбор связанной реализации](symbols-0256.md#sym-255835)

<a id="sym-256020"></a>

## UE::Learning::FFileTrainer::ReceiveNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 516 · function

```
ETrainerResponse UE::Learning::FFileTrainer::ReceiveNetwork(const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

AST · строки 516–520

```
520 Возвращает ETrainerResponse::Completed
```

<a id="sym-256021"></a>

## UE::Learning::FFileTrainer::ReceiveNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 522 · function

```
TArray<ETrainerResponse> UE::Learning::FFileTrainer::ReceiveNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks=TArray<FRWLock * > (),const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

AST · строки 522–526

```
526 Возвращает TArray<ETrainerResponse>()
```

<a id="sym-256022"></a>

## UE::Learning::FFileTrainer::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 528 · prototype

```
UE_API ETrainerResponse UE::Learning::FFileTrainer::SendNetwork(const int32 NetworkId,const ULearningNeuralNetworkData & Network,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255836)

<a id="sym-256023"></a>

## UE::Learning::FFileTrainer::AddReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 534 · prototype

```
UE_API int32 UE::Learning::FFileTrainer::AddReplayBuffer(const FReplayBuffer & ReplayBuffer)
```

[Разбор связанной реализации](symbols-0256.md#sym-255837)

<a id="sym-256024"></a>

## UE::Learning::FFileTrainer::SendReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 536 · prototype

```
UE_API ETrainerResponse UE::Learning::FFileTrainer::SendReplayBuffer(const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255838)

<a id="sym-256025"></a>

## ULearningSocketPPOTrainerServerCommandlet::ULearningSocketPPOTrainerServerCommandlet

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningPPOTrainer.h, строка 24 · prototype

```
UE_API ULearningSocketPPOTrainerServerCommandlet::ULearningSocketPPOTrainerServerCommandlet(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0256.md#sym-255839)

<a id="sym-256026"></a>

## ULearningSocketPPOTrainerServerCommandlet::Main

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningPPOTrainer.h, строка 27 · prototype

```
UE_API int32 ULearningSocketPPOTrainerServerCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0256.md#sym-255840)

Комментарий исходника

```
Runs the commandlet
```

<a id="sym-256027"></a>

## UE::Learning::PPOTrainer::Train

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningPPOTrainer.h, строка 193 · prototype

```
UE_API ETrainerResponse UE::Learning::PPOTrainer::Train(IExternalTrainer * ExternalTrainer,FReplayBuffer & ReplayBuffer,FEpisodeBuffer & EpisodeBuffer,FResetInstanceBuffer & ResetBuffer,ULearningNeuralNetworkData & PolicyNetwork,ULearningNeuralNetworkData & CriticNetwork,ULearningNeuralNetworkData & EncoderNetwork,ULearningNeuralNetworkData & DecoderNetwork,TLearningArrayView<2,float> ObservationVectorBuffer,TLearningArrayView<2,float> ActionVectorBuffer,TLearningArrayView<2,float> PreEvaluationMemoryStateVectorBuffer,TLearningArrayView<2,float> MemoryStateVectorBuffer,TLearningArrayView<1,float> RewardBuffer,TLearningArrayView<1,ECompletionMode> CompletionBuffer,TLearningArrayView<1,ECompletionMode> EpisodeCompletionBuffer,TLearningArrayView<1,ECompletionMode> AllCompletionBuffer,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances)> ObservationFunction,const TFunctionRef<void (const FIndexSet Instances)> PolicyFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TFunctionRef<void (const FIndexSet Instances)> RewardFunction,const TFunctionRef<void (const FIndexSet Instances)> CompletionFunction,const FIndexSet Instances,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement,const FPPOTrainerTrainingSettings & TrainerSettings=FPPOTrainerTrainingSettings (),TAtomic<bool> * bRequestTrainingStopSignal=nullptr,FRWLock * PolicyNetworkLock=nullptr,FRWLock * CriticNetworkLock=nullptr,FRWLock * EncoderNetworkLock=nullptr,FRWLock * DecoderNetworkLock=nullptr,TAtomic<bool> * bPolicyNetworkUpdatedSignal=nullptr,TAtomic<bool> * bCriticNetworkUpdatedSignal=nullptr,TAtomic<bool> * bEncoderNetworkUpdatedSignal=nullptr,TAtomic<bool> * bDecoderNetworkUpdatedSignal=nullptr,const ELogSetting LogSettings=ELogSetting::Normal)
```

[Разбор связанной реализации](symbols-0256.md#sym-255841)

Комментарий исходника

```
Train a policy while gathering experience

@param ExternalTrainer						External Trainer
@param ReplayBuffer							Replay Buffer
@param EpisodeBuffer							Episode Buffer
@param ResetBuffer							Reset Buffer
@param PolicyNetwork							Policy Network to use
@param CriticNetwork							Critic Network to use
@param EncoderNetwork							Encoder Network to use
@param DecoderNetwork							Decoder Network to use
@param ObservationVectorBuffer				Buffer to read/write observation vectors into
@param ActionVectorBuffer						Buffer to read/write action vectors into
@param PreEvaluationMemoryStateVectorBuffer	Buffer to read/write pre-evaluation memory state vectors into
@param MemoryStateVectorBuffer				Buffer to read/write (post-evaluation) memory state vectors into
@param RewardBuffer							Buffer to read/write rewards into
@param CompletionBuffer						Buffer to read/write completions into
@param EpisodeCompletionBuffer				Additional buffer to record completions from full episode buffers
@param AllCompletionBuffer					Additional buffer to record all completions from full episodes and normal completions
@param ResetFunction							Function to run for resetting the environment
@param ObservationFunction					Function to run for evaluating observations
@param PolicyFunction							Function to run for evaluating the policy
@param ActionFunction							Function to run for evaluating actions
@param UpdateFunction							Function to run for updating the environment
@param RewardFunction							Function to run for evaluating rewards
@param CompletionFunction						Function to run for evaluating completions
@param Instances								Set of instances to run training for
@param bRequestTrainingStopSignal				Optional signal that can be set to indicate training should be stopped
@param PolicyNetworkLock						Optional Lock to use when updating the policy network
@param CriticNetworkLock						Optional Lock to use when updating the critic network
@param EncoderNetworkLock						Optional Lock to use when updating the encoder network
@param DecoderNetworkLock						Optional Lock to use when updating the decoder network
@param bPolicyNetworkUpdatedSignal			Optional signal that will be set when the policy network is updated
@param bCriticNetworkUpdatedSignal			Optional signal that will be set when the critic network is updated
@param bEncoderNetworkUpdatedSignal			Optional signal that will be set when the encoder network is updated
@param bDecoderNetworkUpdatedSignal			Optional signal that will be set when the decoder network is updated
@param LogSettings							Logging settings
@returns										Trainer response in case of errors during communication otherwise Success
```

<a id="sym-256028"></a>

## UE::Learning::TSharedMemoryArrayView::GetPlatformGuidString

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningSharedMemory.h, строка 30 · function

```
FString UE::Learning::TSharedMemoryArrayView::GetPlatformGuidString() const
```

AST · строки 30–37

```
32 Ветка препроцессора — #if PLATFORM_MAC
33   Возвращает Guid.ToString(EGuidFormats::Short)
34   Ветка препроцессора — #else
35     Возвращает Guid.ToString(EGuidFormats::DigitsWithHyphensInBraces)
```

<a id="sym-256029"></a>

## UE::Learning::SharedMemory::Map

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningSharedMemory.h, строка 51 · function

```
TSharedMemoryArrayView<DimNum,ElementType> UE::Learning::SharedMemory::Map(const FGuid Guid,const TLearningArrayShape<DimNum> & Shape,const bool bCreate=false)
```

AST · строки 51–73

```
53 Объявляет — const SIZE_T TotalSize = sizeof(ElementType) * (SIZE_T)Shape.Total();
55 Если (TotalSize == 0)
57   Возвращает { FGuid(), TLearningArrayView<DimNum, ElementType>(nullptr, Shape), nullptr }
60 Объявляет — FPlatformMemory::FSharedMemoryRegion* RegionPointer = FPlatformMemory::MapNamedSharedMemoryRegion( Guid.ToString(PLATFORM_MAC ? EGuidFormats::Short : EGuidFormats::DigitsWithHyphensInBraces), bCreate, // I was getting odd issues allocating read-only memory so for now we always allocate as read-write FPlatformMemory::ESharedMemoryAccess::Read | FPlatformMemory::ESharedMemoryAccess::Write, TotalSize);
67 Если (ensureMsgf(RegionPointer != nullptr, TEXT("Unable to map shared memory.")))
69   Возвращает { Guid, TLearningArrayView<DimNum, ElementType>((ElementType*)RegionPointer->GetAddress(), Shape), RegionPointer }
72 Возвращает TSharedMemoryArrayView<DimNum, ElementType>()
```

<a id="sym-256030"></a>

## UE::Learning::SharedMemory::Unmap

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningSharedMemory.h, строка 79 · function

```
void UE::Learning::SharedMemory::Unmap(TSharedMemoryArrayView<DimNum,ElementType> & Memory)
```

AST · строки 79–87

```
81 Если (Memory.Region != nullptr)
83   Вызывает ensureMsgf(FPlatformMemory::UnmapNamedSharedMemoryRegion(Memory.Region), TEXT("Failed to unmap shared memory."))
86 Записывает в Memory значение TSharedMemoryArrayView<DimNum, ElementType>()
```

<a id="sym-256031"></a>

## UE::Learning::SharedMemory::Allocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningSharedMemory.h, строка 96 · function

```
TSharedMemoryArrayView<DimNum,ElementType> UE::Learning::SharedMemory::Allocate(const TLearningArrayShape<DimNum> & Shape)
```

AST · строки 96–99

```
98 Возвращает Map<DimNum, ElementType>(FGuid::NewGuid(), Shape, true)
```

<a id="sym-256032"></a>

## UE::Learning::SharedMemory::Deallocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningSharedMemory.h, строка 105 · function

```
void UE::Learning::SharedMemory::Deallocate(TSharedMemoryArrayView<DimNum,ElementType> & Memory)
```

AST · строки 105–108

```
107 Вызывает Unmap<DimNum, ElementType>(Memory)
```

<a id="sym-256033"></a>

## UE::Learning::FSubprocess::~FSubprocess

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 94 · prototype

```
UE_API UE::Learning::FSubprocess::~FSubprocess()
```

[Разбор связанной реализации](symbols-0256.md#sym-255876)

Комментарий исходника

```
Will Terminate the subprocess if it is running.
```

<a id="sym-256034"></a>

## UE::Learning::FSubprocess::Launch

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 104 · prototype

```
UE_API bool UE::Learning::FSubprocess::Launch(const FString & Path,const FString & Params,const ESubprocessFlags Flags)
```

[Разбор связанной реализации](symbols-0256.md#sym-255877)

Комментарий исходника

```
Launches a new subprocess.

@param Path The path of the executable to launch.
@param Params The command line parameters.
@param Flags Subprocess flags.
@returns true if the launch was successful, otherwise false
```

<a id="sym-256035"></a>

## UE::Learning::FSubprocess::IsRunning

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 109 · prototype

```
UE_API bool UE::Learning::FSubprocess::IsRunning() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255878)

Комментарий исходника

```
Return true if the Subprocess is launched and running, otherwise false.
```

<a id="sym-256036"></a>

## UE::Learning::FSubprocess::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 114 · prototype

```
UE_API void UE::Learning::FSubprocess::Terminate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255879)

Комментарий исходника

```
Terminates the subprocess
```

<a id="sym-256037"></a>

## UE::Learning::FSubprocess::Update

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 119 · prototype

```
UE_API bool UE::Learning::FSubprocess::Update()
```

[Разбор связанной реализации](symbols-0256.md#sym-255880)

Комментарий исходника

```
Outputs anything the subprocess has written to stdout to the log line-by-line and returns true if the subprocess is still running.
```

<a id="sym-256038"></a>

## UE::Learning::Trainer::GetDeviceString

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 164 · prototype

```
UE_API const TCHAR * UE::Learning::Trainer::GetDeviceString(const ETrainerDevice Device)
```

[Разбор связанной реализации](symbols-0256.md#sym-255891)

Комментарий исходника

```
Converts a ETrainerDevice into a string.
```

<a id="sym-256039"></a>

## UE::Learning::Trainer::GetResponseString

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 169 · prototype

```
UE_API const TCHAR * UE::Learning::Trainer::GetResponseString(const ETrainerResponse Response)
```

[Разбор связанной реализации](symbols-0256.md#sym-255892)

Комментарий исходника

```
Converts a ETrainerResponse into a string for use in logging and error messages.
```

<a id="sym-256040"></a>

## UE::Learning::Trainer::DiscountFactorFromHalfLife

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 178 · prototype

```
UE_API float UE::Learning::Trainer::DiscountFactorFromHalfLife(const float HalfLife,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0256.md#sym-255893)

Комментарий исходника

```
Compute the discount factor that corresponds to a particular HalfLife and DeltaTime.

@param HalfLife		Time by which the reward should be discounted by half
@param DeltaTime		DeltaTime taken upon each step of the environment
@returns				Corresponding discount factor
```

<a id="sym-256041"></a>

## UE::Learning::Trainer::DiscountFactorFromHalfLifeSteps

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 186 · prototype

```
UE_API float UE::Learning::Trainer::DiscountFactorFromHalfLifeSteps(const int32 HalfLifeSteps)
```

[Разбор связанной реализации](symbols-0256.md#sym-255894)

Комментарий исходника

```
Compute the discount factor that corresponds to a particular HalfLife provided in terms of number of steps

@param HalfLifeSteps	Number of steps taken at which the reward should be discounted by half
@returns				Corresponding discount factor
```

<a id="sym-256042"></a>

## UE::Learning::Trainer::GetPythonExecutablePath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 191 · prototype

```
UE_API FString UE::Learning::Trainer::GetPythonExecutablePath(const FString & EngineDir)
```

[Разбор связанной реализации](symbols-0256.md#sym-255895)

Комментарий исходника

```
Gets the python executable path from the engine directory.
```

<a id="sym-256043"></a>

## UE::Learning::Trainer::GetSitePackagesPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 196 · prototype

```
UE_API FString UE::Learning::Trainer::GetSitePackagesPath(const FString & EngineDir)
```

[Разбор связанной реализации](symbols-0256.md#sym-255896)

Комментарий исходника

```
Gets the PythonFoundationPackages site-packages path from the engine directory.
```

<a id="sym-256044"></a>

## UE::Learning::Trainer::GetPythonContentPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 201 · prototype

```
UE_API FString UE::Learning::Trainer::GetPythonContentPath(const FString & EngineDir)
```

[Разбор связанной реализации](symbols-0256.md#sym-255897)

Комментарий исходника

```
Gets the LearningAgents Content path from the engine directory.
```

<a id="sym-256045"></a>

## UE::Learning::Trainer::GetProjectPythonContentPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 206 · prototype

```
UE_API FString UE::Learning::Trainer::GetProjectPythonContentPath()
```

[Разбор связанной реализации](symbols-0256.md#sym-255898)

Комментарий исходника

```
Gets the project's Python Content path.
```

<a id="sym-256046"></a>

## UE::Learning::Trainer::GetNneCpuContentPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 211 · prototype

```
UE_API FString UE::Learning::Trainer::GetNneCpuContentPath()
```

[Разбор связанной реализации](symbols-0256.md#sym-255899)

Комментарий исходника

```
Gets the NNE Runtime Basic CPU Python content path from the plugin.
```

<a id="sym-256047"></a>

## UE::Learning::Trainer::GetIntermediatePath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 216 · prototype

```
UE_API FString UE::Learning::Trainer::GetIntermediatePath(const FString & IntermediateDir)
```

[Разбор связанной реализации](symbols-0256.md#sym-255900)

Комментарий исходника

```
Gets the LearningAgents Intermediate path from the intermediate directory.
```

<a id="sym-256048"></a>

## UE::Learning::Trainer::ConvertObservationSchemaToJSON

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 221 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::Learning::Trainer::ConvertObservationSchemaToJSON(const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255881)

Комментарий исходника

```
Converts an observation schema element into a JSON representation.
```

<a id="sym-256049"></a>

## UE::Learning::Trainer::ConvertActionSchemaToJSON

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 228 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::Learning::Trainer::ConvertActionSchemaToJSON(const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255882)

Комментарий исходника

```
Converts an action schema element into a JSON representation.
```

<a id="sym-256050"></a>

## UE::Learning::Trainer::IsObservationSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 233 · prototype

```
UE_API bool UE::Learning::Trainer::IsObservationSchemaSubsetCompatible(const FString & SourceJsonString,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255883)

Комментарий исходника

```
Returns true if the schema and element are a subset of the provided JSON.
```

<a id="sym-256051"></a>

## UE::Learning::Trainer::IsObservationSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 239 · prototype

```
UE_API bool UE::Learning::Trainer::IsObservationSchemaSubsetCompatible(const TSharedRef<FJsonObject> Object,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255884)

Комментарий исходника

```
Returns true if the schema and element are a subset of the provided JSON.
```

<a id="sym-256052"></a>

## UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 245 · prototype

```
UE_API TArray<int32> UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices(const FString & SourceJsonString,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255885)

Комментарий исходника

```
Computes the indices to copy from a subset compatible JSON.
```

<a id="sym-256053"></a>

## UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 251 · prototype

```
UE_API void UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices(int32 & NextIndex,TArray<int32> & Indices,const TSharedRef<FJsonObject> Object,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255886)

Комментарий исходника

```
Computes the indices to copy from a subset compatible JSON.
```

<a id="sym-256054"></a>

## UE::Learning::Trainer::IsActionSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 259 · prototype

```
UE_API bool UE::Learning::Trainer::IsActionSchemaSubsetCompatible(const FString & SourceJsonString,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255887)

Комментарий исходника

```
Returns true if the schema and element are a subset of the provided JSON.
```

<a id="sym-256055"></a>

## UE::Learning::Trainer::IsActionSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 265 · prototype

```
UE_API bool UE::Learning::Trainer::IsActionSchemaSubsetCompatible(const TSharedRef<FJsonObject> Object,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255888)

Комментарий исходника

```
Returns true if the schema and element are a subset of the provided JSON.
```

<a id="sym-256056"></a>

## UE::Learning::Trainer::ComputeActionSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 271 · prototype

```
UE_API TArray<int32> UE::Learning::Trainer::ComputeActionSchemaSubsetIndices(const FString & SourceJsonString,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255889)

Комментарий исходника

```
Computes the indices to copy from a subset compatible JSON.
```

<a id="sym-256057"></a>

## UE::Learning::Trainer::ComputeActionSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTrainer.h, строка 277 · prototype

```
UE_API void UE::Learning::Trainer::ComputeActionSchemaSubsetIndices(int32 & NextIndex,TArray<int32> & Indices,const TSharedRef<FJsonObject> Object,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

[Разбор связанной реализации](symbols-0256.md#sym-255890)

Комментарий исходника

```
Computes the indices to copy from a subset compatible JSON.
```

<a id="sym-256058"></a>

## FLearningTrainingModule::StartupModule

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTraining.h, строка 12 · prototype

```
void FLearningTrainingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0256.md#sym-255901)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-256059"></a>

## FLearningTrainingModule::ShutdownModule

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningTraining.h, строка 13 · prototype

```
void FLearningTrainingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0256.md#sym-255902)

<a id="sym-256060"></a>

## FLevelSequenceNavigationToolProvider::FLevelSequenceNavigationToolProvider

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 38 · function

```
FLevelSequenceNavigationToolProvider::FLevelSequenceNavigationToolProvider()
```

AST · строки 38–41

```
39 Инициализирует — : ToolCommands(MakeShared<FUICommandList>())
40 Пустое тело функции.
```

<a id="sym-256061"></a>

## FLevelSequenceNavigationToolProvider::GetIdentifier

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 43 · function

```
FName FLevelSequenceNavigationToolProvider::GetIdentifier() const
```

AST · строки 43–46

```
45 Возвращает Identifier
```

<a id="sym-256062"></a>

## FLevelSequenceNavigationToolProvider::GetSupportedSequenceClasses

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 48 · function

```
TSet<TSubclassOf<UMovieSceneSequence>> FLevelSequenceNavigationToolProvider::GetSupportedSequenceClasses() const
```

AST · строки 48–51

```
50 Возвращает { ULevelSequence::StaticClass() }
```

<a id="sym-256063"></a>

## FLevelSequenceNavigationToolProvider::GetDefaultColumnView

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 53 · function

```
FText FLevelSequenceNavigationToolProvider::GetDefaultColumnView() const
```

AST · строки 53–56

```
55 Возвращает AnimationColumnViewName
```

<a id="sym-256064"></a>

## FLevelSequenceNavigationToolProvider::BindCommands

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 58 · function

```
void FLevelSequenceNavigationToolProvider::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

Передаёт управление InCommandList->Append с аргументами ToolCommands. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает InCommandList->Append(ToolCommands)
```

<a id="sym-256065"></a>

## FLevelSequenceNavigationToolProvider::OnActivate

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 63 · function

```
void FLevelSequenceNavigationToolProvider::OnActivate()
```

AST · строки 63–71

```
64 Пустое тело функции.
```

<a id="sym-256066"></a>

## FLevelSequenceNavigationToolProvider::OnDeactivate

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 73 · function

```
void FLevelSequenceNavigationToolProvider::OnDeactivate()
```

AST · строки 73–81

```
74 Пустое тело функции.
```

<a id="sym-256067"></a>

## FLevelSequenceNavigationToolProvider::OnExtendColumns

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 83 · function

```
void FLevelSequenceNavigationToolProvider::OnExtendColumns(UE::SequenceNavigator::FNavigationToolColumnExtender & OutExtender)
```

AST · строки 83–110

```
85 Объявляет — using namespace UE::SequenceNavigator;
87 Вызывает OutExtender.AddColumn<FNavigationToolPlayheadColumn>()
88 Вызывает OutExtender.AddColumn<FNavigationToolDeactiveStateColumn>()
89 Вызывает OutExtender.AddColumn<FNavigationToolMarkerVisibilityColumn>()
90 Вызывает OutExtender.AddColumn<FNavigationToolLockColumn>()
91 Вызывает OutExtender.AddColumn<FNavigationToolColorColumn>()
92 Вызывает OutExtender.AddColumn<FNavigationToolLabelColumn>()
93 Вызывает OutExtender.AddColumn<FNavigationToolIdColumn>()
94 Вызывает OutExtender.AddColumn<FNavigationToolItemsColumn>()
95 Вызывает OutExtender.AddColumn<FNavigationToolInTimeColumn>()
96 Вызывает OutExtender.AddColumn<FNavigationToolOutTimeColumn>()
97 Вызывает OutExtender.AddColumn<FNavigationToolLengthColumn>()
98 Вызывает OutExtender.AddColumn<FNavigationToolHBiasColumn>()
99 Вызывает OutExtender.AddColumn<FNavigationToolStartFrameOffsetColumn>()
100 Вызывает OutExtender.AddColumn<FNavigationToolTakeColumn>()
101 Вызывает OutExtender.AddColumn<FNavigationToolCommentColumn>()
103 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
104 Если (SourceControlModule.IsEnabled())
106   Вызывает OutExtender.AddColumn<FNavigationToolRevisionControlColumn>()
109 Вызывает FNavigationToolProvider::OnExtendColumns(OutExtender)
```

<a id="sym-256068"></a>

## FLevelSequenceNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 112 · function

```
void FLevelSequenceNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

AST · строки 112–131

```
114 Объявляет — using namespace UE::SequenceNavigator;
116 Объявляет — FNavigationToolColumnView& AnimationColumnView = OutColumnViews .FindOrAdd(FNavigationToolColumnView(AnimationColumnViewName));
119 Записывает в AnimationColumnView.VisibleColumns значение { FNavigationToolPlayheadColumn::StaticColumnId(), FNavigationToolColorColumn::StaticColumnId(), FNavigationToolLabelColumn::StaticColumnId(), FNavigationToolItemsColumn::StaticColumnId(), FNavigationToolInTimeColumn::StaticColumnId(), FNavigationToolOutTimeColumn::StaticColumnId(), FNavigationToolHBiasColumn::StaticColumnId() }
130 Вызывает FNavigationToolProvider::OnExtendColumnViews(OutColumnViews)
```

<a id="sym-256069"></a>

## FLevelSequenceNavigationToolProvider::OnExtendItemChildren

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 133 · function

```
void FLevelSequenceNavigationToolProvider::OnExtendItemChildren(UE::SequenceNavigator::INavigationTool & InTool,const UE::SequenceNavigator::FNavigationToolViewModelPtr & InParentItem,TArray<UE::SequenceNavigator::FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 133–170

```
138 Объявляет — using namespace UE::SequenceNavigator;
140 Вызывает FNavigationToolProvider::OnExtendItemChildren(InTool, InParentItem, OutWeakChildren, bInRecursive)
143 Если (InParentItem->GetItemId() != FNavigationToolItemId::RootId)
145   Завершает вызов без значения
148 Объявляет — const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer();
149 Если (!Sequencer.IsValid())
151   Завершает вызов без значения
154 Объявляет — UMovieSceneSequence* const RootSequence = Sequencer->GetRootMovieSceneSequence();
155 Если (!RootSequence)
157   Завершает вызов без значения
160 Объявляет — const TSharedRef<FLevelSequenceNavigationToolProvider> ProviderRef = SharedThis(this);
162 Объявляет — const FNavigationToolViewModelPtr NewItem = InTool.FindOrAdd<FNavigationToolSequence>(ProviderRef , InParentItem, RootSequence, nullptr, 0);
164 Объявляет — const FNavigationToolItemFlagGuard Guard(NewItem, ENavigationToolItemFlags::IgnorePendingKill);
165 Вызывает OutWeakChildren.Add(NewItem)
166 Если (bInRecursive)
168   Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-256070"></a>

## FLevelSequenceNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 172 · function

```
void FLevelSequenceNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

AST · строки 172–180

```
174 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateSequenceFilter())
175 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateTrackFilter())
176 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateBindingFilter())
177 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateMarkerFilter())
179 Вызывает FNavigationToolProvider::OnExtendBuiltInFilters(OutFilterParams)
```

<a id="sym-256071"></a>

## FLevelSequenceNavigationToolProvider::GetRootMovieSceneEditorData

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 182 · function

```
FMovieSceneEditorData * FLevelSequenceNavigationToolProvider::GetRootMovieSceneEditorData(const UE::SequenceNavigator::INavigationTool & InTool) const
```

AST · строки 182–203

```
184 Объявляет — const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer();
185 Если (!Sequencer.IsValid())
187   Возвращает nullptr
190 Объявляет — UMovieSceneSequence* const RootMovieSceneSequence = Sequencer->GetRootMovieSceneSequence();
191 Если (!RootMovieSceneSequence)
193   Возвращает nullptr
196 Объявляет — UMovieScene* const RootMovieScene = RootMovieSceneSequence->GetMovieScene();
197 Если (!RootMovieScene)
199   Возвращает nullptr
202 Возвращает &RootMovieScene->GetEditorData()
```

<a id="sym-256072"></a>

## FLevelSequenceNavigationToolProvider::GetSaveState

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 205 · function

```
FNavigationToolSaveState * FLevelSequenceNavigationToolProvider::GetSaveState(const UE::SequenceNavigator::INavigationTool & InTool) const
```

AST · строки 205–212

```
207 Если (FMovieSceneEditorData* const EditorData = GetRootMovieSceneEditorData(InTool))
209   Возвращает &EditorData->NavigationToolState
211 Возвращает nullptr
```

<a id="sym-256073"></a>

## FLevelSequenceNavigationToolProvider::SetSaveState

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.cpp, строка 214 · function

```
void FLevelSequenceNavigationToolProvider::SetSaveState(const UE::SequenceNavigator::INavigationTool & InTool,const FNavigationToolSaveState & InSaveState) const
```

AST · строки 214–221

```
217 Если (FMovieSceneEditorData* const EditorData = GetRootMovieSceneEditorData(InTool))
219   Записывает в EditorData->NavigationToolState значение InSaveState
```

<a id="sym-256074"></a>

## FLevelSequenceNavigationToolProvider::FLevelSequenceNavigationToolProvider

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 31 · prototype

```
FLevelSequenceNavigationToolProvider::FLevelSequenceNavigationToolProvider()
```

[Разбор связанной реализации](symbols-0257.md#sym-256060)

<a id="sym-256075"></a>

## FLevelSequenceNavigationToolProvider::~FLevelSequenceNavigationToolProvider

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 32 · prototype

```
FLevelSequenceNavigationToolProvider::~FLevelSequenceNavigationToolProvider()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-256076"></a>

## FLevelSequenceNavigationToolProvider::GetIdentifier

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 36 · prototype

```
FName FLevelSequenceNavigationToolProvider::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256061)

<a id="sym-256077"></a>

## FLevelSequenceNavigationToolProvider::GetSupportedSequenceClasses

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 38 · prototype

```
TSet<TSubclassOf<UMovieSceneSequence>> FLevelSequenceNavigationToolProvider::GetSupportedSequenceClasses() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256062)

<a id="sym-256078"></a>

## FLevelSequenceNavigationToolProvider::GetDefaultColumnView

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 40 · prototype

```
FText FLevelSequenceNavigationToolProvider::GetDefaultColumnView() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256063)

<a id="sym-256079"></a>

## FLevelSequenceNavigationToolProvider::BindCommands

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 42 · prototype

```
void FLevelSequenceNavigationToolProvider::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0257.md#sym-256064)

<a id="sym-256080"></a>

## FLevelSequenceNavigationToolProvider::OnActivate

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 44 · prototype

```
void FLevelSequenceNavigationToolProvider::OnActivate()
```

[Разбор связанной реализации](symbols-0257.md#sym-256065)

<a id="sym-256081"></a>

## FLevelSequenceNavigationToolProvider::OnDeactivate

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 45 · prototype

```
void FLevelSequenceNavigationToolProvider::OnDeactivate()
```

[Разбор связанной реализации](symbols-0257.md#sym-256066)

<a id="sym-256082"></a>

## FLevelSequenceNavigationToolProvider::OnExtendColumns

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 47 · prototype

```
void FLevelSequenceNavigationToolProvider::OnExtendColumns(UE::SequenceNavigator::FNavigationToolColumnExtender & OutExtender)
```

[Разбор связанной реализации](symbols-0257.md#sym-256067)

<a id="sym-256083"></a>

## FLevelSequenceNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 48 · prototype

```
void FLevelSequenceNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

[Разбор связанной реализации](symbols-0257.md#sym-256068)

<a id="sym-256084"></a>

## FLevelSequenceNavigationToolProvider::OnExtendItemChildren

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 49 · prototype

```
void FLevelSequenceNavigationToolProvider::OnExtendItemChildren(UE::SequenceNavigator::INavigationTool & InTool,const UE::SequenceNavigator::FNavigationToolViewModelPtr & InParentItem,TArray<UE::SequenceNavigator::FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0257.md#sym-256069)

<a id="sym-256085"></a>

## FLevelSequenceNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 53 · prototype

```
void FLevelSequenceNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

[Разбор связанной реализации](symbols-0257.md#sym-256070)

<a id="sym-256086"></a>

## FLevelSequenceNavigationToolProvider::GetSaveState

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 55 · prototype

```
FNavigationToolSaveState * FLevelSequenceNavigationToolProvider::GetSaveState(const UE::SequenceNavigator::INavigationTool & InTool) const
```

[Разбор связанной реализации](symbols-0257.md#sym-256072)

<a id="sym-256087"></a>

## FLevelSequenceNavigationToolProvider::SetSaveState

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 56 · prototype

```
void FLevelSequenceNavigationToolProvider::SetSaveState(const UE::SequenceNavigator::INavigationTool & InTool,const FNavigationToolSaveState & InSaveState) const
```

[Разбор связанной реализации](symbols-0257.md#sym-256073)

<a id="sym-256088"></a>

## FLevelSequenceNavigationToolProvider::GetRootMovieSceneEditorData

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigationToolProvider.h, строка 62 · prototype

```
FMovieSceneEditorData * FLevelSequenceNavigationToolProvider::GetRootMovieSceneEditorData(const UE::SequenceNavigator::INavigationTool & InTool) const
```

[Разбор связанной реализации](symbols-0257.md#sym-256071)

<a id="sym-256089"></a>

## FLevelSequenceNavigatorBridgeModule::StartupModule

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.cpp, строка 13 · function

```
void FLevelSequenceNavigatorBridgeModule::StartupModule()
```

AST · строки 13–20

```
15 Если (ISequencerModule* const SequencerModule = FModuleManager::LoadModulePtr<ISequencerModule>(TEXT("Sequencer")))
17   Записывает в SequencerCreatedHandle значение SequencerModule->RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FLevelSequenceNavigatorBridgeModule::OnSequencerCreated))
```

<a id="sym-256090"></a>

## FLevelSequenceNavigatorBridgeModule::ShutdownModule

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.cpp, строка 22 · function

```
void FLevelSequenceNavigatorBridgeModule::ShutdownModule()
```

AST · строки 22–29

```
24 Если (ISequencerModule* const SequencerModule = FModuleManager::LoadModulePtr<ISequencerModule>(TEXT("Sequencer")))
26   Вызывает SequencerModule->UnregisterOnSequencerCreated(SequencerCreatedHandle)
27   Вызывает SequencerCreatedHandle.Reset()
```

<a id="sym-256091"></a>

## FLevelSequenceNavigatorBridgeModule::OnSequencerCreated

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.cpp, строка 31 · function

```
void FLevelSequenceNavigatorBridgeModule::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 31–51

```
33 Объявляет — const FName ToolId = FNavigationToolExtender::GetToolInstanceId(*InSequencer);
35 Объявляет — const TSharedPtr<FNavigationToolProvider> FoundProvider = FNavigationToolExtender::FindToolProvider(ToolId , FLevelSequenceNavigationToolProvider::Identifier);
37 Если (!FoundProvider.IsValid())
39   Записывает в NavigationToolProvider значение MakeShared<FLevelSequenceNavigationToolProvider>()
40   Если (NavigationToolProvider->IsSequenceSupported(InSequencer->GetRootMovieSceneSequence()))
42     Вызывает FNavigationToolExtender::RegisterToolProvider(InSequencer, NavigationToolProvider.ToSharedRef())
44   Иначе
46     Вызывает NavigationToolProvider.Reset()
50 Записывает в SequencerClosedHandle значение InSequencer->OnCloseEvent().AddRaw(this, &FLevelSequenceNavigatorBridgeModule::OnSequencerClosed)
```

<a id="sym-256092"></a>

## FLevelSequenceNavigatorBridgeModule::OnSequencerClosed

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.cpp, строка 53 · function

```
void FLevelSequenceNavigatorBridgeModule::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 53–67

```
55 Если (!NavigationToolProvider.IsValid())
57   Завершает вызов без значения
60 Объявляет — const FName ToolId = FNavigationToolExtender::GetToolInstanceId(*InSequencer);
62 Если (FNavigationToolExtender::UnregisterToolProvider(ToolId, NavigationToolProvider->GetIdentifier()))
64   Вызывает NavigationToolProvider.Reset()
65   Вызывает SequencerClosedHandle.Reset()
```

<a id="sym-256093"></a>

## FLevelSequenceNavigatorBridgeModule::StartupModule

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.h, строка 16 · prototype

```
void FLevelSequenceNavigatorBridgeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0257.md#sym-256089)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-256094"></a>

## FLevelSequenceNavigatorBridgeModule::ShutdownModule

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.h, строка 17 · prototype

```
void FLevelSequenceNavigatorBridgeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0257.md#sym-256090)

<a id="sym-256095"></a>

## FLevelSequenceNavigatorBridgeModule::OnSequencerCreated

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.h, строка 21 · prototype

```
void FLevelSequenceNavigatorBridgeModule::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0257.md#sym-256091)

<a id="sym-256096"></a>

## FLevelSequenceNavigatorBridgeModule::OnSequencerClosed

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/Private/LevelSequenceNavigatorBridgeModule.h, строка 22 · prototype

```
void FLevelSequenceNavigatorBridgeModule::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0257.md#sym-256092)

<a id="sym-256097"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkControlRig.cpp, строка 4 · function

```
IMPLEMENT_MODULE(FLiveLinkControlRigModule,LiveLinkControlRig)
```

Границы Ctags · строки 4–9

```
7 Пустое тело функции.
```

<a id="sym-256098"></a>

## FLiveLinkControlRigModule::ShutdownModule

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkControlRig.cpp, строка 11 · function

```
void FLiveLinkControlRigModule::ShutdownModule()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-256099"></a>

## LiveLinkInputDeviceRigUtils::TryGetLiveLinkClient

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkInputDeviceRigUnits.cpp, строка 16 · function

```
ILiveLinkClient * LiveLinkInputDeviceRigUtils::TryGetLiveLinkClient()
```

AST · строки 16–28

```
18 Объявляет — static ILiveLinkClient* LiveLinkClient = []() -> ILiveLinkClient* { IModularFeatures& ModularFeatures = IModularFeatures::Get(); if (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName)) { return static_cast<ILiveLinkClient*>(&ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)); } return nullptr; }();
27 Возвращает LiveLinkClient
```

<a id="sym-256100"></a>

## LiveLinkInputDeviceRigUtils::TryGetLiveLinkClient::__anonc5c5a1a10102

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkInputDeviceRigUnits.cpp, строка 19 · function

```
ILiveLinkClient * LiveLinkInputDeviceRigUtils::TryGetLiveLinkClient::__anonc5c5a1a10102()
```

Лямбда AST · строки 19–26

```
18 Захват лямбды — []
20 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
21 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
23   Возвращает static_cast<ILiveLinkClient*>(&ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName))
25 Возвращает nullptr
```

<a id="sym-256101"></a>

## FRigUnit_LiveLinkEvaluateInputDeviceValue_Execute

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkInputDeviceRigUnits.cpp, строка 32 · function

```
FRigUnit_LiveLinkEvaluateInputDeviceValue_Execute()
```

AST · строки 32–47

```
35 Если (ILiveLinkClient* LiveLinkClient = LiveLinkInputDeviceRigUtils::TryGetLiveLinkClient())
37   Объявляет — FLiveLinkSubjectFrameData FrameData;
38   Объявляет — const bool bHaveFrameData = LiveLinkClient->EvaluateFrame_AnyThread(SubjectName, ULiveLinkInputDeviceRole::StaticClass(),FrameData);
39   Если (bHaveFrameData)
41     Если (FLiveLinkGamepadInputDeviceFrameData* Data = FrameData.FrameData.Cast<FLiveLinkGamepadInputDeviceFrameData>())
43       Записывает в InputDeviceData значение *Data
```

<a id="sym-256102"></a>

## LiveLinkControlRigUtilities::TryGetLiveLinkClient

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkRigUnits.cpp, строка 14 · function

```
ILiveLinkClient * LiveLinkControlRigUtilities::TryGetLiveLinkClient()
```

AST · строки 14–27

```
16 Объявляет — static ILiveLinkClient* LiveLinkClient = nullptr;
18 Если (LiveLinkClient == nullptr)
20   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
21   Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
23     Записывает в LiveLinkClient значение &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
26 Возвращает LiveLinkClient
```

<a id="sym-256103"></a>

## FRigUnit_LiveLinkEvaluteFrameAnimation_Execute

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkRigUnits.cpp, строка 29 · function

```
FRigUnit_LiveLinkEvaluteFrameAnimation_Execute()
```

AST · строки 29–72

```
32 Записывает в SubjectFrame значение FSubjectFrameHandle()
35 Если (ILiveLinkClient* LiveLinkClient = LiveLinkControlRigUtilities::TryGetLiveLinkClient())
37   Объявляет — FLiveLinkSubjectFrameData FrameData;
38   Если (LiveLinkClient->EvaluateFrame_AnyThread(SubjectName, ULiveLinkAnimationRole::StaticClass(), FrameData))
40     Объявляет — FLiveLinkBlueprintDataStruct BlueprintStruct(FSubjectFrameHandle::StaticStruct(), &SubjectFrame);
41     Вызывает GetDefault<ULiveLinkAnimationRole>()->InitializeBlueprintData(FrameData, BlueprintStruct)
46 Если (bDrawDebug && ExecuteContext.GetDrawInterface() != nullptr)
```

<a id="sym-256104"></a>

## FRigUnit_LiveLinkGetTransformByName_Execute

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkRigUnits.cpp, строка 74 · function

```
FRigUnit_LiveLinkGetTransformByName_Execute()
```

AST · строки 74–94

```
77 Записывает в Transform значение FTransform::Identity
80 Объявляет — FLiveLinkTransform LiveLinkTransform;
81 Вызывает SubjectFrame.GetTransformByName(TransformName, LiveLinkTransform)
82 Выбор ветви — switch (Space)
84   Ветка ERigVMTransformSpace::GlobalSpace
85     Вызывает LiveLinkTransform.GetTransformRootSpace(Transform)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка ERigVMTransformSpace::LocalSpace
88     Вызывает LiveLinkTransform.GetTransformParentSpace(Transform)
89     Выходит из ближайшего цикла или switch — break;
90   Ветка default
91     Вызывает checkNoEntry()
92     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-256105"></a>

## FRigUnit_LiveLinkGetParameterValueByName_Execute

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkRigUnits.cpp, строка 96 · function

```
FRigUnit_LiveLinkGetParameterValueByName_Execute()
```

AST · строки 96–107

```
98 Объявляет — float NewValue;
99 Если (SubjectFrame.GetCurveValueByName(ParameterName, NewValue))
101   Записывает в Value значение NewValue
103 Иначе
105   Записывает в Value значение 0.0f
```

<a id="sym-256106"></a>

## FRigUnit_LiveLinkEvaluteFrameTransform_Execute

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkRigUnits.cpp, строка 109 · function

```
FRigUnit_LiveLinkEvaluteFrameTransform_Execute()
```

AST · строки 109–142

```
112 Записывает в Transform значение FTransform::Identity
115 Если (ILiveLinkClient* LiveLinkClient = LiveLinkControlRigUtilities::TryGetLiveLinkClient())
117   Объявляет — FLiveLinkSubjectFrameData FrameData;
118   Если (LiveLinkClient->EvaluateFrame_AnyThread(SubjectName, ULiveLinkTransformRole::StaticClass(), FrameData))
120     Объявляет — FLiveLinkTransformFrameData* TransformData = FrameData.FrameData.Cast<FLiveLinkTransformFrameData>();
121     Записывает в Transform значение TransformData->Transform
126 Если (bDrawDebug && ExecuteContext.GetDrawInterface() != nullptr)
```

<a id="sym-256107"></a>

## FRigUnit_LiveLinkEvaluateBasicValue_Execute

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Private/LiveLinkRigUnits.cpp, строка 144 · function

```
FRigUnit_LiveLinkEvaluateBasicValue_Execute()
```

AST · строки 144–168

```
147 Если (ILiveLinkClient* LiveLinkClient = LiveLinkControlRigUtilities::TryGetLiveLinkClient())
149   Объявляет — FLiveLinkSubjectFrameData FrameData;
150   Если (LiveLinkClient->EvaluateFrame_AnyThread(SubjectName, ULiveLinkBasicRole::StaticClass(), FrameData))
152     Объявляет — const FLiveLinkBaseStaticData* StaticData = FrameData.StaticData.Cast<FLiveLinkBaseStaticData>();
153     Если (StaticData)
155       Объявляет — const int32 FoundIndex = StaticData->PropertyNames.Find(PropertyName);
157       Если (FoundIndex != INDEX_NONE)
159         Объявляет — FLiveLinkBaseFrameData* BasicData = FrameData.FrameData.Cast<FLiveLinkBaseFrameData>();
160         Если (StaticData->PropertyNames.Num() == BasicData->PropertyValues.Num())
162           Записывает в Value значение BasicData->PropertyValues[FoundIndex]
```

<a id="sym-256108"></a>

## FLiveLinkControlRigModule::StartupModule

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkControlRig.h, строка 10 · prototype

```
void FLiveLinkControlRigModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-256109"></a>

## FLiveLinkControlRigModule::ShutdownModule

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkControlRig.h, строка 11 · prototype

```
void FLiveLinkControlRigModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0257.md#sym-256098)

<a id="sym-256110"></a>

## FRigUnit_LiveLinkEvaluateInputDeviceValue::RIGVM_METHOD

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkInputDeviceRigUnits.h, строка 21 · prototype

```
FRigUnit_LiveLinkEvaluateInputDeviceValue::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-256111"></a>

## LiveLinkControlRigUtilities::TryGetLiveLinkClient

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkRigUnits.h, строка 14 · prototype

```
ILiveLinkClient * LiveLinkControlRigUtilities::TryGetLiveLinkClient()
```

[Разбор связанной реализации](symbols-0257.md#sym-256102)

<a id="sym-256112"></a>

## FRigUnit_LiveLinkEvaluteFrameAnimation::RIGVM_METHOD

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkRigUnits.h, строка 35 · prototype

```
FRigUnit_LiveLinkEvaluteFrameAnimation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-256113"></a>

## FRigUnit_LiveLinkGetTransformByName::RIGVM_METHOD

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkRigUnits.h, строка 68 · prototype

```
FRigUnit_LiveLinkGetTransformByName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-256114"></a>

## FRigUnit_LiveLinkGetParameterValueByName::RIGVM_METHOD

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkRigUnits.h, строка 97 · prototype

```
FRigUnit_LiveLinkGetParameterValueByName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-256115"></a>

## FRigUnit_LiveLinkEvaluteFrameTransform::RIGVM_METHOD

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkRigUnits.h, строка 122 · prototype

```
FRigUnit_LiveLinkEvaluteFrameTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-256116"></a>

## FRigUnit_LiveLinkEvaluateBasicValue::RIGVM_METHOD

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/Public/LiveLinkRigUnits.h, строка 154 · prototype

```
FRigUnit_LiveLinkEvaluateBasicValue::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-256117"></a>

## ULiveLinkFaceImporterFactory::ULiveLinkFaceImporterFactory

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 30 · function

```
ULiveLinkFaceImporterFactory::ULiveLinkFaceImporterFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–40

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в bCreateNew значение false
34 Записывает в SupportedClass значение ULevelSequence::StaticClass()
36 Записывает в bEditorImport значение true
37 Записывает в bText значение true
39 Вызывает Formats.Add(TEXT("csv;Live Link Face recording"))
```

<a id="sym-256118"></a>

## ULiveLinkFaceImporterFactory::GetToolTip

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 42 · function

```
FText ULiveLinkFaceImporterFactory::GetToolTip() const
```

Возвращает результат NSLOCTEXT с аргументами "LiveLinkFaceImporter", "LiveLinkFaceImporterFactoryDescription", "CSV files saved by the Live Link Face iOS app.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает NSLOCTEXT("LiveLinkFaceImporter", "LiveLinkFaceImporterFactoryDescription", "CSV files saved by the Live Link Face iOS app.")
```

<a id="sym-256119"></a>

## ULiveLinkFaceImporterFactory::LoadCSV

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 47 · function

```
bool ULiveLinkFaceImporterFactory::LoadCSV(const FString & FileContent,TArray<FString> & KeyArray,TArray<FString> & LineArray,FString & OutLogMessage)
```

AST · строки 47–83

```
49 Если (FileContent.ParseIntoArrayLines(LineArray) > 1)
53   Если (FileContent.ParseIntoArrayLines(LineArray) < 2)
55     Записывает в OutLogMessage значение TEXT("The input CSV file contained no data.")
56     Возвращает false
61   Если (LineArray[0].ParseIntoArray(KeyArray, TEXT(",")) < 3)
63     Записывает в OutLogMessage значение TEXT("The input CSV file didn't include more than 2 columns.")
64     Возвращает false
66   Вызывает LineArray.RemoveAt(0)
69   Если (KeyArray[TIMECODE_COLUMN_INDEX] != TIMECODE_COLUMN_NAME)
71     Записывает в OutLogMessage значение FString::Format(TEXT("The input CSV file was poorly formatted : the first column should be \"Timecode\"."), { *TIMECODE_COLUMN_NAME })
72     Возвращает false
75   Если (KeyArray[BLENDSHAPECOUNT_COLUMN_INDEX] != BLENDSHAPECOUNT_COLUMN_NAME)
77     Записывает в OutLogMessage значение FString::Format(TEXT("The input CSV file was poorly formatted : the second column should be \"%s\"."), { *BLENDSHAPECOUNT_COLUMN_NAME })
78     Возвращает false
82 Возвращает true
```

<a id="sym-256120"></a>

## ULiveLinkFaceImporterFactory::CreateSubjectString

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 85 · function

```
FString ULiveLinkFaceImporterFactory::CreateSubjectString(const FString & InString)
```

AST · строки 85–123

```
88 Объявляет — FString SubjectString = InString;
91 Вызывает SubjectString.RemoveFromEnd("_cal")
92 Вызывает SubjectString.RemoveFromEnd("_raw")
93 Вызывает SubjectString.RemoveFromEnd("_neutral")
96 Объявляет — TArray<FString> TokenArray;
97 Если (SubjectString.ParseIntoArray(TokenArray, TEXT("_"), false) > 3)
100   Вызывает TokenArray.RemoveAt(0)
104   Цикл с условием — while (TokenArray.Num())
106     Объявляет — bool bIsNumeric = TokenArray[0].IsNumeric();
107     Вызывает TokenArray.RemoveAt(0)
109     Если (bIsNumeric)
110       Выходит из ближайшего цикла или switch — break;
113   Если (TokenArray.Num())
115     Записывает в SubjectString значение FString::Join(TokenArray, TEXT("_"))
121 Возвращает SubjectString.IsEmpty() ? InString : SubjectString
```

<a id="sym-256121"></a>

## ULiveLinkFaceImporterFactory::ParseTimecode

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 136 · function

```
bool ULiveLinkFaceImporterFactory::ParseTimecode(const FString & InTimecodeString,int32 & OutHours,int32 & OutMinutes,int32 & OutSeconds,double & OutFrames)
```

AST · строки 136–150

```
139 Объявляет — TArray<FString> TimecodeTokens;
140 Вызывает InTimecodeString.ParseIntoArray(TimecodeTokens, TEXT(":"))
141 Если (TimecodeTokens.Num() == 4)
143   Записывает в OutHours значение FCString::Atoi(*TimecodeTokens[0])
144   Записывает в OutMinutes значение FCString::Atoi(*TimecodeTokens[1])
145   Записывает в OutSeconds значение FCString::Atoi(*TimecodeTokens[2])
146   Записывает в OutFrames значение FCString::Atof(*TimecodeTokens[3])
147   Возвращает true
149 Возвращает false
```

<a id="sym-256122"></a>

## ULiveLinkFaceImporterFactory::InferFrameRate

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 164 · function

```
bool ULiveLinkFaceImporterFactory::InferFrameRate(const TArray<TArray<FString>> & InLineValuesArray,int8 & OutInferredFrameRate)
```

AST · строки 164–191

```
166 Объявляет — constexpr double Minimum60FPSFrameNumber = 30.0;
167 Объявляет — int8 InferredFrameRate = 30;
168 Перебор — for (const TArray<FString>& ValueArray : InLineValuesArray)
170   Если (TIMECODE_COLUMN_INDEX < ValueArray.Num())
172     Объявляет — int32 Hours;
173     Объявляет — int32 Minutes;
174     Объявляет — int32 Seconds;
175     Объявляет — double FrameNumber;
177     Если (!ParseTimecode(ValueArray[TIMECODE_COLUMN_INDEX], Hours, Minutes, Seconds, FrameNumber))
179       Возвращает false
182     Если (FrameNumber > Minimum60FPSFrameNumber)
184       Записывает в InferredFrameRate значение 60
189 Записывает в OutInferredFrameRate значение InferredFrameRate
190 Возвращает true
```

<a id="sym-256123"></a>

## ULiveLinkFaceImporterFactory::FactoryCanImport

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 193 · function

```
bool ULiveLinkFaceImporterFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 193–217

```
197 Объявляет — FString FileContent;
198 Если (FFileHelper::LoadFileToString(/*out*/ FileContent, *Filename))
200   Объявляет — TArray<FString> LineArray;
201   Объявляет — TArray<FString> KeyArray;
202   Объявляет — FString OutLogMessage;
204   Если (LoadCSV(FileContent, KeyArray, LineArray, OutLogMessage))
206     Возвращает true
208   Иначе
210     Вызывает UE_LOGF(LogLiveLinkFaceImporter, VeryVerbose, "%ls", *OutLogMessage)
211     Возвращает false
215 Вызывает UE_LOGF(LogLiveLinkFaceImporter, Error, "Unable to load the file '%ls'", *Filename)
216 Возвращает false
```

<a id="sym-256124"></a>

## ULiveLinkFaceImporterFactory::FactoryCreateText

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.cpp, строка 219 · function

```
UObject * ULiveLinkFaceImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST с фрагментами · строки 219–388

```
221 Объявляет — const FString FileContent = FString::ConstructFromPtrSize(Buffer, BufferEnd - Buffer);
222 Объявляет — TArray<FString> LineArray;
223 Объявляет — TArray<FString> KeyArray;
224 Объявляет — FString OutLogMessage;
227 Если (LoadCSV(FileContent, KeyArray, LineArray, OutLogMessage) == false)
229   Вызывает UE_LOGF(LogLiveLinkFaceImporter, Error, "%ls", *OutLogMessage)
230   Возвращает nullptr
233 Вызывает UE_LOGF(LogLiveLinkFaceImporter, Log, "Importing CSV file.")
236 Объявляет — FString SubjectString = CreateSubjectString(InName.ToString());
238 Вызывает UE_LOGF(LogLiveLinkFaceImporter, Verbose, "Using subject name '%ls'.", *SubjectString)
240 Объявляет — FName SubjectName(SubjectString);
241 Объявляет — UClass* SubjectRole = ULiveLinkBasicRole::StaticClass();
244 Объявляет — ULevelSequence* NewLevelSequence = NewObject<ULevelSequence>(InParent, InName, Flags | RF_Transactional);
245 Вызывает NewLevelSequence->Initialize()
248 Объявляет — const FFrameRate TickResolution = NewLevelSequence->GetMovieScene()->GetTickResolution();
251 Объявляет — UMovieSceneLiveLinkTrack* LiveLinkTrack = NewLevelSequence->GetMovieScene()->AddTrack<UMovieSceneLiveLinkTrack>();
252 Вызывает LiveLinkTrack->SetTrackRole(SubjectRole)
253 Вызывает LiveLinkTrack->SetPropertyNameAndPath(SubjectName, SubjectName.ToString())
256 Объявляет — UMovieSceneLiveLinkSection* MovieSceneSection = Cast<UMovieSceneLiveLinkSection>(LiveLinkTrack->CreateNewSection());
258 Вызывает MovieSceneSection->SetIsActive(false)
259 Вызывает LiveLinkTrack->AddSection(*MovieSceneSection)
261 Объявляет — FLiveLinkSubjectPreset SubjectPreset;
262 Вызывает SubjectPreset.Key.Source.Invalidate()
263 Записывает в SubjectPreset.Key.SubjectName значение SubjectName
264 Записывает в SubjectPreset.Role значение SubjectRole
265 Записывает в SubjectPreset.bEnabled значение true
268 Объявляет — FLiveLinkBaseStaticData BaseStaticData;
269 Перебор — for (const FString& Key : KeyArray)
271   Если ((Key != TIMECODE_COLUMN_NAME) && (Key != BLENDSHAPECOUNT_COLUMN_NAME))
273     Вызывает BaseStaticData.PropertyNames.Add(*Key)
278 Объявляет — TSharedPtr<FLiveLinkStaticDataStruct> StaticData = MakeShared<FLiveLinkStaticDataStruct>();
279 Вызывает StaticData->InitializeWith(&BaseStaticData)
280 Вызывает MovieSceneSection->Initialize(SubjectPreset, StaticData)
281 Вызывает MovieSceneSection->CreateChannelProxy()
284 Объявляет — TArray<TArray<FString>> LineValuesArray;
285 Вызывает LineValuesArray.Reserve(LineArray.Num())
286 Перебор — for (const FString& Line : LineArray)
288   Объявляет — TArray<FString> ValueArray;
289   Вызывает Line.ParseIntoArray(ValueArray, TEXT(","))
290   Вызывает LineValuesArray.Add(ValueArray)
294 Объявляет — int8 InferredFrameRate;
295 Если (!InferFrameRate(LineValuesArray, InferredFrameRate))
297   Вызывает UE_LOGF(LogLiveLinkFaceImporter, Warning, "Failed to infer frame rate from CSV file contents. Assuming 60 FPS.")
298   Записывает в InferredFrameRate значение 60
302 Вызывает NewLevelSequence->GetMovieScene()->SetDisplayRate(FFrameRate(InferredFrameRate, 1))
304 Объявляет — int32 LineNumber = 1;
305 Объявляет — int32 FrameCount = 0;
306 Объявляет — bool IsFirstFrame = true;
307 Перебор — for (const TArray<FString>& ValueArray : LineValuesArray)
310   Объявляет — int32 ValueCount = ValueArray.Num();
311   Если (ValueCount != KeyArray.Num())
313     Вызывает UE_LOGF(LogLiveLinkFaceImporter, Error, "Line %d did not contain the correct number of columns (found %d, expected %d). Aborting!", LineNumber, ValueCount, KeyArray.Num())
314     Выходит из ближайшего цикла или switch — break;
318   Объявляет — FLiveLinkBaseFrameData FrameData;
319   Объявляет — double SampleTime = 0.0;
321   Цикл — for (int32 Index = 0; Index < ValueArray.Num(); ++Index)
323     Если (Index == BLENDSHAPECOUNT_COLUMN_INDEX)
325       Переходит к следующей итерации — continue;
327     Иначе
327       Если (Index == TIMECODE_COLUMN_INDEX)
329         Объявляет — int32 Hours;
330         Объявляет — int32 Minutes;
331         Объявляет — int32 Seconds;
332         Объявляет — double Frames;
333         Если (ParseTimecode(ValueArray[Index], Hours, Minutes, Seconds, Frames))
335           Записывает в SampleTime значение double(Hours * 60 * 60 + Minutes * 60 + Seconds) + Frames / static_cast<double>(InferredFrameRate)
336           Объявляет — FTimecode Timecode = FTimecode(SampleTime, FFrameRate(InferredFrameRate,1), false);
339           Если (IsFirstFrame)
341             Записывает в MovieSceneSection->TimecodeSource значение FMovieSceneTimecodeSource(Timecode)
342             Записывает в IsFirstFrame значение false
345         Иначе
347           Вызывает UE_LOGF(LogLiveLinkFaceImporter, Error, "Line %d contained a malformed timecode (Should be of format hh:mm:ss:frame.zzz). Skipping!", LineNumber)
348           Выходит из ближайшего цикла или switch — break;
351       Иначе
354         Вызывает FrameData.PropertyValues.Add(FCString::Atof(*ValueArray[Index]))
359   Объявляет — FLiveLinkFrameDataStruct Frame;
360   Вызывает Frame.InitializeWith(&FrameData)
362   Вызывает MovieSceneSection->RecordFrame((SampleTime * TickResolution).FloorToFrame(), MoveTemp(Frame))
365   Операция — FrameCount++
366   Операция — LineNumber++
371 Объявляет — FKeyDataOptimizationParams Params;
372 Записывает в Params.bAutoSetInterpolation значение true
374 Вызывает MovieSceneSection->FinalizeSection(false, Params)
376 Объявляет — TOptional<TRange<FFrameNumber>> DefaultSectionLength = MovieSceneSection->GetAutoSizeRange();
377 Если (DefaultSectionLength.IsSet())
379   Вызывает MovieSceneSection->SetRange(DefaultSectionLength.GetValue())
380   Вызывает NewLevelSequence->GetMovieScene()->SetPlaybackRange(DefaultSectionLength.GetValue())
382 Вызывает MovieSceneSection->SetIsActive(true)
385 Вызывает UE_LOGF(LogLiveLinkFaceImporter, Log, "Successfully imported %d frames.", FrameCount)
387 Возвращает NewLevelSequence
```

<a id="sym-256125"></a>

## ULiveLinkFaceImporterFactory::GetToolTip

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.h, строка 17 · prototype

```
FText ULiveLinkFaceImporterFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256118)

Комментарий исходника

```
UFactory interface
```

<a id="sym-256126"></a>

## ULiveLinkFaceImporterFactory::FactoryCanImport

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.h, строка 18 · prototype

```
bool ULiveLinkFaceImporterFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0257.md#sym-256123)

<a id="sym-256127"></a>

## ULiveLinkFaceImporterFactory::FactoryCreateText

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.h, строка 19 · prototype

```
UObject * ULiveLinkFaceImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0257.md#sym-256124)

<a id="sym-256128"></a>

## ULiveLinkFaceImporterFactory::LoadCSV

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.h, строка 23 · prototype

```
bool ULiveLinkFaceImporterFactory::LoadCSV(const FString & FileContent,TArray<FString> & KeyArray,TArray<FString> & LineArray,FString & OutLogMessage)
```

[Разбор связанной реализации](symbols-0257.md#sym-256119)

<a id="sym-256129"></a>

## ULiveLinkFaceImporterFactory::CreateSubjectString

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.h, строка 24 · prototype

```
FString ULiveLinkFaceImporterFactory::CreateSubjectString(const FString & InName)
```

[Разбор связанной реализации](symbols-0257.md#sym-256120)

<a id="sym-256130"></a>

## ULiveLinkFaceImporterFactory::ParseTimecode

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.h, строка 25 · prototype

```
bool ULiveLinkFaceImporterFactory::ParseTimecode(const FString & InTimecodeString,int32 & OutHours,int32 & OutMinutes,int32 & OutSeconds,double & OutFrames)
```

[Разбор связанной реализации](symbols-0257.md#sym-256121)

<a id="sym-256131"></a>

## ULiveLinkFaceImporterFactory::InferFrameRate

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterFactory.h, строка 26 · prototype

```
bool ULiveLinkFaceImporterFactory::InferFrameRate(const TArray<TArray<FString>> & InLineValuesArray,int8 & OutInferredFrameRate)
```

[Разбор связанной реализации](symbols-0257.md#sym-256122)

<a id="sym-256132"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkFaceImporter,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-256133"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkFaceImporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-256134"></a>

## FLiveLinkFaceImporterModule::StartupModule

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterModule.cpp, строка 18 · function

```
void FLiveLinkFaceImporterModule::StartupModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-256135"></a>

## FLiveLinkFaceImporterModule::ShutdownModule

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterModule.cpp, строка 22 · function

```
void FLiveLinkFaceImporterModule::ShutdownModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-256136"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/Private/LiveLinkFaceImporterModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FLiveLinkFaceImporterModule,LiveLinkFaceImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-256137"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkOpenVR)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-256138"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FLiveLinkOpenVRModule,LiveLinkOpenVR)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-256139"></a>

## FLiveLinkOpenVRModule::StartupModule

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.cpp, строка 18 · function

```
void FLiveLinkOpenVRModule::StartupModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-256140"></a>

## FLiveLinkOpenVRModule::ShutdownModule

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.cpp, строка 23 · function

```
void FLiveLinkOpenVRModule::ShutdownModule()
```

AST · строки 23–32

```
25 Если (VrSystem)
27   Вызывает vr::VR_Shutdown()
28   Записывает в VrSystem значение nullptr
31 Вызывает UnloadOpenVRLibrary()
```

<a id="sym-256141"></a>

## FLiveLinkOpenVRModule::GetVrSystem

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.cpp, строка 35 · function

```
vr::IVRSystem * FLiveLinkOpenVRModule::GetVrSystem()
```

AST · строки 35–46

```
37 Если (!VrSystem)
39   Если (!LoadOpenVRLibrary())
41     Вызывает UE_LOGFMT(LogLiveLinkOpenVR, Error, "Failed to initialize OpenVR.")
45 Возвращает VrSystem
```

<a id="sym-256142"></a>

## FLiveLinkOpenVRModule::LoadOpenVRLibrary

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.cpp, строка 49 · function

```
bool FLiveLinkOpenVRModule::LoadOpenVRLibrary()
```

AST · строки 49–102

```
51 Объявляет — const FString PluginBaseDir = IPluginManager::Get().FindPlugin(TEXT("LiveLinkOpenVR"))->GetBaseDir();
53 Объявляет — const TCHAR* const OpenVRSdkVer = TEXT("OpenVRv1_5_17");
54 Объявляет — FString OpenVRSdkRoot = FString::Printf(TEXT("%s/Source/ThirdParty/OpenVR/%s"), *PluginBaseDir, OpenVRSdkVer);
56 Ветка препроцессора — #if PLATFORM_WINDOWS
57   Объявляет — FString VROverridePath = FPlatformMisc::GetEnvironmentVariable(TEXT("VR_OVERRIDE"));
58   Если (VROverridePath.Len() > 0)
60     Записывает в OpenVRSdkRoot значение VROverridePath
63   Объявляет — const FString OpenVRDLLDir = FPaths::Combine(OpenVRSdkRoot, "bin", "win64");
64   Вызывает FPlatformProcess::PushDllDirectory(*OpenVRDLLDir)
65   Записывает в OpenVRDLLHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(OpenVRDLLDir, "openvr_api.dll"))
66   Вызывает FPlatformProcess::PopDllDirectory(*OpenVRDLLDir)
67   Ветка препроцессора — #elif PLATFORM_MAC
68     Объявляет — const FString OpenVRDLLDir = FPaths::Combine(OpenVRSdkRoot, "bin", "osx32");
69     Записывает в OpenVRDLLHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(OpenVRDllDir, "libopenvr_api.dylib"))
70     Ветка препроцессора — #elif PLATFORM_LINUX
71       Объявляет — const FString OpenVRDllDir = FPaths::Combine(OpenVRSdkRoot, "bin", "linux64");
72       Записывает в OpenVRDLLHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(OpenVRDllDir, "libopenvr_api.so"))
73       Ветка препроцессора — #else
74         Операция — #error "OpenVR is not supported for this platform."
77 Если (!OpenVRDLLHandle)
79   Вызывает UE_LOGFMT(LogLiveLinkOpenVR, Log, "Failed to load OpenVR library.")
80   Возвращает false
83 Объявляет — vr::EVRInitError VrInitError = vr::VRInitError_None;
84 Записывает в VrSystem значение vr::VR_Init(&VrInitError, vr::VRApplication_Other)
86 Если (VrInitError != vr::VRInitError_None)
88   Записывает в VrSystem значение nullptr
89   Вызывает UnloadOpenVRLibrary()
90   Возвращает false
93 Объявляет — FString ManifestPath = FPaths::Combine(PluginBaseDir, "Config", "livelinkopenvr_action_manifest.json");
94 Записывает в ManifestPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ManifestPath)
95 Объявляет — const vr::EVRInputError InputError = vr::VRInput()->SetActionManifestPath(TCHAR_TO_UTF8(*ManifestPath));
96 Если (InputError != vr::EVRInputError::VRInputError_None)
98   Вызывает UE_LOGFMT(LogLiveLinkOpenVR, Error, "IVRInput::SetActionManifestPath failed with result {InputError}", InputError)
101 Возвращает true
```

<a id="sym-256143"></a>

## FLiveLinkOpenVRModule::UnloadOpenVRLibrary

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.cpp, строка 105 · function

```
bool FLiveLinkOpenVRModule::UnloadOpenVRLibrary()
```

AST · строки 105–120

```
107 Если (VrSystem)
109   Вызывает vr::VR_Shutdown()
110   Записывает в VrSystem значение nullptr
113 Если (OpenVRDLLHandle)
115   Вызывает FPlatformProcess::FreeDllHandle(OpenVRDLLHandle)
116   Записывает в OpenVRDLLHandle значение nullptr
119 Возвращает true
```

<a id="sym-256144"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkOpenVR,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-256145"></a>

## FLiveLinkOpenVRModule::Get

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.h, строка 20 · function

```
FLiveLinkOpenVRModule & FLiveLinkOpenVRModule::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::Get().LoadModuleChecked<FLiveLinkOpenVRModule>(TEXT("LiveLinkOpenVR"))
```

<a id="sym-256146"></a>

## FLiveLinkOpenVRModule::StartupModule

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.h, строка 25 · prototype

```
void FLiveLinkOpenVRModule::StartupModule()
```

[Разбор связанной реализации](symbols-0257.md#sym-256139)

<a id="sym-256147"></a>

## FLiveLinkOpenVRModule::ShutdownModule

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.h, строка 26 · prototype

```
void FLiveLinkOpenVRModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0257.md#sym-256140)

<a id="sym-256148"></a>

## FLiveLinkOpenVRModule::GetVrSystem

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.h, строка 28 · prototype

```
vr::IVRSystem * FLiveLinkOpenVRModule::GetVrSystem()
```

[Разбор связанной реализации](symbols-0257.md#sym-256141)

<a id="sym-256149"></a>

## FLiveLinkOpenVRModule::LoadOpenVRLibrary

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.h, строка 31 · prototype

```
bool FLiveLinkOpenVRModule::LoadOpenVRLibrary()
```

[Разбор связанной реализации](symbols-0257.md#sym-256142)

<a id="sym-256150"></a>

## FLiveLinkOpenVRModule::UnloadOpenVRLibrary

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRModule.h, строка 32 · prototype

```
bool FLiveLinkOpenVRModule::UnloadOpenVRLibrary()
```

[Разбор связанной реализации](symbols-0257.md#sym-256143)

<a id="sym-256151"></a>

## __anon95db6e050111::ToFMatrix

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 25 · function

```
FMatrix __anon95db6e050111::ToFMatrix(const vr::HmdMatrix34_t & tm)
```

AST · строки 25–34

```
28 Возвращает FMatrix( FPlane(tm.m[0][0], tm.m[1][0], tm.m[2][0], 0.0f), FPlane(tm.m[0][1], tm.m[1][1], tm.m[2][1], 0.0f), FPlane(tm.m[0][2], tm.m[1][2], tm.m[2][2], 0.0f), FPlane(tm.m[0][3], tm.m[1][3], tm.m[2][3], 1.0f) )
```

<a id="sym-256152"></a>

## __anon95db6e050111::ToFMatrix

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 36 · function

```
FMatrix __anon95db6e050111::ToFMatrix(const vr::HmdMatrix44_t & tm)
```

AST · строки 36–45

```
39 Возвращает FMatrix( FPlane(tm.m[0][0], tm.m[1][0], tm.m[2][0], tm.m[3][0]), FPlane(tm.m[0][1], tm.m[1][1], tm.m[2][1], tm.m[3][1]), FPlane(tm.m[0][2], tm.m[1][2], tm.m[2][2], tm.m[3][2]), FPlane(tm.m[0][3], tm.m[1][3], tm.m[2][3], tm.m[3][3]) )
```

<a id="sym-256153"></a>

## FLiveLinkOpenVRSource::FLiveLinkOpenVRSource

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 49 · function

```
FLiveLinkOpenVRSource::FLiveLinkOpenVRSource(const FLiveLinkOpenVRConnectionSettings & InConnectionSettings)
```

AST · строки 49–66

```
50 Инициализирует — : ConnectionSettings(InConnectionSettings) , SubjectNames(NAME_None)
53 Записывает в SourceStatus значение LOCTEXT("SourceStatus_NoData", "No data")
54 Записывает в SourceType значение LOCTEXT("SourceType_OpenVR", "OpenVR")
55 Записывает в SourceMachineName значение LOCTEXT("Source_MachineName", "Local OpenVR")
57 Объявляет — FLiveLinkOpenVRModule& Module = FLiveLinkOpenVRModule::Get();
58 Объявляет — vr::IVRSystem* VrSystem = Module.GetVrSystem();
59 Если (!VrSystem)
61   Вызывает UE_LOGF(LogLiveLinkOpenVR, Error, "LiveLinkOpenVRSource: Couldn't get IVRSystem")
62   Завершает вызов без значения
65 Записывает в DeferredStartDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveLinkOpenVRSource::Start)
```

<a id="sym-256154"></a>

## FLiveLinkOpenVRSource::~FLiveLinkOpenVRSource

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 69 · function

```
FLiveLinkOpenVRSource::~FLiveLinkOpenVRSource()
```

AST · строки 69–90

```
72 Если (DeferredStartDelegateHandle.IsValid())
74   Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
77 Если (Client)
79   Вызывает Client->OnLiveLinkSubjectAdded().Remove(OnSubjectAddedDelegate)
82 Вызывает Stop()
84 Если (Thread != nullptr)
86   Вызывает Thread->WaitForCompletion()
87   Операция — delete Thread
88   Записывает в Thread значение nullptr
```

<a id="sym-256155"></a>

## FLiveLinkOpenVRSource::ReceiveClient

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 93 · function

```
void FLiveLinkOpenVRSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 93–99

```
95 Записывает в Client значение InClient
96 Записывает в SourceGuid значение InSourceGuid
98 Записывает в OnSubjectAddedDelegate значение Client->OnLiveLinkSubjectAdded().AddRaw(this, &FLiveLinkOpenVRSource::OnLiveLinkSubjectAdded)
```

<a id="sym-256156"></a>

## FLiveLinkOpenVRSource::InitializeSettings

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 102 · function

```
void FLiveLinkOpenVRSource::InitializeSettings(ULiveLinkSourceSettings * InSettings)
```

AST · строки 102–111

```
104 Объявляет — ULiveLinkOpenVRSourceSettings* SourceSettings = Cast<ULiveLinkOpenVRSourceSettings>(InSettings);
105 Если (!ensure(SourceSettings))
107   Завершает вызов без значения
110 Записывает в LocalUpdateRateInHz_AnyThread значение SourceSettings->CommonSettings.LocalUpdateRateInHz
```

<a id="sym-256157"></a>

## FLiveLinkOpenVRSource::IsSourceStillValid

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 114 · function

```
bool FLiveLinkOpenVRSource::IsSourceStillValid() const
```

AST · строки 114–119

```
117 Объявляет — const bool bIsSourceValid = !bStopping && (Thread != nullptr);
118 Возвращает bIsSourceValid
```

<a id="sym-256158"></a>

## FLiveLinkOpenVRSource::RequestSourceShutdown

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 122 · function

```
bool FLiveLinkOpenVRSource::RequestSourceShutdown()
```

AST · строки 122–127

```
124 Вызывает Stop()
126 Возвращает true
```

<a id="sym-256159"></a>

## FLiveLinkOpenVRSource::GetSettingsClass

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 130 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkOpenVRSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkOpenVRSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает ULiveLinkOpenVRSourceSettings::StaticClass()
```

<a id="sym-256160"></a>

## FLiveLinkOpenVRSource::Start

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 136 · function

```
void FLiveLinkOpenVRSource::Start()
```

AST · строки 136–150

```
138 Вызывает check(DeferredStartDelegateHandle.IsValid())
140 Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
141 Вызывает DeferredStartDelegateHandle.Reset()
143 Записывает в SourceStatus значение LOCTEXT("SourceStatus_Receiving", "Receiving")
145 Объявляет — static std::atomic<int32> ReceiverIndex = 0;
146 Записывает в ThreadName значение "LiveLinkOpenVR Receiver "
147 Вызывает ThreadName.AppendInt(++ReceiverIndex)
149 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-256161"></a>

## FLiveLinkOpenVRSource::Stop

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 153 · function

```
void FLiveLinkOpenVRSource::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в bStopping значение true
```

<a id="sym-256162"></a>

## FLiveLinkOpenVRSource::Run

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 182 · function

```
uint32 FLiveLinkOpenVRSource::Run()
```

AST с фрагментами · строки 182–500

```
184 Объявляет — TArray<FOpenVRInputAction> Actions = { { "LeftAnalog_2D", FOpenVRInputAction::Analog2D, &FLiveLinkGamepadInputDeviceFrameData::LeftAnalogX, &FLiveLinkGamepadInputDeviceFrameData::LeftAnalogY }, { "RightAnalog_2D", FOpenVRInputAction::Analog2D, &FLiveLinkGamepadInputDeviceFrameData::RightAnalogX, &FLiveLinkGamepadInputDeviceFrameData::RightAnalogY }, { "SpecialLeft_2D", FOpenVRInputAction::Analog2D, &FLiveLinkGamepadInputDeviceFrameData::SpecialLeft_X, &FLiveLinkGamepadInputDeviceFrameData::SpecialLeft_Y }, { "LeftStick_2D", FOpenVRInputAction::Analog2D, &FLiveLinkGamepadInputDeviceFrameData::LeftStickRight, &FLiveLinkGamepadInputDeviceFrameData::LeftStickUp }, { "RightStick_2D", FOpenVRInputAction::Analog2D, &FLiveLinkGamepadInputDeviceFrameData::RightStickRight, &FLiveLinkGamepadInputDeviceFrameData::RightStickUp }, // All actions delcared in the manifest are listed below. // Most are 1D/float actions, but the few that are commented // out are the ones that have been combined into 2D axes above. #define DECLARE_VECTOR1_ACTION(ActionNameToken) \ { UE_STRINGIZE(ActionNameToken), FOpenVRInputAction::Analog1D, \ &FLiveLinkGamepadInputDeviceFrameData::ActionNameToken }, //DECLARE_VECTOR1_ACTION(LeftAnalogX) //DECLARE_VECTOR1_ACTION(LeftAnalogY) //DECLARE_VECTOR1_ACTION(RightAnalogX) //DECLARE_VECTOR1_ACTION(RightAnalogY) DECLARE_VECTOR1_ACTION(LeftTriggerAnalog) DECLARE_VECTOR1_ACTION(RightTriggerAnalog) DECLARE_VECTOR1_ACTION(LeftThumb) DECLARE_VECTOR1_ACTION(RightThumb) DECLARE_VECTOR1_ACTION(SpecialLeft) //DECLARE_VECTOR1_ACTION(SpecialLeft_X) //DECLARE_VECTOR1_ACTION(SpecialLeft_Y) DECLARE_VECTOR1_ACTION(SpecialRight) DECLARE_VECTOR1_ACTION(FaceButtonBottom) DECLARE_VECTOR1_ACTION(FaceButtonRight) DECLARE_VECTOR1_ACTION(FaceButtonLeft) DECLARE_VECTOR1_ACTION(FaceButtonTop) DECLARE_VECTOR1_ACTION(LeftShoulder) DECLARE_VECTOR1_ACTION(RightShoulder) DECLARE_VECTOR1_ACTION(LeftTriggerThreshold) DECLARE_VECTOR1_ACTION(RightTriggerThreshold) DECLARE_VECTOR1_ACTION(DPadUp) DECLARE_VECTOR1_ACTION(DPadDown) DECLARE_VECTOR1_ACTION(DPadRight) DECLARE_VECTOR1_ACTION(DPadLeft) //DECLARE_VECTOR1_ACTION(LeftStickUp) DECLARE_VECTOR1_ACTION(LeftStickDown) //DECLARE_VECTOR1_ACTION(LeftStickRight) DECLARE_VECTOR1_ACTION(LeftStickLeft) //DECLARE_VECTOR1_ACTION(RightStickUp) DECLARE_VECTOR1_ACTION(RightStickDown) //DECLARE_VECTOR1_ACTION(RightStickRight) DECLARE_VECTOR1_ACTION(RightStickLeft) #undef DECLARE_VECTOR1_ACTION };
244 Объявляет — FLiveLinkOpenVRModule& Module = FLiveLinkOpenVRModule::Get();
245 Объявляет — vr::IVRSystem* VrSystem = Module.GetVrSystem();
246 Объявляет — vr::IVRInput* VrInput = vr::VRInput();
248 Объявляет — const char* const ActionSetPath = "/actions/LiveLinkGamepadInputDevice";
249 Объявляет — vr::VRActionSetHandle_t ActionSet = vr::k_ulInvalidActionSetHandle;
250 Объявляет — vr::EVRInputError InputError = VrInput->GetActionSetHandle(ActionSetPath, &ActionSet);
251 Если (InputError != vr::VRInputError_None)
253   Вызывает UE_LOGFMT(LogLiveLinkOpenVR, Error, "IVRInput::GetActionSetHandle failed with result {InputError}", InputError)
254   Записывает в ActionSet значение vr::k_ulInvalidActionSetHandle
256 Иначе
258   Перебор — for (FOpenVRInputAction& Action : Actions)
260     Объявляет — constexpr int32 MaxPathLen = 256;
261     Объявляет — TAnsiStringBuilder<MaxPathLen> ActionPath;
262     Вызывает ActionPath.Appendf("%s/in/%S", ActionSetPath, *Action.ActionName.ToString())
263     Записывает в InputError значение VrInput->GetActionHandle(*ActionPath, &Action.Handle)
264     Если (InputError != vr::VRInputError_None)
266       Вызывает UE_LOGFMT(LogLiveLinkOpenVR, Error, "IVRInput::GetActionHandle for '{ActionPath}' failed with result {InputError}", *ActionPath, InputError)
267       Записывает в Action.Handle значение vr::k_ulInvalidActionHandle
272 Объявляет — static const FName InputSubjectName("OpenVRInput");
273 Вызывает Client->PushSubjectStaticData_AnyThread({ SourceGuid, InputSubjectName }, ULiveLinkInputDeviceRole::StaticClass(), FLiveLinkStaticDataStruct(FLiveLinkGamepadInputDeviceStaticData::StaticStruct()))
276 Объявляет — TStaticArray<vr::TrackedDevicePose_t, vr::k_unMaxTrackedDeviceCount> Poses;
277 Объявляет — TStringBuilder<256> StringBuilder;
279 Объявляет — double LastFrameTimeSec = -DBL_MAX;
280 Цикл с условием — while (!bStopping)
283   Объявляет — const double FrameIntervalSec = 1.0 / LocalUpdateRateInHz_AnyThread;
284   Объявляет — const double TimeNowSec = FPlatformTime::Seconds();
285   Если (TimeNowSec >= (LastFrameTimeSec + FrameIntervalSec))
287     Записывает в LastFrameTimeSec значение TimeNowSec
289     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TOptional<FQualifiedFrameTime> CurrentFrameTime = FAppTime::Get_UnsafeNoCheck().CurrentFrameTime;
291     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Update poses. VrSystem->GetDeviceToAbsoluteTrackingPose( vr::ETrackingUniverseOrigin::TrackingUniverseStanding, 0.0f, Poses.GetData(), Poses.Num() );
302     Объявляет — vr::VRActiveActionSet_t ActiveSet = { 0 };
303     Записывает в ActiveSet.ulActionSet значение ActionSet
304     Вызывает VrInput->UpdateActionState(&ActiveSet, sizeof(ActiveSet), 1)
307     Цикл — for (int32 DeviceIdx = 0; DeviceIdx < Poses.Num(); ++DeviceIdx)
309       Объявляет — const vr::TrackedDevicePose_t& Pose = Poses[DeviceIdx];
310       Если (!Pose.bDeviceIsConnected)
312         Переходит к следующей итерации — continue;
315       Объявляет — FName SubjectName = SubjectNames[DeviceIdx];
318       Если (SubjectName == NAME_None)
320         Вызывает StringBuilder.Reset()
322         Объявляет — const vr::ETrackedDeviceClass DeviceClass = VrSystem->GetTrackedDeviceClass(DeviceIdx);
323         Выбор ветви — switch (DeviceClass)
325           Ветка vr::TrackedDeviceClass_HMD
326             Если (!ConnectionSettings.bTrackHMDs)
328               Переходит к следующей итерации — continue;
331             Операция — StringBuilder << TEXT("HMD")
332             Выходит из ближайшего цикла или switch — break;
334           Ветка vr::TrackedDeviceClass_Controller
335             Если (!ConnectionSettings.bTrackControllers)
337               Переходит к следующей итерации — continue;
340             Операция — StringBuilder << TEXT("Controller")
341             Выходит из ближайшего цикла или switch — break;
343           Ветка vr::TrackedDeviceClass_GenericTracker
344             Если (!ConnectionSettings.bTrackTrackers)
346               Переходит к следующей итерации — continue;
349             Операция — StringBuilder << TEXT("Tracker")
350             Выходит из ближайшего цикла или switch — break;
352           Ветка vr::TrackedDeviceClass_TrackingReference
353             Если (!ConnectionSettings.bTrackTrackingReferences)
355               Переходит к следующей итерации — continue;
358             Операция — StringBuilder << TEXT("TrackingRef")
359             Выходит из ближайшего цикла или switch — break;
361           Ветка default
362             Операция — StringBuilder << TEXT("Other")
363             Выходит из ближайшего цикла или switch — break;
366         Операция — StringBuilder << TEXT("_")
368         Объявляет — char SerialNumBuf[128] = { 0 };
369         Вызывает VrSystem->GetStringTrackedDeviceProperty(DeviceIdx, vr::Prop_SerialNumber_String, SerialNumBuf, sizeof(SerialNumBuf))
370         Операция — StringBuilder << SerialNumBuf
372         Записывает в SubjectName значение SubjectNames[DeviceIdx] = FName(StringBuilder.ToString())
376         Если (!Client->GetSubjects(true, true).Contains(FLiveLinkSubjectKey(SourceGuid, SubjectName)))
378           Вызывает SubjectsToRebroadcast.Add(SubjectName)
381         Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkTransformStaticData::StaticStruct());
382         Вызывает Client->PushSubjectStaticData_AnyThread({SourceGuid, SubjectName}, ULiveLinkTransformRole::StaticClass(), MoveTemp(StaticData))
386       Если (Pose.bPoseIsValid)
389         Объявляет — const FMatrix PoseMatrix = ToFMatrix(Pose.mDeviceToAbsoluteTracking);
390         Объявляет — const FQuat PoseOrientation(PoseMatrix);
391         Объявляет — const FVector PosePosition(PoseMatrix.M[3][0], PoseMatrix.M[3][1], PoseMatrix.M[3][2]);
394         Объявляет — const double MetersToUnrealUnits = 100.0;
395         Объявляет — const FTransform PoseTransform( FQuat(-PoseOrientation.Z, PoseOrientation.X, PoseOrientation.Y, -PoseOrientation.W), FVector(-PosePosition.Z, PosePosition.X, PosePosition.Y) * MetersToUnrealUnits );
400         Объявляет — FLiveLinkFrameDataStruct TransformStruct(FLiveLinkTransformFrameData::StaticStruct());
401         Объявляет — FLiveLinkTransformFrameData* TransformFrameData = TransformStruct.Cast<FLiveLinkTransformFrameData>();
403         Записывает в TransformFrameData->WorldTime значение TimeNowSec
404         Если (CurrentFrameTime)
406           Записывает в TransformFrameData->MetaData.SceneTime значение *CurrentFrameTime
409         Записывает в TransformFrameData->Transform значение PoseTransform
411         Вызывает Send(MoveTemp(TransformStruct), SubjectName)
416     Объявляет — FLiveLinkFrameDataStruct InputStruct(FLiveLinkGamepadInputDeviceFrameData::StaticStruct());
417     Объявляет — FLiveLinkGamepadInputDeviceFrameData* InputFrameData = InputStruct.Cast<FLiveLinkGamepadInputDeviceFrameData>();
419     Записывает в InputFrameData->WorldTime значение TimeNowSec
420     Если (CurrentFrameTime)
422       Записывает в InputFrameData->MetaData.SceneTime значение *CurrentFrameTime
425     Перебор — for (FOpenVRInputAction& Action : Actions)
428       Выбор ветви — switch (Action.ActionType)
430         Ветка FOpenVRInputAction::Digital
432           Объявляет — const vr::VRInputValueHandle_t Unrestricted = vr::k_ulInvalidInputValueHandle;
433           Записывает в InputError значение VrInput->GetDigitalActionData(Action.Handle, &Action.LastActionData.Digital, sizeof(Action.LastActionData.Digital), Unrestricted)
437           Выходит из ближайшего цикла или switch — break;
440         Ветка FOpenVRInputAction::Analog1D
441         Ветка FOpenVRInputAction::Analog2D
443           Объявляет — const vr::VRInputValueHandle_t Unrestricted = vr::k_ulInvalidInputValueHandle;
444           Записывает в InputError значение VrInput->GetAnalogActionData(Action.Handle, &Action.LastActionData.Analog, sizeof(Action.LastActionData.Analog), Unrestricted)
448           Выходит из ближайшего цикла или switch — break;
451         Ветка default
452           Вызывает checkNoEntry()
455       Если (InputError != vr::VRInputError_None)
457         Вызывает UE_LOGFMT(LogLiveLinkOpenVR, Error, "IVRInput::Get*ActionData for '{ActionName}' failed with result {InputError}", Action.ActionName, InputError)
460         Переходит к следующей итерации — continue;
463       Выбор ветви — switch (Action.ActionType)
465         Ветка FOpenVRInputAction::Digital
467           Объявляет — float& DestField = InputFrameData->**Action.OutputFieldX;
468           Записывает в DestField значение Action.LastActionData.Digital.bState ? 1.0f : 0.0f
469           Выходит из ближайшего цикла или switch — break;
472         Ветка FOpenVRInputAction::Analog1D
474           Объявляет — float& DestFieldX = InputFrameData->**Action.OutputFieldX;
475           Записывает в DestFieldX значение Action.LastActionData.Analog.x
476           Выходит из ближайшего цикла или switch — break;
479         Ветка FOpenVRInputAction::Analog2D
481           Объявляет — float& DestFieldX = InputFrameData->**Action.OutputFieldX;
482           Объявляет — float& DestFieldY = InputFrameData->**Action.OutputFieldY;
483           Записывает в DestFieldX значение Action.LastActionData.Analog.x
484           Записывает в DestFieldY значение Action.LastActionData.Analog.y
485           Выходит из ближайшего цикла или switch — break;
488         Ветка default
489           Вызывает checkNoEntry()
493     Вызывает Send(MoveTemp(InputStruct), InputSubjectName)
496   Вызывает FPlatformProcess::Sleep(0.001f)
499 Возвращает 0
```

<a id="sym-256163"></a>

## FLiveLinkOpenVRSource::Send

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 503 · function

```
void FLiveLinkOpenVRSource::Send(FLiveLinkFrameDataStruct && InFrameData,FName InSubjectName)
```

AST · строки 503–511

```
505 Если (bStopping || (Client == nullptr))
507   Завершает вызов без значения
510 Вызывает Client->PushSubjectFrameData_AnyThread({ SourceGuid, InSubjectName }, MoveTemp(InFrameData))
```

<a id="sym-256164"></a>

## FLiveLinkOpenVRSource::OnLiveLinkSubjectAdded

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.cpp, строка 514 · function

```
void FLiveLinkOpenVRSource::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 514–525

```
517 Если (SubjectsToRebroadcast.Contains(InSubjectKey.SubjectName))
519   Объявляет — ULiveLinkSubjectSettings* SubjectSettings = Cast<ULiveLinkSubjectSettings>(Client->GetSubjectSettings(InSubjectKey));
520   Если (SubjectSettings)
522     Записывает в SubjectSettings->bRebroadcastSubject значение true
```

<a id="sym-256165"></a>

## FLiveLinkOpenVRSource::FLiveLinkOpenVRSource

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 17 · prototype

```
FLiveLinkOpenVRSource::FLiveLinkOpenVRSource(const FLiveLinkOpenVRConnectionSettings & InConnectionSettings)
```

[Разбор связанной реализации](symbols-0257.md#sym-256153)

<a id="sym-256166"></a>

## FLiveLinkOpenVRSource::~FLiveLinkOpenVRSource

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 19 · prototype

```
FLiveLinkOpenVRSource::~FLiveLinkOpenVRSource()
```

[Разбор связанной реализации](symbols-0257.md#sym-256154)

<a id="sym-256167"></a>

## FLiveLinkOpenVRSource::ReceiveClient

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 22 · prototype

```
void FLiveLinkOpenVRSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0257.md#sym-256155)

Комментарий исходника

```
~ Begin ILiveLinkSource interface
```

<a id="sym-256168"></a>

## FLiveLinkOpenVRSource::InitializeSettings

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 23 · prototype

```
void FLiveLinkOpenVRSource::InitializeSettings(ULiveLinkSourceSettings * InSettings)
```

[Разбор связанной реализации](symbols-0257.md#sym-256156)

<a id="sym-256169"></a>

## FLiveLinkOpenVRSource::Update

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 24 · function

```
void FLiveLinkOpenVRSource::Update()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-256170"></a>

## FLiveLinkOpenVRSource::IsSourceStillValid

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 26 · prototype

```
bool FLiveLinkOpenVRSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256157)

<a id="sym-256171"></a>

## FLiveLinkOpenVRSource::RequestSourceShutdown

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 28 · prototype

```
bool FLiveLinkOpenVRSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0257.md#sym-256158)

<a id="sym-256172"></a>

## FLiveLinkOpenVRSource::GetSourceType

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 30 · function

```
FText FLiveLinkOpenVRSource::GetSourceType() const
```

AST · строки 30–30

```
30 Возвращает SourceType
```

<a id="sym-256173"></a>

## FLiveLinkOpenVRSource::GetSourceMachineName

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 31 · function

```
FText FLiveLinkOpenVRSource::GetSourceMachineName() const
```

AST · строки 31–31

```
31 Возвращает SourceMachineName
```

<a id="sym-256174"></a>

## FLiveLinkOpenVRSource::GetSourceStatus

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 32 · function

```
FText FLiveLinkOpenVRSource::GetSourceStatus() const
```

AST · строки 32–32

```
32 Возвращает SourceStatus
```

<a id="sym-256175"></a>

## FLiveLinkOpenVRSource::GetSettingsClass

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 34 · prototype

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkOpenVRSource::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256159)

<a id="sym-256176"></a>

## FLiveLinkOpenVRSource::Init

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 38 · function

```
bool FLiveLinkOpenVRSource::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-256177"></a>

## FLiveLinkOpenVRSource::Run

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 39 · prototype

```
uint32 FLiveLinkOpenVRSource::Run()
```

[Разбор связанной реализации](symbols-0257.md#sym-256162)

<a id="sym-256178"></a>

## FLiveLinkOpenVRSource::Start

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 40 · prototype

```
void FLiveLinkOpenVRSource::Start()
```

[Разбор связанной реализации](symbols-0257.md#sym-256160)

<a id="sym-256179"></a>

## FLiveLinkOpenVRSource::Stop

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 41 · prototype

```
void FLiveLinkOpenVRSource::Stop()
```

[Разбор связанной реализации](symbols-0257.md#sym-256161)

<a id="sym-256180"></a>

## FLiveLinkOpenVRSource::Exit

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 42 · function

```
void FLiveLinkOpenVRSource::Exit()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-256181"></a>

## FLiveLinkOpenVRSource::Send

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 45 · prototype

```
void FLiveLinkOpenVRSource::Send(FLiveLinkFrameDataStruct && InFrameData,FName InSubjectName)
```

[Разбор связанной реализации](symbols-0257.md#sym-256163)

<a id="sym-256182"></a>

## FLiveLinkOpenVRSource::OnLiveLinkSubjectAdded

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSource.h, строка 49 · prototype

```
void FLiveLinkOpenVRSource::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey InSubjectKey)
```

[Разбор связанной реализации](symbols-0257.md#sym-256164)

Комментарий исходника

```
Callback when the a livelink subject has been added
```

<a id="sym-256183"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLiveLinkOpenVRConnectionSettingsAccepted,FLiveLinkOpenVRConnectionSettings)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkOpenVRConnectionSettingsAccepted,FLiveLinkOpenVRConnectionSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-256184"></a>

## SLiveLinkOpenVRSourceFactory::SLATE_BEGIN_ARGS

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 24 · function

```
SLiveLinkOpenVRSourceFactory::SLATE_BEGIN_ARGS(SLiveLinkOpenVRSourceFactory)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-256185"></a>

## SLiveLinkOpenVRSourceFactory::SLATE_EVENT

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 25 · function

```
SLiveLinkOpenVRSourceFactory::SLATE_EVENT(FOnLiveLinkOpenVRConnectionSettingsAccepted,OnConnectionSettingsAccepted)
```

Границы Ctags · строки 25–62

```
30 Ветка препроцессора — #if WITH_EDITOR
31   Записывает в OnConnectionSettingsAccepted значение Args._OnConnectionSettingsAccepted
33   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
34   Объявляет — FDetailsViewArgs DetailArgs;
35   Записывает в DetailArgs.bAllowSearch значение false
36   Записывает в DetailArgs.bShowScrollBar значение false
38   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
40   Записывает в StructOnScope значение MakeShared<FStructOnScope>(FLiveLinkOpenVRConnectionSettings::StaticStruct())
41   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), &ConnectionSettings)
42   Записывает в StructureDetailsView значение PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructOnScope)
44   Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SLiveLinkOpenVRSourceFactory::OnSettingsAccepted) .Text(LOCTEXT("AddSource", "Add")) ] ]
```

<a id="sym-256186"></a>

## SLiveLinkOpenVRSourceFactory::OnSettingsAccepted

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 72 · function

```
FReply SLiveLinkOpenVRSourceFactory::OnSettingsAccepted()
```

AST · строки 72–80

```
74 Ветка препроцессора — #if WITH_EDITOR
75   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(&ConnectionSettings, StructOnScope->GetStructMemory())
76   Вызывает OnConnectionSettingsAccepted.ExecuteIfBound(ConnectionSettings)
79 Возвращает FReply::Handled()
```

<a id="sym-256187"></a>

## ULiveLinkOpenVRSourceFactory::GetSourceDisplayName

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 89 · function

```
FText ULiveLinkOpenVRSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "LiveLinkOpenVR Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LOCTEXT("SourceDisplayName", "LiveLinkOpenVR Source")
```

<a id="sym-256188"></a>

## ULiveLinkOpenVRSourceFactory::GetSourceTooltip

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 94 · function

```
FText ULiveLinkOpenVRSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Allows creation of multiple LiveLink sources using the OpenVR tracking system". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает LOCTEXT("SourceTooltip", "Allows creation of multiple LiveLink sources using the OpenVR tracking system")
```

<a id="sym-256189"></a>

## ULiveLinkOpenVRSourceFactory::BuildCreationPanel

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 99 · function

```
TSharedPtr<SWidget> ULiveLinkOpenVRSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 99–105

```
101 Возвращает SNew(SLiveLinkOpenVRSourceFactory) .OnConnectionSettingsAccepted(FOnLiveLinkOpenVRConnectionSettingsAccepted::CreateUObject( this, &ULiveLinkOpenVRSourceFactory::CreateSourceFromSettings, InOnLiveLinkSourceCreated ))
```

<a id="sym-256190"></a>

## ULiveLinkOpenVRSourceFactory::CreateSource

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 107 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkOpenVRSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 107–117

```
109 Объявляет — FLiveLinkOpenVRConnectionSettings ConnectionSettings;
110 Если (!ConnectionString.IsEmpty())
112   Вызывает FLiveLinkOpenVRConnectionSettings::StaticStruct()->ImportText( *ConnectionString, &ConnectionSettings, nullptr, PPF_None, GLog, TEXT("ULiveLinkOpenVRSourceFactory") )
116 Возвращает MakeShared<FLiveLinkOpenVRSource>(ConnectionSettings)
```

<a id="sym-256191"></a>

## ULiveLinkOpenVRSourceFactory::CreateSourceFromSettings

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.cpp, строка 119 · function

```
void ULiveLinkOpenVRSourceFactory::CreateSourceFromSettings(FLiveLinkOpenVRConnectionSettings InConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

AST · строки 119–128

```
121 Объявляет — FString ConnectionString;
122 Вызывает FLiveLinkOpenVRConnectionSettings::StaticStruct()->ExportText( ConnectionString, &InConnectionSettings, nullptr, nullptr, PPF_None, nullptr )
126 Объявляет — TSharedPtr<FLiveLinkOpenVRSource> SharedPtr = MakeShared<FLiveLinkOpenVRSource>(InConnectionSettings);
127 Вызывает OnSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-256192"></a>

## ULiveLinkOpenVRSourceFactory::GetSourceDisplayName

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.h, строка 17 · prototype

```
FText ULiveLinkOpenVRSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256187)

Комментарий исходника

```
~ Begin ULiveLinkSourceFactory interface
```

<a id="sym-256193"></a>

## ULiveLinkOpenVRSourceFactory::GetSourceTooltip

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.h, строка 18 · prototype

```
FText ULiveLinkOpenVRSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0257.md#sym-256188)

<a id="sym-256194"></a>

## ULiveLinkOpenVRSourceFactory::GetMenuType

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.h, строка 20 · function

```
EMenuType ULiveLinkOpenVRSourceFactory::GetMenuType() const
```

AST · строки 20–20

```
20 Возвращает EMenuType::SubPanel
```

<a id="sym-256195"></a>

## ULiveLinkOpenVRSourceFactory::BuildCreationPanel

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.h, строка 21 · prototype

```
TSharedPtr<SWidget> ULiveLinkOpenVRSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0257.md#sym-256189)

<a id="sym-256196"></a>

## ULiveLinkOpenVRSourceFactory::CreateSource

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.h, строка 22 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkOpenVRSourceFactory::CreateSource(const FString & InConnectionString) const
```

[Разбор связанной реализации](symbols-0257.md#sym-256190)

<a id="sym-256197"></a>

## ULiveLinkOpenVRSourceFactory::CreateSourceFromSettings

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/Private/LiveLinkOpenVRSourceFactory.h, строка 26 · prototype

```
void ULiveLinkOpenVRSourceFactory::CreateSourceFromSettings(FLiveLinkOpenVRConnectionSettings InConnectionSettings,FOnLiveLinkSourceCreated InOnSourceCreated) const
```

[Разбор связанной реализации](symbols-0257.md#sym-256191)

<a id="sym-256198"></a>

## vr::IsRoleAllowedAsHand

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 215 · function

```
bool vr::IsRoleAllowedAsHand(ETrackedControllerRole eRole)
```

AST · строки 215–226

```
217 Выбор ветви — switch ( eRole )
219   Ветка TrackedControllerRole_Invalid
220   Ветка TrackedControllerRole_LeftHand
221   Ветка TrackedControllerRole_RightHand
222     Возвращает true
223   Ветка default
224     Возвращает false
```

<a id="sym-256199"></a>

## vr::ButtonMaskFromId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 902 · function

```
uint64_t vr::ButtonMaskFromId(EVRButtonId id)
```

AST · строки 902–902

```
902 Возвращает 1ull << id
```

<a id="sym-256200"></a>

## vr::IVRSystem::GetRecommendedRenderTargetSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1869 · prototype

```
void vr::IVRSystem::GetRecommendedRenderTargetSize(uint32_t * pnWidth,uint32_t * pnHeight)
```

Явное объявление · строки 1869–1869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256201"></a>

## vr::IVRSystem::GetProjectionMatrix

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1872 · prototype

```
HmdMatrix44_t vr::IVRSystem::GetProjectionMatrix(EVREye eEye,float fNearZ,float fFarZ)
```

Явное объявление · строки 1872–1872

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256202"></a>

## vr::IVRSystem::GetProjectionRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1876 · prototype

```
void vr::IVRSystem::GetProjectionRaw(EVREye eEye,float * pfLeft,float * pfRight,float * pfTop,float * pfBottom)
```

Явное объявление · строки 1876–1876

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256203"></a>

## vr::IVRSystem::ComputeDistortion

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1881 · prototype

```
bool vr::IVRSystem::ComputeDistortion(EVREye eEye,float fU,float fV,DistortionCoordinates_t * pDistortionCoordinates)
```

Явное объявление · строки 1881–1881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256204"></a>

## vr::IVRSystem::GetEyeToHeadTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1887 · prototype

```
HmdMatrix34_t vr::IVRSystem::GetEyeToHeadTransform(EVREye eEye)
```

Явное объявление · строки 1887–1887

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256205"></a>

## vr::IVRSystem::GetTimeSinceLastVsync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1893 · prototype

```
bool vr::IVRSystem::GetTimeSinceLastVsync(float * pfSecondsSinceLastVsync,uint64_t * pulFrameCounter)
```

Явное объявление · строки 1893–1893

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256206"></a>

## vr::IVRSystem::GetD3D9AdapterIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1899 · prototype

```
int32_t vr::IVRSystem::GetD3D9AdapterIndex()
```

Явное объявление · строки 1899–1899

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256207"></a>

## vr::IVRSystem::GetDXGIOutputInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1905 · prototype

```
void vr::IVRSystem::GetDXGIOutputInfo(int32_t * pnAdapterIndex)
```

Явное объявление · строки 1905–1905

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256208"></a>

## vr::IVRSystem::GetOutputDevice

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1929 · prototype

```
void vr::IVRSystem::GetOutputDevice(uint64_t * pnDevice,ETextureType textureType,VkInstance_T * pInstance=nullptr)
```

Явное объявление · строки 1929–1929

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256209"></a>

## vr::IVRSystem::IsDisplayOnDesktop

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1936 · prototype

```
bool vr::IVRSystem::IsDisplayOnDesktop()
```

Явное объявление · строки 1936–1936

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256210"></a>

## vr::IVRSystem::SetDisplayVisibility

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1939 · prototype

```
bool vr::IVRSystem::SetDisplayVisibility(bool bIsVisibleOnDesktop)
```

Явное объявление · строки 1939–1939

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256211"></a>

## vr::IVRSystem::GetDeviceToAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1962 · prototype

```
void vr::IVRSystem::GetDeviceToAbsoluteTrackingPose(ETrackingUniverseOrigin eOrigin,float fPredictedSecondsToPhotonsFromNow,VR_ARRAY_COUNT (unTrackedDevicePoseArrayCount)TrackedDevicePose_t * pTrackedDevicePoseArray,uint32_t unTrackedDevicePoseArrayCount)
```

Явное объявление · строки 1962–1962

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256212"></a>

## vr::IVRSystem::ResetSeatedZeroPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1973 · prototype

```
void vr::IVRSystem::ResetSeatedZeroPose()
```

Явное объявление · строки 1973–1973

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256213"></a>

## vr::IVRSystem::GetSeatedZeroPoseToStandingAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1981 · prototype

```
HmdMatrix34_t vr::IVRSystem::GetSeatedZeroPoseToStandingAbsoluteTrackingPose()
```

Явное объявление · строки 1981–1981

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256214"></a>

## vr::IVRSystem::GetRawZeroPoseToStandingAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1985 · prototype

```
HmdMatrix34_t vr::IVRSystem::GetRawZeroPoseToStandingAbsoluteTrackingPose()
```

Явное объявление · строки 1985–1985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256215"></a>

## vr::IVRSystem::GetSortedTrackedDeviceIndicesOfClass

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1990 · prototype

```
uint32_t vr::IVRSystem::GetSortedTrackedDeviceIndicesOfClass(ETrackedDeviceClass eTrackedDeviceClass,VR_ARRAY_COUNT (unTrackedDeviceIndexArrayCount)vr::TrackedDeviceIndex_t * punTrackedDeviceIndexArray,uint32_t unTrackedDeviceIndexArrayCount,vr::TrackedDeviceIndex_t unRelativeToTrackedDeviceIndex=k_unTrackedDeviceIndex_Hmd)
```

Явное объявление · строки 1990–1990

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256216"></a>

## vr::IVRSystem::GetTrackedDeviceActivityLevel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1993 · prototype

```
EDeviceActivityLevel vr::IVRSystem::GetTrackedDeviceActivityLevel(vr::TrackedDeviceIndex_t unDeviceId)
```

Явное объявление · строки 1993–1993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256217"></a>

## vr::IVRSystem::ApplyTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 1998 · prototype

```
void vr::IVRSystem::ApplyTransform(TrackedDevicePose_t * pOutputPose,const TrackedDevicePose_t * pTrackedDevicePose,const HmdMatrix34_t * pTransform)
```

Явное объявление · строки 1998–1998

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256218"></a>

## vr::IVRSystem::GetTrackedDeviceIndexForControllerRole

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2001 · prototype

```
vr::TrackedDeviceIndex_t vr::IVRSystem::GetTrackedDeviceIndexForControllerRole(vr::ETrackedControllerRole unDeviceType)
```

Явное объявление · строки 2001–2001

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256219"></a>

## vr::IVRSystem::GetControllerRoleForTrackedDeviceIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2004 · prototype

```
vr::ETrackedControllerRole vr::IVRSystem::GetControllerRoleForTrackedDeviceIndex(vr::TrackedDeviceIndex_t unDeviceIndex)
```

Явное объявление · строки 2004–2004

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256220"></a>

## vr::IVRSystem::GetTrackedDeviceClass

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2017 · prototype

```
ETrackedDeviceClass vr::IVRSystem::GetTrackedDeviceClass(vr::TrackedDeviceIndex_t unDeviceIndex)
```

Явное объявление · строки 2017–2017

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256221"></a>

## vr::IVRSystem::IsTrackedDeviceConnected

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2020 · prototype

```
bool vr::IVRSystem::IsTrackedDeviceConnected(vr::TrackedDeviceIndex_t unDeviceIndex)
```

Явное объявление · строки 2020–2020

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256222"></a>

## vr::IVRSystem::GetBoolTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2023 · prototype

```
bool vr::IVRSystem::GetBoolTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

Явное объявление · строки 2023–2023

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256223"></a>

## vr::IVRSystem::GetFloatTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2026 · prototype

```
float vr::IVRSystem::GetFloatTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

Явное объявление · строки 2026–2026

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256224"></a>

## vr::IVRSystem::GetInt32TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2029 · prototype

```
int32_t vr::IVRSystem::GetInt32TrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

Явное объявление · строки 2029–2029

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256225"></a>

## vr::IVRSystem::GetUint64TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2032 · prototype

```
uint64_t vr::IVRSystem::GetUint64TrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

Явное объявление · строки 2032–2032

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256226"></a>

## vr::IVRSystem::GetMatrix34TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2035 · prototype

```
HmdMatrix34_t vr::IVRSystem::GetMatrix34TrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

Явное объявление · строки 2035–2035

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256227"></a>

## vr::IVRSystem::GetArrayTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2040 · prototype

```
uint32_t vr::IVRSystem::GetArrayTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex,ETrackedDeviceProperty prop,PropertyTypeTag_t propType,void * pBuffer,uint32_t unBufferSize,ETrackedPropertyError * pError=0L)
```

Явное объявление · строки 2040–2040

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256228"></a>

## vr::IVRSystem::GetStringTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2045 · prototype

```
uint32_t vr::IVRSystem::GetStringTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex,ETrackedDeviceProperty prop,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize,ETrackedPropertyError * pError=0L)
```

Явное объявление · строки 2045–2045

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256229"></a>

## vr::IVRSystem::GetPropErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2049 · prototype

```
const char * vr::IVRSystem::GetPropErrorNameFromEnum(ETrackedPropertyError error)
```

Явное объявление · строки 2049–2049

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256230"></a>

## vr::IVRSystem::PollNextEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2057 · prototype

```
bool vr::IVRSystem::PollNextEvent(VREvent_t * pEvent,uint32_t uncbVREvent)
```

Явное объявление · строки 2057–2057

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256231"></a>

## vr::IVRSystem::PollNextEventWithPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2063 · prototype

```
bool vr::IVRSystem::PollNextEventWithPose(ETrackingUniverseOrigin eOrigin,VREvent_t * pEvent,uint32_t uncbVREvent,vr::TrackedDevicePose_t * pTrackedDevicePose)
```

Явное объявление · строки 2063–2063

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256232"></a>

## vr::IVRSystem::GetEventTypeNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2066 · prototype

```
const char * vr::IVRSystem::GetEventTypeNameFromEnum(EVREventType eType)
```

Явное объявление · строки 2066–2066

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256233"></a>

## vr::IVRSystem::GetHiddenAreaMesh

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2080 · prototype

```
HiddenAreaMesh_t vr::IVRSystem::GetHiddenAreaMesh(EVREye eEye,EHiddenAreaMeshType type=k_eHiddenAreaMesh_Standard)
```

Явное объявление · строки 2080–2080

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256234"></a>

## vr::IVRSystem::GetControllerState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2088 · prototype

```
bool vr::IVRSystem::GetControllerState(vr::TrackedDeviceIndex_t unControllerDeviceIndex,vr::VRControllerState_t * pControllerState,uint32_t unControllerStateSize)
```

Явное объявление · строки 2088–2088

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256235"></a>

## vr::IVRSystem::GetControllerStateWithPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2093 · prototype

```
bool vr::IVRSystem::GetControllerStateWithPose(ETrackingUniverseOrigin eOrigin,vr::TrackedDeviceIndex_t unControllerDeviceIndex,vr::VRControllerState_t * pControllerState,uint32_t unControllerStateSize,TrackedDevicePose_t * pTrackedDevicePose)
```

Явное объявление · строки 2093–2093

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256236"></a>

## vr::IVRSystem::TriggerHapticPulse

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2097 · prototype

```
void vr::IVRSystem::TriggerHapticPulse(vr::TrackedDeviceIndex_t unControllerDeviceIndex,uint32_t unAxisId,unsigned short usDurationMicroSec)
```

Явное объявление · строки 2097–2097

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256237"></a>

## vr::IVRSystem::GetButtonIdNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2100 · prototype

```
const char * vr::IVRSystem::GetButtonIdNameFromEnum(EVRButtonId eButtonId)
```

Явное объявление · строки 2100–2100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256238"></a>

## vr::IVRSystem::GetControllerAxisTypeNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2103 · prototype

```
const char * vr::IVRSystem::GetControllerAxisTypeNameFromEnum(EVRControllerAxisType eAxisType)
```

Явное объявление · строки 2103–2103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256239"></a>

## vr::IVRSystem::IsInputAvailable

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2107 · prototype

```
bool vr::IVRSystem::IsInputAvailable()
```

Явное объявление · строки 2107–2107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256240"></a>

## vr::IVRSystem::IsSteamVRDrawingControllers

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2111 · prototype

```
bool vr::IVRSystem::IsSteamVRDrawingControllers()
```

Явное объявление · строки 2111–2111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256241"></a>

## vr::IVRSystem::ShouldApplicationPause

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2115 · prototype

```
bool vr::IVRSystem::ShouldApplicationPause()
```

Явное объявление · строки 2115–2115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256242"></a>

## vr::IVRSystem::ShouldApplicationReduceRenderingWork

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2119 · prototype

```
bool vr::IVRSystem::ShouldApplicationReduceRenderingWork()
```

Явное объявление · строки 2119–2119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256243"></a>

## vr::IVRSystem::PerformFirmwareUpdate

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2130 · prototype

```
vr::EVRFirmwareError vr::IVRSystem::PerformFirmwareUpdate(vr::TrackedDeviceIndex_t unDeviceIndex)
```

Явное объявление · строки 2130–2130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256244"></a>

## vr::IVRSystem::AcknowledgeQuit_Exiting

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2138 · prototype

```
void vr::IVRSystem::AcknowledgeQuit_Exiting()
```

Явное объявление · строки 2138–2138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256245"></a>

## vr::IVRSystem::AcknowledgeQuit_UserPrompt

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2143 · prototype

```
void vr::IVRSystem::AcknowledgeQuit_UserPrompt()
```

Явное объявление · строки 2143–2143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256246"></a>

## vr::IVRApplications::AddApplicationManifest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2242 · prototype

```
EVRApplicationError vr::IVRApplications::AddApplicationManifest(const char * pchApplicationManifestFullPath,bool bTemporary=false)
```

Явное объявление · строки 2242–2242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256247"></a>

## vr::IVRApplications::RemoveApplicationManifest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2245 · prototype

```
EVRApplicationError vr::IVRApplications::RemoveApplicationManifest(const char * pchApplicationManifestFullPath)
```

Явное объявление · строки 2245–2245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256248"></a>

## vr::IVRApplications::IsApplicationInstalled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2248 · prototype

```
bool vr::IVRApplications::IsApplicationInstalled(const char * pchAppKey)
```

Явное объявление · строки 2248–2248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256249"></a>

## vr::IVRApplications::GetApplicationCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2251 · prototype

```
uint32_t vr::IVRApplications::GetApplicationCount()
```

Явное объявление · строки 2251–2251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256250"></a>

## vr::IVRApplications::GetApplicationKeyByIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2256 · prototype

```
EVRApplicationError vr::IVRApplications::GetApplicationKeyByIndex(uint32_t unApplicationIndex,VR_OUT_STRING ()char * pchAppKeyBuffer,uint32_t unAppKeyBufferLen)
```

Явное объявление · строки 2256–2256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256251"></a>

## vr::IVRApplications::GetApplicationKeyByProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2260 · prototype

```
EVRApplicationError vr::IVRApplications::GetApplicationKeyByProcessId(uint32_t unProcessId,VR_OUT_STRING ()char * pchAppKeyBuffer,uint32_t unAppKeyBufferLen)
```

Явное объявление · строки 2260–2260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256252"></a>

## vr::IVRApplications::LaunchApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2264 · prototype

```
EVRApplicationError vr::IVRApplications::LaunchApplication(const char * pchAppKey)
```

Явное объявление · строки 2264–2264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256253"></a>

## vr::IVRApplications::LaunchTemplateApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2269 · prototype

```
EVRApplicationError vr::IVRApplications::LaunchTemplateApplication(const char * pchTemplateAppKey,const char * pchNewAppKey,VR_ARRAY_COUNT (unKeys)const AppOverrideKeys_t * pKeys,uint32_t unKeys)
```

Явное объявление · строки 2269–2269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256254"></a>

## vr::IVRApplications::LaunchApplicationFromMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2272 · prototype

```
vr::EVRApplicationError vr::IVRApplications::LaunchApplicationFromMimeType(const char * pchMimeType,const char * pchArgs)
```

Явное объявление · строки 2272–2272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256255"></a>

## vr::IVRApplications::LaunchDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2276 · prototype

```
EVRApplicationError vr::IVRApplications::LaunchDashboardOverlay(const char * pchAppKey)
```

Явное объявление · строки 2276–2276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256256"></a>

## vr::IVRApplications::CancelApplicationLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2279 · prototype

```
bool vr::IVRApplications::CancelApplicationLaunch(const char * pchAppKey)
```

Явное объявление · строки 2279–2279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256257"></a>

## vr::IVRApplications::IdentifyApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2285 · prototype

```
EVRApplicationError vr::IVRApplications::IdentifyApplication(uint32_t unProcessId,const char * pchAppKey)
```

Явное объявление · строки 2285–2285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256258"></a>

## vr::IVRApplications::GetApplicationProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2288 · prototype

```
uint32_t vr::IVRApplications::GetApplicationProcessId(const char * pchAppKey)
```

Явное объявление · строки 2288–2288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256259"></a>

## vr::IVRApplications::GetApplicationsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2291 · prototype

```
const char * vr::IVRApplications::GetApplicationsErrorNameFromEnum(EVRApplicationError error)
```

Явное объявление · строки 2291–2291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256260"></a>

## vr::IVRApplications::GetApplicationPropertyString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2296 · prototype

```
uint32_t vr::IVRApplications::GetApplicationPropertyString(const char * pchAppKey,EVRApplicationProperty eProperty,VR_OUT_STRING ()char * pchPropertyValueBuffer,uint32_t unPropertyValueBufferLen,EVRApplicationError * peError=nullptr)
```

Явное объявление · строки 2296–2296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256261"></a>

## vr::IVRApplications::GetApplicationPropertyBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2299 · prototype

```
bool vr::IVRApplications::GetApplicationPropertyBool(const char * pchAppKey,EVRApplicationProperty eProperty,EVRApplicationError * peError=nullptr)
```

Явное объявление · строки 2299–2299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256262"></a>

## vr::IVRApplications::GetApplicationPropertyUint64

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2302 · prototype

```
uint64_t vr::IVRApplications::GetApplicationPropertyUint64(const char * pchAppKey,EVRApplicationProperty eProperty,EVRApplicationError * peError=nullptr)
```

Явное объявление · строки 2302–2302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256263"></a>

## vr::IVRApplications::SetApplicationAutoLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2305 · prototype

```
EVRApplicationError vr::IVRApplications::SetApplicationAutoLaunch(const char * pchAppKey,bool bAutoLaunch)
```

Явное объявление · строки 2305–2305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256264"></a>

## vr::IVRApplications::GetApplicationAutoLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2308 · prototype

```
bool vr::IVRApplications::GetApplicationAutoLaunch(const char * pchAppKey)
```

Явное объявление · строки 2308–2308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256265"></a>

## vr::IVRApplications::SetDefaultApplicationForMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2311 · prototype

```
EVRApplicationError vr::IVRApplications::SetDefaultApplicationForMimeType(const char * pchAppKey,const char * pchMimeType)
```

Явное объявление · строки 2311–2311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256266"></a>

## vr::IVRApplications::GetDefaultApplicationForMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2314 · prototype

```
bool vr::IVRApplications::GetDefaultApplicationForMimeType(const char * pchMimeType,VR_OUT_STRING ()char * pchAppKeyBuffer,uint32_t unAppKeyBufferLen)
```

Явное объявление · строки 2314–2314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256267"></a>

## vr::IVRApplications::GetApplicationSupportedMimeTypes

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2317 · prototype

```
bool vr::IVRApplications::GetApplicationSupportedMimeTypes(const char * pchAppKey,VR_OUT_STRING ()char * pchMimeTypesBuffer,uint32_t unMimeTypesBuffer)
```

Явное объявление · строки 2317–2317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256268"></a>

## vr::IVRApplications::GetApplicationsThatSupportMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2320 · prototype

```
uint32_t vr::IVRApplications::GetApplicationsThatSupportMimeType(const char * pchMimeType,VR_OUT_STRING ()char * pchAppKeysThatSupportBuffer,uint32_t unAppKeysThatSupportBuffer)
```

Явное объявление · строки 2320–2320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256269"></a>

## vr::IVRApplications::GetApplicationLaunchArguments

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2323 · prototype

```
uint32_t vr::IVRApplications::GetApplicationLaunchArguments(uint32_t unHandle,VR_OUT_STRING ()char * pchArgs,uint32_t unArgs)
```

Явное объявление · строки 2323–2323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256270"></a>

## vr::IVRApplications::GetStartingApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2328 · prototype

```
EVRApplicationError vr::IVRApplications::GetStartingApplication(VR_OUT_STRING ()char * pchAppKeyBuffer,uint32_t unAppKeyBufferLen)
```

Явное объявление · строки 2328–2328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256271"></a>

## vr::IVRApplications::GetTransitionState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2331 · prototype

```
EVRApplicationTransitionState vr::IVRApplications::GetTransitionState()
```

Явное объявление · строки 2331–2331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256272"></a>

## vr::IVRApplications::PerformApplicationPrelaunchCheck

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2342 · prototype

```
EVRApplicationError vr::IVRApplications::PerformApplicationPrelaunchCheck(const char * pchAppKey)
```

Явное объявление · строки 2342–2342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256273"></a>

## vr::IVRApplications::GetApplicationsTransitionStateNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2345 · prototype

```
const char * vr::IVRApplications::GetApplicationsTransitionStateNameFromEnum(EVRApplicationTransitionState state)
```

Явное объявление · строки 2345–2345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256274"></a>

## vr::IVRApplications::IsQuitUserPromptRequested

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2348 · prototype

```
bool vr::IVRApplications::IsQuitUserPromptRequested()
```

Явное объявление · строки 2348–2348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256275"></a>

## vr::IVRApplications::LaunchInternalProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2355 · prototype

```
EVRApplicationError vr::IVRApplications::LaunchInternalProcess(const char * pchBinaryPath,const char * pchArguments,const char * pchWorkingDirectory)
```

Явное объявление · строки 2355–2355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256276"></a>

## vr::IVRApplications::GetCurrentSceneProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2360 · prototype

```
uint32_t vr::IVRApplications::GetCurrentSceneProcessId()
```

Явное объявление · строки 2360–2360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256277"></a>

## vr::IVRSettings::GetSettingsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2388 · prototype

```
const char * vr::IVRSettings::GetSettingsErrorNameFromEnum(EVRSettingsError eError)
```

Явное объявление · строки 2388–2388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256278"></a>

## vr::IVRSettings::Sync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2391 · prototype

```
bool vr::IVRSettings::Sync(bool bForce=false,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2391–2391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256279"></a>

## vr::IVRSettings::SetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2393 · prototype

```
void vr::IVRSettings::SetBool(const char * pchSection,const char * pchSettingsKey,bool bValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2393–2393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256280"></a>

## vr::IVRSettings::SetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2394 · prototype

```
void vr::IVRSettings::SetInt32(const char * pchSection,const char * pchSettingsKey,int32_t nValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2394–2394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256281"></a>

## vr::IVRSettings::SetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2395 · prototype

```
void vr::IVRSettings::SetFloat(const char * pchSection,const char * pchSettingsKey,float flValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2395–2395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256282"></a>

## vr::IVRSettings::SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2396 · prototype

```
void vr::IVRSettings::SetString(const char * pchSection,const char * pchSettingsKey,const char * pchValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2396–2396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256283"></a>

## vr::IVRSettings::GetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2400 · prototype

```
bool vr::IVRSettings::GetBool(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2400–2400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256284"></a>

## vr::IVRSettings::GetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2401 · prototype

```
int32_t vr::IVRSettings::GetInt32(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2401–2401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256285"></a>

## vr::IVRSettings::GetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2402 · prototype

```
float vr::IVRSettings::GetFloat(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2402–2402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256286"></a>

## vr::IVRSettings::GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2403 · prototype

```
void vr::IVRSettings::GetString(const char * pchSection,const char * pchSettingsKey,VR_OUT_STRING ()char * pchValue,uint32_t unValueLen,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2403–2403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256287"></a>

## vr::IVRSettings::RemoveSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2405 · prototype

```
void vr::IVRSettings::RemoveSection(const char * pchSection,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2405–2405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256288"></a>

## vr::IVRSettings::RemoveKeyInSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2406 · prototype

```
void vr::IVRSettings::RemoveKeyInSection(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 2406–2406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256289"></a>

## vr::CVRSettingHelper::CVRSettingHelper

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2416 · function

```
vr::CVRSettingHelper::CVRSettingHelper(IVRSettings * pSettings)
```

Выполняет присваивание m_pSettings из pSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2416–2419

```
2418 Записывает в m_pSettings значение pSettings
```

<a id="sym-256290"></a>

## vr::CVRSettingHelper::GetSettingsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2421 · function

```
const char * vr::CVRSettingHelper::GetSettingsErrorNameFromEnum(EVRSettingsError eError)
```

Возвращает результат m_pSettings->GetSettingsErrorNameFromEnum с аргументами  eError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2421–2424

```
2423 Возвращает m_pSettings->GetSettingsErrorNameFromEnum( eError )
```

<a id="sym-256291"></a>

## vr::CVRSettingHelper::Sync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2427 · function

```
bool vr::CVRSettingHelper::Sync(bool bForce=false,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->Sync с аргументами  bForce, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2427–2430

```
2429 Возвращает m_pSettings->Sync( bForce, peError )
```

<a id="sym-256292"></a>

## vr::CVRSettingHelper::SetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2432 · function

```
void vr::CVRSettingHelper::SetBool(const char * pchSection,const char * pchSettingsKey,bool bValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetBool с аргументами  pchSection, pchSettingsKey, bValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2432–2435

```
2434 Вызывает m_pSettings->SetBool( pchSection, pchSettingsKey, bValue, peError )
```

<a id="sym-256293"></a>

## vr::CVRSettingHelper::SetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2437 · function

```
void vr::CVRSettingHelper::SetInt32(const char * pchSection,const char * pchSettingsKey,int32_t nValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetInt32 с аргументами  pchSection, pchSettingsKey, nValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2437–2440

```
2439 Вызывает m_pSettings->SetInt32( pchSection, pchSettingsKey, nValue, peError )
```

<a id="sym-256294"></a>

## vr::CVRSettingHelper::SetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2441 · function

```
void vr::CVRSettingHelper::SetFloat(const char * pchSection,const char * pchSettingsKey,float flValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetFloat с аргументами  pchSection, pchSettingsKey, flValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2441–2444

```
2443 Вызывает m_pSettings->SetFloat( pchSection, pchSettingsKey, flValue, peError )
```

<a id="sym-256295"></a>

## vr::CVRSettingHelper::SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2445 · function

```
void vr::CVRSettingHelper::SetString(const char * pchSection,const char * pchSettingsKey,const char * pchValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetString с аргументами  pchSection, pchSettingsKey, pchValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2445–2448

```
2447 Вызывает m_pSettings->SetString( pchSection, pchSettingsKey, pchValue, peError )
```

<a id="sym-256296"></a>

## vr::CVRSettingHelper::SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2449 · function

```
void vr::CVRSettingHelper::SetString(const std::string & sSection,const std::string & sSettingsKey,const std::string & sValue,EVRSettingsError * peError=nullptr)
```

AST · строки 2449–2452

```
2451 Вызывает m_pSettings->SetString( sSection.c_str(), sSettingsKey.c_str(), sValue.c_str(), peError )
```

<a id="sym-256297"></a>

## vr::CVRSettingHelper::GetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2454 · function

```
bool vr::CVRSettingHelper::GetBool(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->GetBool с аргументами  pchSection, pchSettingsKey, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2454–2457

```
2456 Возвращает m_pSettings->GetBool( pchSection, pchSettingsKey, peError )
```

<a id="sym-256298"></a>

## vr::CVRSettingHelper::GetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2458 · function

```
int32_t vr::CVRSettingHelper::GetInt32(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->GetInt32 с аргументами  pchSection, pchSettingsKey, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2458–2461

```
2460 Возвращает m_pSettings->GetInt32( pchSection, pchSettingsKey, peError )
```

<a id="sym-256299"></a>

## vr::CVRSettingHelper::GetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2462 · function

```
float vr::CVRSettingHelper::GetFloat(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->GetFloat с аргументами  pchSection, pchSettingsKey, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2462–2465

```
2464 Возвращает m_pSettings->GetFloat( pchSection, pchSettingsKey, peError )
```

<a id="sym-256300"></a>

## vr::CVRSettingHelper::GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2466 · function

```
void vr::CVRSettingHelper::GetString(const char * pchSection,const char * pchSettingsKey,VR_OUT_STRING ()char * pchValue,uint32_t unValueLen,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->GetString с аргументами  pchSection, pchSettingsKey, pchValue, unValueLen, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2466–2469

```
2468 Вызывает m_pSettings->GetString( pchSection, pchSettingsKey, pchValue, unValueLen, peError )
```

<a id="sym-256301"></a>

## vr::CVRSettingHelper::GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2470 · function

```
std::string vr::CVRSettingHelper::GetString(const std::string & sSection,const std::string & sSettingsKey,EVRSettingsError * peError=nullptr)
```

AST · строки 2470–2481

```
2472 Объявляет — char buf[4096];
2473 Объявляет — vr::EVRSettingsError eError;
2474 Вызывает m_pSettings->GetString( sSection.c_str(), sSettingsKey.c_str(), buf, sizeof( buf ), &eError )
2475 Если ( peError )
2476   Записывает в *peError значение eError
2477 Если ( eError == vr::VRSettingsError_None )
2478   Возвращает buf
2479 Иначе
2480   Возвращает ""
```

<a id="sym-256302"></a>

## vr::CVRSettingHelper::RemoveSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2483 · function

```
void vr::CVRSettingHelper::RemoveSection(const char * pchSection,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->RemoveSection с аргументами  pchSection, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2483–2486

```
2485 Вызывает m_pSettings->RemoveSection( pchSection, peError )
```

<a id="sym-256303"></a>

## vr::CVRSettingHelper::RemoveKeyInSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2487 · function

```
void vr::CVRSettingHelper::RemoveKeyInSection(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->RemoveKeyInSection с аргументами  pchSection, pchSettingsKey, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2487–2490

```
2489 Вызывает m_pSettings->RemoveKeyInSection( pchSection, pchSettingsKey, peError )
```

<a id="sym-256304"></a>

## vr::IVRChaperone::GetCalibrationState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2769 · prototype

```
ChaperoneCalibrationState vr::IVRChaperone::GetCalibrationState()
```

Явное объявление · строки 2769–2769

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256305"></a>

## vr::IVRChaperone::GetPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2773 · prototype

```
bool vr::IVRChaperone::GetPlayAreaSize(float * pSizeX,float * pSizeZ)
```

Явное объявление · строки 2773–2773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256306"></a>

## vr::IVRChaperone::GetPlayAreaRect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2781 · prototype

```
bool vr::IVRChaperone::GetPlayAreaRect(HmdQuad_t * rect)
```

Явное объявление · строки 2781–2781

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256307"></a>

## vr::IVRChaperone::ReloadInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2784 · prototype

```
void vr::IVRChaperone::ReloadInfo(void)
```

Явное объявление · строки 2784–2784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256308"></a>

## vr::IVRChaperone::SetSceneColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2787 · prototype

```
void vr::IVRChaperone::SetSceneColor(HmdColor_t color)
```

Явное объявление · строки 2787–2787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256309"></a>

## vr::IVRChaperone::GetBoundsColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2790 · prototype

```
void vr::IVRChaperone::GetBoundsColor(HmdColor_t * pOutputColorArray,int nNumOutputColors,float flCollisionBoundsFadeDistance,HmdColor_t * pOutputCameraColor)
```

Явное объявление · строки 2790–2790

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256310"></a>

## vr::IVRChaperone::AreBoundsVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2793 · prototype

```
bool vr::IVRChaperone::AreBoundsVisible()
```

Явное объявление · строки 2793–2793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256311"></a>

## vr::IVRChaperone::ForceBoundsVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2796 · prototype

```
void vr::IVRChaperone::ForceBoundsVisible(bool bForce)
```

Явное объявление · строки 2796–2796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256312"></a>

## vr::IVRChaperoneSetup::CommitWorkingCopy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2829 · prototype

```
bool vr::IVRChaperoneSetup::CommitWorkingCopy(EChaperoneConfigFile configFile)
```

Явное объявление · строки 2829–2829

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256313"></a>

## vr::IVRChaperoneSetup::RevertWorkingCopy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2834 · prototype

```
void vr::IVRChaperoneSetup::RevertWorkingCopy()
```

Явное объявление · строки 2834–2834

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256314"></a>

## vr::IVRChaperoneSetup::GetWorkingPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2838 · prototype

```
bool vr::IVRChaperoneSetup::GetWorkingPlayAreaSize(float * pSizeX,float * pSizeZ)
```

Явное объявление · строки 2838–2838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256315"></a>

## vr::IVRChaperoneSetup::GetWorkingPlayAreaRect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2846 · prototype

```
bool vr::IVRChaperoneSetup::GetWorkingPlayAreaRect(HmdQuad_t * rect)
```

Явное объявление · строки 2846–2846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256316"></a>

## vr::IVRChaperoneSetup::GetWorkingCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2850 · prototype

```
bool vr::IVRChaperoneSetup::GetWorkingCollisionBoundsInfo(VR_OUT_ARRAY_COUNT (punQuadsCount)HmdQuad_t * pQuadsBuffer,uint32_t * punQuadsCount)
```

Явное объявление · строки 2850–2850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256317"></a>

## vr::IVRChaperoneSetup::GetLiveCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2854 · prototype

```
bool vr::IVRChaperoneSetup::GetLiveCollisionBoundsInfo(VR_OUT_ARRAY_COUNT (punQuadsCount)HmdQuad_t * pQuadsBuffer,uint32_t * punQuadsCount)
```

Явное объявление · строки 2854–2854

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256318"></a>

## vr::IVRChaperoneSetup::GetWorkingSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2857 · prototype

```
bool vr::IVRChaperoneSetup::GetWorkingSeatedZeroPoseToRawTrackingPose(HmdMatrix34_t * pmatSeatedZeroPoseToRawTrackingPose)
```

Явное объявление · строки 2857–2857

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256319"></a>

## vr::IVRChaperoneSetup::GetWorkingStandingZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2860 · prototype

```
bool vr::IVRChaperoneSetup::GetWorkingStandingZeroPoseToRawTrackingPose(HmdMatrix34_t * pmatStandingZeroPoseToRawTrackingPose)
```

Явное объявление · строки 2860–2860

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256320"></a>

## vr::IVRChaperoneSetup::SetWorkingPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2863 · prototype

```
void vr::IVRChaperoneSetup::SetWorkingPlayAreaSize(float sizeX,float sizeZ)
```

Явное объявление · строки 2863–2863

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256321"></a>

## vr::IVRChaperoneSetup::SetWorkingCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2866 · prototype

```
void vr::IVRChaperoneSetup::SetWorkingCollisionBoundsInfo(VR_ARRAY_COUNT (unQuadsCount)HmdQuad_t * pQuadsBuffer,uint32_t unQuadsCount)
```

Явное объявление · строки 2866–2866

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256322"></a>

## vr::IVRChaperoneSetup::SetWorkingPerimeter

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2869 · prototype

```
void vr::IVRChaperoneSetup::SetWorkingPerimeter(VR_ARRAY_COUNT (unPointCount)HmdVector2_t * pPointBuffer,uint32_t unPointCount)
```

Явное объявление · строки 2869–2869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256323"></a>

## vr::IVRChaperoneSetup::SetWorkingSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2872 · prototype

```
void vr::IVRChaperoneSetup::SetWorkingSeatedZeroPoseToRawTrackingPose(const HmdMatrix34_t * pMatSeatedZeroPoseToRawTrackingPose)
```

Явное объявление · строки 2872–2872

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256324"></a>

## vr::IVRChaperoneSetup::SetWorkingStandingZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2875 · prototype

```
void vr::IVRChaperoneSetup::SetWorkingStandingZeroPoseToRawTrackingPose(const HmdMatrix34_t * pMatStandingZeroPoseToRawTrackingPose)
```

Явное объявление · строки 2875–2875

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256325"></a>

## vr::IVRChaperoneSetup::ReloadFromDisk

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2878 · prototype

```
void vr::IVRChaperoneSetup::ReloadFromDisk(EChaperoneConfigFile configFile)
```

Явное объявление · строки 2878–2878

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256326"></a>

## vr::IVRChaperoneSetup::GetLiveSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2881 · prototype

```
bool vr::IVRChaperoneSetup::GetLiveSeatedZeroPoseToRawTrackingPose(HmdMatrix34_t * pmatSeatedZeroPoseToRawTrackingPose)
```

Явное объявление · строки 2881–2881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256327"></a>

## vr::IVRChaperoneSetup::ExportLiveToBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2883 · prototype

```
bool vr::IVRChaperoneSetup::ExportLiveToBuffer(VR_OUT_STRING ()char * pBuffer,uint32_t * pnBufferLength)
```

Явное объявление · строки 2883–2883

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256328"></a>

## vr::IVRChaperoneSetup::ImportFromBufferToWorking

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2884 · prototype

```
bool vr::IVRChaperoneSetup::ImportFromBufferToWorking(const char * pBuffer,uint32_t nImportFlags)
```

Явное объявление · строки 2884–2884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256329"></a>

## vr::IVRChaperoneSetup::ShowWorkingSetPreview

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2887 · prototype

```
void vr::IVRChaperoneSetup::ShowWorkingSetPreview()
```

Явное объявление · строки 2887–2887

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256330"></a>

## vr::IVRChaperoneSetup::HideWorkingSetPreview

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2890 · prototype

```
void vr::IVRChaperoneSetup::HideWorkingSetPreview()
```

Явное объявление · строки 2890–2890

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256331"></a>

## vr::IVRChaperoneSetup::RoomSetupStarting

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 2895 · prototype

```
void vr::IVRChaperoneSetup::RoomSetupStarting()
```

Явное объявление · строки 2895–2895

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256332"></a>

## vr::IVRCompositor::SetTrackingSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3039 · prototype

```
void vr::IVRCompositor::SetTrackingSpace(ETrackingUniverseOrigin eOrigin)
```

Явное объявление · строки 3039–3039

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256333"></a>

## vr::IVRCompositor::GetTrackingSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3042 · prototype

```
ETrackingUniverseOrigin vr::IVRCompositor::GetTrackingSpace()
```

Явное объявление · строки 3042–3042

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256334"></a>

## vr::IVRCompositor::WaitGetPoses

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3052 · prototype

```
EVRCompositorError vr::IVRCompositor::WaitGetPoses(VR_ARRAY_COUNT (unRenderPoseArrayCount)TrackedDevicePose_t * pRenderPoseArray,uint32_t unRenderPoseArrayCount,VR_ARRAY_COUNT (unGamePoseArrayCount)TrackedDevicePose_t * pGamePoseArray,uint32_t unGamePoseArrayCount)
```

Явное объявление · строки 3052–3052

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256335"></a>

## vr::IVRCompositor::GetLastPoses

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3056 · prototype

```
EVRCompositorError vr::IVRCompositor::GetLastPoses(VR_ARRAY_COUNT (unRenderPoseArrayCount)TrackedDevicePose_t * pRenderPoseArray,uint32_t unRenderPoseArrayCount,VR_ARRAY_COUNT (unGamePoseArrayCount)TrackedDevicePose_t * pGamePoseArray,uint32_t unGamePoseArrayCount)
```

Явное объявление · строки 3056–3056

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256336"></a>

## vr::IVRCompositor::GetLastPoseForTrackedDeviceIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3062 · prototype

```
EVRCompositorError vr::IVRCompositor::GetLastPoseForTrackedDeviceIndex(TrackedDeviceIndex_t unDeviceIndex,TrackedDevicePose_t * pOutputPose,TrackedDevicePose_t * pOutputGamePose)
```

Явное объявление · строки 3062–3062

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256337"></a>

## vr::IVRCompositor::Submit

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3079 · prototype

```
EVRCompositorError vr::IVRCompositor::Submit(EVREye eEye,const Texture_t * pTexture,const VRTextureBounds_t * pBounds=0,EVRSubmitFlags nSubmitFlags=Submit_Default)
```

Явное объявление · строки 3079–3079

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256338"></a>

## vr::IVRCompositor::ClearLastSubmittedFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3083 · prototype

```
void vr::IVRCompositor::ClearLastSubmittedFrame()
```

Явное объявление · строки 3083–3083

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256339"></a>

## vr::IVRCompositor::PostPresentHandoff

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3090 · prototype

```
void vr::IVRCompositor::PostPresentHandoff()
```

Явное объявление · строки 3090–3090

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256340"></a>

## vr::IVRCompositor::GetFrameTiming

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3094 · prototype

```
bool vr::IVRCompositor::GetFrameTiming(Compositor_FrameTiming * pTiming,uint32_t unFramesAgo=0)
```

Явное объявление · строки 3094–3094

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256341"></a>

## vr::IVRCompositor::GetFrameTimings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3098 · prototype

```
uint32_t vr::IVRCompositor::GetFrameTimings(VR_ARRAY_COUNT (nFrames)Compositor_FrameTiming * pTiming,uint32_t nFrames)
```

Явное объявление · строки 3098–3098

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256342"></a>

## vr::IVRCompositor::GetFrameTimeRemaining

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3102 · prototype

```
float vr::IVRCompositor::GetFrameTimeRemaining()
```

Явное объявление · строки 3102–3102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256343"></a>

## vr::IVRCompositor::GetCumulativeStats

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3105 · prototype

```
void vr::IVRCompositor::GetCumulativeStats(Compositor_CumulativeStats * pStats,uint32_t nStatsSizeInBytes)
```

Явное объявление · строки 3105–3105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256344"></a>

## vr::IVRCompositor::FadeToColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3110 · prototype

```
void vr::IVRCompositor::FadeToColor(float fSeconds,float fRed,float fGreen,float fBlue,float fAlpha,bool bBackground=false)
```

Явное объявление · строки 3110–3110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256345"></a>

## vr::IVRCompositor::GetCurrentFadeColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3113 · prototype

```
HmdColor_t vr::IVRCompositor::GetCurrentFadeColor(bool bBackground=false)
```

Явное объявление · строки 3113–3113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256346"></a>

## vr::IVRCompositor::FadeGrid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3116 · prototype

```
void vr::IVRCompositor::FadeGrid(float fSeconds,bool bFadeIn)
```

Явное объявление · строки 3116–3116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256347"></a>

## vr::IVRCompositor::GetCurrentGridAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3119 · prototype

```
float vr::IVRCompositor::GetCurrentGridAlpha()
```

Явное объявление · строки 3119–3119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256348"></a>

## vr::IVRCompositor::SetSkyboxOverride

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3124 · prototype

```
EVRCompositorError vr::IVRCompositor::SetSkyboxOverride(VR_ARRAY_COUNT (unTextureCount)const Texture_t * pTextures,uint32_t unTextureCount)
```

Явное объявление · строки 3124–3124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256349"></a>

## vr::IVRCompositor::ClearSkyboxOverride

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3127 · prototype

```
void vr::IVRCompositor::ClearSkyboxOverride()
```

Явное объявление · строки 3127–3127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256350"></a>

## vr::IVRCompositor::CompositorBringToFront

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3131 · prototype

```
void vr::IVRCompositor::CompositorBringToFront()
```

Явное объявление · строки 3131–3131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256351"></a>

## vr::IVRCompositor::CompositorGoToBack

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3134 · prototype

```
void vr::IVRCompositor::CompositorGoToBack()
```

Явное объявление · строки 3134–3134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256352"></a>

## vr::IVRCompositor::CompositorQuit

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3138 · prototype

```
void vr::IVRCompositor::CompositorQuit()
```

Явное объявление · строки 3138–3138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256353"></a>

## vr::IVRCompositor::IsFullscreen

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3141 · prototype

```
bool vr::IVRCompositor::IsFullscreen()
```

Явное объявление · строки 3141–3141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256354"></a>

## vr::IVRCompositor::GetCurrentSceneFocusProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3144 · prototype

```
uint32_t vr::IVRCompositor::GetCurrentSceneFocusProcess()
```

Явное объявление · строки 3144–3144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256355"></a>

## vr::IVRCompositor::GetLastFrameRenderer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3148 · prototype

```
uint32_t vr::IVRCompositor::GetLastFrameRenderer()
```

Явное объявление · строки 3148–3148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256356"></a>

## vr::IVRCompositor::CanRenderScene

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3151 · prototype

```
bool vr::IVRCompositor::CanRenderScene()
```

Явное объявление · строки 3151–3151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256357"></a>

## vr::IVRCompositor::ShowMirrorWindow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3155 · prototype

```
void vr::IVRCompositor::ShowMirrorWindow()
```

Явное объявление · строки 3155–3155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256358"></a>

## vr::IVRCompositor::HideMirrorWindow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3158 · prototype

```
void vr::IVRCompositor::HideMirrorWindow()
```

Явное объявление · строки 3158–3158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256359"></a>

## vr::IVRCompositor::IsMirrorWindowVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3161 · prototype

```
bool vr::IVRCompositor::IsMirrorWindowVisible()
```

Явное объявление · строки 3161–3161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256360"></a>

## vr::IVRCompositor::CompositorDumpImages

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3164 · prototype

```
void vr::IVRCompositor::CompositorDumpImages()
```

Явное объявление · строки 3164–3164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256361"></a>

## vr::IVRCompositor::ShouldAppRenderWithLowResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3167 · prototype

```
bool vr::IVRCompositor::ShouldAppRenderWithLowResources()
```

Явное объявление · строки 3167–3167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256362"></a>

## vr::IVRCompositor::ForceInterleavedReprojectionOn

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3170 · prototype

```
void vr::IVRCompositor::ForceInterleavedReprojectionOn(bool bOverride)
```

Явное объявление · строки 3170–3170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256363"></a>

## vr::IVRCompositor::ForceReconnectProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3173 · prototype

```
void vr::IVRCompositor::ForceReconnectProcess()
```

Явное объявление · строки 3173–3173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256364"></a>

## vr::IVRCompositor::SuspendRendering

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3176 · prototype

```
void vr::IVRCompositor::SuspendRendering(bool bSuspend)
```

Явное объявление · строки 3176–3176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256365"></a>

## vr::IVRCompositor::GetMirrorTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3180 · prototype

```
vr::EVRCompositorError vr::IVRCompositor::GetMirrorTextureD3D11(vr::EVREye eEye,void * pD3D11DeviceOrResource,void ** ppD3D11ShaderResourceView)
```

Явное объявление · строки 3180–3180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256366"></a>

## vr::IVRCompositor::ReleaseMirrorTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3181 · prototype

```
void vr::IVRCompositor::ReleaseMirrorTextureD3D11(void * pD3D11ShaderResourceView)
```

Явное объявление · строки 3181–3181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256367"></a>

## vr::IVRCompositor::GetMirrorTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3184 · prototype

```
vr::EVRCompositorError vr::IVRCompositor::GetMirrorTextureGL(vr::EVREye eEye,vr::glUInt_t * pglTextureId,vr::glSharedTextureHandle_t * pglSharedTextureHandle)
```

Явное объявление · строки 3184–3184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256368"></a>

## vr::IVRCompositor::ReleaseSharedGLTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3185 · prototype

```
bool vr::IVRCompositor::ReleaseSharedGLTexture(vr::glUInt_t glTextureId,vr::glSharedTextureHandle_t glSharedTextureHandle)
```

Явное объявление · строки 3185–3185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256369"></a>

## vr::IVRCompositor::LockGLSharedTextureForAccess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3186 · prototype

```
void vr::IVRCompositor::LockGLSharedTextureForAccess(vr::glSharedTextureHandle_t glSharedTextureHandle)
```

Явное объявление · строки 3186–3186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256370"></a>

## vr::IVRCompositor::UnlockGLSharedTextureForAccess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3187 · prototype

```
void vr::IVRCompositor::UnlockGLSharedTextureForAccess(vr::glSharedTextureHandle_t glSharedTextureHandle)
```

Явное объявление · строки 3187–3187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256371"></a>

## vr::IVRCompositor::GetVulkanInstanceExtensionsRequired

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3192 · prototype

```
uint32_t vr::IVRCompositor::GetVulkanInstanceExtensionsRequired(VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize)
```

Явное объявление · строки 3192–3192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256372"></a>

## vr::IVRCompositor::GetVulkanDeviceExtensionsRequired

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3197 · prototype

```
uint32_t vr::IVRCompositor::GetVulkanDeviceExtensionsRequired(VkPhysicalDevice_T * pPhysicalDevice,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize)
```

Явное объявление · строки 3197–3197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256373"></a>

## vr::IVRCompositor::SetExplicitTimingMode

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3217 · prototype

```
void vr::IVRCompositor::SetExplicitTimingMode(EVRCompositorTimingMode eTimingMode)
```

Явное объявление · строки 3217–3217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256374"></a>

## vr::IVRCompositor::SubmitExplicitTimingData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3225 · prototype

```
EVRCompositorError vr::IVRCompositor::SubmitExplicitTimingData()
```

Явное объявление · строки 3225–3225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256375"></a>

## vr::IVRCompositor::IsMotionSmoothingEnabled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3230 · prototype

```
bool vr::IVRCompositor::IsMotionSmoothingEnabled()
```

Явное объявление · строки 3230–3230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256376"></a>

## vr::IVRCompositor::IsMotionSmoothingSupported

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3233 · prototype

```
bool vr::IVRCompositor::IsMotionSmoothingSupported()
```

Явное объявление · строки 3233–3233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256377"></a>

## vr::IVRCompositor::IsCurrentSceneFocusAppLoading

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3237 · prototype

```
bool vr::IVRCompositor::IsCurrentSceneFocusAppLoading()
```

Явное объявление · строки 3237–3237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256378"></a>

## vr::NotificationBitmap_t::NotificationBitmap_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3255 · function

```
vr::NotificationBitmap_t::NotificationBitmap_t()
```

AST · строки 3255–3261

```
3256 Инициализирует — : m_pImageData( nullptr ) , m_nWidth( 0 ) , m_nHeight( 0 ) , m_nBytesPerPixel( 0 )
3260 Пустое тело функции.
```

<a id="sym-256379"></a>

## vr::IVRNotifications::CreateNotification

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3322 · prototype

```
EVRNotificationError vr::IVRNotifications::CreateNotification(VROverlayHandle_t ulOverlayHandle,uint64_t ulUserValue,EVRNotificationType type,const char * pchText,EVRNotificationStyle style,const NotificationBitmap_t * pImage,VRNotificationId * pNotificationId)
```

Явное объявление · строки 3322–3322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256380"></a>

## vr::IVRNotifications::RemoveNotification

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3325 · prototype

```
EVRNotificationError vr::IVRNotifications::RemoveNotification(VRNotificationId notificationId)
```

Явное объявление · строки 3325–3325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256381"></a>

## vr::IVROverlay::FindOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3519 · prototype

```
EVROverlayError vr::IVROverlay::FindOverlay(const char * pchOverlayKey,VROverlayHandle_t * pOverlayHandle)
```

Явное объявление · строки 3519–3519

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256382"></a>

## vr::IVROverlay::CreateOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3522 · prototype

```
EVROverlayError vr::IVROverlay::CreateOverlay(const char * pchOverlayKey,const char * pchOverlayName,VROverlayHandle_t * pOverlayHandle)
```

Явное объявление · строки 3522–3522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256383"></a>

## vr::IVROverlay::DestroyOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3526 · prototype

```
EVROverlayError vr::IVROverlay::DestroyOverlay(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3526–3526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256384"></a>

## vr::IVROverlay::SetHighQualityOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3533 · prototype

```
EVROverlayError vr::IVROverlay::SetHighQualityOverlay(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3533–3533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256385"></a>

## vr::IVROverlay::GetHighQualityOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3537 · prototype

```
vr::VROverlayHandle_t vr::IVROverlay::GetHighQualityOverlay()
```

Явное объявление · строки 3537–3537

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256386"></a>

## vr::IVROverlay::GetOverlayKey

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3541 · prototype

```
uint32_t vr::IVROverlay::GetOverlayKey(VROverlayHandle_t ulOverlayHandle,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize,EVROverlayError * pError=0L)
```

Явное объявление · строки 3541–3541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256387"></a>

## vr::IVROverlay::GetOverlayName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3545 · prototype

```
uint32_t vr::IVROverlay::GetOverlayName(VROverlayHandle_t ulOverlayHandle,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize,EVROverlayError * pError=0L)
```

Явное объявление · строки 3545–3545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256388"></a>

## vr::IVROverlay::SetOverlayName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3548 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayName(VROverlayHandle_t ulOverlayHandle,const char * pchName)
```

Явное объявление · строки 3548–3548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256389"></a>

## vr::IVROverlay::GetOverlayImageData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3552 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayImageData(VROverlayHandle_t ulOverlayHandle,void * pvBuffer,uint32_t unBufferSize,uint32_t * punWidth,uint32_t * punHeight)
```

Явное объявление · строки 3552–3552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256390"></a>

## vr::IVROverlay::GetOverlayErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3556 · prototype

```
const char * vr::IVROverlay::GetOverlayErrorNameFromEnum(EVROverlayError error)
```

Явное объявление · строки 3556–3556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256391"></a>

## vr::IVROverlay::SetOverlayRenderingPid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3564 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayRenderingPid(VROverlayHandle_t ulOverlayHandle,uint32_t unPID)
```

Явное объявление · строки 3564–3564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256392"></a>

## vr::IVROverlay::GetOverlayRenderingPid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3567 · prototype

```
uint32_t vr::IVROverlay::GetOverlayRenderingPid(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3567–3567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256393"></a>

## vr::IVROverlay::SetOverlayFlag

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3570 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayFlag(VROverlayHandle_t ulOverlayHandle,VROverlayFlags eOverlayFlag,bool bEnabled)
```

Явное объявление · строки 3570–3570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256394"></a>

## vr::IVROverlay::GetOverlayFlag

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3573 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayFlag(VROverlayHandle_t ulOverlayHandle,VROverlayFlags eOverlayFlag,bool * pbEnabled)
```

Явное объявление · строки 3573–3573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256395"></a>

## vr::IVROverlay::SetOverlayColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3576 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayColor(VROverlayHandle_t ulOverlayHandle,float fRed,float fGreen,float fBlue)
```

Явное объявление · строки 3576–3576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256396"></a>

## vr::IVROverlay::GetOverlayColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3579 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayColor(VROverlayHandle_t ulOverlayHandle,float * pfRed,float * pfGreen,float * pfBlue)
```

Явное объявление · строки 3579–3579

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256397"></a>

## vr::IVROverlay::SetOverlayAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3582 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayAlpha(VROverlayHandle_t ulOverlayHandle,float fAlpha)
```

Явное объявление · строки 3582–3582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256398"></a>

## vr::IVROverlay::GetOverlayAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3585 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayAlpha(VROverlayHandle_t ulOverlayHandle,float * pfAlpha)
```

Явное объявление · строки 3585–3585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256399"></a>

## vr::IVROverlay::SetOverlayTexelAspect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3589 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayTexelAspect(VROverlayHandle_t ulOverlayHandle,float fTexelAspect)
```

Явное объявление · строки 3589–3589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256400"></a>

## vr::IVROverlay::GetOverlayTexelAspect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3592 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTexelAspect(VROverlayHandle_t ulOverlayHandle,float * pfTexelAspect)
```

Явное объявление · строки 3592–3592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256401"></a>

## vr::IVROverlay::SetOverlaySortOrder

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3602 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlaySortOrder(VROverlayHandle_t ulOverlayHandle,uint32_t unSortOrder)
```

Явное объявление · строки 3602–3602

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256402"></a>

## vr::IVROverlay::GetOverlaySortOrder

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3605 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlaySortOrder(VROverlayHandle_t ulOverlayHandle,uint32_t * punSortOrder)
```

Явное объявление · строки 3605–3605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256403"></a>

## vr::IVROverlay::SetOverlayWidthInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3608 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayWidthInMeters(VROverlayHandle_t ulOverlayHandle,float fWidthInMeters)
```

Явное объявление · строки 3608–3608

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256404"></a>

## vr::IVROverlay::GetOverlayWidthInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3611 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayWidthInMeters(VROverlayHandle_t ulOverlayHandle,float * pfWidthInMeters)
```

Явное объявление · строки 3611–3611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256405"></a>

## vr::IVROverlay::SetOverlayAutoCurveDistanceRangeInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3615 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayAutoCurveDistanceRangeInMeters(VROverlayHandle_t ulOverlayHandle,float fMinDistanceInMeters,float fMaxDistanceInMeters)
```

Явное объявление · строки 3615–3615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256406"></a>

## vr::IVROverlay::GetOverlayAutoCurveDistanceRangeInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3619 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayAutoCurveDistanceRangeInMeters(VROverlayHandle_t ulOverlayHandle,float * pfMinDistanceInMeters,float * pfMaxDistanceInMeters)
```

Явное объявление · строки 3619–3619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256407"></a>

## vr::IVROverlay::SetOverlayTextureColorSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3623 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayTextureColorSpace(VROverlayHandle_t ulOverlayHandle,EColorSpace eTextureColorSpace)
```

Явное объявление · строки 3623–3623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256408"></a>

## vr::IVROverlay::GetOverlayTextureColorSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3626 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTextureColorSpace(VROverlayHandle_t ulOverlayHandle,EColorSpace * peTextureColorSpace)
```

Явное объявление · строки 3626–3626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256409"></a>

## vr::IVROverlay::SetOverlayTextureBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3629 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayTextureBounds(VROverlayHandle_t ulOverlayHandle,const VRTextureBounds_t * pOverlayTextureBounds)
```

Явное объявление · строки 3629–3629

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256410"></a>

## vr::IVROverlay::GetOverlayTextureBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3632 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTextureBounds(VROverlayHandle_t ulOverlayHandle,VRTextureBounds_t * pOverlayTextureBounds)
```

Явное объявление · строки 3632–3632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256411"></a>

## vr::IVROverlay::GetOverlayRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3635 · prototype

```
uint32_t vr::IVROverlay::GetOverlayRenderModel(vr::VROverlayHandle_t ulOverlayHandle,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize,HmdColor_t * pColor,vr::EVROverlayError * pError)
```

Явное объявление · строки 3635–3635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256412"></a>

## vr::IVROverlay::SetOverlayRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3639 · prototype

```
vr::EVROverlayError vr::IVROverlay::SetOverlayRenderModel(vr::VROverlayHandle_t ulOverlayHandle,const char * pchRenderModel,const HmdColor_t * pColor)
```

Явное объявление · строки 3639–3639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256413"></a>

## vr::IVROverlay::GetOverlayTransformType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3642 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTransformType(VROverlayHandle_t ulOverlayHandle,VROverlayTransformType * peTransformType)
```

Явное объявление · строки 3642–3642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256414"></a>

## vr::IVROverlay::SetOverlayTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3645 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayTransformAbsolute(VROverlayHandle_t ulOverlayHandle,ETrackingUniverseOrigin eTrackingOrigin,const HmdMatrix34_t * pmatTrackingOriginToOverlayTransform)
```

Явное объявление · строки 3645–3645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256415"></a>

## vr::IVROverlay::GetOverlayTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3648 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTransformAbsolute(VROverlayHandle_t ulOverlayHandle,ETrackingUniverseOrigin * peTrackingOrigin,HmdMatrix34_t * pmatTrackingOriginToOverlayTransform)
```

Явное объявление · строки 3648–3648

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256416"></a>

## vr::IVROverlay::SetOverlayTransformTrackedDeviceRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3651 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayTransformTrackedDeviceRelative(VROverlayHandle_t ulOverlayHandle,TrackedDeviceIndex_t unTrackedDevice,const HmdMatrix34_t * pmatTrackedDeviceToOverlayTransform)
```

Явное объявление · строки 3651–3651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256417"></a>

## vr::IVROverlay::GetOverlayTransformTrackedDeviceRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3654 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTransformTrackedDeviceRelative(VROverlayHandle_t ulOverlayHandle,TrackedDeviceIndex_t * punTrackedDevice,HmdMatrix34_t * pmatTrackedDeviceToOverlayTransform)
```

Явное объявление · строки 3654–3654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256418"></a>

## vr::IVROverlay::SetOverlayTransformTrackedDeviceComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3658 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayTransformTrackedDeviceComponent(VROverlayHandle_t ulOverlayHandle,TrackedDeviceIndex_t unDeviceIndex,const char * pchComponentName)
```

Явное объявление · строки 3658–3658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256419"></a>

## vr::IVROverlay::GetOverlayTransformTrackedDeviceComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3661 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTransformTrackedDeviceComponent(VROverlayHandle_t ulOverlayHandle,TrackedDeviceIndex_t * punDeviceIndex,VR_OUT_STRING ()char * pchComponentName,uint32_t unComponentNameSize)
```

Явное объявление · строки 3661–3661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256420"></a>

## vr::IVROverlay::GetOverlayTransformOverlayRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3664 · prototype

```
vr::EVROverlayError vr::IVROverlay::GetOverlayTransformOverlayRelative(VROverlayHandle_t ulOverlayHandle,VROverlayHandle_t * ulOverlayHandleParent,HmdMatrix34_t * pmatParentOverlayToOverlayTransform)
```

Явное объявление · строки 3664–3664

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256421"></a>

## vr::IVROverlay::SetOverlayTransformOverlayRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3667 · prototype

```
vr::EVROverlayError vr::IVROverlay::SetOverlayTransformOverlayRelative(VROverlayHandle_t ulOverlayHandle,VROverlayHandle_t ulOverlayHandleParent,const HmdMatrix34_t * pmatParentOverlayToOverlayTransform)
```

Явное объявление · строки 3667–3667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256422"></a>

## vr::IVROverlay::ShowOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3670 · prototype

```
EVROverlayError vr::IVROverlay::ShowOverlay(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3670–3670

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256423"></a>

## vr::IVROverlay::HideOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3673 · prototype

```
EVROverlayError vr::IVROverlay::HideOverlay(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3673–3673

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256424"></a>

## vr::IVROverlay::IsOverlayVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3676 · prototype

```
bool vr::IVROverlay::IsOverlayVisible(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3676–3676

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256425"></a>

## vr::IVROverlay::GetTransformForOverlayCoordinates

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3679 · prototype

```
EVROverlayError vr::IVROverlay::GetTransformForOverlayCoordinates(VROverlayHandle_t ulOverlayHandle,ETrackingUniverseOrigin eTrackingOrigin,HmdVector2_t coordinatesInOverlay,HmdMatrix34_t * pmatTransform)
```

Явное объявление · строки 3679–3679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256426"></a>

## vr::IVROverlay::PollNextOverlayEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3687 · prototype

```
bool vr::IVROverlay::PollNextOverlayEvent(VROverlayHandle_t ulOverlayHandle,VREvent_t * pEvent,uint32_t uncbVREvent)
```

Явное объявление · строки 3687–3687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256427"></a>

## vr::IVROverlay::GetOverlayInputMethod

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3690 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayInputMethod(VROverlayHandle_t ulOverlayHandle,VROverlayInputMethod * peInputMethod)
```

Явное объявление · строки 3690–3690

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256428"></a>

## vr::IVROverlay::SetOverlayInputMethod

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3693 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayInputMethod(VROverlayHandle_t ulOverlayHandle,VROverlayInputMethod eInputMethod)
```

Явное объявление · строки 3693–3693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256429"></a>

## vr::IVROverlay::GetOverlayMouseScale

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3697 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayMouseScale(VROverlayHandle_t ulOverlayHandle,HmdVector2_t * pvecMouseScale)
```

Явное объявление · строки 3697–3697

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256430"></a>

## vr::IVROverlay::SetOverlayMouseScale

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3701 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayMouseScale(VROverlayHandle_t ulOverlayHandle,const HmdVector2_t * pvecMouseScale)
```

Явное объявление · строки 3701–3701

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256431"></a>

## vr::IVROverlay::ComputeOverlayIntersection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3705 · prototype

```
bool vr::IVROverlay::ComputeOverlayIntersection(VROverlayHandle_t ulOverlayHandle,const VROverlayIntersectionParams_t * pParams,VROverlayIntersectionResults_t * pResults)
```

Явное объявление · строки 3705–3705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256432"></a>

## vr::IVROverlay::IsHoverTargetOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3709 · prototype

```
bool vr::IVROverlay::IsHoverTargetOverlay(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3709–3709

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256433"></a>

## vr::IVROverlay::GetGamepadFocusOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3712 · prototype

```
vr::VROverlayHandle_t vr::IVROverlay::GetGamepadFocusOverlay()
```

Явное объявление · строки 3712–3712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256434"></a>

## vr::IVROverlay::SetGamepadFocusOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3715 · prototype

```
EVROverlayError vr::IVROverlay::SetGamepadFocusOverlay(VROverlayHandle_t ulNewFocusOverlay)
```

Явное объявление · строки 3715–3715

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256435"></a>

## vr::IVROverlay::SetOverlayNeighbor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3720 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayNeighbor(EOverlayDirection eDirection,VROverlayHandle_t ulFrom,VROverlayHandle_t ulTo)
```

Явное объявление · строки 3720–3720

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256436"></a>

## vr::IVROverlay::MoveGamepadFocusToNeighbor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3724 · prototype

```
EVROverlayError vr::IVROverlay::MoveGamepadFocusToNeighbor(EOverlayDirection eDirection,VROverlayHandle_t ulFrom)
```

Явное объявление · строки 3724–3724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256437"></a>

## vr::IVROverlay::SetOverlayDualAnalogTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3727 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayDualAnalogTransform(VROverlayHandle_t ulOverlay,EDualAnalogWhich eWhich,const HmdVector2_t * pvCenter,float fRadius)
```

Явное объявление · строки 3727–3727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256438"></a>

## vr::IVROverlay::GetOverlayDualAnalogTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3730 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayDualAnalogTransform(VROverlayHandle_t ulOverlay,EDualAnalogWhich eWhich,HmdVector2_t * pvCenter,float * pfRadius)
```

Явное объявление · строки 3730–3730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256439"></a>

## vr::IVROverlay::SetOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3741 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayTexture(VROverlayHandle_t ulOverlayHandle,const Texture_t * pTexture)
```

Явное объявление · строки 3741–3741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256440"></a>

## vr::IVROverlay::ClearOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3744 · prototype

```
EVROverlayError vr::IVROverlay::ClearOverlayTexture(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3744–3744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256441"></a>

## vr::IVROverlay::SetOverlayRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3748 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayRaw(VROverlayHandle_t ulOverlayHandle,void * pvBuffer,uint32_t unWidth,uint32_t unHeight,uint32_t unDepth)
```

Явное объявление · строки 3748–3748

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256442"></a>

## vr::IVROverlay::SetOverlayFromFile

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3752 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayFromFile(VROverlayHandle_t ulOverlayHandle,const char * pchFilePath)
```

Явное объявление · строки 3752–3752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256443"></a>

## vr::IVROverlay::GetOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3764 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTexture(VROverlayHandle_t ulOverlayHandle,void ** pNativeTextureHandle,void * pNativeTextureRef,uint32_t * pWidth,uint32_t * pHeight,uint32_t * pNativeFormat,ETextureType * pAPIType,EColorSpace * pColorSpace,VRTextureBounds_t * pTextureBounds)
```

Явное объявление · строки 3764–3764

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256444"></a>

## vr::IVROverlay::ReleaseNativeOverlayHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3769 · prototype

```
EVROverlayError vr::IVROverlay::ReleaseNativeOverlayHandle(VROverlayHandle_t ulOverlayHandle,void * pNativeTextureHandle)
```

Явное объявление · строки 3769–3769

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256445"></a>

## vr::IVROverlay::GetOverlayTextureSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3772 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayTextureSize(VROverlayHandle_t ulOverlayHandle,uint32_t * pWidth,uint32_t * pHeight)
```

Явное объявление · строки 3772–3772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256446"></a>

## vr::IVROverlay::CreateDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3779 · prototype

```
EVROverlayError vr::IVROverlay::CreateDashboardOverlay(const char * pchOverlayKey,const char * pchOverlayFriendlyName,VROverlayHandle_t * pMainHandle,VROverlayHandle_t * pThumbnailHandle)
```

Явное объявление · строки 3779–3779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256447"></a>

## vr::IVROverlay::IsDashboardVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3782 · prototype

```
bool vr::IVROverlay::IsDashboardVisible()
```

Явное объявление · строки 3782–3782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256448"></a>

## vr::IVROverlay::IsActiveDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3785 · prototype

```
bool vr::IVROverlay::IsActiveDashboardOverlay(VROverlayHandle_t ulOverlayHandle)
```

Явное объявление · строки 3785–3785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256449"></a>

## vr::IVROverlay::SetDashboardOverlaySceneProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3788 · prototype

```
EVROverlayError vr::IVROverlay::SetDashboardOverlaySceneProcess(VROverlayHandle_t ulOverlayHandle,uint32_t unProcessId)
```

Явное объявление · строки 3788–3788

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256450"></a>

## vr::IVROverlay::GetDashboardOverlaySceneProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3791 · prototype

```
EVROverlayError vr::IVROverlay::GetDashboardOverlaySceneProcess(VROverlayHandle_t ulOverlayHandle,uint32_t * punProcessId)
```

Явное объявление · строки 3791–3791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256451"></a>

## vr::IVROverlay::ShowDashboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3794 · prototype

```
void vr::IVROverlay::ShowDashboard(const char * pchOverlayToShow)
```

Явное объявление · строки 3794–3794

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256452"></a>

## vr::IVROverlay::GetPrimaryDashboardDevice

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3797 · prototype

```
vr::TrackedDeviceIndex_t vr::IVROverlay::GetPrimaryDashboardDevice()
```

Явное объявление · строки 3797–3797

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256453"></a>

## vr::IVROverlay::ShowKeyboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3804 · prototype

```
EVROverlayError vr::IVROverlay::ShowKeyboard(EGamepadTextInputMode eInputMode,EGamepadTextInputLineMode eLineInputMode,const char * pchDescription,uint32_t unCharMax,const char * pchExistingText,bool bUseMinimalMode,uint64_t uUserValue)
```

Явное объявление · строки 3804–3804

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256454"></a>

## vr::IVROverlay::ShowKeyboardForOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3806 · prototype

```
EVROverlayError vr::IVROverlay::ShowKeyboardForOverlay(VROverlayHandle_t ulOverlayHandle,EGamepadTextInputMode eInputMode,EGamepadTextInputLineMode eLineInputMode,const char * pchDescription,uint32_t unCharMax,const char * pchExistingText,bool bUseMinimalMode,uint64_t uUserValue)
```

Явное объявление · строки 3806–3806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256455"></a>

## vr::IVROverlay::GetKeyboardText

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3809 · prototype

```
uint32_t vr::IVROverlay::GetKeyboardText(VR_OUT_STRING ()char * pchText,uint32_t cchText)
```

Явное объявление · строки 3809–3809

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256456"></a>

## vr::IVROverlay::HideKeyboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3812 · prototype

```
void vr::IVROverlay::HideKeyboard()
```

Явное объявление · строки 3812–3812

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256457"></a>

## vr::IVROverlay::SetKeyboardTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3815 · prototype

```
void vr::IVROverlay::SetKeyboardTransformAbsolute(ETrackingUniverseOrigin eTrackingOrigin,const HmdMatrix34_t * pmatTrackingOriginToKeyboardTransform)
```

Явное объявление · строки 3815–3815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256458"></a>

## vr::IVROverlay::SetKeyboardPositionForOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3818 · prototype

```
void vr::IVROverlay::SetKeyboardPositionForOverlay(VROverlayHandle_t ulOverlayHandle,HmdRect2_t avoidRect)
```

Явное объявление · строки 3818–3818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256459"></a>

## vr::IVROverlay::SetOverlayIntersectionMask

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3826 · prototype

```
EVROverlayError vr::IVROverlay::SetOverlayIntersectionMask(VROverlayHandle_t ulOverlayHandle,VROverlayIntersectionMaskPrimitive_t * pMaskPrimitives,uint32_t unNumMaskPrimitives,uint32_t unPrimitiveSize=sizeof (VROverlayIntersectionMaskPrimitive_t))
```

Явное объявление · строки 3826–3826

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256460"></a>

## vr::IVROverlay::GetOverlayFlags

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3828 · prototype

```
EVROverlayError vr::IVROverlay::GetOverlayFlags(VROverlayHandle_t ulOverlayHandle,uint32_t * pFlags)
```

Явное объявление · строки 3828–3828

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256461"></a>

## vr::IVROverlay::ShowMessageOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3835 · prototype

```
VRMessageOverlayResponse vr::IVROverlay::ShowMessageOverlay(const char * pchText,const char * pchCaption,const char * pchButton0Text,const char * pchButton1Text=nullptr,const char * pchButton2Text=nullptr,const char * pchButton3Text=nullptr)
```

Явное объявление · строки 3835–3835

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256462"></a>

## vr::IVROverlay::CloseMessageOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3838 · prototype

```
void vr::IVROverlay::CloseMessageOverlay()
```

Явное объявление · строки 3838–3838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256463"></a>

## vr::IVRRenderModels::LoadRenderModel_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3965 · prototype

```
EVRRenderModelError vr::IVRRenderModels::LoadRenderModel_Async(const char * pchRenderModelName,RenderModel_t ** ppRenderModel)
```

Явное объявление · строки 3965–3965

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256464"></a>

## vr::IVRRenderModels::FreeRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3969 · prototype

```
void vr::IVRRenderModels::FreeRenderModel(RenderModel_t * pRenderModel)
```

Явное объявление · строки 3969–3969

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256465"></a>

## vr::IVRRenderModels::LoadTexture_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3972 · prototype

```
EVRRenderModelError vr::IVRRenderModels::LoadTexture_Async(TextureID_t textureId,RenderModel_TextureMap_t ** ppTexture)
```

Явное объявление · строки 3972–3972

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256466"></a>

## vr::IVRRenderModels::FreeTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3976 · prototype

```
void vr::IVRRenderModels::FreeTexture(RenderModel_TextureMap_t * pTexture)
```

Явное объявление · строки 3976–3976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256467"></a>

## vr::IVRRenderModels::LoadTextureD3D11_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3979 · prototype

```
EVRRenderModelError vr::IVRRenderModels::LoadTextureD3D11_Async(TextureID_t textureId,void * pD3D11Device,void ** ppD3D11Texture2D)
```

Явное объявление · строки 3979–3979

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256468"></a>

## vr::IVRRenderModels::LoadIntoTextureD3D11_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3982 · prototype

```
EVRRenderModelError vr::IVRRenderModels::LoadIntoTextureD3D11_Async(TextureID_t textureId,void * pDstTexture)
```

Явное объявление · строки 3982–3982

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256469"></a>

## vr::IVRRenderModels::FreeTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3985 · prototype

```
void vr::IVRRenderModels::FreeTextureD3D11(void * pD3D11Texture2D)
```

Явное объявление · строки 3985–3985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256470"></a>

## vr::IVRRenderModels::GetRenderModelName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3990 · prototype

```
uint32_t vr::IVRRenderModels::GetRenderModelName(uint32_t unRenderModelIndex,VR_OUT_STRING ()char * pchRenderModelName,uint32_t unRenderModelNameLen)
```

Явное объявление · строки 3990–3990

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256471"></a>

## vr::IVRRenderModels::GetRenderModelCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 3993 · prototype

```
uint32_t vr::IVRRenderModels::GetRenderModelCount()
```

Явное объявление · строки 3993–3993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256472"></a>

## vr::IVRRenderModels::GetComponentCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4003 · prototype

```
uint32_t vr::IVRRenderModels::GetComponentCount(const char * pchRenderModelName)
```

Явное объявление · строки 4003–4003

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256473"></a>

## vr::IVRRenderModels::GetComponentName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4008 · prototype

```
uint32_t vr::IVRRenderModels::GetComponentName(const char * pchRenderModelName,uint32_t unComponentIndex,VR_OUT_STRING ()char * pchComponentName,uint32_t unComponentNameLen)
```

Явное объявление · строки 4008–4008

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256474"></a>

## vr::IVRRenderModels::GetComponentButtonMask

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4014 · prototype

```
uint64_t vr::IVRRenderModels::GetComponentButtonMask(const char * pchRenderModelName,const char * pchComponentName)
```

Явное объявление · строки 4014–4014

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256475"></a>

## vr::IVRRenderModels::GetComponentRenderModelName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4019 · prototype

```
uint32_t vr::IVRRenderModels::GetComponentRenderModelName(const char * pchRenderModelName,const char * pchComponentName,VR_OUT_STRING ()char * pchComponentRenderModelName,uint32_t unComponentRenderModelNameLen)
```

Явное объявление · строки 4019–4019

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256476"></a>

## vr::IVRRenderModels::GetComponentStateForDevicePath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4029 · prototype

```
bool vr::IVRRenderModels::GetComponentStateForDevicePath(const char * pchRenderModelName,const char * pchComponentName,vr::VRInputValueHandle_t devicePath,const vr::RenderModel_ControllerMode_State_t * pState,vr::RenderModel_ComponentState_t * pComponentState)
```

Явное объявление · строки 4029–4029

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256477"></a>

## vr::IVRRenderModels::GetComponentState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4032 · prototype

```
bool vr::IVRRenderModels::GetComponentState(const char * pchRenderModelName,const char * pchComponentName,const vr::VRControllerState_t * pControllerState,const RenderModel_ControllerMode_State_t * pState,RenderModel_ComponentState_t * pComponentState)
```

Явное объявление · строки 4032–4032

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256478"></a>

## vr::IVRRenderModels::RenderModelHasComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4035 · prototype

```
bool vr::IVRRenderModels::RenderModelHasComponent(const char * pchRenderModelName,const char * pchComponentName)
```

Явное объявление · строки 4035–4035

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256479"></a>

## vr::IVRRenderModels::GetRenderModelThumbnailURL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4038 · prototype

```
uint32_t vr::IVRRenderModels::GetRenderModelThumbnailURL(const char * pchRenderModelName,VR_OUT_STRING ()char * pchThumbnailURL,uint32_t unThumbnailURLLen,vr::EVRRenderModelError * peError)
```

Явное объявление · строки 4038–4038

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256480"></a>

## vr::IVRRenderModels::GetRenderModelOriginalPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4043 · prototype

```
uint32_t vr::IVRRenderModels::GetRenderModelOriginalPath(const char * pchRenderModelName,VR_OUT_STRING ()char * pchOriginalPath,uint32_t unOriginalPathLen,vr::EVRRenderModelError * peError)
```

Явное объявление · строки 4043–4043

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256481"></a>

## vr::IVRRenderModels::GetRenderModelErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4046 · prototype

```
const char * vr::IVRRenderModels::GetRenderModelErrorNameFromEnum(vr::EVRRenderModelError error)
```

Явное объявление · строки 4046–4046

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256482"></a>

## vr::IVRExtendedDisplay::GetWindowBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4065 · prototype

```
void vr::IVRExtendedDisplay::GetWindowBounds(int32_t * pnX,int32_t * pnY,uint32_t * pnWidth,uint32_t * pnHeight)
```

Явное объявление · строки 4065–4065

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256483"></a>

## vr::IVRExtendedDisplay::GetEyeOutputViewport

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4068 · prototype

```
void vr::IVRExtendedDisplay::GetEyeOutputViewport(EVREye eEye,uint32_t * pnX,uint32_t * pnY,uint32_t * pnWidth,uint32_t * pnHeight)
```

Явное объявление · строки 4068–4068

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256484"></a>

## vr::IVRExtendedDisplay::GetDXGIOutputInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4074 · prototype

```
void vr::IVRExtendedDisplay::GetDXGIOutputInfo(int32_t * pnAdapterIndex,int32_t * pnAdapterOutputIndex)
```

Явное объявление · строки 4074–4074

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256485"></a>

## vr::IVRTrackedCamera::GetCameraErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4091 · prototype

```
const char * vr::IVRTrackedCamera::GetCameraErrorNameFromEnum(vr::EVRTrackedCameraError eCameraError)
```

Явное объявление · строки 4091–4091

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256486"></a>

## vr::IVRTrackedCamera::HasCamera

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4094 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::HasCamera(vr::TrackedDeviceIndex_t nDeviceIndex,bool * pHasCamera)
```

Явное объявление · строки 4094–4094

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256487"></a>

## vr::IVRTrackedCamera::GetCameraFrameSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4097 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::GetCameraFrameSize(vr::TrackedDeviceIndex_t nDeviceIndex,vr::EVRTrackedCameraFrameType eFrameType,uint32_t * pnWidth,uint32_t * pnHeight,uint32_t * pnFrameBufferSize)
```

Явное объявление · строки 4097–4097

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256488"></a>

## vr::IVRTrackedCamera::GetCameraIntrinsics

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4099 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::GetCameraIntrinsics(vr::TrackedDeviceIndex_t nDeviceIndex,uint32_t nCameraIndex,vr::EVRTrackedCameraFrameType eFrameType,vr::HmdVector2_t * pFocalLength,vr::HmdVector2_t * pCenter)
```

Явное объявление · строки 4099–4099

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256489"></a>

## vr::IVRTrackedCamera::GetCameraProjection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4101 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::GetCameraProjection(vr::TrackedDeviceIndex_t nDeviceIndex,uint32_t nCameraIndex,vr::EVRTrackedCameraFrameType eFrameType,float flZNear,float flZFar,vr::HmdMatrix44_t * pProjection)
```

Явное объявление · строки 4101–4101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256490"></a>

## vr::IVRTrackedCamera::AcquireVideoStreamingService

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4107 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::AcquireVideoStreamingService(vr::TrackedDeviceIndex_t nDeviceIndex,vr::TrackedCameraHandle_t * pHandle)
```

Явное объявление · строки 4107–4107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256491"></a>

## vr::IVRTrackedCamera::ReleaseVideoStreamingService

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4108 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::ReleaseVideoStreamingService(vr::TrackedCameraHandle_t hTrackedCamera)
```

Явное объявление · строки 4108–4108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256492"></a>

## vr::IVRTrackedCamera::GetVideoStreamFrameBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4115 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::GetVideoStreamFrameBuffer(vr::TrackedCameraHandle_t hTrackedCamera,vr::EVRTrackedCameraFrameType eFrameType,void * pFrameBuffer,uint32_t nFrameBufferSize,vr::CameraVideoStreamFrameHeader_t * pFrameHeader,uint32_t nFrameHeaderSize)
```

Явное объявление · строки 4115–4115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256493"></a>

## vr::IVRTrackedCamera::GetVideoStreamTextureSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4118 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::GetVideoStreamTextureSize(vr::TrackedDeviceIndex_t nDeviceIndex,vr::EVRTrackedCameraFrameType eFrameType,vr::VRTextureBounds_t * pTextureBounds,uint32_t * pnWidth,uint32_t * pnHeight)
```

Явное объявление · строки 4118–4118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256494"></a>

## vr::IVRTrackedCamera::GetVideoStreamTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4126 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::GetVideoStreamTextureD3D11(vr::TrackedCameraHandle_t hTrackedCamera,vr::EVRTrackedCameraFrameType eFrameType,void * pD3D11DeviceOrResource,void ** ppD3D11ShaderResourceView,vr::CameraVideoStreamFrameHeader_t * pFrameHeader,uint32_t nFrameHeaderSize)
```

Явное объявление · строки 4126–4126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256495"></a>

## vr::IVRTrackedCamera::GetVideoStreamTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4129 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::GetVideoStreamTextureGL(vr::TrackedCameraHandle_t hTrackedCamera,vr::EVRTrackedCameraFrameType eFrameType,vr::glUInt_t * pglTextureId,vr::CameraVideoStreamFrameHeader_t * pFrameHeader,uint32_t nFrameHeaderSize)
```

Явное объявление · строки 4129–4129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256496"></a>

## vr::IVRTrackedCamera::ReleaseVideoStreamTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4130 · prototype

```
vr::EVRTrackedCameraError vr::IVRTrackedCamera::ReleaseVideoStreamTextureGL(vr::TrackedCameraHandle_t hTrackedCamera,vr::glUInt_t glTextureId)
```

Явное объявление · строки 4130–4130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256497"></a>

## vr::IVRScreenshots::RequestScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4188 · prototype

```
vr::EVRScreenshotError vr::IVRScreenshots::RequestScreenshot(vr::ScreenshotHandle_t * pOutScreenshotHandle,vr::EVRScreenshotType type,const char * pchPreviewFilename,const char * pchVRFilename)
```

Явное объявление · строки 4188–4188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256498"></a>

## vr::IVRScreenshots::HookScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4198 · prototype

```
vr::EVRScreenshotError vr::IVRScreenshots::HookScreenshot(VR_ARRAY_COUNT (numTypes)const vr::EVRScreenshotType * pSupportedTypes,int numTypes)
```

Явное объявление · строки 4198–4198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256499"></a>

## vr::IVRScreenshots::GetScreenshotPropertyType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4203 · prototype

```
vr::EVRScreenshotType vr::IVRScreenshots::GetScreenshotPropertyType(vr::ScreenshotHandle_t screenshotHandle,vr::EVRScreenshotError * pError)
```

Явное объявление · строки 4203–4203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256500"></a>

## vr::IVRScreenshots::GetScreenshotPropertyFilename

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4208 · prototype

```
uint32_t vr::IVRScreenshots::GetScreenshotPropertyFilename(vr::ScreenshotHandle_t screenshotHandle,vr::EVRScreenshotPropertyFilenames filenameType,VR_OUT_STRING ()char * pchFilename,uint32_t cchFilename,vr::EVRScreenshotError * pError)
```

Явное объявление · строки 4208–4208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256501"></a>

## vr::IVRScreenshots::UpdateScreenshotProgress

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4214 · prototype

```
vr::EVRScreenshotError vr::IVRScreenshots::UpdateScreenshotProgress(vr::ScreenshotHandle_t screenshotHandle,float flProgress)
```

Явное объявление · строки 4214–4214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256502"></a>

## vr::IVRScreenshots::TakeStereoScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4223 · prototype

```
vr::EVRScreenshotError vr::IVRScreenshots::TakeStereoScreenshot(vr::ScreenshotHandle_t * pOutScreenshotHandle,const char * pchPreviewFilename,const char * pchVRFilename)
```

Явное объявление · строки 4223–4223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256503"></a>

## vr::IVRScreenshots::SubmitScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4236 · prototype

```
vr::EVRScreenshotError vr::IVRScreenshots::SubmitScreenshot(vr::ScreenshotHandle_t screenshotHandle,vr::EVRScreenshotType type,const char * pchSourcePreviewFilename,const char * pchSourceVRFilename)
```

Явное объявление · строки 4236–4236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256504"></a>

## vr::IVRResources::LoadSharedResource

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4259 · prototype

```
uint32_t vr::IVRResources::LoadSharedResource(const char * pchResourceName,char * pchBuffer,uint32_t unBufferLen)
```

Явное объявление · строки 4259–4259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256505"></a>

## vr::IVRResources::GetResourceFullPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4264 · prototype

```
uint32_t vr::IVRResources::GetResourceFullPath(const char * pchResourceName,const char * pchResourceTypeDirectory,VR_OUT_STRING ()char * pchPathBuffer,uint32_t unBufferLen)
```

Явное объявление · строки 4264–4264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256506"></a>

## vr::IVRDriverManager::GetDriverCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4278 · prototype

```
uint32_t vr::IVRDriverManager::GetDriverCount() const
```

Явное объявление · строки 4278–4278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256507"></a>

## vr::IVRDriverManager::GetDriverName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4281 · prototype

```
uint32_t vr::IVRDriverManager::GetDriverName(vr::DriverId_t nDriver,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize)
```

Явное объявление · строки 4281–4281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256508"></a>

## vr::IVRDriverManager::GetDriverHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4283 · prototype

```
DriverHandle_t vr::IVRDriverManager::GetDriverHandle(const char * pchDriverName)
```

Явное объявление · строки 4283–4283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256509"></a>

## vr::IVRDriverManager::IsEnabled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4285 · prototype

```
bool vr::IVRDriverManager::IsEnabled(vr::DriverId_t nDriver) const
```

Явное объявление · строки 4285–4285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256510"></a>

## vr::IVRInput::SetActionManifestPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4489 · prototype

```
EVRInputError vr::IVRInput::SetActionManifestPath(const char * pchActionManifestPath)
```

Явное объявление · строки 4489–4489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256511"></a>

## vr::IVRInput::GetActionSetHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4492 · prototype

```
EVRInputError vr::IVRInput::GetActionSetHandle(const char * pchActionSetName,VRActionSetHandle_t * pHandle)
```

Явное объявление · строки 4492–4492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256512"></a>

## vr::IVRInput::GetActionHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4495 · prototype

```
EVRInputError vr::IVRInput::GetActionHandle(const char * pchActionName,VRActionHandle_t * pHandle)
```

Явное объявление · строки 4495–4495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256513"></a>

## vr::IVRInput::GetInputSourceHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4498 · prototype

```
EVRInputError vr::IVRInput::GetInputSourceHandle(const char * pchInputSourcePath,VRInputValueHandle_t * pHandle)
```

Явное объявление · строки 4498–4498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256514"></a>

## vr::IVRInput::UpdateActionState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4504 · prototype

```
EVRInputError vr::IVRInput::UpdateActionState(VR_ARRAY_COUNT (unSetCount)VRActiveActionSet_t * pSets,uint32_t unSizeOfVRSelectedActionSet_t,uint32_t unSetCount)
```

Явное объявление · строки 4504–4504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256515"></a>

## vr::IVRInput::GetDigitalActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4508 · prototype

```
EVRInputError vr::IVRInput::GetDigitalActionData(VRActionHandle_t action,InputDigitalActionData_t * pActionData,uint32_t unActionDataSize,VRInputValueHandle_t ulRestrictToDevice)
```

Явное объявление · строки 4508–4508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256516"></a>

## vr::IVRInput::GetAnalogActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4512 · prototype

```
EVRInputError vr::IVRInput::GetAnalogActionData(VRActionHandle_t action,InputAnalogActionData_t * pActionData,uint32_t unActionDataSize,VRInputValueHandle_t ulRestrictToDevice)
```

Явное объявление · строки 4512–4512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256517"></a>

## vr::IVRInput::GetPoseActionDataRelativeToNow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4516 · prototype

```
EVRInputError vr::IVRInput::GetPoseActionDataRelativeToNow(VRActionHandle_t action,ETrackingUniverseOrigin eOrigin,float fPredictedSecondsFromNow,InputPoseActionData_t * pActionData,uint32_t unActionDataSize,VRInputValueHandle_t ulRestrictToDevice)
```

Явное объявление · строки 4516–4516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256518"></a>

## vr::IVRInput::GetPoseActionDataForNextFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4520 · prototype

```
EVRInputError vr::IVRInput::GetPoseActionDataForNextFrame(VRActionHandle_t action,ETrackingUniverseOrigin eOrigin,InputPoseActionData_t * pActionData,uint32_t unActionDataSize,VRInputValueHandle_t ulRestrictToDevice)
```

Явное объявление · строки 4520–4520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256519"></a>

## vr::IVRInput::GetSkeletalActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4523 · prototype

```
EVRInputError vr::IVRInput::GetSkeletalActionData(VRActionHandle_t action,InputSkeletalActionData_t * pActionData,uint32_t unActionDataSize)
```

Явное объявление · строки 4523–4523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256520"></a>

## vr::IVRInput::GetBoneCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4528 · prototype

```
EVRInputError vr::IVRInput::GetBoneCount(VRActionHandle_t action,uint32_t * pBoneCount)
```

Явное объявление · строки 4528–4528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256521"></a>

## vr::IVRInput::GetBoneHierarchy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4531 · prototype

```
EVRInputError vr::IVRInput::GetBoneHierarchy(VRActionHandle_t action,VR_ARRAY_COUNT (unIndexArayCount)BoneIndex_t * pParentIndices,uint32_t unIndexArayCount)
```

Явное объявление · строки 4531–4531

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256522"></a>

## vr::IVRInput::GetBoneName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4534 · prototype

```
EVRInputError vr::IVRInput::GetBoneName(VRActionHandle_t action,BoneIndex_t nBoneIndex,VR_OUT_STRING ()char * pchBoneName,uint32_t unNameBufferSize)
```

Явное объявление · строки 4534–4534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256523"></a>

## vr::IVRInput::GetSkeletalReferenceTransforms

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4537 · prototype

```
EVRInputError vr::IVRInput::GetSkeletalReferenceTransforms(VRActionHandle_t action,EVRSkeletalTransformSpace eTransformSpace,EVRSkeletalReferencePose eReferencePose,VR_ARRAY_COUNT (unTransformArrayCount)VRBoneTransform_t * pTransformArray,uint32_t unTransformArrayCount)
```

Явное объявление · строки 4537–4537

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256524"></a>

## vr::IVRInput::GetSkeletalTrackingLevel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4540 · prototype

```
EVRInputError vr::IVRInput::GetSkeletalTrackingLevel(VRActionHandle_t action,EVRSkeletalTrackingLevel * pSkeletalTrackingLevel)
```

Явное объявление · строки 4540–4540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256525"></a>

## vr::IVRInput::GetSkeletalBoneData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4545 · prototype

```
EVRInputError vr::IVRInput::GetSkeletalBoneData(VRActionHandle_t action,EVRSkeletalTransformSpace eTransformSpace,EVRSkeletalMotionRange eMotionRange,VR_ARRAY_COUNT (unTransformArrayCount)VRBoneTransform_t * pTransformArray,uint32_t unTransformArrayCount)
```

Явное объявление · строки 4545–4545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256526"></a>

## vr::IVRInput::GetSkeletalSummaryData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4548 · prototype

```
EVRInputError vr::IVRInput::GetSkeletalSummaryData(VRActionHandle_t action,EVRSummaryType eSummaryType,VRSkeletalSummaryData_t * pSkeletalSummaryData)
```

Явное объявление · строки 4548–4548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256527"></a>

## vr::IVRInput::GetSkeletalBoneDataCompressed

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4553 · prototype

```
EVRInputError vr::IVRInput::GetSkeletalBoneDataCompressed(VRActionHandle_t action,EVRSkeletalMotionRange eMotionRange,VR_OUT_BUFFER_COUNT (unCompressedSize)void * pvCompressedData,uint32_t unCompressedSize,uint32_t * punRequiredCompressedSize)
```

Явное объявление · строки 4553–4553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256528"></a>

## vr::IVRInput::DecompressSkeletalBoneData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4556 · prototype

```
EVRInputError vr::IVRInput::DecompressSkeletalBoneData(const void * pvCompressedBuffer,uint32_t unCompressedBufferSize,EVRSkeletalTransformSpace eTransformSpace,VR_ARRAY_COUNT (unTransformArrayCount)VRBoneTransform_t * pTransformArray,uint32_t unTransformArrayCount)
```

Явное объявление · строки 4556–4556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256529"></a>

## vr::IVRInput::TriggerHapticVibrationAction

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4561 · prototype

```
EVRInputError vr::IVRInput::TriggerHapticVibrationAction(VRActionHandle_t action,float fStartSecondsFromNow,float fDurationSeconds,float fFrequency,float fAmplitude,VRInputValueHandle_t ulRestrictToDevice)
```

Явное объявление · строки 4561–4561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256530"></a>

## vr::IVRInput::GetActionOrigins

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4566 · prototype

```
EVRInputError vr::IVRInput::GetActionOrigins(VRActionSetHandle_t actionSetHandle,VRActionHandle_t digitalActionHandle,VR_ARRAY_COUNT (originOutCount)VRInputValueHandle_t * originsOut,uint32_t originOutCount)
```

Явное объявление · строки 4566–4566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256531"></a>

## vr::IVRInput::GetOriginLocalizedName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4570 · prototype

```
EVRInputError vr::IVRInput::GetOriginLocalizedName(VRInputValueHandle_t origin,VR_OUT_STRING ()char * pchNameArray,uint32_t unNameArraySize,int32_t unStringSectionsToInclude)
```

Явное объявление · строки 4570–4570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256532"></a>

## vr::IVRInput::GetOriginTrackedDeviceInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4573 · prototype

```
EVRInputError vr::IVRInput::GetOriginTrackedDeviceInfo(VRInputValueHandle_t origin,InputOriginInfo_t * pOriginInfo,uint32_t unOriginInfoSize)
```

Явное объявление · строки 4573–4573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256533"></a>

## vr::IVRInput::GetActionBindingInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4576 · prototype

```
EVRInputError vr::IVRInput::GetActionBindingInfo(VRActionHandle_t action,InputBindingInfo_t * pOriginInfo,uint32_t unBindingInfoSize,uint32_t unBindingInfoCount,uint32_t * punReturnedBindingInfoCount)
```

Явное объявление · строки 4576–4576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256534"></a>

## vr::IVRInput::ShowActionOrigins

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4579 · prototype

```
EVRInputError vr::IVRInput::ShowActionOrigins(VRActionSetHandle_t actionSetHandle,VRActionHandle_t ulActionHandle)
```

Явное объявление · строки 4579–4579

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256535"></a>

## vr::IVRInput::ShowBindingsForActionSet

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4582 · prototype

```
EVRInputError vr::IVRInput::ShowBindingsForActionSet(VR_ARRAY_COUNT (unSetCount)VRActiveActionSet_t * pSets,uint32_t unSizeOfVRSelectedActionSet_t,uint32_t unSetCount,VRInputValueHandle_t originToHighlight)
```

Явное объявление · строки 4582–4582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256536"></a>

## vr::IVRInput::IsUsingLegacyInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4585 · prototype

```
bool vr::IVRInput::IsUsingLegacyInput()
```

Явное объявление · строки 4585–4585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256537"></a>

## vr::IVRIOBuffer::Open

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4624 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Open(const char * pchPath,vr::EIOBufferMode mode,uint32_t unElementSize,uint32_t unElements,vr::IOBufferHandle_t * pulBuffer)
```

Явное объявление · строки 4624–4624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256538"></a>

## vr::IVRIOBuffer::Close

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4627 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Close(vr::IOBufferHandle_t ulBuffer)
```

Явное объявление · строки 4627–4627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256539"></a>

## vr::IVRIOBuffer::Read

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4630 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Read(vr::IOBufferHandle_t ulBuffer,void * pDst,uint32_t unBytes,uint32_t * punRead)
```

Явное объявление · строки 4630–4630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256540"></a>

## vr::IVRIOBuffer::Write

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4633 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Write(vr::IOBufferHandle_t ulBuffer,void * pSrc,uint32_t unBytes)
```

Явное объявление · строки 4633–4633

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256541"></a>

## vr::IVRIOBuffer::PropertyContainer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4636 · prototype

```
vr::PropertyContainerHandle_t vr::IVRIOBuffer::PropertyContainer(vr::IOBufferHandle_t ulBuffer)
```

Явное объявление · строки 4636–4636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256542"></a>

## vr::IVRIOBuffer::HasReaders

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4639 · prototype

```
bool vr::IVRIOBuffer::HasReaders(vr::IOBufferHandle_t ulBuffer)
```

Явное объявление · строки 4639–4639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256543"></a>

## vr::IVRSpatialAnchors::CreateSpatialAnchorFromDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4662 · prototype

```
EVRSpatialAnchorError vr::IVRSpatialAnchors::CreateSpatialAnchorFromDescriptor(const char * pchDescriptor,SpatialAnchorHandle_t * pHandleOut)
```

Явное объявление · строки 4662–4662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256544"></a>

## vr::IVRSpatialAnchors::CreateSpatialAnchorFromPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4677 · prototype

```
EVRSpatialAnchorError vr::IVRSpatialAnchors::CreateSpatialAnchorFromPose(TrackedDeviceIndex_t unDeviceIndex,ETrackingUniverseOrigin eOrigin,SpatialAnchorPose_t * pPose,SpatialAnchorHandle_t * pHandleOut)
```

Явное объявление · строки 4677–4677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256545"></a>

## vr::IVRSpatialAnchors::GetSpatialAnchorPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4681 · prototype

```
EVRSpatialAnchorError vr::IVRSpatialAnchors::GetSpatialAnchorPose(SpatialAnchorHandle_t unHandle,ETrackingUniverseOrigin eOrigin,SpatialAnchorPose_t * pPoseOut)
```

Явное объявление · строки 4681–4681

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256546"></a>

## vr::IVRSpatialAnchors::GetSpatialAnchorDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4689 · prototype

```
EVRSpatialAnchorError vr::IVRSpatialAnchors::GetSpatialAnchorDescriptor(SpatialAnchorHandle_t unHandle,VR_OUT_STRING ()char * pchDescriptorOut,uint32_t * punDescriptorBufferLenInOut)
```

Явное объявление · строки 4689–4689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256547"></a>

## vr::IVRDebug::EmitVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4716 · prototype

```
EVRDebugError vr::IVRDebug::EmitVrProfilerEvent(const char * pchMessage)
```

Явное объявление · строки 4716–4716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256548"></a>

## vr::IVRDebug::BeginVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4721 · prototype

```
EVRDebugError vr::IVRDebug::BeginVrProfilerEvent(VrProfilerEventHandle_t * pHandleOut)
```

Явное объявление · строки 4721–4721

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256549"></a>

## vr::IVRDebug::FinishVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4727 · prototype

```
EVRDebugError vr::IVRDebug::FinishVrProfilerEvent(VrProfilerEventHandle_t hHandle,const char * pchMessage)
```

Явное объявление · строки 4727–4727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256550"></a>

## vr::IVRDebug::DriverDebugRequest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4732 · prototype

```
uint32_t vr::IVRDebug::DriverDebugRequest(vr::TrackedDeviceIndex_t unDeviceIndex,const char * pchRequest,VR_OUT_STRING ()char * pchResponseBuffer,uint32_t unResponseBufferSize)
```

Явное объявление · строки 4732–4732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256551"></a>

## vr::VR_Init

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4757 · prototype

```
IVRSystem * vr::VR_Init(EVRInitError * peError,EVRApplicationType eApplicationType,const char * pStartupInfo=nullptr)
```

[Разбор связанной реализации](symbols-0257.md#sym-256607)

Комментарий исходника

```
Finds the active installation of the VR API and initializes it. The provided path must be absolute
or relative to the current working directory. These are the local install versions of the equivalent
functions in steamvr.h and will work without a local Steam install.

This path is to the "root" of the VR API install. That's the directory with
the "drivers" directory and a platform (i.e. "win32") directory in it, not the directory with the DLL itself.

pStartupInfo is reserved for future use.
```

<a id="sym-256552"></a>

## vr::VR_Shutdown

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4761 · prototype

```
void vr::VR_Shutdown()
```

[Разбор связанной реализации](symbols-0257.md#sym-256608)

Комментарий исходника

```
unloads vrclient.dll. Any interface pointers from the interface are
invalid after this point
```

<a id="sym-256553"></a>

## vr::VR_IsHmdPresent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4767 · prototype

```
VR_INTERFACE bool VR_CALLTYPE vr::VR_IsHmdPresent()
```

Комментарий исходника

```
Returns true if there is an HMD attached. This check is as lightweight as possible and
can be called outside of VR_Init/VR_Shutdown. It should be used when an application wants
to know if initializing VR is a possibility but isn't ready to take that step yet.
```

<a id="sym-256554"></a>

## vr::VR_IsRuntimeInstalled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4770 · prototype

```
VR_INTERFACE bool VR_CALLTYPE vr::VR_IsRuntimeInstalled()
```

Комментарий исходника

```
Returns true if the OpenVR runtime is installed.
```

<a id="sym-256555"></a>

## vr::VR_GetRuntimePath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4773 · prototype

```
VR_INTERFACE bool vr::VR_GetRuntimePath(VR_OUT_STRING ()char * pchPathBuffer,uint32_t unBufferSize,uint32_t * punRequiredBufferSize)
```

Комментарий исходника

```
Returns where the OpenVR runtime is installed.
```

<a id="sym-256556"></a>

## vr::VR_GetVRInitErrorAsSymbol

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4776 · prototype

```
VR_INTERFACE const char * VR_CALLTYPE vr::VR_GetVRInitErrorAsSymbol(EVRInitError error)
```

Комментарий исходника

```
Returns the name of the enum value for an EVRInitError. This function may be called outside of VR_Init()/VR_Shutdown().
```

<a id="sym-256557"></a>

## vr::VR_GetVRInitErrorAsEnglishDescription

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4780 · prototype

```
VR_INTERFACE const char * VR_CALLTYPE vr::VR_GetVRInitErrorAsEnglishDescription(EVRInitError error)
```

Комментарий исходника

```
Returns an English string for an EVRInitError. Applications should call VR_GetVRInitErrorAsSymbol instead and
use that as a key to look up their own localized error message. This function may be called outside of VR_Init()/VR_Shutdown().
```

<a id="sym-256558"></a>

## vr::VR_GetGenericInterface

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4785 · prototype

```
VR_INTERFACE void * VR_CALLTYPE vr::VR_GetGenericInterface(const char * pchInterfaceVersion,EVRInitError * peError)
```

Комментарий исходника

```
Returns the interface of the specified version. This method must be called after VR_Init. The
pointer returned is valid until VR_Shutdown is called.
```

<a id="sym-256559"></a>

## vr::VR_IsInterfaceVersionValid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4789 · prototype

```
VR_INTERFACE bool VR_CALLTYPE vr::VR_IsInterfaceVersionValid(const char * pchInterfaceVersion)
```

Комментарий исходника

```
Returns whether the interface of the specified version exists.
```

<a id="sym-256560"></a>

## vr::VR_GetInitToken

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4792 · prototype

```
VR_INTERFACE uint32_t VR_CALLTYPE vr::VR_GetInitToken()
```

Комментарий исходника

```
Returns a token that represents whether the VR interface handles need to be reloaded
```

<a id="sym-256561"></a>

## vr::VRToken

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4813 · function

```
uint32_t & vr::VRToken()
```

Границы Ctags · строки 4813–4817

```
4815 Объявляет — static uint32_t token;
4816 Возвращает token
```

<a id="sym-256562"></a>

## vr::COpenVRContext::COpenVRContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4822 · function

```
vr::COpenVRContext::COpenVRContext()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4822–4822

```
4822 Вызывает Clear()
```

<a id="sym-256563"></a>

## vr::COpenVRContext::Clear

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4823 · prototype

```
void vr::COpenVRContext::Clear()
```

[Разбор связанной реализации](symbols-0257.md#sym-256603)

<a id="sym-256564"></a>

## vr::COpenVRContext::CheckClear

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4825 · function

```
void vr::COpenVRContext::CheckClear()
```

AST · строки 4825–4832

```
4827 Если ( VRToken() != VR_GetInitToken() )
4829   Вызывает Clear()
4830   Записывает в VRToken() значение VR_GetInitToken()
```

<a id="sym-256565"></a>

## vr::COpenVRContext::VRSystem

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4834 · function

```
IVRSystem * vr::COpenVRContext::VRSystem()
```

AST · строки 4834–4843

```
4836 Вызывает CheckClear()
4837 Если ( m_pVRSystem == nullptr )
4839   Объявляет — EVRInitError eError;
4840   Записывает в m_pVRSystem значение ( IVRSystem * )VR_GetGenericInterface( IVRSystem_Version, &eError )
4842 Возвращает m_pVRSystem
```

<a id="sym-256566"></a>

## vr::COpenVRContext::VRChaperone

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4844 · function

```
IVRChaperone * vr::COpenVRContext::VRChaperone()
```

AST · строки 4844–4853

```
4846 Вызывает CheckClear()
4847 Если ( m_pVRChaperone == nullptr )
4849   Объявляет — EVRInitError eError;
4850   Записывает в m_pVRChaperone значение ( IVRChaperone * )VR_GetGenericInterface( IVRChaperone_Version, &eError )
4852 Возвращает m_pVRChaperone
```

<a id="sym-256567"></a>

## vr::COpenVRContext::VRChaperoneSetup

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4855 · function

```
IVRChaperoneSetup * vr::COpenVRContext::VRChaperoneSetup()
```

AST · строки 4855–4864

```
4857 Вызывает CheckClear()
4858 Если ( m_pVRChaperoneSetup == nullptr )
4860   Объявляет — EVRInitError eError;
4861   Записывает в m_pVRChaperoneSetup значение ( IVRChaperoneSetup * )VR_GetGenericInterface( IVRChaperoneSetup_Version, &eError )
4863 Возвращает m_pVRChaperoneSetup
```

<a id="sym-256568"></a>

## vr::COpenVRContext::VRCompositor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4866 · function

```
IVRCompositor * vr::COpenVRContext::VRCompositor()
```

AST · строки 4866–4875

```
4868 Вызывает CheckClear()
4869 Если ( m_pVRCompositor == nullptr )
4871   Объявляет — EVRInitError eError;
4872   Записывает в m_pVRCompositor значение ( IVRCompositor * )VR_GetGenericInterface( IVRCompositor_Version, &eError )
4874 Возвращает m_pVRCompositor
```

<a id="sym-256569"></a>

## vr::COpenVRContext::VROverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4877 · function

```
IVROverlay * vr::COpenVRContext::VROverlay()
```

AST · строки 4877–4886

```
4879 Вызывает CheckClear()
4880 Если ( m_pVROverlay == nullptr )
4882   Объявляет — EVRInitError eError;
4883   Записывает в m_pVROverlay значение ( IVROverlay * )VR_GetGenericInterface( IVROverlay_Version, &eError )
4885 Возвращает m_pVROverlay
```

<a id="sym-256570"></a>

## vr::COpenVRContext::VRResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4888 · function

```
IVRResources * vr::COpenVRContext::VRResources()
```

AST · строки 4888–4897

```
4890 Вызывает CheckClear()
4891 Если ( m_pVRResources == nullptr )
4893   Объявляет — EVRInitError eError;
4894   Записывает в m_pVRResources значение (IVRResources *)VR_GetGenericInterface( IVRResources_Version, &eError )
4896 Возвращает m_pVRResources
```

<a id="sym-256571"></a>

## vr::COpenVRContext::VRScreenshots

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4899 · function

```
IVRScreenshots * vr::COpenVRContext::VRScreenshots()
```

AST · строки 4899–4908

```
4901 Вызывает CheckClear()
4902 Если ( m_pVRScreenshots == nullptr )
4904   Объявляет — EVRInitError eError;
4905   Записывает в m_pVRScreenshots значение ( IVRScreenshots * )VR_GetGenericInterface( IVRScreenshots_Version, &eError )
4907 Возвращает m_pVRScreenshots
```

<a id="sym-256572"></a>

## vr::COpenVRContext::VRRenderModels

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4910 · function

```
IVRRenderModels * vr::COpenVRContext::VRRenderModels()
```

AST · строки 4910–4919

```
4912 Вызывает CheckClear()
4913 Если ( m_pVRRenderModels == nullptr )
4915   Объявляет — EVRInitError eError;
4916   Записывает в m_pVRRenderModels значение ( IVRRenderModels * )VR_GetGenericInterface( IVRRenderModels_Version, &eError )
4918 Возвращает m_pVRRenderModels
```

<a id="sym-256573"></a>

## vr::COpenVRContext::VRExtendedDisplay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4921 · function

```
IVRExtendedDisplay * vr::COpenVRContext::VRExtendedDisplay()
```

AST · строки 4921–4930

```
4923 Вызывает CheckClear()
4924 Если ( m_pVRExtendedDisplay == nullptr )
4926   Объявляет — EVRInitError eError;
4927   Записывает в m_pVRExtendedDisplay значение ( IVRExtendedDisplay * )VR_GetGenericInterface( IVRExtendedDisplay_Version, &eError )
4929 Возвращает m_pVRExtendedDisplay
```

<a id="sym-256574"></a>

## vr::COpenVRContext::VRSettings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4932 · function

```
IVRSettings * vr::COpenVRContext::VRSettings()
```

AST · строки 4932–4941

```
4934 Вызывает CheckClear()
4935 Если ( m_pVRSettings == nullptr )
4937   Объявляет — EVRInitError eError;
4938   Записывает в m_pVRSettings значение ( IVRSettings * )VR_GetGenericInterface( IVRSettings_Version, &eError )
4940 Возвращает m_pVRSettings
```

<a id="sym-256575"></a>

## vr::COpenVRContext::VRApplications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4943 · function

```
IVRApplications * vr::COpenVRContext::VRApplications()
```

AST · строки 4943–4952

```
4945 Вызывает CheckClear()
4946 Если ( m_pVRApplications == nullptr )
4948   Объявляет — EVRInitError eError;
4949   Записывает в m_pVRApplications значение ( IVRApplications * )VR_GetGenericInterface( IVRApplications_Version, &eError )
4951 Возвращает m_pVRApplications
```

<a id="sym-256576"></a>

## vr::COpenVRContext::VRTrackedCamera

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4954 · function

```
IVRTrackedCamera * vr::COpenVRContext::VRTrackedCamera()
```

AST · строки 4954–4963

```
4956 Вызывает CheckClear()
4957 Если ( m_pVRTrackedCamera == nullptr )
4959   Объявляет — EVRInitError eError;
4960   Записывает в m_pVRTrackedCamera значение ( IVRTrackedCamera * )VR_GetGenericInterface( IVRTrackedCamera_Version, &eError )
4962 Возвращает m_pVRTrackedCamera
```

<a id="sym-256577"></a>

## vr::COpenVRContext::VRDriverManager

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4965 · function

```
IVRDriverManager * vr::COpenVRContext::VRDriverManager()
```

AST · строки 4965–4974

```
4967 Вызывает CheckClear()
4968 Если ( !m_pVRDriverManager )
4970   Объявляет — EVRInitError eError;
4971   Записывает в m_pVRDriverManager значение ( IVRDriverManager * )VR_GetGenericInterface( IVRDriverManager_Version, &eError )
4973 Возвращает m_pVRDriverManager
```

<a id="sym-256578"></a>

## vr::COpenVRContext::VRInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4976 · function

```
IVRInput * vr::COpenVRContext::VRInput()
```

AST · строки 4976–4985

```
4978 Вызывает CheckClear()
4979 Если ( !m_pVRInput )
4981   Объявляет — EVRInitError eError;
4982   Записывает в m_pVRInput значение (IVRInput *)VR_GetGenericInterface( IVRInput_Version, &eError )
4984 Возвращает m_pVRInput
```

<a id="sym-256579"></a>

## vr::COpenVRContext::VRIOBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4987 · function

```
IVRIOBuffer * vr::COpenVRContext::VRIOBuffer()
```

AST · строки 4987–4995

```
4989 Если ( !m_pVRIOBuffer )
4991   Объявляет — EVRInitError eError;
4992   Записывает в m_pVRIOBuffer значение ( IVRIOBuffer * )VR_GetGenericInterface( IVRIOBuffer_Version, &eError )
4994 Возвращает m_pVRIOBuffer
```

<a id="sym-256580"></a>

## vr::COpenVRContext::SetGenericInterfaceCallback

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 4998 · function

```
void vr::COpenVRContext::SetGenericInterfaceCallback(VRGenericInterfaceCallback pCallback)
```

Выполняет присваивание m_pVRGenericInterface из pCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4998–5001

```
5000 Записывает в m_pVRGenericInterface значение pCallback
```

<a id="sym-256581"></a>

## vr::COpenVRContext::VRSpatialAnchors

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5003 · function

```
IVRSpatialAnchors * vr::COpenVRContext::VRSpatialAnchors()
```

AST · строки 5003–5012

```
5005 Вызывает CheckClear()
5006 Если ( !m_pVRSpatialAnchors )
5008   Объявляет — EVRInitError eError;
5009   Записывает в m_pVRSpatialAnchors значение (IVRSpatialAnchors *)VR_GetGenericInterface( IVRSpatialAnchors_Version, &eError )
5011 Возвращает m_pVRSpatialAnchors
```

<a id="sym-256582"></a>

## vr::COpenVRContext::VRDebug

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5014 · function

```
IVRDebug * vr::COpenVRContext::VRDebug()
```

AST · строки 5014–5023

```
5016 Вызывает CheckClear()
5017 Если ( !m_pVRDebug )
5019   Объявляет — EVRInitError eError;
5020   Записывает в m_pVRDebug значение (IVRDebug *)VR_GetGenericInterface( IVRDebug_Version, &eError )
5022 Возвращает m_pVRDebug
```

<a id="sym-256583"></a>

## vr::COpenVRContext::VRNotifications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5025 · function

```
IVRNotifications * vr::COpenVRContext::VRNotifications()
```

AST · строки 5025–5034

```
5027 Вызывает CheckClear()
5028 Если ( !m_pVRNotifications )
5030   Объявляет — EVRInitError eError;
5031   Записывает в m_pVRNotifications значение ( IVRNotifications * )VR_GetGenericInterface( IVRNotifications_Version, &eError )
5033 Возвращает m_pVRNotifications
```

<a id="sym-256584"></a>

## vr::OpenVRInternal_ModuleContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5058 · function

```
COpenVRContext & vr::OpenVRInternal_ModuleContext()
```

Границы Ctags · строки 5058–5062

```
5060 Объявляет — static void *ctx[ sizeof( COpenVRContext ) / sizeof( void * ) ];
5061 Возвращает *( COpenVRContext * )ctx
```

<a id="sym-256585"></a>

## vr::VRSystem

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5064 · function

```
IVRSystem * VR_CALLTYPE vr::VRSystem()
```

AST · строки 5064–5064

```
5064 Возвращает OpenVRInternal_ModuleContext().VRSystem()
```

<a id="sym-256586"></a>

## vr::VRChaperone

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5065 · function

```
IVRChaperone * VR_CALLTYPE vr::VRChaperone()
```

AST · строки 5065–5065

```
5065 Возвращает OpenVRInternal_ModuleContext().VRChaperone()
```

<a id="sym-256587"></a>

## vr::VRChaperoneSetup

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5066 · function

```
IVRChaperoneSetup * VR_CALLTYPE vr::VRChaperoneSetup()
```

AST · строки 5066–5066

```
5066 Возвращает OpenVRInternal_ModuleContext().VRChaperoneSetup()
```

<a id="sym-256588"></a>

## vr::VRCompositor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5067 · function

```
IVRCompositor * VR_CALLTYPE vr::VRCompositor()
```

AST · строки 5067–5067

```
5067 Возвращает OpenVRInternal_ModuleContext().VRCompositor()
```

<a id="sym-256589"></a>

## vr::VROverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5068 · function

```
IVROverlay * VR_CALLTYPE vr::VROverlay()
```

AST · строки 5068–5068

```
5068 Возвращает OpenVRInternal_ModuleContext().VROverlay()
```

<a id="sym-256590"></a>

## vr::VRScreenshots

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5069 · function

```
IVRScreenshots * VR_CALLTYPE vr::VRScreenshots()
```

AST · строки 5069–5069

```
5069 Возвращает OpenVRInternal_ModuleContext().VRScreenshots()
```

<a id="sym-256591"></a>

## vr::VRRenderModels

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5070 · function

```
IVRRenderModels * VR_CALLTYPE vr::VRRenderModels()
```

AST · строки 5070–5070

```
5070 Возвращает OpenVRInternal_ModuleContext().VRRenderModels()
```

<a id="sym-256592"></a>

## vr::VRApplications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5071 · function

```
IVRApplications * VR_CALLTYPE vr::VRApplications()
```

AST · строки 5071–5071

```
5071 Возвращает OpenVRInternal_ModuleContext().VRApplications()
```

<a id="sym-256593"></a>

## vr::VRSettings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5072 · function

```
IVRSettings * VR_CALLTYPE vr::VRSettings()
```

AST · строки 5072–5072

```
5072 Возвращает OpenVRInternal_ModuleContext().VRSettings()
```

<a id="sym-256594"></a>

## vr::VRResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5073 · function

```
IVRResources * VR_CALLTYPE vr::VRResources()
```

AST · строки 5073–5073

```
5073 Возвращает OpenVRInternal_ModuleContext().VRResources()
```

<a id="sym-256595"></a>

## vr::VRExtendedDisplay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5074 · function

```
IVRExtendedDisplay * VR_CALLTYPE vr::VRExtendedDisplay()
```

AST · строки 5074–5074

```
5074 Возвращает OpenVRInternal_ModuleContext().VRExtendedDisplay()
```

<a id="sym-256596"></a>

## vr::VRTrackedCamera

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5075 · function

```
IVRTrackedCamera * VR_CALLTYPE vr::VRTrackedCamera()
```

AST · строки 5075–5075

```
5075 Возвращает OpenVRInternal_ModuleContext().VRTrackedCamera()
```

<a id="sym-256597"></a>

## vr::VRDriverManager

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5076 · function

```
IVRDriverManager * VR_CALLTYPE vr::VRDriverManager()
```

AST · строки 5076–5076

```
5076 Возвращает OpenVRInternal_ModuleContext().VRDriverManager()
```

<a id="sym-256598"></a>

## vr::VRInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5077 · function

```
IVRInput * VR_CALLTYPE vr::VRInput()
```

AST · строки 5077–5077

```
5077 Возвращает OpenVRInternal_ModuleContext().VRInput()
```

<a id="sym-256599"></a>

## vr::VRIOBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5078 · function

```
IVRIOBuffer * VR_CALLTYPE vr::VRIOBuffer()
```

AST · строки 5078–5078

```
5078 Возвращает OpenVRInternal_ModuleContext().VRIOBuffer()
```

<a id="sym-256600"></a>

## vr::VRSpatialAnchors

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5079 · function

```
IVRSpatialAnchors * VR_CALLTYPE vr::VRSpatialAnchors()
```

AST · строки 5079–5079

```
5079 Возвращает OpenVRInternal_ModuleContext().VRSpatialAnchors()
```

<a id="sym-256601"></a>

## vr::VRNotifications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5080 · function

```
IVRNotifications * VR_CALLTYPE vr::VRNotifications()
```

AST · строки 5080–5080

```
5080 Возвращает OpenVRInternal_ModuleContext().VRNotifications()
```

<a id="sym-256602"></a>

## vr::VRDebug

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5081 · function

```
IVRDebug * VR_CALLTYPE vr::VRDebug()
```

AST · строки 5081–5081

```
5081 Возвращает OpenVRInternal_ModuleContext().VRDebug()
```

<a id="sym-256603"></a>

## vr::COpenVRContext::Clear

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5083 · function

```
void vr::COpenVRContext::Clear()
```

AST · строки 5083–5103

```
5085 Записывает в m_pVRSystem значение nullptr
5086 Записывает в m_pVRChaperone значение nullptr
5087 Записывает в m_pVRChaperoneSetup значение nullptr
5088 Записывает в m_pVRCompositor значение nullptr
5089 Записывает в m_pVROverlay значение nullptr
5090 Записывает в m_pVRRenderModels значение nullptr
5091 Записывает в m_pVRExtendedDisplay значение nullptr
5092 Записывает в m_pVRSettings значение nullptr
5093 Записывает в m_pVRApplications значение nullptr
5094 Записывает в m_pVRTrackedCamera значение nullptr
5095 Записывает в m_pVRResources значение nullptr
5096 Записывает в m_pVRScreenshots значение nullptr
5097 Записывает в m_pVRDriverManager значение nullptr
5098 Записывает в m_pVRInput значение nullptr
5099 Записывает в m_pVRIOBuffer значение nullptr
5100 Записывает в m_pVRSpatialAnchors значение nullptr
5101 Записывает в m_pVRNotifications значение nullptr
5102 Записывает в m_pVRDebug значение nullptr
```

<a id="sym-256604"></a>

## vr::VR_InitInternal2

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5105 · prototype

```
VR_INTERFACE uint32_t VR_CALLTYPE vr::VR_InitInternal2(EVRInitError * peError,EVRApplicationType eApplicationType,const char * pStartupInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-256605"></a>

## vr::VR_ShutdownInternal

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5106 · prototype

```
VR_INTERFACE void VR_CALLTYPE vr::VR_ShutdownInternal()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5129](symbols-0257.md#sym-256607) · [строка 5143](symbols-0257.md#sym-256608)

<a id="sym-256606"></a>

## vr::VR_SetGenericInterfaceCallback

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5109 · function

```
void vr::VR_SetGenericInterfaceCallback(VRGenericInterfaceCallback pCallback)
```

AST · строки 5109–5109

```
5109 Возвращает OpenVRInternal_ModuleContext().SetGenericInterfaceCallback(pCallback)
```

<a id="sym-256607"></a>

## vr::VR_Init

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5112 · function

```
IVRSystem * vr::VR_Init(EVRInitError * peError,EVRApplicationType eApplicationType,const char * pStartupInfo)
```

AST · строки 5112–5137

```
5114 Объявляет — IVRSystem *pVRSystem = nullptr;
5116 Объявляет — EVRInitError eError;
5117 Записывает в VRToken() значение VR_InitInternal2( &eError, eApplicationType, pStartupInfo )
5118 Объявляет — COpenVRContext &ctx = OpenVRInternal_ModuleContext();
5119 Вызывает ctx.Clear()
5121 Если ( eError == VRInitError_None )
5123   Если ( VR_IsInterfaceVersionValid( IVRSystem_Version ) )
5125     Записывает в pVRSystem значение VRSystem()
5127   Иначе
5129     Вызывает VR_ShutdownInternal()
5130     Записывает в eError значение VRInitError_Init_InterfaceNotFound
5134 Если ( peError )
5135   Записывает в *peError значение eError
5136 Возвращает pVRSystem
```

<a id="sym-256608"></a>

## vr::VR_Shutdown

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr.h, строка 5141 · function

```
void vr::VR_Shutdown()
```

Передаёт управление VR_ShutdownInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5141–5144

```
5143 Вызывает VR_ShutdownInternal()
```

<a id="sym-256609"></a>

## VR_IVRSystem_FnTable::HmdMatrix44_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2343 · prototype

```
meta:struct VR_IVRSystem_FnTable::HmdMatrix44_t(OPENVR_FNTABLE_CALLTYPE * GetProjectionMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-256610"></a>

## VR_IVRSystem_FnTable::HmdMatrix34_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2346 · prototype

```
meta:struct VR_IVRSystem_FnTable::HmdMatrix34_t(OPENVR_FNTABLE_CALLTYPE * GetEyeToHeadTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-256611"></a>

## VR_IVRSystem_FnTable::int32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2348 · prototype

```
VR_IVRSystem_FnTable::int32_t(OPENVR_FNTABLE_CALLTYPE * GetD3D9AdapterIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-256612"></a>

## VR_IVRSystem_FnTable::HmdMatrix34_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2355 · prototype

```
meta:struct VR_IVRSystem_FnTable::HmdMatrix34_t(OPENVR_FNTABLE_CALLTYPE * GetSeatedZeroPoseToStandingAbsoluteTrackingPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-256613"></a>

## VR_IVRSystem_FnTable::HmdMatrix34_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2356 · prototype

```
meta:struct VR_IVRSystem_FnTable::HmdMatrix34_t(OPENVR_FNTABLE_CALLTYPE * GetRawZeroPoseToStandingAbsoluteTrackingPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-256614"></a>

## VR_IVRSystem_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2357 · prototype

```
VR_IVRSystem_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetSortedTrackedDeviceIndicesOfClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-256615"></a>

## VR_IVRSystem_FnTable::EDeviceActivityLevel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2358 · prototype

```
VR_IVRSystem_FnTable::EDeviceActivityLevel(OPENVR_FNTABLE_CALLTYPE * GetTrackedDeviceActivityLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-256616"></a>

## VR_IVRSystem_FnTable::TrackedDeviceIndex_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2360 · prototype

```
VR_IVRSystem_FnTable::TrackedDeviceIndex_t(OPENVR_FNTABLE_CALLTYPE * GetTrackedDeviceIndexForControllerRole)
```

Реализация для этой записи пока не установлена.

<a id="sym-256617"></a>

## VR_IVRSystem_FnTable::ETrackedControllerRole

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2361 · prototype

```
VR_IVRSystem_FnTable::ETrackedControllerRole(OPENVR_FNTABLE_CALLTYPE * GetControllerRoleForTrackedDeviceIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-256618"></a>

## VR_IVRSystem_FnTable::ETrackedDeviceClass

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2362 · prototype

```
VR_IVRSystem_FnTable::ETrackedDeviceClass(OPENVR_FNTABLE_CALLTYPE * GetTrackedDeviceClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-256619"></a>

## VR_IVRSystem_FnTable::int32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2366 · prototype

```
VR_IVRSystem_FnTable::int32_t(OPENVR_FNTABLE_CALLTYPE * GetInt32TrackedDeviceProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-256620"></a>

## VR_IVRSystem_FnTable::uint64_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2367 · prototype

```
VR_IVRSystem_FnTable::uint64_t(OPENVR_FNTABLE_CALLTYPE * GetUint64TrackedDeviceProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-256621"></a>

## VR_IVRSystem_FnTable::HmdMatrix34_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2368 · prototype

```
meta:struct VR_IVRSystem_FnTable::HmdMatrix34_t(OPENVR_FNTABLE_CALLTYPE * GetMatrix34TrackedDeviceProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-256622"></a>

## VR_IVRSystem_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2369 · prototype

```
VR_IVRSystem_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetArrayTrackedDeviceProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-256623"></a>

## VR_IVRSystem_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2370 · prototype

```
VR_IVRSystem_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetStringTrackedDeviceProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-256624"></a>

## VR_IVRSystem_FnTable::HiddenAreaMesh_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2375 · prototype

```
meta:struct VR_IVRSystem_FnTable::HiddenAreaMesh_t(OPENVR_FNTABLE_CALLTYPE * GetHiddenAreaMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-256625"></a>

## VR_IVRSystem_FnTable::EVRFirmwareError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2385 · prototype

```
VR_IVRSystem_FnTable::EVRFirmwareError(OPENVR_FNTABLE_CALLTYPE * PerformFirmwareUpdate)
```

Реализация для этой записи пока не установлена.

<a id="sym-256626"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2400 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * HasCamera)
```

Реализация для этой записи пока не установлена.

<a id="sym-256627"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2401 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * GetCameraFrameSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-256628"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2402 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * GetCameraIntrinsics)
```

Реализация для этой записи пока не установлена.

<a id="sym-256629"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2403 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * GetCameraProjection)
```

Реализация для этой записи пока не установлена.

<a id="sym-256630"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2404 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * AcquireVideoStreamingService)
```

Реализация для этой записи пока не установлена.

<a id="sym-256631"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2405 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * ReleaseVideoStreamingService)
```

Реализация для этой записи пока не установлена.

<a id="sym-256632"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2406 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * GetVideoStreamFrameBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-256633"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2407 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * GetVideoStreamTextureSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-256634"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2408 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * GetVideoStreamTextureD3D11)
```

Реализация для этой записи пока не установлена.

<a id="sym-256635"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2409 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * GetVideoStreamTextureGL)
```

Реализация для этой записи пока не установлена.

<a id="sym-256636"></a>

## VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2410 · prototype

```
VR_IVRTrackedCamera_FnTable::EVRTrackedCameraError(OPENVR_FNTABLE_CALLTYPE * ReleaseVideoStreamTextureGL)
```

Реализация для этой записи пока не установлена.

<a id="sym-256637"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2415 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * AddApplicationManifest)
```

Реализация для этой записи пока не установлена.

<a id="sym-256638"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2416 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * RemoveApplicationManifest)
```

Реализация для этой записи пока не установлена.

<a id="sym-256639"></a>

## VR_IVRApplications_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2418 · prototype

```
VR_IVRApplications_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetApplicationCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-256640"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2419 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * GetApplicationKeyByIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-256641"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2420 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * GetApplicationKeyByProcessId)
```

Реализация для этой записи пока не установлена.

<a id="sym-256642"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2421 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * LaunchApplication)
```

Реализация для этой записи пока не установлена.

<a id="sym-256643"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2422 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * LaunchTemplateApplication)
```

Реализация для этой записи пока не установлена.

<a id="sym-256644"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2423 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * LaunchApplicationFromMimeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-256645"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2424 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * LaunchDashboardOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256646"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2426 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * IdentifyApplication)
```

Реализация для этой записи пока не установлена.

<a id="sym-256647"></a>

## VR_IVRApplications_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2427 · prototype

```
VR_IVRApplications_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetApplicationProcessId)
```

Реализация для этой записи пока не установлена.

<a id="sym-256648"></a>

## VR_IVRApplications_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2429 · prototype

```
VR_IVRApplications_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetApplicationPropertyString)
```

Реализация для этой записи пока не установлена.

<a id="sym-256649"></a>

## VR_IVRApplications_FnTable::uint64_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2431 · prototype

```
VR_IVRApplications_FnTable::uint64_t(OPENVR_FNTABLE_CALLTYPE * GetApplicationPropertyUint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-256650"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2432 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * SetApplicationAutoLaunch)
```

Реализация для этой записи пока не установлена.

<a id="sym-256651"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2434 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * SetDefaultApplicationForMimeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-256652"></a>

## VR_IVRApplications_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2437 · prototype

```
VR_IVRApplications_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetApplicationsThatSupportMimeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-256653"></a>

## VR_IVRApplications_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2438 · prototype

```
VR_IVRApplications_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetApplicationLaunchArguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-256654"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2439 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * GetStartingApplication)
```

Реализация для этой записи пока не установлена.

<a id="sym-256655"></a>

## VR_IVRApplications_FnTable::EVRApplicationTransitionState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2440 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationTransitionState(OPENVR_FNTABLE_CALLTYPE * GetTransitionState)
```

Реализация для этой записи пока не установлена.

<a id="sym-256656"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2441 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * PerformApplicationPrelaunchCheck)
```

Реализация для этой записи пока не установлена.

<a id="sym-256657"></a>

## VR_IVRApplications_FnTable::EVRApplicationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2444 · prototype

```
VR_IVRApplications_FnTable::EVRApplicationError(OPENVR_FNTABLE_CALLTYPE * LaunchInternalProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-256658"></a>

## VR_IVRApplications_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2445 · prototype

```
VR_IVRApplications_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetCurrentSceneProcessId)
```

Реализация для этой записи пока не установлена.

<a id="sym-256659"></a>

## VR_IVRChaperone_FnTable::ChaperoneCalibrationState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2450 · prototype

```
VR_IVRChaperone_FnTable::ChaperoneCalibrationState(OPENVR_FNTABLE_CALLTYPE * GetCalibrationState)
```

Реализация для этой записи пока не установлена.

<a id="sym-256660"></a>

## VR_IVRCompositor_FnTable::ETrackingUniverseOrigin

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2487 · prototype

```
VR_IVRCompositor_FnTable::ETrackingUniverseOrigin(OPENVR_FNTABLE_CALLTYPE * GetTrackingSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-256661"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2488 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * WaitGetPoses)
```

Реализация для этой записи пока не установлена.

<a id="sym-256662"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2489 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * GetLastPoses)
```

Реализация для этой записи пока не установлена.

<a id="sym-256663"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2490 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * GetLastPoseForTrackedDeviceIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-256664"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2491 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * Submit)
```

Реализация для этой записи пока не установлена.

<a id="sym-256665"></a>

## VR_IVRCompositor_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2495 · prototype

```
VR_IVRCompositor_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetFrameTimings)
```

Реализация для этой записи пока не установлена.

<a id="sym-256666"></a>

## VR_IVRCompositor_FnTable::HmdColor_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2499 · prototype

```
meta:struct VR_IVRCompositor_FnTable::HmdColor_t(OPENVR_FNTABLE_CALLTYPE * GetCurrentFadeColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-256667"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2502 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * SetSkyboxOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-256668"></a>

## VR_IVRCompositor_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2508 · prototype

```
VR_IVRCompositor_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetCurrentSceneFocusProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-256669"></a>

## VR_IVRCompositor_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2509 · prototype

```
VR_IVRCompositor_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetLastFrameRenderer)
```

Реализация для этой записи пока не установлена.

<a id="sym-256670"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2519 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * GetMirrorTextureD3D11)
```

Реализация для этой записи пока не установлена.

<a id="sym-256671"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2521 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * GetMirrorTextureGL)
```

Реализация для этой записи пока не установлена.

<a id="sym-256672"></a>

## VR_IVRCompositor_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2525 · prototype

```
VR_IVRCompositor_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetVulkanInstanceExtensionsRequired)
```

Реализация для этой записи пока не установлена.

<a id="sym-256673"></a>

## VR_IVRCompositor_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2526 · prototype

```
VR_IVRCompositor_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetVulkanDeviceExtensionsRequired)
```

Реализация для этой записи пока не установлена.

<a id="sym-256674"></a>

## VR_IVRCompositor_FnTable::EVRCompositorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2528 · prototype

```
VR_IVRCompositor_FnTable::EVRCompositorError(OPENVR_FNTABLE_CALLTYPE * SubmitExplicitTimingData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256675"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2536 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * FindOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256676"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2537 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * CreateOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256677"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2538 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * DestroyOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256678"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2539 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetHighQualityOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256679"></a>

## VR_IVROverlay_FnTable::VROverlayHandle_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2540 · prototype

```
VR_IVROverlay_FnTable::VROverlayHandle_t(OPENVR_FNTABLE_CALLTYPE * GetHighQualityOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256680"></a>

## VR_IVROverlay_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2541 · prototype

```
VR_IVROverlay_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetOverlayKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-256681"></a>

## VR_IVROverlay_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2542 · prototype

```
VR_IVROverlay_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetOverlayName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256682"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2543 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256683"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2544 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayImageData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256684"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2546 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayRenderingPid)
```

Реализация для этой записи пока не установлена.

<a id="sym-256685"></a>

## VR_IVROverlay_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2547 · prototype

```
VR_IVROverlay_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetOverlayRenderingPid)
```

Реализация для этой записи пока не установлена.

<a id="sym-256686"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2548 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-256687"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2549 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-256688"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2550 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-256689"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2551 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-256690"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2552 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayAlpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-256691"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2553 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayAlpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-256692"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2554 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTexelAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-256693"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2555 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTexelAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-256694"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2556 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlaySortOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-256695"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2557 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlaySortOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-256696"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2558 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayWidthInMeters)
```

Реализация для этой записи пока не установлена.

<a id="sym-256697"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2559 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayWidthInMeters)
```

Реализация для этой записи пока не установлена.

<a id="sym-256698"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2560 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayAutoCurveDistanceRangeInMeters)
```

Реализация для этой записи пока не установлена.

<a id="sym-256699"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2561 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayAutoCurveDistanceRangeInMeters)
```

Реализация для этой записи пока не установлена.

<a id="sym-256700"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2562 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTextureColorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-256701"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2563 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTextureColorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-256702"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2564 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTextureBounds)
```

Реализация для этой записи пока не установлена.

<a id="sym-256703"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2565 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTextureBounds)
```

Реализация для этой записи пока не установлена.

<a id="sym-256704"></a>

## VR_IVROverlay_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2566 · prototype

```
VR_IVROverlay_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetOverlayRenderModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-256705"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2567 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayRenderModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-256706"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2568 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTransformType)
```

Реализация для этой записи пока не установлена.

<a id="sym-256707"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2569 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTransformAbsolute)
```

Реализация для этой записи пока не установлена.

<a id="sym-256708"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2570 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTransformAbsolute)
```

Реализация для этой записи пока не установлена.

<a id="sym-256709"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2571 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTransformTrackedDeviceRelative)
```

Реализация для этой записи пока не установлена.

<a id="sym-256710"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2572 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTransformTrackedDeviceRelative)
```

Реализация для этой записи пока не установлена.

<a id="sym-256711"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2573 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTransformTrackedDeviceComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-256712"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2574 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTransformTrackedDeviceComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-256713"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2575 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTransformOverlayRelative)
```

Реализация для этой записи пока не установлена.

<a id="sym-256714"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2576 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTransformOverlayRelative)
```

Реализация для этой записи пока не установлена.

<a id="sym-256715"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2577 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * ShowOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256716"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2578 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * HideOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256717"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2580 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetTransformForOverlayCoordinates)
```

Реализация для этой записи пока не установлена.

<a id="sym-256718"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2582 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayInputMethod)
```

Реализация для этой записи пока не установлена.

<a id="sym-256719"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2583 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayInputMethod)
```

Реализация для этой записи пока не установлена.

<a id="sym-256720"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2584 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayMouseScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-256721"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2585 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayMouseScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-256722"></a>

## VR_IVROverlay_FnTable::VROverlayHandle_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2588 · prototype

```
VR_IVROverlay_FnTable::VROverlayHandle_t(OPENVR_FNTABLE_CALLTYPE * GetGamepadFocusOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256723"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2589 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetGamepadFocusOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256724"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2590 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayNeighbor)
```

Реализация для этой записи пока не установлена.

<a id="sym-256725"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2591 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * MoveGamepadFocusToNeighbor)
```

Реализация для этой записи пока не установлена.

<a id="sym-256726"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2592 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayDualAnalogTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-256727"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2593 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayDualAnalogTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-256728"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2594 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-256729"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2595 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * ClearOverlayTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-256730"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2596 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayRaw)
```

Реализация для этой записи пока не установлена.

<a id="sym-256731"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2597 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayFromFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-256732"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2598 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-256733"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2599 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * ReleaseNativeOverlayHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-256734"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2600 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayTextureSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-256735"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2601 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * CreateDashboardOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256736"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2604 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetDashboardOverlaySceneProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-256737"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2605 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetDashboardOverlaySceneProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-256738"></a>

## VR_IVROverlay_FnTable::TrackedDeviceIndex_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2607 · prototype

```
VR_IVROverlay_FnTable::TrackedDeviceIndex_t(OPENVR_FNTABLE_CALLTYPE * GetPrimaryDashboardDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-256739"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2608 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * ShowKeyboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-256740"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2609 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * ShowKeyboardForOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256741"></a>

## VR_IVROverlay_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2610 · prototype

```
VR_IVROverlay_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetKeyboardText)
```

Реализация для этой записи пока не установлена.

<a id="sym-256742"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2614 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * SetOverlayIntersectionMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-256743"></a>

## VR_IVROverlay_FnTable::EVROverlayError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2615 · prototype

```
VR_IVROverlay_FnTable::EVROverlayError(OPENVR_FNTABLE_CALLTYPE * GetOverlayFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-256744"></a>

## VR_IVROverlay_FnTable::VRMessageOverlayResponse

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2616 · prototype

```
VR_IVROverlay_FnTable::VRMessageOverlayResponse(OPENVR_FNTABLE_CALLTYPE * ShowMessageOverlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-256745"></a>

## VR_IVRRenderModels_FnTable::EVRRenderModelError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2622 · prototype

```
VR_IVRRenderModels_FnTable::EVRRenderModelError(OPENVR_FNTABLE_CALLTYPE * LoadRenderModel_Async)
```

Реализация для этой записи пока не установлена.

<a id="sym-256746"></a>

## VR_IVRRenderModels_FnTable::EVRRenderModelError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2624 · prototype

```
VR_IVRRenderModels_FnTable::EVRRenderModelError(OPENVR_FNTABLE_CALLTYPE * LoadTexture_Async)
```

Реализация для этой записи пока не установлена.

<a id="sym-256747"></a>

## VR_IVRRenderModels_FnTable::EVRRenderModelError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2626 · prototype

```
VR_IVRRenderModels_FnTable::EVRRenderModelError(OPENVR_FNTABLE_CALLTYPE * LoadTextureD3D11_Async)
```

Реализация для этой записи пока не установлена.

<a id="sym-256748"></a>

## VR_IVRRenderModels_FnTable::EVRRenderModelError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2627 · prototype

```
VR_IVRRenderModels_FnTable::EVRRenderModelError(OPENVR_FNTABLE_CALLTYPE * LoadIntoTextureD3D11_Async)
```

Реализация для этой записи пока не установлена.

<a id="sym-256749"></a>

## VR_IVRRenderModels_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2629 · prototype

```
VR_IVRRenderModels_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetRenderModelName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256750"></a>

## VR_IVRRenderModels_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2630 · prototype

```
VR_IVRRenderModels_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetRenderModelCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-256751"></a>

## VR_IVRRenderModels_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2631 · prototype

```
VR_IVRRenderModels_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetComponentCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-256752"></a>

## VR_IVRRenderModels_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2632 · prototype

```
VR_IVRRenderModels_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetComponentName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256753"></a>

## VR_IVRRenderModels_FnTable::uint64_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2633 · prototype

```
VR_IVRRenderModels_FnTable::uint64_t(OPENVR_FNTABLE_CALLTYPE * GetComponentButtonMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-256754"></a>

## VR_IVRRenderModels_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2634 · prototype

```
VR_IVRRenderModels_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetComponentRenderModelName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256755"></a>

## VR_IVRRenderModels_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2638 · prototype

```
VR_IVRRenderModels_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetRenderModelThumbnailURL)
```

Реализация для этой записи пока не установлена.

<a id="sym-256756"></a>

## VR_IVRRenderModels_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2639 · prototype

```
VR_IVRRenderModels_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetRenderModelOriginalPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-256757"></a>

## VR_IVRNotifications_FnTable::EVRNotificationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2645 · prototype

```
VR_IVRNotifications_FnTable::EVRNotificationError(OPENVR_FNTABLE_CALLTYPE * CreateNotification)
```

Реализация для этой записи пока не установлена.

<a id="sym-256758"></a>

## VR_IVRNotifications_FnTable::EVRNotificationError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2646 · prototype

```
VR_IVRNotifications_FnTable::EVRNotificationError(OPENVR_FNTABLE_CALLTYPE * RemoveNotification)
```

Реализация для этой записи пока не установлена.

<a id="sym-256759"></a>

## VR_IVRSettings_FnTable::int32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2658 · prototype

```
VR_IVRSettings_FnTable::int32_t(OPENVR_FNTABLE_CALLTYPE * GetInt32)
```

Реализация для этой записи пока не установлена.

<a id="sym-256760"></a>

## VR_IVRScreenshots_FnTable::EVRScreenshotError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2667 · prototype

```
VR_IVRScreenshots_FnTable::EVRScreenshotError(OPENVR_FNTABLE_CALLTYPE * RequestScreenshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-256761"></a>

## VR_IVRScreenshots_FnTable::EVRScreenshotError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2668 · prototype

```
VR_IVRScreenshots_FnTable::EVRScreenshotError(OPENVR_FNTABLE_CALLTYPE * HookScreenshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-256762"></a>

## VR_IVRScreenshots_FnTable::EVRScreenshotType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2669 · prototype

```
VR_IVRScreenshots_FnTable::EVRScreenshotType(OPENVR_FNTABLE_CALLTYPE * GetScreenshotPropertyType)
```

Реализация для этой записи пока не установлена.

<a id="sym-256763"></a>

## VR_IVRScreenshots_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2670 · prototype

```
VR_IVRScreenshots_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetScreenshotPropertyFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-256764"></a>

## VR_IVRScreenshots_FnTable::EVRScreenshotError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2671 · prototype

```
VR_IVRScreenshots_FnTable::EVRScreenshotError(OPENVR_FNTABLE_CALLTYPE * UpdateScreenshotProgress)
```

Реализация для этой записи пока не установлена.

<a id="sym-256765"></a>

## VR_IVRScreenshots_FnTable::EVRScreenshotError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2672 · prototype

```
VR_IVRScreenshots_FnTable::EVRScreenshotError(OPENVR_FNTABLE_CALLTYPE * TakeStereoScreenshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-256766"></a>

## VR_IVRScreenshots_FnTable::EVRScreenshotError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2673 · prototype

```
VR_IVRScreenshots_FnTable::EVRScreenshotError(OPENVR_FNTABLE_CALLTYPE * SubmitScreenshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-256767"></a>

## VR_IVRResources_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2678 · prototype

```
VR_IVRResources_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * LoadSharedResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-256768"></a>

## VR_IVRResources_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2679 · prototype

```
VR_IVRResources_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetResourceFullPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-256769"></a>

## VR_IVRDriverManager_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2684 · prototype

```
VR_IVRDriverManager_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetDriverCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-256770"></a>

## VR_IVRDriverManager_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2685 · prototype

```
VR_IVRDriverManager_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * GetDriverName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256771"></a>

## VR_IVRDriverManager_FnTable::DriverHandle_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2686 · prototype

```
VR_IVRDriverManager_FnTable::DriverHandle_t(OPENVR_FNTABLE_CALLTYPE * GetDriverHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-256772"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2692 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * SetActionManifestPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-256773"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2693 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetActionSetHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-256774"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2694 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetActionHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-256775"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2695 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetInputSourceHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-256776"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2696 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * UpdateActionState)
```

Реализация для этой записи пока не установлена.

<a id="sym-256777"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2697 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetDigitalActionData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256778"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2698 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetAnalogActionData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256779"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2699 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetPoseActionDataRelativeToNow)
```

Реализация для этой записи пока не установлена.

<a id="sym-256780"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2700 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetPoseActionDataForNextFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-256781"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2701 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetSkeletalActionData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256782"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2702 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetBoneCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-256783"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2703 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetBoneHierarchy)
```

Реализация для этой записи пока не установлена.

<a id="sym-256784"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2704 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetBoneName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256785"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2705 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetSkeletalReferenceTransforms)
```

Реализация для этой записи пока не установлена.

<a id="sym-256786"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2706 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetSkeletalTrackingLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-256787"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2707 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetSkeletalBoneData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256788"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2708 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetSkeletalSummaryData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256789"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2709 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetSkeletalBoneDataCompressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-256790"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2710 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * DecompressSkeletalBoneData)
```

Реализация для этой записи пока не установлена.

<a id="sym-256791"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2711 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * TriggerHapticVibrationAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-256792"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2712 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetActionOrigins)
```

Реализация для этой записи пока не установлена.

<a id="sym-256793"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2713 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetOriginLocalizedName)
```

Реализация для этой записи пока не установлена.

<a id="sym-256794"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2714 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetOriginTrackedDeviceInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-256795"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2715 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * GetActionBindingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-256796"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2716 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * ShowActionOrigins)
```

Реализация для этой записи пока не установлена.

<a id="sym-256797"></a>

## VR_IVRInput_FnTable::EVRInputError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2717 · prototype

```
VR_IVRInput_FnTable::EVRInputError(OPENVR_FNTABLE_CALLTYPE * ShowBindingsForActionSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-256798"></a>

## VR_IVRIOBuffer_FnTable::EIOBufferError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2723 · prototype

```
VR_IVRIOBuffer_FnTable::EIOBufferError(OPENVR_FNTABLE_CALLTYPE * Open)
```

Реализация для этой записи пока не установлена.

<a id="sym-256799"></a>

## VR_IVRIOBuffer_FnTable::EIOBufferError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2724 · prototype

```
VR_IVRIOBuffer_FnTable::EIOBufferError(OPENVR_FNTABLE_CALLTYPE * Close)
```

Реализация для этой записи пока не установлена.

<a id="sym-256800"></a>

## VR_IVRIOBuffer_FnTable::EIOBufferError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2725 · prototype

```
VR_IVRIOBuffer_FnTable::EIOBufferError(OPENVR_FNTABLE_CALLTYPE * Read)
```

Реализация для этой записи пока не установлена.

<a id="sym-256801"></a>

## VR_IVRIOBuffer_FnTable::EIOBufferError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2726 · prototype

```
VR_IVRIOBuffer_FnTable::EIOBufferError(OPENVR_FNTABLE_CALLTYPE * Write)
```

Реализация для этой записи пока не установлена.

<a id="sym-256802"></a>

## VR_IVRIOBuffer_FnTable::PropertyContainerHandle_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2727 · prototype

```
VR_IVRIOBuffer_FnTable::PropertyContainerHandle_t(OPENVR_FNTABLE_CALLTYPE * PropertyContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-256803"></a>

## VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2733 · prototype

```
VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError(OPENVR_FNTABLE_CALLTYPE * CreateSpatialAnchorFromDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-256804"></a>

## VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2734 · prototype

```
VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError(OPENVR_FNTABLE_CALLTYPE * CreateSpatialAnchorFromPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-256805"></a>

## VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2735 · prototype

```
VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError(OPENVR_FNTABLE_CALLTYPE * GetSpatialAnchorPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-256806"></a>

## VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2736 · prototype

```
VR_IVRSpatialAnchors_FnTable::EVRSpatialAnchorError(OPENVR_FNTABLE_CALLTYPE * GetSpatialAnchorDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-256807"></a>

## VR_IVRDebug_FnTable::EVRDebugError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2741 · prototype

```
VR_IVRDebug_FnTable::EVRDebugError(OPENVR_FNTABLE_CALLTYPE * EmitVrProfilerEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-256808"></a>

## VR_IVRDebug_FnTable::EVRDebugError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2742 · prototype

```
VR_IVRDebug_FnTable::EVRDebugError(OPENVR_FNTABLE_CALLTYPE * BeginVrProfilerEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-256809"></a>

## VR_IVRDebug_FnTable::EVRDebugError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2743 · prototype

```
VR_IVRDebug_FnTable::EVRDebugError(OPENVR_FNTABLE_CALLTYPE * FinishVrProfilerEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-256810"></a>

## VR_IVRDebug_FnTable::uint32_t

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_capi.h, строка 2744 · prototype

```
VR_IVRDebug_FnTable::uint32_t(OPENVR_FNTABLE_CALLTYPE * DriverDebugRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-256811"></a>

## vr::IsRoleAllowedAsHand

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 215 · function

```
bool vr::IsRoleAllowedAsHand(ETrackedControllerRole eRole)
```

AST · строки 215–226

```
217 Выбор ветви — switch ( eRole )
219   Ветка TrackedControllerRole_Invalid
220   Ветка TrackedControllerRole_LeftHand
221   Ветка TrackedControllerRole_RightHand
222     Возвращает true
223   Ветка default
224     Возвращает false
```

<a id="sym-256812"></a>

## vr::ButtonMaskFromId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 902 · function

```
uint64_t vr::ButtonMaskFromId(EVRButtonId id)
```

AST · строки 902–902

```
902 Возвращает 1ull << id
```

<a id="sym-256813"></a>

## vr::IVRSettings::GetSettingsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1980 · prototype

```
const char * vr::IVRSettings::GetSettingsErrorNameFromEnum(EVRSettingsError eError)
```

Явное объявление · строки 1980–1980

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256814"></a>

## vr::IVRSettings::Sync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1983 · prototype

```
bool vr::IVRSettings::Sync(bool bForce=false,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1983–1983

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256815"></a>

## vr::IVRSettings::SetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1985 · prototype

```
void vr::IVRSettings::SetBool(const char * pchSection,const char * pchSettingsKey,bool bValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1985–1985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256816"></a>

## vr::IVRSettings::SetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1986 · prototype

```
void vr::IVRSettings::SetInt32(const char * pchSection,const char * pchSettingsKey,int32_t nValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1986–1986

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256817"></a>

## vr::IVRSettings::SetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1987 · prototype

```
void vr::IVRSettings::SetFloat(const char * pchSection,const char * pchSettingsKey,float flValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1987–1987

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256818"></a>

## vr::IVRSettings::SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1988 · prototype

```
void vr::IVRSettings::SetString(const char * pchSection,const char * pchSettingsKey,const char * pchValue,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1988–1988

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256819"></a>

## vr::IVRSettings::GetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1992 · prototype

```
bool vr::IVRSettings::GetBool(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1992–1992

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256820"></a>

## vr::IVRSettings::GetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1993 · prototype

```
int32_t vr::IVRSettings::GetInt32(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1993–1993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256821"></a>

## vr::IVRSettings::GetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1994 · prototype

```
float vr::IVRSettings::GetFloat(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1994–1994

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256822"></a>

## vr::IVRSettings::GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1995 · prototype

```
void vr::IVRSettings::GetString(const char * pchSection,const char * pchSettingsKey,VR_OUT_STRING ()char * pchValue,uint32_t unValueLen,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1995–1995

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256823"></a>

## vr::IVRSettings::RemoveSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1997 · prototype

```
void vr::IVRSettings::RemoveSection(const char * pchSection,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1997–1997

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256824"></a>

## vr::IVRSettings::RemoveKeyInSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 1998 · prototype

```
void vr::IVRSettings::RemoveKeyInSection(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Явное объявление · строки 1998–1998

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256825"></a>

## vr::CVRSettingHelper::CVRSettingHelper

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2008 · function

```
vr::CVRSettingHelper::CVRSettingHelper(IVRSettings * pSettings)
```

Выполняет присваивание m_pSettings из pSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2008–2011

```
2010 Записывает в m_pSettings значение pSettings
```

<a id="sym-256826"></a>

## vr::CVRSettingHelper::GetSettingsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2013 · function

```
const char * vr::CVRSettingHelper::GetSettingsErrorNameFromEnum(EVRSettingsError eError)
```

Возвращает результат m_pSettings->GetSettingsErrorNameFromEnum с аргументами  eError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2013–2016

```
2015 Возвращает m_pSettings->GetSettingsErrorNameFromEnum( eError )
```

<a id="sym-256827"></a>

## vr::CVRSettingHelper::Sync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2019 · function

```
bool vr::CVRSettingHelper::Sync(bool bForce=false,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->Sync с аргументами  bForce, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2019–2022

```
2021 Возвращает m_pSettings->Sync( bForce, peError )
```

<a id="sym-256828"></a>

## vr::CVRSettingHelper::SetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2024 · function

```
void vr::CVRSettingHelper::SetBool(const char * pchSection,const char * pchSettingsKey,bool bValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetBool с аргументами  pchSection, pchSettingsKey, bValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2024–2027

```
2026 Вызывает m_pSettings->SetBool( pchSection, pchSettingsKey, bValue, peError )
```

<a id="sym-256829"></a>

## vr::CVRSettingHelper::SetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2029 · function

```
void vr::CVRSettingHelper::SetInt32(const char * pchSection,const char * pchSettingsKey,int32_t nValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetInt32 с аргументами  pchSection, pchSettingsKey, nValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2029–2032

```
2031 Вызывает m_pSettings->SetInt32( pchSection, pchSettingsKey, nValue, peError )
```

<a id="sym-256830"></a>

## vr::CVRSettingHelper::SetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2033 · function

```
void vr::CVRSettingHelper::SetFloat(const char * pchSection,const char * pchSettingsKey,float flValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetFloat с аргументами  pchSection, pchSettingsKey, flValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2033–2036

```
2035 Вызывает m_pSettings->SetFloat( pchSection, pchSettingsKey, flValue, peError )
```

<a id="sym-256831"></a>

## vr::CVRSettingHelper::SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2037 · function

```
void vr::CVRSettingHelper::SetString(const char * pchSection,const char * pchSettingsKey,const char * pchValue,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->SetString с аргументами  pchSection, pchSettingsKey, pchValue, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2037–2040

```
2039 Вызывает m_pSettings->SetString( pchSection, pchSettingsKey, pchValue, peError )
```

<a id="sym-256832"></a>

## vr::CVRSettingHelper::SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2041 · function

```
void vr::CVRSettingHelper::SetString(const std::string & sSection,const std::string & sSettingsKey,const std::string & sValue,EVRSettingsError * peError=nullptr)
```

AST · строки 2041–2044

```
2043 Вызывает m_pSettings->SetString( sSection.c_str(), sSettingsKey.c_str(), sValue.c_str(), peError )
```

<a id="sym-256833"></a>

## vr::CVRSettingHelper::GetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2046 · function

```
bool vr::CVRSettingHelper::GetBool(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->GetBool с аргументами  pchSection, pchSettingsKey, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2046–2049

```
2048 Возвращает m_pSettings->GetBool( pchSection, pchSettingsKey, peError )
```

<a id="sym-256834"></a>

## vr::CVRSettingHelper::GetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2050 · function

```
int32_t vr::CVRSettingHelper::GetInt32(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->GetInt32 с аргументами  pchSection, pchSettingsKey, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2050–2053

```
2052 Возвращает m_pSettings->GetInt32( pchSection, pchSettingsKey, peError )
```

<a id="sym-256835"></a>

## vr::CVRSettingHelper::GetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2054 · function

```
float vr::CVRSettingHelper::GetFloat(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Возвращает результат m_pSettings->GetFloat с аргументами  pchSection, pchSettingsKey, peError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2054–2057

```
2056 Возвращает m_pSettings->GetFloat( pchSection, pchSettingsKey, peError )
```

<a id="sym-256836"></a>

## vr::CVRSettingHelper::GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2058 · function

```
void vr::CVRSettingHelper::GetString(const char * pchSection,const char * pchSettingsKey,VR_OUT_STRING ()char * pchValue,uint32_t unValueLen,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->GetString с аргументами  pchSection, pchSettingsKey, pchValue, unValueLen, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2058–2061

```
2060 Вызывает m_pSettings->GetString( pchSection, pchSettingsKey, pchValue, unValueLen, peError )
```

<a id="sym-256837"></a>

## vr::CVRSettingHelper::GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2062 · function

```
std::string vr::CVRSettingHelper::GetString(const std::string & sSection,const std::string & sSettingsKey,EVRSettingsError * peError=nullptr)
```

AST · строки 2062–2073

```
2064 Объявляет — char buf[4096];
2065 Объявляет — vr::EVRSettingsError eError;
2066 Вызывает m_pSettings->GetString( sSection.c_str(), sSettingsKey.c_str(), buf, sizeof( buf ), &eError )
2067 Если ( peError )
2068   Записывает в *peError значение eError
2069 Если ( eError == vr::VRSettingsError_None )
2070   Возвращает buf
2071 Иначе
2072   Возвращает ""
```

<a id="sym-256838"></a>

## vr::CVRSettingHelper::RemoveSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2075 · function

```
void vr::CVRSettingHelper::RemoveSection(const char * pchSection,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->RemoveSection с аргументами  pchSection, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2075–2078

```
2077 Вызывает m_pSettings->RemoveSection( pchSection, peError )
```

<a id="sym-256839"></a>

## vr::CVRSettingHelper::RemoveKeyInSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2079 · function

```
void vr::CVRSettingHelper::RemoveKeyInSection(const char * pchSection,const char * pchSettingsKey,EVRSettingsError * peError=nullptr)
```

Передаёт управление m_pSettings->RemoveKeyInSection с аргументами  pchSection, pchSettingsKey, peError . Сам вызов записан как отдельная инструкция.

AST · строки 2079–2082

```
2081 Вызывает m_pSettings->RemoveKeyInSection( pchSection, pchSettingsKey, peError )
```

<a id="sym-256840"></a>

## vr::ITrackedDeviceServerDriver::Activate

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2418 · prototype

```
EVRInitError vr::ITrackedDeviceServerDriver::Activate(uint32_t unObjectId)
```

Явное объявление · строки 2418–2418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256841"></a>

## vr::ITrackedDeviceServerDriver::Deactivate

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2423 · prototype

```
void vr::ITrackedDeviceServerDriver::Deactivate()
```

Явное объявление · строки 2423–2423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256842"></a>

## vr::ITrackedDeviceServerDriver::EnterStandby

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2426 · prototype

```
void vr::ITrackedDeviceServerDriver::EnterStandby()
```

Явное объявление · строки 2426–2426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256843"></a>

## vr::ITrackedDeviceServerDriver::GetComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2430 · prototype

```
void * vr::ITrackedDeviceServerDriver::GetComponent(const char * pchComponentNameAndVersion)
```

Явное объявление · строки 2430–2430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256844"></a>

## vr::ITrackedDeviceServerDriver::DebugRequest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2435 · prototype

```
void vr::ITrackedDeviceServerDriver::DebugRequest(const char * pchRequest,char * pchResponseBuffer,uint32_t unResponseBufferSize)
```

Явное объявление · строки 2435–2435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256845"></a>

## vr::ITrackedDeviceServerDriver::GetPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2440 · prototype

```
DriverPose_t vr::ITrackedDeviceServerDriver::GetPose()
```

Явное объявление · строки 2440–2440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256846"></a>

## vr::IVRDisplayComponent::GetWindowBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2465 · prototype

```
void vr::IVRDisplayComponent::GetWindowBounds(int32_t * pnX,int32_t * pnY,uint32_t * pnWidth,uint32_t * pnHeight)
```

Явное объявление · строки 2465–2465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256847"></a>

## vr::IVRDisplayComponent::IsDisplayOnDesktop

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2468 · prototype

```
bool vr::IVRDisplayComponent::IsDisplayOnDesktop()
```

Явное объявление · строки 2468–2468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256848"></a>

## vr::IVRDisplayComponent::IsDisplayRealDisplay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2471 · prototype

```
bool vr::IVRDisplayComponent::IsDisplayRealDisplay()
```

Явное объявление · строки 2471–2471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256849"></a>

## vr::IVRDisplayComponent::GetRecommendedRenderTargetSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2474 · prototype

```
void vr::IVRDisplayComponent::GetRecommendedRenderTargetSize(uint32_t * pnWidth,uint32_t * pnHeight)
```

Явное объявление · строки 2474–2474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256850"></a>

## vr::IVRDisplayComponent::GetEyeOutputViewport

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2477 · prototype

```
void vr::IVRDisplayComponent::GetEyeOutputViewport(EVREye eEye,uint32_t * pnX,uint32_t * pnY,uint32_t * pnWidth,uint32_t * pnHeight)
```

Явное объявление · строки 2477–2477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256851"></a>

## vr::IVRDisplayComponent::GetProjectionRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2481 · prototype

```
void vr::IVRDisplayComponent::GetProjectionRaw(EVREye eEye,float * pfLeft,float * pfRight,float * pfTop,float * pfBottom)
```

Явное объявление · строки 2481–2481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256852"></a>

## vr::IVRDisplayComponent::ComputeDistortion

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2485 · prototype

```
DistortionCoordinates_t vr::IVRDisplayComponent::ComputeDistortion(EVREye eEye,float fU,float fV)
```

Явное объявление · строки 2485–2485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256853"></a>

## vr::IVRDriverDirectModeComponent::CreateSwapTextureSet

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2519 · function

```
void vr::IVRDriverDirectModeComponent::CreateSwapTextureSet(uint32_t unPid,const SwapTextureSetDesc_t * pSwapTextureSetDesc,vr::SharedTextureHandle_t (* pSharedTextureHandles)[3])
```

AST · строки 2519–2519

```
2519 Пустое тело функции.
```

<a id="sym-256854"></a>

## vr::IVRDriverDirectModeComponent::DestroySwapTextureSet

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2522 · function

```
void vr::IVRDriverDirectModeComponent::DestroySwapTextureSet(vr::SharedTextureHandle_t sharedTextureHandle)
```

AST · строки 2522–2522

```
2522 Пустое тело функции.
```

<a id="sym-256855"></a>

## vr::IVRDriverDirectModeComponent::DestroyAllSwapTextureSets

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2525 · function

```
void vr::IVRDriverDirectModeComponent::DestroyAllSwapTextureSets(uint32_t unPid)
```

AST · строки 2525–2525

```
2525 Пустое тело функции.
```

<a id="sym-256856"></a>

## vr::IVRDriverDirectModeComponent::GetNextSwapTextureSetIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2528 · function

```
void vr::IVRDriverDirectModeComponent::GetNextSwapTextureSetIndex(vr::SharedTextureHandle_t sharedTextureHandles[2],uint32_t (* pIndices)[2])
```

AST · строки 2528–2528

```
2528 Пустое тело функции.
```

<a id="sym-256857"></a>

## vr::IVRDriverDirectModeComponent::SubmitLayer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2543 · function

```
void vr::IVRDriverDirectModeComponent::SubmitLayer(const SubmitLayerPerEye_t (& perEye)[2],const vr::HmdMatrix34_t * pPose)
```

AST · строки 2543–2543

```
2543 Пустое тело функции.
```

<a id="sym-256858"></a>

## vr::IVRDriverDirectModeComponent::Present

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2546 · function

```
void vr::IVRDriverDirectModeComponent::Present(vr::SharedTextureHandle_t syncTexture)
```

AST · строки 2546–2546

```
2546 Пустое тело функции.
```

<a id="sym-256859"></a>

## vr::IVRDriverDirectModeComponent::PostPresent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2549 · function

```
void vr::IVRDriverDirectModeComponent::PostPresent()
```

AST · строки 2549–2549

```
2549 Пустое тело функции.
```

<a id="sym-256860"></a>

## vr::IVRDriverDirectModeComponent::GetFrameTiming

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2552 · function

```
void vr::IVRDriverDirectModeComponent::GetFrameTiming(DriverDirectMode_FrameTiming * pFrameTiming)
```

AST · строки 2552–2552

```
2552 Пустое тело функции.
```

<a id="sym-256861"></a>

## vr::ICameraVideoSinkCallback::OnCameraVideoSinkCallback

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2567 · prototype

```
void vr::ICameraVideoSinkCallback::OnCameraVideoSinkCallback()
```

Явное объявление · строки 2567–2567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256862"></a>

## vr::IVRCameraComponent::GetCameraFrameDimensions

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2579 · prototype

```
bool vr::IVRCameraComponent::GetCameraFrameDimensions(vr::ECameraVideoStreamFormat nVideoStreamFormat,uint32_t * pWidth,uint32_t * pHeight)
```

Явное объявление · строки 2579–2579

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256863"></a>

## vr::IVRCameraComponent::GetCameraFrameBufferingRequirements

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2580 · prototype

```
bool vr::IVRCameraComponent::GetCameraFrameBufferingRequirements(int * pDefaultFrameQueueSize,uint32_t * pFrameBufferDataSize)
```

Явное объявление · строки 2580–2580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256864"></a>

## vr::IVRCameraComponent::SetCameraFrameBuffering

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2581 · prototype

```
bool vr::IVRCameraComponent::SetCameraFrameBuffering(int nFrameBufferCount,void ** ppFrameBuffers,uint32_t nFrameBufferDataSize)
```

Явное объявление · строки 2581–2581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256865"></a>

## vr::IVRCameraComponent::SetCameraVideoStreamFormat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2582 · prototype

```
bool vr::IVRCameraComponent::SetCameraVideoStreamFormat(vr::ECameraVideoStreamFormat nVideoStreamFormat)
```

Явное объявление · строки 2582–2582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256866"></a>

## vr::IVRCameraComponent::GetCameraVideoStreamFormat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2583 · prototype

```
vr::ECameraVideoStreamFormat vr::IVRCameraComponent::GetCameraVideoStreamFormat()
```

Явное объявление · строки 2583–2583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256867"></a>

## vr::IVRCameraComponent::StartVideoStream

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2584 · prototype

```
bool vr::IVRCameraComponent::StartVideoStream()
```

Явное объявление · строки 2584–2584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256868"></a>

## vr::IVRCameraComponent::StopVideoStream

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2585 · prototype

```
void vr::IVRCameraComponent::StopVideoStream()
```

Явное объявление · строки 2585–2585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256869"></a>

## vr::IVRCameraComponent::IsVideoStreamActive

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2586 · prototype

```
bool vr::IVRCameraComponent::IsVideoStreamActive(bool * pbPaused,float * pflElapsedTime)
```

Явное объявление · строки 2586–2586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256870"></a>

## vr::IVRCameraComponent::GetVideoStreamFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2587 · prototype

```
const vr::CameraVideoStreamFrame_t * vr::IVRCameraComponent::GetVideoStreamFrame()
```

Явное объявление · строки 2587–2587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256871"></a>

## vr::IVRCameraComponent::ReleaseVideoStreamFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2588 · prototype

```
void vr::IVRCameraComponent::ReleaseVideoStreamFrame(const vr::CameraVideoStreamFrame_t * pFrameImage)
```

Явное объявление · строки 2588–2588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256872"></a>

## vr::IVRCameraComponent::SetAutoExposure

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2589 · prototype

```
bool vr::IVRCameraComponent::SetAutoExposure(bool bEnable)
```

Явное объявление · строки 2589–2589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256873"></a>

## vr::IVRCameraComponent::PauseVideoStream

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2590 · prototype

```
bool vr::IVRCameraComponent::PauseVideoStream()
```

Явное объявление · строки 2590–2590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256874"></a>

## vr::IVRCameraComponent::ResumeVideoStream

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2591 · prototype

```
bool vr::IVRCameraComponent::ResumeVideoStream()
```

Явное объявление · строки 2591–2591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256875"></a>

## vr::IVRCameraComponent::GetCameraDistortion

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2592 · prototype

```
bool vr::IVRCameraComponent::GetCameraDistortion(uint32_t nCameraIndex,float flInputU,float flInputV,float * pflOutputU,float * pflOutputV)
```

Явное объявление · строки 2592–2592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256876"></a>

## vr::IVRCameraComponent::GetCameraProjection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2593 · prototype

```
bool vr::IVRCameraComponent::GetCameraProjection(uint32_t nCameraIndex,vr::EVRTrackedCameraFrameType eFrameType,float flZNear,float flZFar,vr::HmdMatrix44_t * pProjection)
```

Явное объявление · строки 2593–2593

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256877"></a>

## vr::IVRCameraComponent::SetFrameRate

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2594 · prototype

```
bool vr::IVRCameraComponent::SetFrameRate(int nISPFrameRate,int nSensorFrameRate)
```

Явное объявление · строки 2594–2594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256878"></a>

## vr::IVRCameraComponent::SetCameraVideoSinkCallback

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2595 · prototype

```
bool vr::IVRCameraComponent::SetCameraVideoSinkCallback(vr::ICameraVideoSinkCallback * pCameraVideoSinkCallback)
```

Явное объявление · строки 2595–2595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256879"></a>

## vr::IVRCameraComponent::GetCameraCompatibilityMode

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2596 · prototype

```
bool vr::IVRCameraComponent::GetCameraCompatibilityMode(vr::ECameraCompatibilityMode * pCameraCompatibilityMode)
```

Явное объявление · строки 2596–2596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256880"></a>

## vr::IVRCameraComponent::SetCameraCompatibilityMode

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2597 · prototype

```
bool vr::IVRCameraComponent::SetCameraCompatibilityMode(vr::ECameraCompatibilityMode nCameraCompatibilityMode)
```

Явное объявление · строки 2597–2597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256881"></a>

## vr::IVRCameraComponent::GetCameraFrameBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2598 · prototype

```
bool vr::IVRCameraComponent::GetCameraFrameBounds(vr::EVRTrackedCameraFrameType eFrameType,uint32_t * pLeft,uint32_t * pTop,uint32_t * pWidth,uint32_t * pHeight)
```

Явное объявление · строки 2598–2598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256882"></a>

## vr::IVRCameraComponent::GetCameraIntrinsics

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2599 · prototype

```
bool vr::IVRCameraComponent::GetCameraIntrinsics(uint32_t nCameraIndex,vr::EVRTrackedCameraFrameType eFrameType,HmdVector2_t * pFocalLength,HmdVector2_t * pCenter,vr::EVRDistortionFunctionType * peDistortionType,double rCoefficients[k_unMaxDistortionFunctionParameters])
```

Явное объявление · строки 2599–2599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256883"></a>

## vr::IVRDriverContext::GetGenericInterface

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2621 · prototype

```
void * vr::IVRDriverContext::GetGenericInterface(const char * pchInterfaceVersion,EVRInitError * peError=nullptr)
```

Явное объявление · строки 2621–2621

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256884"></a>

## vr::IVRDriverContext::GetDriverHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2624 · prototype

```
DriverHandle_t vr::IVRDriverContext::GetDriverHandle()
```

Явное объявление · строки 2624–2624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256885"></a>

## vr::IServerTrackedDeviceProvider::Init

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2641 · prototype

```
EVRInitError vr::IServerTrackedDeviceProvider::Init(IVRDriverContext * pDriverContext)
```

Явное объявление · строки 2641–2641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256886"></a>

## vr::IServerTrackedDeviceProvider::Cleanup

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2644 · prototype

```
void vr::IServerTrackedDeviceProvider::Cleanup()
```

Явное объявление · строки 2644–2644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256887"></a>

## vr::IServerTrackedDeviceProvider::GetInterfaceVersions

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2647 · prototype

```
const char * const * vr::IServerTrackedDeviceProvider::GetInterfaceVersions()
```

Явное объявление · строки 2647–2647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256888"></a>

## vr::IServerTrackedDeviceProvider::RunFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2650 · prototype

```
void vr::IServerTrackedDeviceProvider::RunFrame()
```

Явное объявление · строки 2650–2650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256889"></a>

## vr::IServerTrackedDeviceProvider::ShouldBlockStandbyMode

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2656 · prototype

```
bool vr::IServerTrackedDeviceProvider::ShouldBlockStandbyMode()
```

Явное объявление · строки 2656–2656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256890"></a>

## vr::IServerTrackedDeviceProvider::EnterStandby

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2660 · prototype

```
void vr::IServerTrackedDeviceProvider::EnterStandby()
```

Явное объявление · строки 2660–2660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256891"></a>

## vr::IServerTrackedDeviceProvider::LeaveStandby

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2664 · prototype

```
void vr::IServerTrackedDeviceProvider::LeaveStandby()
```

Явное объявление · строки 2664–2664

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256892"></a>

## vr::IVRWatchdogProvider::Init

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2679 · prototype

```
EVRInitError vr::IVRWatchdogProvider::Init(IVRDriverContext * pDriverContext)
```

Явное объявление · строки 2679–2679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256893"></a>

## vr::IVRWatchdogProvider::Cleanup

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2682 · prototype

```
void vr::IVRWatchdogProvider::Cleanup()
```

Явное объявление · строки 2682–2682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256894"></a>

## vr::IVRCompositorPluginProvider::Init

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2695 · prototype

```
EVRInitError vr::IVRCompositorPluginProvider::Init(IVRDriverContext * pDriverContext)
```

Явное объявление · строки 2695–2695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256895"></a>

## vr::IVRCompositorPluginProvider::Cleanup

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2698 · prototype

```
void vr::IVRCompositorPluginProvider::Cleanup()
```

Явное объявление · строки 2698–2698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256896"></a>

## vr::IVRCompositorPluginProvider::GetInterfaceVersions

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2701 · prototype

```
const char * const * vr::IVRCompositorPluginProvider::GetInterfaceVersions()
```

Явное объявление · строки 2701–2701

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256897"></a>

## vr::IVRCompositorPluginProvider::GetComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2705 · prototype

```
void * vr::IVRCompositorPluginProvider::GetComponent(const char * pchComponentNameAndVersion)
```

Явное объявление · строки 2705–2705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256898"></a>

## vr::IVRProperties::ReadPropertyBatch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2752 · prototype

```
ETrackedPropertyError vr::IVRProperties::ReadPropertyBatch(PropertyContainerHandle_t ulContainerHandle,PropertyRead_t * pBatch,uint32_t unBatchEntryCount)
```

Явное объявление · строки 2752–2752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256899"></a>

## vr::IVRProperties::WritePropertyBatch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2755 · prototype

```
ETrackedPropertyError vr::IVRProperties::WritePropertyBatch(PropertyContainerHandle_t ulContainerHandle,PropertyWrite_t * pBatch,uint32_t unBatchEntryCount)
```

Явное объявление · строки 2755–2755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256900"></a>

## vr::IVRProperties::GetPropErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2759 · prototype

```
const char * vr::IVRProperties::GetPropErrorNameFromEnum(ETrackedPropertyError error)
```

Явное объявление · строки 2759–2759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256901"></a>

## vr::IVRProperties::TrackedDeviceToPropertyContainer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2762 · prototype

```
PropertyContainerHandle_t vr::IVRProperties::TrackedDeviceToPropertyContainer(TrackedDeviceIndex_t nDevice)
```

Явное объявление · строки 2762–2762

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256902"></a>

## vr::CVRPropertyHelpers::CVRPropertyHelpers

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2770 · function

```
vr::CVRPropertyHelpers::CVRPropertyHelpers(IVRProperties * pProperties)
```

AST · строки 2770–2770

```
2770 Инициализирует — : m_pProperties( pProperties )
2770 Пустое тело функции.
```

<a id="sym-256903"></a>

## vr::CVRPropertyHelpers::GetBoolProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2774 · prototype

```
bool vr::CVRPropertyHelpers::GetBoolProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

[Разбор связанной реализации](symbols-0257.md#sym-256929)

Комментарий исходника

```
Returns a scaler property. If the device index is not valid or the property value type does not match,
this function will return false.
```

<a id="sym-256904"></a>

## vr::CVRPropertyHelpers::GetFloatProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2775 · prototype

```
float vr::CVRPropertyHelpers::GetFloatProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

[Разбор связанной реализации](symbols-0257.md#sym-256930)

<a id="sym-256905"></a>

## vr::CVRPropertyHelpers::GetInt32Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2776 · prototype

```
int32_t vr::CVRPropertyHelpers::GetInt32Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

[Разбор связанной реализации](symbols-0257.md#sym-256931)

<a id="sym-256906"></a>

## vr::CVRPropertyHelpers::GetUint64Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2777 · prototype

```
uint64_t vr::CVRPropertyHelpers::GetUint64Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError=0L)
```

[Разбор связанной реализации](symbols-0257.md#sym-256932)

<a id="sym-256907"></a>

## vr::CVRPropertyHelpers::GetProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2782 · prototype

```
uint32_t vr::CVRPropertyHelpers::GetProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,VR_OUT_STRING ()void * pvBuffer,uint32_t unBufferSize,PropertyTypeTag_t * punTag,ETrackedPropertyError * pError=0L)
```

[Разбор связанной реализации](symbols-0257.md#sym-256923)

Комментарий исходника

```
Returns a single typed property. If the device index is not valid or the property is not a string type this function will
return 0. Otherwise it returns the length of the number of bytes necessary to hold this string including the trailing
null. Strings will always fit in buffers of k_unMaxPropertyStringSize characters.
```

<a id="sym-256908"></a>

## vr::CVRPropertyHelpers::GetStringProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2788 · prototype

```
uint32_t vr::CVRPropertyHelpers::GetStringProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize,ETrackedPropertyError * pError=0L)
```

[Разбор связанной реализации](symbols-0257.md#sym-256925)

Комментарий исходника

```
Returns a string property. If the device index is not valid or the property is not a string type this function will
return 0. Otherwise it returns the length of the number of bytes necessary to hold this string including the trailing
null. Strings will always fit in buffers of k_unMaxPropertyStringSize characters.
```

<a id="sym-256909"></a>

## vr::CVRPropertyHelpers::GetStringProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2792 · prototype

```
std::string vr::CVRPropertyHelpers::GetStringProperty(vr::PropertyContainerHandle_t ulContainer,vr::ETrackedDeviceProperty prop,vr::ETrackedPropertyError * peError=nullptr)
```

[Разбор связанной реализации](symbols-0257.md#sym-256926)

Комментарий исходника

```
Returns a string property as a std::string. If the device index is not valid or the property is not a string type this function will
return an empty string.
```

<a id="sym-256910"></a>

## vr::CVRPropertyHelpers::GetPropertyVector

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2796 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::GetPropertyVector(PropertyContainerHandle_t ulContainer,ETrackedDeviceProperty prop,PropertyTypeTag_t unExpectedTag,std::vector<T> * pvecResults)
```

[Разбор связанной реализации](symbols-0257.md#sym-256940)

Комментарий исходника

```
Reads a std::vector of data from a property.
```

<a id="sym-256911"></a>

## vr::CVRPropertyHelpers::SetBoolProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2799 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetBoolProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,bool bNewValue)
```

[Разбор связанной реализации](symbols-0257.md#sym-256933)

Комментарий исходника

```
Sets a scaler property. The new value will be returned on any subsequent call to get this property in any process.
```

<a id="sym-256912"></a>

## vr::CVRPropertyHelpers::SetFloatProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2800 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetFloatProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,float fNewValue)
```

[Разбор связанной реализации](symbols-0257.md#sym-256934)

<a id="sym-256913"></a>

## vr::CVRPropertyHelpers::SetInt32Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2801 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetInt32Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,int32_t nNewValue)
```

[Разбор связанной реализации](symbols-0257.md#sym-256935)

<a id="sym-256914"></a>

## vr::CVRPropertyHelpers::SetUint64Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2802 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetUint64Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,uint64_t ulNewValue)
```

[Разбор связанной реализации](symbols-0257.md#sym-256936)

<a id="sym-256915"></a>

## vr::CVRPropertyHelpers::SetStringProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2805 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetStringProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,const char * pchNewValue)
```

[Разбор связанной реализации](symbols-0257.md#sym-256927)

Комментарий исходника

```
Sets a string property. The new value will be returned on any subsequent call to get this property in any process.
```

<a id="sym-256916"></a>

## vr::CVRPropertyHelpers::SetProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2808 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,void * pvNewValue,uint32_t unNewValueSize,PropertyTypeTag_t unTag)
```

[Разбор связанной реализации](symbols-0257.md#sym-256924)

Комментарий исходника

```
Sets a single typed property. The new value will be returned on any subsequent call to get this property in any process.
```

<a id="sym-256917"></a>

## vr::CVRPropertyHelpers::SetPropertyError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2811 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetPropertyError(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError eError)
```

[Разбор связанной реализации](symbols-0257.md#sym-256937)

Комментарий исходника

```
Sets the error return value for a property. This value will be returned on all subsequent requests to get the property
```

<a id="sym-256918"></a>

## vr::CVRPropertyHelpers::EraseProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2814 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::EraseProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop)
```

[Разбор связанной реализации](symbols-0257.md#sym-256938)

Комментарий исходника

```
Clears any value or error set for the property.
```

<a id="sym-256919"></a>

## vr::CVRPropertyHelpers::TrackedDeviceToPropertyContainer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2817 · function

```
PropertyContainerHandle_t vr::CVRPropertyHelpers::TrackedDeviceToPropertyContainer(TrackedDeviceIndex_t nDevice)
```

Возвращает результат m_pProperties->TrackedDeviceToPropertyContainer с аргументами  nDevice . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2817–2817

```
2817 Возвращает m_pProperties->TrackedDeviceToPropertyContainer( nDevice )
```

<a id="sym-256920"></a>

## vr::CVRPropertyHelpers::SetPropertyVector

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2821 · prototype

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetPropertyVector(PropertyContainerHandle_t ulContainer,ETrackedDeviceProperty prop,PropertyTypeTag_t unExpectedTag,std::vector<T> * vecProperties)
```

Комментарий исходника

```
Sets a std::vector of typed data to a property.
```

<a id="sym-256921"></a>

## vr::CVRPropertyHelpers::IsPropertySet

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2824 · prototype

```
bool vr::CVRPropertyHelpers::IsPropertySet(PropertyContainerHandle_t ulContainer,ETrackedDeviceProperty prop,ETrackedPropertyError * peError=nullptr)
```

[Разбор связанной реализации](symbols-0257.md#sym-256941)

Комментарий исходника

```
Returns true if the specified property is set on the specified container
```

<a id="sym-256922"></a>

## vr::CVRPropertyHelpers::GetPropertyHelper

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2827 · prototype

```
T vr::CVRPropertyHelpers::GetPropertyHelper(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError,T bDefault,PropertyTypeTag_t unTypeTag)
```

[Разбор связанной реализации](symbols-0257.md#sym-256928)

<a id="sym-256923"></a>

## vr::CVRPropertyHelpers::GetProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2833 · function

```
uint32_t vr::CVRPropertyHelpers::GetProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,VR_OUT_STRING ()void * pvBuffer,uint32_t unBufferSize,PropertyTypeTag_t * punTag,ETrackedPropertyError * pError)
```

AST · строки 2833–2853

```
2835 Объявляет — PropertyRead_t batch;
2836 Записывает в batch.prop значение prop
2837 Записывает в batch.pvBuffer значение pvBuffer
2838 Записывает в batch.unBufferSize значение unBufferSize
2840 Вызывает m_pProperties->ReadPropertyBatch( ulContainerHandle, &batch, 1 )
2842 Если ( pError )
2844   Записывает в *pError значение batch.eError
2847 Если ( punTag )
2849   Записывает в *punTag значение batch.unTag
2852 Возвращает batch.unRequiredBufferSize
```

<a id="sym-256924"></a>

## vr::CVRPropertyHelpers::SetProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2857 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,void * pvNewValue,uint32_t unNewValueSize,PropertyTypeTag_t unTag)
```

AST · строки 2857–2869

```
2859 Объявляет — PropertyWrite_t batch;
2860 Записывает в batch.writeType значение PropertyWrite_Set
2861 Записывает в batch.prop значение prop
2862 Записывает в batch.pvBuffer значение pvNewValue
2863 Записывает в batch.unBufferSize значение unNewValueSize
2864 Записывает в batch.unTag значение unTag
2866 Вызывает m_pProperties->WritePropertyBatch( ulContainerHandle, &batch, 1 )
2868 Возвращает batch.eError
```

<a id="sym-256925"></a>

## vr::CVRPropertyHelpers::GetStringProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2875 · function

```
uint32_t vr::CVRPropertyHelpers::GetStringProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize,ETrackedPropertyError * pError)
```

AST · строки 2875–2899

```
2877 Объявляет — PropertyTypeTag_t unTag;
2878 Объявляет — ETrackedPropertyError error;
2879 Объявляет — uint32_t unRequiredSize = GetProperty( ulContainerHandle, prop, pchValue, unBufferSize, &unTag, &error );
2880 Если ( unTag != k_unStringPropertyTag && error == TrackedProp_Success )
2882   Записывает в error значение TrackedProp_WrongDataType
2885 Если ( pError )
2887   Записывает в *pError значение error
2890 Если ( error != TrackedProp_Success )
2892   Если ( pchValue && unBufferSize )
2894     Записывает в *pchValue значение '\0'
2898 Возвращает unRequiredSize
```

<a id="sym-256926"></a>

## vr::CVRPropertyHelpers::GetStringProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2904 · function

```
std::string vr::CVRPropertyHelpers::GetStringProperty(vr::PropertyContainerHandle_t ulContainer,vr::ETrackedDeviceProperty prop,vr::ETrackedPropertyError * peError)
```

AST · строки 2904–2930

```
2906 Объявляет — char buf[1024];
2907 Объявляет — vr::ETrackedPropertyError err;
2908 Объявляет — uint32_t unRequiredBufferLen = GetStringProperty( ulContainer, prop, buf, sizeof(buf), &err );
2910 Объявляет — std::string sResult;
2912 Если ( err == TrackedProp_Success )
2914   Записывает в sResult значение buf
2916 Иначе
2916   Если ( err == TrackedProp_BufferTooSmall )
2918     Объявляет — char *pchBuffer = new char[unRequiredBufferLen];
2919     Записывает в unRequiredBufferLen значение GetStringProperty( ulContainer, prop, pchBuffer, unRequiredBufferLen, &err )
2920     Записывает в sResult значение pchBuffer
2921     Операция — delete[] pchBuffer
2924 Если ( peError )
2926   Записывает в *peError значение err
2929 Возвращает sResult
```

<a id="sym-256927"></a>

## vr::CVRPropertyHelpers::SetStringProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2934 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetStringProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,const char * pchNewValue)
```

AST · строки 2934–2947

```
2936 Если ( !pchNewValue )
2937   Возвращает TrackedProp_InvalidOperation
2940 Объявляет — const char *pchCurr = pchNewValue;
2941 Цикл с условием — while ( *pchCurr )
2943   Операция — pchCurr++
2946 Возвращает SetProperty( ulContainerHandle, prop, (void *)pchNewValue, (uint32_t)(pchCurr - pchNewValue) + 1, k_unStringPropertyTag )
```

<a id="sym-256928"></a>

## vr::CVRPropertyHelpers::GetPropertyHelper

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2951 · function

```
T vr::CVRPropertyHelpers::GetPropertyHelper(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError,T bDefault,PropertyTypeTag_t unTypeTag)
```

AST · строки 2951–2972

```
2953 Объявляет — T bValue;
2954 Объявляет — ETrackedPropertyError eError;
2955 Объявляет — PropertyTypeTag_t unReadTag;
2956 Вызывает GetProperty( ulContainerHandle, prop, &bValue, sizeof( bValue ), &unReadTag, &eError )
2957 Если ( unReadTag != unTypeTag && eError == TrackedProp_Success )
2959   Записывает в eError значение TrackedProp_WrongDataType
2960 Операция — ;
2962 Если ( pError )
2963   Записывает в *pError значение eError
2964 Если ( eError != TrackedProp_Success )
2966   Возвращает bDefault
2968 Иначе
2970   Возвращает bValue
```

<a id="sym-256929"></a>

## vr::CVRPropertyHelpers::GetBoolProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2975 · function

```
bool vr::CVRPropertyHelpers::GetBoolProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError)
```

AST · строки 2975–2978

```
2977 Возвращает GetPropertyHelper<bool>( ulContainerHandle, prop, pError, false, k_unBoolPropertyTag )
```

<a id="sym-256930"></a>

## vr::CVRPropertyHelpers::GetFloatProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2981 · function

```
float vr::CVRPropertyHelpers::GetFloatProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError)
```

AST · строки 2981–2984

```
2983 Возвращает GetPropertyHelper<float>( ulContainerHandle, prop, pError, 0.f, k_unFloatPropertyTag )
```

<a id="sym-256931"></a>

## vr::CVRPropertyHelpers::GetInt32Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2986 · function

```
int32_t vr::CVRPropertyHelpers::GetInt32Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError)
```

AST · строки 2986–2989

```
2988 Возвращает GetPropertyHelper<int32_t>( ulContainerHandle, prop, pError, 0, k_unInt32PropertyTag )
```

<a id="sym-256932"></a>

## vr::CVRPropertyHelpers::GetUint64Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2991 · function

```
uint64_t vr::CVRPropertyHelpers::GetUint64Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError * pError)
```

AST · строки 2991–2994

```
2993 Возвращает GetPropertyHelper<uint64_t>( ulContainerHandle, prop, pError, 0, k_unUint64PropertyTag )
```

<a id="sym-256933"></a>

## vr::CVRPropertyHelpers::SetBoolProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 2996 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetBoolProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,bool bNewValue)
```

AST · строки 2996–2999

```
2998 Возвращает SetProperty( ulContainerHandle, prop, &bNewValue, sizeof( bNewValue ), k_unBoolPropertyTag )
```

<a id="sym-256934"></a>

## vr::CVRPropertyHelpers::SetFloatProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3001 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetFloatProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,float fNewValue)
```

AST · строки 3001–3004

```
3003 Возвращает SetProperty( ulContainerHandle, prop, &fNewValue, sizeof( fNewValue ), k_unFloatPropertyTag )
```

<a id="sym-256935"></a>

## vr::CVRPropertyHelpers::SetInt32Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3006 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetInt32Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,int32_t nNewValue)
```

AST · строки 3006–3009

```
3008 Возвращает SetProperty( ulContainerHandle, prop, &nNewValue, sizeof( nNewValue ), k_unInt32PropertyTag )
```

<a id="sym-256936"></a>

## vr::CVRPropertyHelpers::SetUint64Property

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3011 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetUint64Property(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,uint64_t ulNewValue)
```

AST · строки 3011–3014

```
3013 Возвращает SetProperty( ulContainerHandle, prop, &ulNewValue, sizeof( ulNewValue ), k_unUint64PropertyTag )
```

<a id="sym-256937"></a>

## vr::CVRPropertyHelpers::SetPropertyError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3017 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetPropertyError(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop,ETrackedPropertyError eError)
```

AST · строки 3017–3027

```
3019 Объявляет — PropertyWrite_t batch;
3020 Записывает в batch.writeType значение PropertyWrite_SetError
3021 Записывает в batch.prop значение prop
3022 Записывает в batch.eSetError значение eError
3024 Вызывает m_pProperties->WritePropertyBatch( ulContainerHandle, &batch, 1 )
3026 Возвращает batch.eError
```

<a id="sym-256938"></a>

## vr::CVRPropertyHelpers::EraseProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3030 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::EraseProperty(PropertyContainerHandle_t ulContainerHandle,ETrackedDeviceProperty prop)
```

AST · строки 3030–3040

```
3032 Объявляет — PropertyWrite_t batch;
3033 Записывает в batch.writeType значение PropertyWrite_Erase
3034 Записывает в batch.prop значение prop
3036 Вызывает m_pProperties->WritePropertyBatch( ulContainerHandle, &batch, 1 )
3038 Возвращает batch.eError
```

<a id="sym-256939"></a>

## vr::CVRPropertyHelpers::SetPropertyVector

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3043 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::SetPropertyVector(PropertyContainerHandle_t ulContainer,vr::ETrackedDeviceProperty prop,PropertyTypeTag_t unTag,std::vector<T> * pvecProperties)
```

AST · строки 3043–3046

```
3045 Возвращает SetProperty( ulContainer, prop, &(*pvecProperties)[0], (uint32_t)(pvecProperties->size() * sizeof( T )), unTag )
```

<a id="sym-256940"></a>

## vr::CVRPropertyHelpers::GetPropertyVector

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3049 · function

```
ETrackedPropertyError vr::CVRPropertyHelpers::GetPropertyVector(PropertyContainerHandle_t ulContainer,ETrackedDeviceProperty prop,PropertyTypeTag_t unExpectedTag,std::vector<T> * pvecResults)
```

AST · строки 3049–3087

```
3051 Объявляет — ETrackedPropertyError err;
3052 Объявляет — PropertyTypeTag_t unTag;
3053 Объявляет — uint32_t unNeeded;
3054 Если ( pvecResults->empty() )
3055   Записывает в unNeeded значение GetProperty( ulContainer, prop, nullptr, 0, &unTag, &err )
3056 Иначе
3057   Записывает в unNeeded значение GetProperty( ulContainer, prop, &(*pvecResults)[0], (uint32_t)(pvecResults->size() * sizeof( T )), &unTag, &err )
3058 Объявляет — uint32_t unFound = unNeeded / sizeof( T );
3059 Если ( err == TrackedProp_Success )
3061   Если ( unTag != unExpectedTag && unFound > 0 )
3063     Возвращает TrackedProp_WrongDataType
3066   Вызывает pvecResults->resize( unFound )
3067   Возвращает TrackedProp_Success
3069 Иначе
3069   Если ( err == TrackedProp_BufferTooSmall )
3071     Вызывает pvecResults->resize( unFound )
3072     Записывает в unNeeded значение GetProperty( ulContainer, prop, &(*pvecResults)[0], (uint32_t)(pvecResults->size() * sizeof( T )), &unTag, &err )
3073     Записывает в unFound значение unNeeded / sizeof( T )
3075     Если ( err == TrackedProp_Success )
3077       Если ( unTag != unExpectedTag )
3079         Возвращает TrackedProp_WrongDataType
3082       Вызывает pvecResults->resize( unFound )
3083       Возвращает TrackedProp_Success
3086 Возвращает err
```

<a id="sym-256941"></a>

## vr::CVRPropertyHelpers::IsPropertySet

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3089 · function

```
bool vr::CVRPropertyHelpers::IsPropertySet(PropertyContainerHandle_t ulContainer,ETrackedDeviceProperty prop,ETrackedPropertyError * peError)
```

AST · строки 3089–3096

```
3091 Объявляет — ETrackedPropertyError error;
3092 Вызывает GetProperty( ulContainer, prop, nullptr, 0, nullptr, &error )
3093 Если ( peError )
3094   Записывает в *peError значение error
3095 Возвращает error == TrackedProp_Success || error == TrackedProp_BufferTooSmall
```

<a id="sym-256942"></a>

## vr::IVRDriverInput::CreateBooleanComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3127 · prototype

```
EVRInputError vr::IVRDriverInput::CreateBooleanComponent(PropertyContainerHandle_t ulContainer,const char * pchName,VRInputComponentHandle_t * pHandle)
```

Явное объявление · строки 3127–3127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256943"></a>

## vr::IVRDriverInput::UpdateBooleanComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3130 · prototype

```
EVRInputError vr::IVRDriverInput::UpdateBooleanComponent(VRInputComponentHandle_t ulComponent,bool bNewValue,double fTimeOffset)
```

Явное объявление · строки 3130–3130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256944"></a>

## vr::IVRDriverInput::CreateScalarComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3133 · prototype

```
EVRInputError vr::IVRDriverInput::CreateScalarComponent(PropertyContainerHandle_t ulContainer,const char * pchName,VRInputComponentHandle_t * pHandle,EVRScalarType eType,EVRScalarUnits eUnits)
```

Явное объявление · строки 3133–3133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256945"></a>

## vr::IVRDriverInput::UpdateScalarComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3136 · prototype

```
EVRInputError vr::IVRDriverInput::UpdateScalarComponent(VRInputComponentHandle_t ulComponent,float fNewValue,double fTimeOffset)
```

Явное объявление · строки 3136–3136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256946"></a>

## vr::IVRDriverInput::CreateHapticComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3139 · prototype

```
EVRInputError vr::IVRDriverInput::CreateHapticComponent(PropertyContainerHandle_t ulContainer,const char * pchName,VRInputComponentHandle_t * pHandle)
```

Явное объявление · строки 3139–3139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256947"></a>

## vr::IVRDriverInput::CreateSkeletonComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3142 · prototype

```
EVRInputError vr::IVRDriverInput::CreateSkeletonComponent(PropertyContainerHandle_t ulContainer,const char * pchName,const char * pchSkeletonPath,const char * pchBasePosePath,EVRSkeletalTrackingLevel eSkeletalTrackingLevel,const VRBoneTransform_t * pGripLimitTransforms,uint32_t unGripLimitTransformCount,VRInputComponentHandle_t * pHandle)
```

Явное объявление · строки 3142–3142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256948"></a>

## vr::IVRDriverInput::UpdateSkeletonComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3145 · prototype

```
EVRInputError vr::IVRDriverInput::UpdateSkeletonComponent(VRInputComponentHandle_t ulComponent,EVRSkeletalMotionRange eMotionRange,const VRBoneTransform_t * pTransforms,uint32_t unTransformCount)
```

Явное объявление · строки 3145–3145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256949"></a>

## vr::IVRDriverLog::Log

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3161 · prototype

```
void vr::IVRDriverLog::Log(const char * pchLogMessage)
```

Явное объявление · строки 3161–3161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256950"></a>

## vr::IVRServerDriverHost::TrackedDeviceAdded

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3186 · prototype

```
bool vr::IVRServerDriverHost::TrackedDeviceAdded(const char * pchDeviceSerialNumber,ETrackedDeviceClass eDeviceClass,ITrackedDeviceServerDriver * pDriver)
```

Явное объявление · строки 3186–3186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256951"></a>

## vr::IVRServerDriverHost::TrackedDevicePoseUpdated

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3189 · prototype

```
void vr::IVRServerDriverHost::TrackedDevicePoseUpdated(uint32_t unWhichDevice,const DriverPose_t & newPose,uint32_t unPoseStructSize)
```

Явное объявление · строки 3189–3189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256952"></a>

## vr::IVRServerDriverHost::VsyncEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3193 · prototype

```
void vr::IVRServerDriverHost::VsyncEvent(double vsyncTimeOffsetSeconds)
```

Явное объявление · строки 3193–3193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256953"></a>

## vr::IVRServerDriverHost::VendorSpecificEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3196 · prototype

```
void vr::IVRServerDriverHost::VendorSpecificEvent(uint32_t unWhichDevice,vr::EVREventType eventType,const VREvent_Data_t & eventData,double eventTimeOffset)
```

Явное объявление · строки 3196–3196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256954"></a>

## vr::IVRServerDriverHost::IsExiting

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3199 · prototype

```
bool vr::IVRServerDriverHost::IsExiting()
```

Явное объявление · строки 3199–3199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256955"></a>

## vr::IVRServerDriverHost::PollNextEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3203 · prototype

```
bool vr::IVRServerDriverHost::PollNextEvent(VREvent_t * pEvent,uint32_t uncbVREvent)
```

Явное объявление · строки 3203–3203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256956"></a>

## vr::IVRServerDriverHost::GetRawTrackedDevicePoses

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3209 · prototype

```
void vr::IVRServerDriverHost::GetRawTrackedDevicePoses(float fPredictedSecondsFromNow,TrackedDevicePose_t * pTrackedDevicePoseArray,uint32_t unTrackedDevicePoseArrayCount)
```

Явное объявление · строки 3209–3209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256957"></a>

## vr::IVRServerDriverHost::TrackedDeviceDisplayTransformUpdated

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3212 · prototype

```
void vr::IVRServerDriverHost::TrackedDeviceDisplayTransformUpdated(uint32_t unWhichDevice,HmdMatrix34_t eyeToHeadLeft,HmdMatrix34_t eyeToHeadRight)
```

Явное объявление · строки 3212–3212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256958"></a>

## vr::IVRServerDriverHost::RequestRestart

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3215 · prototype

```
void vr::IVRServerDriverHost::RequestRestart(const char * pchLocalizedReason,const char * pchExecutableToStart,const char * pchArguments,const char * pchWorkingDirectory)
```

Явное объявление · строки 3215–3215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256959"></a>

## vr::IVRCompositorDriverHost::PollNextEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3231 · prototype

```
bool vr::IVRCompositorDriverHost::PollNextEvent(VREvent_t * pEvent,uint32_t uncbVREvent)
```

Явное объявление · строки 3231–3231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256960"></a>

## vr::CVRHiddenAreaHelpers::CVRHiddenAreaHelpers

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3245 · function

```
vr::CVRHiddenAreaHelpers::CVRHiddenAreaHelpers(IVRProperties * pProperties)
```

AST · строки 3245–3245

```
3245 Инициализирует — : m_pProperties( pProperties )
3245 Пустое тело функции.
```

<a id="sym-256961"></a>

## vr::CVRHiddenAreaHelpers::SetHiddenArea

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3248 · prototype

```
ETrackedPropertyError vr::CVRHiddenAreaHelpers::SetHiddenArea(EVREye eEye,EHiddenAreaMeshType type,HmdVector2_t * pVerts,uint32_t unVertCount)
```

[Разбор связанной реализации](symbols-0257.md#sym-256964)

Комментарий исходника

```
Stores a hidden area mesh in a property
```

<a id="sym-256962"></a>

## vr::CVRHiddenAreaHelpers::GetHiddenArea

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3251 · prototype

```
uint32_t vr::CVRHiddenAreaHelpers::GetHiddenArea(EVREye eEye,EHiddenAreaMeshType type,HmdVector2_t * pVerts,uint32_t unVertCount,ETrackedPropertyError * peError)
```

[Разбор связанной реализации](symbols-0257.md#sym-256965)

Комментарий исходника

```
retrieves a hidden area mesh from a property. Returns the vert count read out of the property.
```

<a id="sym-256963"></a>

## vr::CVRHiddenAreaHelpers::GetPropertyEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3254 · function

```
ETrackedDeviceProperty vr::CVRHiddenAreaHelpers::GetPropertyEnum(EVREye eEye,EHiddenAreaMeshType type)
```

AST · строки 3254–3257

```
3256 Возвращает (ETrackedDeviceProperty)(Prop_DisplayHiddenArea_Binary_Start + ((int)type * 2) + (int)eEye)
```

<a id="sym-256964"></a>

## vr::CVRHiddenAreaHelpers::SetHiddenArea

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3263 · function

```
ETrackedPropertyError vr::CVRHiddenAreaHelpers::SetHiddenArea(EVREye eEye,EHiddenAreaMeshType type,HmdVector2_t * pVerts,uint32_t unVertCount)
```

AST · строки 3263–3268

```
3265 Объявляет — ETrackedDeviceProperty prop = GetPropertyEnum( eEye, type );
3266 Объявляет — CVRPropertyHelpers propHelpers( m_pProperties );
3267 Возвращает propHelpers.SetProperty( propHelpers.TrackedDeviceToPropertyContainer( k_unTrackedDeviceIndex_Hmd ), prop, pVerts, sizeof( HmdVector2_t ) * unVertCount, k_unHiddenAreaPropertyTag )
```

<a id="sym-256965"></a>

## vr::CVRHiddenAreaHelpers::GetHiddenArea

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3271 · function

```
uint32_t vr::CVRHiddenAreaHelpers::GetHiddenArea(EVREye eEye,EHiddenAreaMeshType type,HmdVector2_t * pVerts,uint32_t unVertCount,ETrackedPropertyError * peError)
```

AST · строки 3271–3290

```
3273 Объявляет — ETrackedDeviceProperty prop = GetPropertyEnum( eEye, type );
3274 Объявляет — CVRPropertyHelpers propHelpers( m_pProperties );
3275 Объявляет — ETrackedPropertyError propError;
3276 Объявляет — PropertyTypeTag_t unTag;
3277 Объявляет — uint32_t unBytesNeeded = propHelpers.GetProperty( propHelpers.TrackedDeviceToPropertyContainer( k_unTrackedDeviceIndex_Hmd ), prop, pVerts, sizeof( HmdVector2_t )*unVertCount, &unTag, &propError );
3278 Если ( propError == TrackedProp_Success && unTag != k_unHiddenAreaPropertyTag )
3280   Записывает в propError значение TrackedProp_WrongDataType
3281   Записывает в unBytesNeeded значение 0
3284 Если ( peError )
3286   Записывает в *peError значение propError
3289 Возвращает unBytesNeeded / sizeof( HmdVector2_t )
```

<a id="sym-256966"></a>

## vr::IVRWatchdogHost::WatchdogWakeUp

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3303 · prototype

```
void vr::IVRWatchdogHost::WatchdogWakeUp()
```

Явное объявление · строки 3303–3303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256967"></a>

## vr::IVRVirtualDisplay::Present

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3331 · prototype

```
void vr::IVRVirtualDisplay::Present(const PresentInfo_t * pPresentInfo,uint32_t unPresentInfoSize)
```

Явное объявление · строки 3331–3331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256968"></a>

## vr::IVRVirtualDisplay::WaitForPresent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3334 · prototype

```
void vr::IVRVirtualDisplay::WaitForPresent()
```

Явное объявление · строки 3334–3334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256969"></a>

## vr::IVRVirtualDisplay::GetTimeSinceLastVsync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3337 · prototype

```
bool vr::IVRVirtualDisplay::GetTimeSinceLastVsync(float * pfSecondsSinceLastVsync,uint64_t * pulFrameCounter)
```

Явное объявление · строки 3337–3337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256970"></a>

## vr::IVRResources::LoadSharedResource

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3358 · prototype

```
uint32_t vr::IVRResources::LoadSharedResource(const char * pchResourceName,char * pchBuffer,uint32_t unBufferLen)
```

Явное объявление · строки 3358–3358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256971"></a>

## vr::IVRResources::GetResourceFullPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3363 · prototype

```
uint32_t vr::IVRResources::GetResourceFullPath(const char * pchResourceName,const char * pchResourceTypeDirectory,VR_OUT_STRING ()char * pchPathBuffer,uint32_t unBufferLen)
```

Явное объявление · строки 3363–3363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256972"></a>

## vr::IVRIOBuffer::Open

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3402 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Open(const char * pchPath,vr::EIOBufferMode mode,uint32_t unElementSize,uint32_t unElements,vr::IOBufferHandle_t * pulBuffer)
```

Явное объявление · строки 3402–3402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256973"></a>

## vr::IVRIOBuffer::Close

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3405 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Close(vr::IOBufferHandle_t ulBuffer)
```

Явное объявление · строки 3405–3405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256974"></a>

## vr::IVRIOBuffer::Read

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3408 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Read(vr::IOBufferHandle_t ulBuffer,void * pDst,uint32_t unBytes,uint32_t * punRead)
```

Явное объявление · строки 3408–3408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256975"></a>

## vr::IVRIOBuffer::Write

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3411 · prototype

```
vr::EIOBufferError vr::IVRIOBuffer::Write(vr::IOBufferHandle_t ulBuffer,void * pSrc,uint32_t unBytes)
```

Явное объявление · строки 3411–3411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256976"></a>

## vr::IVRIOBuffer::PropertyContainer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3414 · prototype

```
vr::PropertyContainerHandle_t vr::IVRIOBuffer::PropertyContainer(vr::IOBufferHandle_t ulBuffer)
```

Явное объявление · строки 3414–3414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256977"></a>

## vr::IVRIOBuffer::HasReaders

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3417 · prototype

```
bool vr::IVRIOBuffer::HasReaders(vr::IOBufferHandle_t ulBuffer)
```

Явное объявление · строки 3417–3417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256978"></a>

## vr::IVRDriverManager::GetDriverCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3430 · prototype

```
uint32_t vr::IVRDriverManager::GetDriverCount() const
```

Явное объявление · строки 3430–3430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256979"></a>

## vr::IVRDriverManager::GetDriverName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3433 · prototype

```
uint32_t vr::IVRDriverManager::GetDriverName(vr::DriverId_t nDriver,VR_OUT_STRING ()char * pchValue,uint32_t unBufferSize)
```

Явное объявление · строки 3433–3433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256980"></a>

## vr::IVRDriverManager::GetDriverHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3435 · prototype

```
DriverHandle_t vr::IVRDriverManager::GetDriverHandle(const char * pchDriverName)
```

Явное объявление · строки 3435–3435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256981"></a>

## vr::IVRDriverManager::IsEnabled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3437 · prototype

```
bool vr::IVRDriverManager::IsEnabled(vr::DriverId_t nDriver) const
```

Явное объявление · строки 3437–3437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256982"></a>

## vr::IVRDriverSpatialAnchors::UpdateSpatialAnchorPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3501 · prototype

```
EVRSpatialAnchorError vr::IVRDriverSpatialAnchors::UpdateSpatialAnchorPose(SpatialAnchorHandle_t unHandle,const SpatialAnchorDriverPose_t * pPose)
```

Явное объявление · строки 3501–3501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256983"></a>

## vr::IVRDriverSpatialAnchors::SetSpatialAnchorPoseError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3507 · prototype

```
EVRSpatialAnchorError vr::IVRDriverSpatialAnchors::SetSpatialAnchorPoseError(SpatialAnchorHandle_t unHandle,EVRSpatialAnchorError eError,double fValidDuration)
```

Явное объявление · строки 3507–3507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256984"></a>

## vr::IVRDriverSpatialAnchors::UpdateSpatialAnchorDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3518 · prototype

```
EVRSpatialAnchorError vr::IVRDriverSpatialAnchors::UpdateSpatialAnchorDescriptor(SpatialAnchorHandle_t unHandle,const char * pchDescriptor)
```

Явное объявление · строки 3518–3518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256985"></a>

## vr::IVRDriverSpatialAnchors::GetSpatialAnchorPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3521 · prototype

```
EVRSpatialAnchorError vr::IVRDriverSpatialAnchors::GetSpatialAnchorPose(SpatialAnchorHandle_t unHandle,SpatialAnchorDriverPose_t * pDriverPoseOut)
```

Явное объявление · строки 3521–3521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256986"></a>

## vr::IVRDriverSpatialAnchors::GetSpatialAnchorDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3530 · prototype

```
EVRSpatialAnchorError vr::IVRDriverSpatialAnchors::GetSpatialAnchorDescriptor(SpatialAnchorHandle_t unHandle,VR_OUT_STRING ()char * pchDescriptorOut,uint32_t * punDescriptorBufferLenInOut,bool bDecorated)
```

Явное объявление · строки 3530–3530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-256987"></a>

## vr::VRDriverContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3559 · function

```
IVRDriverContext * & vr::VRDriverContext()
```

Границы Ctags · строки 3559–3563

```
3561 Объявляет — static IVRDriverContext *pHost;
3562 Возвращает pHost
```

<a id="sym-256988"></a>

## vr::COpenVRDriverContext::COpenVRDriverContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3568 · function

```
vr::COpenVRDriverContext::COpenVRDriverContext()
```

AST · строки 3568–3568

```
3568 Инициализирует — : m_propertyHelpers(nullptr), m_hiddenAreaHelpers(nullptr)
3568 Вызывает Clear()
```

<a id="sym-256989"></a>

## vr::COpenVRDriverContext::Clear

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3569 · prototype

```
void vr::COpenVRDriverContext::Clear()
```

[Разбор связанной реализации](symbols-0258.md#sym-257022)

<a id="sym-256990"></a>

## vr::COpenVRDriverContext::InitServer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3571 · prototype

```
EVRInitError vr::COpenVRDriverContext::InitServer()
```

[Разбор связанной реализации](symbols-0258.md#sym-257023)

<a id="sym-256991"></a>

## vr::COpenVRDriverContext::InitWatchdog

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3572 · prototype

```
EVRInitError vr::COpenVRDriverContext::InitWatchdog()
```

[Разбор связанной реализации](symbols-0258.md#sym-257024)

<a id="sym-256992"></a>

## vr::COpenVRDriverContext::InitCompositor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3573 · prototype

```
EVRInitError vr::COpenVRDriverContext::InitCompositor()
```

[Разбор связанной реализации](symbols-0258.md#sym-257025)

<a id="sym-256993"></a>

## vr::COpenVRDriverContext::VRSettings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3575 · function

```
IVRSettings * vr::COpenVRDriverContext::VRSettings()
```

AST · строки 3575–3583

```
3577 Если ( m_pVRSettings == nullptr )
3579   Объявляет — EVRInitError eError;
3580   Записывает в m_pVRSettings значение (IVRSettings *)VRDriverContext()->GetGenericInterface( IVRSettings_Version, &eError )
3582 Возвращает m_pVRSettings
```

<a id="sym-256994"></a>

## vr::COpenVRDriverContext::VRPropertiesRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3585 · function

```
IVRProperties * vr::COpenVRDriverContext::VRPropertiesRaw()
```

AST · строки 3585–3595

```
3587 Если ( m_pVRProperties == nullptr )
3589   Объявляет — EVRInitError eError;
3590   Записывает в m_pVRProperties значение (IVRProperties *)VRDriverContext()->GetGenericInterface( IVRProperties_Version, &eError )
3591   Записывает в m_propertyHelpers значение CVRPropertyHelpers( m_pVRProperties )
3592   Записывает в m_hiddenAreaHelpers значение CVRHiddenAreaHelpers( m_pVRProperties )
3594 Возвращает m_pVRProperties
```

<a id="sym-256995"></a>

## vr::COpenVRDriverContext::VRProperties

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3597 · function

```
CVRPropertyHelpers * vr::COpenVRDriverContext::VRProperties()
```

AST · строки 3597–3601

```
3599 Вызывает VRPropertiesRaw()
3600 Возвращает &m_propertyHelpers
```

<a id="sym-256996"></a>

## vr::COpenVRDriverContext::VRHiddenArea

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3603 · function

```
CVRHiddenAreaHelpers * vr::COpenVRDriverContext::VRHiddenArea()
```

AST · строки 3603–3607

```
3605 Вызывает VRPropertiesRaw()
3606 Возвращает &m_hiddenAreaHelpers
```

<a id="sym-256997"></a>

## vr::COpenVRDriverContext::VRServerDriverHost

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3609 · function

```
IVRServerDriverHost * vr::COpenVRDriverContext::VRServerDriverHost()
```

AST · строки 3609–3617

```
3611 Если ( m_pVRServerDriverHost == nullptr )
3613   Объявляет — EVRInitError eError;
3614   Записывает в m_pVRServerDriverHost значение (IVRServerDriverHost *)VRDriverContext()->GetGenericInterface( IVRServerDriverHost_Version, &eError )
3616 Возвращает m_pVRServerDriverHost
```

<a id="sym-256998"></a>

## vr::COpenVRDriverContext::VRWatchdogHost

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3619 · function

```
IVRWatchdogHost * vr::COpenVRDriverContext::VRWatchdogHost()
```

AST · строки 3619–3627

```
3621 Если ( m_pVRWatchdogHost == nullptr )
3623   Объявляет — EVRInitError eError;
3624   Записывает в m_pVRWatchdogHost значение (IVRWatchdogHost *)VRDriverContext()->GetGenericInterface( IVRWatchdogHost_Version, &eError )
3626 Возвращает m_pVRWatchdogHost
```

<a id="sym-256999"></a>

## vr::COpenVRDriverContext::VRCompositorDriverHost

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3629 · function

```
IVRCompositorDriverHost * vr::COpenVRDriverContext::VRCompositorDriverHost()
```

AST · строки 3629–3637

```
3631 Если ( m_pVRCompositorDriverHost == nullptr )
3633   Объявляет — EVRInitError eError;
3634   Записывает в m_pVRCompositorDriverHost значение ( IVRCompositorDriverHost * )VRDriverContext()->GetGenericInterface( IVRCompositorDriverHost_Version, &eError )
3636 Возвращает m_pVRCompositorDriverHost
```

<a id="sym-257000"></a>

## vr::COpenVRDriverContext::VRDriverLog

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3639 · function

```
IVRDriverLog * vr::COpenVRDriverContext::VRDriverLog()
```

AST · строки 3639–3647

```
3641 Если ( m_pVRDriverLog == nullptr )
3643   Объявляет — EVRInitError eError;
3644   Записывает в m_pVRDriverLog значение (IVRDriverLog *)VRDriverContext()->GetGenericInterface( IVRDriverLog_Version, &eError )
3646 Возвращает m_pVRDriverLog
```

