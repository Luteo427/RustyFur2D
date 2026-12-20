# Записи 81001–82000

[По модулям](README.md) · [Предыдущий том](symbols-0081.md) · [Следующий том](symbols-0083.md)

<a id="sym-81001"></a>

## UNearestNeighborModelInstance::GetOutputView

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 499 · function

```
TOptional<TArrayView<float>> UNearestNeighborModelInstance::GetOutputView() const
```

AST · строки 499–512

```
501 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
502 Вызывает check(NearestNeighborModel)
504 Объявляет — UConstNetworkPtr OptimizedNetwork = NearestNeighborModel->GetOptimizedNetwork();
505 Если (OptimizedNetwork.IsValid() && OptimizedNetworkInstance)
507   Объявляет — float* OutputData = OptimizedNetworkInstance->GetOutputs().GetData();
508   Объявляет — const int32 NumOutputs = OptimizedNetwork->GetNumOutputs();
509   Возвращает TArrayView<float>(OutputData, NumOutputs)
511 Возвращает TOptional<TArrayView<float>>()
```

<a id="sym-81002"></a>

## UNearestNeighborModelInstance::Eval

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 514 · function

```
TArray<float> UNearestNeighborModelInstance::Eval(const TArray<float> & InputData)
```

AST · строки 514–542

```
516 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
517 Вызывает check(NearestNeighborModel)
518 Объявляет — TArray<float> Empty;
519 Объявляет — TOptional<TArrayView<float>> OptionalInputView = GetInputView();
520 Если (!OptionalInputView.IsSet())
522   Возвращает Empty
524 Объявляет — TArrayView<float> InputView = OptionalInputView.GetValue();
525 Объявляет — const int32 NumNeuralNetInputs = InputView.Num();
527 Если (InputData.Num() != NumNeuralNetInputs)
529   Возвращает Empty
532 Цикл — for (int32 i = 0; i < NumNeuralNetInputs; ++i)
534   Записывает в InputView[i] значение InputData[i]
536 Вызывает NearestNeighborModel->ClipInputs(InputView)
538 Вызывает check(OptimizedNetworkInstance)
539 Вызывает OptimizedNetworkInstance->Run()
540 Объявляет — TArrayView<float> Outputs = OptimizedNetworkInstance->GetOutputs();
541 Возвращает TArray<float>(Outputs.GetData(), Outputs.Num())
```

<a id="sym-81003"></a>

## UE::NearestNeighborModel::Private::CreateFileDataAndClearLayers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::NearestNeighborModel::Private::CreateFileDataAndClearLayers(TArray<uint8> & OutFileData,TArray<TObjectPtr<UNearestNeighborNetworkLayer>> & Layers)
```

AST · строки 25–62

```
27 Объявляет — UE::NNE::RuntimeBasic::FModelBuilder Builder;
29 Объявляет — TArray<UE::NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<32>> LayerElements;
30 Вызывает LayerElements.Reserve(2 * Layers.Num())
32 Перебор — for (UNearestNeighborNetworkLayer* Layer : Layers)
34   Если (UNearestNeighborNetworkLayer_Gemm_Prelu* GemmPreluLayer = Cast<UNearestNeighborNetworkLayer_Gemm_Prelu>(Layer))
36     Вызывает LayerElements.Add(Builder.MakeLinear( GemmPreluLayer->NumInputs, GemmPreluLayer->NumOutputs, GemmPreluLayer->Parameters[0].Values, GemmPreluLayer->Parameters[1].Values))
42     Вызывает LayerElements.Add(Builder.MakePReLU(GemmPreluLayer->NumOutputs, Builder.MakeValuesConstant(GemmPreluLayer->NumOutputs, GemmPreluLayer->Parameters[2].Values[0])))
44   Иначе
44     Если (UNearestNeighborNetworkLayer_Gemm* GemmLayer = Cast<UNearestNeighborNetworkLayer_Gemm>(Layer))
46       Вызывает LayerElements.Add(Builder.MakeLinear( GemmLayer->NumInputs, GemmLayer->NumOutputs, GemmLayer->Parameters[0].Values, GemmLayer->Parameters[1].Values))
52     Иначе
54       Вызывает checkf(false, TEXT("Unknown Layer Type"))
58 Объявляет — uint32 InputSize, OutputSize;
59 Вызывает Builder.WriteFileDataAndReset(OutFileData, InputSize, OutputSize, Builder.MakeSequence(LayerElements))
61 Вызывает Layers.Empty()
```

<a id="sym-81004"></a>

## UNearestNeighborOptimizedNetwork::PostLoad

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 73 · function

```
void UNearestNeighborOptimizedNetwork::PostLoad()
```

AST · строки 73–118

```
75 Вызывает Super::PostLoad()
77 Если (Layers_DEPRECATED.Num() > 0)
80   Записывает в NumInputs значение Layers_DEPRECATED[0]->NumInputs
81   Записывает в NumOutputs значение Layers_DEPRECATED.Last()->NumOutputs
83   Объявляет — TArray<uint8> FileData;
84   Вызывает UE::NearestNeighborModel::Private::CreateFileDataAndClearLayers(FileData, Layers_DEPRECATED)
86   Если (!ModelData)
88     Записывает в ModelData значение NewObject<UNNEModelData>(this)
91   Вызывает ModelData->Init(TEXT("ubnne"), FileData)
95   Вызывает FileData.Empty()
100 Вызывает ensureMsgf(FModuleManager::Get().LoadModule(RuntimeModuleName), TEXT("Unable to load runtime module."))
102 Объявляет — TWeakInterfacePtr<INNERuntimeCPU> RuntimeCPU = UE::NNE::GetRuntime<INNERuntimeCPU>(RuntimeName);
104 Если (ensureMsgf(RuntimeCPU.IsValid(), TEXT("Could not find requested NNE Runtime")))
106   Если (ModelData)
108     Записывает в Model значение RuntimeCPU->CreateModelCPU(ModelData)
115 Ветка препроцессора — #if !WITH_EDITOR
116   Вызывает ModelData->ClearFileDataAndFileType()
```

<a id="sym-81005"></a>

## UNearestNeighborOptimizedNetwork::Empty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 122 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UNearestNeighborOptimizedNetwork::Empty()
```

AST · строки 122–130

```
124 Если (ModelData)
126   Вызывает ModelData->ConditionalBeginDestroy()
127   Записывает в ModelData значение nullptr
128   Вызывает Model.Reset()
```

<a id="sym-81006"></a>

## UNearestNeighborOptimizedNetwork::IsEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 132 · function

```
bool UNearestNeighborOptimizedNetwork::IsEmpty() const
```

Результат определяет оператор == для левого операнда Model и правого операнда nullptr.

AST · строки 132–135

```
134 Возвращает Model == nullptr
```

<a id="sym-81007"></a>

## UNearestNeighborOptimizedNetwork::Load

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 137 · function

```
bool UNearestNeighborOptimizedNetwork::Load(const FString & Filename)
```

AST · строки 137–172

```
139 Вызывает Empty()
141 Объявляет — TArray<uint8> FileData;
142 Если (FFileHelper::LoadFileToArray(FileData, *Filename))
144   Если (!ModelData)
146     Записывает в ModelData значение NewObject<UNNEModelData>(this)
149   Вызывает ModelData->Init(TEXT("ubnne"), FileData)
152   Вызывает FileData.Empty()
154   Вызывает ensureMsgf(FModuleManager::Get().LoadModule(RuntimeModuleName), TEXT("Unable to load runtime module."))
156   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> RuntimeCPU = UE::NNE::GetRuntime<INNERuntimeCPU>(RuntimeName);
158   Если (ensureMsgf(RuntimeCPU.IsValid(), TEXT("Could not find requested NNE Runtime")))
160     Если (ModelData)
162       Записывает в Model значение RuntimeCPU->CreateModelCPU(ModelData)
166 Иначе
168   Возвращает false
171 Возвращает true
```

<a id="sym-81008"></a>

## UNearestNeighborOptimizedNetwork::GetNumInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 174 · function

```
int32 UNearestNeighborOptimizedNetwork::GetNumInputs() const
```

AST · строки 174–177

```
176 Возвращает NumInputs
```

<a id="sym-81009"></a>

## UNearestNeighborOptimizedNetwork::GetNumOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 179 · function

```
int32 UNearestNeighborOptimizedNetwork::GetNumOutputs() const
```

AST · строки 179–182

```
181 Возвращает NumOutputs
```

<a id="sym-81010"></a>

## UNearestNeighborOptimizedNetwork::SetNumInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 184 · function

```
void UNearestNeighborOptimizedNetwork::SetNumInputs(int32 InNumInputs)
```

Выполняет присваивание NumInputs из InNumInputs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в NumInputs значение InNumInputs
```

<a id="sym-81011"></a>

## UNearestNeighborOptimizedNetwork::SetNumOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 189 · function

```
void UNearestNeighborOptimizedNetwork::SetNumOutputs(int32 InNumOutputs)
```

Выполняет присваивание NumOutputs из InNumOutputs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в NumOutputs значение InNumOutputs
```

<a id="sym-81012"></a>

## UNearestNeighborOptimizedNetwork::CreateInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 194 · function

```
UNearestNeighborOptimizedNetworkInstance * UNearestNeighborOptimizedNetwork::CreateInstance(UObject * Parent) const
```

AST · строки 194–199

```
196 Объявляет — UNearestNeighborOptimizedNetworkInstance* Instance = NewObject<UNearestNeighborOptimizedNetworkInstance>(Parent);
197 Вызывает Instance->Init(this)
198 Возвращает Instance
```

<a id="sym-81013"></a>

## UNearestNeighborOptimizedNetwork::GetModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 201 · function

```
UE::NNE::IModelCPU * UNearestNeighborOptimizedNetwork::GetModel() const
```

Возвращает результат Model.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает Model.Get()
```

<a id="sym-81014"></a>

## UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 210 · prototype

```
UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81015"></a>

## UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 211 · function

```
UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 211–211

```
211 Инициализирует — : Super(ObjectInitializer)
211 Пустое тело функции.
```

<a id="sym-81016"></a>

## UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 212 · function

```
UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance(FVTableHelper & Helper)
```

AST · строки 212–212

```
212 Инициализирует — : Super(Helper)
212 Пустое тело функции.
```

<a id="sym-81017"></a>

## UNearestNeighborOptimizedNetworkInstance::~UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 213 · prototype

```
UNearestNeighborOptimizedNetworkInstance::~UNearestNeighborOptimizedNetworkInstance()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81018"></a>

## UNearestNeighborOptimizedNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 215 · function

```
TArrayView<float> UNearestNeighborOptimizedNetworkInstance::GetInputs()
```

AST · строки 215–218

```
217 Возвращает TArrayView<float>(Inputs.GetData(), Inputs.Num())
```

<a id="sym-81019"></a>

## UNearestNeighborOptimizedNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 220 · function

```
TArrayView<const float> UNearestNeighborOptimizedNetworkInstance::GetInputs() const
```

AST · строки 220–223

```
222 Возвращает TArrayView<const float>(Inputs.GetData(), Inputs.Num())
```

<a id="sym-81020"></a>

## UNearestNeighborOptimizedNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 225 · function

```
TArrayView<float> UNearestNeighborOptimizedNetworkInstance::GetOutputs()
```

AST · строки 225–228

```
227 Возвращает TArrayView<float>(Outputs.GetData(), Outputs.Num())
```

<a id="sym-81021"></a>

## UNearestNeighborOptimizedNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 230 · function

```
TArrayView<const float> UNearestNeighborOptimizedNetworkInstance::GetOutputs() const
```

AST · строки 230–233

```
232 Возвращает TArrayView<const float>(Outputs.GetData(), Outputs.Num())
```

<a id="sym-81022"></a>

## UNearestNeighborOptimizedNetworkInstance::GetNeuralNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 235 · function

```
const UNearestNeighborOptimizedNetwork * UNearestNeighborOptimizedNetworkInstance::GetNeuralNetwork() const
```

Возвращает результат Network.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает Network.Get()
```

<a id="sym-81023"></a>

## UNearestNeighborOptimizedNetworkInstance::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 240 · function

```
void UNearestNeighborOptimizedNetworkInstance::Init(const UNearestNeighborOptimizedNetwork * InNeuralNetwork)
```

AST · строки 240–251

```
242 Записывает в Network значение InNeuralNetwork
243 Вызывает Inputs.SetNumZeroed(Network->GetNumInputs())
244 Вызывает Outputs.SetNumZeroed(Network->GetNumOutputs())
246 Если (Network->GetModel())
248   Записывает в Instance значение Network->GetModel()->CreateModelInstanceCPU()
249   Вызывает Instance->SetInputTensorShapes({ UE::NNE::FTensorShape::Make({ 1, (uint32)Inputs.Num() }) })
```

<a id="sym-81024"></a>

## UNearestNeighborOptimizedNetworkInstance::Run

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.cpp, строка 253 · function

```
void UNearestNeighborOptimizedNetworkInstance::Run()
```

AST · строки 253–263

```
255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNearestNeighborOptimizedNetwork::Run)
257 Если (Instance)
259   Вызывает Instance->RunSync( { { (void*)Inputs.GetData(), Inputs.Num() * sizeof(float) } }, { { (void*)Outputs.GetData(), Outputs.Num() * sizeof(float) } })
```

<a id="sym-81025"></a>

## UNearestNeighborOptimizedNetwork::PostLoad

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 79 · prototype

```
void UNearestNeighborOptimizedNetwork::PostLoad()
```

[Разбор связанной реализации](symbols-0082.md#sym-81004)

<a id="sym-81026"></a>

## UNearestNeighborOptimizedNetwork::Empty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 83 · prototype

```
void UNearestNeighborOptimizedNetwork::Empty()
```

[Разбор связанной реализации](symbols-0082.md#sym-81005)

Комментарий исходника

```
Clear the network, getting rid of all layers.
```

<a id="sym-81027"></a>

## UNearestNeighborOptimizedNetwork::IsEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 91 · prototype

```
bool UNearestNeighborOptimizedNetwork::IsEmpty() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81006)

Комментарий исходника

```
Check if the network is empty or not.
If it is empty, it means it hasn't been loaded, and cannot do anything.
Empty means it has no inputs, outputs or weights.
@return Returns true if empty, otherwise false is returned.
```

<a id="sym-81028"></a>

## UNearestNeighborOptimizedNetwork::Load

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 99 · prototype

```
bool UNearestNeighborOptimizedNetwork::Load(const FString & Filename)
```

[Разбор связанной реализации](symbols-0082.md#sym-81007)

Комментарий исходника

```
Load the network from a file on disk.
When loading fails, the network will be emptied.
@param Filename The file path to load from.
@return Returns true when successfully loaded this model, otherwise false is returned.
```

<a id="sym-81029"></a>

## UNearestNeighborOptimizedNetwork::CreateInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 105 · prototype

```
UNearestNeighborOptimizedNetworkInstance * UNearestNeighborOptimizedNetwork::CreateInstance(UObject * Parent=nullptr) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81012)

Комментарий исходника

```
Create an instance of this neural network.
@return A pointer to the neural network instance.
```

<a id="sym-81030"></a>

## UNearestNeighborOptimizedNetwork::GetNumInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 112 · prototype

```
int32 UNearestNeighborOptimizedNetwork::GetNumInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81008)

Комментарий исходника

```
Get the number of inputs, which is the number of floats the network takes as input.
@result The number of input floats to the network.
```

<a id="sym-81031"></a>

## UNearestNeighborOptimizedNetwork::GetNumOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 118 · prototype

```
int32 UNearestNeighborOptimizedNetwork::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81009)

Комментарий исходника

```
Get the number of outputs, which is the number of floats the network will output.
@return The number of floats that the network outputs.
```

<a id="sym-81032"></a>

## UNearestNeighborOptimizedNetwork::SetNumInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 124 · prototype

```
void UNearestNeighborOptimizedNetwork::SetNumInputs(int32 InNumInputs)
```

[Разбор связанной реализации](symbols-0082.md#sym-81010)

Комментарий исходника

```
Sets the number of inputs, which is the number of floats the network takes as input.
@param InNumInputs The number of input floats to the network.
```

<a id="sym-81033"></a>

## UNearestNeighborOptimizedNetwork::SetNumOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 130 · prototype

```
void UNearestNeighborOptimizedNetwork::SetNumOutputs(int32 InNumOutputs)
```

[Разбор связанной реализации](symbols-0082.md#sym-81011)

Комментарий исходника

```
Sets the number of outputs, which is the number of floats the network will output.
@param InNumOutputs The number of floats that the network outputs.
```

<a id="sym-81034"></a>

## UNearestNeighborOptimizedNetwork::GetModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 136 · prototype

```
UE::NNE::IModelCPU * UNearestNeighborOptimizedNetwork::GetModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81013)

Комментарий исходника

```
Get the Model.
@return A pointer to the Model.
```

<a id="sym-81035"></a>

## UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 183 · prototype

```
UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81014)

Комментарий исходника

```
These are required because of the use of TUniquePtr
```

<a id="sym-81036"></a>

## UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 184 · prototype

```
UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0082.md#sym-81015)

<a id="sym-81037"></a>

## UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 185 · prototype

```
UNearestNeighborOptimizedNetworkInstance::UNearestNeighborOptimizedNetworkInstance(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0082.md#sym-81016)

<a id="sym-81038"></a>

## UNearestNeighborOptimizedNetworkInstance::~UNearestNeighborOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 186 · prototype

```
UNearestNeighborOptimizedNetworkInstance::~UNearestNeighborOptimizedNetworkInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81017)

<a id="sym-81039"></a>

## UNearestNeighborOptimizedNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 192 · prototype

```
TArrayView<float> UNearestNeighborOptimizedNetworkInstance::GetInputs()
```

[Разбор связанной реализации](symbols-0082.md#sym-81018)

Комментарий исходника

```
Get the network input buffer.
@return The array view of floats that represents the network inputs.
```

<a id="sym-81040"></a>

## UNearestNeighborOptimizedNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 193 · prototype

```
TArrayView<const float> UNearestNeighborOptimizedNetworkInstance::GetInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81019)

<a id="sym-81041"></a>

## UNearestNeighborOptimizedNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 199 · prototype

```
TArrayView<float> UNearestNeighborOptimizedNetworkInstance::GetOutputs()
```

[Разбор связанной реализации](symbols-0082.md#sym-81020)

Комментарий исходника

```
Get the network output buffer.
@return The array view of floats that represents the network outputs.
```

<a id="sym-81042"></a>

## UNearestNeighborOptimizedNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 200 · prototype

```
TArrayView<const float> UNearestNeighborOptimizedNetworkInstance::GetOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81021)

<a id="sym-81043"></a>

## UNearestNeighborOptimizedNetworkInstance::GetNeuralNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 206 · prototype

```
const UNearestNeighborOptimizedNetwork * UNearestNeighborOptimizedNetworkInstance::GetNeuralNetwork() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81022)

Комментарий исходника

```
Get the neural network this is an instance of.
@return A reference to the neural network.
```

<a id="sym-81044"></a>

## UNearestNeighborOptimizedNetworkInstance::Run

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 213 · prototype

```
void UNearestNeighborOptimizedNetworkInstance::Run()
```

[Разбор связанной реализации](symbols-0082.md#sym-81024)

Комментарий исходника

```
Run the neural network, performing inference.
This will update the values in the output buffer that you can get with the GetOutputs method.
This also assumes you have set all the right input values already.
```

<a id="sym-81045"></a>

## UNearestNeighborOptimizedNetworkInstance::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetwork.h, строка 222 · prototype

```
void UNearestNeighborOptimizedNetworkInstance::Init(const UNearestNeighborOptimizedNetwork * InNeuralNetwork)
```

[Разбор связанной реализации](symbols-0082.md#sym-81023)

Комментарий исходника

```
Initialize this instance using a given network object.
This is automatically called by the UNearestNeighborOptimizedNetwork::CreateInstance() method.
@param InNeuralNetwork The network that this is an instance of.
```

<a id="sym-81046"></a>

## UNearestNeighborOptimizedNetworkLoader::SetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetworkLoader.cpp, строка 9 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UNearestNeighborOptimizedNetworkLoader::SetOptimizedNetwork(UNearestNeighborOptimizedNetwork * InNetwork)
```

Выполняет присваивание Network из InNetwork. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в Network значение InNetwork
```

<a id="sym-81047"></a>

## UNearestNeighborOptimizedNetworkLoader::GetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborOptimizedNetworkLoader.cpp, строка 14 · function

```
UNearestNeighborOptimizedNetwork * UNearestNeighborOptimizedNetworkLoader::GetOptimizedNetwork() const
```

AST · строки 14–17

```
16 Возвращает Network
```

<a id="sym-81048"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetDisplayName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 18 · function

```
FString UOptimusSkeletonWithQuatsDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "SkeletonWithQuats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("SkeletonWithQuats")
```

<a id="sym-81049"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 23 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSkeletonWithQuatsDataInterface::GetPinDefinitions() const
```

AST · строки 23–32

```
25 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
26 Вызывает Defs.Add({"NumBones", "ReadNumBones", Optimus::DomainName::Vertex, "ReadNumVertices"})
27 Вызывает Defs.Add({"BoneMatrix", "ReadBoneMatrix", {{Optimus::DomainName::Vertex, "ReadNumVertices"}, {Optimus::DomainName::Bone, "ReadNumBones"}}})
28 Вызывает Defs.Add({"BoneWeight", "ReadBoneWeight", {{Optimus::DomainName::Vertex, "ReadNumVertices"}, {Optimus::DomainName::Bone, "ReadNumBones"}}})
29 Вызывает Defs.Add({"WeightedBoneMatrix", "ReadWeightedBoneMatrix", Optimus::DomainName::Vertex, "ReadNumVertices" })
30 Вызывает Defs.Add({"WeightedBoneQuat", "ReadWeightedBoneQuat", Optimus::DomainName::Vertex, "ReadNumVertices" })
31 Возвращает Defs
```

<a id="sym-81050"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 35 · function

```
TSubclassOf<UActorComponent> UOptimusSkeletonWithQuatsDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-81051"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 41 · function

```
void UOptimusSkeletonWithQuatsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 41–73

```
43 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
47 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumBones")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
52 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoneMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
58 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoneWeight")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
64 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWeightedBoneMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
69 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWeightedBoneQuat")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-81052"></a>

## SHADER_PARAMETER

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 76 · function

```
FSkeletonWithQuatsDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 76–89

```
88 Вызывает InOutBuilder.AddNestedStruct<FSkeletonWithQuatsDataInterfaceParameters>(UID)
```

<a id="sym-81053"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetPermutations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 91 · function

```
void UOptimusSkeletonWithQuatsDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 91–99

```
95 Вызывает OutPermutationVector.AddPermutation(TEXT("ENABLE_DEFORMER_BONES"), 2)
96 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"), 2)
97 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_INDEX_UINT16"), 2)
98 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"), 2)
```

<a id="sym-81054"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 103 · function

```
TCHAR const * UOptimusSkeletonWithQuatsDataInterface::GetShaderVirtualPath() const
```

AST · строки 103–106

```
105 Возвращает TemplateFilePath
```

<a id="sym-81055"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 108 · function

```
void UOptimusSkeletonWithQuatsDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 108–111

```
110 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-81056"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetHLSL

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 113 · function

```
void UOptimusSkeletonWithQuatsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 113–123

```
115 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
120 Объявляет — FString TemplateFile;
121 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
122 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-81057"></a>

## UOptimusSkeletonWithQuatsDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 125 · function

```
UComputeDataProvider * UOptimusSkeletonWithQuatsDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 125–130

```
127 Объявляет — UOptimusSkeletonWithQuatsDataProvider* Provider = NewObject<UOptimusSkeletonWithQuatsDataProvider>();
128 Записывает в Provider->SkinnedMesh значение Cast<USkinnedMeshComponent>(InBinding)
129 Возвращает Provider
```

<a id="sym-81058"></a>

## UOptimusSkeletonWithQuatsDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 133 · function

```
FComputeDataProviderRenderProxy * UOptimusSkeletonWithQuatsDataProvider::GetRenderProxy()
```

AST · строки 133–136

```
135 Возвращает new FOptimusSkeletonWithQuatsDataProviderProxy(SkinnedMesh)
```

<a id="sym-81059"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::FOptimusSkeletonWithQuatsDataProviderProxy

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 138 · function

```
FOptimusSkeletonWithQuatsDataProviderProxy::FOptimusSkeletonWithQuatsDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

AST · строки 138–146

```
140 Если (SkinnedMeshComponent && SkinnedMeshComponent->IsRegistered())
142   Записывает в SceneInterface значение SkinnedMeshComponent->GetScene()
143   Записывает в ComponentId значение SkinnedMeshComponent->GetPrimitiveSceneId()
145 Записывает в BoneRevisionNumber значение SkinnedMeshComponent != nullptr ? SkinnedMeshComponent->GetBoneTransformRevisionNumber() : 0
```

<a id="sym-81060"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 148 · function

```
bool FOptimusSkeletonWithQuatsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 148–166

```
150 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
152   Возвращает false
155 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
156 Если (!SkeletalMeshObject)
158   Возвращает false
160 Если (SkeletalMeshObject->GetSkeletalMeshRenderData().LODRenderData[SkeletalMeshObject->GetLOD()].RenderSections.Num() != InValidationData.NumInvocations)
162   Возвращает false
165 Возвращает true
```

<a id="sym-81061"></a>

## FSkeletonWithQuatsDataInterfacePermutationIds::FSkeletonWithQuatsDataInterfacePermutationIds

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 175 · function

```
FSkeletonWithQuatsDataInterfacePermutationIds::FSkeletonWithQuatsDataInterfacePermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 175–197

```
178 Объявляет — static FString Name(TEXT("ENABLE_DEFORMER_BONES"));
179 Объявляет — static uint32 Hash = GetTypeHash(Name);
180 Записывает в EnableDeformerBones значение PermutationVector.GetPermutationBits(Name, Hash, 1)
183 Объявляет — static FString Name(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"));
184 Объявляет — static uint32 Hash = GetTypeHash(Name);
185 Записывает в UnlimitedBoneInfluence значение PermutationVector.GetPermutationBits(Name, Hash, 1)
188 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_INDEX_UINT16"));
189 Объявляет — static uint32 Hash = GetTypeHash(Name);
190 Записывает в BoneIndexUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
193 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"));
194 Объявляет — static uint32 Hash = GetTypeHash(Name);
195 Записывает в BoneWeightsUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-81062"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::GatherPermutations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 200 · function

```
void FOptimusSkeletonWithQuatsDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 200–229

```
202 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
203 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
204 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
205 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
207 Объявляет — FSkeletonWithQuatsDataInterfacePermutationIds PermutationIds(InOutPermutationData.PermutationVector);
208 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InOutPermutationData.NumInvocations; ++InvocationIndex)
210   Объявляет — FSkelMeshRenderSection const& RenderSection = LodRenderData->RenderSections[InvocationIndex];
212   Объявляет — const bool bPreviousFrame = false;
213   Объявляет — FRHIShaderResourceView* BoneBufferSRV = FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(SkeletalMeshObject, LodIndex, InvocationIndex, bPreviousFrame);
215   Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
216   Вызывает check(WeightBuffer != nullptr)
217   Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
218   Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
219   Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
220   Объявляет — const bool bValidBones = (BoneBufferSRV != nullptr) && (SkinWeightBufferSRV != nullptr) && (!bUnlimitedBoneInfluences || InputWeightLookupStreamSRV != nullptr);
221   Объявляет — const bool bUse16BitBoneIndex = WeightBuffer->Use16BitBoneIndex();
222   Объявляет — const bool bUse16BitBoneWeights = WeightBuffer->Use16BitBoneWeight();
224   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bValidBones ? PermutationIds.EnableDeformerBones : 0)
225   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUnlimitedBoneInfluences ? PermutationIds.UnlimitedBoneInfluence : 0)
226   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneIndex ? PermutationIds.BoneIndexUint16 : 0)
227   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneWeights ? PermutationIds.BoneWeightsUint16 : 0)
```

<a id="sym-81063"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 231 · function

```
void FOptimusSkeletonWithQuatsDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 231–278

```
233 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
234 Объявляет — TArray<FQuat4f> RefToLocalQuats;
235 Вызывает CacheRefToLocalQuats(RefToLocalQuats)
237 Если (RefToLocalQuats.IsEmpty())
239   Завершает вызов без значения
242 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
243 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
244 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
245 Объявляет — const int32 NumSections = LodRenderData->RenderSections.Num();
247 Объявляет — const bool bUnifiedBoneMap = SkeletalMeshRenderData.HasUnifiedBoneMap();
248 Объявляет — const int32 NumUniqueSections = bUnifiedBoneMap ? 1 : NumSections;
250 Вызывает PerSectionRefToLocalQuats.SetNum(NumUniqueSections)
251 Вызывает PerSectionRefToLocalQuatsSRVs.SetNum(NumUniqueSections)
252 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumUniqueSections; SectionIndex++)
254   Объявляет — TArray<FQuat4f> &SectionRefToLocalQuats = PerSectionRefToLocalQuats[SectionIndex];
255   Объявляет — FRDGBufferSRVRef &SectionRefToLocalQuatsSRV = PerSectionRefToLocalQuatsSRVs[SectionIndex];
256   Объявляет — const FSkelMeshRenderSection& Section = LodRenderData->RenderSections[SectionIndex];
257   Объявляет — const uint32 LocalNumBones = Section.BoneMap.Num();
259   Вызывает SectionRefToLocalQuats.SetNum(LocalNumBones)
260   Цикл — for (uint32 BoneIndex = 0; BoneIndex < LocalNumBones; BoneIndex++)
262     Объявляет — const FBoneIndexType RefToLocalIndex = Section.BoneMap[BoneIndex];
263     Вызывает check(RefToLocalQuats.IsValidIndex(RefToLocalIndex))
264     Записывает в SectionRefToLocalQuats[BoneIndex] значение RefToLocalQuats[RefToLocalIndex]
267   Если (LocalNumBones <= 0)
269     Записывает в SectionRefToLocalQuatsSRV значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(GWhiteVertexBufferWithRDG->Buffer), PF_A32B32G32R32F)
271   Иначе
273     Объявляет — FRDGBufferRef SectionRefToLocalQuatsBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(FQuat4f), LocalNumBones), TEXT("SectionRefToLocalQuats"));
274     Записывает в SectionRefToLocalQuatsSRV значение GraphBuilder.CreateSRV(SectionRefToLocalQuatsBuffer, PF_A32B32G32R32F)
275     Вызывает GraphBuilder.QueueBufferUpload(SectionRefToLocalQuatsBuffer, SectionRefToLocalQuats.GetData(), LocalNumBones * sizeof(FQuat4f))
```

<a id="sym-81064"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 280 · function

```
void FOptimusSkeletonWithQuatsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 280–314

```
282 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
283 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
284 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
285 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
286 Объявляет — const bool bUnifiedBoneMap = SkeletalMeshRenderData.HasUnifiedBoneMap();
288 Объявляет — FRHIShaderResourceView* NullSRVBinding = GWhiteVertexBufferWithSRV->ShaderResourceViewRHI.GetReference();
290 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
291 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
293   Объявляет — const int32 BoneBufferIndex = bUnifiedBoneMap ? 0 : InvocationIndex;
295   Объявляет — const bool bPreviousFrame = false;
296   Объявляет — FRHIShaderResourceView* BoneBufferSRV = FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(SkeletalMeshObject, LodIndex, InvocationIndex, bPreviousFrame);
298   Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
299   Вызывает check(WeightBuffer != nullptr)
300   Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
301   Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
302   Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
304   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
305   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
306   Записывает в Parameters.NumBoneInfluences значение WeightBuffer->GetMaxBoneInfluences()
307   Записывает в Parameters.InputWeightStride значение WeightBuffer->GetConstantInfluencesVertexStride()
308   Записывает в Parameters.InputWeightIndexSize значение WeightBuffer->GetBoneIndexByteSize() | (WeightBuffer->GetBoneWeightByteSize() << 8)
309   Записывает в Parameters.BoneMatrices значение BoneBufferSRV != nullptr ? BoneBufferSRV : NullSRVBinding
310   Записывает в Parameters.BoneQuats значение PerSectionRefToLocalQuatsSRVs.IsValidIndex(BoneBufferIndex) ? PerSectionRefToLocalQuatsSRVs[BoneBufferIndex] : nullptr
311   Записывает в Parameters.InputWeightStream значение SkinWeightBufferSRV != nullptr ? SkinWeightBufferSRV : NullSRVBinding
312   Записывает в Parameters.InputWeightLookupStream значение InputWeightLookupStreamSRV != nullptr ? InputWeightLookupStreamSRV : NullSRVBinding
```

<a id="sym-81065"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::CacheRefToLocalQuats

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.cpp, строка 316 · function

```
void FOptimusSkeletonWithQuatsDataProviderProxy::CacheRefToLocalQuats(TArray<FQuat4f> & OutRefToLocalQuats) const
```

AST · строки 316–337

```
318 Вызывает OutRefToLocalQuats.Reset()
320 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
321 Если (!SkeletalMeshObject || !SkeletalMeshObject->HaveValidDynamicData())
323   Завершает вызов без значения
326 Объявляет — TConstArrayView<FMatrix44f> RefToLocalMatrices = SkeletalMeshObject->GetReferenceToLocalMatrices();
327 Объявляет — const int32 NumQuats = RefToLocalMatrices.Num();
328 Вызывает OutRefToLocalQuats.SetNumUninitialized(NumQuats)
333 Цикл — for (int32 QuatIdx = 0; QuatIdx < NumQuats; ++QuatIdx)
335   Записывает в OutRefToLocalQuats[QuatIdx] значение RefToLocalMatrices[QuatIdx].GetMatrixWithoutScale().ToQuat()
```

<a id="sym-81066"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetDisplayName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 27 · prototype

```
UE_API FString UOptimusSkeletonWithQuatsDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81048)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-81067"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 28 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UOptimusSkeletonWithQuatsDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81049)

<a id="sym-81068"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 29 · prototype

```
UE_API TSubclassOf<UActorComponent> UOptimusSkeletonWithQuatsDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81050)

<a id="sym-81069"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetClassName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 33 · function

```
TCHAR const * UOptimusSkeletonWithQuatsDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "SkeletonWithQuats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("SkeletonWithQuats")
```

<a id="sym-81070"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 34 · prototype

```
UE_API void UOptimusSkeletonWithQuatsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81051)

<a id="sym-81071"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 35 · prototype

```
UE_API void UOptimusSkeletonWithQuatsDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-81072"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetPermutations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 36 · prototype

```
UE_API void UOptimusSkeletonWithQuatsDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81053)

<a id="sym-81073"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 37 · prototype

```
UE_API TCHAR const * UOptimusSkeletonWithQuatsDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81054)

<a id="sym-81074"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 38 · prototype

```
UE_API void UOptimusSkeletonWithQuatsDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81055)

<a id="sym-81075"></a>

## UOptimusSkeletonWithQuatsDataInterface::GetHLSL

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 39 · prototype

```
UE_API void UOptimusSkeletonWithQuatsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81056)

<a id="sym-81076"></a>

## UOptimusSkeletonWithQuatsDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 40 · prototype

```
UE_API UComputeDataProvider * UOptimusSkeletonWithQuatsDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81057)

<a id="sym-81077"></a>

## UOptimusSkeletonWithQuatsDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 58 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSkeletonWithQuatsDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0082.md#sym-81058)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-81078"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::FOptimusSkeletonWithQuatsDataProviderProxy

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 65 · prototype

```
FOptimusSkeletonWithQuatsDataProviderProxy::FOptimusSkeletonWithQuatsDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-0082.md#sym-81059)

<a id="sym-81079"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 68 · prototype

```
bool FOptimusSkeletonWithQuatsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81060)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-81080"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::GatherPermutations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 69 · prototype

```
void FOptimusSkeletonWithQuatsDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81062)

<a id="sym-81081"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 70 · prototype

```
void FOptimusSkeletonWithQuatsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0082.md#sym-81064)

<a id="sym-81082"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 71 · prototype

```
void FOptimusSkeletonWithQuatsDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0082.md#sym-81063)

<a id="sym-81083"></a>

## FOptimusSkeletonWithQuatsDataProviderProxy::CacheRefToLocalQuats

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/OptimusDataInterfaceSkeletonWithQuats.h, строка 76 · prototype

```
void FOptimusSkeletonWithQuatsDataProviderProxy::CacheRefToLocalQuats(TArray<FQuat4f> & OutRefToLocalQuats) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81065)

<a id="sym-81084"></a>

## UNearestNeighborModelSection::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 104 · prototype

```
UNearestNeighborModelSection::DECLARE_MULTICAST_DELEGATE_TwoParams(FPropertyChangedDelegate,FPropertyChangedEvent &,UNearestNeighborModelSection &)
```

Явное объявление · строки 104–104

```
Объявляет многоадресный делегат. Аргументы объявления — (FPropertyChangedDelegate,FPropertyChangedEvent &,UNearestNeighborModelSection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-81085"></a>

## UNearestNeighborModelSection::GetNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 108 · prototype

```
UE_API int32 UNearestNeighborModelSection::GetNumBasis() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80854)

<a id="sym-81086"></a>

## UNearestNeighborModelSection::GetNumVertices

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 110 · prototype

```
UE_API int32 UNearestNeighborModelSection::GetNumVertices() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80855)

<a id="sym-81087"></a>

## UNearestNeighborModelSection::GetRuntimeNumNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 111 · prototype

```
UE_API int32 UNearestNeighborModelSection::GetRuntimeNumNeighbors() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80856)

<a id="sym-81088"></a>

## UNearestNeighborModelSection::IsReadyForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 113 · prototype

```
UE_API bool UNearestNeighborModelSection::IsReadyForTraining() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80858)

<a id="sym-81089"></a>

## UNearestNeighborModelSection::IsReadyForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 114 · prototype

```
UE_API bool UNearestNeighborModelSection::IsReadyForInference() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80859)

<a id="sym-81090"></a>

## UNearestNeighborModelSection::GetNeighborCoeffs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 116 · prototype

```
UE_API const TArray<float> & UNearestNeighborModelSection::GetNeighborCoeffs() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80857)

<a id="sym-81091"></a>

## UNearestNeighborModelSection::PostEditChangeProperty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 119 · prototype

```
UE_API void UNearestNeighborModelSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0081.md#sym-80872)

<a id="sym-81092"></a>

## UNearestNeighborModelSection::SetNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 121 · prototype

```
UE_API void UNearestNeighborModelSection::SetNumBasis(const int32 InNumBasis)
```

[Разбор связанной реализации](symbols-0081.md#sym-80873)

<a id="sym-81093"></a>

## UNearestNeighborModelSection::GetAssetNumNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 124 · prototype

```
UE_API int32 UNearestNeighborModelSection::GetAssetNumNeighbors() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80839)

<a id="sym-81094"></a>

## UNearestNeighborModelSection::GetNeighborPoses

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 126 · prototype

```
UE_API const UAnimSequence * UNearestNeighborModelSection::GetNeighborPoses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-81095"></a>

## UNearestNeighborModelSection::GetNeighborMeshes

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 127 · prototype

```
UE_API const UGeometryCache * UNearestNeighborModelSection::GetNeighborMeshes() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80836)

<a id="sym-81096"></a>

## UNearestNeighborModelSection::GetMutableNeighborPoses

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 129 · prototype

```
UE_API UAnimSequence * UNearestNeighborModelSection::GetMutableNeighborPoses() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80835)

Комментарий исходника

```
Avoid mutable getters. Changing NeighborPoses or NeighborMeshes may cause unexpected errors.
```

<a id="sym-81097"></a>

## UNearestNeighborModelSection::GetMutableNeighborMeshes

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 130 · prototype

```
UE_API UGeometryCache * UNearestNeighborModelSection::GetMutableNeighborMeshes() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80837)

<a id="sym-81098"></a>

## UNearestNeighborModelSection::SetVertexMapString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 132 · prototype

```
UE_API void UNearestNeighborModelSection::SetVertexMapString(const FString & InString)
```

[Разбор связанной реализации](symbols-0081.md#sym-80838)

<a id="sym-81099"></a>

## UNearestNeighborModelSection::GetMeshIndex

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 134 · prototype

```
UE_API int32 UNearestNeighborModelSection::GetMeshIndex() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80874)

<a id="sym-81100"></a>

## UNearestNeighborModelSection::SetMeshIndex

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 135 · prototype

```
UE_API void UNearestNeighborModelSection::SetMeshIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0081.md#sym-80875)

<a id="sym-81101"></a>

## UNearestNeighborModelSection::GetVertexMap

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 138 · prototype

```
UE_API const TArray<int32> & UNearestNeighborModelSection::GetVertexMap() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80842)

<a id="sym-81102"></a>

## UNearestNeighborModelSection::GetVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 141 · prototype

```
UE_API const TArray<float> & UNearestNeighborModelSection::GetVertexWeights() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80843)

<a id="sym-81103"></a>

## UNearestNeighborModelSection::GetBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 144 · prototype

```
UE_API const TArray<float> & UNearestNeighborModelSection::GetBasis() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80844)

<a id="sym-81104"></a>

## UNearestNeighborModelSection::GetVertexMean

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 147 · prototype

```
UE_API const TArray<float> & UNearestNeighborModelSection::GetVertexMean() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80845)

<a id="sym-81105"></a>

## UNearestNeighborModelSection::GetAssetNeighborCoeffs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 150 · prototype

```
UE_API const TArray<float> & UNearestNeighborModelSection::GetAssetNeighborCoeffs() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80846)

<a id="sym-81106"></a>

## UNearestNeighborModelSection::DoesUsePCA

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 153 · prototype

```
UE_API bool UNearestNeighborModelSection::DoesUsePCA() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80847)

<a id="sym-81107"></a>

## UNearestNeighborModelSection::GetAssetNeighborOffsets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 155 · prototype

```
UE_API const TArray<float> & UNearestNeighborModelSection::GetAssetNeighborOffsets() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80848)

<a id="sym-81108"></a>

## UNearestNeighborModelSection::GetExcludedFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 156 · prototype

```
UE_API const TArray<int32> & UNearestNeighborModelSection::GetExcludedFrames() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80849)

<a id="sym-81109"></a>

## UNearestNeighborModelSection::GetAssetNeighborIndexMap

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 157 · prototype

```
UE_API const TArray<int32> & UNearestNeighborModelSection::GetAssetNeighborIndexMap() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80850)

<a id="sym-81110"></a>

## UNearestNeighborModelSection::GetInputAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 159 · prototype

```
UE_API FMLDeformerGeomCacheTrainingInputAnim * UNearestNeighborModelSection::GetInputAnim() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80851)

<a id="sym-81111"></a>

## UNearestNeighborModelSection::UpdateVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 161 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::UpdateVertexWeights()
```

[Разбор связанной реализации](symbols-0081.md#sym-80883)

<a id="sym-81112"></a>

## UNearestNeighborModelSection::UpdateForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 163 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::UpdateForTraining()
```

[Разбор связанной реализации](symbols-0081.md#sym-80860)

<a id="sym-81113"></a>

## UNearestNeighborModelSection::UpdateForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 164 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::UpdateForInference()
```

[Разбор связанной реализации](symbols-0081.md#sym-80861)

<a id="sym-81114"></a>

## UNearestNeighborModelSection::InvalidateTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 165 · prototype

```
UE_API void UNearestNeighborModelSection::InvalidateTraining()
```

[Разбор связанной реализации](symbols-0081.md#sym-80862)

<a id="sym-81115"></a>

## UNearestNeighborModelSection::InvalidateInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 166 · prototype

```
UE_API void UNearestNeighborModelSection::InvalidateInference()
```

[Разбор связанной реализации](symbols-0081.md#sym-80863)

<a id="sym-81116"></a>

## UNearestNeighborModelSection::UpdateRuntimeNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 168 · prototype

```
UE_API bool UNearestNeighborModelSection::UpdateRuntimeNeighbors()
```

[Разбор связанной реализации](symbols-0081.md#sym-80852)

<a id="sym-81117"></a>

## UNearestNeighborModelSection::GetRuntimeNeighborOffsets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 169 · prototype

```
UE_API bool UNearestNeighborModelSection::GetRuntimeNeighborOffsets(TArray<float> & OutNeighborOffsets) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80853)

<a id="sym-81118"></a>

## UNearestNeighborModelSection::SetModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 171 · prototype

```
UE_API void UNearestNeighborModelSection::SetModel(UNearestNeighborModel * InModel)
```

[Разбор связанной реализации](symbols-0081.md#sym-80864)

<a id="sym-81119"></a>

## UNearestNeighborModelSection::GetModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 172 · prototype

```
UE_API const UNearestNeighborModel * UNearestNeighborModelSection::GetModel() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80865)

<a id="sym-81120"></a>

## UNearestNeighborModelSection::GetWeightMapCreationMethod

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 174 · prototype

```
UE_API ENearestNeighborModelSectionWeightMapCreationMethod UNearestNeighborModelSection::GetWeightMapCreationMethod() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80866)

<a id="sym-81121"></a>

## UNearestNeighborModelSection::GetBoneNamesString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 175 · prototype

```
UE_API FString UNearestNeighborModelSection::GetBoneNamesString() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80867)

<a id="sym-81122"></a>

## UNearestNeighborModelSection::GetBoneNames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 176 · prototype

```
UE_API const TArray<FName> & UNearestNeighborModelSection::GetBoneNames() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80868)

<a id="sym-81123"></a>

## UNearestNeighborModelSection::SetBoneNames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 177 · prototype

```
UE_API void UNearestNeighborModelSection::SetBoneNames(const TArray<FName> & InBoneNames)
```

[Разбор связанной реализации](symbols-0081.md#sym-80869)

<a id="sym-81124"></a>

## UNearestNeighborModelSection::GetExternalTxtFile

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 178 · prototype

```
UE_API FString UNearestNeighborModelSection::GetExternalTxtFile() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80870)

<a id="sym-81125"></a>

## UNearestNeighborModelSection::SetExternalTxtFile

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 179 · prototype

```
UE_API void UNearestNeighborModelSection::SetExternalTxtFile(const FString & InFile)
```

[Разбор связанной реализации](symbols-0081.md#sym-80871)

<a id="sym-81126"></a>

## UNearestNeighborModelSection::NormalizeVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 183 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::NormalizeVertexWeights()
```

[Разбор связанной реализации](symbols-0081.md#sym-80888)

Комментарий исходника

```
Do not call this function directly. Call UNearestNeighborModel::NormalizeVertexWeights() instead.
```

<a id="sym-81127"></a>

## UNearestNeighborModelSection::ClearReferences

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 185 · prototype

```
UE_API void UNearestNeighborModelSection::ClearReferences()
```

[Разбор связанной реализации](symbols-0081.md#sym-80952)

<a id="sym-81128"></a>

## UNearestNeighborModelSection::FinalizeMorphTargets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 186 · prototype

```
UE_API void UNearestNeighborModelSection::FinalizeMorphTargets()
```

[Разбор связанной реализации](symbols-0081.md#sym-80953)

<a id="sym-81129"></a>

## UNearestNeighborModelSection::GetNumBasisPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 189 · function

```
FName UNearestNeighborModelSection::GetNumBasisPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, NumPCACoeffs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, NumPCACoeffs)
```

<a id="sym-81130"></a>

## UNearestNeighborModelSection::GetVertexMapStringPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 190 · function

```
FName UNearestNeighborModelSection::GetVertexMapStringPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, VertexMapString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, VertexMapString)
```

<a id="sym-81131"></a>

## UNearestNeighborModelSection::GetNeighborPosesPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 191 · function

```
FName UNearestNeighborModelSection::GetNeighborPosesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, NeighborPoses. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, NeighborPoses)
```

<a id="sym-81132"></a>

## UNearestNeighborModelSection::GetNeighborMeshesPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 192 · function

```
FName UNearestNeighborModelSection::GetNeighborMeshesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, NeighborMeshes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, NeighborMeshes)
```

<a id="sym-81133"></a>

## UNearestNeighborModelSection::GetExcludedFramesPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 193 · function

```
FName UNearestNeighborModelSection::GetExcludedFramesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, ExcludedFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, ExcludedFrames)
```

<a id="sym-81134"></a>

## UNearestNeighborModelSection::GetWeightMapCreationMethodPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 194 · function

```
FName UNearestNeighborModelSection::GetWeightMapCreationMethodPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, WeightMapCreationMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, WeightMapCreationMethod)
```

<a id="sym-81135"></a>

## UNearestNeighborModelSection::GetAttributeNamePropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 195 · function

```
FName UNearestNeighborModelSection::GetAttributeNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, AttributeName)
```

<a id="sym-81136"></a>

## UNearestNeighborModelSection::GetExternalTxtFilePropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 196 · function

```
FName UNearestNeighborModelSection::GetExternalTxtFilePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelSection, ExternalTxtFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, ExternalTxtFile)
```

<a id="sym-81137"></a>

## UNearestNeighborModelSection::IsBasisValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 295 · prototype

```
UE_API bool UNearestNeighborModelSection::IsBasisValid() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80876)

<a id="sym-81138"></a>

## UNearestNeighborModelSection::IsBasisEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 296 · prototype

```
UE_API bool UNearestNeighborModelSection::IsBasisEmpty() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80877)

<a id="sym-81139"></a>

## UNearestNeighborModelSection::IsNearestNeighborValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 297 · prototype

```
UE_API bool UNearestNeighborModelSection::IsNearestNeighborValid() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80879)

<a id="sym-81140"></a>

## UNearestNeighborModelSection::IsNearestNeighborEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 298 · prototype

```
UE_API bool UNearestNeighborModelSection::IsNearestNeighborEmpty() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80880)

<a id="sym-81141"></a>

## UNearestNeighborModelSection::SetBasisData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 301 · prototype

```
UE_API void UNearestNeighborModelSection::SetBasisData(const TArray<float> & InVertexMean,const TArray<float> & InBasis)
```

[Разбор связанной реализации](symbols-0081.md#sym-80840)

<a id="sym-81142"></a>

## UNearestNeighborModelSection::SetNeighborData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 304 · prototype

```
UE_API void UNearestNeighborModelSection::SetNeighborData(const TArray<float> & InNeighborCoeffs,const TArray<float> & InNeighborOffsets)
```

[Разбор связанной реализации](symbols-0081.md#sym-80841)

<a id="sym-81143"></a>

## UNearestNeighborModelSection::Reset

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 306 · prototype

```
UE_API void UNearestNeighborModelSection::Reset()
```

[Разбор связанной реализации](symbols-0081.md#sym-80881)

<a id="sym-81144"></a>

## UNearestNeighborModelSection::ResetBasisData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 307 · prototype

```
UE_API void UNearestNeighborModelSection::ResetBasisData()
```

[Разбор связанной реализации](symbols-0081.md#sym-80878)

<a id="sym-81145"></a>

## UNearestNeighborModelSection::ResetNearestNeighborData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 308 · prototype

```
UE_API void UNearestNeighborModelSection::ResetNearestNeighborData()
```

[Разбор связанной реализации](symbols-0081.md#sym-80882)

<a id="sym-81146"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsFromText

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 309 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsFromText()
```

[Разбор связанной реализации](symbols-0081.md#sym-80884)

<a id="sym-81147"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsSelectedBones

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 310 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsSelectedBones()
```

[Разбор связанной реализации](symbols-0081.md#sym-80885)

<a id="sym-81148"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsVertexAttributes

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 311 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsVertexAttributes()
```

[Разбор связанной реализации](symbols-0081.md#sym-80886)

<a id="sym-81149"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsExternalTxt

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 312 · prototype

```
UE_API EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsExternalTxt()
```

[Разбор связанной реализации](symbols-0081.md#sym-80887)

<a id="sym-81150"></a>

## UNearestNeighborModelSection::GetVertexAttributeNames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 315 · prototype

```
UE_API TArray<FName> UNearestNeighborModelSection::GetVertexAttributeNames() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80890)

<a id="sym-81151"></a>

## UNearestNeighborModel::UNearestNeighborModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 344 · prototype

```
UE_API UNearestNeighborModel::UNearestNeighborModel(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0081.md#sym-80891)

<a id="sym-81152"></a>

## UNearestNeighborModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 347 · prototype

```
UE_API void UNearestNeighborModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80892)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-81153"></a>

## UNearestNeighborModel::PostEditChangeProperty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 349 · prototype

```
UE_API void UNearestNeighborModel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0081.md#sym-80893)

<a id="sym-81154"></a>

## UNearestNeighborModel::PostEditChangeChainProperty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 350 · prototype

```
UE_API void UNearestNeighborModel::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0081.md#sym-80894)

<a id="sym-81155"></a>

## UNearestNeighborModel::FinalizeMorphTargets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 351 · prototype

```
UE_API void UNearestNeighborModel::FinalizeMorphTargets()
```

[Разбор связанной реализации](symbols-0081.md#sym-80895)

<a id="sym-81156"></a>

## UNearestNeighborModel::PostLoad

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 356 · prototype

```
UE_API void UNearestNeighborModel::PostLoad()
```

[Разбор связанной реализации](symbols-0081.md#sym-80902)

Комментарий исходника

```
UMLDeformerModel overrides.
```

<a id="sym-81157"></a>

## UNearestNeighborModel::Serialize

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 357 · prototype

```
UE_API void UNearestNeighborModel::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0081.md#sym-80901)

<a id="sym-81158"></a>

## UNearestNeighborModel::CreateModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 358 · prototype

```
UE_API UMLDeformerModelInstance * UNearestNeighborModel::CreateModelInstance(UMLDeformerComponent * Component)
```

[Разбор связанной реализации](symbols-0081.md#sym-80900)

<a id="sym-81159"></a>

## UNearestNeighborModel::CreateInputInfo

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 359 · prototype

```
UE_API UMLDeformerInputInfo * UNearestNeighborModel::CreateInputInfo()
```

[Разбор связанной реализации](symbols-0081.md#sym-80896)

<a id="sym-81160"></a>

## UNearestNeighborModel::GetDisplayName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 360 · prototype

```
UE_API FString UNearestNeighborModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80897)

<a id="sym-81161"></a>

## UNearestNeighborModel::GetNumFloatsPerBone

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 361 · function

```
int32 UNearestNeighborModel::GetNumFloatsPerBone() const
```

AST · строки 361–361

```
361 Возвращает NearestNeighborNumFloatsPerBone
```

<a id="sym-81162"></a>

## UNearestNeighborModel::GetNumFloatsPerCurve

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 362 · function

```
int32 UNearestNeighborModel::GetNumFloatsPerCurve() const
```

AST · строки 362–362

```
362 Возвращает NearestNeighborNumFloatsPerCurve
```

<a id="sym-81163"></a>

## UNearestNeighborModel::IsTrained

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 363 · prototype

```
UE_API bool UNearestNeighborModel::IsTrained() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80898)

<a id="sym-81164"></a>

## UNearestNeighborModel::GetDefaultDeformerGraphAssetPath

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 364 · prototype

```
UE_API FString UNearestNeighborModel::GetDefaultDeformerGraphAssetPath() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80899)

<a id="sym-81165"></a>

## UNearestNeighborModel::GetNumSections

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 368 · prototype

```
UE_API int32 UNearestNeighborModel::GetNumSections() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80903)

<a id="sym-81166"></a>

## UNearestNeighborModel::GetSectionPtr

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 372 · prototype

```
UE_API const UNearestNeighborModelSection * UNearestNeighborModel::GetSectionPtr(int32 Index) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80904)

Комментарий исходника

```
GetSectionPtr is reserved for python. Use GetSection for C++.
```

<a id="sym-81167"></a>

## UNearestNeighborModel::GetSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 373 · prototype

```
UE_API const UNearestNeighborModelSection & UNearestNeighborModel::GetSection(int32 Index) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80905)

<a id="sym-81168"></a>

## UNearestNeighborModel::GetSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 374 · prototype

```
UE_API UNearestNeighborModelSection & UNearestNeighborModel::GetSection(int32 Index)
```

[Разбор связанной реализации](symbols-0081.md#sym-80906)

<a id="sym-81169"></a>

## UNearestNeighborModel::GetPCACoeffStarts

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 377 · prototype

```
UE_API const TArray<int32> & UNearestNeighborModel::GetPCACoeffStarts() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80907)

<a id="sym-81170"></a>

## UNearestNeighborModel::GetTotalNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 380 · prototype

```
UE_API int32 UNearestNeighborModel::GetTotalNumBasis() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80908)

<a id="sym-81171"></a>

## UNearestNeighborModel::GetNumBasisPerSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 381 · prototype

```
UE_API int32 UNearestNeighborModel::GetNumBasisPerSection() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80909)

<a id="sym-81172"></a>

## UNearestNeighborModel::GetTotalNumNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 383 · prototype

```
UE_API int32 UNearestNeighborModel::GetTotalNumNeighbors() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80910)

<a id="sym-81173"></a>

## UNearestNeighborModel::GetDecayFactor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 384 · prototype

```
UE_API float UNearestNeighborModel::GetDecayFactor() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80911)

<a id="sym-81174"></a>

## UNearestNeighborModel::GetNearestNeighborOffsetWeight

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 385 · prototype

```
UE_API float UNearestNeighborModel::GetNearestNeighborOffsetWeight() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80912)

<a id="sym-81175"></a>

## UNearestNeighborModel::GetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 387 · prototype

```
UE_API TWeakObjectPtr<const UNetwork> UNearestNeighborModel::GetOptimizedNetwork() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1272](symbols-0081.md#sym-80898)

<a id="sym-81176"></a>

## UNearestNeighborModel::GetNumNetworkOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 388 · prototype

```
UE_API int32 UNearestNeighborModel::GetNumNetworkOutputs() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80965)

<a id="sym-81177"></a>

## UNearestNeighborModel::ClipInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 389 · prototype

```
UE_API void UNearestNeighborModel::ClipInputs(TArrayView<float> Inputs) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80913)

<a id="sym-81178"></a>

## UNearestNeighborModel::IsReadyForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 392 · prototype

```
UE_API bool UNearestNeighborModel::IsReadyForTraining() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80916)

<a id="sym-81179"></a>

## UNearestNeighborModel::IsReadyForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 395 · prototype

```
UE_API bool UNearestNeighborModel::IsReadyForInference() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80917)

<a id="sym-81180"></a>

## UNearestNeighborModel::DoesUseRBF

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 397 · prototype

```
UE_API bool UNearestNeighborModel::DoesUseRBF() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80918)

<a id="sym-81181"></a>

## UNearestNeighborModel::GetRBFSigma

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 398 · prototype

```
UE_API float UNearestNeighborModel::GetRBFSigma() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80919)

<a id="sym-81182"></a>

## UNearestNeighborModel::DoesUsePCA

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 401 · function

```
bool UNearestNeighborModel::DoesUsePCA() const
```

AST · строки 401–401

```
401 Возвращает bUsePCA
```

<a id="sym-81183"></a>

## UNearestNeighborModel::GetMeshVertRanges

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 404 · prototype

```
UE_API TArray<FInt32Range> UNearestNeighborModel::GetMeshVertRanges(const USkeletalMesh & SkelMesh)
```

[Разбор связанной реализации](symbols-0081.md#sym-80920)

<a id="sym-81184"></a>

## UNearestNeighborModel::GetInputDim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 409 · function

```
int32 UNearestNeighborModel::GetInputDim() const
```

AST · строки 409–409

```
409 Возвращает InputDim
```

<a id="sym-81185"></a>

## UNearestNeighborModel::GetHiddenLayerDims

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 412 · function

```
TArray<int32> UNearestNeighborModel::GetHiddenLayerDims() const
```

AST · строки 412–412

```
412 Возвращает HiddenLayerDims
```

<a id="sym-81186"></a>

## UNearestNeighborModel::GetOutputDim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 415 · function

```
int32 UNearestNeighborModel::GetOutputDim() const
```

AST · строки 415–415

```
415 Возвращает OutputDim
```

<a id="sym-81187"></a>

## UNearestNeighborModel::GetNumEpochs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 419 · function

```
int32 UNearestNeighborModel::GetNumEpochs() const
```

AST · строки 419–419

```
419 Возвращает 0
```

<a id="sym-81188"></a>

## UNearestNeighborModel::GetNumIterations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 422 · function

```
int32 UNearestNeighborModel::GetNumIterations() const
```

AST · строки 422–422

```
422 Возвращает NumIterations
```

<a id="sym-81189"></a>

## UNearestNeighborModel::GetBatchSize

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 425 · function

```
int32 UNearestNeighborModel::GetBatchSize() const
```

AST · строки 425–425

```
425 Возвращает BatchSize
```

<a id="sym-81190"></a>

## UNearestNeighborModel::GetLearningRate

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 428 · function

```
float UNearestNeighborModel::GetLearningRate() const
```

AST · строки 428–428

```
428 Возвращает LearningRate
```

<a id="sym-81191"></a>

## UNearestNeighborModel::GetEarlyStopEpochs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 431 · function

```
int32 UNearestNeighborModel::GetEarlyStopEpochs() const
```

AST · строки 431–431

```
431 Возвращает EarlyStopEpochs
```

<a id="sym-81192"></a>

## UNearestNeighborModel::GetRegularizationFactor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 434 · function

```
float UNearestNeighborModel::GetRegularizationFactor() const
```

AST · строки 434–434

```
434 Возвращает RegularizationFactor
```

<a id="sym-81193"></a>

## UNearestNeighborModel::GetSmoothLossBeta

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 437 · function

```
float UNearestNeighborModel::GetSmoothLossBeta() const
```

AST · строки 437–437

```
437 Возвращает SmoothLossBeta
```

<a id="sym-81194"></a>

## UNearestNeighborModel::GetModelDir

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 440 · prototype

```
UE_API FString UNearestNeighborModel::GetModelDir() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80960)

<a id="sym-81195"></a>

## UNearestNeighborModel::DoesUseFileCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 442 · function

```
bool UNearestNeighborModel::DoesUseFileCache() const
```

AST · строки 442–442

```
442 Возвращает bUseFileCache
```

<a id="sym-81196"></a>

## UNearestNeighborModel::DoesUseDualQuaternionDeltas

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 443 · function

```
bool UNearestNeighborModel::DoesUseDualQuaternionDeltas() const
```

AST · строки 443–443

```
443 Возвращает bUseDualQuaternionDeltas
```

<a id="sym-81197"></a>

## UNearestNeighborModel::GetNetworkLastWriteTime

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 445 · prototype

```
UE_API FDateTime UNearestNeighborModel::GetNetworkLastWriteTime() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80922)

<a id="sym-81198"></a>

## UNearestNeighborModel::GetNetworkLastWriteArchitectureString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 446 · prototype

```
UE_API FString UNearestNeighborModel::GetNetworkLastWriteArchitectureString() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80923)

<a id="sym-81199"></a>

## UNearestNeighborModel::GetMorphTargetsLastWriteTime

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 447 · prototype

```
UE_API FDateTime UNearestNeighborModel::GetMorphTargetsLastWriteTime() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80924)

<a id="sym-81200"></a>

## UNearestNeighborModel::GetCachedDeltasPaths

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 450 · prototype

```
UE_API TArray<FString> UNearestNeighborModel::GetCachedDeltasPaths() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80925)

<a id="sym-81201"></a>

## UNearestNeighborModel::GetCachedPCAPaths

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 453 · prototype

```
UE_API TArray<FString> UNearestNeighborModel::GetCachedPCAPaths() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80926)

<a id="sym-81202"></a>

## UNearestNeighborModel::GetCachedNetworkPaths

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 456 · prototype

```
UE_API TArray<FString> UNearestNeighborModel::GetCachedNetworkPaths() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80927)

<a id="sym-81203"></a>

## UNearestNeighborModel::GetCachedDeltasTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 458 · prototype

```
UE_API TOptional<FDateTime> UNearestNeighborModel::GetCachedDeltasTimestamp() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80928)

<a id="sym-81204"></a>

## UNearestNeighborModel::GetCachedPCATimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 459 · prototype

```
UE_API TOptional<FDateTime> UNearestNeighborModel::GetCachedPCATimestamp() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80929)

<a id="sym-81205"></a>

## UNearestNeighborModel::GetCachedNetworkTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 460 · prototype

```
UE_API TOptional<FDateTime> UNearestNeighborModel::GetCachedNetworkTimestamp() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80930)

<a id="sym-81206"></a>

## UNearestNeighborModel::UpdateForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 463 · prototype

```
UE_API EOpFlag UNearestNeighborModel::UpdateForTraining()
```

[Разбор связанной реализации](symbols-0081.md#sym-80954)

<a id="sym-81207"></a>

## UNearestNeighborModel::InvalidateTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 464 · prototype

```
UE_API void UNearestNeighborModel::InvalidateTraining()
```

[Разбор связанной реализации](symbols-0081.md#sym-80955)

<a id="sym-81208"></a>

## UNearestNeighborModel::InvalidateTrainingModelOnly

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 465 · prototype

```
UE_API void UNearestNeighborModel::InvalidateTrainingModelOnly()
```

[Разбор связанной реализации](symbols-0081.md#sym-80956)

<a id="sym-81209"></a>

## UNearestNeighborModel::UpdateForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 466 · prototype

```
UE_API EOpFlag UNearestNeighborModel::UpdateForInference()
```

[Разбор связанной реализации](symbols-0081.md#sym-80957)

<a id="sym-81210"></a>

## UNearestNeighborModel::InvalidateInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 467 · prototype

```
UE_API void UNearestNeighborModel::InvalidateInference()
```

[Разбор связанной реализации](symbols-0081.md#sym-80958)

<a id="sym-81211"></a>

## UNearestNeighborModel::InvalidateInferenceModelOnly

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 468 · prototype

```
UE_API void UNearestNeighborModel::InvalidateInferenceModelOnly()
```

[Разбор связанной реализации](symbols-0081.md#sym-80959)

<a id="sym-81212"></a>

## UNearestNeighborModel::LoadOptimizedNetworkFromFile

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 469 · prototype

```
UE_API bool UNearestNeighborModel::LoadOptimizedNetworkFromFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0081.md#sym-80963)

<a id="sym-81213"></a>

## UNearestNeighborModel::ClearOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 470 · prototype

```
UE_API void UNearestNeighborModel::ClearOptimizedNetwork()
```

[Разбор связанной реализации](symbols-0081.md#sym-80962)

<a id="sym-81214"></a>

## UNearestNeighborModel::RemoveAllSections

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 471 · prototype

```
UE_API void UNearestNeighborModel::RemoveAllSections()
```

[Разбор связанной реализации](symbols-0081.md#sym-80964)

<a id="sym-81215"></a>

## UNearestNeighborModel::GetNearestNeighborAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 473 · prototype

```
UE_API FMLDeformerGeomCacheTrainingInputAnim * UNearestNeighborModel::GetNearestNeighborAnim(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0081.md#sym-80931)

<a id="sym-81216"></a>

## UNearestNeighborModel::GetNearestNeighborAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 474 · prototype

```
UE_API const FMLDeformerGeomCacheTrainingInputAnim * UNearestNeighborModel::GetNearestNeighborAnim(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80932)

<a id="sym-81217"></a>

## UNearestNeighborModel::AddSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 476 · function

```
void UNearestNeighborModel::AddSection(TObjectPtr<UNearestNeighborModelSection> Section)
```

Передаёт управление Sections.Add с аргументами Section. Сам вызов записан как отдельная инструкция.

AST · строки 476–476

```
476 Вызывает Sections.Add(Section)
```

<a id="sym-81218"></a>

## UNearestNeighborModel::UpdateFileCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 478 · prototype

```
UE_API void UNearestNeighborModel::UpdateFileCache()
```

[Разбор связанной реализации](symbols-0081.md#sym-80942)

<a id="sym-81219"></a>

## UNearestNeighborModel::GetFileCacheDirectory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 479 · prototype

```
UE_API const FString & UNearestNeighborModel::GetFileCacheDirectory() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80943)

<a id="sym-81220"></a>

## UNearestNeighborModel::SetFileCacheDirectory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 480 · prototype

```
UE_API void UNearestNeighborModel::SetFileCacheDirectory(const FString & InFileCacheDirectory)
```

[Разбор связанной реализации](symbols-0081.md#sym-80944)

<a id="sym-81221"></a>

## UNearestNeighborModel::UpdateMorphTargetsLastWriteTime

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 484 · prototype

```
UE_API void UNearestNeighborModel::UpdateMorphTargetsLastWriteTime()
```

[Разбор связанной реализации](symbols-0081.md#sym-80949)

Комментарий исходника

```
Make sure to call this function after changing the morph targets.
Do not call this function without calling InitEngineMorphTargets first.
```

<a id="sym-81222"></a>

## UNearestNeighborModel::UpdateNetworkInputDim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 486 · prototype

```
UE_API void UNearestNeighborModel::UpdateNetworkInputDim()
```

[Разбор связанной реализации](symbols-0081.md#sym-80934)

<a id="sym-81223"></a>

## UNearestNeighborModel::UpdateNetworkOutputDim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 487 · prototype

```
UE_API void UNearestNeighborModel::UpdateNetworkOutputDim()
```

[Разбор связанной реализации](symbols-0081.md#sym-80935)

<a id="sym-81224"></a>

## UNearestNeighborModel::ClearReferences

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 489 · prototype

```
UE_API void UNearestNeighborModel::ClearReferences()
```

[Разбор связанной реализации](symbols-0081.md#sym-80936)

<a id="sym-81225"></a>

## UNearestNeighborModel::IsBeforeCustomVersionWasAdded

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 491 · prototype

```
UE_API bool UNearestNeighborModel::IsBeforeCustomVersionWasAdded() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80937)

<a id="sym-81226"></a>

## UNearestNeighborModel::IsBeforeTrainedBasisAdded

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 492 · prototype

```
UE_API bool UNearestNeighborModel::IsBeforeTrainedBasisAdded() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80938)

<a id="sym-81227"></a>

## UNearestNeighborModel::IsBeforeDeprecateNumEpochs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 493 · prototype

```
UE_API bool UNearestNeighborModel::IsBeforeDeprecateNumEpochs() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80939)

<a id="sym-81228"></a>

## UNearestNeighborModel::GetVertexWeightSum

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 494 · prototype

```
UE_API const TArray<float> & UNearestNeighborModel::GetVertexWeightSum() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80950)

<a id="sym-81229"></a>

## UNearestNeighborModel::GetInputDimPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 496 · function

```
FName UNearestNeighborModel::GetInputDimPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, InputDim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–496

```
496 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, InputDim)
```

<a id="sym-81230"></a>

## UNearestNeighborModel::GetHiddenLayerDimsPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 497 · function

```
FName UNearestNeighborModel::GetHiddenLayerDimsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, HiddenLayerDims. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–497

```
497 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, HiddenLayerDims)
```

<a id="sym-81231"></a>

## UNearestNeighborModel::GetOutputDimPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 498 · function

```
FName UNearestNeighborModel::GetOutputDimPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, OutputDim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, OutputDim)
```

<a id="sym-81232"></a>

## UNearestNeighborModel::GetNumIterationsPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 499 · function

```
FName UNearestNeighborModel::GetNumIterationsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, NumIterations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, NumIterations)
```

<a id="sym-81233"></a>

## UNearestNeighborModel::GetBatchSizePropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 500 · function

```
FName UNearestNeighborModel::GetBatchSizePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, BatchSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–500

```
500 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, BatchSize)
```

<a id="sym-81234"></a>

## UNearestNeighborModel::GetLearningRatePropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 501 · function

```
FName UNearestNeighborModel::GetLearningRatePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, LearningRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, LearningRate)
```

<a id="sym-81235"></a>

## UNearestNeighborModel::GetEarlyStopEpochsPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 502 · function

```
FName UNearestNeighborModel::GetEarlyStopEpochsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, EarlyStopEpochs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–502

```
502 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, EarlyStopEpochs)
```

<a id="sym-81236"></a>

## UNearestNeighborModel::GetSectionsPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 503 · function

```
FName UNearestNeighborModel::GetSectionsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, Sections. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, Sections)
```

<a id="sym-81237"></a>

## UNearestNeighborModel::GetNearestNeighborOffsetWeightPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 504 · function

```
FName UNearestNeighborModel::GetNearestNeighborOffsetWeightPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, NearestNeighborOffsetWeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–504

```
504 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, NearestNeighborOffsetWeight)
```

<a id="sym-81238"></a>

## UNearestNeighborModel::GetUseFileCachePropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 505 · function

```
FName UNearestNeighborModel::GetUseFileCachePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, bUseFileCache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–505

```
505 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, bUseFileCache)
```

<a id="sym-81239"></a>

## UNearestNeighborModel::GetFileCacheDirectoryPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 506 · function

```
FName UNearestNeighborModel::GetFileCacheDirectoryPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, FileCacheDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–506

```
506 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, FileCacheDirectory)
```

<a id="sym-81240"></a>

## UNearestNeighborModel::GetUsePCAPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 507 · function

```
FName UNearestNeighborModel::GetUsePCAPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, bUsePCA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–507

```
507 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, bUsePCA)
```

<a id="sym-81241"></a>

## UNearestNeighborModel::GetNumBasisPerSectionPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 508 · function

```
FName UNearestNeighborModel::GetNumBasisPerSectionPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, NumBasisPerSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–508

```
508 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, NumBasisPerSection)
```

<a id="sym-81242"></a>

## UNearestNeighborModel::GetUseDualQuaternionDeltasPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 509 · function

```
FName UNearestNeighborModel::GetUseDualQuaternionDeltasPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, bUseDualQuaternionDeltas. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–509

```
509 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, bUseDualQuaternionDeltas)
```

<a id="sym-81243"></a>

## UNearestNeighborModel::GetDecayFactorPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 510 · function

```
FName UNearestNeighborModel::GetDecayFactorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, DecayFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–510

```
510 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, DecayFactor)
```

<a id="sym-81244"></a>

## UNearestNeighborModel::GetUseRBFPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 511 · function

```
FName UNearestNeighborModel::GetUseRBFPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, bUseRBF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–511

```
511 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, bUseRBF)
```

<a id="sym-81245"></a>

## UNearestNeighborModel::GetRBFSigmaPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 512 · function

```
FName UNearestNeighborModel::GetRBFSigmaPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModel, RBFSigma. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–512

```
512 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModel, RBFSigma)
```

<a id="sym-81246"></a>

## UNearestNeighborModel::OnSectionAdded

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 626 · prototype

```
UE_API UNearestNeighborModelSection * UNearestNeighborModel::OnSectionAdded(int32 NewIndex)
```

[Разбор связанной реализации](symbols-0081.md#sym-80921)

<a id="sym-81247"></a>

## UNearestNeighborModel::GetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 630 · prototype

```
UE_API TWeakObjectPtr<UNetwork> UNearestNeighborModel::GetOptimizedNetwork()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1272](symbols-0081.md#sym-80898)

<a id="sym-81248"></a>

## UNearestNeighborModel::SetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 634 · prototype

```
UE_API void UNearestNeighborModel::SetOptimizedNetwork(UNearestNeighborOptimizedNetwork * InOptimizedNetwork)
```

[Разбор связанной реализации](symbols-0081.md#sym-80961)

<a id="sym-81249"></a>

## UNearestNeighborModel::UpdatePCACoeffStarts

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 636 · prototype

```
UE_API void UNearestNeighborModel::UpdatePCACoeffStarts()
```

[Разбор связанной реализации](symbols-0081.md#sym-80933)

<a id="sym-81250"></a>

## UNearestNeighborModel::CheckHiddenLayerDims

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 638 · prototype

```
UE_API EOpFlag UNearestNeighborModel::CheckHiddenLayerDims()
```

[Разбор связанной реализации](symbols-0081.md#sym-80940)

<a id="sym-81251"></a>

## UNearestNeighborModel::UpdateInputMultipliers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 639 · prototype

```
UE_API void UNearestNeighborModel::UpdateInputMultipliers()
```

[Разбор связанной реализации](symbols-0081.md#sym-80941)

<a id="sym-81252"></a>

## UNearestNeighborModel::UpdateSectionNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 641 · prototype

```
UE_API void UNearestNeighborModel::UpdateSectionNumBasis()
```

[Разбор связанной реализации](symbols-0081.md#sym-80945)

<a id="sym-81253"></a>

## UNearestNeighborModel::UpdateCachedDeltasTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 642 · prototype

```
UE_API void UNearestNeighborModel::UpdateCachedDeltasTimestamp()
```

[Разбор связанной реализации](symbols-0081.md#sym-80946)

<a id="sym-81254"></a>

## UNearestNeighborModel::UpdateCachedPCATimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 643 · prototype

```
UE_API void UNearestNeighborModel::UpdateCachedPCATimestamp()
```

[Разбор связанной реализации](symbols-0081.md#sym-80947)

<a id="sym-81255"></a>

## UNearestNeighborModel::UpdateCachedNetworkTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 644 · prototype

```
UE_API void UNearestNeighborModel::UpdateCachedNetworkTimestamp()
```

[Разбор связанной реализации](symbols-0081.md#sym-80948)

<a id="sym-81256"></a>

## UNearestNeighborModel::NormalizeVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 646 · prototype

```
UE_API void UNearestNeighborModel::NormalizeVertexWeights()
```

[Разбор связанной реализации](symbols-0081.md#sym-80951)

<a id="sym-81257"></a>

## UNearestNeighborModel::UpdateVersion

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModel.h, строка 647 · prototype

```
UE_API void UNearestNeighborModel::UpdateVersion()
```

[Разбор связанной реализации](symbols-0081.md#sym-80889)

<a id="sym-81258"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNearestNeighborModel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-81259"></a>

## UE::NearestNeighborModel::FHelpers::GetNumFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 22 · prototype

```
UE_API int32 UE::NearestNeighborModel::FHelpers::GetNumFrames(const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0081.md#sym-80966)

<a id="sym-81260"></a>

## UE::NearestNeighborModel::FHelpers::GetNumFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 23 · prototype

```
UE_API int32 UE::NearestNeighborModel::FHelpers::GetNumFrames(const UGeometryCache * GeometryCache)
```

[Разбор связанной реализации](symbols-0081.md#sym-80967)

<a id="sym-81261"></a>

## UE::NearestNeighborModel::FHelpers::NewDerivedObject

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 26 · function

```
T * UE::NearestNeighborModel::FHelpers::NewDerivedObject()
```

AST · строки 26–35

```
28 Объявляет — TArray<UClass*> Classes;
29 Вызывает GetDerivedClasses(T::StaticClass(), Classes)
30 Если (Classes.IsEmpty())
32   Возвращает nullptr
34 Возвращает NewObject<T>(GetTransientPackage(), Classes.Last())
```

<a id="sym-81262"></a>

## UE::NearestNeighborModel::FHelpers::Range

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 39 · function

```
TArray<T> UE::NearestNeighborModel::FHelpers::Range(T End)
```

AST · строки 39–48

```
41 Объявляет — TArray<T> Result;
42 Вызывает Result.SetNum(End)
43 Цикл — for (uint32 i = 0; (T)i < End; i++)
45   Записывает в Result[i] значение i
47 Возвращает Result
```

<a id="sym-81263"></a>

## UE::NearestNeighborModel::FHelpers::Range

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 51 · function

```
TArray<T> UE::NearestNeighborModel::FHelpers::Range(const T Start,const T End)
```

AST · строки 51–59

```
53 Объявляет — TArray<T> Arr;
53 Вызывает Arr.SetNum(End - Start)
54 Цикл — for (T i = Start; (T)i < End; i++)
56   Записывает в Arr[i - Start] значение i
58 Возвращает Arr
```

<a id="sym-81264"></a>

## UE::NearestNeighborModel::OpFlag::HasError

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 71 · prototype

```
bool UE::NearestNeighborModel::OpFlag::HasError(EOpFlag Flag)
```

[Разбор связанной реализации](symbols-0081.md#sym-80968)

<a id="sym-81265"></a>

## UE::NearestNeighborModel::OpFlag::AddError

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 72 · prototype

```
EOpFlag UE::NearestNeighborModel::OpFlag::AddError(EOpFlag Flag)
```

[Разбор связанной реализации](symbols-0081.md#sym-80969)

<a id="sym-81266"></a>

## UE::NearestNeighborModel::OpFlag::HasWarning

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 73 · prototype

```
bool UE::NearestNeighborModel::OpFlag::HasWarning(EOpFlag Flag)
```

[Разбор связанной реализации](symbols-0081.md#sym-80970)

<a id="sym-81267"></a>

## UE::NearestNeighborModel::OpFlag::AddWarning

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 74 · prototype

```
EOpFlag UE::NearestNeighborModel::OpFlag::AddWarning(EOpFlag Flag)
```

[Разбор связанной реализации](symbols-0081.md#sym-80971)

<a id="sym-81268"></a>

## UE::NearestNeighborModel::operator |

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 76 · prototype

```
EOpFlag UE::NearestNeighborModel::operator |(EOpFlag A,EOpFlag B)
```

[Разбор связанной реализации](symbols-0081.md#sym-80972)

<a id="sym-81269"></a>

## UE::NearestNeighborModel::operator |=

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 77 · prototype

```
EOpFlag & UE::NearestNeighborModel::operator |=(EOpFlag & A,EOpFlag B)
```

[Разбор связанной реализации](symbols-0081.md#sym-80973)

<a id="sym-81270"></a>

## UE::NearestNeighborModel::operator &

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 78 · prototype

```
EOpFlag UE::NearestNeighborModel::operator &(EOpFlag A,EOpFlag B)
```

[Разбор связанной реализации](symbols-0081.md#sym-80974)

<a id="sym-81271"></a>

## UE::NearestNeighborModel::operator &=

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 79 · prototype

```
EOpFlag & UE::NearestNeighborModel::operator &=(EOpFlag & A,EOpFlag B)
```

[Разбор связанной реализации](symbols-0081.md#sym-80975)

<a id="sym-81272"></a>

## UE::NearestNeighborModel::ToOpFlag

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelHelpers.h, строка 80 · prototype

```
EOpFlag UE::NearestNeighborModel::ToOpFlag(int32 Value)
```

[Разбор связанной реализации](symbols-0081.md#sym-80976)

<a id="sym-81273"></a>

## UNearestNeighborModelInputInfo::CalcNumNeuralNetInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInputInfo.h, строка 23 · prototype

```
UE_API int32 UNearestNeighborModelInputInfo::CalcNumNeuralNetInputs(int32 NumFloatsPerBone,int32 NumFloatsPerCurve) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80978)

Комментарий исходника

```
UMLDeformerInputInfo overrides
```

<a id="sym-81274"></a>

## UNearestNeighborModelInputInfo::ExtractBoneRotations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInputInfo.h, строка 24 · prototype

```
UE_API void UNearestNeighborModelInputInfo::ExtractBoneRotations(USkeletalMeshComponent * SkelMeshComponent,TArray<float> & OutRotations) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80977)

<a id="sym-81275"></a>

## UNearestNeighborModelInputInfo::ComputeNetworkInput

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInputInfo.h, строка 27 · prototype

```
UE_API void UNearestNeighborModelInputInfo::ComputeNetworkInput(TConstArrayView<FQuat> BoneRotations,TArrayView<float> OutputView) const
```

[Разбор связанной реализации](symbols-0081.md#sym-80980)

<a id="sym-81276"></a>

## UNearestNeighborModelInputInfo::InitRefBoneRotations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInputInfo.h, строка 32 · prototype

```
UE_API void UNearestNeighborModelInputInfo::InitRefBoneRotations(const USkeletalMesh * SkelMesh)
```

[Разбор связанной реализации](symbols-0081.md#sym-80979)

<a id="sym-81277"></a>

## UNearestNeighborModelInstance::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 29 · prototype

```
UE_API void UNearestNeighborModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

[Разбор связанной реализации](symbols-0081.md#sym-80981)

Комментарий исходника

```
UMLDeformerModelInstance overrides
```

<a id="sym-81278"></a>

## UNearestNeighborModelInstance::Execute

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 30 · prototype

```
UE_API void UNearestNeighborModelInstance::Execute(float ModelWeight)
```

[Разбор связанной реализации](symbols-0081.md#sym-80982)

<a id="sym-81279"></a>

## UNearestNeighborModelInstance::SetupInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 31 · prototype

```
UE_API bool UNearestNeighborModelInstance::SetupInputs()
```

[Разбор связанной реализации](symbols-0081.md#sym-80983)

<a id="sym-81280"></a>

## UNearestNeighborModelInstance::CheckCompatibility

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 32 · prototype

```
UE_API FString UNearestNeighborModelInstance::CheckCompatibility(USkeletalMeshComponent * InSkelMeshComponent,bool LogIssues=false)
```

[Разбор связанной реализации](symbols-0081.md#sym-80987)

<a id="sym-81281"></a>

## UNearestNeighborModelInstance::Tick

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 33 · prototype

```
UE_API void UNearestNeighborModelInstance::Tick(float DeltaTime,float ModelWeight)
```

[Разбор связанной реализации](symbols-0081.md#sym-80984)

<a id="sym-81282"></a>

## UNearestNeighborModelInstance::SetBoneTransforms

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 34 · prototype

```
UE_API int64 UNearestNeighborModelInstance::SetBoneTransforms(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

[Разбор связанной реализации](symbols-0081.md#sym-80985)

<a id="sym-81283"></a>

## UNearestNeighborModelInstance::Reset

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 38 · prototype

```
UE_API void UNearestNeighborModelInstance::Reset()
```

[Разбор связанной реализации](symbols-0081.md#sym-80986)

<a id="sym-81284"></a>

## UNearestNeighborModelInstance::GetNearestNeighborIds

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 47 · prototype

```
UE_API TArray<uint32> UNearestNeighborModelInstance::GetNearestNeighborIds() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80990)

<a id="sym-81285"></a>

## UNearestNeighborModelInstance::InitInstanceData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 54 · prototype

```
UE_API void UNearestNeighborModelInstance::InitInstanceData(int32 NumMorphWeights=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0081.md#sym-80988)

<a id="sym-81286"></a>

## UNearestNeighborModelInstance::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 56 · prototype

```
UE_API UNearestNeighborModel * UNearestNeighborModelInstance::GetCastModel() const
```

[Разбор связанной реализации](symbols-0081.md#sym-80989)

<a id="sym-81287"></a>

## UNearestNeighborModelInstance::InitOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 57 · prototype

```
UE_API void UNearestNeighborModelInstance::InitOptimizedNetworkInstance()
```

[Разбор связанной реализации](symbols-0081.md#sym-80991)

<a id="sym-81288"></a>

## UNearestNeighborModelInstance::GetInputView

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 58 · prototype

```
UE_API TOptional<TArrayView<float>> UNearestNeighborModelInstance::GetInputView() const
```

[Разбор связанной реализации](symbols-0081.md#sym-81000)

<a id="sym-81289"></a>

## UNearestNeighborModelInstance::GetOutputView

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 59 · prototype

```
UE_API TOptional<TArrayView<float>> UNearestNeighborModelInstance::GetOutputView() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81001)

<a id="sym-81290"></a>

## UNearestNeighborModelInstance::RunNearestNeighborModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 61 · prototype

```
UE_API void UNearestNeighborModelInstance::RunNearestNeighborModel(float DeltaTime,float ModelWeight)
```

[Разбор связанной реализации](symbols-0081.md#sym-80999)

<a id="sym-81291"></a>

## UNearestNeighborModelInstance::Eval

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelInstance.h, строка 65 · prototype

```
UE_API TArray<float> UNearestNeighborModelInstance::Eval(const TArray<float> & InputData)
```

[Разбор связанной реализации](symbols-0082.md#sym-81002)

Комментарий исходника

```
This is the slow version of network inference. It is used by python.
```

<a id="sym-81292"></a>

## UNearestNeighborModelVizSettings::GetNearestNeighborIdsPropertyName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelVizSettings.h, строка 24 · function

```
FName UNearestNeighborModelVizSettings::GetNearestNeighborIdsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNearestNeighborModelVizSettings, NearestNeighborIds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GET_MEMBER_NAME_CHECKED(UNearestNeighborModelVizSettings, NearestNeighborIds)
```

<a id="sym-81293"></a>

## UNearestNeighborModelVizSettings::SetNearestNeighborIds

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborModelVizSettings.h, строка 47 · function

```
void UNearestNeighborModelVizSettings::SetNearestNeighborIds(const TArray<int32> & InNearestNeighborIds)
```

Выполняет присваивание NearestNeighborIds из InNearestNeighborIds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в NearestNeighborIds значение InNearestNeighborIds
```

<a id="sym-81294"></a>

## UNearestNeighborOptimizedNetworkLoader::LoadOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborOptimizedNetworkLoader.h, строка 21 · prototype

```
bool UNearestNeighborOptimizedNetworkLoader::LoadOptimizedNetwork(const FString & OnnxPath)
```

Явное объявление · строки 21–21

```
21 Объявляет событие UNearestNeighborOptimizedNetworkLoader::LoadOptimizedNetwork для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-81295"></a>

## UNearestNeighborOptimizedNetworkLoader::SetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborOptimizedNetworkLoader.h, строка 23 · prototype

```
void UNearestNeighborOptimizedNetworkLoader::SetOptimizedNetwork(UNearestNeighborOptimizedNetwork * InNetwork)
```

[Разбор связанной реализации](symbols-0082.md#sym-81046)

<a id="sym-81296"></a>

## UNearestNeighborOptimizedNetworkLoader::GetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Public/NearestNeighborOptimizedNetworkLoader.h, строка 26 · prototype

```
UNearestNeighborOptimizedNetwork * UNearestNeighborOptimizedNetworkLoader::GetOptimizedNetwork() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81047)

<a id="sym-81297"></a>

## UE::NearestNeighborModel::Private::FAnimEvaluator::FAnimEvaluator

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 23 · function

```
UE::NearestNeighborModel::Private::FAnimEvaluator::FAnimEvaluator(USkeleton & Skeleton)
```

AST · строки 23–32

```
25 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton.GetReferenceSkeleton();
26 Объявляет — const int32 NumBones = ReferenceSkeleton.GetNum();
27 Объявляет — TArray<uint16> BoneIndices = ::UE::NearestNeighborModel::FHelpers::Range<uint16>(NumBones);
28 Вызывает BoneContainer.SetUseRAWData(true)
29 Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(), Skeleton)
30 Вызывает OutPose.SetBoneContainer(&BoneContainer)
31 Вызывает OutCurve.InitFrom(BoneContainer)
```

<a id="sym-81298"></a>

## UE::NearestNeighborModel::Private::FAnimEvaluator::GetBoneTransforms

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 34 · function

```
TArray<FTransform> UE::NearestNeighborModel::Private::FAnimEvaluator::GetBoneTransforms(const UAnimSequence * Anim,int32 Frame)
```

AST · строки 34–65

```
36 Объявляет — TArray<FTransform> Empty;
37 Если (!Anim)
39   Возвращает Empty
41 Объявляет — const IAnimationDataModel* DataModel = Anim->GetDataModel();
42 Если (!DataModel)
44   Возвращает Empty
46 Если (Frame < 0 || Frame >= Anim->GetNumberOfSampledKeys())
48   Возвращает Empty
51 Объявляет — const double Time = FMath::Clamp(Anim->GetSamplingFrameRate().AsSeconds(Frame), 0., (double)Anim->GetPlayLength());
52 Объявляет — FAnimExtractContext ExtractionContext(Time);
53 Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
54 Вызывает Anim->GetAnimationPose(AnimationPoseData, ExtractionContext)
56 Объявляет — const int32 NumBones = BoneContainer.GetNumBones();
57 Объявляет — TArray<FTransform> Transforms;
58 Вызывает Transforms.SetNum(NumBones)
59 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
61   Объявляет — const FCompactPoseBoneIndex CompactIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(BoneIndex));
62   Записывает в Transforms[BoneIndex] значение OutPose[CompactIndex]
64 Возвращает Transforms
```

<a id="sym-81299"></a>

## UE::NearestNeighborModel::Private::GetNumVertices

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 74 · function

```
int32 UE::NearestNeighborModel::Private::GetNumVertices(UGeometryCacheTrack & Track)
```

AST · строки 74–82

```
76 Объявляет — FGeometryCacheMeshData MeshData;
77 Если (!Track.GetMeshDataAtSampleIndex(0, MeshData))
79   Возвращает 0
81 Возвращает MeshData.Positions.Num()
```

<a id="sym-81300"></a>

## UNearestNeighborAnimStream::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 85 · function

```
void UNearestNeighborAnimStream::Init(USkeleton * InSkeleton)
```

AST · строки 85–105

```
87 Если (!InSkeleton)
89   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Skeleton is None when initializing NearestNeighborAnimStream")
90   Завершает вызов без значения
92 Записывает в Skeleton значение InSkeleton
93 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
94 Объявляет — const int32 NumBones = ReferenceSkeleton.GetNum();
96 Вызывает PosKeys.SetNum(NumBones)
97 Вызывает RotKeys.SetNum(NumBones)
98 Вызывает ScaleKeys.SetNum(NumBones)
99 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
101   Вызывает PosKeys[BoneIndex].Reset()
102   Вызывает RotKeys[BoneIndex].Reset()
103   Вызывает ScaleKeys[BoneIndex].Reset()
```

<a id="sym-81301"></a>

## UNearestNeighborAnimStream::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 107 · function

```
bool UNearestNeighborAnimStream::IsValid() const
```

Результат определяет оператор != для левого операнда Skeleton и правого операнда nullptr.

AST · строки 107–110

```
109 Возвращает Skeleton != nullptr
```

<a id="sym-81302"></a>

## UNearestNeighborAnimStream::AppendFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 112 · function

```
bool UNearestNeighborAnimStream::AppendFrames(const UAnimSequence * Anim,TArray<int32> Frames)
```

AST · строки 112–158

```
114 Если (!IsValid() || !Anim)
116   Возвращает false
119 Объявляет — FMemMark Mark(FMemStack::Get());
120 Объявляет — using UE::NearestNeighborModel::Private::FAnimEvaluator;
121 Объявляет — FAnimEvaluator AnimEval(*Skeleton);
123 Объявляет — const int32 NumBones = PosKeys.Num();
124 Если (NumBones < 1)
126   Возвращает false
128 Объявляет — const int32 CurrentFrames = PosKeys[0].Num();
129 Объявляет — const int32 NewFrames = Frames.Num();
130 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
132   Вызывает check(PosKeys[Index].Num() == CurrentFrames)
133   Вызывает PosKeys[Index].SetNum(CurrentFrames + NewFrames)
134   Вызывает check(RotKeys[Index].Num() == CurrentFrames)
135   Вызывает RotKeys[Index].SetNum(CurrentFrames + NewFrames)
136   Вызывает check(ScaleKeys[Index].Num() == CurrentFrames)
137   Вызывает ScaleKeys[Index].SetNum(CurrentFrames + NewFrames)
139 Цикл — for (int32 Index = 0; Index < NewFrames; ++Index)
141   Объявляет — const int32 Frame = Frames[Index];
142   Объявляет — TArray<FTransform> BoneTransforms = AnimEval.GetBoneTransforms(Anim, Frame);
143   Если (BoneTransforms.IsEmpty())
145     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Frame %d not found in AnimSequence", Frame)
146     Возвращает false
148   Вызывает check (BoneTransforms.Num() == NumBones)
149   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
151     Объявляет — const FTransform& BoneTransform = BoneTransforms[BoneIndex];
152     Записывает в PosKeys[BoneIndex][CurrentFrames + Index] значение (FVector3f(BoneTransform.GetLocation()))
153     Записывает в RotKeys[BoneIndex][CurrentFrames + Index] значение (FQuat4f(BoneTransform.GetRotation()))
154     Записывает в ScaleKeys[BoneIndex][CurrentFrames + Index] значение FVector3f(BoneTransform.GetScale3D())
157 Возвращает true
```

<a id="sym-81303"></a>

## UNearestNeighborAnimStream::ToAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 160 · function

```
bool UNearestNeighborAnimStream::ToAnim(UAnimSequence * OutAnim) const
```

AST · строки 160–202

```
162 Если (!IsValid())
164   Возвращает false
166 Вызывает OutAnim->SetSkeleton(Skeleton)
167 Если (PosKeys.IsEmpty())
169   Возвращает true
171 Объявляет — const int32 NumKeys = PosKeys[0].Num();
172 Если (NumKeys == 0)
174   Возвращает true
176 Объявляет — const int32 NumBones = PosKeys.Num();
177 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
179   Если (PosKeys[BoneIndex].Num() != NumKeys || RotKeys[BoneIndex].Num() != NumKeys || ScaleKeys[BoneIndex].Num() != NumKeys)
181     Возвращает false
184 Объявляет — IAnimationDataController& Controller = OutAnim->GetController();
185 Вызывает Controller.OpenBracket(LOCTEXT("CreateNewAnim_Bracket", "Create New Anim"))
186 Вызывает Controller.InitializeModel()
187 Вызывает OutAnim->ResetAnimation()
188 Вызывает Controller.SetNumberOfFrames(NumKeys - 1)
189 Вызывает Controller.SetFrameRate(FFrameRate(30, 1))
190 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
191 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
193   Объявляет — const FName BoneName = ReferenceSkeleton.GetBoneName(BoneIndex);
194   Вызывает Controller.AddBoneCurve(BoneName)
195   Вызывает Controller.SetBoneTrackKeys(BoneName, PosKeys[BoneIndex], RotKeys[BoneIndex], ScaleKeys[BoneIndex])
198 Вызывает Controller.NotifyPopulated()
199 Вызывает Controller.CloseBracket()
201 Возвращает true
```

<a id="sym-81304"></a>

## UNearestNeighborGeometryCacheStream::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 204 · function

```
void UNearestNeighborGeometryCacheStream::Init(const UGeometryCache * InTemplateCache)
```

AST · строки 204–226

```
206 Если (!InTemplateCache)
208   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "TemplateCache is None when initializing NearestNeighborGeometryCacheStream")
209   Завершает вызов без значения
211 Записывает в TemplateCache значение InTemplateCache
212 Записывает в TemplateNumTracks значение TemplateCache->Tracks.Num()
213 Вызывает TemplateTrackNumVertices.SetNum(TemplateNumTracks)
214 Цикл — for (int32 TrackIndex = 0; TrackIndex < TemplateNumTracks; ++TrackIndex)
216   Объявляет — const TObjectPtr<UGeometryCacheTrack> Track = TemplateCache->Tracks[TrackIndex];
217   Объявляет — const int32 NumVertices = UE::NearestNeighborModel::Private::GetNumVertices(*Track);
218   Если (NumVertices == 0)
220     Вызывает UE_LOGF(LogNearestNeighborModel, Warning, "Track %d has no vertices", TrackIndex)
222   Записывает в TemplateTrackNumVertices[TrackIndex] значение NumVertices
224 Вызывает TrackToFrameToPositions.Empty()
225 Вызывает TrackToFrameToPositions.SetNum(TemplateNumTracks)
```

<a id="sym-81305"></a>

## UNearestNeighborGeometryCacheStream::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 228 · function

```
bool UNearestNeighborGeometryCacheStream::IsValid() const
```

Результат определяет оператор != для левого операнда TemplateCache и правого операнда nullptr.

AST · строки 228–231

```
230 Возвращает TemplateCache != nullptr
```

<a id="sym-81306"></a>

## UNearestNeighborGeometryCacheStream::AppendFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 233 · function

```
bool UNearestNeighborGeometryCacheStream::AppendFrames(const UGeometryCache * Cache,TArray<int32> Frames)
```

AST · строки 233–273

```
235 Если (!Cache || !IsValid())
237   Возвращает false
239 Объявляет — const int32 NumCacheFrames = UE::NearestNeighborModel::FHelpers::GetNumFrames(Cache);
240 Объявляет — const int32 NumTracks = Cache->Tracks.Num();
241 Если (NumTracks != TemplateNumTracks)
243   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Number of tracks in Cache (%d) is different from TemplateCache (%d)", NumTracks, TemplateNumTracks)
244   Возвращает false
246 Перебор — for (int32 Frame : Frames)
248   Если (Frame < 0 || Frame >= NumCacheFrames)
250     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Frame %d not found in GeometryCache", Frame)
251     Возвращает false
253   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
255     Объявляет — const TObjectPtr<UGeometryCacheTrack> Track = Cache->Tracks[TrackIndex];
256     Объявляет — FGeometryCacheMeshData MeshData;
257     Если (!Track->GetMeshDataAtSampleIndex(Frame, MeshData))
259       Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Frame %d cannot be retrieved in GeometryCache", Frame)
260       Возвращает false
262     Объявляет — TArray<FVector3f>& Positions = MeshData.Positions;
263     Если (Positions.Num() != TemplateTrackNumVertices[TrackIndex])
265       Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Number of vertices in Frame %d of Track %d (%d) is different from TemplateCache (%d)", Frame, TrackIndex, Positions.Num(), TemplateTrackNumVertices[TrackIndex])
266       Возвращает false
268     Объявляет — TArray<TArray<FVector3f>>& FrameToPositions = TrackToFrameToPositions[TrackIndex];
269     Вызывает FrameToPositions.Add(MoveTemp(Positions))
272 Возвращает true
```

<a id="sym-81307"></a>

## UNearestNeighborGeometryCacheStream::ToGeometryCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.cpp, строка 275 · function

```
bool UNearestNeighborGeometryCacheStream::ToGeometryCache(UGeometryCache * OutCache)
```

AST · строки 275–300

```
277 Если (!OutCache)
279   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "OutCache is None when converting NearestNeighborGeometryCacheStream to GeometryCache")
280   Возвращает false
282 Если (!IsValid())
284   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "TemplateCache is None when converting NearestNeighborGeometryCacheStream to GeometryCache")
285   Возвращает false
287 Объявляет — using UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter;
288 Объявляет — using UE::GeometryCacheHelpers::AddTrackWritersFromTemplateCache;
289 Операция — using FTrackWriter = FGeometryCacheConstantTopologyWriter::FTrackWriter;
291 Объявляет — FGeometryCacheConstantTopologyWriter Writer(*OutCache);
292 Объявляет — const int32 NumAdded = AddTrackWritersFromTemplateCache(Writer, *TemplateCache);
293 Вызывает check(NumAdded == TemplateNumTracks)
294 Цикл — for (int32 TrackIndex = 0; TrackIndex < TemplateNumTracks; ++TrackIndex)
296   Объявляет — FTrackWriter& TrackWriter = Writer.GetTrackWriter(TrackIndex);
297   Вызывает TrackWriter.WriteAndClose(TrackToFrameToPositions[TrackIndex])
299 Возвращает true
```

<a id="sym-81308"></a>

## UNearestNeighborAnimStream::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 18 · prototype

```
UE_API void UNearestNeighborAnimStream::Init(USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-0082.md#sym-81300)

<a id="sym-81309"></a>

## UNearestNeighborAnimStream::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 21 · prototype

```
UE_API bool UNearestNeighborAnimStream::IsValid() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81301)

<a id="sym-81310"></a>

## UNearestNeighborAnimStream::AppendFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 24 · prototype

```
UE_API bool UNearestNeighborAnimStream::AppendFrames(const UAnimSequence * Anim,TArray<int32> Frames)
```

[Разбор связанной реализации](symbols-0082.md#sym-81302)

<a id="sym-81311"></a>

## UNearestNeighborAnimStream::ToAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 27 · prototype

```
UE_API bool UNearestNeighborAnimStream::ToAnim(UAnimSequence * OutAnim) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81303)

<a id="sym-81312"></a>

## UNearestNeighborGeometryCacheStream::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 43 · prototype

```
UE_API void UNearestNeighborGeometryCacheStream::Init(const UGeometryCache * InTemplateCache)
```

[Разбор связанной реализации](symbols-0082.md#sym-81304)

<a id="sym-81313"></a>

## UNearestNeighborGeometryCacheStream::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 46 · prototype

```
UE_API bool UNearestNeighborGeometryCacheStream::IsValid() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81305)

<a id="sym-81314"></a>

## UNearestNeighborGeometryCacheStream::AppendFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 49 · prototype

```
UE_API bool UNearestNeighborGeometryCacheStream::AppendFrames(const UGeometryCache * Cache,TArray<int32> Frames)
```

[Разбор связанной реализации](symbols-0082.md#sym-81306)

<a id="sym-81315"></a>

## UNearestNeighborGeometryCacheStream::ToGeometryCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorHelpers.h, строка 52 · prototype

```
UE_API bool UNearestNeighborGeometryCacheStream::ToGeometryCache(UGeometryCache * OutCache)
```

[Разбор связанной реализации](symbols-0082.md#sym-81307)

<a id="sym-81316"></a>

## UE::NearestNeighborModel::Private::AddFloatArrayToDeltaArray

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 35 · function

```
void UE::NearestNeighborModel::Private::AddFloatArrayToDeltaArray(TConstArrayView<float> FloatArr,TConstArrayView<int32> VertexMap,TConstArrayView<float> VertexWeights,TArrayView<FVector3f> OutDeltaArr)
```

AST · строки 35–47

```
37 Объявляет — const int32 SectionNumVerts = VertexMap.Num();
38 Вызывает check(FloatArr.Num() == SectionNumVerts * 3)
39 Вызывает check(VertexWeights.Num() == SectionNumVerts)
40 Цикл — for (int32 Index = 0; Index < SectionNumVerts; ++Index)
42   Объявляет — const int32 FloatIndex = Index * 3;
43   Объявляет — const int32 DeltaIndex = VertexMap[Index];
44   Объявляет — const float Weight = VertexWeights[Index];
45   Записывает в OutDeltaArr[DeltaIndex] значение FVector3f(FloatArr[FloatIndex], FloatArr[FloatIndex + 1], FloatArr[FloatIndex + 2]) * Weight
```

<a id="sym-81317"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::MakeInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 50 · function

```
UE::MLDeformer::FMLDeformerEditorModel * UE::NearestNeighborModel::FNearestNeighborEditorModel::MakeInstance()
```

AST · строки 50–53

```
52 Возвращает new FNearestNeighborEditorModel()
```

<a id="sym-81318"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 55 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::Init(const InitSettings & InitSettings)
```

AST · строки 55–79

```
57 Вызывает FMLDeformerMorphModelEditorModel::Init(InitSettings)
58 Вызывает InitInputInfo(Model->GetInputInfo())
59 Записывает в VertexMapSelector значение MakeUnique<FVertexMapSelector>()
60 Вызывает VertexMapSelector->Update(Model->GetSkeletalMesh())
61 Объявляет — UNearestNeighborModel* NearestNeighborModel = GetCastModel();
62 Если (!NearestNeighborModel)
64   Завершает вызов без значения
68 Если (NearestNeighborModel->GetNumSections() == 0)
70   Вызывает CreateDefaultSection()
73 Объявляет — const int32 NumSections = NearestNeighborModel->GetNumSections();
74 Если (UNearestNeighborModelVizSettings* const NNViz = GetCastVizSettings())
76   Записывает в VertVizSelector значение MakeUnique<FVertVizSelector>(NNViz)
77   Вызывает VertVizSelector->Update(NumSections)
```

<a id="sym-81319"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplerObject

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 81 · function

```
TSharedPtr<UE::MLDeformer::FMLDeformerSampler> UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplerObject() const
```

AST · строки 81–84

```
83 Возвращает MakeShared<FNearestNeighborGeomCacheSampler>()
```

<a id="sym-81320"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateActors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 86 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateActors(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 86–107

```
88 Вызывает FMLDeformerMorphModelEditorModel::CreateActors(InPersonaPreviewScene)
90 Объявляет — UWorld* const World = InPersonaPreviewScene->GetWorld();
91 Если (!World)
93   Завершает вызов без значения
96 Если (NearestNeighborActor)
98   Вызывает EditorActors.Remove(NearestNeighborActor)
99   Если (NearestNeighborActor->GetActor())
101     Вызывает World->DestroyActor(NearestNeighborActor->GetActor(), true)
104 Записывает в NearestNeighborActor значение CreateNearestNeighborActor(World)
105 Вызывает UpdateNearestNeighborActor(*NearestNeighborActor)
106 Вызывает EditorActors.Add(NearestNeighborActor)
```

<a id="sym-81321"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Tick

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 109 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 109–118

```
111 Вызывает FMLDeformerEditorModel::Tick(ViewportClient, DeltaTime)
112 Если (NearestNeighborActor)
114   Вызывает UpdateNearestNeighborActor(*NearestNeighborActor)
115   Вызывает NearestNeighborActor->Tick()
117 Вызывает UpdateNearestNeighborIds()
```

<a id="sym-81322"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::InitInputInfo

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 120 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

AST · строки 120–125

```
122 Вызывает FMLDeformerEditorModel::InitInputInfo(InputInfo)
123 Объявляет — UNearestNeighborModelInputInfo* NearestNeighborInputInfo = static_cast<UNearestNeighborModelInputInfo*>(InputInfo);
124 Вызывает NearestNeighborInputInfo->InitRefBoneRotations(Model->GetSkeletalMesh())
```

<a id="sym-81323"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTrainingDeviceList

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 127 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTrainingDeviceList()
```

AST · строки 127–138

```
131 Объявляет — UNearestNeighborTrainingModel* TrainingModel = UE::MLDeformer::NewDerivedObject<UNearestNeighborTrainingModel>();
132 Если (TrainingModel)
134   Вызывает TrainingModel->Init(this)
135   Вызывает TrainingModel->UpdateAvailableDevices()
136   Вызывает TrainingModel->ConditionalBeginDestroy()
```

<a id="sym-81324"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Train

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 140 · function

```
ETrainingResult UE::NearestNeighborModel::FNearestNeighborEditorModel::Train()
```

AST · строки 140–163

```
142 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
143 Если (!NearestNeighborModel)
145   Возвращает ETrainingResult::FailPythonError
147 Если (OpFlag::HasError(NearestNeighborModel->UpdateForTraining()))
149   Возвращает ETrainingResult::FailPythonError
151 Если (!NearestNeighborModel->IsReadyForTraining())
153   Возвращает ETrainingResult::FailPythonError
155 Объявляет — const int32 NumFrames = GetNumFramesForTraining();
156 Объявляет — const int32 NumBasis = NearestNeighborModel->GetTotalNumBasis();
157 Если (NumFrames <= NumBasis)
159   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Training frames (%d) must be greater than the number of basis (%d)", NumFrames, NumBasis)
160   Возвращает ETrainingResult::FailPythonError
162 Возвращает TrainModel<UNearestNeighborTrainingModel>(this)
```

<a id="sym-81325"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::LoadTrainedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 165 · function

```
bool UE::NearestNeighborModel::FNearestNeighborEditorModel::LoadTrainedNetwork() const
```

AST · строки 165–183

```
167 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
168 Если (NearestNeighborModel)
170   Объявляет — const FString File = NearestNeighborModel->GetModelDir() / TEXT("NearestNeighborModel.ubnne");
171   Объявляет — const bool bSuccess = NearestNeighborModel->LoadOptimizedNetworkFromFile(File);
172   Если (bSuccess)
174     Объявляет — UNearestNeighborModelInstance* ModelInstance = GetTestNearestNeighborModelInstance();
175     Если (ModelInstance)
177       Вызывает ModelInstance->InitOptimizedNetworkInstance()
178       Возвращает true
182 Возвращает false
```

<a id="sym-81326"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPostTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 185 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

AST · строки 185–200

```
187 Если (UNearestNeighborModel* const NearestNeighborModel = GetCastModel())
189   Если (TrainingResult == ETrainingResult::Success || (TrainingResult == ETrainingResult::Aborted && bUsePartiallyTrainedWhenAborted))
191     Вызывает NearestNeighborModel->InvalidateInference()
192     Если (NearestNeighborModel->DoesUseFileCache())
194       Вызывает NearestNeighborModel->UpdateFileCache()
197   Вызывает NearestNeighborModel->UpdateForInference()
199 Вызывает FMLDeformerMorphModelEditorModel::OnPostTraining(TrainingResult, bUsePartiallyTrainedWhenAborted)
```

<a id="sym-81327"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTrainingInputAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 202 · function

```
FMLDeformerTrainingInputAnim * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTrainingInputAnim(int32 Index) const
```

AST · строки 202–225

```
204 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
205 Если (!NearestNeighborModel)
207   Возвращает nullptr
209 Объявляет — TArray<FMLDeformerGeomCacheTrainingInputAnim>& TrainingInputAnims = NearestNeighborModel->GetTrainingInputAnims();
210 Объявляет — const int32 NumTrainingAnims = TrainingInputAnims.Num();
211 Объявляет — const int32 NumSections = NearestNeighborModel->GetNumSections();
212 Если (Index >= 0 && Index < NumTrainingAnims)
214   Возвращает &TrainingInputAnims[Index]
216 Иначе
216   Если (Index >= NumTrainingAnims && Index < NumTrainingAnims + NumSections)
218     Объявляет — const int32 SectionIndex = Index - NumTrainingAnims;
219     Возвращает NearestNeighborModel->GetNearestNeighborAnim(SectionIndex)
221   Иначе
223     Возвращает nullptr
```

<a id="sym-81328"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTimelineTrainingAnimList

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 227 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTimelineTrainingAnimList()
```

AST · строки 227–265

```
229 Объявляет — TArray<TSharedPtr<FMLDeformerTrainingInputAnimName>> NameList;
232 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
233 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
235   Объявляет — const FMLDeformerTrainingInputAnim* Anim = GetTrainingInputAnim(AnimIndex);
236   Если (Anim)
238     Если (Anim->IsValid())
240       Объявляет — TSharedPtr<FMLDeformerTrainingInputAnimName> AnimName = MakeShared<FMLDeformerTrainingInputAnimName>();
241       Записывает в AnimName->TrainingInputAnimIndex значение AnimIndex
242       Записывает в AnimName->Name значение FString::Printf(TEXT("[#%d] %s"), AnimIndex, *Anim->GetAnimSequence()->GetName())
243       Вызывает NameList.Emplace(AnimName)
248 Если (const UNearestNeighborModel* const NearestNeighborModel = GetCastModel())
250   Объявляет — const int32 NumSections = NearestNeighborModel->GetNumSections();
251   Цикл — for (int32 Index = 0; Index < NumSections; ++Index)
253     Объявляет — const FMLDeformerTrainingInputAnim* Anim = NearestNeighborModel->GetNearestNeighborAnim(Index);
254     Если (Anim && Anim->IsValid())
256       Объявляет — TSharedPtr<FMLDeformerTrainingInputAnimName> AnimName = MakeShared<FMLDeformerTrainingInputAnimName>();
257       Записывает в AnimName->TrainingInputAnimIndex значение Index + NumAnims
258       Записывает в AnimName->Name значение FString::Printf(TEXT("Neighbor[#%d] %s"), Index, *Anim->GetAnimSequence()->GetName())
259       Вызывает NameList.Emplace(AnimName)
264 Вызывает SetTimelineAnimNames(NameList)
```

<a id="sym-81329"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 267 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 267–302

```
269 Вызывает FMLDeformerMorphModelEditorModel::OnPropertyChanged(PropertyChangedEvent)
270 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
271 Если (Property == nullptr)
273   Завершает вызов без значения
275 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
276 Если (!NearestNeighborModel)
278   Завершает вызов без значения
281 Если (Property->GetFName() == UMLDeformerModel::GetSkeletalMeshPropertyName())
283   Если (VertexMapSelector.IsValid())
285     Вызывает VertexMapSelector->Update(NearestNeighborModel->GetSkeletalMesh())
289 Если (Property->GetFName() == UNearestNeighborModel::GetSectionsPropertyName())
291   Если (VertVizSelector.IsValid())
293     Вызывает VertVizSelector->Update(NearestNeighborModel->GetNumSections())
295   Вызывает UpdateTimelineTrainingAnimList()
298 Если (Property->GetFName() == UNearestNeighborModelSection::GetNeighborPosesPropertyName())
300   Вызывает UpdateTimelineTrainingAnimList()
```

<a id="sym-81330"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Render

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 304 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 304–366

```
306 Вызывает FMLDeformerMorphModelEditorModel::Render(View, Viewport, PDI)
307 Объявляет — const FMLDeformerSampler* Sampler = GetSamplerForActiveAnim();
308 Если (!Sampler || !Sampler->IsInitialized())
310   Завершает вызов без значения
313 Объявляет — const UNearestNeighborModelVizSettings* VizSettings = GetCastVizSettings();
314 Если (!VizSettings)
316   Завершает вызов без значения
319 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
321   Объявляет — const TArray<FVector3f>& LinearSkinnedPositions = Sampler->GetSkinnedVertexPositions();
322   Объявляет — bool bDrawVerts = VizSettings->bDrawVerts;
325   Объявляет — const UE::MLDeformer::FMLDeformerEditorActor* BaseActor = FindEditorActor(UE::MLDeformer::ActorID_Train_Base);
326   Если (BaseActor)
328     Обновляет bDrawVerts операцией &= с !BaseActor->IsPlaying()
332   Если (bDrawVerts)
334     Объявляет — const FLinearColor VertsColor0 = FNearestNeighborModelEditorStyle::Get().GetColor("NearestNeighborModel.Verts.VertsColor0");
335     Объявляет — const FLinearColor VertsColor1 = FNearestNeighborModelEditorStyle::Get().GetColor("NearestNeighborModel.Verts.VertsColor1");
336     Объявляет — const uint8 DepthGroup = VizSettings->GetXRayDeltas() ? 100 : 0;
337     Объявляет — const float PointSize = 5;
338     Объявляет — const int32 SectionIndex = VizSettings->VertVizSectionIndex;
339     Если (SectionIndex != INDEX_NONE)
341       Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
342       Если (NearestNeighborModel)
344         Объявляет — TConstArrayView<int32> VertexMap = NearestNeighborModel->GetSection(SectionIndex).GetVertexMap();
345         Объявляет — TConstArrayView<float> VertexWeights = NearestNeighborModel->GetSection(SectionIndex).GetVertexWeights();
346         Цикл — for (int32 Index = 0; Index < VertexMap.Num(); ++Index)
348           Объявляет — const int32 ArrayIndex = 3 * VertexMap[Index];
349           Объявляет — const float Weight = VertexWeights[Index];
350           Объявляет — const FLinearColor VertsColor = FMath::Lerp(VertsColor0, VertsColor1, Weight);
351           Объявляет — const FVector VertexPos = (FVector)LinearSkinnedPositions[VertexMap[Index]];
352           Вызывает PDI->DrawPoint(VertexPos, VertsColor, PointSize, DepthGroup)
356     Иначе
358       Цикл — for (int32 Index = 0; Index < LinearSkinnedPositions.Num(); ++Index)
360         Объявляет — const FVector VertexPos = (FVector)LinearSkinnedPositions[Index];
361         Вызывает PDI->DrawPoint(VertexPos, VertsColor1, PointSize, DepthGroup)
```

<a id="sym-81331"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertexMapSelector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 368 · function

```
FVertexMapSelector * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertexMapSelector() const
```

Возвращает результат VertexMapSelector.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает VertexMapSelector.Get()
```

<a id="sym-81332"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertVizSelector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 373 · function

```
FVertVizSelector * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertVizSelector() const
```

Возвращает результат VertVizSelector.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает VertVizSelector.Get()
```

<a id="sym-81333"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 378 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplers()
```

AST · строки 378–396

```
380 Вызывает FMLDeformerMorphModelEditorModel::CreateSamplers()
381 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
382 Если (!NearestNeighborModel)
384   Завершает вызов без значения
387 Объявляет — const int32 NumTrainingAnims = GetNumTrainingInputAnims();
388 Объявляет — const int32 NumSections = NearestNeighborModel->GetNumSections();
389 Цикл — for (int32 Index = 0; Index < NumSections; ++Index)
391   Объявляет — TSharedPtr<FNearestNeighborGeomCacheSampler> Sampler = StaticCastSharedPtr<FNearestNeighborGeomCacheSampler>(CreateSamplerObject());
392   Вызывает check(Sampler.IsValid())
393   Вызывает Sampler->Init(this, NumTrainingAnims + Index)
394   Вызывает Samplers.Add(Sampler)
```

<a id="sym-81334"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::IsAnimIndexValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 398 · function

```
bool UE::NearestNeighborModel::FNearestNeighborEditorModel::IsAnimIndexValid(int32 Index) const
```

AST · строки 398–408

```
400 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
401 Если (!NearestNeighborModel)
403   Возвращает false
405 Объявляет — const int32 NumSections = NearestNeighborModel->GetNumSections();
406 Объявляет — const int32 NumTrainingAnims = GetNumTrainingInputAnims();
407 Возвращает FMath::IsWithin(Index, 0, NumTrainingAnims + NumSections)
```

<a id="sym-81335"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 410 · function

```
UNearestNeighborModel * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastModel() const
```

AST · строки 410–413

```
412 Возвращает Cast<UNearestNeighborModel>(Model.Get())
```

<a id="sym-81336"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateNearestNeighborActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 415 · function

```
FNearestNeighborEditorModelActor * UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateNearestNeighborActor(UWorld * World) const
```

AST · строки 415–448

```
417 Объявляет — static FLinearColor LabelColor = FNearestNeighborModelEditorStyle::Get().GetColor("NearestNeighborModel.NearestNeighborActors.LabelColor");
418 Объявляет — static FLinearColor WireframeColor = FNearestNeighborModelEditorStyle::Get().GetColor("NearestNeighborModel.NearestNeighborActors.WireframeColor");
419 Объявляет — static FName ActorName = FName("NearestNeighborActor");
420 Объявляет — static FText LabelText = LOCTEXT("NearestNeighborLabelText", "Nearest Neighbor");
421 Объявляет — static int32 ActorID = ActorID_NearestNeighborActors;
423 Объявляет — FActorSpawnParameters SpawnParams;
424 Записывает в SpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), ActorName)
425 Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
426 Вызывает Actor->SetFlags(RF_Transient)
429 Объявляет — UGeometryCacheComponent* GeomCacheComponent = NewObject<UGeometryCacheComponent>(Actor);
430 Вызывает GeomCacheComponent->RegisterComponent()
431 Вызывает GeomCacheComponent->SetOverrideWireframeColor(true)
432 Вызывает GeomCacheComponent->SetWireframeOverrideColor(WireframeColor)
433 Вызывает GeomCacheComponent->MarkRenderStateDirty()
434 Вызывает GeomCacheComponent->SetVisibility(false)
435 Вызывает Actor->SetRootComponent(GeomCacheComponent)
438 Объявляет — UE::MLDeformer::FMLDeformerEditorActor::FConstructSettings Settings;
439 Записывает в Settings.Actor значение Actor
440 Записывает в Settings.TypeID значение ActorID
441 Записывает в Settings.LabelColor значение LabelColor
442 Записывает в Settings.LabelText значение LabelText
443 Записывает в Settings.bIsTrainingActor значение false
445 Объявляет — FNearestNeighborEditorModelActor* NewActor = new FNearestNeighborEditorModelActor(Settings);
446 Вызывает NewActor->SetGeometryCacheComponent(GeomCacheComponent)
447 Возвращает NewActor
```

<a id="sym-81337"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 450 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborActor(FNearestNeighborEditorModelActor & Actor) const
```

AST · строки 450–496

```
452 Объявляет — using namespace UE::MLDeformer;
454 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
455 Если (!NearestNeighborModel)
457   Завершает вызов без значения
459 Объявляет — const UNearestNeighborModelVizSettings* NNViz = GetCastVizSettings();
460 Если (!NNViz)
462   Завершает вызов без значения
464 Объявляет — const int32 SectionIndex = NNViz->NearestNeighborActorSectionIndex;
465 Объявляет — const int32 NumSections = NearestNeighborModel->GetNumSections();
466 Если (SectionIndex < 0 || SectionIndex >= NumSections)
468   Завершает вызов без значения
471 Объявляет — float MaxOffset = 0.0f;
472 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
474   Если (EditorActor && EditorActor->GetTypeID() != ActorID_NearestNeighborActors && EditorActor->IsVisible())
478     Записывает в MaxOffset значение FMath::Max(EditorActor->GetMeshOffsetFactor(), MaxOffset)
482 Вызывает Actor.SetMeshOffsetFactor(MaxOffset + 1.0f)
484 Объявляет — UGeometryCache* const GeomCache = NearestNeighborModel->GetSection(SectionIndex).GetMutableNeighborMeshes();
485 Если (!GeomCache)
487   Завершает вызов без значения
489 Вызывает Actor.SetGeometryCache(GeomCache)
490 Объявляет — const UMLDeformerComponent* MLDeformerComponent = GetTestMLDeformerComponent();
491 Если (!MLDeformerComponent)
493   Завершает вызов без значения
495 Вызывает Actor.SetTrackedComponent(MLDeformerComponent, SectionIndex)
```

<a id="sym-81338"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Update

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 498 · function

```
EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::Update()
```

AST · строки 498–553

```
500 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
501 Если (!NearestNeighborModel)
503   Возвращает EOpFlag::Error
505 Если (!NearestNeighborModel->IsReadyForTraining())
507   Если (IsTrained())
509     Вызывает NearestNeighborModel->ClearOptimizedNetwork()
511   Возвращает EOpFlag::Error
513 Объявляет — EOpFlag UpdateResult = CheckNetwork();
514 Если (OpFlag::HasError(UpdateResult))
516   Возвращает UpdateResult
518 Если (!IsReadyForTraining())
520   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Model is not ready for training. Please check if training data is not empty or reload MLDeformer editor.")
521   Возвращает EOpFlag::Error
523 Обновляет UpdateResult операцией |= с UpdateNearestNeighborData()
524 Если (OpFlag::HasError(UpdateResult))
526   Возвращает UpdateResult
528 Обновляет UpdateResult операцией |= с NearestNeighborModel->UpdateForInference()
529 Если (OpFlag::HasError(UpdateResult))
531   Возвращает UpdateResult
533 Вызывает UpdateNearestNeighborActor(*NearestNeighborActor)
534 Обновляет UpdateResult операцией |= с UpdateMorphDeltas()
535 Если (OpFlag::HasError(UpdateResult))
537   Возвращает UpdateResult
539 Вызывает InitEngineMorphTargets(NearestNeighborModel->GetMorphTargetDeltas())
540 Объявляет — const int32 LOD = 0;
541 Объявляет — const TSharedPtr<const FExternalMorphSet> MorphSet = NearestNeighborModel->GetMorphTargetSet(LOD);
542 Если (MorphSet.IsValid() && MorphSet->MorphBuffers.IsMorphResourcesInitialized())
544   Вызывает NearestNeighborModel->UpdateMorphTargetsLastWriteTime()
546 Иначе
548   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Morph target set is empty")
549   Обновляет UpdateResult операцией |= с EOpFlag::Error
551 Вызывает SetDefaultDeformerGraphIfNeeded()
552 Возвращает UpdateResult
```

<a id="sym-81339"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::OnUpdateClicked

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 555 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::OnUpdateClicked()
```

AST · строки 555–566

```
557 Объявляет — EOpFlag Result = Update();
558 Если (OpFlag::HasError(Result))
560   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("UpdateErrorMessage", "Update failed. Please check Output Log for details") , LOCTEXT("UpdateErrorWindowTitle", "Update Results"))
562 Иначе
562   Если (OpFlag::HasWarning(Result))
564     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("UpdateWarningMessage", "Update succeeded with warnings. Please check Output Log for details"), LOCTEXT("UpdateWarningWindowTitle", "Update Results"))
```

<a id="sym-81340"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::ClearReferences

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 568 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::ClearReferences()
```

AST · строки 568–584

```
570 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
571 Если (NearestNeighborModel)
573   Вызывает NearestNeighborModel->ClearReferences()
575 Если (Editor->GetModelDetailsView())
577   Вызывает Editor->GetModelDetailsView()->ForceRefresh()
579 Если (Editor->GetVizSettingsDetailsView())
581   Вызывает Editor->GetVizSettingsDetailsView()->ForceRefresh()
583 Вызывает UpdateIsReadyForTrainingState()
```

<a id="sym-81341"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CheckNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 586 · function

```
EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::CheckNetwork()
```

AST · строки 586–609

```
588 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
589 Если (!NearestNeighborModel)
591   Возвращает EOpFlag::Error
594 Если (!NearestNeighborModel->GetOptimizedNetwork().IsValid())
596   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Network is empty. Please (re-)train model.")
597   Возвращает EOpFlag::Error
600 Объявляет — const int32 NumNetworkWeights = NearestNeighborModel->GetNumNetworkOutputs();
601 Объявляет — const int32 NumBasis = NearestNeighborModel->GetTotalNumBasis();
602 Если (NumNetworkWeights != NumBasis)
604   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Network output dimension %d does not equal to total number of basis %d. Network needs to be re-trained.", NumNetworkWeights, NumBasis)
605   Возвращает EOpFlag::Error
608 Возвращает EOpFlag::Success
```

<a id="sym-81342"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 611 · function

```
EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborData()
```

AST · строки 611–637

```
613 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
614 Если (!NearestNeighborModel)
616   Возвращает EOpFlag::Error
618 Если (!IsTrained())
620   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Network is not trained. Nearest neighbor data cannot be updated.")
621   Возвращает EOpFlag::Error
623 Если (NearestNeighborModel->GetNumNetworkOutputs() != NearestNeighborModel->GetTotalNumBasis())
625   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Network output dimension %d does not equal to total number of basis %d. Please re-train network.", NearestNeighborModel->GetNumNetworkOutputs(), NearestNeighborModel->GetTotalNumBasis())
626   Возвращает EOpFlag::Error
629 Объявляет — UNearestNeighborTrainingModel* TrainingModel = UE::MLDeformer::NewDerivedObject<UNearestNeighborTrainingModel>();
630 Если (!TrainingModel)
632   Возвращает EOpFlag::Error
634 Вызывает TrainingModel->Init(this)
636 Возвращает ToOpFlag(TrainingModel->UpdateNearestNeighborData())
```

<a id="sym-81343"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateMorphDeltas

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 639 · function

```
EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateMorphDeltas()
```

AST · строки 639–756

```
641 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
642 Если (!NearestNeighborModel)
644   Возвращает EOpFlag::Error
646 Объявляет — EOpFlag Result = EOpFlag::Success;
648 Объявляет — const USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
649 Объявляет — const int32 NumBaseMeshVerts = Model->GetNumBaseMeshVerts();
650 Если (!SkelMesh || NumBaseMeshVerts == 0)
652   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh is empty. No morph targets are generated")
653   Возвращает EOpFlag::Error
656 Если (Model->GetVertexMap().IsEmpty())
658   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "VertexMap of the skeletal mesh is empty. No morph targets are generated")
659   Возвращает EOpFlag::Error
662 Объявляет — const int32 NumSections = NearestNeighborModel->GetNumSections();
663 Если (NumSections == 0)
665   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "There are no cloth sections. No morph targets are generated")
666   Возвращает EOpFlag::Error
669 Объявляет — const int32 NumImportedModelVerts = FMath::Max(NearestNeighborModel->GetVertexMap()) + 1;
670 Если (NumImportedModelVerts != NumBaseMeshVerts)
672   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Vertex count mismatch: imported model of SkeletalMesh has %d vertices and cached SkeletalMesh has %d vertices", NumImportedModelVerts, NumBaseMeshVerts)
673   Возвращает EOpFlag::Error
676 Объявляет — TArray<FVector3f> Deltas;
678 Объявляет — const int32 TotalNumBasis = NearestNeighborModel->GetTotalNumBasis();
679 Объявляет — const int32 TotalNumNeighbors = NearestNeighborModel->GetTotalNumNeighbors();
680 Вызывает Deltas.SetNumZeroed((1 + TotalNumBasis + TotalNumNeighbors) * NumBaseMeshVerts)
682 Объявляет — using Private::AddFloatArrayToDeltaArray;
683 Объявляет — int32 MorphOffset = 1;
684 Цикл — for (int32 SectionIndex = 0; SectionIndex < NearestNeighborModel->GetNumSections(); ++SectionIndex)
686   Объявляет — const FSection& Section = NearestNeighborModel->GetSection(SectionIndex);
687   Объявляет — TConstArrayView<int32> VertexMap = Section.GetVertexMap();
688   Объявляет — TConstArrayView<float> VertexWeights = Section.GetVertexWeights();
689   Если (VertexMap.IsEmpty())
691     Вызывает UE_LOGF(LogNearestNeighborModel, Warning, "Section %d has empty vertex map. No morph targets are generated for this section", SectionIndex)
692     Обновляет Result операцией |= с EOpFlag::Warning
693     Переходит к следующей итерации — continue;
695   Вызывает check(VertexMap.Num() == Section.GetNumVertices())
696   Вызывает check(VertexWeights.Num() == Section.GetNumVertices())
697   Объявляет — TArrayView<FVector3f> MeanDeltas(Deltas.GetData(), NumBaseMeshVerts);
698   Вызывает AddFloatArrayToDeltaArray(Section.GetVertexMean(), VertexMap, VertexWeights, MeanDeltas)
699   Объявляет — const int32 NumBasis = Section.GetNumBasis();
700   Объявляет — const int32 SectionNumVerts = Section.GetNumVertices();
701   Вызывает check(VertexMap.Num() == SectionNumVerts)
702   Цикл — for (int32 Index = 0; Index < NumBasis; ++Index)
704     Объявляет — TConstArrayView<float> BasisFloats(Section.GetBasis().GetData() + Index * SectionNumVerts * 3, SectionNumVerts * 3);
705     Объявляет — TArrayView<FVector3f> BasisDeltas(Deltas.GetData() + (MorphOffset + Index) * NumBaseMeshVerts, NumBaseMeshVerts);
706     Вызывает AddFloatArrayToDeltaArray(BasisFloats, VertexMap, VertexWeights, BasisDeltas)
708   Если (NearestNeighborModel->DoesUsePCA())
710     Обновляет MorphOffset операцией += с NumBasis
713 Если (!NearestNeighborModel->DoesUsePCA())
715   Обновляет MorphOffset операцией += с TotalNumBasis
718 Цикл — for (int32 SectionIndex = 0; SectionIndex < NearestNeighborModel->GetNumSections(); ++SectionIndex)
720   Объявляет — const FSection& Section = NearestNeighborModel->GetSection(SectionIndex);
721   Объявляет — TConstArrayView<int32> VertexMap = Section.GetVertexMap();
722   Объявляет — TConstArrayView<float> VertexWeights = Section.GetVertexWeights();
723   Если (VertexMap.IsEmpty())
726     Переходит к следующей итерации — continue;
728   Если (!Section.IsReadyForInference())
730     Вызывает UE_LOGF(LogNearestNeighborModel, Warning, "Section %d is not ready for inference. No morph targets are generated for this section", SectionIndex)
731     Обновляет Result операцией |= с EOpFlag::Warning
732     Переходит к следующей итерации — continue;
734   Объявляет — TArray<float> RuntimeNeighborOffsets;
735   Вызывает Section.GetRuntimeNeighborOffsets(RuntimeNeighborOffsets)
736   Объявляет — const int32 SectionNumVerts = Section.GetNumVertices();
737   Объявляет — const int32 SectionNumNeighbors = Section.GetRuntimeNumNeighbors();
738   Вызывает check(RuntimeNeighborOffsets.Num() == SectionNumVerts * 3 * SectionNumNeighbors)
739   Цикл — for (int32 Index = 0; Index < SectionNumNeighbors; ++Index)
741     Объявляет — TConstArrayView<float> NeighborOffsets(RuntimeNeighborOffsets.GetData() + Index * SectionNumVerts * 3, SectionNumVerts * 3);
742     Объявляет — TArrayView<FVector3f> NeighborDeltas(Deltas.GetData() + (MorphOffset + Index) * NumBaseMeshVerts, NumBaseMeshVerts);
743     Вызывает AddFloatArrayToDeltaArray(NeighborOffsets, VertexMap, VertexWeights, NeighborDeltas)
745   Обновляет MorphOffset операцией += с SectionNumNeighbors
748 Если (Deltas.Num() == 0)
750   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "All sections are empty. No morph targets are generated.")
751   Возвращает EOpFlag::Error
754 Вызывает GetCastModel()->SetMorphTargetDeltas(Deltas)
755 Возвращает Result
```

<a id="sym-81344"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborIds

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 758 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborIds()
```

AST · строки 758–777

```
760 Объявляет — const UNearestNeighborModelInstance* ModelInstance = GetTestNearestNeighborModelInstance();
761 Объявляет — const UNearestNeighborModel* NearestNeighborModel = GetCastModel();
762 Объявляет — UNearestNeighborModelVizSettings* NNViz = GetCastVizSettings();
763 Если (ModelInstance && NearestNeighborModel && NNViz)
765   Объявляет — const TArray<uint32>& NeighborIds = ModelInstance->GetNearestNeighborIds();
766   Объявляет — const int32 Num = FMath::Min(NeighborIds.Num(), NearestNeighborModel->GetNumSections());
767   Объявляет — TArray<int32> AssetNeighborIds;
768   Вызывает AssetNeighborIds.SetNum(Num)
769   Цикл — for(int32 Index = 0; Index < Num; ++Index)
771     Объявляет — const int32 NeighborId = NeighborIds[Index];
772     Объявляет — const TArray<int32>& IndexMap = NearestNeighborModel->GetSection(Index).GetAssetNeighborIndexMap();
773     Записывает в AssetNeighborIds[Index] значение IndexMap.IsValidIndex(NeighborId) ? IndexMap[NeighborId] : INDEX_NONE
775   Записывает в NNViz->NearestNeighborIds значение AssetNeighborIds
```

<a id="sym-81345"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastVizSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 779 · function

```
UNearestNeighborModelVizSettings * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastVizSettings() const
```

AST · строки 779–782

```
781 Возвращает Cast<UNearestNeighborModelVizSettings>(GetMorphModel()->GetVizSettings())
```

<a id="sym-81346"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestMLDeformerComponent

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 784 · function

```
UMLDeformerComponent * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestMLDeformerComponent() const
```

Возвращает результат FindMLDeformerComponent с аргументами UE::MLDeformer::ActorID_Test_MLDeformed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает FindMLDeformerComponent(UE::MLDeformer::ActorID_Test_MLDeformed)
```

<a id="sym-81347"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestSkeletalMeshComponent

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 789 · function

```
USkeletalMeshComponent * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestSkeletalMeshComponent() const
```

AST · строки 789–796

```
791 Если (const UMLDeformerComponent* MLDeformerComponent = GetTestMLDeformerComponent())
793   Возвращает MLDeformerComponent->GetSkeletalMeshComponent()
795 Возвращает nullptr
```

<a id="sym-81348"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestNearestNeighborModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 798 · function

```
UNearestNeighborModelInstance * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestNearestNeighborModelInstance() const
```

AST · строки 798–805

```
800 Если (const UMLDeformerComponent* MLDeformerComponent = FindMLDeformerComponent(UE::MLDeformer::ActorID_Test_MLDeformed))
802   Возвращает Cast<UNearestNeighborModelInstance>(MLDeformerComponent->GetModelInstance())
804 Возвращает nullptr
```

<a id="sym-81349"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateDefaultSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 807 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateDefaultSection()
```

AST · строки 807–827

```
809 Объявляет — UNearestNeighborModel* NearestNeighborModel = GetCastModel();
810 Вызывает VertexMapSelector->Update(Model->GetSkeletalMesh())
811 Вызывает NearestNeighborModel->AddSection(nullptr)
812 Объявляет — FSection* const Section = NearestNeighborModel->OnSectionAdded(0);
813 Объявляет — FString MapString;
814 Если (NearestNeighborModel->GetSkeletalMesh())
816   Объявляет — const TArray<FInt32Range> Ranges = NearestNeighborModel->GetMeshVertRanges(*NearestNeighborModel->GetSkeletalMesh());
817   Объявляет — const int32 MeshIndex = Section->GetMeshIndex();
818   Если (Ranges.IsValidIndex(MeshIndex))
820     Записывает в MapString значение FString::Printf(TEXT("%d-%d"), Ranges[MeshIndex].GetLowerBoundValue(), Ranges[MeshIndex].GetUpperBoundValue() - 1)
823 Вызывает Section->SetVertexMapString(MapString)
824 Вызывает NearestNeighborModel->InvalidateTrainingModelOnly()
825 Вызывает NearestNeighborModel->UpdateNetworkOutputDim()
826 Вызывает NearestNeighborModel->InvalidateTraining()
```

<a id="sym-81350"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 829 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

AST · строки 829–838

```
831 Вызывает FMLDeformerMorphModelEditorModel::CopyBaseSettingsFromModel(SourceEditorModel)
833 Объявляет — UNearestNeighborModel* NearestNeighborModel = GetCastModel();
836 Вызывает NearestNeighborModel->RemoveAllSections()
837 Вызывает CreateDefaultSection()
```

<a id="sym-81351"></a>

## UE::NearestNeighborModel::FVertexMapSelector::Update

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 840 · function

```
void UE::NearestNeighborModel::FVertexMapSelector::Update(const USkeletalMesh * SkelMesh)
```

AST · строки 840–871

```
842 Объявляет — constexpr int32 LODIndex = 0;
843 Если (!SkelMesh || !SkelMesh->HasMeshDescription(LODIndex))
845   Вызывает Reset()
846   Завершает вызов без значения
849 Объявляет — const FMeshDescription* MeshDescription = SkelMesh->GetMeshDescription(LODIndex);
850 Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
852 Объявляет — const FSkeletalMeshAttributesShared::FSourceGeometryPartNameConstRef NameRef = MeshAttributes.GetSourceGeometryPartNames();
853 Объявляет — const FSkeletalMeshAttributesShared::FSourceGeometryPartVertexOffsetAndCountConstRef PartOffsetAndCountRef = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts();
855 Вызывает Options.Reserve(MeshAttributes.GetNumSourceGeometryParts() + 1)
856 Вызывает VertexMapStrings.Reserve(MeshAttributes.GetNumSourceGeometryParts() + 1)
858 Перебор — for (const FSourceGeometryPartID GeometryPartID: MeshAttributes.SourceGeometryParts().GetElementIDs())
860   Объявляет — FName Name = NameRef.Get(GeometryPartID);
861   Объявляет — TArrayView<const int32> OffsetAndCount = PartOffsetAndCountRef.Get(GeometryPartID);
863   Объявляет — TSharedPtr<FString> Option = MakeShared<FString>(Name.ToString());
864   Объявляет — FString VertexMapString = FString::Printf(TEXT("%d-%d"), OffsetAndCount[0], OffsetAndCount[0] + OffsetAndCount[1] - 1);
865   Вызывает Options.Add(Option)
866   Вызывает VertexMapStrings.Add(Option, MoveTemp(VertexMapString))
869 Вызывает Options.Add(CustomString)
870 Вызывает VertexMapStrings.Add(CustomString, FString::Printf(TEXT("0-%d"), MeshDescription->Vertices().Num() - 1))
```

<a id="sym-81352"></a>

## UE::NearestNeighborModel::FVertexMapSelector::GetOptions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 873 · function

```
TArray<TSharedPtr<FString>> * UE::NearestNeighborModel::FVertexMapSelector::GetOptions()
```

Применяет унарный оператор & к Options и возвращает результат.

AST · строки 873–876

```
875 Возвращает &Options
```

<a id="sym-81353"></a>

## UE::NearestNeighborModel::FVertexMapSelector::OnSelectionChanged

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 878 · function

```
void UE::NearestNeighborModel::FVertexMapSelector::OnSelectionChanged(UNearestNeighborModelSection & Section,TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo) const
```

AST · строки 878–894

```
880 Объявляет — TSharedPtr<FString> SelectedItem = GetSelectedItem(Section);
881 Если (InSelectedItem != SelectedItem)
883   Вызывает Section.SetVertexMapString(VertexMapStrings[InSelectedItem])
884   Объявляет — const int32 Index = Options.Find(InSelectedItem);
885   Если (Index >= 0 && Index < Options.Num() - 1)
887     Вызывает Section.SetMeshIndex(Index)
889   Иначе
891     Вызывает Section.SetMeshIndex(INDEX_NONE)
```

<a id="sym-81354"></a>

## UE::NearestNeighborModel::FVertexMapSelector::GetSelectedItem

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 896 · function

```
TSharedPtr<FString> UE::NearestNeighborModel::FVertexMapSelector::GetSelectedItem(const UNearestNeighborModelSection & Section) const
```

AST · строки 896–911

```
898 Объявляет — const int32 MeshIndex = Section.GetMeshIndex();
899 Если (Options.IsValidIndex(MeshIndex))
901   Возвращает Options[MeshIndex]
903 Иначе
903   Если (!Options.IsEmpty())
905     Возвращает Options.Last()
907   Иначе
909     Возвращает nullptr
```

<a id="sym-81355"></a>

## UE::NearestNeighborModel::FVertexMapSelector::GetVertexMapString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 913 · function

```
FString UE::NearestNeighborModel::FVertexMapSelector::GetVertexMapString(const UNearestNeighborModelSection & Section) const
```

AST · строки 913–928

```
915 Объявляет — const int32 MeshIndex = Section.GetMeshIndex();
916 Если (Options.IsValidIndex(MeshIndex))
918   Возвращает VertexMapStrings[Options[MeshIndex]]
920 Иначе
920   Если (!Options.IsEmpty())
922     Возвращает VertexMapStrings[Options.Last()]
924   Иначе
926     Возвращает FString()
```

<a id="sym-81356"></a>

## UE::NearestNeighborModel::FVertexMapSelector::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 930 · function

```
bool UE::NearestNeighborModel::FVertexMapSelector::IsValid() const
```

AST · строки 930–933

```
932 Возвращает Options.Num() > 0 && Options.Num() == VertexMapStrings.Num()
```

<a id="sym-81357"></a>

## UE::NearestNeighborModel::FVertexMapSelector::Reset

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 935 · function

```
void UE::NearestNeighborModel::FVertexMapSelector::Reset()
```

AST · строки 935–939

```
937 Вызывает Options.Reset()
938 Вызывает VertexMapStrings.Reset()
```

<a id="sym-81358"></a>

## UE::NearestNeighborModel::FVertVizSelector::FVertVizSelector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 943 · function

```
UE::NearestNeighborModel::FVertVizSelector::FVertVizSelector(UNearestNeighborModelVizSettings * InSettings)
```

AST · строки 943–947

```
944 Инициализирует — : Settings(InSettings)
946 Вызывает Options.Add(MakeShared<FString>(TEXT("All Sections")))
```

<a id="sym-81359"></a>

## UE::NearestNeighborModel::FVertVizSelector::Update

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 949 · function

```
void UE::NearestNeighborModel::FVertVizSelector::Update(int32 NumSections)
```

AST · строки 949–963

```
951 Вызывает check (NumSections >= 0)
952 Если (NumSections < Options.Num() - 1)
954   Вызывает Options.SetNum(NumSections + 1)
956 Иначе
958   Цикл — for (int32 i = Options.Num() - 1; i < NumSections; ++i)
960     Вызывает Options.Add(MakeShared<FString>(FString::Printf(TEXT("Section %d"), i)))
```

<a id="sym-81360"></a>

## UE::NearestNeighborModel::FVertVizSelector::GetOptions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 965 · function

```
TArray<TSharedPtr<FString>> * UE::NearestNeighborModel::FVertVizSelector::GetOptions()
```

Применяет унарный оператор & к Options и возвращает результат.

AST · строки 965–968

```
967 Возвращает &Options
```

<a id="sym-81361"></a>

## UE::NearestNeighborModel::FVertVizSelector::OnSelectionChanged

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 970 · function

```
void UE::NearestNeighborModel::FVertVizSelector::OnSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo) const
```

AST · строки 970–981

```
972 Если (!Settings)
974   Завершает вызов без значения
976 Объявляет — const int32 Index = Options.Find(InSelectedItem);
977 Если (Index != INDEX_NONE)
979   Записывает в Settings->VertVizSectionIndex значение Index - 1
```

<a id="sym-81362"></a>

## UE::NearestNeighborModel::FVertVizSelector::GetSelectedItem

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 983 · function

```
TSharedPtr<FString> UE::NearestNeighborModel::FVertVizSelector::GetSelectedItem() const
```

AST · строки 983–990

```
985 Если (!Settings)
987   Возвращает nullptr
989 Возвращает Options[Settings->VertVizSectionIndex + 1]
```

<a id="sym-81363"></a>

## UE::NearestNeighborModel::FVertVizSelector::GetSectionIndex

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 992 · function

```
int32 UE::NearestNeighborModel::FVertVizSelector::GetSectionIndex(TSharedPtr<FString> Item) const
```

AST · строки 992–995

```
994 Возвращает Options.Find(Item) - 1
```

<a id="sym-81364"></a>

## UE::NearestNeighborModel::FVertVizSelector::SelectSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModel.cpp, строка 997 · function

```
void UE::NearestNeighborModel::FVertVizSelector::SelectSection(int32 SectionIndex)
```

AST · строки 997–1011

```
999 Если (!Settings)
1001   Завершает вызов без значения
1003 Если (SectionIndex < INDEX_NONE || SectionIndex >= Options.Num() - 1)
1005   Записывает в Settings->VertVizSectionIndex значение INDEX_NONE
1007 Иначе
1009   Записывает в Settings->VertVizSectionIndex значение SectionIndex
```

<a id="sym-81365"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::FNearestNeighborEditorModelActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModelActor.cpp, строка 11 · function

```
UE::NearestNeighborModel::FNearestNeighborEditorModelActor::FNearestNeighborEditorModelActor(const FConstructSettings & Settings)
```

AST · строки 11–14

```
12 Инициализирует — : FMLDeformerGeomCacheActor(Settings)
13 Пустое тело функции.
```

<a id="sym-81366"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::~FNearestNeighborEditorModelActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModelActor.cpp, строка 16 · prototype

```
UE::NearestNeighborModel::FNearestNeighborEditorModelActor::~FNearestNeighborEditorModelActor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81367"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetGeometryCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModelActor.cpp, строка 18 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetGeometryCache(UGeometryCache * InGeometryCache) const
```

AST · строки 18–24

```
20 Если (GeomCacheComponent)
22   Вызывает GeomCacheComponent->SetGeometryCache(InGeometryCache)
```

<a id="sym-81368"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetTrackedComponent

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModelActor.cpp, строка 26 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetTrackedComponent(const UMLDeformerComponent * InComponent,int32 InSectionIndex)
```

AST · строки 26–30

```
28 Записывает в TrackedComponent значение InComponent
29 Записывает в SectionIndex значение InSectionIndex
```

<a id="sym-81369"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::Tick

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborEditorModelActor.cpp, строка 32 · function

```
void UE::NearestNeighborModel::FNearestNeighborEditorModelActor::Tick() const
```

AST · строки 32–46

```
34 Если (GeomCacheComponent && GeomCacheComponent->GetGeometryCache() && TrackedComponent.IsValid())
36   Если (const UNearestNeighborModelInstance* ModelInstance = static_cast<UNearestNeighborModelInstance*>(TrackedComponent->GetModelInstance()))
38     Объявляет — const TArray<uint32> NearestNeighborIds = ModelInstance->GetNearestNeighborIds();
39     Если (NearestNeighborIds.IsValidIndex(SectionIndex))
41       Вызывает GeomCacheComponent->SetManualTick(true)
42       Вызывает GeomCacheComponent->TickAtThisTime(GeomCacheComponent->GetTimeAtFrame(NearestNeighborIds[SectionIndex]), false, false, false)
```

<a id="sym-81370"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Sample

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 22 · function

```
void UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Sample(int32 InAnimFrameIndex)
```

AST · строки 22–36

```
24 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = static_cast<UNearestNeighborModel*>(Model);
25 Объявляет — using UE::MLDeformer::EVertexDeltaSpace;
26 Если (NearestNeighborModel && NearestNeighborModel->DoesUseDualQuaternionDeltas() && VertexDeltaSpace == EVertexDeltaSpace::PreSkinning)
28   Вызывает FMLDeformerSampler::Sample(InAnimFrameIndex)
29   Вызывает UpdateSkinnedPositions()
30   Вызывает SampleDualQuaternionDeltas(InAnimFrameIndex)
32 Иначе
34   Вызывает FMLDeformerGeomCacheSampler::Sample(InAnimFrameIndex)
```

<a id="sym-81371"></a>

## UE::NearestNeighborModel::Private::GetAnimSequence

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 40 · function

```
UAnimSequence * UE::NearestNeighborModel::Private::GetAnimSequence(const USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 40–50

```
42 Если (SkeletalMeshComponent)
44   Если (UAnimSingleNodeInstance* SingleNodeInstance = Cast<UAnimSingleNodeInstance>(SkeletalMeshComponent->GetAnimInstance()))
46     Возвращает Cast<UAnimSequence>(SingleNodeInstance->GetCurrentAsset())
49 Возвращает nullptr
```

<a id="sym-81372"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CustomSample

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 53 · function

```
bool UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CustomSample(int32 Frame)
```

AST · строки 53–80

```
55 Если (!SkeletalMeshComponent)
57   Возвращает false
60 Объявляет — UAnimSequence* AnimSequence = Private::GetAnimSequence(SkeletalMeshComponent.Get());
61 Если (!AnimSequence)
63   Возвращает false
65 Записывает в AnimSequence->Interpolation значение EAnimInterpolationType::Step
66 Объявляет — const IAnimationDataModel* DataModel = AnimSequence->GetDataModel();
67 Если (!DataModel)
69   Возвращает false
71 Объявляет — const int32 NumKeys = DataModel->GetNumberOfKeys();
72 Если (Frame < 0 || Frame >= NumKeys)
74   Вызывает UE_LOGF(LogNearestNeighborModel, Warning, "AnimSequence only has %d keys, but being sampled with key %d", NumKeys, Frame)
75   Возвращает false
78 Вызывает Sample(Frame)
79 Возвращает true
```

<a id="sym-81373"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Customize

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 82 · function

```
void UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Customize(UAnimSequence * Anim,UGeometryCache * Cache)
```

AST · строки 82–114

```
84 Объявляет — const TObjectPtr<USkeletalMeshComponent> SkelMeshComp = GetSkeletalMeshComponent();
85 Если (SkelMeshComp)
87   Вызывает SkelMeshComp->SetAnimationMode(EAnimationMode::AnimationSingleNode)
88   Вызывает SkelMeshComp->SetAnimation(Anim)
89   Вызывает SkelMeshComp->SetPosition(0.0f)
90   Вызывает SkelMeshComp->SetPlayRate(1.0f)
91   Вызывает SkelMeshComp->Play(false)
92   Вызывает SkelMeshComp->RefreshBoneTransforms()
93   Если (SkelMeshComp->GetAnimInstance())
95     Вызывает SkelMeshComp->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
99 Объявляет — const TObjectPtr<UGeometryCacheComponent> GeomCacheComp = GetGeometryCacheComponent();
100 Если (GeomCacheComp)
102   Вызывает GeomCacheComp->SetGeometryCache(Cache)
103   Вызывает GeomCacheComp->ResetAnimationTime()
104   Вызывает GeomCacheComp->SetLooping(false)
105   Вызывает GeomCacheComp->SetManualTick(true)
106   Вызывает GeomCacheComp->SetPlaybackSpeed(1.0f)
107   Вызывает GeomCacheComp->Play()
110 Если (Anim && SkelMeshComp && Cache && GeomCacheComp)
112   Вызывает GenerateMeshMappings()
```

<a id="sym-81374"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::SampleDualQuaternionDeltas

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 116 · function

```
void UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::SampleDualQuaternionDeltas(int32 InAnimFrameIndex)
```

AST · строки 116–199

```
118 Объявляет — USkeletalMesh* const SkeletalMesh = SkeletalMeshComponent.Get() ? SkeletalMeshComponent->GetSkeletalMeshAsset() : nullptr;
119 Объявляет — UGeometryCache* const GeometryCache = GeometryCacheComponent->GetGeometryCache();
120 Если (!SkeletalMeshComponent || !SkeletalMesh || !GeometryCacheComponent || !GeometryCache)
122   Вызывает VertexDeltas.Reset(0)
123   Завершает вызов без значения
125 Объявляет — const FTransform& AlignmentTransform = Model->GetAlignmentTransform();
126 Объявляет — constexpr int32 LODIndex = 0;
127 Если (!SkeletalMesh->HasMeshDescription(LODIndex))
129   Вызывает VertexDeltas.Reset(0)
130   Завершает вызов без значения
132 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
133 Объявляет — const FSkinWeightVertexBuffer* SkinWeightBuffer = SkeletalMeshComponent->GetSkinWeightBuffer(LODIndex);
134 Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(LODIndex) || !SkinWeightBuffer)
136   Вызывает VertexDeltas.Reset(0)
137   Завершает вызов без значения
139 Объявляет — const FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
140 Объявляет — const FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LODIndex);
141 Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
142 Объявляет — const FSkeletalMeshAttributesShared::FSourceGeometryPartVertexOffsetAndCountConstRef PartOffsetAndCountRef = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts();
144 Если (GeomCacheMeshDatas.Num() != MeshMappings.Num())
146   Вызывает GeomCacheMeshDatas.SetNum(MeshMappings.Num())
150 Цикл — for (int32 MeshMappingIndex = 0; MeshMappingIndex < MeshMappings.Num(); ++MeshMappingIndex)
152   Объявляет — const UE::MLDeformer::FMLDeformerGeomCacheMeshMapping& MeshMapping = MeshMappings[MeshMappingIndex];
153   Объявляет — UGeometryCacheTrack* const Track = GeometryCache->Tracks[MeshMapping.TrackIndex];
156   Объявляет — FGeometryCacheMeshData& GeomCacheMeshData = GeomCacheMeshDatas[MeshMappingIndex];
157   Если (!Track->GetMeshDataAtSampleIndex(InAnimFrameIndex, GeomCacheMeshData))
159     Переходит к следующей итерации — continue;
162   Объявляет — TArrayView<const int32> OffsetAndCount = PartOffsetAndCountRef.Get(MeshMapping.MeshIndex);
163   Объявляет — const int32 VertexOffset = OffsetAndCount[0];
164   Объявляет — const int32 NumVertices = OffsetAndCount[1];
166   Объявляет — constexpr int32 BatchSize = 500;
167   Объявляет — const int32 NumBatches = (NumVertices / BatchSize) + 1;
168   Вызывает ParallelFor(NumBatches, [&](int32 BatchIndex) { const int32 StartVertex = BatchIndex * BatchSize; if (StartVertex >= NumVertices || VertexDeltas.IsEmpty()) { return; } const int32 NumVertsInBatch = (StartVertex + BatchSize) < NumVertices ? BatchSize : FMath::Max(NumVertices - StartVertex, 0); for (int32 VertexIndex = StartVertex; VertexIndex < StartVertex + NumVertsInBatch; ++VertexIndex) { const int32 SkinnedVertexIndex = VertexOffset + VertexIndex; const int32 GeomCacheVertexIndex = MeshMapping.SkelMeshToTrackVertexMap[VertexIndex]; if (GeomCacheMeshData.Positions.IsValidIndex(GeomCacheVertexIndex)) { FVector3f Delta = FVector3f::ZeroVector; const int32 ArrayIndex = 3 * SkinnedVertexIndex; const int32 RenderVertexIndex = MeshMapping.ImportedVertexToRenderVertexMap[VertexIndex]; if (RenderVertexIndex != INDEX_NONE) { const FVector3f SkinnedVertexPos = SkinnedVertexPositions[SkinnedVertexIndex]; const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]); const FVector3f WorldDelta = GeomCacheVertexPos - SkinnedVertexPos; Delta = CalcDualQuaternionDelta(RenderVertexIndex, WorldDelta, LODRenderData, *SkinWeightBuffer); } VertexDeltas[ArrayIndex] = Delta.X; VertexDeltas[ArrayIndex + 1] = Delta.Y; VertexDeltas[ArrayIndex + 2] = Delta.Z; } } })
```

<a id="sym-81375"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::SampleDualQuaternionDeltas::__anona03e7b530102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 169 · function

```
UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::SampleDualQuaternionDeltas::__anona03e7b530102(int32 BatchIndex)
```

Лямбда AST · строки 169–197

```
168 Захват лямбды — [&]
170 Объявляет — const int32 StartVertex = BatchIndex * BatchSize;
171 Если (StartVertex >= NumVertices || VertexDeltas.IsEmpty())
173   Завершает вызов без значения
175 Объявляет — const int32 NumVertsInBatch = (StartVertex + BatchSize) < NumVertices ? BatchSize : FMath::Max(NumVertices - StartVertex, 0);
176 Цикл — for (int32 VertexIndex = StartVertex; VertexIndex < StartVertex + NumVertsInBatch; ++VertexIndex)
178   Объявляет — const int32 SkinnedVertexIndex = VertexOffset + VertexIndex;
179   Объявляет — const int32 GeomCacheVertexIndex = MeshMapping.SkelMeshToTrackVertexMap[VertexIndex];
180   Если (GeomCacheMeshData.Positions.IsValidIndex(GeomCacheVertexIndex))
182     Объявляет — FVector3f Delta = FVector3f::ZeroVector;
183     Объявляет — const int32 ArrayIndex = 3 * SkinnedVertexIndex;
184     Объявляет — const int32 RenderVertexIndex = MeshMapping.ImportedVertexToRenderVertexMap[VertexIndex];
185     Если (RenderVertexIndex != INDEX_NONE)
187       Объявляет — const FVector3f SkinnedVertexPos = SkinnedVertexPositions[SkinnedVertexIndex];
188       Объявляет — const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]);
189       Объявляет — const FVector3f WorldDelta = GeomCacheVertexPos - SkinnedVertexPos;
190       Записывает в Delta значение CalcDualQuaternionDelta(RenderVertexIndex, WorldDelta, LODRenderData, *SkinWeightBuffer)
192     Записывает в VertexDeltas[ArrayIndex] значение Delta.X
193     Записывает в VertexDeltas[ArrayIndex + 1] значение Delta.Y
194     Записывает в VertexDeltas[ArrayIndex + 2] значение Delta.Z
```

<a id="sym-81376"></a>

## UE::NearestNeighborModel::Private::Conjugate

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 204 · function

```
QuatType UE::NearestNeighborModel::Private::Conjugate(const QuatType & Q)
```

Возвращает результат QuatType с аргументами -Q.X, -Q.Y, -Q.Z, Q.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает QuatType(-Q.X, -Q.Y, -Q.Z, Q.W)
```

<a id="sym-81377"></a>

## UE::NearestNeighborModel::Private::Inner

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 210 · function

```
float UE::NearestNeighborModel::Private::Inner(const QuatType & Q1,const QuatType & Q2)
```

AST · строки 210–213

```
212 Возвращает Q1.X * Q2.X + Q1.Y * Q2.Y + Q1.Z * Q2.Z + Q1.W * Q2.W
```

<a id="sym-81378"></a>

## UE::NearestNeighborModel::Private::FromVector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 216 · function

```
QuatType UE::NearestNeighborModel::Private::FromVector(const FVector3f & V)
```

Возвращает результат QuatType с аргументами V[0], V[1], V[2], 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает QuatType(V[0], V[1], V[2], 0)
```

<a id="sym-81379"></a>

## UE::NearestNeighborModel::Private::ToVector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 222 · function

```
FVector3f UE::NearestNeighborModel::Private::ToVector(const QuatType & Q)
```

Возвращает результат FVector3f с аргументами Q.X, Q.Y, Q.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает FVector3f(Q.X, Q.Y, Q.Z)
```

<a id="sym-81380"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CalcDualQuaternionDelta

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 228 · function

```
FVector3f UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CalcDualQuaternionDelta(int32 VertexIndex,const FVector3f & WorldDelta,const FSkeletalMeshLODRenderData & SkelMeshLODData,const FSkinWeightVertexBuffer & SkinWeightBuffer) const
```

AST · строки 228–285

```
230 Объявляет — using namespace Private;
231 Вызывает check(SkeletalMeshComponent)
232 Объявляет — const USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
233 Вызывает check(Mesh)
234 Объявляет — const FSkeletalMeshRenderData* RenderData = Mesh->GetResourceForRendering();
235 Объявляет — constexpr int32 LODIndex = 0;
236 Вызывает check(RenderData && RenderData->LODRenderData.IsValidIndex(LODIndex))
237 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
240 Объявляет — int32 SectionIndex = INDEX_NONE;
241 Объявляет — int32 SectionVertexIndex = INDEX_NONE;
242 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
244 Объявляет — FQuat4f QuatSum = FQuat4f(0, 0, 0, 0);
246 Объявляет — FQuat4f R0;
247 Объявляет — float Sign = 1;
248 Объявляет — const int32 NumInfluences = SkinWeightBuffer.GetMaxBoneInfluences();
249 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
251   Объявляет — const int32 BoneIndex = SkinWeightBuffer.GetBoneIndex(VertexIndex, InfluenceIndex);
252   Объявляет — const uint16 WeightByte = SkinWeightBuffer.GetBoneWeight(VertexIndex, InfluenceIndex);
254   Вызывает ensure(InfluenceIndex > 0 || WeightByte > 0)
255   Если (WeightByte > 0)
257     Объявляет — const int32 RealBoneIndex = LODData.RenderSections[SectionIndex].BoneMap[BoneIndex];
258     Объявляет — const FQuat4f R(BoneMatrices[RealBoneIndex].GetMatrixWithoutScale());
259     Если (InfluenceIndex == 0)
261       Записывает в R0 значение R
261       Записывает в Sign значение 1
263     Иначе
265       Записывает в Sign значение Inner(R0, R) < 0 ? -1 : 1
267     Объявляет — const float Weight = Sign * static_cast<float>(WeightByte) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
268     Обновляет QuatSum операцией += с R * Weight
272 Объявляет — const float SizeSquared = QuatSum.SizeSquared();
273 Если (SizeSquared > SMALL_NUMBER)
279   Возвращает ToVector<FQuat4f>(Conjugate(QuatSum) * FromVector<FQuat4f>(WorldDelta) * QuatSum) / SizeSquared
281 Иначе
283   Возвращает WorldDelta
```

<a id="sym-81381"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GenerateMeshMappings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 287 · function

```
EOpFlag UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GenerateMeshMappings()
```

AST · строки 287–311

```
289 Объявляет — EOpFlag Result = EOpFlag::Success;
290 Объявляет — USkeletalMesh* const SkeletalMesh = SkeletalMeshComponent.Get() ? SkeletalMeshComponent->GetSkeletalMeshAsset() : nullptr;
291 Объявляет — UGeometryCache* const GeometryCache = GeometryCacheComponent.Get() ? GeometryCacheComponent->GetGeometryCache() : nullptr;
292 Если (SkeletalMeshComponent && SkeletalMesh && GeometryCacheComponent && GeometryCache)
294   Объявляет — TArray<FString> FailedNames;
295   Объявляет — TArray<FString> VertexMisMatchNames;
296   Вызывает GenerateGeomCacheMeshMappings(SkeletalMesh, GeometryCache, MeshMappings, FailedNames, VertexMisMatchNames)
297   Если (!FailedNames.IsEmpty() || !VertexMisMatchNames.IsEmpty())
299     Обновляет Result операцией |= с EOpFlag::Warning
301   Цикл — for(int32 i = 0; i < VertexMisMatchNames.Num(); i++)
303     Вызывает UE_LOGF(LogNearestNeighborModel, Warning, "%ls is skipped because it has different vertex counts in skeletal mesh and geometry cache.", *VertexMisMatchNames[i])
305   Вызывает GeomCacheMeshDatas.Reset()
306   Вызывает GeomCacheMeshDatas.AddDefaulted(MeshMappings.Num())
308   Обновляет Result операцией |= с CheckMeshMappingsEmpty()
310 Возвращает Result
```

<a id="sym-81382"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CheckMeshMappingsEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 313 · function

```
EOpFlag UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CheckMeshMappingsEmpty() const
```

AST · строки 313–324

```
315 Если (MeshMappings.IsEmpty())
317   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "MeshMappings is empty. Unable to match skeletal mesh with geometry cache.")
318   Возвращает EOpFlag::Error
320 Иначе
322   Возвращает EOpFlag::Success
```

<a id="sym-81383"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GetMeshIndexBuffer

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborGeomCacheSampler.cpp, строка 326 · function

```
TArray<uint32> UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GetMeshIndexBuffer() const
```

AST · строки 326–368

```
328 Объявляет — TArray<uint32> IndexBuffer;
330 Если (SkeletalMeshComponent == nullptr)
332   Возвращает IndexBuffer
335 Объявляет — const USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
336 Если (Mesh == nullptr)
338   Возвращает IndexBuffer
341 Объявляет — const FSkeletalMeshRenderData* RenderData = Mesh->GetResourceForRendering();
342 Объявляет — constexpr int32 LODIndex = 0;
343 Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(LODIndex))
345   Возвращает IndexBuffer
347 Объявляет — const FSkeletalMeshLODRenderData& LODRenderData = Mesh->GetResourceForRendering()->LODRenderData[LODIndex];
349 Объявляет — const FSkeletalMeshModel* SkeletalMeshModel = Mesh->GetImportedModel();
350 Если (!SkeletalMeshModel || !SkeletalMeshModel->LODModels.IsValidIndex(LODIndex))
352   Возвращает IndexBuffer
354 Объявляет — const FSkeletalMeshLODModel& LODModel = SkeletalMeshModel->LODModels[LODIndex];
356 Вызывает LODRenderData.MultiSizeIndexContainer.GetIndexBuffer(IndexBuffer)
357 Объявляет — TConstArrayView<int32> ImportedVertexNumbers {LODModel.MeshToImportVertexMap};
359 Если (ImportedVertexNumbers.Num() > 0)
361   Цикл — for (int32 Index = 0; Index < IndexBuffer.Num(); Index++)
363     Записывает в IndexBuffer[Index] значение ImportedVertexNumbers[IndexBuffer[Index]]
367 Возвращает IndexBuffer
```

<a id="sym-81384"></a>

## UE::NearestNeighborModel::Private::MenuTool::SToolWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 17 · function

```
UE::NearestNeighborModel::Private::MenuTool::SToolWidget::SLATE_BEGIN_ARGS(SToolWidget)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-81385"></a>

## UE::NearestNeighborModel::Private::MenuTool::SToolWidget::Construct

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 23 · prototype

```
void UE::NearestNeighborModel::Private::MenuTool::SToolWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0082.md#sym-81387)

<a id="sym-81386"></a>

## UE::NearestNeighborModel::Private::MenuTool::SToolWidget::GetData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 24 · prototype

```
UObject * UE::NearestNeighborModel::Private::MenuTool::SToolWidget::GetData() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81388)

<a id="sym-81387"></a>

## UE::NearestNeighborModel::Private::MenuTool::SToolWidget::Construct

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 31 · function

```
void UE::NearestNeighborModel::Private::MenuTool::SToolWidget::Construct(const FArguments & InArgs)
```

AST · строки 31–48

```
33 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Объявляет — FDetailsViewArgs Args;
36 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
37 Записывает в Args.bAllowSearch значение false
38 Записывает в Args.bShowObjectLabel значение false
39 Записывает в DetailsView значение PropertyModule.CreateDetailView(Args)
40 Записывает в Data значение TStrongObjectPtr<UObject>(InArgs._Data.Get())
41 Вызывает DetailsView->SetObject(Data.Get())
44 Операция — this->ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-81388"></a>

## UE::NearestNeighborModel::Private::MenuTool::SToolWidget::GetData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 50 · function

```
UObject * UE::NearestNeighborModel::Private::MenuTool::SToolWidget::GetData() const
```

Возвращает результат Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Data.Get()
```

<a id="sym-81389"></a>

## UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::FTabSummoner

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 60 · function

```
UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::FTabSummoner(TSharedRef<FNearestNeighborMenuTool> InTool,const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

AST · строки 60–68

```
61 Инициализирует — : FWorkflowTabFactory(InTool->GetToolName(), InEditor) , Tool(InTool)
64 Записывает в bIsSingleton значение true
65 Записывает в TabLabel значение FText::FromName(Tool->GetToolName())
66 Записывает в ViewMenuDescription значение Tool->GetToolTip()
67 Записывает в ViewMenuTooltip значение Tool->GetToolTip()
```

<a id="sym-81390"></a>

## UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::~FTabSummoner

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 70 · prototype

```
UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::~FTabSummoner()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81391"></a>

## UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 72 · function

```
TSharedRef<SWidget> UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 72–109

```
74 Объявляет — UObject* Data = Tool->CreateData();
75 Если (!Data)
77   Возвращает SNullWidget::NullWidget
79 Объявляет — TSharedPtr<FMLDeformerEditorToolkit> Toolkit = StaticCastSharedPtr<FMLDeformerEditorToolkit>(HostingApp.Pin());
80 Если (!Toolkit.IsValid())
82   Возвращает SNullWidget::NullWidget
84 Объявляет — TSharedRef<SToolWidget> Widget = SNew(SToolWidget) .Data(Data);
87 Вызывает Tool->InitData(*Data, *Toolkit)
89 Объявляет — using UE::MLDeformer::FMLDeformerEditorModel;
90 Объявляет — TSharedPtr<FMLDeformerEditorModel> EditorModel = Toolkit->GetActiveModelPointer().Pin();
91 Если (!EditorModel.IsValid())
93   Возвращает SNullWidget::NullWidget
96 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ Widget ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ Tool->CreateAdditionalWidgets(*Data, EditorModel) ]
```

<a id="sym-81392"></a>

## UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 111 · function

```
TSharedPtr<SToolTip> UE::NearestNeighborModel::Private::MenuTool::FTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 111–118

```
113 Возвращает IDocumentation::Get()->CreateToolTip( Tool->GetToolTip(), NULL, TEXT("Shared/Editors/Persona"), Tool->GetToolName().ToString() + "_Window")
```

<a id="sym-81393"></a>

## UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::FMenuExtender

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 127 · function

```
UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::FMenuExtender(TSharedRef<FNearestNeighborMenuTool> InTool)
```

AST · строки 127–130

```
128 Инициализирует — : Tool(InTool)
129 Пустое тело функции.
```

<a id="sym-81394"></a>

## UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::~FMenuExtender

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 131 · prototype

```
UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::~FMenuExtender()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81395"></a>

## UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetMenuEntry

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 132 · function

```
FMenuEntryParams UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetMenuEntry(FMLDeformerEditorToolkit & Toolkit) const
```

AST · строки 132–148

```
134 Объявляет — FMenuEntryParams Params;
135 Записывает в Params.DirectActions значение FUIAction( FExecuteAction::CreateLambda([this, &Toolkit]() { Toolkit.GetAssociatedTabManager()->TryInvokeTab(Tool->GetToolName()); }), FCanExecuteAction::CreateLambda([]() { return true; }) )
145 Записывает в Params.LabelOverride значение FText::FromName(Tool->GetToolName())
146 Записывает в Params.ToolTipOverride значение Tool->GetToolTip()
147 Возвращает Params
```

<a id="sym-81396"></a>

## UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetMenuEntry::__anone0fc3d760102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 137 · function

```
UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetMenuEntry::__anone0fc3d760102()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this, &Toolkit]
138 Вызывает Toolkit.GetAssociatedTabManager()->TryInvokeTab(Tool->GetToolName())
```

<a id="sym-81397"></a>

## UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetMenuEntry::__anone0fc3d760202

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 141 · function

```
UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetMenuEntry::__anone0fc3d760202()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — []
142 Возвращает true
```

<a id="sym-81398"></a>

## UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetTabSummoner

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 150 · function

```
TSharedPtr<FWorkflowTabFactory> UE::NearestNeighborModel::Private::MenuTool::FMenuExtender::GetTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & Toolkit) const
```

AST · строки 150–153

```
152 Возвращает MakeShared<FTabSummoner>(Tool, Toolkit)
```

<a id="sym-81399"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::Register

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 160 · function

```
void UE::NearestNeighborModel::FNearestNeighborMenuTool::Register()
```

AST · строки 160–163

```
162 Вызывает UE::MLDeformer::FMLDeformerEditorToolkit::AddToolsMenuExtender(MakeUnique<Private::MenuTool::FMenuExtender>(SharedThis(this)))
```

<a id="sym-81400"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 165 · function

```
UObject * UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 165–168

```
167 Возвращает nullptr
```

<a id="sym-81401"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::InitData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 170 · function

```
void UE::NearestNeighborModel::FNearestNeighborMenuTool::InitData(UObject & Data,UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-81402"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateAdditionalWidgets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.cpp, строка 174 · function

```
TSharedRef<SWidget> UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateAdditionalWidgets(UObject & Data,TWeakPtr<UE::MLDeformer::FMLDeformerEditorModel> EditorModel)
```

AST · строки 174–177

```
176 Возвращает SNullWidget::NullWidget
```

<a id="sym-81403"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::FNearestNeighborMenuTool

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 19 · prototype

```
UE::NearestNeighborModel::FNearestNeighborMenuTool::FNearestNeighborMenuTool()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81404"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::~FNearestNeighborMenuTool

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 20 · prototype

```
UE::NearestNeighborModel::FNearestNeighborMenuTool::~FNearestNeighborMenuTool()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81405"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::Register

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 22 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborMenuTool::Register()
```

[Разбор связанной реализации](symbols-0082.md#sym-81399)

<a id="sym-81406"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::GetToolName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 24 · prototype

```
FName UE::NearestNeighborModel::FNearestNeighborMenuTool::GetToolName()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-81407"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::GetToolTip

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 25 · prototype

```
FText UE::NearestNeighborModel::FNearestNeighborMenuTool::GetToolTip()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-81408"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 26 · prototype

```
UObject * UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateData()
```

[Разбор связанной реализации](symbols-0082.md#sym-81400)

<a id="sym-81409"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::InitData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 27 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborMenuTool::InitData(UObject & Data,UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0082.md#sym-81401)

<a id="sym-81410"></a>

## UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateAdditionalWidgets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborMenuTool.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::NearestNeighborModel::FNearestNeighborMenuTool::CreateAdditionalWidgets(UObject & Data,TWeakPtr<UE::MLDeformer::FMLDeformerEditorModel> EditorModel)
```

[Разбор связанной реализации](symbols-0082.md#sym-81402)

Комментарий исходника

```
Capture Widget.Data or Widget.EditorModel is not safe because they can be changed after CreateAdditionalWidgets is called. Capture Widget instead.
```

<a id="sym-81411"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::MakeInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 30 · function

```
TSharedRef<IDetailCustomization> UE::NearestNeighborModel::FNearestNeighborModelDetails::MakeInstance()
```

AST · строки 30–33

```
32 Возвращает MakeShareable(new FNearestNeighborModelDetails())
```

<a id="sym-81412"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 35 · function

```
bool UE::NearestNeighborModel::FNearestNeighborModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 35–43

```
37 Если (!FMLDeformerMorphModelDetails::UpdateMemberPointers(Objects))
39   Возвращает false
42 Возвращает (GetCastModel() && GetCastEditorModel())
```

<a id="sym-81413"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CreateCategories

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 45 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CreateCategories()
```

AST · строки 45–52

```
47 Вызывает FMLDeformerMorphModelDetails::CreateCategories()
49 Записывает в NearestNeighborCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Nearest Neighbor Setting", FText::GetEmpty(), ECategoryPriority::Important)
50 Записывает в SectionsCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Sections", FText::GetEmpty(), ECategoryPriority::Important)
51 Записывает в StatusCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Status", FText::GetEmpty(), ECategoryPriority::Important)
```

<a id="sym-81414"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 54 · function

```
UNearestNeighborModel * UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastModel() const
```

AST · строки 54–57

```
56 Возвращает Cast<UNearestNeighborModel>(Model)
```

<a id="sym-81415"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastEditorModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 59 · function

```
FNearestNeighborEditorModel * UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastEditorModel() const
```

AST · строки 59–62

```
61 Возвращает static_cast<FNearestNeighborEditorModel*>(EditorModel)
```

<a id="sym-81416"></a>

## UE::NearestNeighborModel::Private::DECLARE_DELEGATE_RetVal

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 66 · prototype

```
UE::NearestNeighborModel::Private::DECLARE_DELEGATE_RetVal(FText,FGetTextDelegate)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetTextDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-81417"></a>

## UE::NearestNeighborModel::Private::AddTextRow

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 67 · function

```
void UE::NearestNeighborModel::Private::AddTextRow(IDetailCategoryBuilder & CategoryBuilder,const FText & FilterString,const FText & Name,const FGetTextDelegate ValueDelegate)
```

AST · строки 67–98

```
69 Вызывает check(ValueDelegate.IsBound())
70 Операция — CategoryBuilder.AddCustomRow(FilterString) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2, 2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Name) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2, 2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([ValueDelegate] { return ValueDelegate.Execute(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-81418"></a>

## UE::NearestNeighborModel::Private::AddTextRow::__anonf3310f5a0102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 92 · function

```
UE::NearestNeighborModel::Private::AddTextRow::__anonf3310f5a0102
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [ValueDelegate]
93 Возвращает ValueDelegate.Execute()
```

<a id="sym-81419"></a>

## UE::NearestNeighborModel::Private::AddFileCacheRow

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 100 · function

```
void UE::NearestNeighborModel::Private::AddFileCacheRow(IDetailCategoryBuilder & CategoryBuilder,const FText & FilterString,const FText & Name,const FGetTextDelegate ValueDelegate,TSharedRef<SWidget> & ValueWidget,TAttribute<bool> bIsEnabled,TAttribute<EVisibility> IsVisible)
```

AST · строки 100–142

```
102 Вызывает check(ValueDelegate.IsBound())
103 Вызывает CategoryBuilder.AddCustomRow(FilterString) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2, 2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Name) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(300.f) .MaxDesiredWidth(300.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2, 2) .VAlign(VAlign_Center) .FillWidth(0.6f) [ SNew(STextBlock) .Text_Lambda([ValueDelegate] { return ValueDelegate.Execute(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .FillWidth(0.4f) .VAlign(VAlign_Center) [ ValueWidget ] ] .IsEnabled(bIsEnabled) .Visibility(IsVisible)
```

<a id="sym-81420"></a>

## UE::NearestNeighborModel::Private::AddFileCacheRow::__anonf3310f5a0202

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 128 · function

```
UE::NearestNeighborModel::Private::AddFileCacheRow::__anonf3310f5a0202
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [ValueDelegate]
129 Возвращает ValueDelegate.Execute()
```

<a id="sym-81421"></a>

## UE::NearestNeighborModel::Private::ToLocalTime

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 144 · function

```
FDateTime UE::NearestNeighborModel::Private::ToLocalTime(const FDateTime & UtcTime)
```

AST · строки 144–150

```
146 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
147 Объявляет — const FDateTime Now = FDateTime::Now();
148 Объявляет — const FTimespan TimeZoneOffset = Now - UtcNow;
149 Возвращает UtcTime + TimeZoneOffset
```

<a id="sym-81422"></a>

## UE::NearestNeighborModel::Private::ToString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 152 · function

```
FString UE::NearestNeighborModel::Private::ToString(const FDateTime & Time)
```

AST · строки 152–155

```
154 Возвращает Time.ToString(TEXT("%Y-%m-%d %H:%M:%S"))
```

<a id="sym-81423"></a>

## UE::NearestNeighborModel::Private::OpenDialogAndSelectFolder

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 157 · function

```
TOptional<FString> UE::NearestNeighborModel::Private::OpenDialogAndSelectFolder(const FString & StartingDirectory)
```

AST · строки 157–179

```
159 Объявляет — TOptional<FString> None;
160 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
161 Если (!DesktopPlatform)
163   Возвращает None
166 Объявляет — FString FolderName;
167 Объявляет — bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), TEXT("Choose a directory"), StartingDirectory, FolderName );
174 Если (bFolderSelected)
176   Возвращает FolderName
178 Возвращает None
```

<a id="sym-81424"></a>

## UE::NearestNeighborModel::Private::DeleteFile

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 181 · function

```
bool UE::NearestNeighborModel::Private::DeleteFile(const FString & FilePath)
```

AST · строки 181–189

```
183 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
184 Если (PlatformFile.FileExists(*FilePath))
186   Возвращает PlatformFile.DeleteFile(*FilePath)
188 Возвращает false
```

<a id="sym-81425"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeTrainingSettingsCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 192 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeTrainingSettingsCategory() const
```

AST · строки 192–204

```
194 Если (!TrainingSettingsCategoryBuilder)
196   Завершает вызов без значения
198 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UNearestNeighborModel::GetInputDimPropertyName())
199 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UNearestNeighborModel::GetHiddenLayerDimsPropertyName())
200 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UNearestNeighborModel::GetOutputDimPropertyName())
201 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UNearestNeighborModel::GetNumIterationsPropertyName())
202 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UNearestNeighborModel::GetBatchSizePropertyName())
203 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UNearestNeighborModel::GetLearningRatePropertyName())
```

<a id="sym-81426"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeNearestNeighborSettingsCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 206 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeNearestNeighborSettingsCategory() const
```

AST · строки 206–219

```
208 Если (!NearestNeighborCategoryBuilder)
210   Завершает вызов без значения
212 Вызывает NearestNeighborCategoryBuilder->AddProperty(UNearestNeighborModel::GetUsePCAPropertyName())
213 Вызывает NearestNeighborCategoryBuilder->AddProperty(UNearestNeighborModel::GetNumBasisPerSectionPropertyName())
214 Вызывает NearestNeighborCategoryBuilder->AddProperty(UNearestNeighborModel::GetUseDualQuaternionDeltasPropertyName())
215 Вызывает NearestNeighborCategoryBuilder->AddProperty(UNearestNeighborModel::GetDecayFactorPropertyName())
216 Вызывает NearestNeighborCategoryBuilder->AddProperty(UNearestNeighborModel::GetNearestNeighborOffsetWeightPropertyName())
217 Вызывает NearestNeighborCategoryBuilder->AddProperty(UNearestNeighborModel::GetUseRBFPropertyName())
218 Вызывает NearestNeighborCategoryBuilder->AddProperty(UNearestNeighborModel::GetRBFSigmaPropertyName())
```

<a id="sym-81427"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 221 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory() const
```

AST · строки 221–396

```
223 Если (!StatusCategoryBuilder)
225   Завершает вызов без значения
227 Вызывает Private::AddTextRow(*StatusCategoryBuilder, LOCTEXT("NetworkStateInfo", "Network State"), LOCTEXT("NetworkStateName", "Network State"), Private::FGetTextDelegate::CreateLambda([this] { const UNearestNeighborModel* const NearestNeighborModel = GetCastModel(); if (NearestNeighborModel && NearestNeighborModel->GetOptimizedNetwork().IsValid()) { if (NearestNeighborModel->IsBeforeCustomVersionWasAdded()) { return FText::FromString(TEXT("Loaded from previous version.")); } else { const FDateTime LocalTime = Private::ToLocalTime(NearestNeighborModel->GetNetworkLastWriteTime()); return FText::FromString(FString::Printf(TEXT("Last written: %s"), *Private::ToString(LocalTime))); } } else { return FText::FromString(TEXT("Empty")); } }))
251 Вызывает Private::AddTextRow(*StatusCategoryBuilder, LOCTEXT("NetworkArchitectureInfo", "Network Architecture"), LOCTEXT("NetworkArchitectureName", "Network Architecture"), Private::FGetTextDelegate::CreateLambda([this] { const UNearestNeighborModel* const NearestNeighborModel = GetCastModel(); if (NearestNeighborModel && NearestNeighborModel->GetOptimizedNetwork().IsValid()) { if (NearestNeighborModel->IsBeforeCustomVersionWasAdded()) { return FText::FromString(TEXT("Loaded from previous version.")); } else { return FText::FromString(FString::Printf(TEXT("Last written: %s"), *NearestNeighborModel->GetNetworkLastWriteArchitectureString())); } } else { return FText::FromString(TEXT("None")); } }))
274 Вызывает Private::AddTextRow(*StatusCategoryBuilder, LOCTEXT("MorphTargetsStateInfo", "Morph Targets State"), LOCTEXT("MorphTargetsStateName", "Morph Targets State"), Private::FGetTextDelegate::CreateLambda([this] { const int32 LOD = 0; if (const UNearestNeighborModel* const NearestNeighborModel = GetCastModel()) { if (NearestNeighborModel->GetNumLODs() > 0) { const TSharedPtr<const FExternalMorphSet> MorphSet = NearestNeighborModel->GetMorphTargetSet(LOD); if (MorphSet.IsValid() && MorphSet->MorphBuffers.IsMorphResourcesInitialized()) { if (NearestNeighborModel->IsBeforeCustomVersionWasAdded()) { return FText::FromString(TEXT("Loaded from previous version.")); } else { const FDateTime Time = NearestNeighborModel->GetMorphTargetsLastWriteTime(); if (Time != FDateTime::MinValue()) { const FDateTime LocalTime = Private::ToLocalTime(Time); return FText::FromString(FString::Printf(TEXT("Last written: %s"), *Private::ToString(LocalTime))); } } } } } return FText::FromString(TEXT("Empty")); }))
306 Вызывает Private::AddTextRow(*StatusCategoryBuilder, LOCTEXT("InferenceStateInfo", "Inference State"), LOCTEXT("InferenceStateName", "Inference State"), Private::FGetTextDelegate::CreateLambda([this] { const UNearestNeighborModel* const NearestNeighborModel = GetCastModel(); if (NearestNeighborModel) { if (NearestNeighborModel->IsReadyForInference()) { return FText::FromString(TEXT("Valid")); } else if (NearestNeighborModel->IsReadyForTraining() && NearestNeighborModel->CanDynamicallyUpdateMorphTargets()) { return FText::FromString(TEXT("Invalid, please Update")); } else { return FText::FromString(TEXT("Invalid, please Train Model")); } } else { return FText::FromString(TEXT("Invalid")); } }))
333 Операция — StatusCategoryBuilder->AddCustomRow(FText::FromString("StatusUpdate")).WholeRowContent() [ SNew(SBox) .Padding(2, 2) .MaxDesiredWidth(200.f) [ SNew(SButton) .Text_Lambda([this] { const UNearestNeighborModel* const NearestNeighborModel = GetCastModel(); if (NearestNeighborModel && NearestNeighborModel->IsReadyForInference()) { return FText::FromString(TEXT("Update")); } else { return FText::FromString(TEXT("Update*")); } }) .HAlign(HAlign_Center) .OnClicked_Lambda([this] { if (GetCastEditorModel()) { GetCastEditorModel()->OnUpdateClicked(); } return FReply::Handled(); }) .IsEnabled_Lambda([this] { const UNearestNeighborModel* const NearestNeighborModel = GetCastModel(); if (NearestNeighborModel) { return NearestNeighborModel->IsReadyForTraining() && NearestNeighborModel->CanDynamicallyUpdateMorphTargets(); } else { return false; } }) ] ]
376 Операция — StatusCategoryBuilder->AddCustomRow(FText::FromString("StatusUpdate")).WholeRowContent() [ SNew(SBox) .Padding(2, 2) .MaxDesiredWidth(200.f) [ SNew(SButton) .Text(FText::FromString(TEXT("Clear References"))) .ToolTipText(LOCTEXT("ClearReferencesTooltip", "Clears all animation sequences and geometry caches for asset validation.")) .HAlign(HAlign_Center) .OnClicked_Lambda([this] { if (GetCastEditorModel()) { GetCastEditorModel()->ClearReferences(); } return FReply::Handled(); }) ] ]
```

<a id="sym-81428"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0302

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 231 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0302
```

Лямбда AST · строки 231–249

```
230 Захват лямбды — [this]
232 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
233 Если (NearestNeighborModel && NearestNeighborModel->GetOptimizedNetwork().IsValid())
235   Если (NearestNeighborModel->IsBeforeCustomVersionWasAdded())
237     Возвращает FText::FromString(TEXT("Loaded from previous version."))
239   Иначе
241     Объявляет — const FDateTime LocalTime = Private::ToLocalTime(NearestNeighborModel->GetNetworkLastWriteTime());
242     Возвращает FText::FromString(FString::Printf(TEXT("Last written: %s"), *Private::ToString(LocalTime)))
245 Иначе
247   Возвращает FText::FromString(TEXT("Empty"))
```

<a id="sym-81429"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0402

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 255 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0402
```

Лямбда AST · строки 255–272

```
254 Захват лямбды — [this]
256 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
257 Если (NearestNeighborModel && NearestNeighborModel->GetOptimizedNetwork().IsValid())
259   Если (NearestNeighborModel->IsBeforeCustomVersionWasAdded())
261     Возвращает FText::FromString(TEXT("Loaded from previous version."))
263   Иначе
265     Возвращает FText::FromString(FString::Printf(TEXT("Last written: %s"), *NearestNeighborModel->GetNetworkLastWriteArchitectureString()))
268 Иначе
270   Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-81430"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0502

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 278 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0502
```

Лямбда AST · строки 278–304

```
277 Захват лямбды — [this]
279 Объявляет — const int32 LOD = 0;
280 Если (const UNearestNeighborModel* const NearestNeighborModel = GetCastModel())
282   Если (NearestNeighborModel->GetNumLODs() > 0)
284     Объявляет — const TSharedPtr<const FExternalMorphSet> MorphSet = NearestNeighborModel->GetMorphTargetSet(LOD);
285     Если (MorphSet.IsValid() && MorphSet->MorphBuffers.IsMorphResourcesInitialized())
287       Если (NearestNeighborModel->IsBeforeCustomVersionWasAdded())
289         Возвращает FText::FromString(TEXT("Loaded from previous version."))
291       Иначе
293         Объявляет — const FDateTime Time = NearestNeighborModel->GetMorphTargetsLastWriteTime();
294         Если (Time != FDateTime::MinValue())
296           Объявляет — const FDateTime LocalTime = Private::ToLocalTime(Time);
297           Возвращает FText::FromString(FString::Printf(TEXT("Last written: %s"), *Private::ToString(LocalTime)))
303 Возвращает FText::FromString(TEXT("Empty"))
```

<a id="sym-81431"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0602

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 310 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0602
```

Лямбда AST · строки 310–331

```
309 Захват лямбды — [this]
311 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
312 Если (NearestNeighborModel)
314   Если (NearestNeighborModel->IsReadyForInference())
316     Возвращает FText::FromString(TEXT("Valid"))
318   Иначе
318     Если (NearestNeighborModel->IsReadyForTraining() && NearestNeighborModel->CanDynamicallyUpdateMorphTargets())
320       Возвращает FText::FromString(TEXT("Invalid, please Update"))
322     Иначе
324       Возвращает FText::FromString(TEXT("Invalid, please Train Model"))
327 Иначе
329   Возвращает FText::FromString(TEXT("Invalid"))
```

<a id="sym-81432"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0702

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 341 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0702
```

Лямбда AST · строки 341–351

```
340 Захват лямбды — [this]
342 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
343 Если (NearestNeighborModel && NearestNeighborModel->IsReadyForInference())
345   Возвращает FText::FromString(TEXT("Update"))
347 Иначе
349   Возвращает FText::FromString(TEXT("Update*"))
```

<a id="sym-81433"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0802

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 354 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0802
```

Лямбда AST · строки 354–360

```
353 Захват лямбды — [this]
355 Если (GetCastEditorModel())
357   Вызывает GetCastEditorModel()->OnUpdateClicked()
359 Возвращает FReply::Handled()
```

<a id="sym-81434"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0902

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 362 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0902
```

Лямбда AST · строки 362–372

```
361 Захват лямбды — [this]
363 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
364 Если (NearestNeighborModel)
366   Возвращает NearestNeighborModel->IsReadyForTraining() && NearestNeighborModel->CanDynamicallyUpdateMorphTargets()
368 Иначе
370   Возвращает false
```

<a id="sym-81435"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0a02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 387 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory::__anonf3310f5a0a02
```

Лямбда AST · строки 387–393

```
386 Захват лямбды — [this]
388 Если (GetCastEditorModel())
390   Вызывает GetCastEditorModel()->ClearReferences()
392 Возвращает FReply::Handled()
```

<a id="sym-81436"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeSectionsCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 398 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeSectionsCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 398–408

```
400 Объявляет — TSharedRef<IPropertyHandle> SectionsPropertyHandle = DetailBuilder.GetProperty(UNearestNeighborModel::GetSectionsPropertyName());
401 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
402 Если (SectionsPropertyHandle->AsArray().IsValid() && NearestNeighborModel)
404   Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShared<FDetailArrayBuilder>(SectionsPropertyHandle, true, false, true);
405   Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FNearestNeighborModelDetails::GenerateSectionElementWidget))
406   Вызывает SectionsCategoryBuilder->AddCustomBuilder(PropertyBuilder)
```

<a id="sym-81437"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeMorphTargetCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 410 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeMorphTargetCategory(IDetailLayoutBuilder & DetailBuilder) const
```

AST · строки 410–413

```
412 Вызывает DetailBuilder.HideProperty(UNearestNeighborModel::GetIncludeMorphTargetNormalsPropertyName())
```

<a id="sym-81438"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 415 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory(IDetailLayoutBuilder & DetailBuilder) const
```

AST · строки 415–592

```
417 Объявляет — IDetailCategoryBuilder& Builder = DetailLayoutBuilder->EditCategory("File Cache", FText::GetEmpty(), ECategoryPriority::Important);
419 Объявляет — TAttribute<EVisibility> IsVisible = TAttribute<EVisibility>::Create([this] { UNearestNeighborModel* const NearestNeighborModel = GetCastModel(); return ((NearestNeighborModel && NearestNeighborModel->DoesUseFileCache()) || bShowFileCacheCategory) ? EVisibility::Visible : EVisibility::Collapsed; });
426 Вызывает Builder.AddProperty(UNearestNeighborModel::GetUseFileCachePropertyName()) .Visibility(IsVisible)
429 Операция — Builder.AddCustomRow(FText::FromString("FileCacheWarning")) .Visibility(IsVisible) .WholeRowContent() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FileCacheWarning", "Caution: cache files now need to be manually deleted otherwise there can be unexpected results.")) .Font(IDetailLayoutBuilder::GetDetailFont()) .AutoWrapText(true) ] ]
443 Объявляет — TSharedPtr<IPropertyHandle> DirectoryHandle = DetailBuilder.GetProperty(UNearestNeighborModel::GetFileCacheDirectoryPropertyName());
444 Операция — Builder.AddProperty(DirectoryHandle).CustomWidget() .NameContent() [ DirectoryHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.6f) [ DirectoryHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .FillWidth(0.4f) [ SNew(SButton) .Text(LOCTEXT("SelectFileCacheFolder", "Select")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { UNearestNeighborModel* const NearestNeighborModel = GetCastModel(); if (!NearestNeighborModel) { return FReply::Handled(); } TOptional<FString> FolderName = Private::OpenDialogAndSelectFolder(NearestNeighborModel->GetFileCacheDirectory()); if (FolderName.IsSet()) { NearestNeighborModel->SetFileCacheDirectory(FolderName.GetValue()); NearestNeighborModel->UpdateFileCache(); } return FReply::Handled(); }) ] ]
481 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
482 Если (!NearestNeighborModel)
484   Завершает вызов без значения
487 Объявляет — auto CreateTextDelegate = [NearestNeighborModel](TFunction<TOptional<FDateTime>()> TimestampFunc) { return Private::FGetTextDelegate::CreateLambda([TimestampFunc] { const TOptional<FDateTime> Timestamp = TimestampFunc(); if (Timestamp.IsSet()) { return FText::FromString(Private::ToString(Private::ToLocalTime(Timestamp.GetValue()))); } else { return FText::FromString(TEXT("None")); } }); };
503 Объявляет — auto CreateDeleteButton = [NearestNeighborModel](TFunction<TArray<FString>()> PathsFunc) { return StaticCastSharedRef<SWidget>(SNew(SButton) .Text(LOCTEXT("DeleteFileCache", "Delete")) .HAlign(HAlign_Center) .OnClicked_Lambda([NearestNeighborModel, PathsFunc]() { const TArray<FString> Paths = PathsFunc(); for (const FString& Path : Paths) { Private::DeleteFile(Path); } NearestNeighborModel->UpdateFileCache(); return FReply::Handled(); })); };
520 Объявляет — TAttribute<bool> bIsEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([NearestNeighborModel] { return NearestNeighborModel->DoesUseFileCache(); }));
526 Объявляет — TSharedRef<SWidget> Widget = CreateDeleteButton([NearestNeighborModel]() { return NearestNeighborModel->GetCachedDeltasPaths(); });
530 Вызывает Private::AddFileCacheRow(Builder, LOCTEXT("CachedDeltasInfo", "Cached Deltas"), LOCTEXT("CachedDeltasName", "Cached Deltas"), CreateTextDelegate([NearestNeighborModel] { return NearestNeighborModel->GetCachedDeltasTimestamp(); }), Widget, bIsEnabled, IsVisible)
542 Объявляет — TSharedRef<SWidget> Widget = CreateDeleteButton([NearestNeighborModel]() { return NearestNeighborModel->GetCachedPCAPaths(); });
546 Вызывает Private::AddFileCacheRow(Builder, LOCTEXT("CachedPCAInfo", "Cached PCA"), LOCTEXT("CachedPCAName", "Cached PCA"), CreateTextDelegate([NearestNeighborModel] { return NearestNeighborModel->GetCachedPCATimestamp(); }), Widget, bIsEnabled, IsVisible)
558 Объявляет — TSharedRef<SWidget> Widget = CreateDeleteButton([NearestNeighborModel]() { return NearestNeighborModel->GetCachedNetworkPaths(); });
562 Вызывает Private::AddFileCacheRow(Builder, LOCTEXT("CachedNetworkInfo", "Cached Network"), LOCTEXT("CachedNetworkName", "Cached Network"), CreateTextDelegate([NearestNeighborModel] { return NearestNeighborModel->GetCachedNetworkTimestamp(); }), Widget, bIsEnabled, IsVisible)
574 Операция — Builder.AddCustomRow(FText::FromString("FileCacheRefresh")).WholeRowContent() [ SNew(SBox) .MaxDesiredWidth(200.f) .Padding(2, 2) [ SNew(SButton) .Text(LOCTEXT("RefreshFileCache", "Refresh")) .HAlign(HAlign_Center) .OnClicked_Lambda([NearestNeighborModel] { NearestNeighborModel->UpdateFileCache(); return FReply::Handled(); }) .IsEnabled(bIsEnabled) .Visibility(IsVisible) ] ]
```

<a id="sym-81439"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0b02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 420 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0b02
```

Лямбда AST · строки 420–423

```
419 Захват лямбды — [this]
421 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
422 Возвращает ((NearestNeighborModel && NearestNeighborModel->DoesUseFileCache()) || bShowFileCacheCategory) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-81440"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0c02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 464 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0c02()
```

Лямбда AST · строки 464–477

```
463 Захват лямбды — [this]
465 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
466 Если (!NearestNeighborModel)
468   Возвращает FReply::Handled()
470 Объявляет — TOptional<FString> FolderName = Private::OpenDialogAndSelectFolder(NearestNeighborModel->GetFileCacheDirectory());
471 Если (FolderName.IsSet())
473   Вызывает NearestNeighborModel->SetFileCacheDirectory(FolderName.GetValue())
474   Вызывает NearestNeighborModel->UpdateFileCache()
476 Возвращает FReply::Handled()
```

<a id="sym-81441"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0d02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 488 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0d02(TFunction<TOptional<FDateTime>()> TimestampFunc)
```

Лямбда AST · строки 488–501

```
487 Захват лямбды — [NearestNeighborModel]
489 Возвращает Private::FGetTextDelegate::CreateLambda([TimestampFunc] { const TOptional<FDateTime> Timestamp = TimestampFunc(); if (Timestamp.IsSet()) { return FText::FromString(Private::ToString(Private::ToLocalTime(Timestamp.GetValue()))); } else { return FText::FromString(TEXT("None")); } })
```

<a id="sym-81442"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0d02::__anonf3310f5a0e02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 490 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0d02::__anonf3310f5a0e02
```

Лямбда AST · строки 490–500

```
489 Захват лямбды — [TimestampFunc]
491 Объявляет — const TOptional<FDateTime> Timestamp = TimestampFunc();
492 Если (Timestamp.IsSet())
494   Возвращает FText::FromString(Private::ToString(Private::ToLocalTime(Timestamp.GetValue())))
496 Иначе
498   Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-81443"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0f02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 504 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0f02(TFunction<TArray<FString>()> PathsFunc)
```

Лямбда AST · строки 504–518

```
503 Захват лямбды — [NearestNeighborModel]
505 Возвращает StaticCastSharedRef<SWidget>(SNew(SButton) .Text(LOCTEXT("DeleteFileCache", "Delete")) .HAlign(HAlign_Center) .OnClicked_Lambda([NearestNeighborModel, PathsFunc]() { const TArray<FString> Paths = PathsFunc(); for (const FString& Path : Paths) { Private::DeleteFile(Path); } NearestNeighborModel->UpdateFileCache(); return FReply::Handled(); }))
```

<a id="sym-81444"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0f02::__anonf3310f5a1002

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 509 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a0f02::__anonf3310f5a1002()
```

Лямбда AST · строки 509–517

```
508 Захват лямбды — [NearestNeighborModel, PathsFunc]
510 Объявляет — const TArray<FString> Paths = PathsFunc();
511 Перебор — for (const FString& Path : Paths)
513   Вызывает Private::DeleteFile(Path)
515 Вызывает NearestNeighborModel->UpdateFileCache()
516 Возвращает FReply::Handled()
```

<a id="sym-81445"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 521 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1102
```

Лямбда AST · строки 521–523

```
520 Захват лямбды — [NearestNeighborModel]
522 Возвращает NearestNeighborModel->DoesUseFileCache()
```

<a id="sym-81446"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1202

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 527 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1202()
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — [NearestNeighborModel]
528 Возвращает NearestNeighborModel->GetCachedDeltasPaths()
```

<a id="sym-81447"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1302

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 534 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1302
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [NearestNeighborModel]
535 Возвращает NearestNeighborModel->GetCachedDeltasTimestamp()
```

<a id="sym-81448"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1402

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 543 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1402()
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — [NearestNeighborModel]
544 Возвращает NearestNeighborModel->GetCachedPCAPaths()
```

<a id="sym-81449"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1502

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 550 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1502
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [NearestNeighborModel]
551 Возвращает NearestNeighborModel->GetCachedPCATimestamp()
```

<a id="sym-81450"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1602

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 559 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1602()
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [NearestNeighborModel]
560 Возвращает NearestNeighborModel->GetCachedNetworkPaths()
```

<a id="sym-81451"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1702

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 566 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1702
```

Лямбда AST · строки 566–568

```
565 Захват лямбды — [NearestNeighborModel]
567 Возвращает NearestNeighborModel->GetCachedNetworkTimestamp()
```

<a id="sym-81452"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1802

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 584 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory::__anonf3310f5a1802
```

Лямбда AST · строки 584–587

```
583 Захват лямбды — [NearestNeighborModel]
585 Вызывает NearestNeighborModel->UpdateFileCache()
586 Возвращает FReply::Handled()
```

<a id="sym-81453"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 594 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 594–618

```
597 Вызывает FMLDeformerMorphModelDetails::CustomizeDetails(DetailBuilder)
600 Объявляет — FDetailWidgetRow& GeomCacheMappingErrorRow = BaseMeshCategoryBuilder->AddCustomRow(FText::FromString("ModelDeprecationWarning")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("ModelDeprecationWarningText", "The Nearest Neighbor Model has been deprecated and is being replaced by the Detail Pose Model. Please use that model instead.")) ] ];
612 Вызывает CustomizeTrainingSettingsCategory()
613 Вызывает CustomizeNearestNeighborSettingsCategory()
614 Вызывает CustomizeSectionsCategory(DetailBuilder)
615 Вызывает CustomizeMorphTargetCategory(DetailBuilder)
616 Вызывает CustomizeStatusCategory()
617 Вызывает CustomizeFileCacheCategory(DetailBuilder)
```

<a id="sym-81454"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 620 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 620–666

```
622 Если (ArrayIndex < GetCastModel()->GetNumSections())
624   Объявляет — UNearestNeighborModelSection& Section = GetCastModel()->GetSection(ArrayIndex);
625   Операция — ChildrenBuilder.AddProperty(PropertyHandle).CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SNearestNeighborModelSectionWidget) .Section(&Section) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton( FExecuteAction::CreateLambda([PropertyHandle]() { TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray(); check(ArrayHandle.IsValid()); const int32 Index = PropertyHandle->GetArrayIndex(); ArrayHandle->Insert(Index); }), FExecuteAction::CreateLambda([PropertyHandle]() { TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray(); check(ArrayHandle.IsValid()); const int32 Index = PropertyHandle->GetArrayIndex(); ArrayHandle->DeleteItem(Index); }), FExecuteAction::CreateLambda([PropertyHandle]() { TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray(); check(ArrayHandle.IsValid()); const int32 Index = PropertyHandle->GetArrayIndex(); ArrayHandle->DuplicateItem(Index); })) ] ]
```

<a id="sym-81455"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget::__anonf3310f5a1902

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 643 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget::__anonf3310f5a1902()
```

Лямбда AST · строки 643–648

```
642 Захват лямбды — [PropertyHandle]
644 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray();
645 Вызывает check(ArrayHandle.IsValid())
646 Объявляет — const int32 Index = PropertyHandle->GetArrayIndex();
647 Вызывает ArrayHandle->Insert(Index)
```

<a id="sym-81456"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget::__anonf3310f5a1a02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 650 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget::__anonf3310f5a1a02()
```

Лямбда AST · строки 650–655

```
649 Захват лямбды — [PropertyHandle]
651 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray();
652 Вызывает check(ArrayHandle.IsValid())
653 Объявляет — const int32 Index = PropertyHandle->GetArrayIndex();
654 Вызывает ArrayHandle->DeleteItem(Index)
```

<a id="sym-81457"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget::__anonf3310f5a1b02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelDetails.cpp, строка 657 · function

```
UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget::__anonf3310f5a1b02()
```

Лямбда AST · строки 657–662

```
656 Захват лямбды — [PropertyHandle]
658 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray();
659 Вызывает check(ArrayHandle.IsValid())
660 Объявляет — const int32 Index = PropertyHandle->GetArrayIndex();
661 Вызывает ArrayHandle->DuplicateItem(Index)
```

<a id="sym-81458"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorModule::StartupModule

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelEditorModule.cpp, строка 24 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborModelEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0082.md#sym-81460)

Комментарий исходника

```
IModuleInterface overrides.
```

<a id="sym-81459"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelEditorModule.cpp, строка 25 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborModelEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0082.md#sym-81461)

<a id="sym-81460"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorModule::StartupModule

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelEditorModule.cpp, строка 36 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelEditorModule::StartupModule()
```

AST · строки 36–57

```
39 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
40 Вызывает PropertyModule.RegisterCustomClassLayout("NearestNeighborModelVizSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FNearestNeighborModelVizSettingsDetails::MakeInstance))
41 Вызывает PropertyModule.RegisterCustomClassLayout("NearestNeighborModel", FOnGetDetailCustomizationInstance::CreateStatic(&FNearestNeighborModelDetails::MakeInstance))
42 Вызывает PropertyModule.RegisterCustomClassLayout("NearestNeighborModelSection", FOnGetDetailCustomizationInstance::CreateStatic(&FNearestNeighborModelSectionCustomization::MakeInstance))
43 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
46 Объявляет — using ::UE::MLDeformer::FMLDeformerEditorModule;
47 Объявляет — using ::UE::MLDeformer::FMLDeformerEditorModelRegistry;
48 Объявляет — using ::UE::MLDeformer::FOnGetEditorModelInstance;
49 Объявляет — using ::UE::MLDeformer::FMLDeformerEditorModelRegistry;
50 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
51 Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
52 Вызывает ModelRegistry.RegisterEditorModel(UNearestNeighborModel::StaticClass(), FOnGetEditorModelInstance::CreateStatic(&FNearestNeighborEditorModel::MakeInstance))
53 Записывает в KMeansTool значение MakeShared<FNearestNeighborKMeansTool>()
54 Вызывает KMeansTool->Register()
55 Записывает в StatsTool значение MakeShared<FNearestNeighborStatsTool>()
56 Вызывает StatsTool->Register()
```

<a id="sym-81461"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelEditorModule.cpp, строка 59 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelEditorModule::ShutdownModule()
```

AST · строки 59–80

```
62 Если (FModuleManager::Get().IsModuleLoaded(TEXT("MLDeformerFrameworkEditor")))
64   Объявляет — using ::UE::MLDeformer::FMLDeformerEditorModule;
65   Объявляет — using ::UE::MLDeformer::FMLDeformerEditorModelRegistry;
66   Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::GetModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
67   Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
68   Вызывает ModelRegistry.UnregisterEditorModel(UNearestNeighborModel::StaticClass())
72 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
74   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
75   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("NearestNeighborModelVizSettings"))
76   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("NearestNeighborModel"))
77   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("NearestNeighborModelSection"))
78   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-81462"></a>

## UE::NearestNeighborModel::Private::GetEditorModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 28 · function

```
FNearestNeighborEditorModel * UE::NearestNeighborModel::Private::GetEditorModel(const UNearestNeighborModel * Model)
```

AST · строки 28–37

```
30 Если (!Model)
32   Возвращает nullptr
34 Объявляет — using ::UE::MLDeformer::FMLDeformerEditorModule;
35 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
36 Возвращает static_cast<FNearestNeighborEditorModel*>(EditorModule.GetModelRegistry().GetEditorModel(const_cast<UNearestNeighborModel*>(Model)))
```

<a id="sym-81463"></a>

## UE::NearestNeighborModel::Private::CreateVertexAttributes

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 39 · function

```
void UE::NearestNeighborModel::Private::CreateVertexAttributes(USkeletalMesh & SkeletalMesh,const FString & AttributeName,const TArray<int32> & VertexMap,const TArray<float> & VertexWeights)
```

AST · строки 39–64

```
41 Объявляет — constexpr int32 LODIndex = 0;
43 Объявляет — FMeshDescription* MeshDescription = SkeletalMesh.GetMeshDescription(LODIndex);
44 Если (!MeshDescription)
46   Завершает вызов без значения
49 Объявляет — FSkeletalMeshAttributes MeshAttributes(*MeshDescription);
51 Если (!MeshDescription->VertexAttributes().HasAttribute(*AttributeName))
53   Вызывает MeshDescription->VertexAttributes().RegisterAttribute<float>(*AttributeName, 1, 0.0f)
55 Объявляет — TVertexAttributesRef<float> AttributeRef = MeshDescription->VertexAttributes().GetAttributesRef<float>(*AttributeName);
57 Вызывает check(VertexMap.Num() == VertexWeights.Num())
58 Цикл — for (int32 Index = 0; Index < VertexMap.Num(); ++Index)
60   Вызывает AttributeRef.Set(VertexMap[Index], VertexWeights[Index])
63 Вызывает SkeletalMesh.CommitMeshDescription(LODIndex)
```

<a id="sym-81464"></a>

## UE::NearestNeighborModel::Private::SNewAttributesDialog::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 71 · function

```
UE::NearestNeighborModel::Private::SNewAttributesDialog::SLATE_BEGIN_ARGS(SNewAttributesDialog)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-81465"></a>

## UE::NearestNeighborModel::Private::SNewAttributesDialog::SLATE_END_ARGS

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 72 · prototype

```
UE::NearestNeighborModel::Private::SNewAttributesDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-81466"></a>

## UE::NearestNeighborModel::Private::SNewAttributesDialog::GetAttributesName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 75 · function

```
const FString & UE::NearestNeighborModel::Private::SNewAttributesDialog::GetAttributesName() const
```

Границы Ctags · строки 75–75

```
75 Возвращает AttributesName
```

<a id="sym-81467"></a>

## UE::NearestNeighborModel::Private::SNewAttributesDialog::Construct

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 80 · function

```
void UE::NearestNeighborModel::Private::SNewAttributesDialog::Construct(const FArguments & InArgs)
```

AST · строки 80–129

```
82 Объявляет — FText DialogTitle = LOCTEXT("EnterAttributesNameDialogTitle", "New Vertex Attributes");
83 Вызывает SCustomDialog::Construct ( SCustomDialog::FArguments() .AutoCloseOnButtonPress(true) .Title(DialogTitle) .UseScrollBox(false) .Buttons( { SCustomDialog::FButton(LOCTEXT("OKText", "OK")) .SetPrimary(true) .SetFocus(), SCustomDialog::FButton(LOCTEXT("CancelText", "Cancel")) }) .Content() [ SNew(SBox) .Padding(FMargin(10.0f, 10.0f)) .MinDesiredWidth(400.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AttributesName", "Attributes Name:")) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) .Padding(FMargin(4.0f, 0.0f)) [ SNew(SEditableTextBox) .OnTextChanged_Lambda([&AttributesName = AttributesName](const FText& InText) { AttributesName = InText.ToString(); }) ] ] ] ] )
```

<a id="sym-81468"></a>

## UE::NearestNeighborModel::Private::SNewAttributesDialog::Construct::__anond3dcdf420102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 121 · function

```
UE::NearestNeighborModel::Private::SNewAttributesDialog::Construct::__anond3dcdf420102(const FText& InText)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&AttributesName = AttributesName]
122 Записывает в AttributesName значение InText.ToString()
```

<a id="sym-81469"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 131 · function

```
void UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones(FDetailWidgetRow & Row,IDetailLayoutBuilder & LayoutBuilder,UNearestNeighborModelSection & Section,const FNearestNeighborEditorModel & EditorModel)
```

AST · строки 131–218

```
133 Операция — Row.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SelectedBones", "Selected Bones")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4, 2) .AutoHeight() [ SNew(STextBlock) .Text_Lambda([&Section]() { return FText::FromString(Section.GetBoneNamesString()); }) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText_Lambda([&Section]() { return FText::FromString(Section.GetBoneNamesString()); }) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SelectBones", "Select Bones")) .OnClicked_Lambda([&Section, &EditorModel]() { UNearestNeighborModel* const Model = Cast<UNearestNeighborModel>(EditorModel.GetModel()); if (!Model) { return FReply::Handled(); } USkeletalMesh* const SkelMesh = Model->GetSkeletalMesh(); if (!SkelMesh) { return FReply::Handled(); } const FLinearColor HighlightColor = UE::MLDeformer::FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor"); TSharedPtr<UE::MLDeformer::SMLDeformerBonePickerDialog> Dialog = SNew(UE::MLDeformer::SMLDeformerBonePickerDialog) .RefSkeleton(&SkelMesh->GetRefSkeleton()) .AllowMultiSelect(true) .HighlightBoneNamesColor(FSlateColor(HighlightColor)) .HighlightBoneNames(Section.GetBoneNames()); Dialog->ShowModal(); const TArray<FName>& BoneNames = Dialog->GetPickedBoneNames(); if (!BoneNames.IsEmpty()) { Section.SetBoneNames(BoneNames); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("CreateAttributes", "Create Attributes")) .OnClicked_Lambda([&Section, &EditorModel]() { TSharedPtr<SNewAttributesDialog> Dialog = SNew(SNewAttributesDialog); Dialog->ShowModal(); const FString& AttributesName = Dialog->GetAttributesName(); UE_LOGF(LogNearestNeighborModel, Log, "Create Attributes: %ls", *AttributesName); UNearestNeighborModel* const Model = Cast<UNearestNeighborModel>(EditorModel.GetModel()); if (!Model || !Model->GetSkeletalMesh()) { return FReply::Handled(); } CreateVertexAttributes(*Model->GetSkeletalMesh(), AttributesName, Section.GetVertexMap(), Section.GetVertexWeights()); return FReply::Handled(); }) ] ] ]
```

<a id="sym-81470"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420202

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 148 · function

```
UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420202()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [&Section]
149 Возвращает FText::FromString(Section.GetBoneNamesString())
```

<a id="sym-81471"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420302

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 153 · function

```
UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420302()
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [&Section]
154 Возвращает FText::FromString(Section.GetBoneNamesString())
```

<a id="sym-81472"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420402

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 167 · function

```
UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420402()
```

Лямбда AST · строки 167–193

```
166 Захват лямбды — [&Section, &EditorModel]
168 Объявляет — UNearestNeighborModel* const Model = Cast<UNearestNeighborModel>(EditorModel.GetModel());
169 Если (!Model)
171   Возвращает FReply::Handled()
173 Объявляет — USkeletalMesh* const SkelMesh = Model->GetSkeletalMesh();
174 Если (!SkelMesh)
176   Возвращает FReply::Handled()
178 Объявляет — const FLinearColor HighlightColor = UE::MLDeformer::FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
179 Объявляет — TSharedPtr<UE::MLDeformer::SMLDeformerBonePickerDialog> Dialog = SNew(UE::MLDeformer::SMLDeformerBonePickerDialog) .RefSkeleton(&SkelMesh->GetRefSkeleton()) .AllowMultiSelect(true) .HighlightBoneNamesColor(FSlateColor(HighlightColor)) .HighlightBoneNames(Section.GetBoneNames());
186 Вызывает Dialog->ShowModal()
187 Объявляет — const TArray<FName>& BoneNames = Dialog->GetPickedBoneNames();
188 Если (!BoneNames.IsEmpty())
190   Вызывает Section.SetBoneNames(BoneNames)
192 Возвращает FReply::Handled()
```

<a id="sym-81473"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420502

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 200 · function

```
UE::NearestNeighborModel::Private::CreateWeightMapWidgetSelectedBones::__anond3dcdf420502()
```

Лямбда AST · строки 200–214

```
199 Захват лямбды — [&Section, &EditorModel]
201 Объявляет — TSharedPtr<SNewAttributesDialog> Dialog = SNew(SNewAttributesDialog);
202 Вызывает Dialog->ShowModal()
203 Объявляет — const FString& AttributesName = Dialog->GetAttributesName();
204 Вызывает UE_LOGF(LogNearestNeighborModel, Log, "Create Attributes: %ls", *AttributesName)
206 Объявляет — UNearestNeighborModel* const Model = Cast<UNearestNeighborModel>(EditorModel.GetModel());
207 Если (!Model || !Model->GetSkeletalMesh())
209   Возвращает FReply::Handled()
212 Вызывает CreateVertexAttributes(*Model->GetSkeletalMesh(), AttributesName, Section.GetVertexMap(), Section.GetVertexWeights())
213 Возвращает FReply::Handled()
```

<a id="sym-81474"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetFromText

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 220 · function

```
void UE::NearestNeighborModel::Private::CreateWeightMapWidgetFromText(FDetailWidgetRow & Row,IDetailLayoutBuilder & LayoutBuilder,UNearestNeighborModelSection & Section,const FNearestNeighborEditorModel & EditorModel)
```

AST · строки 220–260

```
222 Объявляет — TSharedPtr<IPropertyHandle> VertexMapHandle = LayoutBuilder.GetProperty(UNearestNeighborModelSection::GetVertexMapStringPropertyName());
223 Если (VertexMapHandle.IsValid())
225   Операция — Row.NameContent() [ VertexMapHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2, 2) .AutoHeight() [ SNew(STextComboBox) .OptionsSource(EditorModel.GetVertexMapSelector()->GetOptions()) .OnSelectionChanged_Lambda([&Section, &EditorModel](TSharedPtr<FString> InString, ESelectInfo::Type InSelectInfo) { EditorModel.GetVertexMapSelector()->OnSelectionChanged(Section, InString, InSelectInfo); }) .InitiallySelectedItem(EditorModel.GetVertexMapSelector()->GetSelectedItem(Section)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([&Section]() { return Section.GetMeshIndex() == INDEX_NONE; }))) [ VertexMapHandle->CreatePropertyValueWidget() ] ] ]
258   Вызывает LayoutBuilder.HideProperty(VertexMapHandle)
```

<a id="sym-81475"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetFromText::__anond3dcdf420602

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 239 · function

```
UE::NearestNeighborModel::Private::CreateWeightMapWidgetFromText::__anond3dcdf420602(TSharedPtr<FString> InString, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [&Section, &EditorModel]
240 Вызывает EditorModel.GetVertexMapSelector()->OnSelectionChanged(Section, InString, InSelectInfo)
```

<a id="sym-81476"></a>

## UE::NearestNeighborModel::Private::CreateWeightMapWidgetFromText::__anond3dcdf420702

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 250 · function

```
UE::NearestNeighborModel::Private::CreateWeightMapWidgetFromText::__anond3dcdf420702()
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [&Section]
251 Возвращает Section.GetMeshIndex() == INDEX_NONE
```

<a id="sym-81477"></a>

## UE::NearestNeighborModel::Private::OpenTxtFileDialog

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 262 · function

```
TOptional<FString> UE::NearestNeighborModel::Private::OpenTxtFileDialog(const FString & DefaultPath)
```

AST · строки 262–291

```
264 Объявляет — TOptional<FString> Empty;
265 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
266 Если (DesktopPlatform == nullptr)
268   Возвращает Empty
271 Объявляет — TArray<FString> FileTypes;
272 Вызывает FileTypes.Add("Text Files (*.txt)|*.txt")
274 Объявляет — TArray<FString> OutFileNames;
275 Объявляет — const bool bFileDialogOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), TEXT("Choose a txt"), DefaultPath, TEXT(""), FileTypes[0], EFileDialogFlags::None, OutFileNames );
285 Если (bFileDialogOpened && OutFileNames.Num() > 0)
287   Возвращает OutFileNames[0]
290 Возвращает Empty
```

<a id="sym-81478"></a>

## UE::NearestNeighborModel::SNearestNeighborModelSectionWidget::Construct

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 294 · function

```
void UE::NearestNeighborModel::SNearestNeighborModelSectionWidget::Construct(const FArguments & InArgs)
```

AST · строки 294–317

```
296 Записывает в Section значение InArgs._Section
298 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
300 Объявляет — FDetailsViewArgs Args;
301 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
302 Записывает в Args.bAllowSearch значение false
303 Записывает в Args.bShowObjectLabel значение false
304 Записывает в Args.bShowScrollBar значение false
305 Записывает в DetailsView значение PropertyModule.CreateDetailView(Args)
306 Вызывает DetailsView->SetObject(Section)
308 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-81479"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 319 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 319–436

```
321 Вызывает DetailBuilder.HideCategory("Section Private")
322 Объявляет — IDetailCategoryBuilder& SectionBuilder = DetailBuilder.EditCategory("Section", LOCTEXT("SectionCategory", "Section"));
323 Вызывает SectionBuilder.AddProperty(UNearestNeighborModelSection::GetNumBasisPropertyName())
326 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailBuilder.GetSelectedObjects();
327 Если (SelectedObjects.IsEmpty())
329   Завершает вызов без значения
331 Объявляет — TWeakObjectPtr<UObject> SelectedObject = SelectedObjects[0];
332 Если (!SelectedObject.IsValid())
334   Завершает вызов без значения
336 Объявляет — UNearestNeighborModelSection* Section = Cast<UNearestNeighborModelSection>(SelectedObject.Get());
337 Если (!Section)
339   Завершает вызов без значения
342 Объявляет — const FNearestNeighborEditorModel* EditorModel = Private::GetEditorModel(Section->GetModel());
343 Если (!EditorModel)
345   Завершает вызов без значения
348 Вызывает SectionBuilder.AddProperty(UNearestNeighborModelSection::GetWeightMapCreationMethodPropertyName())
350 Объявляет — FDetailWidgetRow& WeightMapFromTextRow = SectionBuilder.AddCustomRow(LOCTEXT("WeightMapFromText", "WeightMapFromText")) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([Section]() { return Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::FromText ? EVisibility::Visible : EVisibility::Collapsed; })));
358 Вызывает Private::CreateWeightMapWidgetFromText(WeightMapFromTextRow, DetailBuilder, *Section, *EditorModel)
360 Объявляет — FDetailWidgetRow& WeightMapSelectedBonesRow = SectionBuilder.AddCustomRow(LOCTEXT("WeightMapSelectedBones", "WeightMapSelectedBones")) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([Section]() { return Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::SelectedBones ? EVisibility::Visible : EVisibility::Collapsed; })));
368 Вызывает Private::CreateWeightMapWidgetSelectedBones(WeightMapSelectedBonesRow, DetailBuilder, *Section, *EditorModel)
370 Вызывает SectionBuilder.AddProperty(UNearestNeighborModelSection::GetAttributeNamePropertyName()) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([Section]() { return Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::VertexAttributes ? EVisibility::Visible : EVisibility::Collapsed; })))
380 Объявляет — IDetailPropertyRow& ExternalTxtFileRow = SectionBuilder.AddProperty(UNearestNeighborModelSection::GetExternalTxtFilePropertyName()) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([Section]() { return Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::ExternalTxt ? EVisibility::Visible : EVisibility::Collapsed; })));
389 Операция — ExternalTxtFileRow.CustomWidget() .NameContent() [ ExternalTxtFileRow.GetPropertyHandle()->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.8f) .VAlign(VAlign_Center) [ ExternalTxtFileRow.GetPropertyHandle()->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(2, 2) .MinDesiredWidth(20.f) [ SNew(SButton) .Text(LOCTEXT("ChooseExternalTxtButton", "...")) .OnClicked_Lambda([Section]() { using ::UE::NearestNeighborModel::Private::OpenTxtFileDialog; const FString CurrentPath = Section->GetExternalTxtFile(); FString DefaultPath = FPaths::ProjectIntermediateDir(); if (CurrentPath.Len() > 0) { DefaultPath = FPaths::GetPath(CurrentPath); } TOptional<FString> PathOpt = OpenTxtFileDialog(DefaultPath); if (PathOpt.IsSet()) { Section->SetExternalTxtFile(PathOpt.GetValue()); } return FReply::Handled(); }) ] ] ]
433 Вызывает SectionBuilder.AddProperty(UNearestNeighborModelSection::GetNeighborPosesPropertyName())
434 Вызывает SectionBuilder.AddProperty(UNearestNeighborModelSection::GetNeighborMeshesPropertyName())
435 Вызывает SectionBuilder.AddProperty(UNearestNeighborModelSection::GetExcludedFramesPropertyName())
```

<a id="sym-81480"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420802

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 353 · function

```
UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420802()
```

Лямбда AST · строки 353–357

```
352 Захват лямбды — [Section]
354 Возвращает Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::FromText ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-81481"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420902

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 363 · function

```
UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420902()
```

Лямбда AST · строки 363–367

```
362 Захват лямбды — [Section]
364 Возвращает Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::SelectedBones ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-81482"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420a02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 373 · function

```
UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420a02()
```

Лямбда AST · строки 373–377

```
372 Захват лямбды — [Section]
374 Возвращает Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::VertexAttributes ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-81483"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420b02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 383 · function

```
UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420b02()
```

Лямбда AST · строки 383–387

```
382 Захват лямбды — [Section]
384 Возвращает Section->GetWeightMapCreationMethod() == ENearestNeighborModelSectionWeightMapCreationMethod::ExternalTxt ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-81484"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420c02

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.cpp, строка 414 · function

```
UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails::__anond3dcdf420c02()
```

Лямбда AST · строки 414–428

```
413 Захват лямбды — [Section]
415 Объявляет — using ::UE::NearestNeighborModel::Private::OpenTxtFileDialog;
416 Объявляет — const FString CurrentPath = Section->GetExternalTxtFile();
417 Объявляет — FString DefaultPath = FPaths::ProjectIntermediateDir();
418 Если (CurrentPath.Len() > 0)
420   Записывает в DefaultPath значение FPaths::GetPath(CurrentPath)
422 Объявляет — TOptional<FString> PathOpt = OpenTxtFileDialog(DefaultPath);
423 Если (PathOpt.IsSet())
425   Вызывает Section->SetExternalTxtFile(PathOpt.GetValue())
427 Возвращает FReply::Handled()
```

<a id="sym-81485"></a>

## UE::NearestNeighborModel::SNearestNeighborModelSectionWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.h, строка 15 · function

```
UE::NearestNeighborModel::SNearestNeighborModelSectionWidget::SLATE_BEGIN_ARGS(SNearestNeighborModelSectionWidget)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-81486"></a>

## UE::NearestNeighborModel::SNearestNeighborModelSectionWidget::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.h, строка 16 · prototype

```
UE::NearestNeighborModel::SNearestNeighborModelSectionWidget::SLATE_ARGUMENT(UNearestNeighborModelSection *,Section)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-81487"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::MakeInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.h, строка 29 · function

```
TSharedRef<IDetailCustomization> UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FNearestNeighborModelSectionCustomization>()
```

<a id="sym-81488"></a>

## UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelSectionCustomization.h, строка 34 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborModelSectionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81479)

<a id="sym-81489"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::FNearestNeighborModelEditorStyle

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelStyle.cpp, строка 14 · function

```
UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::FNearestNeighborModelEditorStyle()
```

AST · строки 14–26

```
14 Инициализирует — : FSlateStyleSet("NearestNeighborModelEditorStyle")
16 Объявляет — const FString ResourceDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("NearestNeighborModel"))->GetBaseDir(), TEXT("Resources"));
17 Вызывает SetContentRoot(ResourceDir)
20 Вызывает Set("NearestNeighborModel.NearestNeighborActors.WireframeColor", FLinearColor(1.0f, 1.0f, 0.0f))
21 Вызывает Set("NearestNeighborModel.NearestNeighborActors.LabelColor", FLinearColor(1.0f, 1.0f, 0.0f))
22 Вызывает Set("NearestNeighborModel.Verts.VertsColor0", FLinearColor(0.7f, 0.7f, 0.7f))
23 Вызывает Set("NearestNeighborModel.Verts.VertsColor1", FLinearColor(1.0f, 0.5f, 0.0f))
25 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-81490"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::~FNearestNeighborModelEditorStyle

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelStyle.cpp, строка 28 · function

```
UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::~FNearestNeighborModelEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-81491"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::Get

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelStyle.cpp, строка 33 · function

```
FNearestNeighborModelEditorStyle & UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::Get()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static FNearestNeighborModelEditorStyle Inst;
36 Возвращает Inst
```

<a id="sym-81492"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::MakeInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelVizSettingsDetails.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShareable(new FNearestNeighborModelVizSettingsDetails())
```

<a id="sym-81493"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddAdditionalSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelVizSettingsDetails.cpp, строка 21 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddAdditionalSettings()
```

AST · строки 21–26

```
23 Вызывает FMLDeformerMorphModelVizSettingsDetails::AddAdditionalSettings()
24 Вызывает AddTrainingMeshAdditionalSettings()
25 Вызывает AddLiveAdditionalSettings()
```

<a id="sym-81494"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddTrainingMeshAdditionalSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelVizSettingsDetails.cpp, строка 28 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddTrainingMeshAdditionalSettings()
```

AST · строки 28–67

```
30 Если (!DetailLayoutBuilder || !TrainingMeshesCategoryBuilder)
32   Завершает вызов без значения
34 Объявляет — const FNearestNeighborEditorModel* const NNEditorModel = GetCastEditorModel();
35 Если (!EditorModel)
37   Завершает вызов без значения
40 Вызывает TrainingMeshesCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNearestNeighborModelVizSettings, bDrawVerts), UNearestNeighborModelVizSettings::StaticClass())
42 Объявляет — FVertVizSelector* const VertVizSelector = NNEditorModel->GetVertVizSelector();
43 Если (!VertVizSelector)
45   Завершает вызов без значения
48 Объявляет — TSharedRef<STextComboBox> VertVizComboBox = SNew(STextComboBox) .OptionsSource(VertVizSelector->GetOptions()) .InitiallySelectedItem(VertVizSelector->GetSelectedItem()) .OnSelectionChanged_Lambda([VertVizSelector](TSharedPtr<FString> InSelectedItem, ESelectInfo::Type SelectInfo) { VertVizSelector->OnSelectionChanged(InSelectedItem, SelectInfo); }) .Font(IDetailLayoutBuilder::GetDetailFont());
57 Объявляет — TSharedRef<IPropertyHandle> VertVizHandle = DetailLayoutBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UNearestNeighborModelVizSettings, VertVizSectionIndex), UNearestNeighborModelVizSettings::StaticClass());
58 Операция — TrainingMeshesCategoryBuilder->AddProperty(VertVizHandle).CustomWidget() .NameContent() [ VertVizHandle->CreatePropertyNameWidget() ] .ValueContent() [ VertVizComboBox ]
```

<a id="sym-81495"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddTrainingMeshAdditionalSettings::__anona536a4040102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelVizSettingsDetails.cpp, строка 52 · function

```
UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddTrainingMeshAdditionalSettings::__anona536a4040102(TSharedPtr<FString> InSelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [VertVizSelector]
53 Вызывает VertVizSelector->OnSelectionChanged(InSelectedItem, SelectInfo)
```

<a id="sym-81496"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddLiveAdditionalSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelVizSettingsDetails.cpp, строка 69 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddLiveAdditionalSettings()
```

AST · строки 69–74

```
71 Объявляет — IDetailGroup& NNGroup = LiveSettingsCategory->AddGroup("Nearest Neighbor", LOCTEXT("NearestNeighborLabel", "Nearest Neighbor"), false, true);
72 Вызывает NNGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(GET_MEMBER_NAME_STRING_CHECKED(UNearestNeighborModelVizSettings, NearestNeighborActorSectionIndex), UNearestNeighborModelVizSettings::StaticClass()))
73 Вызывает NNGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UNearestNeighborModelVizSettings::GetNearestNeighborIdsPropertyName(), UNearestNeighborModelVizSettings::StaticClass()))
```

<a id="sym-81497"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::GetCastEditorModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborModelVizSettingsDetails.cpp, строка 76 · function

```
FNearestNeighborEditorModel * UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::GetCastEditorModel() const
```

AST · строки 76–79

```
78 Возвращает static_cast<FNearestNeighborEditorModel*>(EditorModel)
```

<a id="sym-81498"></a>

## UNearestNeighborTrainingModel::~UNearestNeighborTrainingModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 20 · prototype

```
UNearestNeighborTrainingModel::~UNearestNeighborTrainingModel()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81499"></a>

## UNearestNeighborTrainingModel::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 22 · function

```
void UNearestNeighborTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

AST · строки 22–27

```
24 Вызывает UMLDeformerGeomCacheTrainingModel::Init(InEditorModel)
25 Вызывает check(InEditorModel != nullptr)
26 Вызывает check(InEditorModel->GetModel() != nullptr)
```

<a id="sym-81500"></a>

## UNearestNeighborTrainingModel::GetNearestNeighborModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 29 · function

```
UNearestNeighborModel * UNearestNeighborTrainingModel::GetNearestNeighborModel() const
```

Возвращает результат GetCastModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает GetCastModel()
```

<a id="sym-81501"></a>

## UNearestNeighborTrainingModel::GetNumFramesAnimSequence

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 34 · function

```
int32 UNearestNeighborTrainingModel::GetNumFramesAnimSequence(const UAnimSequence * Anim) const
```

Возвращает результат UE::NearestNeighborModel::FHelpers::GetNumFrames с аргументами Anim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает UE::NearestNeighborModel::FHelpers::GetNumFrames(Anim)
```

<a id="sym-81502"></a>

## UNearestNeighborTrainingModel::GetNumFramesGeometryCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 39 · function

```
int32 UNearestNeighborTrainingModel::GetNumFramesGeometryCache(const UGeometryCache * GeometryCache) const
```

Возвращает результат UE::NearestNeighborModel::FHelpers::GetNumFrames с аргументами GeometryCache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает UE::NearestNeighborModel::FHelpers::GetNumFrames(GeometryCache)
```

<a id="sym-81503"></a>

## UNearestNeighborTrainingModel::GetModelSkeleton

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 44 · function

```
const USkeleton * UNearestNeighborTrainingModel::GetModelSkeleton(const UMLDeformerModel * Model) const
```

AST · строки 44–54

```
46 Если (Model)
48   Если (const USkeletalMesh* const SkeletalMesh = Model->GetSkeletalMesh())
50     Возвращает SkeletalMesh->GetSkeleton()
53 Возвращает nullptr
```

<a id="sym-81504"></a>

## UNearestNeighborTrainingModel::SetCustomSamplerData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 57 · function

```
bool UNearestNeighborTrainingModel::SetCustomSamplerData(UAnimSequence * Anim,UGeometryCache * Cache)
```

AST с фрагментами · строки 57–70

```
59 Если (!CustomSampler.Get())
61   Вызывает SetNewCustomSampler()
62   Если (!CustomSampler.Get() || !CustomSampler->IsInitialized())
64     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Failed to initialize CustomSampler. Please provide at least one AnimSequence in TrainingAnimList")
65     Возвращает false
68 Вызывает CustomSampler->Customize(Anim, Cache)
69 Возвращает true
```

<a id="sym-81505"></a>

## UNearestNeighborTrainingModel::CustomSample

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 72 · function

```
bool UNearestNeighborTrainingModel::CustomSample(int32 Frame)
```

AST · строки 72–86

```
74 Если (!CustomSampler.Get())
76   Возвращает false
78 Если (!CustomSampler->CustomSample(Frame))
80   Возвращает false
83 Записывает в CustomSamplerBoneRotations значение CustomSampler->GetBoneRotations()
84 Записывает в CustomSamplerDeltas значение CustomSampler->GetVertexDeltas()
85 Возвращает true
```

<a id="sym-81506"></a>

## UNearestNeighborTrainingModel::SetCustomSamplerDataFromSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 88 · function

```
bool UNearestNeighborTrainingModel::SetCustomSamplerDataFromSection(int32 SectionIndex)
```

AST с фрагментами · строки 88–115

```
90 Если (!CustomSampler.Get())
92   Вызывает SetNewCustomSampler()
93   Если (!CustomSampler.Get() || !CustomSampler->IsInitialized())
95     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Failed to initialize CustomSampler. Please provide at least one AnimSequence in TrainingAnimList")
96     Возвращает false
100 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
101 Если (!NearestNeighborModel)
103   Возвращает false
106 Если (SectionIndex < 0 || SectionIndex >= NearestNeighborModel->GetNumSections())
108   Возвращает false
111 Объявляет — const UNearestNeighborModel::FSection& Section = NearestNeighborModel->GetSection(SectionIndex);
112 Объявляет — UAnimSequence* AnimSequence = Section.GetMutableNeighborPoses();
113 Объявляет — UGeometryCache* GeometryCache = Section.GetMutableNeighborMeshes();
114 Возвращает SetCustomSamplerData(AnimSequence, GeometryCache)
```

<a id="sym-81507"></a>

## UE::NearestNeighborModel::Private::VectorToFloat

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 119 · function

```
TArray<float> UE::NearestNeighborModel::Private::VectorToFloat(TConstArrayView<FVector3f> VectorArr)
```

AST · строки 119–130

```
121 Объявляет — TArray<float> FloatArr;
122 Вызывает FloatArr.SetNumUninitialized(VectorArr.Num() * 3)
123 Цикл — for (int32 i = 0; i < VectorArr.Num(); i++)
125   Записывает в FloatArr[i * 3] значение VectorArr[i].X
126   Записывает в FloatArr[i * 3 + 1] значение VectorArr[i].Y
127   Записывает в FloatArr[i * 3 + 2] значение VectorArr[i].Z
129 Возвращает FloatArr
```

<a id="sym-81508"></a>

## UNearestNeighborTrainingModel::GetUnskinnedVertexPositions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 133 · function

```
TArray<float> UNearestNeighborTrainingModel::GetUnskinnedVertexPositions()
```

AST с фрагментами · строки 133–147

```
135 Объявляет — TArray<float> Empty;
136 Если (!CustomSampler.Get())
138   Вызывает SetNewCustomSampler()
140 Если (!CustomSampler.Get() || !CustomSampler->IsInitialized())
142   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Failed to initialize customSampler. Please provide at least one AnimSequence in TrainingAnimList")
143   Возвращает TArray<float>()
145 Объявляет — const TArray<FVector3f>& PositionsVec = CustomSampler->GetUnskinnedVertexPositions();
146 Возвращает UE::NearestNeighborModel::Private::VectorToFloat(PositionsVec)
```

<a id="sym-81509"></a>

## UNearestNeighborTrainingModel::GetMeshIndexBuffer

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 149 · function

```
TArray<int32> UNearestNeighborTrainingModel::GetMeshIndexBuffer()
```

AST с фрагментами · строки 149–162

```
151 Если (!CustomSampler.Get())
153   Вызывает SetNewCustomSampler()
155 Если (!CustomSampler.Get() || !CustomSampler->IsInitialized())
157   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Failed to initialize customSampler. Please provide at least one AnimSequence in TrainingAnimList")
158   Возвращает TArray<int32>()
160 Объявляет — TArray<uint32> UIndexBuffer = CustomSampler->GetMeshIndexBuffer();
161 Возвращает TArray<int32>((int32*)UIndexBuffer.GetData(), UIndexBuffer.Num())
```

<a id="sym-81510"></a>

## UNearestNeighborTrainingModel::CreateModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 164 · function

```
UNearestNeighborModelInstance * UNearestNeighborTrainingModel::CreateModelInstance()
```

AST · строки 164–179

```
166 Объявляет — UNearestNeighborModelInstance* const ModelInstance = NewObject<UNearestNeighborModelInstance>(this);
167 Объявляет — UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
168 Если (!NearestNeighborModel)
170   Возвращает nullptr
172 Вызывает ModelInstance->SetModel(NearestNeighborModel)
173 Объявляет — USkeletalMeshComponent* const DummySKC = NewObject<USkeletalMeshComponent>(ModelInstance);
174 Вызывает DummySKC->SetSkeletalMesh(NearestNeighborModel->GetSkeletalMesh())
176 Вызывает ModelInstance->Init(DummySKC)
177 Вызывает ModelInstance->PostMLDeformerComponentInit()
178 Возвращает ModelInstance
```

<a id="sym-81511"></a>

## UNearestNeighborTrainingModel::DestroyModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 181 · function

```
void UNearestNeighborTrainingModel::DestroyModelInstance(UNearestNeighborModelInstance * ModelInstance)
```

Передаёт управление ModelInstance->ConditionalBeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает ModelInstance->ConditionalBeginDestroy()
```

<a id="sym-81512"></a>

## UNearestNeighborTrainingModel::SetNewCustomSampler

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 186 · function

```
void UNearestNeighborTrainingModel::SetNewCustomSampler()
```

AST · строки 186–190

```
188 Записывает в CustomSampler значение MakeUnique<UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler>()
189 Вызывает CustomSampler->Init(EditorModel, 0)
```

<a id="sym-81513"></a>

## UNearestNeighborTrainingModel::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 192 · function

```
UNearestNeighborModel * UNearestNeighborTrainingModel::GetCastModel() const
```

AST · строки 192–195

```
194 Возвращает Cast<UNearestNeighborModel>(GetModel())
```

<a id="sym-81514"></a>

## UNearestNeighborTrainingModel::GetCastEditorModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/NearestNeighborTrainingModel.cpp, строка 197 · function

```
UE::NearestNeighborModel::FNearestNeighborEditorModel * UNearestNeighborTrainingModel::GetCastEditorModel() const
```

AST · строки 197–200

```
199 Возвращает static_cast<UE::NearestNeighborModel::FNearestNeighborEditorModel*>(GetEditorModel())
```

<a id="sym-81515"></a>

## UE::NearestNeighborModel::Private::CreateOrLoad

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 32 · function

```
T * UE::NearestNeighborModel::Private::CreateOrLoad(const FString & PackageName)
```

AST · строки 32–48

```
34 Объявляет — const FName AssetName(FPackageName::GetLongPackageAssetName(PackageName));
35 Если (UPackage* const Package = CreatePackage(*PackageName))
37   Вызывает LoadPackage(nullptr, *PackageName, LOAD_Quiet | LOAD_EditorOnly)
38   Объявляет — T* Asset = FindObject<T>(Package, *AssetName.ToString());
39   Если (!Asset)
41     Записывает в Asset значение NewObject<T>(Package, *AssetName.ToString(), RF_Public | RF_Standalone | RF_Transactional)
42     Вызывает Asset->MarkPackageDirty()
43     Вызывает FAssetRegistryModule::AssetCreated(Asset)
45   Возвращает Asset
47 Возвращает nullptr
```

<a id="sym-81516"></a>

## UE::NearestNeighborModel::Private::NewAssetDialog

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 51 · function

```
TObjectPtr<AssetType> UE::NearestNeighborModel::Private::NewAssetDialog(const FString & DefaultPath,const FString & DefaultName)
```

AST · строки 51–76

```
53 Объявляет — FSaveAssetDialogConfig Config;
55 Записывает в Config.DefaultPath значение DefaultPath
56 Записывает в Config.DefaultAssetName значение DefaultName
57 Вызывает Config.AssetClassNames.Add(AssetType::StaticClass()->GetClassPathName())
58 Записывает в Config.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
59 Записывает в Config.DialogTitleOverride значение LOCTEXT("ExportAssetTitle", "Export Asset As")
62 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
64 Объявляет — FString NewPackageName;
65 Объявляет — FText OutError;
66 Цикл — for (bool bFilenameValid = false; !bFilenameValid; bFilenameValid = FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError))
68   Объявляет — const FString AssetPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(Config);
69   Если (AssetPath.IsEmpty())
71     Возвращает nullptr
73   Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(AssetPath)
75 Возвращает CreateOrLoad<AssetType>(NewPackageName)
```

<a id="sym-81517"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 79 · function

```
FName UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolName()
```

Возвращает результат FName с аргументами "Key Pose Extraction Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FName("Key Pose Extraction Tool")
```

<a id="sym-81518"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolTip

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 84 · function

```
FText UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolTip()
```

Возвращает результат LOCTEXT с аргументами "NearestNeighborKMeansToolTip", "Extract key poses using K-Means clustering.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает LOCTEXT("NearestNeighborKMeansToolTip", "Extract key poses using K-Means clustering.")
```

<a id="sym-81519"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 89 · function

```
UObject * UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateData()
```

AST · строки 89–92

```
91 Возвращает NewObject<UNearestNeighborKMeansData>()
```

<a id="sym-81520"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::InitData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 94 · function

```
void UE::NearestNeighborModel::FNearestNeighborKMeansTool::InitData(UObject & Data,UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

AST · строки 94–103

```
96 Если (const UMLDeformerAsset* Asset = Toolkit.GetDeformerAsset())
98   Если (UNearestNeighborKMeansData* KMeansData = Cast<UNearestNeighborKMeansData>(&Data))
100     Записывает в KMeansData->NearestNeighborModelAsset значение Asset
```

<a id="sym-81521"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 105 · function

```
TSharedRef<SWidget> UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets(UObject & Data,TWeakPtr<UE::MLDeformer::FMLDeformerEditorModel> InEditorModel)
```

AST · строки 105–207

```
107 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(FText::FromString("New Poses")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&Data]() -> FReply { if (UNearestNeighborKMeansData* KMeansData = Cast<UNearestNeighborKMeansData>(&Data)) { if (KMeansData->NearestNeighborModelAsset) { const FString DefaultPath = FPackageName::GetLongPackagePath(KMeansData->NearestNeighborModelAsset->GetOutermost()->GetName()); const FString DefaultName = FString::Printf(TEXT("AS_Clusters_%s"), *KMeansData->NearestNeighborModelAsset->GetName()); UAnimSequence* Asset = Private::NewAssetDialog<UAnimSequence>(DefaultPath, DefaultName); KMeansData->ExtractedPoses = Asset; } } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(FText::FromString("New Geometry Cache")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&Data]() -> FReply { if (UNearestNeighborKMeansData* KMeansData = Cast<UNearestNeighborKMeansData>(&Data)) { if (KMeansData->NearestNeighborModelAsset) { const FString DefaultPath = FPackageName::GetLongPackagePath(KMeansData->NearestNeighborModelAsset->GetOutermost()->GetName()); const FString DefaultName = FString::Printf(TEXT("AS_Clusters_%s"), *KMeansData->NearestNeighborModelAsset->GetName()); UGeometryCache* Asset = Private::NewAssetDialog<UGeometryCache>(DefaultPath, DefaultName); KMeansData->ExtractedCache = Asset; } } return FReply::Handled(); }) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(300) [ SNew(SButton) .Text(FText::FromString("Extract")) .HAlign(HAlign_Center) .OnClicked_Lambda([&Data, InEditorModel]() -> FReply { if (TSharedPtr<UE::MLDeformer::FMLDeformerEditorModel> EditorModel = InEditorModel.Pin()) { if (UNearestNeighborKMeansData* KMeansData = Cast<UNearestNeighborKMeansData>(&Data)) { EOpFlag Result = EOpFlag::Success; if (!EditorModel->IsReadyForTraining()) { Result = EOpFlag::Error; UE_LOGF(LogNearestNeighborModel, Error, "Model is not ready for training. Please check if training data is not empty or reload MLDeformer editor."); } else { UNearestNeighborTrainingModel* TrainingModel = FHelpers::NewDerivedObject<UNearestNeighborTrainingModel>(); TrainingModel->Init(EditorModel.Get()); const int32 ResultInt = TrainingModel->KmeansClusterPoses(KMeansData); Result = ToOpFlag(ResultInt); } const FText WindowTitle = LOCTEXT("KmeansWindowTitle", "Extraction Results"); if (OpFlag::HasError(Result)) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("KmeansError", "Failed to extract poses. Please check the Output Log for details."), WindowTitle); } else if (OpFlag::HasWarning(Result)) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("KmeansWarning", "Extraction finished with warnings. Please check the Output Log for details."), WindowTitle); } } } return FReply::Handled(); }) ] ]
```

<a id="sym-81522"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets::__anon58312cc00102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 121 · function

```
FReply UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets::__anon58312cc00102()
```

Лямбда AST · строки 121–133

```
120 Захват лямбды — [&Data]
122 Если (UNearestNeighborKMeansData* KMeansData = Cast<UNearestNeighborKMeansData>(&Data))
124   Если (KMeansData->NearestNeighborModelAsset)
126     Объявляет — const FString DefaultPath = FPackageName::GetLongPackagePath(KMeansData->NearestNeighborModelAsset->GetOutermost()->GetName());
127     Объявляет — const FString DefaultName = FString::Printf(TEXT("AS_Clusters_%s"), *KMeansData->NearestNeighborModelAsset->GetName());
128     Объявляет — UAnimSequence* Asset = Private::NewAssetDialog<UAnimSequence>(DefaultPath, DefaultName);
129     Записывает в KMeansData->ExtractedPoses значение Asset
132 Возвращает FReply::Handled()
```

<a id="sym-81523"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets::__anon58312cc00202

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 143 · function

```
FReply UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets::__anon58312cc00202()
```

Лямбда AST · строки 143–155

```
142 Захват лямбды — [&Data]
144 Если (UNearestNeighborKMeansData* KMeansData = Cast<UNearestNeighborKMeansData>(&Data))
146   Если (KMeansData->NearestNeighborModelAsset)
148     Объявляет — const FString DefaultPath = FPackageName::GetLongPackagePath(KMeansData->NearestNeighborModelAsset->GetOutermost()->GetName());
149     Объявляет — const FString DefaultName = FString::Printf(TEXT("AS_Clusters_%s"), *KMeansData->NearestNeighborModelAsset->GetName());
150     Объявляет — UGeometryCache* Asset = Private::NewAssetDialog<UGeometryCache>(DefaultPath, DefaultName);
151     Записывает в KMeansData->ExtractedCache значение Asset
154 Возвращает FReply::Handled()
```

<a id="sym-81524"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets::__anon58312cc00302

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.cpp, строка 169 · function

```
FReply UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets::__anon58312cc00302()
```

Лямбда AST · строки 169–204

```
168 Захват лямбды — [&Data, InEditorModel]
170 Если (TSharedPtr<UE::MLDeformer::FMLDeformerEditorModel> EditorModel = InEditorModel.Pin())
172   Если (UNearestNeighborKMeansData* KMeansData = Cast<UNearestNeighborKMeansData>(&Data))
174     Объявляет — EOpFlag Result = EOpFlag::Success;
175     Если (!EditorModel->IsReadyForTraining())
177       Записывает в Result значение EOpFlag::Error
178       Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Model is not ready for training. Please check if training data is not empty or reload MLDeformer editor.")
180     Иначе
182       Объявляет — UNearestNeighborTrainingModel* TrainingModel = FHelpers::NewDerivedObject<UNearestNeighborTrainingModel>();
183       Вызывает TrainingModel->Init(EditorModel.Get())
184       Объявляет — const int32 ResultInt = TrainingModel->KmeansClusterPoses(KMeansData);
185       Записывает в Result значение ToOpFlag(ResultInt)
188     Объявляет — const FText WindowTitle = LOCTEXT("KmeansWindowTitle", "Extraction Results");
189     Если (OpFlag::HasError(Result))
191       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("KmeansError", "Failed to extract poses. Please check the Output Log for details."), WindowTitle)
195     Иначе
195       Если (OpFlag::HasWarning(Result))
197         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("KmeansWarning", "Extraction finished with warnings. Please check the Output Log for details."), WindowTitle)
203 Возвращает FReply::Handled()
```

<a id="sym-81525"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::~FNearestNeighborKMeansTool

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.h, строка 76 · prototype

```
UE::NearestNeighborModel::FNearestNeighborKMeansTool::~FNearestNeighborKMeansTool()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81526"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.h, строка 77 · prototype

```
FName UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolName()
```

[Разбор связанной реализации](symbols-0082.md#sym-81517)

<a id="sym-81527"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolTip

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.h, строка 78 · prototype

```
FText UE::NearestNeighborModel::FNearestNeighborKMeansTool::GetToolTip()
```

[Разбор связанной реализации](symbols-0082.md#sym-81518)

<a id="sym-81528"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.h, строка 79 · prototype

```
UObject * UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateData()
```

[Разбор связанной реализации](symbols-0082.md#sym-81519)

<a id="sym-81529"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::InitData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.h, строка 80 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborKMeansTool::InitData(UObject & Data,UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0082.md#sym-81520)

<a id="sym-81530"></a>

## UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborKMeansTool.h, строка 81 · prototype

```
TSharedRef<SWidget> UE::NearestNeighborModel::FNearestNeighborKMeansTool::CreateAdditionalWidgets(UObject & Data,TWeakPtr<UE::MLDeformer::FMLDeformerEditorModel> InEditorModel)
```

[Разбор связанной реализации](symbols-0082.md#sym-81521)

<a id="sym-81531"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.cpp, строка 19 · function

```
FName UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolName()
```

Возвращает результат FName с аргументами "Get Neighbor Stats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FName("Get Neighbor Stats")
```

<a id="sym-81532"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolTip

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.cpp, строка 24 · function

```
FText UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolTip()
```

Возвращает результат LOCTEXT с аргументами "NearestNeighborStatsToolTip", "Compute nearest neighbor statistics.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("NearestNeighborStatsToolTip", "Compute nearest neighbor statistics.")
```

<a id="sym-81533"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.cpp, строка 29 · function

```
UObject * UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateData()
```

AST · строки 29–32

```
31 Возвращает NewObject<UNearestNeighborStatsData>()
```

<a id="sym-81534"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::InitData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.cpp, строка 34 · function

```
void UE::NearestNeighborModel::FNearestNeighborStatsTool::InitData(UObject & Data,UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

AST · строки 34–43

```
36 Если (const UMLDeformerAsset* Asset = Toolkit.GetDeformerAsset())
38   Если (UNearestNeighborStatsData* StatsData = Cast<UNearestNeighborStatsData>(&Data))
40     Записывает в StatsData->NearestNeighborModelAsset значение Asset
```

<a id="sym-81535"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateAdditionalWidgets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.cpp, строка 45 · function

```
TSharedRef<SWidget> UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateAdditionalWidgets(UObject & Data,TWeakPtr<UE::MLDeformer::FMLDeformerEditorModel> InEditorModel)
```

AST · строки 45–87

```
47 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(300) [ SNew(SButton) .Text(FText::FromString("Get Stats")) .HAlign(HAlign_Center) .OnClicked_Lambda([&Data, InEditorModel]() -> FReply { if (TSharedPtr<UE::MLDeformer::FMLDeformerEditorModel> EditorModel = InEditorModel.Pin()) { if (UNearestNeighborStatsData* StatsData = Cast<UNearestNeighborStatsData>(&Data)) { UNearestNeighborTrainingModel* TrainingModel = FHelpers::NewDerivedObject<UNearestNeighborTrainingModel>(); TrainingModel->Init(EditorModel.Get()); const int32 ResultInt = TrainingModel->GetNeighborStats(StatsData); const EOpFlag Result = ToOpFlag(ResultInt); const FText WindowTitle = LOCTEXT("NeighborStatsWindowTitle", "Stats Results"); if (OpFlag::HasError(Result)) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NeighborStatsError", "Failed to compute stats. Please check the Output Log for details."), WindowTitle); } else if (OpFlag::HasWarning(Result)) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NeighborStatsWarning", "Finished with warnings. Please check the Output Log for details."), WindowTitle); } } } return FReply::Handled(); }) ] ]
```

<a id="sym-81536"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateAdditionalWidgets::__anon9578c8d00102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.cpp, строка 59 · function

```
FReply UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateAdditionalWidgets::__anon9578c8d00102()
```

Лямбда AST · строки 59–84

```
58 Захват лямбды — [&Data, InEditorModel]
60 Если (TSharedPtr<UE::MLDeformer::FMLDeformerEditorModel> EditorModel = InEditorModel.Pin())
62   Если (UNearestNeighborStatsData* StatsData = Cast<UNearestNeighborStatsData>(&Data))
64     Объявляет — UNearestNeighborTrainingModel* TrainingModel = FHelpers::NewDerivedObject<UNearestNeighborTrainingModel>();
65     Вызывает TrainingModel->Init(EditorModel.Get())
66     Объявляет — const int32 ResultInt = TrainingModel->GetNeighborStats(StatsData);
67     Объявляет — const EOpFlag Result = ToOpFlag(ResultInt);
68     Объявляет — const FText WindowTitle = LOCTEXT("NeighborStatsWindowTitle", "Stats Results");
69     Если (OpFlag::HasError(Result))
71       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NeighborStatsError", "Failed to compute stats. Please check the Output Log for details."), WindowTitle)
75     Иначе
75       Если (OpFlag::HasWarning(Result))
77         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NeighborStatsWarning", "Finished with warnings. Please check the Output Log for details."), WindowTitle)
83 Возвращает FReply::Handled()
```

<a id="sym-81537"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::~FNearestNeighborStatsTool

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.h, строка 38 · prototype

```
UE::NearestNeighborModel::FNearestNeighborStatsTool::~FNearestNeighborStatsTool()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-81538"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.h, строка 39 · prototype

```
FName UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolName()
```

[Разбор связанной реализации](symbols-0082.md#sym-81531)

<a id="sym-81539"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolTip

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.h, строка 40 · prototype

```
FText UE::NearestNeighborModel::FNearestNeighborStatsTool::GetToolTip()
```

[Разбор связанной реализации](symbols-0082.md#sym-81532)

<a id="sym-81540"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.h, строка 41 · prototype

```
UObject * UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateData()
```

[Разбор связанной реализации](symbols-0082.md#sym-81533)

<a id="sym-81541"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::InitData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.h, строка 42 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborStatsTool::InitData(UObject & Data,UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0082.md#sym-81534)

<a id="sym-81542"></a>

## UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateAdditionalWidgets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Private/Tools/NearestNeighborStatsTool.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::NearestNeighborModel::FNearestNeighborStatsTool::CreateAdditionalWidgets(UObject & Data,TWeakPtr<UE::MLDeformer::FMLDeformerEditorModel> InEditorModel)
```

[Разбор связанной реализации](symbols-0082.md#sym-81535)

<a id="sym-81543"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::MakeInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 34 · prototype

```
UE_API FMLDeformerEditorModel * UE::NearestNeighborModel::FNearestNeighborEditorModel::MakeInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81317)

Комментарий исходника

```
We need to implement this static MakeInstance method.
```

<a id="sym-81544"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetReferencerName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 37 · function

```
FString UE::NearestNeighborModel::FNearestNeighborEditorModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNearestNeighborEditorModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("FNearestNeighborEditorModel")
```

<a id="sym-81545"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 41 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::Init(const InitSettings & Settings)
```

[Разбор связанной реализации](symbols-0082.md#sym-81318)

Комментарий исходника

```
FMLDeformerEditorModel overrides.
```

<a id="sym-81546"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplerObject

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 42 · prototype

```
UE_API TSharedPtr<FMLDeformerSampler> UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplerObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-81547"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateActors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 43 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateActors(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-0082.md#sym-81320)

<a id="sym-81548"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Tick

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 44 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0082.md#sym-81321)

<a id="sym-81549"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::InitInputInfo

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 45 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

[Разбор связанной реализации](symbols-0082.md#sym-81322)

<a id="sym-81550"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Train

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 46 · prototype

```
UE_API ETrainingResult UE::NearestNeighborModel::FNearestNeighborEditorModel::Train()
```

[Разбор связанной реализации](symbols-0082.md#sym-81324)

<a id="sym-81551"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::LoadTrainedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 47 · prototype

```
UE_API bool UE::NearestNeighborModel::FNearestNeighborEditorModel::LoadTrainedNetwork() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81325)

<a id="sym-81552"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTrainingInputAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 48 · prototype

```
UE_API FMLDeformerTrainingInputAnim * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTrainingInputAnim(int32 Index) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81327)

<a id="sym-81553"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTimelineTrainingAnimList

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 49 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTimelineTrainingAnimList()
```

[Разбор связанной реализации](symbols-0082.md#sym-81328)

<a id="sym-81554"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 50 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0082.md#sym-81329)

<a id="sym-81555"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPostTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 51 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

[Разбор связанной реализации](symbols-0082.md#sym-81326)

<a id="sym-81556"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Render

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 52 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0082.md#sym-81330)

<a id="sym-81557"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTrainingDeviceList

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 53 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateTrainingDeviceList()
```

[Разбор связанной реализации](symbols-0082.md#sym-81323)

<a id="sym-81558"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 54 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

[Разбор связанной реализации](symbols-0082.md#sym-81350)

<a id="sym-81559"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::IsMorphWeightClampingSupported

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 58 · function

```
bool UE::NearestNeighborModel::FNearestNeighborEditorModel::IsMorphWeightClampingSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-81560"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::OnUpdateClicked

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 61 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::OnUpdateClicked()
```

[Разбор связанной реализации](symbols-0082.md#sym-81339)

<a id="sym-81561"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::ClearReferences

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 62 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::ClearReferences()
```

[Разбор связанной реализации](symbols-0082.md#sym-81340)

<a id="sym-81562"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertexMapSelector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 64 · prototype

```
UE_API FVertexMapSelector * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertexMapSelector() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81331)

<a id="sym-81563"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertVizSelector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 65 · prototype

```
UE_API FVertVizSelector * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetVertVizSelector() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81332)

<a id="sym-81564"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 68 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateSamplers()
```

[Разбор связанной реализации](symbols-0082.md#sym-81333)

<a id="sym-81565"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::IsAnimIndexValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 69 · prototype

```
UE_API bool UE::NearestNeighborModel::FNearestNeighborEditorModel::IsAnimIndexValid(int32 Index) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81334)

<a id="sym-81566"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 75 · prototype

```
UE_API UNearestNeighborModel * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81335)

Комментарий исходника

```
Some helpers that cast to this model's variants of some classes.
```

<a id="sym-81567"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastVizSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 76 · prototype

```
UE_API UNearestNeighborModelVizSettings * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetCastVizSettings() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81345)

<a id="sym-81568"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestMLDeformerComponent

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 77 · prototype

```
UE_API UMLDeformerComponent * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestMLDeformerComponent() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81346)

<a id="sym-81569"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestSkeletalMeshComponent

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 78 · prototype

```
UE_API USkeletalMeshComponent * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestSkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81347)

<a id="sym-81570"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestNearestNeighborModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 79 · prototype

```
UE_API UNearestNeighborModelInstance * UE::NearestNeighborModel::FNearestNeighborEditorModel::GetTestNearestNeighborModelInstance() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81348)

<a id="sym-81571"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateDefaultSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 80 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateDefaultSection()
```

[Разбор связанной реализации](symbols-0082.md#sym-81349)

<a id="sym-81572"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::Update

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 82 · prototype

```
UE_API EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::Update()
```

[Разбор связанной реализации](symbols-0082.md#sym-81338)

<a id="sym-81573"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CheckNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 83 · prototype

```
UE_API EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::CheckNetwork()
```

[Разбор связанной реализации](symbols-0082.md#sym-81341)

<a id="sym-81574"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 84 · prototype

```
UE_API EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborData()
```

[Разбор связанной реализации](symbols-0082.md#sym-81342)

<a id="sym-81575"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateMorphDeltas

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 85 · prototype

```
UE_API EOpFlag UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateMorphDeltas()
```

[Разбор связанной реализации](symbols-0082.md#sym-81343)

<a id="sym-81576"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborIds

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 86 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborIds()
```

[Разбор связанной реализации](symbols-0082.md#sym-81344)

<a id="sym-81577"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateNearestNeighborActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 88 · prototype

```
UE_API FNearestNeighborEditorModelActor * UE::NearestNeighborModel::FNearestNeighborEditorModel::CreateNearestNeighborActor(UWorld * World) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81336)

<a id="sym-81578"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 89 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborEditorModel::UpdateNearestNeighborActor(FNearestNeighborEditorModelActor & Actor) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81337)

<a id="sym-81579"></a>

## UE::NearestNeighborModel::FVertexMapSelector::Update

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 99 · prototype

```
void UE::NearestNeighborModel::FVertexMapSelector::Update(const USkeletalMesh * SkelMesh)
```

[Разбор связанной реализации](symbols-0082.md#sym-81351)

<a id="sym-81580"></a>

## UE::NearestNeighborModel::FVertexMapSelector::GetOptions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 100 · prototype

```
TArray<TSharedPtr<FString>> * UE::NearestNeighborModel::FVertexMapSelector::GetOptions()
```

[Разбор связанной реализации](symbols-0082.md#sym-81352)

<a id="sym-81581"></a>

## UE::NearestNeighborModel::FVertexMapSelector::OnSelectionChanged

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 101 · prototype

```
void UE::NearestNeighborModel::FVertexMapSelector::OnSelectionChanged(UNearestNeighborModelSection & Section,TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81353)

<a id="sym-81582"></a>

## UE::NearestNeighborModel::FVertexMapSelector::GetSelectedItem

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 102 · prototype

```
TSharedPtr<FString> UE::NearestNeighborModel::FVertexMapSelector::GetSelectedItem(const UNearestNeighborModelSection & Section) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81354)

<a id="sym-81583"></a>

## UE::NearestNeighborModel::FVertexMapSelector::GetVertexMapString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 103 · prototype

```
FString UE::NearestNeighborModel::FVertexMapSelector::GetVertexMapString(const UNearestNeighborModelSection & Section) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81355)

<a id="sym-81584"></a>

## UE::NearestNeighborModel::FVertexMapSelector::IsValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 104 · prototype

```
bool UE::NearestNeighborModel::FVertexMapSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81356)

<a id="sym-81585"></a>

## UE::NearestNeighborModel::FVertexMapSelector::Reset

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 107 · prototype

```
void UE::NearestNeighborModel::FVertexMapSelector::Reset()
```

[Разбор связанной реализации](symbols-0082.md#sym-81357)

<a id="sym-81586"></a>

## UE::NearestNeighborModel::FVertVizSelector::FVertVizSelector

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 116 · prototype

```
UE::NearestNeighborModel::FVertVizSelector::FVertVizSelector(UNearestNeighborModelVizSettings * InSettings)
```

[Разбор связанной реализации](symbols-0082.md#sym-81358)

<a id="sym-81587"></a>

## UE::NearestNeighborModel::FVertVizSelector::Update

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 117 · prototype

```
void UE::NearestNeighborModel::FVertVizSelector::Update(int32 NumSections)
```

[Разбор связанной реализации](symbols-0082.md#sym-81359)

<a id="sym-81588"></a>

## UE::NearestNeighborModel::FVertVizSelector::GetOptions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 118 · prototype

```
TArray<TSharedPtr<FString>> * UE::NearestNeighborModel::FVertVizSelector::GetOptions()
```

[Разбор связанной реализации](symbols-0082.md#sym-81360)

<a id="sym-81589"></a>

## UE::NearestNeighborModel::FVertVizSelector::OnSelectionChanged

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 119 · prototype

```
void UE::NearestNeighborModel::FVertVizSelector::OnSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81361)

<a id="sym-81590"></a>

## UE::NearestNeighborModel::FVertVizSelector::GetSelectedItem

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 120 · prototype

```
TSharedPtr<FString> UE::NearestNeighborModel::FVertVizSelector::GetSelectedItem() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81362)

<a id="sym-81591"></a>

## UE::NearestNeighborModel::FVertVizSelector::GetSectionIndex

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 121 · prototype

```
int32 UE::NearestNeighborModel::FVertVizSelector::GetSectionIndex(TSharedPtr<FString> Item) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81363)

<a id="sym-81592"></a>

## UE::NearestNeighborModel::FVertVizSelector::SelectSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModel.h, строка 122 · prototype

```
void UE::NearestNeighborModel::FVertVizSelector::SelectSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0082.md#sym-81364)

<a id="sym-81593"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::FNearestNeighborEditorModelActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModelActor.h, строка 21 · prototype

```
UE::NearestNeighborModel::FNearestNeighborEditorModelActor::FNearestNeighborEditorModelActor(const FConstructSettings & Settings)
```

[Разбор связанной реализации](symbols-0082.md#sym-81365)

<a id="sym-81594"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::~FNearestNeighborEditorModelActor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModelActor.h, строка 22 · prototype

```
UE::NearestNeighborModel::FNearestNeighborEditorModelActor::~FNearestNeighborEditorModelActor()
```

[Разбор связанной реализации](symbols-0082.md#sym-81366)

<a id="sym-81595"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetGeometryCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModelActor.h, строка 24 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetGeometryCache(UGeometryCache * InGeometryCache) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81367)

<a id="sym-81596"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetTrackedComponent

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModelActor.h, строка 25 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborEditorModelActor::SetTrackedComponent(const UMLDeformerComponent * InComponent,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-0082.md#sym-81368)

<a id="sym-81597"></a>

## UE::NearestNeighborModel::FNearestNeighborEditorModelActor::Tick

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborEditorModelActor.h, строка 26 · prototype

```
void UE::NearestNeighborModel::FNearestNeighborEditorModelActor::Tick() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81369)

<a id="sym-81598"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Sample

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 23 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Sample(int32 InAnimFrameIndex)
```

[Разбор связанной реализации](symbols-0082.md#sym-81370)

Комментарий исходника

```
FMLDeformerGeomCacheSampler overrides
```

<a id="sym-81599"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Customize

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 31 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::Customize(UAnimSequence * Anim,UGeometryCache * Cache=nullptr)
```

[Разбор связанной реализации](symbols-0082.md#sym-81373)

Комментарий исходника

```
This will set the SkeletalMeshComponent with custom Anim and GeometryCacheComponent with custom Cache. 
Using this fuction will stop using Anim and Cache from the EditorModel.
Using this function will break Sample(). Call CustomSample() instead.
Do NOT use this function on EditorModel Samplers.
```

<a id="sym-81600"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CustomSample

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 37 · prototype

```
UE_API bool UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CustomSample(int32 Frame)
```

[Разбор связанной реализации](symbols-0082.md#sym-81372)

Комментарий исходника

```
Sample function used with Customize
@return true if sampling is successful
```

<a id="sym-81601"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GetMeshIndexBuffer

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 44 · prototype

```
UE_API TArray<uint32> UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GetMeshIndexBuffer() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81383)

Комментарий исходника

```
Get the Mesh Index Buffer of the skeletal mesh object used by the model.

@return A flattened array of the index buffer.
```

<a id="sym-81602"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::SampleDualQuaternionDeltas

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 47 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::SampleDualQuaternionDeltas(int32 InAnimFrameIndex)
```

[Разбор связанной реализации](symbols-0082.md#sym-81374)

<a id="sym-81603"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GenerateMeshMappings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 48 · prototype

```
UE_API EOpFlag UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::GenerateMeshMappings()
```

[Разбор связанной реализации](symbols-0082.md#sym-81381)

<a id="sym-81604"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CheckMeshMappingsEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 49 · prototype

```
UE_API EOpFlag UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CheckMeshMappingsEmpty() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81382)

<a id="sym-81605"></a>

## UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CalcDualQuaternionDelta

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborGeomCacheSampler.h, строка 50 · prototype

```
UE_API FVector3f UE::NearestNeighborModel::FNearestNeighborGeomCacheSampler::CalcDualQuaternionDelta(int32 VertexIndex,const FVector3f & WorldDelta,const FSkeletalMeshLODRenderData & SkelMeshLODData,const FSkinWeightVertexBuffer & SkinWeightBuffer) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81380)

<a id="sym-81606"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::MakeInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 23 · prototype

```
UE_API TSharedRef<IDetailCustomization> UE::NearestNeighborModel::FNearestNeighborModelDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81411)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-81607"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 26 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81453)

Комментарий исходника

```
ILayoutDetails overrides.
```

<a id="sym-81608"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CreateCategories

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 27 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CreateCategories()
```

[Разбор связанной реализации](symbols-0082.md#sym-81413)

<a id="sym-81609"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 31 · prototype

```
UE_API bool UE::NearestNeighborModel::FNearestNeighborModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0082.md#sym-81412)

Комментарий исходника

```
FMLDeformerModelDetails overrides.
```

<a id="sym-81610"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 35 · prototype

```
UE_API UNearestNeighborModel * UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81414)

<a id="sym-81611"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastEditorModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 36 · prototype

```
UE_API FNearestNeighborEditorModel * UE::NearestNeighborModel::FNearestNeighborModelDetails::GetCastEditorModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81415)

<a id="sym-81612"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeTrainingSettingsCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 38 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeTrainingSettingsCategory() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81425)

<a id="sym-81613"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeNearestNeighborSettingsCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 39 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeNearestNeighborSettingsCategory() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81426)

<a id="sym-81614"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeSectionsCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 40 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeSectionsCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81436)

<a id="sym-81615"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeMorphTargetCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 41 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeMorphTargetCategory(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81437)

<a id="sym-81616"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 42 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeStatusCategory() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81427)

<a id="sym-81617"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 43 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::CustomizeFileCacheCategory(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81438)

<a id="sym-81618"></a>

## UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelDetails.h, строка 45 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelDetails::GenerateSectionElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81454)

<a id="sym-81619"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::FNearestNeighborModelEditorStyle

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelStyle.h, строка 15 · prototype

```
UE_API UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::FNearestNeighborModelEditorStyle()
```

[Разбор связанной реализации](symbols-0082.md#sym-81489)

<a id="sym-81620"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::~FNearestNeighborModelEditorStyle

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelStyle.h, строка 16 · prototype

```
UE_API UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::~FNearestNeighborModelEditorStyle()
```

[Разбор связанной реализации](symbols-0082.md#sym-81490)

<a id="sym-81621"></a>

## UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::Get

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelStyle.h, строка 18 · prototype

```
UE_API FNearestNeighborModelEditorStyle & UE::NearestNeighborModel::FNearestNeighborModelEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0082.md#sym-81491)

<a id="sym-81622"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::MakeInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelVizSettingsDetails.h, строка 17 · prototype

```
UE_API TSharedRef<IDetailCustomization> UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81492)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-81623"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddAdditionalSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelVizSettingsDetails.h, строка 18 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddAdditionalSettings()
```

[Разбор связанной реализации](symbols-0082.md#sym-81493)

<a id="sym-81624"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddTrainingMeshAdditionalSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelVizSettingsDetails.h, строка 21 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddTrainingMeshAdditionalSettings()
```

[Разбор связанной реализации](symbols-0082.md#sym-81494)

<a id="sym-81625"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddLiveAdditionalSettings

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelVizSettingsDetails.h, строка 22 · prototype

```
UE_API void UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::AddLiveAdditionalSettings()
```

[Разбор связанной реализации](symbols-0082.md#sym-81496)

<a id="sym-81626"></a>

## UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::GetCastEditorModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborModelVizSettingsDetails.h, строка 23 · prototype

```
UE_API FNearestNeighborEditorModel * UE::NearestNeighborModel::FNearestNeighborModelVizSettingsDetails::GetCastEditorModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81497)

<a id="sym-81627"></a>

## UNearestNeighborTrainingModel::~UNearestNeighborTrainingModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 31 · prototype

```
UE_API UNearestNeighborTrainingModel::~UNearestNeighborTrainingModel()
```

[Разбор связанной реализации](symbols-0082.md#sym-81498)

<a id="sym-81628"></a>

## UNearestNeighborTrainingModel::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 32 · prototype

```
UE_API void UNearestNeighborTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0082.md#sym-81499)

<a id="sym-81629"></a>

## UNearestNeighborTrainingModel::Train

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 35 · prototype

```
UE_API int32 UNearestNeighborTrainingModel::Train() const
```

Явное объявление · строки 35–35

```
35 Объявляет событие UNearestNeighborTrainingModel::Train для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-81630"></a>

## UNearestNeighborTrainingModel::UpdateNearestNeighborData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 38 · prototype

```
UE_API int32 UNearestNeighborTrainingModel::UpdateNearestNeighborData()
```

Явное объявление · строки 38–38

```
38 Объявляет событие UNearestNeighborTrainingModel::UpdateNearestNeighborData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-81631"></a>

## UNearestNeighborTrainingModel::KmeansClusterPoses

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 41 · prototype

```
UE_API int32 UNearestNeighborTrainingModel::KmeansClusterPoses(const UNearestNeighborKMeansData * KMeansData)
```

Явное объявление · строки 41–41

```
41 Объявляет событие UNearestNeighborTrainingModel::KmeansClusterPoses для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-81632"></a>

## UNearestNeighborTrainingModel::GetNeighborStats

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 44 · prototype

```
UE_API bool UNearestNeighborTrainingModel::GetNeighborStats(const UNearestNeighborStatsData * StatsData)
```

Явное объявление · строки 44–44

```
44 Объявляет событие UNearestNeighborTrainingModel::GetNeighborStats для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-81633"></a>

## UNearestNeighborTrainingModel::GetNumFramesAnimSequence

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 55 · prototype

```
UE_API int32 UNearestNeighborTrainingModel::GetNumFramesAnimSequence(const UAnimSequence * Anim) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81501)

<a id="sym-81634"></a>

## UNearestNeighborTrainingModel::GetNumFramesGeometryCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 58 · prototype

```
UE_API int32 UNearestNeighborTrainingModel::GetNumFramesGeometryCache(const UGeometryCache * GeometryCache) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81502)

<a id="sym-81635"></a>

## UNearestNeighborTrainingModel::GetModelSkeleton

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 61 · prototype

```
UE_API const USkeleton * UNearestNeighborTrainingModel::GetModelSkeleton(const UMLDeformerModel * Model) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81503)

<a id="sym-81636"></a>

## UNearestNeighborTrainingModel::GetNearestNeighborModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 64 · prototype

```
UE_API UNearestNeighborModel * UNearestNeighborTrainingModel::GetNearestNeighborModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81500)

<a id="sym-81637"></a>

## UNearestNeighborTrainingModel::SetCustomSamplerData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 67 · prototype

```
UE_API bool UNearestNeighborTrainingModel::SetCustomSamplerData(UAnimSequence * Anim,UGeometryCache * Cache=nullptr)
```

[Разбор связанной реализации](symbols-0082.md#sym-81504)

<a id="sym-81638"></a>

## UNearestNeighborTrainingModel::CustomSample

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 70 · prototype

```
UE_API bool UNearestNeighborTrainingModel::CustomSample(int32 Frame)
```

[Разбор связанной реализации](symbols-0082.md#sym-81505)

<a id="sym-81639"></a>

## UNearestNeighborTrainingModel::SetCustomSamplerDataFromSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 73 · prototype

```
UE_API bool UNearestNeighborTrainingModel::SetCustomSamplerDataFromSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0082.md#sym-81506)

<a id="sym-81640"></a>

## UNearestNeighborTrainingModel::GetUnskinnedVertexPositions

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 76 · prototype

```
UE_API TArray<float> UNearestNeighborTrainingModel::GetUnskinnedVertexPositions()
```

[Разбор связанной реализации](symbols-0082.md#sym-81508)

<a id="sym-81641"></a>

## UNearestNeighborTrainingModel::GetMeshIndexBuffer

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 79 · prototype

```
UE_API TArray<int32> UNearestNeighborTrainingModel::GetMeshIndexBuffer()
```

[Разбор связанной реализации](symbols-0082.md#sym-81509)

<a id="sym-81642"></a>

## UNearestNeighborTrainingModel::CreateModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 82 · prototype

```
UE_API UNearestNeighborModelInstance * UNearestNeighborTrainingModel::CreateModelInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81510)

<a id="sym-81643"></a>

## UNearestNeighborTrainingModel::DestroyModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 85 · prototype

```
UE_API void UNearestNeighborTrainingModel::DestroyModelInstance(UNearestNeighborModelInstance * ModelInstance)
```

[Разбор связанной реализации](symbols-0082.md#sym-81511)

<a id="sym-81644"></a>

## UNearestNeighborTrainingModel::SetNewCustomSampler

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 87 · prototype

```
UE_API void UNearestNeighborTrainingModel::SetNewCustomSampler()
```

[Разбор связанной реализации](symbols-0082.md#sym-81512)

<a id="sym-81645"></a>

## UNearestNeighborTrainingModel::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 88 · prototype

```
UE_API UNearestNeighborModel * UNearestNeighborTrainingModel::GetCastModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81513)

<a id="sym-81646"></a>

## UNearestNeighborTrainingModel::GetCastEditorModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/Public/NearestNeighborTrainingModel.h, строка 89 · prototype

```
UE_API UE::NearestNeighborModel::FNearestNeighborEditorModel * UNearestNeighborTrainingModel::GetCastEditorModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81514)

<a id="sym-81647"></a>

## UNeuralMorphInputInfo::Reset

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 10 · function

```
void UNeuralMorphInputInfo::Reset()
```

AST · строки 10–15

```
12 Вызывает Super::Reset()
13 Вызывает BoneGroups.Empty()
14 Вызывает CurveGroups.Empty()
```

<a id="sym-81648"></a>

## UNeuralMorphInputInfo::GetBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 17 · function

```
TArray<FNeuralMorphBoneGroup> & UNeuralMorphInputInfo::GetBoneGroups()
```

Границы Ctags · строки 17–20

```
19 Возвращает BoneGroups
```

<a id="sym-81649"></a>

## UNeuralMorphInputInfo::GetBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 22 · function

```
const TArray<FNeuralMorphBoneGroup> & UNeuralMorphInputInfo::GetBoneGroups() const
```

Границы Ctags · строки 22–25

```
24 Возвращает BoneGroups
```

<a id="sym-81650"></a>

## UNeuralMorphInputInfo::GetCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 27 · function

```
TArray<FNeuralMorphCurveGroup> & UNeuralMorphInputInfo::GetCurveGroups()
```

Границы Ctags · строки 27–30

```
29 Возвращает CurveGroups
```

<a id="sym-81651"></a>

## UNeuralMorphInputInfo::GetCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 32 · function

```
const TArray<FNeuralMorphCurveGroup> & UNeuralMorphInputInfo::GetCurveGroups() const
```

Границы Ctags · строки 32–35

```
34 Возвращает CurveGroups
```

<a id="sym-81652"></a>

## UNeuralMorphInputInfo::CalcMaxNumGroupItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 37 · function

```
int32 UNeuralMorphInputInfo::CalcMaxNumGroupItems() const
```

AST · строки 37–56

```
39 Объявляет — int32 MaxGroupSize = 0;
41 Объявляет — const int32 NumBoneGroups = BoneGroups.Num();
42 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumBoneGroups; ++GroupIndex)
44   Объявляет — const int32 NumItemsInGroup = BoneGroups[GroupIndex].BoneNames.Num();
45   Записывает в MaxGroupSize значение FMath::Max<int32>(MaxGroupSize, NumItemsInGroup)
48 Объявляет — const int32 NumCurveGroups = CurveGroups.Num();
49 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumCurveGroups; ++GroupIndex)
51   Объявляет — const int32 NumItemsInGroup = CurveGroups[GroupIndex].CurveNames.Num();
52   Записывает в MaxGroupSize значение FMath::Max<int32>(MaxGroupSize, NumItemsInGroup)
55 Возвращает MaxGroupSize
```

<a id="sym-81653"></a>

## UNeuralMorphInputInfo::GenerateBoneGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 58 · function

```
void UNeuralMorphInputInfo::GenerateBoneGroupIndices(TArray<int32> & OutBoneGroupIndices)
```

AST · строки 58–98

```
60 Объявляет — const int32 MaxGroupSize = CalcMaxNumGroupItems();
63 Объявляет — const int32 NumBoneGroups = BoneGroups.Num();
64 Если (OutBoneGroupIndices.Num() != NumBoneGroups * MaxGroupSize)
66   Вызывает OutBoneGroupIndices.Reset()
67   Вызывает OutBoneGroupIndices.AddDefaulted(NumBoneGroups * MaxGroupSize)
76 Цикл — for (int32 BoneGroupIndex = 0; BoneGroupIndex < NumBoneGroups; ++BoneGroupIndex)
78   Объявляет — int32 LastValidIndex = INDEX_NONE;
79   Объявляет — const int32 NumItemsInGroup = BoneGroups[BoneGroupIndex].BoneNames.Num();
80   Цикл — for (int32 Index = 0; Index < MaxGroupSize; Index++)
82     Если (Index < NumItemsInGroup)
84       Объявляет — const FName BoneName = BoneGroups[BoneGroupIndex].BoneNames[Index].BoneName;
85       Объявляет — const int32 BoneInputIndex = BoneName.IsValid() ? BoneNames.Find(BoneName) : INDEX_NONE;
86       Если (BoneInputIndex != INDEX_NONE)
88         Записывает в LastValidIndex значение BoneInputIndex
90       Записывает в OutBoneGroupIndices[BoneGroupIndex * MaxGroupSize + Index] значение BoneInputIndex
92     Иначе
94       Записывает в OutBoneGroupIndices[BoneGroupIndex * MaxGroupSize + Index] значение LastValidIndex
```

<a id="sym-81654"></a>

## UNeuralMorphInputInfo::GenerateCurveGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 100 · function

```
void UNeuralMorphInputInfo::GenerateCurveGroupIndices(TArray<int32> & OutCurveGroupIndices)
```

AST · строки 100–140

```
102 Объявляет — const int32 MaxGroupSize = CalcMaxNumGroupItems();
105 Объявляет — const int32 NumCurveGroups = CurveGroups.Num();
106 Если (OutCurveGroupIndices.Num() != NumCurveGroups * MaxGroupSize)
108   Вызывает OutCurveGroupIndices.Reset()
109   Вызывает OutCurveGroupIndices.AddDefaulted(NumCurveGroups * MaxGroupSize)
118 Цикл — for (int32 CurveGroupIndex = 0; CurveGroupIndex < NumCurveGroups; ++CurveGroupIndex)
120   Объявляет — int32 LastValidIndex = INDEX_NONE;
121   Объявляет — const int32 NumItemsInGroup = CurveGroups[CurveGroupIndex].CurveNames.Num();
122   Цикл — for (int32 Index = 0; Index < MaxGroupSize; Index++)
124     Если (Index < NumItemsInGroup)
126       Объявляет — const FName CurveName = CurveGroups[CurveGroupIndex].CurveNames[Index].CurveName;
127       Объявляет — int32 CurveInputIndex = CurveName.IsValid() ? CurveNames.Find(CurveName) : INDEX_NONE;
128       Если (CurveInputIndex != INDEX_NONE)
130         Записывает в LastValidIndex значение CurveInputIndex
132       Записывает в OutCurveGroupIndices[CurveGroupIndex * MaxGroupSize + Index] значение CurveInputIndex
134     Иначе
136       Записывает в OutCurveGroupIndices[CurveGroupIndex * MaxGroupSize + Index] значение LastValidIndex
```

<a id="sym-81655"></a>

## UNeuralMorphInputInfo::HasInvalidGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 142 · function

```
bool UNeuralMorphInputInfo::HasInvalidGroups() const
```

AST · строки 142–195

```
145 Перебор — for (const FNeuralMorphBoneGroup& BoneGroup : BoneGroups)
147   Если (BoneGroup.BoneNames.Num() <= 1)
149     Возвращает true
153   Объявляет — const int32 NumCurves = BoneGroup.BoneNames.Num();
154   Цикл — for (int32 Index = 0; Index < NumCurves; ++Index)
156     Объявляет — const FName Name = BoneGroup.BoneNames[Index].BoneName;
157     Если (!Name.IsValid() || Name.IsNone())
159       Возвращает true
162     Если (!BoneNames.Contains(Name))
164       Возвращает true
170 Перебор — for (const FNeuralMorphCurveGroup& CurveGroup : CurveGroups)
172   Если (CurveGroup.CurveNames.Num() <= 1)
174     Возвращает true
178   Объявляет — const int32 NumCurves = CurveGroup.CurveNames.Num();
179   Цикл — for (int32 Index = 0; Index < NumCurves; ++Index)
181     Объявляет — const FName Name = CurveGroup.CurveNames[Index].CurveName;
182     Если (!Name.IsValid() || Name.IsNone())
184       Возвращает true
187     Если (!CurveNames.Contains(Name))
189       Возвращает true
194 Возвращает false
```

<a id="sym-81656"></a>

## UNeuralMorphInputInfo::GetSkinningMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 197 · function

```
EMLDeformerSkinningMode UNeuralMorphInputInfo::GetSkinningMode() const
```

AST · строки 197–200

```
199 Возвращает SkinningMode
```

<a id="sym-81657"></a>

## UNeuralMorphInputInfo::SetSkinningMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphInputInfo.cpp, строка 202 · function

```
void UNeuralMorphInputInfo::SetSkinningMode(EMLDeformerSkinningMode Mode)
```

Выполняет присваивание SkinningMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в SkinningMode значение Mode
```

<a id="sym-81658"></a>

## IMPLEMENT_MODULE

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 26 · function

```
IMPLEMENT_MODULE(UE::NeuralMorphModel::FNeuralMorphModelModule,NeuralMorphModel)
```

Границы Ctags · строки 26–42

```
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Вызывает SetVizSettings(ObjectInitializer.CreateEditorOnlyDefaultSubobject<UNeuralMorphModelVizSettings>(this, TEXT("VizSettings")))
```

<a id="sym-81659"></a>

## UNeuralMorphModel::CreateModelInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 44 · function

```
UMLDeformerModelInstance * UNeuralMorphModel::CreateModelInstance(UMLDeformerComponent * Component)
```

AST · строки 44–47

```
46 Возвращает NewObject<UNeuralMorphModelInstance>(Component)
```

<a id="sym-81660"></a>

## UNeuralMorphModel::CreateInputInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 49 · function

```
UMLDeformerInputInfo * UNeuralMorphModel::CreateInputInfo()
```

AST · строки 49–52

```
51 Возвращает NewObject<UNeuralMorphInputInfo>(this, NAME_None, RF_Transactional)
```

<a id="sym-81661"></a>

## __anon700ee4b40111::FindVirtualParentIndex

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 56 · function

```
int32 __anon700ee4b40111::FindVirtualParentIndex(const FReferenceSkeleton & RefSkel,int32 BoneIndex,const TArray<FName> & IncludedBoneNames)
```

AST · строки 56–77

```
58 Объявляет — int32 CurBoneIndex = BoneIndex;
59 Цикл с условием — while (CurBoneIndex != INDEX_NONE)
61   Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(CurBoneIndex);
62   Если (ParentIndex == INDEX_NONE)
64     Выходит из ближайшего цикла или switch — break;
67   Объявляет — const FName ParentName = RefSkel.GetBoneName(ParentIndex);
68   Если (IncludedBoneNames.Contains(ParentName))
70     Возвращает ParentIndex
73   Записывает в CurBoneIndex значение ParentIndex
76 Возвращает BoneIndex
```

<a id="sym-81662"></a>

## __anon700ee4b40111::ModifyMaskInfosForBackwardCompatibility

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 79 · function

```
void __anon700ee4b40111::ModifyMaskInfosForBackwardCompatibility(const FReferenceSkeleton & RefSkel,const TArray<FBoneReference> & BoneIncludeList,TMap<FName,FMLDeformerMaskInfo> & MaskInfos)
```

AST · строки 79–142

```
82 Если (MaskInfos.IsEmpty())
84   Завершает вызов без значения
88 Объявляет — TArray<FName> InputBoneNames;
89 Перебор — for (const FBoneReference& BoneReference : BoneIncludeList)
91   Вызывает InputBoneNames.Add(BoneReference.BoneName)
98 Объявляет — TArray<int32> VirtualParentTable;
99 Вызывает VirtualParentTable.SetNumUninitialized(RefSkel.GetNum())
100 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkel.GetNum(); ++BoneIndex)
102   Записывает в VirtualParentTable[BoneIndex] значение FindVirtualParentIndex(RefSkel, BoneIndex, InputBoneNames)
106 Объявляет — TArray<FName> RequiredBones;
107 Перебор — for (auto& MaskInfoEntry : MaskInfos)
109   Объявляет — FMLDeformerMaskInfo& MaskInfo = MaskInfoEntry.Value;
110   Вызывает RequiredBones.Reset()
111   Перебор — for (const FName MaskBoneName : MaskInfo.BoneNames)
113     Объявляет — const int32 MaskBoneIndex = RefSkel.FindBoneIndex(MaskBoneName);
114     Если (MaskBoneIndex == INDEX_NONE)
116       Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Mask contains a bone named '%ls' that isn't inside the skeleton.", *MaskBoneName.ToString())
117       Переходит к следующей итерации — continue;
122     Если (MaskBoneIndex != INDEX_NONE)
124       Цикл — for (int32 Index = 0; Index < VirtualParentTable.Num(); ++Index)
126         Объявляет — const int32 VirtualParent = VirtualParentTable[Index];
127         Объявляет — const FName CurBoneName = RefSkel.GetBoneName(Index);
128         Если (VirtualParent == MaskBoneIndex && !MaskInfo.BoneNames.Contains(CurBoneName))
130           Вызывает RequiredBones.AddUnique(CurBoneName)
137   Перебор — for (const FName BoneName : RequiredBones)
139     Вызывает MaskInfo.BoneNames.AddUnique(BoneName)
```

<a id="sym-81663"></a>

## __anon700ee4b40111::ConvertMaskInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 145 · function

```
FMLDeformerMaskInfo __anon700ee4b40111::ConvertMaskInfo(const FNeuralMorphMaskInfo & NeuralMaskInfo)
```

AST · строки 145–152

```
147 Объявляет — FMLDeformerMaskInfo Result;
148 Записывает в Result.BoneNames значение NeuralMaskInfo.BoneNames
149 Записывает в Result.MaskMode значение NeuralMaskInfo.MaskMode
150 Записывает в Result.VertexAttributeName значение NeuralMaskInfo.VertexAttributeName
151 Возвращает Result
```

<a id="sym-81664"></a>

## UNeuralMorphModel::Serialize

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 156 · function

```
void UNeuralMorphModel::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 156–228

```
158 Объявляет — TMap<FName, FMLDeformerMaskInfo> BoneMaskInfoMapBackup;
159 Объявляет — TMap<FName, FMLDeformerMaskInfo> BoneGroupMaskInfoMapBackup;
160 Объявляет — bool bProcessedDataOnCook = false;
161 Операция — ON_SCOPE_EXIT { if (bProcessedDataOnCook && GetRecoverStrippedDataAfterCook()) { BoneMaskInfoMap = MoveTemp(BoneMaskInfoMapBackup); BoneGroupMaskInfoMap = MoveTemp(BoneGroupMaskInfoMapBackup); } }
170 Если (Archive.IsSaving() && Archive.IsCooking())
173   Если (NeuralMorphNetwork == nullptr)
175     Вызывает UE_LOGF(LogNeuralMorphModel, Display, "Neural Morph Model in MLD asset '%ls' still needs to be trained.", *GetDeformerAsset()->GetName())
179   Записывает в BoneMaskInfoMapBackup значение MoveTemp(BoneMaskInfoMap)
180   Записывает в BoneGroupMaskInfoMapBackup значение MoveTemp(BoneGroupMaskInfoMap)
181   Вызывает BoneMaskInfoMap.Empty()
182   Вызывает BoneGroupMaskInfoMap.Empty()
183   Записывает в bProcessedDataOnCook значение true
186 Вызывает Super::Serialize(Archive)
187 Вызывает Archive.UsingCustomVersion(UE::MLDeformer::FMLDeformerObjectVersion::GUID)
189 Если (Archive.IsSaving())
191   Вызывает UpdateMissingGroupNames()
195 Объявляет — UMLDeformerInputInfo* CurInputInfo = GetInputInfo();
196 Если (CurInputInfo)
198   Если (!CurInputInfo->IsA<UNeuralMorphInputInfo>())
200     Объявляет — UNeuralMorphInputInfo* NeuralMorphInputInfo = Cast<UNeuralMorphInputInfo>(CreateInputInfo());
201     Вызывает NeuralMorphInputInfo->CopyMembersFrom(CurInputInfo)
202     Вызывает SetInputInfo(NeuralMorphInputInfo)
206 Ветка препроцессора — #if WITH_EDITORONLY_DATA
209   Если (Archive.IsLoading() && Archive.CustomVer(UE::MLDeformer::FMLDeformerObjectVersion::GUID) < UE::MLDeformer::FMLDeformerObjectVersion::MaskInfoMovedToFramework)
212     Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
213     Перебор — for (const auto& MaskItemPair : BoneMaskInfos_DEPRECATED)
215       Вызывает BoneMaskInfoMap.Add(MaskItemPair.Key, ConvertMaskInfo(MaskItemPair.Value))
218     Перебор — for (const auto& MaskItemPair : BoneGroupMaskInfos_DEPRECATED)
220       Вызывает BoneGroupMaskInfoMap.Add(MaskItemPair.Key, ConvertMaskInfo(MaskItemPair.Value))
223     Вызывает BoneMaskInfos_DEPRECATED.Empty()
224     Вызывает BoneGroupMaskInfos_DEPRECATED.Empty()
225     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-81665"></a>

## UNeuralMorphModel::UpdateMissingGroupNames

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 230 · function

```
void UNeuralMorphModel::UpdateMissingGroupNames()
```

AST · строки 230–251

```
233 Цикл — for (int32 Index = 0; Index < BoneGroups.Num(); ++Index)
235   Объявляет — FNeuralMorphBoneGroup& BoneGroup = BoneGroups[Index];
236   Если (!BoneGroup.GroupName.IsValid() || BoneGroup.GroupName.IsNone())
238     Записывает в BoneGroup.GroupName значение FName(FString::Format(TEXT("Bone Group #{0}"), {Index}))
243 Цикл — for (int32 Index = 0; Index < CurveGroups.Num(); ++Index)
245   Объявляет — FNeuralMorphCurveGroup& CurveGroup = CurveGroups[Index];
246   Если (!CurveGroup.GroupName.IsValid() || CurveGroup.GroupName.IsNone())
248     Записывает в CurveGroup.GroupName значение FName(FString::Format(TEXT("Curve Group #{0}"), {Index}))
```

<a id="sym-81666"></a>

## UNeuralMorphModel::PostLoad

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 253 · function

```
void UNeuralMorphModel::PostLoad()
```

AST · строки 253–276

```
255 Вызывает Super::PostLoad()
257 Ветка препроцессора — #if WITH_EDITORONLY_DATA
261   Объявляет — const int32 Version = GetLinkerCustomVersion(UE::MLDeformer::FMLDeformerObjectVersion::GUID);
262   Если (Version < UE::MLDeformer::FMLDeformerObjectVersion::LODSupportAdded)
264     Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMesh();
265     Если (SkelMesh)
267       Объявляет — const FReferenceSkeleton& RefSkeleton = SkelMesh->GetRefSkeleton();
268       Вызывает ModifyMaskInfosForBackwardCompatibility(RefSkeleton, GetBoneIncludeList(), BoneMaskInfoMap)
269       Вызывает ModifyMaskInfosForBackwardCompatibility(RefSkeleton, GetBoneIncludeList(), BoneGroupMaskInfoMap)
274 Вызывает UpdateMissingGroupNames()
275 Вызывает check(SupportsGlobalModeOnly() ? Mode == ENeuralMorphMode::Global : true)
```

<a id="sym-81667"></a>

## UNeuralMorphModel::SetNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 278 · function

```
void UNeuralMorphModel::SetNeuralMorphNetwork(UNeuralMorphNetwork * Net)
```

AST · строки 278–282

```
280 Записывает в NeuralMorphNetwork значение Net
281 Вызывает GetReinitModelInstanceDelegate().Broadcast()
```

<a id="sym-81668"></a>

## UNeuralMorphModel::GetNumFloatsPerCurve

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 284 · function

```
int32 UNeuralMorphModel::GetNumFloatsPerCurve() const
```

AST · строки 284–287

```
286 Возвращает (Mode == ENeuralMorphMode::Local) ? 6 : 1
```

<a id="sym-81669"></a>

## UNeuralMorphModel::IsTrained

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 289 · function

```
bool UNeuralMorphModel::IsTrained() const
```

AST · строки 289–292

```
291 Возвращает (NeuralMorphNetwork && NeuralMorphNetwork->GetMainModel() != nullptr)
```

<a id="sym-81670"></a>

## UNeuralMorphModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModel.cpp, строка 294 · function

```
void UNeuralMorphModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 294–319

```
296 Вызывает Super::GetAssetRegistryTags(Context)
298 Объявляет — const UNeuralMorphInputInfo* NeuralInputInfo = Cast<UNeuralMorphInputInfo>(GetInputInfo());
299 Если (NeuralInputInfo)
301   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.Trained.NumBoneGroups", FString::FromInt(NeuralInputInfo->GetBoneGroups().Num()), FAssetRegistryTag::TT_Numerical))
302   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.Trained.NumCurveGroups", FString::FromInt(NeuralInputInfo->GetCurveGroups().Num()), FAssetRegistryTag::TT_Numerical))
305 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.Mode", Mode == ENeuralMorphMode::Local ? TEXT("Local") : TEXT("Global"), FAssetRegistryTag::TT_Alphabetical))
306 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.NumMorphsPerBone", FString::FromInt(LocalNumMorphTargetsPerBone), FAssetRegistryTag::TT_Numerical))
307 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.NumMorphTargets", FString::FromInt(GlobalNumMorphTargets), FAssetRegistryTag::TT_Numerical))
308 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.NumIterations", FString::FromInt(NumIterations), FAssetRegistryTag::TT_Numerical))
309 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.LocalNumHiddenLayers", FString::FromInt(LocalNumHiddenLayers), FAssetRegistryTag::TT_Numerical))
310 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.LocalNumNeuronsPerLayer", FString::FromInt(LocalNumNeuronsPerLayer), FAssetRegistryTag::TT_Numerical))
311 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.GlobalNumHiddenLayers", FString::FromInt(GlobalNumHiddenLayers), FAssetRegistryTag::TT_Numerical))
312 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.GlobalNumNeuronsPerLayer", FString::FromInt(GlobalNumNeuronsPerLayer), FAssetRegistryTag::TT_Numerical))
313 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.BatchSize", FString::FromInt(BatchSize), FAssetRegistryTag::TT_Numerical))
314 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.LearningRate", FString::Printf(TEXT("%f"), LearningRate), FAssetRegistryTag::TT_Numerical))
315 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.RegularizationFactor", FString::Printf(TEXT("%f"), RegularizationFactor), FAssetRegistryTag::TT_Numerical))
316 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.SmoothLossBeta", FString::Printf(TEXT("%f"), SmoothLossBeta), FAssetRegistryTag::TT_Numerical))
317 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.EnableBoneMasks", bEnableBoneMasks ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
318 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NeuralMorphModel.UseDualQuaternions", SkinningMode == EMLDeformerSkinningMode::DualQuaternion ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-81671"></a>

## UNeuralMorphModelInstance::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModelInstance.cpp, строка 16 · function

```
void UNeuralMorphModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

AST · строки 16–32

```
18 Вызывает Super::Init(SkelMeshComponent)
20 Объявляет — UNeuralMorphModel* MorphModel = Cast<UNeuralMorphModel>(Model);
21 Объявляет — UNeuralMorphNetwork* MorphNetwork = MorphModel->GetNeuralMorphNetwork();
22 Записывает в NetworkInstance значение MorphNetwork ? MorphNetwork->CreateInstance() : nullptr
24 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(Model->GetInputInfo());
25 Если (InputInfo == nullptr)
27   Завершает вызов без значения
30 Вызывает InputInfo->GenerateBoneGroupIndices(BoneGroupIndices)
31 Вызывает InputInfo->GenerateCurveGroupIndices(CurveGroupIndices)
```

<a id="sym-81672"></a>

## UNeuralMorphModelInstance::FillNetworkInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModelInstance.cpp, строка 34 · function

```
void UNeuralMorphModelInstance::FillNetworkInputs()
```

AST · строки 34–119

```
36 Вызывает check(NetworkInstance)
37 Объявляет — UNeuralMorphNetwork* MorphNetwork = Cast<UNeuralMorphNetwork>(NetworkInstance->GetOuter());
40 Объявляет — float* MainInputs = NetworkInstance->GetInputs().GetData();
41 Объявляет — const int32 NumMainNeuralNetworkInputs = MorphNetwork->GetNumMainInputs();
42 Вызывает Super::SetBoneTransforms(MainInputs, NumMainNeuralNetworkInputs, 0)
45 Объявляет — const int32 CurveWriteOffset = Model->GetInputInfo()->GetNumBones() * Model->GetNumFloatsPerBone();
46 Вызывает SetCurveValues(MainInputs, NumMainNeuralNetworkInputs, CurveWriteOffset)
49 Объявляет — const float* Means = MorphNetwork->GetInputMeans().GetData();
50 Объявляет — const float* Stds = MorphNetwork->GetInputStds().GetData();
51 Объявляет — const int32 NumInputs = MorphNetwork->GetInputMeans().Num();
52 Цикл — for (int32 Index = 0; Index < NumInputs; ++Index)
54   Записывает в MainInputs[Index] значение (MainInputs[Index] - Means[Index]) / Stds[Index]
60 Если (MorphNetwork->GetGroupModel())
62   Объявляет — const int32 NumFloatsPerBone = Model->GetNumFloatsPerBone();
65   Объявляет — int32 Offset = 0;
66   Объявляет — float* GroupNetworkInputs = NetworkInstance->GetGroupInputs().GetData();
67   Объявляет — const int32 NumBoneGroups = BoneGroupIndices.Num();
68   Цикл — for (int32 Index = 0; Index < BoneGroupIndices.Num(); ++Index)
70     Объявляет — const int32 BoneIndex = BoneGroupIndices[Index];
71     Если (BoneIndex != INDEX_NONE)
73       Объявляет — const int32 BoneOffset = BoneIndex * NumFloatsPerBone;
74       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[BoneOffset]
75       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[BoneOffset + 1]
76       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[BoneOffset + 2]
77       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[BoneOffset + 3]
78       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[BoneOffset + 4]
79       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[BoneOffset + 5]
81     Иначе
83       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
84       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
85       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
86       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
87       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
88       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
93   Объявляет — const int32 NumFloatsPerCurve = MorphNetwork->GetNumFloatsPerCurve();
94   Объявляет — const int32 NumCurveGroups = CurveGroupIndices.Num();
95   Цикл — for (int32 Index = 0; Index < NumCurveGroups; ++Index)
97     Объявляет — const int32 CurveIndex = CurveGroupIndices[Index];
98     Если (CurveIndex != INDEX_NONE)
100       Объявляет — const int32 CurveOffset = CurveWriteOffset + (CurveIndex * NumFloatsPerCurve);
101       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[CurveOffset]
102       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[CurveOffset + 1]
103       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[CurveOffset + 2]
104       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[CurveOffset + 3]
105       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[CurveOffset + 4]
106       Записывает в GroupNetworkInputs[Offset++] значение MainInputs[CurveOffset + 5]
108     Иначе
110       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
111       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
112       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
113       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
114       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
115       Записывает в GroupNetworkInputs[Offset++] значение 0.0f
```

<a id="sym-81673"></a>

## UNeuralMorphModelInstance::SetCurveValues

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModelInstance.cpp, строка 122 · function

```
int64 UNeuralMorphModelInstance::SetCurveValues(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

AST · строки 122–165

```
124 Объявляет — UNeuralMorphModel* MorphModel = Cast<UNeuralMorphModel>(Model);
125 Объявляет — UNeuralMorphNetwork* MorphNetwork = MorphModel->GetNeuralMorphNetwork();
127 Объявляет — const UMLDeformerInputInfo* InputInfo = Model->GetInputInfo();
129 Объявляет — int64 Index = StartIndex;
130 Объявляет — const int32 AssetNumCurves = InputInfo->GetNumCurves();
131 Объявляет — const int32 NumFloatsPerCurve = MorphNetwork->GetNumFloatsPerCurve();
132 Объявляет — const int32 NumCurveFloats = AssetNumCurves * NumFloatsPerCurve;
133 Вызывает checkf((Index + NumCurveFloats) <= OutputBufferSize, TEXT("Writing curves past the end of the input buffer"))
135 Если (NumFloatsPerCurve > 1)
138   Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurveFloats; ++CurveIndex)
140     Записывает в OutputBuffer[Index++] значение 0.0f
144   Цикл — for (int32 CurveIndex = 0; CurveIndex < AssetNumCurves; ++CurveIndex)
146     Объявляет — const FName CurveName = InputInfo->GetCurveName(CurveIndex);
147     Объявляет — float CurveValue;
148     Вызывает SkeletalMeshComponent->GetCurveValue(CurveName, 0.0f, CurveValue)
149     Записывает в OutputBuffer[StartIndex + CurveIndex * NumFloatsPerCurve] значение CurveValue
152 Иначе
154   Вызывает checkSlow(NumFloatsPerCurve == 1)
155   Цикл — for (int32 CurveIndex = 0; CurveIndex < AssetNumCurves; ++CurveIndex)
157     Объявляет — const FName CurveName = InputInfo->GetCurveName(CurveIndex);
158     Объявляет — float CurveValue;
159     Вызывает SkeletalMeshComponent->GetCurveValue(CurveName, 0.0f, CurveValue)
160     Записывает в OutputBuffer[Index++] значение CurveValue
164 Возвращает Index
```

<a id="sym-81674"></a>

## UNeuralMorphModelInstance::SetupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModelInstance.cpp, строка 168 · function

```
bool UNeuralMorphModelInstance::SetupInputs()
```

AST с фрагментами · строки 168–202

```
170 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNeuralMorphModelInstance::SetupInputs)
173 Объявляет — UNeuralMorphModel* MorphModel = Cast<UNeuralMorphModel>(Model);
174 Объявляет — UNeuralMorphNetwork* MorphNetwork = MorphModel->GetNeuralMorphNetwork();
175 Если (MorphNetwork == nullptr || MorphNetwork->GetMainModel() == nullptr)
177   Возвращает false
181 Если (SkeletalMeshComponent == nullptr || SkeletalMeshComponent->GetSkeletalMeshAsset() == nullptr || !bIsCompatible)
185   Возвращает false
189 Объявляет — const int64 NumNeuralNetInputs = MorphNetwork->GetNumInputs();
190 Объявляет — const int32 NumFloatsPerBone = 6;
191 Объявляет — const int32 NumFloatsPerCurve = MorphNetwork->GetNumFloatsPerCurve();
192 Объявляет — const int64 NumDeformerAssetInputs = Model->GetInputInfo()->CalcNumNeuralNetInputs(NumFloatsPerBone, NumFloatsPerCurve);
193 Если (NumNeuralNetInputs != NumDeformerAssetInputs)
195   Возвращает false
199 Вызывает FillNetworkInputs()
201 Возвращает true
```

<a id="sym-81675"></a>

## UNeuralMorphModelInstance::Execute

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphModelInstance.cpp, строка 204 · function

```
void UNeuralMorphModelInstance::Execute(float ModelWeight)
```

AST с фрагментами · строки 204–269

```
206 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNeuralMorphModelInstance::Execute)
207 Вызывает CSV_SCOPED_TIMING_STAT(MLDeformer, NeuralMorphExecute)
209 Объявляет — UNeuralMorphModel* MorphModel = Cast<UNeuralMorphModel>(Model);
210 Объявляет — UNeuralMorphNetwork* MorphNetwork = MorphModel->GetNeuralMorphNetwork();
211 Если (MorphNetwork == nullptr)
213   Вызывает Super::Execute(ModelWeight)
214   Завершает вызов без значения
219 Объявляет — const int32 LOD = SkeletalMeshComponent->GetPredictedLODLevel();
220 Объявляет — FExternalMorphSetWeights* WeightData = FindWeightData(LOD);
221 Если (WeightData == nullptr)
223   Завершает вызов без значения
227 Если (!NetworkInstance || MorphNetwork->IsEmpty())
229   Вызывает WeightData->ZeroWeights()
230   Завершает вызов без значения
236 Объявляет — const TArrayView<const float> NetworkOutputs = NetworkInstance->GetOutputs();
237 Объявляет — const int32 NumNetworkWeights = NetworkOutputs.Num();
238 Объявляет — const int32 NumMorphWeights = WeightData->Weights.Num();
241 Если (NumMorphWeights < NumNetworkWeights + 1)
243   Вызывает WeightData->ZeroWeights()
244   Завершает вызов без значения
248 Вызывает NetworkInstance->Run()
251 Записывает в WeightData->Weights[0] значение ModelWeight
254 Цикл — for (int32 MorphIndex = 0; MorphIndex < NumNetworkWeights; ++MorphIndex)
256   Записывает в WeightData->Weights[MorphIndex + 1] значение NetworkOutputs[MorphIndex] * ModelWeight
261 Если (MorphModel->IsMorphWeightClampingEnabled())
266   Объявляет — TArrayView<float> WeightsArray(&WeightData->Weights[1], NumNetworkWeights);
267   Вызывает MorphModel->ClampMorphTargetWeights(WeightsArray)
```

<a id="sym-81676"></a>

## UNeuralMorphMLP::Empty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 24 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UNeuralMorphMLP::Empty()
```

Передаёт управление Layers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Layers.Empty()
```

<a id="sym-81677"></a>

## UNeuralMorphMLP::IsEmpty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 29 · function

```
bool UNeuralMorphMLP::IsEmpty() const
```

AST · строки 29–32

```
31 Возвращает GetNumLayers() == 0
```

<a id="sym-81678"></a>

## UNeuralMorphMLP::GetNumInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 34 · function

```
int32 UNeuralMorphMLP::GetNumInputs() const
```

AST · строки 34–37

```
36 Возвращает !Layers.IsEmpty() ? Layers[0]->NumInputs * Layers[0]->Depth : 0
```

<a id="sym-81679"></a>

## UNeuralMorphMLP::GetNumOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 39 · function

```
int32 UNeuralMorphMLP::GetNumOutputs() const
```

AST · строки 39–42

```
41 Возвращает !Layers.IsEmpty() ? Layers[Layers.Num() - 1]->NumOutputs * Layers[Layers.Num() - 1]->Depth : 0
```

<a id="sym-81680"></a>

## UNeuralMorphMLP::GetMaxNumLayerInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 44 · function

```
int32 UNeuralMorphMLP::GetMaxNumLayerInputs() const
```

AST · строки 44–52

```
46 Объявляет — int32 MaxValue = 0;
47 Перебор — for (UNeuralMorphMLPLayer* Layer : Layers)
49   Записывает в MaxValue значение FMath::Max<int32>(MaxValue, Layer->NumInputs * Layer->Depth)
51 Возвращает MaxValue
```

<a id="sym-81681"></a>

## UNeuralMorphMLP::GetMaxNumLayerOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 54 · function

```
int32 UNeuralMorphMLP::GetMaxNumLayerOutputs() const
```

AST · строки 54–62

```
56 Объявляет — int32 MaxValue = 0;
57 Перебор — for (UNeuralMorphMLPLayer* Layer : Layers)
59   Записывает в MaxValue значение FMath::Max<int32>(MaxValue, Layer->NumOutputs * Layer->Depth)
61 Возвращает MaxValue
```

<a id="sym-81682"></a>

## UNeuralMorphMLP::LoadNetworkLayer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 64 · function

```
UNeuralMorphMLPLayer * UNeuralMorphMLP::LoadNetworkLayer(FArchive & FileReader)
```

AST · строки 64–109

```
66 Объявляет — UNeuralMorphMLPLayer* Layer = NewObject<UNeuralMorphMLPLayer>(this);
68 Операция — struct FLayerHeader { int32 NumInputs; int32 NumOutputs; int32 NumWeights; int32 NumBiases; }
76 Объявляет — FLayerHeader LayerHeader;
77 Вызывает FileReader.Serialize(&LayerHeader, sizeof(FLayerHeader))
78 Если (FileReader.IsError())
80   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to load a layer header for the network!")
81   Вызывает Layer->ConditionalBeginDestroy()
82   Возвращает nullptr
85 Записывает в Layer->NumInputs значение LayerHeader.NumInputs
86 Записывает в Layer->NumOutputs значение LayerHeader.NumOutputs
87 Вызывает check(LayerHeader.NumInputs * LayerHeader.NumOutputs > 0)
88 Записывает в Layer->Depth значение LayerHeader.NumWeights / (LayerHeader.NumInputs * LayerHeader.NumOutputs)
90 Вызывает Layer->Weights.AddZeroed(LayerHeader.NumWeights)
91 Вызывает FileReader.Serialize(Layer->Weights.GetData(), LayerHeader.NumWeights * sizeof(float))
92 Если (FileReader.IsError())
94   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to load layer weights of the network!")
95   Вызывает Layer->ConditionalBeginDestroy()
96   Возвращает nullptr
99 Вызывает Layer->Biases.AddZeroed(LayerHeader.NumBiases)
100 Вызывает FileReader.Serialize(Layer->Biases.GetData(), LayerHeader.NumBiases * sizeof(float))
101 Если (FileReader.IsError())
103   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to load layer biases of the network!")
104   Вызывает Layer->ConditionalBeginDestroy()
105   Возвращает nullptr
108 Возвращает Layer
```

<a id="sym-81683"></a>

## UNeuralMorphMLP::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 112 · function

```
bool UNeuralMorphMLP::Load(FArchive & FileReader)
```

AST · строки 112–174

```
114 Вызывает Empty()
117 Объявляет — char FOURCC[4] {' ', ' ', ' ', ' '};
118 Вызывает FileReader.Serialize(FOURCC, 4)
119 Если (FileReader.IsError())
121   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to read the FOURCC!")
122   Вызывает Empty()
123   Возвращает false
126 Если (FOURCC[0] != 'N' || FOURCC[1] != 'M' || FOURCC[2] != 'L' || FOURCC[3] != 'P')
128   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "The file is not a valid valid neural morph MLP file type!")
129   Вызывает Empty()
130   Возвращает false
134 Объявляет — int32 Version = -1;
135 Вызывает FileReader.Serialize(&Version, sizeof(int32))
136 Если (FileReader.IsError())
138   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to load version")
139   Вызывает Empty()
140   Возвращает false
143 Если (Version != 1)
145   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "The Neural Morph MLP file '%ls' is of an unknown version (Version=%d)!", *FileReader.GetArchiveName(), Version)
146   Вызывает Empty()
147   Возвращает false
150 Объявляет — int32 NumLayers = -1;
151 Вызывает FileReader.Serialize(&NumLayers, sizeof(int32))
152 Если (FileReader.IsError())
154   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to load number of layers")
155   Вызывает Empty()
156   Возвращает false
160 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
162   Объявляет — UNeuralMorphMLPLayer* Layer = LoadNetworkLayer(FileReader);
163   Если (Layer == nullptr)
165     Вызывает Empty()
166     Возвращает false
168   Вызывает Layers.Add(Layer)
169   Вызывает UE_LOGF(LogNeuralMorphModel, Verbose, "MLP Layer %d --> NumWeights=%d (%dx%dx%d)   NumBiases=%d", LayerIndex, Layer->Weights.Num(), Layer->NumInputs, Layer->NumOutputs, Layer->Depth, Layer->Biases.Num())
172 Вызывает UE_LOGF(LogNeuralMorphModel, Display, "Successfully loaded neural morph MLP from file '%ls'", *FileReader.GetArchiveName())
173 Возвращает true
```

<a id="sym-81684"></a>

## UNeuralMorphMLP::GetNumLayers

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 176 · function

```
int32 UNeuralMorphMLP::GetNumLayers() const
```

Возвращает результат Layers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает Layers.Num()
```

<a id="sym-81685"></a>

## UNeuralMorphMLP::GetLayer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 181 · function

```
UNeuralMorphMLPLayer & UNeuralMorphMLP::GetLayer(int32 Index) const
```

Границы Ctags · строки 181–184

```
183 Возвращает *Layers[Index].Get()
```

<a id="sym-81686"></a>

## UE::NeuralMorphModel::Private::Serialization::Align

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 203 · function

```
void UE::NeuralMorphModel::Private::Serialization::Align(uint64 & InOutOffset,uint32 Alignment)
```

AST · строки 203–206

```
205 Записывает в InOutOffset значение ((InOutOffset + Alignment - 1) / Alignment) * Alignment
```

<a id="sym-81687"></a>

## UE::NeuralMorphModel::Private::Serialization::Size

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 210 · function

```
void UE::NeuralMorphModel::Private::Serialization::Size(uint64 & InOutOffset,const uint32 & In)
```

AST · строки 210–214

```
212 Вызывает Align(InOutOffset, sizeof(uint32))
213 Обновляет InOutOffset операцией += с sizeof(uint32)
```

<a id="sym-81688"></a>

## UE::NeuralMorphModel::Private::Serialization::Size

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 216 · function

```
void UE::NeuralMorphModel::Private::Serialization::Size(uint64 & InOutOffset,const float & In)
```

AST · строки 216–220

```
218 Вызывает Align(InOutOffset, alignof(float))
219 Обновляет InOutOffset операцией += с sizeof(float)
```

<a id="sym-81689"></a>

## UE::NeuralMorphModel::Private::Serialization::Size

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 222 · function

```
void UE::NeuralMorphModel::Private::Serialization::Size(uint64 & InOutOffset,const TConstArrayView<float> In)
```

AST · строки 222–226

```
224 Вызывает Align(InOutOffset, 64)
225 Обновляет InOutOffset операцией += с In.Num() * sizeof(float)
```

<a id="sym-81690"></a>

## UE::NeuralMorphModel::Private::Serialization::Size

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 228 · function

```
void UE::NeuralMorphModel::Private::Serialization::Size(uint64 & InOutOffset,const TConstArrayView<uint16> In)
```

AST · строки 228–232

```
230 Вызывает Align(InOutOffset, 64)
231 Обновляет InOutOffset операцией += с In.Num() * sizeof(uint16)
```

<a id="sym-81691"></a>

## UE::NeuralMorphModel::Private::Serialization::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 236 · function

```
void UE::NeuralMorphModel::Private::Serialization::Load(uint64 & InOutOffset,uint32 & Out,TConstArrayView<uint8> Data)
```

AST · строки 236–241

```
238 Вызывает Align(InOutOffset, sizeof(uint32))
239 Записывает в Out значение *((uint32*)&Data[InOutOffset])
240 Обновляет InOutOffset операцией += с sizeof(uint32)
```

<a id="sym-81692"></a>

## UE::NeuralMorphModel::Private::Serialization::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 243 · function

```
void UE::NeuralMorphModel::Private::Serialization::Load(uint64 & InOutOffset,int32 & Out,TConstArrayView<uint8> Data)
```

AST · строки 243–248

```
245 Вызывает Align(InOutOffset, sizeof(int32))
246 Записывает в Out значение *((int32*)&Data[InOutOffset])
247 Обновляет InOutOffset операцией += с sizeof(int32)
```

<a id="sym-81693"></a>

## UE::NeuralMorphModel::Private::Serialization::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 250 · function

```
void UE::NeuralMorphModel::Private::Serialization::Load(uint64 & InOutOffset,float & Out,TConstArrayView<uint8> Data)
```

AST · строки 250–255

```
252 Вызывает Align(InOutOffset, sizeof(float))
253 Записывает в Out значение *((float*)&Data[InOutOffset])
254 Обновляет InOutOffset операцией += с sizeof(float)
```

<a id="sym-81694"></a>

## UE::NeuralMorphModel::Private::Serialization::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 257 · function

```
void UE::NeuralMorphModel::Private::Serialization::Load(uint64 & InOutOffset,TArrayView<float> Out,TConstArrayView<uint8> Data)
```

AST · строки 257–263

```
259 Вызывает Align(InOutOffset, 64)
260 Вызывает FMemory::Memcpy(Out.GetData(), &Data[InOutOffset], Out.Num() * sizeof(float))
261 Записывает в Out значение MakeArrayView<float>((float*)&Data[InOutOffset], Out.Num())
262 Обновляет InOutOffset операцией += с Out.Num() * sizeof(float)
```

<a id="sym-81695"></a>

## UE::NeuralMorphModel::Private::Serialization::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 265 · function

```
void UE::NeuralMorphModel::Private::Serialization::Load(uint64 & InOutOffset,FString & Out,TConstArrayView<uint8> Data)
```

AST · строки 265–271

```
267 Объявляет — uint32 Num;
268 Вызывает Load(InOutOffset, Num, Data)
269 Записывает в Out значение UTF8_TO_TCHAR(&Data[InOutOffset])
270 Обновляет InOutOffset операцией += с Num
```

<a id="sym-81696"></a>

## UE::NeuralMorphModel::Private::ConvertMLPToFileData

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 278 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::NeuralMorphModel::Private::ConvertMLPToFileData(TArray<uint8> & OutBytes,TObjectPtr<UNeuralMorphMLP> & MLP)
```

AST · строки 278–311

```
280 Объявляет — UE::NNE::RuntimeBasic::FModelBuilder Builder;
282 Объявляет — const uint32 LayerNum = MLP->GetNumLayers();
284 Объявляет — TArray<UE::NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<32>> LayerElements;
285 Вызывает LayerElements.Reserve(2 * LayerNum)
287 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
289   Объявляет — const uint32 InputSize = MLP->GetLayer(LayerIdx).NumInputs;
290   Объявляет — const uint32 OutputSize = MLP->GetLayer(LayerIdx).NumOutputs;
291   Объявляет — const uint32 BlockNum = MLP->GetLayer(LayerIdx).Depth;
292   Объявляет — const TConstArrayView<float> Weights = MLP->GetLayer(LayerIdx).Weights;
293   Объявляет — const TConstArrayView<float> Biases = MLP->GetLayer(LayerIdx).Biases;
295   Если (BlockNum == 1)
297     Вызывает LayerElements.Add(Builder.MakeLinear(InputSize, OutputSize, Weights, Biases))
299   Иначе
301     Вызывает LayerElements.Add(Builder.MakeMultiLinear(InputSize, OutputSize, BlockNum, Weights, Biases))
304   Вызывает LayerElements.Add(Builder.MakeELU(OutputSize * BlockNum))
307 Объявляет — uint32 InputSize, OutputSize;
308 Вызывает Builder.WriteFileDataAndReset(OutBytes, InputSize, OutputSize, Builder.MakeSequence(LayerElements))
310 Записывает в MLP значение nullptr
```

<a id="sym-81697"></a>

## UNeuralMorphNetwork::UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 316 · function

```
UNeuralMorphNetwork::UNeuralMorphNetwork()
```

AST · строки 316–316

```
316 Инициализирует — : Super()
316 Пустое тело функции.
```

<a id="sym-81698"></a>

## UNeuralMorphNetwork::UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 317 · function

```
UNeuralMorphNetwork::UNeuralMorphNetwork(const FObjectInitializer & ObjectInitializer)
```

AST · строки 317–317

```
317 Инициализирует — : Super(ObjectInitializer)
317 Пустое тело функции.
```

<a id="sym-81699"></a>

## UNeuralMorphNetwork::UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 318 · function

```
UNeuralMorphNetwork::UNeuralMorphNetwork(FVTableHelper & Helper)
```

AST · строки 318–318

```
318 Инициализирует — : Super(Helper)
318 Пустое тело функции.
```

<a id="sym-81700"></a>

## UNeuralMorphNetwork::~UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 319 · function

```
UNeuralMorphNetwork::~UNeuralMorphNetwork()
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-81701"></a>

## UNeuralMorphNetwork::PostLoad

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 323 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UNeuralMorphNetwork::PostLoad()
```

AST · строки 323–401

```
325 Вызывает Super::PostLoad()
327 Если (MainMLP_DEPRECATED)
329   Вызывает MainMLP_DEPRECATED->ConditionalPostLoad()
333   Если (Mode == ENeuralMorphMode::Global)
335     Записывает в NumMorphs значение MainMLP_DEPRECATED->GetNumOutputs()
338   Объявляет — TArray<uint8> FileData;
339   Вызывает UE::NeuralMorphModel::Private::ConvertMLPToFileData(FileData, MainMLP_DEPRECATED)
341   Если (!MainModelData)
343     Записывает в MainModelData значение NewObject<UNNEModelData>(this)
346   Вызывает MainModelData->Init(TEXT("ubnne"), FileData)
348   Вызывает FileData.Empty()
351 Если (GroupMLP_DEPRECATED)
353   Вызывает GroupMLP_DEPRECATED->ConditionalPostLoad()
355   Объявляет — TArray<uint8> FileData;
356   Вызывает UE::NeuralMorphModel::Private::ConvertMLPToFileData(FileData, GroupMLP_DEPRECATED)
358   Если (!GroupModelData)
360     Записывает в GroupModelData значение NewObject<UNNEModelData>(this)
363   Вызывает GroupModelData->Init(TEXT("ubnne"), FileData)
365   Вызывает FileData.Empty()
370 Вызывает ensureMsgf(FModuleManager::Get().LoadModule(TEXT("NNERuntimeBasicCpu")), TEXT("Unable to load module for NNE runtime NNERuntimeBasicCpu."))
372 Объявляет — TWeakInterfacePtr<INNERuntimeCPU> RuntimeCPU = UE::NNE::GetRuntime<INNERuntimeCPU>(TEXT("NNERuntimeBasicCpu"));
374 Если (ensureMsgf(RuntimeCPU.IsValid(), TEXT("Could not find requested NNE Runtime")))
376   Если (MainModelData)
378     Записывает в MainModel значение RuntimeCPU->CreateModelCPU(MainModelData)
381   Если (GroupModelData)
383     Записывает в GroupModel значение RuntimeCPU->CreateModelCPU(GroupModelData)
390 Ветка препроцессора — #if !WITH_EDITOR
391   Если (MainModelData)
393     Вызывает MainModelData->ClearFileDataAndFileType()
396   Если (GroupModelData)
398     Вызывает GroupModelData->ClearFileDataAndFileType()
```

<a id="sym-81702"></a>

## UNeuralMorphNetwork::Empty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 405 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UNeuralMorphNetwork::Empty()
```

AST · строки 405–432

```
407 Вызывает InputMeans.Empty()
408 Вызывает InputStd.Empty()
410 Если (MainModelData)
412   Вызывает MainModelData->ConditionalBeginDestroy()
413   Записывает в MainModelData значение nullptr
414   Вызывает MainModel.Reset()
417 Если (GroupModelData)
419   Вызывает GroupModelData->ConditionalBeginDestroy()
420   Записывает в GroupModelData значение nullptr
421   Вызывает GroupModel.Reset()
424 Записывает в Mode значение ENeuralMorphMode::Global
425 Записывает в NumMorphs значение 0
426 Записывает в NumMorphsPerBone значение 0
427 Записывает в NumBones значение 0
428 Записывает в NumCurves значение 0
429 Записывает в NumGroups значение 0
430 Записывает в NumItemsPerGroup значение 0
431 Записывает в NumFloatsPerCurve значение 1
```

<a id="sym-81703"></a>

## UNeuralMorphNetwork::IsEmpty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 434 · function

```
bool UNeuralMorphNetwork::IsEmpty() const
```

Возвращает результат применения оператора ! к MainModel.

AST · строки 434–437

```
436 Возвращает !MainModel
```

<a id="sym-81704"></a>

## UNeuralMorphNetwork::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 439 · function

```
bool UNeuralMorphNetwork::Load(const FString & Filename)
```

AST · строки 439–563

```
441 Вызывает UE_LOGF(LogNeuralMorphModel, Display, "Loading Neural Morph Network from file '%ls'", *Filename)
443 Вызывает Empty()
445 Объявляет — TArray<uint8> FileData;
447 Если (FFileHelper::LoadFileToArray(FileData, *Filename))
449   Объявляет — uint64 Offset = 0;
451   Если (FileData.Num() < sizeof(uint32) * 2)
453     Вызывает UE_LOGF(LogNeuralMorphModel, Error, "The file is not a valid neural morph network file!")
454     Возвращает false
457   Объявляет — uint32 Magic;
458   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, Magic, FileData)
459   Если (Magic != UE::NeuralMorphModel::Private::MagicNumber)
461     Вызывает UE_LOGF(LogNeuralMorphModel, Error, "The file is not a valid neural morph network file!")
462     Возвращает false
465   Объявляет — uint32 Version;
466   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, Version, FileData)
467   Если (Version != UE::NeuralMorphModel::Private::VersionNumber)
469     Вызывает UE_LOGF(LogNeuralMorphModel, Error, "The file is not a supported version of neural morph network file!")
470     Возвращает false
475   Объявляет — uint32 ModeValue;
476   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, ModeValue, FileData)
477   Записывает в Mode значение (ModeValue == 0) ? ENeuralMorphMode::Local : ENeuralMorphMode::Global
478   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, NumMorphs, FileData)
479   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, NumMorphsPerBone, FileData)
480   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, NumBones, FileData)
481   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, NumCurves, FileData)
482   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, NumGroups, FileData)
483   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, NumItemsPerGroup, FileData)
484   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, NumFloatsPerCurve, FileData)
488   Вызывает InputMeans.SetNumUninitialized(GetNumInputs())
489   Вызывает InputStd.SetNumUninitialized(GetNumInputs())
491   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, InputMeans, FileData)
492   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, InputStd, FileData)
496   Объявляет — FString RuntimeName;
497   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, RuntimeName, FileData)
499   Вызывает ensureMsgf(RuntimeName == TEXT("NNERuntimeBasicCpu"), TEXT("Currently only NNERuntimeBasicCpu runtime is supported"))
503   Если (!MainModelData)
505     Записывает в MainModelData значение NewObject<UNNEModelData>(this)
508   Объявляет — uint32 MainModelSize;
509   Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, MainModelSize, FileData)
510   Вызывает UE::NeuralMorphModel::Private::Serialization::Align(Offset, 64)
511   Вызывает MainModelData->Init(TEXT("ubnne"), TConstArrayView<uint8>(FileData).Slice(Offset, MainModelSize))
513   Обновляет Offset операцией += с MainModelSize
517   Если (NumGroups > 0 && Mode == ENeuralMorphMode::Local)
519     Если (!GroupModelData)
521       Записывает в GroupModelData значение NewObject<UNNEModelData>(this)
524     Объявляет — uint32 GroupModelSize;
525     Вызывает UE::NeuralMorphModel::Private::Serialization::Load(Offset, GroupModelSize, FileData)
526     Вызывает UE::NeuralMorphModel::Private::Serialization::Align(Offset, 64)
527     Вызывает GroupModelData->Init(TEXT("ubnne"), TConstArrayView<uint8>(FileData).Slice(Offset, GroupModelSize))
529     Обновляет Offset операцией += с GroupModelSize
534   Вызывает ensureMsgf(FModuleManager::Get().LoadModule(TEXT("NNERuntimeBasicCpu")), TEXT("Unable to load module for NNE runtime NNERuntimeBasicCpu."))
536   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> RuntimeCPU = UE::NNE::GetRuntime<INNERuntimeCPU>(TEXT("NNERuntimeBasicCpu"));
538   Если (ensureMsgf(RuntimeCPU.IsValid(), TEXT("Could not find requested NNE Runtime")))
540     Если (MainModelData)
542       Записывает в MainModel значение RuntimeCPU->CreateModelCPU(MainModelData)
545     Если (GroupModelData)
547       Записывает в GroupModel значение RuntimeCPU->CreateModelCPU(GroupModelData)
553   Вызывает checkf(Offset == FileData.Num(), TEXT("Did not fully parse file contents"))
555   Вызывает UE_LOGF(LogNeuralMorphModel, Display, "Successfully loaded neural morph network from file '%ls'", *Filename)
556   Возвращает true
558 Иначе
560   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to read file '%ls'!", *Filename)
561   Возвращает false
```

<a id="sym-81705"></a>

## UNeuralMorphNetwork::CreateInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 565 · function

```
UNeuralMorphNetworkInstance * UNeuralMorphNetwork::CreateInstance()
```

AST · строки 565–570

```
567 Объявляет — UNeuralMorphNetworkInstance* Instance = NewObject<UNeuralMorphNetworkInstance>(this);
568 Вызывает Instance->Init(this)
569 Возвращает Instance
```

<a id="sym-81706"></a>

## UNeuralMorphNetwork::GetNumBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 572 · function

```
int32 UNeuralMorphNetwork::GetNumBones() const
```

AST · строки 572–575

```
574 Возвращает NumBones
```

<a id="sym-81707"></a>

## UNeuralMorphNetwork::GetNumCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 577 · function

```
int32 UNeuralMorphNetwork::GetNumCurves() const
```

AST · строки 577–580

```
579 Возвращает NumCurves
```

<a id="sym-81708"></a>

## UNeuralMorphNetwork::GetNumMorphsPerBone

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 582 · function

```
int32 UNeuralMorphNetwork::GetNumMorphsPerBone() const
```

AST · строки 582–585

```
584 Возвращает NumMorphsPerBone
```

<a id="sym-81709"></a>

## UNeuralMorphNetwork::GetMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 587 · function

```
ENeuralMorphMode UNeuralMorphNetwork::GetMode() const
```

AST · строки 587–590

```
589 Возвращает Mode
```

<a id="sym-81710"></a>

## UNeuralMorphNetwork::GetInputMeans

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 592 · function

```
const TArrayView<const float> UNeuralMorphNetwork::GetInputMeans() const
```

AST · строки 592–595

```
594 Возвращает InputMeans
```

<a id="sym-81711"></a>

## UNeuralMorphNetwork::GetInputStds

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 597 · function

```
const TArrayView<const float> UNeuralMorphNetwork::GetInputStds() const
```

AST · строки 597–600

```
599 Возвращает InputStd
```

<a id="sym-81712"></a>

## UNeuralMorphNetwork::GetNumFloatsPerCurve

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 602 · function

```
int32 UNeuralMorphNetwork::GetNumFloatsPerCurve() const
```

AST · строки 602–605

```
604 Возвращает NumFloatsPerCurve
```

<a id="sym-81713"></a>

## UNeuralMorphNetwork::GetNumGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 607 · function

```
int32 UNeuralMorphNetwork::GetNumGroups() const
```

AST · строки 607–610

```
609 Возвращает NumGroups
```

<a id="sym-81714"></a>

## UNeuralMorphNetwork::GetNumItemsPerGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 612 · function

```
int32 UNeuralMorphNetwork::GetNumItemsPerGroup() const
```

AST · строки 612–615

```
614 Возвращает NumItemsPerGroup
```

<a id="sym-81715"></a>

## UNeuralMorphNetwork::GetNumMainInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 617 · function

```
int32 UNeuralMorphNetwork::GetNumMainInputs() const
```

AST · строки 617–622

```
619 Возвращает Mode == ENeuralMorphMode::Local ? (NumBones * 6) + (NumCurves * 6) : (NumBones * 6) + NumCurves
```

<a id="sym-81716"></a>

## UNeuralMorphNetwork::GetNumMainOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 624 · function

```
int32 UNeuralMorphNetwork::GetNumMainOutputs() const
```

AST · строки 624–629

```
626 Возвращает Mode == ENeuralMorphMode::Local ? NumMorphsPerBone * (NumBones + NumCurves) : NumMorphs
```

<a id="sym-81717"></a>

## UNeuralMorphNetwork::GetNumGroupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 631 · function

```
int32 UNeuralMorphNetwork::GetNumGroupInputs() const
```

AST · строки 631–636

```
633 Возвращает Mode == ENeuralMorphMode::Local ? NumGroups * 6 * NumItemsPerGroup : 0
```

<a id="sym-81718"></a>

## UNeuralMorphNetwork::GetNumGroupOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 638 · function

```
int32 UNeuralMorphNetwork::GetNumGroupOutputs() const
```

AST · строки 638–643

```
640 Возвращает Mode == ENeuralMorphMode::Local ? NumMorphsPerBone * NumGroups : 0
```

<a id="sym-81719"></a>

## UNeuralMorphNetwork::GetNumInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 645 · function

```
int32 UNeuralMorphNetwork::GetNumInputs() const
```

Возвращает результат GetNumMainInputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает GetNumMainInputs()
```

<a id="sym-81720"></a>

## UNeuralMorphNetwork::GetNumOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 650 · function

```
int32 UNeuralMorphNetwork::GetNumOutputs() const
```

AST · строки 650–653

```
652 Возвращает GetNumMainOutputs() + GetNumGroupOutputs()
```

<a id="sym-81721"></a>

## UNeuralMorphNetwork::GetMainModel

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 655 · function

```
UE::NNE::IModelCPU * UNeuralMorphNetwork::GetMainModel() const
```

Возвращает результат MainModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает MainModel.Get()
```

<a id="sym-81722"></a>

## UNeuralMorphNetwork::GetGroupModel

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 660 · function

```
UE::NNE::IModelCPU * UNeuralMorphNetwork::GetGroupModel() const
```

Возвращает результат GroupModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает GroupModel.Get()
```

<a id="sym-81723"></a>

## UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 669 · function

```
UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance()
```

AST · строки 669–669

```
669 Инициализирует — : Super()
669 Пустое тело функции.
```

<a id="sym-81724"></a>

## UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 670 · function

```
UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 670–670

```
670 Инициализирует — : Super(ObjectInitializer)
670 Пустое тело функции.
```

<a id="sym-81725"></a>

## UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 671 · function

```
UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance(FVTableHelper & Helper)
```

AST · строки 671–671

```
671 Инициализирует — : Super(Helper)
671 Пустое тело функции.
```

<a id="sym-81726"></a>

## UNeuralMorphNetworkInstance::~UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 672 · function

```
UNeuralMorphNetworkInstance::~UNeuralMorphNetworkInstance()
```

AST · строки 672–672

```
672 Пустое тело функции.
```

<a id="sym-81727"></a>

## UNeuralMorphNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 674 · function

```
TArrayView<float> UNeuralMorphNetworkInstance::GetInputs()
```

AST · строки 674–677

```
676 Возвращает TArrayView<float>(Inputs.GetData(), Inputs.Num())
```

<a id="sym-81728"></a>

## UNeuralMorphNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 679 · function

```
TArrayView<const float> UNeuralMorphNetworkInstance::GetInputs() const
```

AST · строки 679–682

```
681 Возвращает TArrayView<const float>(Inputs.GetData(), Inputs.Num())
```

<a id="sym-81729"></a>

## UNeuralMorphNetworkInstance::GetGroupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 684 · function

```
TArrayView<float> UNeuralMorphNetworkInstance::GetGroupInputs()
```

AST · строки 684–687

```
686 Возвращает TArrayView<float>(GroupInputs.GetData(), GroupInputs.Num())
```

<a id="sym-81730"></a>

## UNeuralMorphNetworkInstance::GetGroupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 689 · function

```
TArrayView<const float> UNeuralMorphNetworkInstance::GetGroupInputs() const
```

AST · строки 689–692

```
691 Возвращает TArrayView<const float>(GroupInputs.GetData(), GroupInputs.Num())
```

<a id="sym-81731"></a>

## UNeuralMorphNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 694 · function

```
TArrayView<float> UNeuralMorphNetworkInstance::GetOutputs()
```

AST · строки 694–697

```
696 Возвращает TArrayView<float>(Outputs.GetData(), Outputs.Num())
```

<a id="sym-81732"></a>

## UNeuralMorphNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 699 · function

```
TArrayView<const float> UNeuralMorphNetworkInstance::GetOutputs() const
```

AST · строки 699–702

```
701 Возвращает TArrayView<const float>(Outputs.GetData(), Outputs.Num())
```

<a id="sym-81733"></a>

## UNeuralMorphNetworkInstance::GetNeuralNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 704 · function

```
const UNeuralMorphNetwork & UNeuralMorphNetworkInstance::GetNeuralNetwork() const
```

Границы Ctags · строки 704–707

```
706 Возвращает *Network.Get()
```

<a id="sym-81734"></a>

## UNeuralMorphNetworkInstance::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 709 · function

```
void UNeuralMorphNetworkInstance::Init(UNeuralMorphNetwork * InNeuralNetwork)
```

AST · строки 709–730

```
711 Записывает в Network значение InNeuralNetwork
713 Объявляет — UE::NNE::IModelCPU* MainNeuralNetwork = Network->GetMainModel();
714 Объявляет — UE::NNE::IModelCPU* GroupNeuralNetwork = Network->GetGroupModel();
716 Если (ensureMsgf(MainNeuralNetwork, TEXT("Main Neural Network must be valid to create instance")))
718   Вызывает Inputs.SetNumZeroed(Network->GetNumInputs())
719   Вызывает Outputs.SetNumZeroed(Network->GetNumOutputs())
720   Записывает в MainInstance значение MainNeuralNetwork->CreateModelInstanceCPU()
721   Вызывает MainInstance->SetInputTensorShapes({ UE::NNE::FTensorShape::Make({ 1, (uint32)Inputs.Num() }) })
724 Если (GroupNeuralNetwork)
726   Вызывает GroupInputs.SetNumZeroed(Network->GetNumGroupInputs())
727   Записывает в GroupInstance значение GroupNeuralNetwork->CreateModelInstanceCPU()
728   Вызывает GroupInstance->SetInputTensorShapes({ UE::NNE::FTensorShape::Make({ 1, (uint32)GroupInputs.Num() }) })
```

<a id="sym-81735"></a>

## UNeuralMorphNetworkInstance::Run

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Private/NeuralMorphNetwork.cpp, строка 732 · function

```
void UNeuralMorphNetworkInstance::Run()
```

AST · строки 732–772

```
734 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNeuralMorphNetwork::Run)
736 Объявляет — UE::NNE::IModelCPU* MainNeuralNetwork = Network->GetMainModel();
737 Объявляет — UE::NNE::IModelCPU* GroupNeuralNetwork = Network->GetGroupModel();
739 Объявляет — TArrayView<float> MainOutputs = TArrayView<float>(Outputs.GetData(), Network->GetNumMainOutputs());
741 Если (Network->GetMode() == ENeuralMorphMode::Global)
743   Вызывает checkfSlow(Network->GetNumFloatsPerCurve() == 1, TEXT("Expecting the number of floats per curve to be 1 in global mode."))
745   Вызывает MainInstance->RunSync( { { (void*)Inputs.GetData(), Inputs.Num() * sizeof(float) } }, { { (void*)MainOutputs.GetData(), MainOutputs.Num() * sizeof(float) } })
749 Иначе
749   Если (Network->GetMode() == ENeuralMorphMode::Local)
751     Вызывает checkfSlow(Network->GetNumFloatsPerCurve() == 6, TEXT("Expecting num floats per curve to be 6 in local mode."))
753     Вызывает MainInstance->RunSync( { { (void*)Inputs.GetData(), Inputs.Num() * sizeof(float) } }, { { (void*)MainOutputs.GetData(), MainOutputs.Num() * sizeof(float) } })
757     Если (GroupNeuralNetwork)
759       Объявляет — TArrayView<float> GroupOutputs = TArrayView<float>( Outputs.GetData() + Network->GetNumMainOutputs(), Network->GetNumGroupOutputs());
763       Вызывает GroupInstance->RunSync( { { (void*)GroupInputs.GetData(), GroupInputs.Num() * sizeof(float) } }, { { (void*)GroupOutputs.GetData(), GroupOutputs.Num() * sizeof(float) } })
768   Иначе
770     Вызывает checkf(false, TEXT("Unknown Mode"))
```

<a id="sym-81736"></a>

## UNeuralMorphInputInfo::Reset

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 23 · prototype

```
UE_API void UNeuralMorphInputInfo::Reset()
```

[Разбор связанной реализации](symbols-0082.md#sym-81647)

Комментарий исходника

```
FMLDeformerInputInfo overrides.
```

<a id="sym-81737"></a>

## UNeuralMorphInputInfo::GetBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 31 · prototype

```
UE_API TArray<FNeuralMorphBoneGroup> & UNeuralMorphInputInfo::GetBoneGroups()
```

[Разбор связанной реализации](symbols-0082.md#sym-81648)

Комментарий исходника

```
Get the bone groups.
Bone groups are groups of bones that generate morph targets all together as a group rather than one for each bone individually.
@return A reference to the bone groups array.
```

<a id="sym-81738"></a>

## UNeuralMorphInputInfo::GetBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 32 · prototype

```
UE_API const TArray<FNeuralMorphBoneGroup> & UNeuralMorphInputInfo::GetBoneGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81649)

<a id="sym-81739"></a>

## UNeuralMorphInputInfo::GetCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 39 · prototype

```
UE_API TArray<FNeuralMorphCurveGroup> & UNeuralMorphInputInfo::GetCurveGroups()
```

[Разбор связанной реализации](symbols-0082.md#sym-81650)

Комментарий исходника

```
Get the curve groups.
Curve groups are groups of bones that generate morph targets all together as a group rather than one for each curve individually.
@return A reference to the curve groups array.
```

<a id="sym-81740"></a>

## UNeuralMorphInputInfo::GetCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 40 · prototype

```
UE_API const TArray<FNeuralMorphCurveGroup> & UNeuralMorphInputInfo::GetCurveGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81651)

<a id="sym-81741"></a>

## UNeuralMorphInputInfo::CalcMaxNumGroupItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 48 · prototype

```
UE_API int32 UNeuralMorphInputInfo::CalcMaxNumGroupItems() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81652)

Комментарий исходника

```
Calculate the maximum number of group items.
This will look in both the bone and curve groups.
So for example, if there is a curve group with 5 items, while other groups have only 2 or 3 items, this method will return 5.
@return The maximum item count of all groups.
```

<a id="sym-81742"></a>

## UNeuralMorphInputInfo::GenerateBoneGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 62 · prototype

```
UE_API void UNeuralMorphInputInfo::GenerateBoneGroupIndices(TArray<int32> & OutBoneGroupIndices)
```

[Разбор связанной реализации](symbols-0082.md#sym-81653)

Комментарий исходника

```
Generate a list of index values that point inside the bone array.
So the values that are output are either bone or curve numbers.
The number indexes inside the array returned by GetBoneNames().
The indices are a continuous array, with each padded group concatenated.
If we have two groups, like: ['UpperArm_L', 'Clavicle_L', 'Spine3'], ['UpperArm_R', 'Clavicle_R'] then this method will output
something like: [10, 11, 8, 15, 16, 16]. Where each number is the index inside our bone list.
As you can see there is one value (number 16) that is repeated. This is because for every group we will output the same number of items.
We find the maximum group item count, using CalcMaxGroupItems() and output number of values for each group.
We simply repeat the last number one or more times if we have to pad the item count of that group. This is why the number 16 is repeated two times.
@param OutBoneGroupIndices The array we will fill with the right bone indices. It will automatically resize internally.
```

<a id="sym-81743"></a>

## UNeuralMorphInputInfo::GenerateCurveGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 70 · prototype

```
UE_API void UNeuralMorphInputInfo::GenerateCurveGroupIndices(TArray<int32> & OutCurveGroupIndices)
```

[Разбор связанной реализации](symbols-0082.md#sym-81654)

Комментарий исходника

```
Generates the list of index values that point inside the curve array.
For more information please look at the GenerateBoneGroupIndices documentation.
@param OutCurveGroupIndices The array we will fill with the right curve indices. It will automatically resize internally.
@see GenerateBoneGroupIndices.
```

<a id="sym-81744"></a>

## UNeuralMorphInputInfo::HasInvalidGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 78 · prototype

```
UE_API bool UNeuralMorphInputInfo::HasInvalidGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81655)

Комментарий исходника

```
Check whether we have invalid groups or not.
A group is considered invalid when it is empty, has items with the name 'None', or invalid names, or when the 
items (bones or curve names) do not exist in the bone or curve list.
@return Returns true when there are invalid bone or curve groups, otherwise false is returned.
```

<a id="sym-81745"></a>

## UNeuralMorphInputInfo::GetSkinningMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 84 · prototype

```
UE_API EMLDeformerSkinningMode UNeuralMorphInputInfo::GetSkinningMode() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81656)

Комментарий исходника

```
Get the skinning mode that we trained with.
@return Returns the skinning mode, such as linear skinned or dual quaternion skinned.
```

<a id="sym-81746"></a>

## UNeuralMorphInputInfo::SetSkinningMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphInputInfo.h, строка 89 · prototype

```
UE_API void UNeuralMorphInputInfo::SetSkinningMode(EMLDeformerSkinningMode Mode)
```

[Разбор связанной реализации](symbols-0082.md#sym-81657)

Комментарий исходника

```
Set the skinning mode that was used to train with.
```

<a id="sym-81747"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNeuralMorphModel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declare our log category.
```

<a id="sym-81748"></a>

## UNeuralMorphModel::UNeuralMorphModel

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 42 · prototype

```
UE_API UNeuralMorphModel::UNeuralMorphModel(const FObjectInitializer & ObjectInitializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-81749"></a>

## UNeuralMorphModel::Serialize

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 45 · prototype

```
UE_API void UNeuralMorphModel::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0082.md#sym-81664)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-81750"></a>

## UNeuralMorphModel::PostLoad

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 46 · prototype

```
UE_API void UNeuralMorphModel::PostLoad()
```

[Разбор связанной реализации](symbols-0082.md#sym-81666)

<a id="sym-81751"></a>

## UNeuralMorphModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 47 · prototype

```
UE_API void UNeuralMorphModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81670)

<a id="sym-81752"></a>

## UNeuralMorphModel::GetDisplayName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 51 · function

```
FString UNeuralMorphModel::GetDisplayName() const
```

AST · строки 51–51

```
51 Возвращает "Neural Morph Model"
```

<a id="sym-81753"></a>

## UNeuralMorphModel::CreateModelInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 52 · prototype

```
UE_API UMLDeformerModelInstance * UNeuralMorphModel::CreateModelInstance(UMLDeformerComponent * Component)
```

[Разбор связанной реализации](symbols-0082.md#sym-81659)

<a id="sym-81754"></a>

## UNeuralMorphModel::CreateInputInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 53 · prototype

```
UE_API UMLDeformerInputInfo * UNeuralMorphModel::CreateInputInfo()
```

[Разбор связанной реализации](symbols-0082.md#sym-81660)

<a id="sym-81755"></a>

## UNeuralMorphModel::GetNumFloatsPerCurve

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 54 · prototype

```
UE_API int32 UNeuralMorphModel::GetNumFloatsPerCurve() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81668)

<a id="sym-81756"></a>

## UNeuralMorphModel::IsTrained

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 55 · prototype

```
UE_API bool UNeuralMorphModel::IsTrained() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81669)

<a id="sym-81757"></a>

## UNeuralMorphModel::SupportsGlobalModeOnly

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 63 · function

```
bool UNeuralMorphModel::SupportsGlobalModeOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-81758"></a>

## UNeuralMorphModel::GetBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 65 · function

```
const TArray<FNeuralMorphBoneGroup> & UNeuralMorphModel::GetBoneGroups() const
```

Границы Ctags · строки 65–65

```
65 Возвращает BoneGroups
```

<a id="sym-81759"></a>

## UNeuralMorphModel::GetCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 66 · function

```
const TArray<FNeuralMorphCurveGroup> & UNeuralMorphModel::GetCurveGroups() const
```

Границы Ctags · строки 66–66

```
66 Возвращает CurveGroups
```

<a id="sym-81760"></a>

## UNeuralMorphModel::GetNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 67 · function

```
UNeuralMorphNetwork * UNeuralMorphModel::GetNeuralMorphNetwork() const
```

Возвращает результат NeuralMorphNetwork.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает NeuralMorphNetwork.Get()
```

<a id="sym-81761"></a>

## UNeuralMorphModel::GetModelMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 68 · function

```
ENeuralMorphMode UNeuralMorphModel::GetModelMode() const
```

AST · строки 68–68

```
68 Возвращает SupportsGlobalModeOnly() ? ENeuralMorphMode::Global : Mode
```

<a id="sym-81762"></a>

## UNeuralMorphModel::GetLocalNumMorphsPerBone

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 69 · function

```
int32 UNeuralMorphModel::GetLocalNumMorphsPerBone() const
```

AST · строки 69–69

```
69 Возвращает LocalNumMorphTargetsPerBone
```

<a id="sym-81763"></a>

## UNeuralMorphModel::GetLocalNumHiddenLayers

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 70 · function

```
int32 UNeuralMorphModel::GetLocalNumHiddenLayers() const
```

AST · строки 70–70

```
70 Возвращает LocalNumHiddenLayers
```

<a id="sym-81764"></a>

## UNeuralMorphModel::GetLocalNumNeuronsPerLayer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 71 · function

```
int32 UNeuralMorphModel::GetLocalNumNeuronsPerLayer() const
```

AST · строки 71–71

```
71 Возвращает LocalNumNeuronsPerLayer
```

<a id="sym-81765"></a>

## UNeuralMorphModel::GetGlobalNumMorphs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 72 · function

```
int32 UNeuralMorphModel::GetGlobalNumMorphs() const
```

AST · строки 72–72

```
72 Возвращает GlobalNumMorphTargets
```

<a id="sym-81766"></a>

## UNeuralMorphModel::GetGlobalNumHiddenLayers

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 73 · function

```
int32 UNeuralMorphModel::GetGlobalNumHiddenLayers() const
```

AST · строки 73–73

```
73 Возвращает GlobalNumHiddenLayers
```

<a id="sym-81767"></a>

## UNeuralMorphModel::GetGlobalNumNeuronsPerLayer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 74 · function

```
int32 UNeuralMorphModel::GetGlobalNumNeuronsPerLayer() const
```

AST · строки 74–74

```
74 Возвращает GlobalNumNeuronsPerLayer
```

<a id="sym-81768"></a>

## UNeuralMorphModel::GetNumIterations

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 75 · function

```
int32 UNeuralMorphModel::GetNumIterations() const
```

AST · строки 75–75

```
75 Возвращает NumIterations
```

<a id="sym-81769"></a>

## UNeuralMorphModel::GetBatchSize

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 76 · function

```
int32 UNeuralMorphModel::GetBatchSize() const
```

AST · строки 76–76

```
76 Возвращает BatchSize
```

<a id="sym-81770"></a>

## UNeuralMorphModel::GetLocalNumMorphsPerBoneOrCurve

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 77 · function

```
int32 UNeuralMorphModel::GetLocalNumMorphsPerBoneOrCurve() const
```

AST · строки 77–77

```
77 Возвращает LocalNumMorphTargetsPerBone
```

<a id="sym-81771"></a>

## UNeuralMorphModel::GetLearningRate

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 78 · function

```
float UNeuralMorphModel::GetLearningRate() const
```

AST · строки 78–78

```
78 Возвращает LearningRate
```

<a id="sym-81772"></a>

## UNeuralMorphModel::GetSmoothLossBeta

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 79 · function

```
float UNeuralMorphModel::GetSmoothLossBeta() const
```

AST · строки 79–79

```
79 Возвращает SmoothLossBeta
```

<a id="sym-81773"></a>

## UNeuralMorphModel::GetRegularizationFactor

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 80 · function

```
float UNeuralMorphModel::GetRegularizationFactor() const
```

AST · строки 80–80

```
80 Возвращает RegularizationFactor
```

<a id="sym-81774"></a>

## UNeuralMorphModel::IsBoneMaskingEnabled

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 81 · function

```
bool UNeuralMorphModel::IsBoneMaskingEnabled() const
```

AST · строки 81–81

```
81 Возвращает bEnableBoneMasks
```

<a id="sym-81775"></a>

## UNeuralMorphModel::GetSkinningMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 83 · function

```
EMLDeformerSkinningMode UNeuralMorphModel::GetSkinningMode() const
```

AST · строки 83–83

```
83 Возвращает SkinningMode
```

<a id="sym-81776"></a>

## UNeuralMorphModel::SetSkinningMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 84 · function

```
void UNeuralMorphModel::SetSkinningMode(EMLDeformerSkinningMode SkinMode)
```

Выполняет присваивание SkinningMode из SkinMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в SkinningMode значение SkinMode
```

<a id="sym-81777"></a>

## UNeuralMorphModel::UpdateMissingGroupNames

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 86 · prototype

```
UE_API void UNeuralMorphModel::UpdateMissingGroupNames()
```

[Разбор связанной реализации](symbols-0082.md#sym-81665)

<a id="sym-81778"></a>

## UNeuralMorphModel::SetNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 87 · prototype

```
UE_API void UNeuralMorphModel::SetNeuralMorphNetwork(UNeuralMorphNetwork * Net)
```

[Разбор связанной реализации](symbols-0082.md#sym-81667)

<a id="sym-81779"></a>

## UNeuralMorphModel::SetNumIterations

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 88 · function

```
void UNeuralMorphModel::SetNumIterations(int32 InNumIterations)
```

AST · строки 88–88

```
88 Вызывает check(InNumIterations > 0)
88 Записывает в NumIterations значение InNumIterations
```

<a id="sym-81780"></a>

## UNeuralMorphModel::GetModePropertyName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 90 · function

```
FName UNeuralMorphModel::GetModePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNeuralMorphModel, Mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, Mode)
```

<a id="sym-81781"></a>

## UNeuralMorphModel::GetSkinningModePropertyName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModel.h, строка 91 · function

```
FName UNeuralMorphModel::GetSkinningModePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNeuralMorphModel, SkinningMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, SkinningMode)
```

<a id="sym-81782"></a>

## UNeuralMorphModelInstance::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModelInstance.h, строка 21 · prototype

```
UE_API void UNeuralMorphModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

[Разбор связанной реализации](symbols-0082.md#sym-81671)

Комментарий исходника

```
UMLDeformerModelInstance overrides.
```

<a id="sym-81783"></a>

## UNeuralMorphModelInstance::SetCurveValues

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModelInstance.h, строка 22 · prototype

```
UE_API int64 UNeuralMorphModelInstance::SetCurveValues(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

[Разбор связанной реализации](symbols-0082.md#sym-81673)

<a id="sym-81784"></a>

## UNeuralMorphModelInstance::SetupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModelInstance.h, строка 23 · prototype

```
UE_API bool UNeuralMorphModelInstance::SetupInputs()
```

[Разбор связанной реализации](symbols-0082.md#sym-81674)

<a id="sym-81785"></a>

## UNeuralMorphModelInstance::Execute

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModelInstance.h, строка 24 · prototype

```
UE_API void UNeuralMorphModelInstance::Execute(float ModelWeight)
```

[Разбор связанной реализации](symbols-0082.md#sym-81675)

<a id="sym-81786"></a>

## UNeuralMorphModelInstance::GetNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModelInstance.h, строка 27 · function

```
UNeuralMorphNetworkInstance * UNeuralMorphModelInstance::GetNetworkInstance() const
```

Возвращает результат NetworkInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NetworkInstance.Get()
```

<a id="sym-81787"></a>

## UNeuralMorphModelInstance::FillNetworkInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModelInstance.h, строка 33 · prototype

```
UE_API void UNeuralMorphModelInstance::FillNetworkInputs()
```

[Разбор связанной реализации](symbols-0082.md#sym-81672)

Комментарий исходника

```
Set the network inputs.
```

<a id="sym-81788"></a>

## UNeuralMorphModelVizSettings::ShouldShowMaskVizMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphModelVizSettings.h, строка 24 · function

```
bool UNeuralMorphModelVizSettings::ShouldShowMaskVizMode() const
```

AST · строки 24–27

```
26 Возвращает Cast<UNeuralMorphModel>(GetOuter())->GetModelMode() == ENeuralMorphMode::Local
```

<a id="sym-81789"></a>

## UNeuralMorphMLP::Empty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 56 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UNeuralMorphMLP::Empty()
```

[Разбор связанной реализации](symbols-0082.md#sym-81676)

<a id="sym-81790"></a>

## UNeuralMorphMLP::IsEmpty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 57 · prototype

```
bool UNeuralMorphMLP::IsEmpty() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81677)

<a id="sym-81791"></a>

## UNeuralMorphMLP::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 58 · prototype

```
bool UNeuralMorphMLP::Load(FArchive & FileReader)
```

[Разбор связанной реализации](symbols-0082.md#sym-81683)

<a id="sym-81792"></a>

## UNeuralMorphMLP::GetNumInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 59 · prototype

```
int32 UNeuralMorphMLP::GetNumInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81678)

<a id="sym-81793"></a>

## UNeuralMorphMLP::GetNumOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 60 · prototype

```
int32 UNeuralMorphMLP::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81679)

<a id="sym-81794"></a>

## UNeuralMorphMLP::GetNumLayers

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 61 · prototype

```
int32 UNeuralMorphMLP::GetNumLayers() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81684)

<a id="sym-81795"></a>

## UNeuralMorphMLP::GetLayer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 62 · prototype

```
UNeuralMorphMLPLayer & UNeuralMorphMLP::GetLayer(int32 Index) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81685)

<a id="sym-81796"></a>

## UNeuralMorphMLP::GetMaxNumLayerInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 63 · prototype

```
int32 UNeuralMorphMLP::GetMaxNumLayerInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81680)

<a id="sym-81797"></a>

## UNeuralMorphMLP::GetMaxNumLayerOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 64 · prototype

```
int32 UNeuralMorphMLP::GetMaxNumLayerOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81681)

<a id="sym-81798"></a>

## UNeuralMorphMLP::LoadNetworkLayer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 68 · prototype

```
UNeuralMorphMLPLayer * UNeuralMorphMLP::LoadNetworkLayer(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0082.md#sym-81682)

<a id="sym-81799"></a>

## UNeuralMorphNetwork::UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 94 · prototype

```
UE_API UNeuralMorphNetwork::UNeuralMorphNetwork()
```

[Разбор связанной реализации](symbols-0082.md#sym-81697)

Комментарий исходника

```
These are required because of the use of TSharedPtr
```

<a id="sym-81800"></a>

## UNeuralMorphNetwork::UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 95 · prototype

```
UE_API UNeuralMorphNetwork::UNeuralMorphNetwork(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0082.md#sym-81698)

<a id="sym-81801"></a>

## UNeuralMorphNetwork::UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 96 · prototype

```
UE_API UNeuralMorphNetwork::UNeuralMorphNetwork(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0082.md#sym-81699)

<a id="sym-81802"></a>

## UNeuralMorphNetwork::~UNeuralMorphNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 97 · prototype

```
UE_API UNeuralMorphNetwork::~UNeuralMorphNetwork()
```

[Разбор связанной реализации](symbols-0082.md#sym-81700)

<a id="sym-81803"></a>

## UNeuralMorphNetwork::PostLoad

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 100 · prototype

```
UE_API void UNeuralMorphNetwork::PostLoad()
```

[Разбор связанной реализации](symbols-0082.md#sym-81701)

Комментарий исходника

```
Used to convert the legacy neural network format to the NNE format
```

<a id="sym-81804"></a>

## UNeuralMorphNetwork::Empty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 103 · prototype

```
UE_API void UNeuralMorphNetwork::Empty()
```

[Разбор связанной реализации](symbols-0082.md#sym-81702)

Комментарий исходника

```
Clear the network, getting rid of all weights and biases.
```

<a id="sym-81805"></a>

## UNeuralMorphNetwork::IsEmpty

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 111 · prototype

```
UE_API bool UNeuralMorphNetwork::IsEmpty() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81703)

Комментарий исходника

```
Check if the network is empty or not.
If it is empty, it means it hasn't been loaded, and cannot do anything.
Empty means it has no inputs, outputs or weights.
@return Returns true if empty, otherwise false is returned.
```

<a id="sym-81806"></a>

## UNeuralMorphNetwork::Load

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 119 · prototype

```
UE_API bool UNeuralMorphNetwork::Load(const FString & Filename)
```

[Разбор связанной реализации](symbols-0082.md#sym-81704)

Комментарий исходника

```
Load the network from a file on disk.
When loading fails, the network will be emptied.
@param Filename The file path to load from.
@return Returns true when successfully loaded this model, otherwise false is returned.
```

<a id="sym-81807"></a>

## UNeuralMorphNetwork::CreateInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 125 · prototype

```
UE_API UNeuralMorphNetworkInstance * UNeuralMorphNetwork::CreateInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81705)

Комментарий исходника

```
Create an instance of this neural network.
@return A pointer to the neural network instance.
```

<a id="sym-81808"></a>

## UNeuralMorphNetwork::GetNumMainInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 131 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumMainInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81715)

Комментарий исходника

```
Get the number of network inputs for the main network.
@return The number of inputs.
```

<a id="sym-81809"></a>

## UNeuralMorphNetwork::GetNumMainOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 137 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumMainOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81716)

Комментарий исходника

```
Get the number of network outputs for the main network.
@return The number of outputs.
```

<a id="sym-81810"></a>

## UNeuralMorphNetwork::GetNumGroupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 143 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumGroupInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81717)

Комментарий исходника

```
Get the number of network inputs for the group network.
@return The number of inputs.
```

<a id="sym-81811"></a>

## UNeuralMorphNetwork::GetNumGroupOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 149 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumGroupOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81718)

Комментарий исходника

```
Get the number of network outputs for the group network.
@return The number of outputs.
```

<a id="sym-81812"></a>

## UNeuralMorphNetwork::GetNumInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 156 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81719)

Комментарий исходника

```
Get the number of network inputs.
This is the number of main network inputs.
@return The number of inputs.
```

<a id="sym-81813"></a>

## UNeuralMorphNetwork::GetNumOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 163 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81720)

Комментарий исходника

```
Get the number of network outputs.
This is the sum of the number of main network outputs and group network outputs.
@return The number of outputs.
```

<a id="sym-81814"></a>

## UNeuralMorphNetwork::GetNumBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 169 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumBones() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81706)

Комментарий исходника

```
Get the number of bones that are input to the network.
@return The number of bones.
```

<a id="sym-81815"></a>

## UNeuralMorphNetwork::GetNumCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 175 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumCurves() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81707)

Комментарий исходника

```
Get the number of curves that are input to the network.
@return The number of curves.
```

<a id="sym-81816"></a>

## UNeuralMorphNetwork::GetNumMorphsPerBone

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 182 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumMorphsPerBone() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81708)

Комментарий исходника

```
Get the number of morph targets per bone. This will only be valid if the GetMode() method returns the local model mode.
For global mode networks, this will return 0.
@return The number of morph targets per bone.
```

<a id="sym-81817"></a>

## UNeuralMorphNetwork::GetNumGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 190 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81713)

Комментарий исходника

```
Get the number of groups.
A group is a collection of bones or curves that together generate a number of morph targets.
Each group must have the same number of items.
@result The number of groups.
```

<a id="sym-81818"></a>

## UNeuralMorphNetwork::GetNumItemsPerGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 198 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumItemsPerGroup() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81714)

Комментарий исходника

```
Get the number of items per group.
This indicates how many bones or curves each group has.
Every group must have the same number of items.
@return The number of items per group.
```

<a id="sym-81819"></a>

## UNeuralMorphNetwork::GetMode

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 204 · prototype

```
UE_API ENeuralMorphMode UNeuralMorphNetwork::GetMode() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81709)

Комментарий исходника

```
Get the mode that the model was trained for, either global or local mode.
@return The mode the model was trained for.
```

<a id="sym-81820"></a>

## UNeuralMorphNetwork::GetInputMeans

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 210 · prototype

```
UE_API const TArrayView<const float> UNeuralMorphNetwork::GetInputMeans() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81710)

Комментарий исходника

```
Get the means of each input, used for normalizing the input values.
@return The array of mean values, one value for each network input.
```

<a id="sym-81821"></a>

## UNeuralMorphNetwork::GetInputStds

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 216 · prototype

```
UE_API const TArrayView<const float> UNeuralMorphNetwork::GetInputStds() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81711)

Комментарий исходника

```
Get the standard deviations of each input, used for normalizing the input values.
@return The array that contains the standard deviations, one value for each network input.
```

<a id="sym-81822"></a>

## UNeuralMorphNetwork::GetNumFloatsPerCurve

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 222 · prototype

```
UE_API int32 UNeuralMorphNetwork::GetNumFloatsPerCurve() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81712)

Комментарий исходника

```
Get the number of floats used to represent a single curve value.
@return The number of float values per curve.
```

<a id="sym-81823"></a>

## UNeuralMorphNetwork::GetMainModel

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 230 · prototype

```
UE_API UE::NNE::IModelCPU * UNeuralMorphNetwork::GetMainModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81721)

Комментарий исходника

```
Get the main Model.
This is the Model (or actually a Multi-Model) that contains a small network for every bone or curve.
Each small network will output a set of morph target weights.
@return A pointer to the main Model.
```

<a id="sym-81824"></a>

## UNeuralMorphNetwork::GetGroupModel

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 238 · prototype

```
UE_API UE::NNE::IModelCPU * UNeuralMorphNetwork::GetGroupModel() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81722)

Комментарий исходника

```
Get the Model used for group of bones and curves.
This Model (or actually a Multi-Model) contains small networks for the bone or curve groups.
Each group will generate a set of morph target weights.
@return A pointer to the Model used for the bone and curve groups.
```

<a id="sym-81825"></a>

## UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 325 · prototype

```
UE_API UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81723)

Комментарий исходника

```
These are required because of the use of TSharedPtr
```

<a id="sym-81826"></a>

## UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 326 · prototype

```
UE_API UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0082.md#sym-81724)

<a id="sym-81827"></a>

## UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 327 · prototype

```
UE_API UNeuralMorphNetworkInstance::UNeuralMorphNetworkInstance(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0082.md#sym-81725)

<a id="sym-81828"></a>

## UNeuralMorphNetworkInstance::~UNeuralMorphNetworkInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 328 · prototype

```
UE_API UNeuralMorphNetworkInstance::~UNeuralMorphNetworkInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81726)

<a id="sym-81829"></a>

## UNeuralMorphNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 334 · prototype

```
UE_API TArrayView<float> UNeuralMorphNetworkInstance::GetInputs()
```

[Разбор связанной реализации](symbols-0082.md#sym-81727)

Комментарий исходника

```
Get the network input buffer.
@return The array view of floats that represents the main network inputs.
```

<a id="sym-81830"></a>

## UNeuralMorphNetworkInstance::GetInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 335 · prototype

```
UE_API TArrayView<const float> UNeuralMorphNetworkInstance::GetInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81728)

<a id="sym-81831"></a>

## UNeuralMorphNetworkInstance::GetGroupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 341 · prototype

```
UE_API TArrayView<float> UNeuralMorphNetworkInstance::GetGroupInputs()
```

[Разбор связанной реализации](symbols-0082.md#sym-81729)

Комментарий исходника

```
Get the inputs for the group MLP.
@return The array view of floats that represent the group network inputs.
```

<a id="sym-81832"></a>

## UNeuralMorphNetworkInstance::GetGroupInputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 342 · prototype

```
UE_API TArrayView<const float> UNeuralMorphNetworkInstance::GetGroupInputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81730)

<a id="sym-81833"></a>

## UNeuralMorphNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 348 · prototype

```
UE_API TArrayView<float> UNeuralMorphNetworkInstance::GetOutputs()
```

[Разбор связанной реализации](symbols-0082.md#sym-81731)

Комментарий исходника

```
Get the network output buffer.
@return The array view of floats that represents the network outputs.
```

<a id="sym-81834"></a>

## UNeuralMorphNetworkInstance::GetOutputs

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 349 · prototype

```
UE_API TArrayView<const float> UNeuralMorphNetworkInstance::GetOutputs() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81732)

<a id="sym-81835"></a>

## UNeuralMorphNetworkInstance::GetNeuralNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 355 · prototype

```
UE_API const UNeuralMorphNetwork & UNeuralMorphNetworkInstance::GetNeuralNetwork() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81733)

Комментарий исходника

```
Get the neural network this is an instance of.
@return A reference to the neural network.
```

<a id="sym-81836"></a>

## UNeuralMorphNetworkInstance::Run

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 362 · prototype

```
UE_API void UNeuralMorphNetworkInstance::Run()
```

[Разбор связанной реализации](symbols-0082.md#sym-81735)

Комментарий исходника

```
Run the neural network, performing inference.
This will update the values in the output buffer that you can get with the GetOutputs method.
This also assumes you have set all the right input values already.
```

<a id="sym-81837"></a>

## UNeuralMorphNetworkInstance::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/Public/NeuralMorphNetwork.h, строка 371 · prototype

```
UE_API void UNeuralMorphNetworkInstance::Init(UNeuralMorphNetwork * InNeuralNetwork)
```

[Разбор связанной реализации](symbols-0082.md#sym-81734)

Комментарий исходника

```
Initialize this instance using a given network object.
This is automatically called by the UNeuralMorphNetwork::CreateInstance() method.
@param InNeuralNetwork The network that this is an instance of.
```

<a id="sym-81838"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::MakeInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 36 · function

```
FMLDeformerEditorModel * UE::NeuralMorphModel::FNeuralMorphEditorModel::MakeInstance()
```

AST · строки 36–39

```
38 Возвращает new FNeuralMorphEditorModel()
```

<a id="sym-81839"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::RebuildEditorMaskInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 41 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::RebuildEditorMaskInfo()
```

AST · строки 41–50

```
43 Объявляет — UNeuralMorphInputInfo* NeuralInputInfo = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
44 Если (NeuralInputInfo)
46   Вызывает RemoveNonExistingMaskInfos()
47   Вызывает UpdateEditorInputInfo()
48   Вызывает BuildMaskBuffer(NeuralInputInfo->GetInputItemMaskBuffer())
```

<a id="sym-81840"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 52 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 52–94

```
54 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
55 Если (Property == nullptr)
57   Завершает вызов без значения
61 Вызывает FMLDeformerMorphModelEditorModel::OnPropertyChanged(PropertyChangedEvent)
63 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, BoneGroups) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, CurveGroups) || Property->GetFName() == TEXT("BoneNames") || // FNeuralMorphBoneGroup::BoneNames has items added or removed (it is an array). Property->GetFName() == TEXT("CurveNames") || // FNeuralMorphCurveGroup::CurveNames has items added or removed (it is an array). Property->GetFName() == TEXT("BoneName") || // The bone name inside one of the items in the BoneNames list changed. Property->GetFName() == TEXT("CurveName"))
70   Вызывает UpdateIsReadyForTrainingState()
71   Вызывает RebuildEditorMaskInfo()
73 Иначе
73   Если (Property->GetFName() == UNeuralMorphModel::GetModePropertyName())
75     Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet || PropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault)
77       Вызывает SetResamplingInputOutputsNeeded(true)
78       Вызывает UpdateIsReadyForTrainingState()
79       Вызывает GetEditor()->GetModelDetailsView()->ForceRefresh()
80       Вызывает RebuildEditorMaskInfo()
83   Иначе
83     Если (Property->GetFName() == UNeuralMorphModel::GetSkinningModePropertyName())
85       Вызывает SetResamplingInputOutputsNeeded(true)
86       Перебор — for (TSharedPtr<FMLDeformerSampler> Sampler : Samplers)
88         Если (Sampler.IsValid())
90           Вызывает Sampler->SetSkinningMode(GetNeuralMorphModel()->GetSkinningMode())
```

<a id="sym-81841"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::CreateInputWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 96 · function

```
TSharedPtr<SMLDeformerInputWidget> UE::NeuralMorphModel::FNeuralMorphEditorModel::CreateInputWidget()
```

AST · строки 96–100

```
98 Возвращает SNew(SNeuralMorphInputWidget) .EditorModel(this)
```

<a id="sym-81842"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateTrainingDeviceList

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 102 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateTrainingDeviceList()
```

AST · строки 102–113

```
106 Объявляет — UNeuralMorphTrainingModel* TrainingModel = NewDerivedObject<UNeuralMorphTrainingModel>();
107 Если (TrainingModel)
109   Вызывает TrainingModel->Init(this)
110   Вызывает TrainingModel->UpdateAvailableDevices()
111   Вызывает TrainingModel->ConditionalBeginDestroy()
```

<a id="sym-81843"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetActiveHeatMapDeformer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 115 · function

```
UMeshDeformer * UE::NeuralMorphModel::FNeuralMorphEditorModel::GetActiveHeatMapDeformer() const
```

AST · строки 115–131

```
117 Если (Model->IsTrained())
119   Объявляет — UNeuralMorphInputInfo* NeuralMorphInputInfo = Cast<UNeuralMorphInputInfo>(Model->GetInputInfo());
120   Вызывает check(NeuralMorphInputInfo)
122   Объявляет — const EMLDeformerSkinningMode SkinningMode = NeuralMorphInputInfo->GetSkinningMode();
123   Если (SkinningMode == EMLDeformerSkinningMode::DualQuaternion)
125     Возвращает HeatMapDeformerGraphDualQuat
130 Возвращает HeatMapDeformerGraph
```

<a id="sym-81844"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 133 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::Init(const InitSettings & Settings)
```

AST · строки 133–137

```
135 Вызывает FMLDeformerMorphModelEditorModel::Init(Settings)
136 Вызывает RemoveNonExistingMaskInfos()
```

<a id="sym-81845"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::Train

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 139 · function

```
ETrainingResult UE::NeuralMorphModel::FNeuralMorphEditorModel::Train()
```

AST · строки 139–142

```
141 Возвращает TrainModel<UNeuralMorphTrainingModel>(this)
```

<a id="sym-81846"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::LoadTrainedNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 144 · function

```
bool UE::NeuralMorphModel::FNeuralMorphEditorModel::LoadTrainedNetwork() const
```

AST · строки 144–172

```
148 Объявляет — FString NetworkFilename = GetTrainedNetworkOnnxFile();
149 Вызывает NetworkFilename.RemoveFromEnd(TEXT("onnx"))
150 Обновляет NetworkFilename операцией += с TEXT("nmn")
153 Объявляет — UNeuralMorphNetwork* NeuralNet = NewObject<UNeuralMorphNetwork>(Model);
154 Если (!NeuralNet->Load(NetworkFilename))
156   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to load neural morph network from file '%ls'!", *NetworkFilename)
157   Вызывает NeuralNet->ConditionalBeginDestroy()
160   Вызывает GetMorphModel()->SetMorphTargetDeltas(MorphTargetDeltasBackup)
161   Возвращает false
164 Если (NeuralNet->IsEmpty())
166   Вызывает NeuralNet->ConditionalBeginDestroy()
167   Записывает в NeuralNet значение nullptr
170 Вызывает GetNeuralMorphModel()->SetNeuralMorphNetwork(NeuralNet)
171 Возвращает true
```

<a id="sym-81847"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::InitInputInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 174 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

AST · строки 174–275

```
176 Вызывает FMLDeformerEditorModel::InitInputInfo(InputInfo)
178 Объявляет — UNeuralMorphInputInfo* NeuralInputInfo = Cast<UNeuralMorphInputInfo>(InputInfo);
179 Если (NeuralInputInfo == nullptr)
181   Завершает вызов без значения
184 Объявляет — UNeuralMorphModel* NeuralMorphModel = Cast<UNeuralMorphModel>(Model);
185 Вызывает NeuralInputInfo->SetSkinningMode(NeuralMorphModel->GetSkinningMode())
187 Если (NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local)
189   Завершает вызов без значения
192 Объявляет — const USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
195 Если (SkeletalMesh)
197   Объявляет — const TArray<FNeuralMorphBoneGroup>& ModelBoneGroups = NeuralMorphModel->GetBoneGroups();
198   Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
199   Цикл — for (int32 BoneGroupIndex = 0; BoneGroupIndex < ModelBoneGroups.Num(); ++BoneGroupIndex)
201     Объявляет — const FNeuralMorphBoneGroup& BoneGroup = ModelBoneGroups[BoneGroupIndex];
203     Вызывает NeuralInputInfo->GetBoneGroups().AddDefaulted()
204     Объявляет — FNeuralMorphBoneGroup& NewGroup = NeuralInputInfo->GetBoneGroups().Last();
206     Объявляет — const int32 NumBonesInGroup = BoneGroup.BoneNames.Num();
207     Вызывает NewGroup.BoneNames.AddDefaulted(NumBonesInGroup)
208     Записывает в NewGroup.GroupName значение BoneGroup.GroupName
209     Цикл — for (int32 Index = 0; Index < NumBonesInGroup; ++Index)
211       Объявляет — const FBoneReference& BoneRef = BoneGroup.BoneNames[Index];
212       Если (!BoneRef.BoneName.IsValid() || BoneRef.BoneName.IsNone())
214         Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Invalid or 'None' bone detected inside curve group %d, please fix this.", BoneGroupIndex)
215         Переходит к следующей итерации — continue;
218       Если (RefSkeleton.FindBoneIndex(BoneRef.BoneName) == INDEX_NONE)
220         Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Bone '%ls' inside bone group %d doesn't exist, please fix this.", *BoneRef.BoneName.ToString(), BoneGroupIndex)
221         Переходит к следующей итерации — continue;
224       Если (!InputInfo->GetBoneNames().Contains(BoneRef.BoneName))
226         Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Bone '%ls' inside bone group %d isn't included in the bone list that are input to the model.", *BoneRef.BoneName.ToString(), BoneGroupIndex)
227         Переходит к следующей итерации — continue;
230       Записывает в NewGroup.BoneNames[Index] значение BoneRef.BoneName
236 Если (SkeletalMesh)
238   Объявляет — const TArray<FNeuralMorphCurveGroup>& ModelCurveGroups = NeuralMorphModel->GetCurveGroups();
239   Цикл — for (int32 CurveGroupIndex = 0; CurveGroupIndex < ModelCurveGroups.Num(); ++CurveGroupIndex)
241     Объявляет — const FNeuralMorphCurveGroup& CurveGroup = ModelCurveGroups[CurveGroupIndex];
242     Если (CurveGroup.CurveNames.IsEmpty())
244       Переходит к следующей итерации — continue;
247     Вызывает NeuralInputInfo->GetCurveGroups().AddDefaulted()
248     Объявляет — FNeuralMorphCurveGroup& NewGroup = NeuralInputInfo->GetCurveGroups().Last();
250     Объявляет — const int32 NumCurvesInGroup = CurveGroup.CurveNames.Num();
251     Вызывает NewGroup.CurveNames.AddDefaulted(NumCurvesInGroup)
252     Записывает в NewGroup.GroupName значение CurveGroup.GroupName
253     Цикл — for (int32 Index = 0; Index < NumCurvesInGroup; ++Index)
255       Объявляет — const FMLDeformerCurveReference& CurveRef = CurveGroup.CurveNames[Index];
256       Если (!CurveRef.CurveName.IsValid() || CurveRef.CurveName.IsNone())
258         Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Invalid or 'None' curve detected inside curve group %d, please fix this.", CurveGroupIndex)
259         Переходит к следующей итерации — continue;
262       Если (!InputInfo->GetCurveNames().Contains(CurveRef.CurveName))
264         Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Curve '%ls' inside curve group %d isn't included in the curve list that are input to the model.", *CurveRef.CurveName.ToString(), CurveGroupIndex)
265         Переходит к следующей итерации — continue;
268       Записывает в NewGroup.CurveNames[Index] значение CurveRef.CurveName
273 Вызывает RemoveNonExistingMaskInfos()
```

<a id="sym-81848"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateIsReadyForTrainingState

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 277 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateIsReadyForTrainingState()
```

AST · строки 277–288

```
279 Вызывает FMLDeformerMorphModelEditorModel::UpdateIsReadyForTrainingState()
280 Объявляет — UNeuralMorphInputInfo* Info = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
281 Если (Info)
283   Если (GetNeuralMorphModel()->GetModelMode() == ENeuralMorphMode::Local)
285     Обновляет bIsReadyForTraining операцией &= с !Info->HasInvalidGroups()
```

<a id="sym-81849"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetOverlayText

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 290 · function

```
FText UE::NeuralMorphModel::FNeuralMorphEditorModel::GetOverlayText() const
```

AST · строки 290–302

```
292 Объявляет — FText Text = FMLDeformerMorphModelEditorModel::GetOverlayText();
293 Объявляет — UNeuralMorphInputInfo* Info = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
294 Если (GetNeuralMorphModel()->GetModelMode() == ENeuralMorphMode::Local && Info->HasInvalidGroups())
296   Записывает в Text значение FText::Format( LOCTEXT("GroupErrorFormat", "{0}\n{1}"), Text, LOCTEXT("GroupErrorText", "There are invalid bone and/or curve groups.\nCheck the log warnings for more information."))
301 Возвращает Text
```

<a id="sym-81850"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetMaskForMorphTarget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 304 · function

```
const TArrayView<const float> UE::NeuralMorphModel::FNeuralMorphEditorModel::GetMaskForMorphTarget(int32 MorphTargetIndex) const
```

AST · строки 304–318

```
306 Объявляет — const UNeuralMorphModel* NeuralMorphModel = GetNeuralMorphModel();
307 Объявляет — const UMLDeformerMorphModelInputInfo* MorphInputInfo = Cast<UMLDeformerMorphModelInputInfo>(NeuralMorphModel->GetInputInfo());
308 Вызывает check(MorphInputInfo)
310 Объявляет — const TArray<float>& MaskBuffer = MorphInputInfo->GetInputItemMaskBuffer();
311 Если (MaskBuffer.IsEmpty() || !NeuralMorphModel->IsBoneMaskingEnabled() || NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local)
313   Возвращает TArrayView<const float>()
316 Объявляет — const int32 ItemIndex = MorphTargetIndex / NeuralMorphModel->GetLocalNumMorphsPerBone();
317 Возвращает MorphInputInfo->GetMaskForItem(ItemIndex)
```

<a id="sym-81851"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::BuildMaskBuffer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 320 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::BuildMaskBuffer(TArray<float> & OutMaskBuffer)
```

AST · строки 320–402

```
322 Если (Model->GetSkeletalMesh() == nullptr)
324   Вызывает OutMaskBuffer.Empty()
325   Завершает вызов без значения
329 Объявляет — UNeuralMorphModel* NeuralMorphModel = GetNeuralMorphModel();
330 Вызывает OutMaskBuffer.Empty()
331 Если (NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local)
333   Завершает вызов без значения
336 Объявляет — const int32 NumBaseMeshVerts = Model->GetNumBaseMeshVerts();
338 Объявляет — USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
339 Объявляет — UNeuralMorphInputInfo* NeuralMorphInputInfo = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
340 Объявляет — const TArray<FName>& BoneNames = NeuralMorphInputInfo->GetBoneNames();
343 Объявляет — const int32 NumBones = NeuralMorphInputInfo->GetNumBones();
344 Объявляет — const int32 NumCurves = NeuralMorphInputInfo->GetNumCurves();
345 Объявляет — const int32 NumBoneGroups = NeuralMorphInputInfo->GetBoneGroups().Num();
346 Объявляет — const int32 NumCurveGroups = NeuralMorphInputInfo->GetCurveGroups().Num();
347 Объявляет — const int32 NumFloats = (NumBones + NumCurves + NumBoneGroups + NumCurveGroups) * NumBaseMeshVerts;
348 Объявляет — constexpr int32 HierarchyDepth = 1;
351 Вызывает OutMaskBuffer.SetNumZeroed(NumFloats)
354 Объявляет — int32 MaskOffset = 0;
355 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
357   Объявляет — TArrayView<float> ItemMaskBuffer(&OutMaskBuffer[MaskOffset], NumBaseMeshVerts);
358   Объявляет — const FName BoneName = BoneNames[Index];
359   Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneMaskInfoMap.Find(BoneName);
360   Если (MaskInfo == nullptr)
362     Записывает в MaskInfo значение &NeuralMorphModel->BoneMaskInfoMap.Add(BoneName, FMLDeformerMaskInfo())
363     Вызывает GenerateBoneMaskInfo(Index, HierarchyDepth)
366   Вызывает ApplyMaskInfoToBuffer(SkeletalMesh, *MaskInfo, ItemMaskBuffer)
367   Обновляет MaskOffset операцией += с NumBaseMeshVerts
371 Цикл — for (int32 Index = 0; Index < NumCurves; ++Index)
373   Объявляет — TArrayView<float> ItemMaskBuffer(&OutMaskBuffer[MaskOffset], NumBaseMeshVerts);
374   Вызывает FillMaskValues(ItemMaskBuffer, 1.0f)
375   Обновляет MaskOffset операцией += с NumBaseMeshVerts
379 Цикл — for (int32 Index = 0; Index < NumBoneGroups; ++Index)
381   Объявляет — TArrayView<float> ItemMaskBuffer(&OutMaskBuffer[MaskOffset], NumBaseMeshVerts);
383   Объявляет — const FName GroupName = NeuralMorphInputInfo->GetBoneGroups()[Index].GroupName;
384   Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneGroupMaskInfoMap.Find(GroupName);
385   Если (MaskInfo == nullptr)
387     Записывает в MaskInfo значение &NeuralMorphModel->BoneGroupMaskInfoMap.Add(GroupName, FMLDeformerMaskInfo())
388     Вызывает GenerateBoneGroupMaskInfo(Index, HierarchyDepth)
391   Вызывает ApplyMaskInfoToBuffer(SkeletalMesh, *MaskInfo, ItemMaskBuffer)
392   Обновляет MaskOffset операцией += с NumBaseMeshVerts
396 Цикл — for (int32 Index = 0; Index < NumCurveGroups; ++Index)
398   Объявляет — TArrayView<float> ItemMaskBuffer(&OutMaskBuffer[MaskOffset], NumBaseMeshVerts);
399   Вызывает FillMaskValues(ItemMaskBuffer, 1.0f)
400   Обновляет MaskOffset операцией += с NumBaseMeshVerts
```

<a id="sym-81852"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueBoneGroupName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 404 · function

```
FName UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueBoneGroupName() const
```

AST · строки 404–431

```
406 Объявляет — const UNeuralMorphModel* NeuralMorphModel = GetNeuralMorphModel();
407 Объявляет — FName GeneratedName;
408 Объявляет — bool bUniqueNameFound = false;
409 Объявляет — int32 Counter = 0;
410 Цикл с условием — while (!bUniqueNameFound)
412   Записывает в GeneratedName значение FName(FString::Format(TEXT("Bone Group #{0}"), {Counter++}))
414   Объявляет — bool bHasGroupWithSameName = false;
415   Перебор — for (const FNeuralMorphBoneGroup& BoneGroup : NeuralMorphModel->GetBoneGroups())
417     Если (BoneGroup.GroupName == GeneratedName)
419       Записывает в bHasGroupWithSameName значение true
420       Выходит из ближайшего цикла или switch — break;
424   Если (!bHasGroupWithSameName)
426     Записывает в bUniqueNameFound значение true
430 Возвращает GeneratedName
```

<a id="sym-81853"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueCurveGroupName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 433 · function

```
FName UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueCurveGroupName() const
```

AST · строки 433–460

```
435 Объявляет — const UNeuralMorphModel* NeuralMorphModel = GetNeuralMorphModel();
436 Объявляет — FName GeneratedName;
437 Объявляет — bool bUniqueNameFound = false;
438 Объявляет — int32 Counter = 0;
439 Цикл с условием — while (!bUniqueNameFound)
441   Записывает в GeneratedName значение FName(FString::Format(TEXT("Curve Group #{0}"), {Counter++}))
443   Объявляет — bool bHasGroupWithSameName = false;
444   Перебор — for (const FNeuralMorphCurveGroup& CurveGroup : NeuralMorphModel->GetCurveGroups())
446     Если (CurveGroup.GroupName == GeneratedName)
448       Записывает в bHasGroupWithSameName значение true
449       Выходит из ближайшего цикла или switch — break;
453   Если (!bHasGroupWithSameName)
455     Записывает в bUniqueNameFound значение true
459 Возвращает GeneratedName
```

<a id="sym-81854"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 462 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneMaskInfos()
```

AST · строки 462–465

```
464 Вызывает GetNeuralMorphModel()->BoneMaskInfoMap.Empty()
```

<a id="sym-81855"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneGroupMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 467 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneGroupMaskInfos()
```

AST · строки 467–470

```
469 Вызывает GetNeuralMorphModel()->BoneGroupMaskInfoMap.Empty()
```

<a id="sym-81856"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::AddTwistBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 472 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::AddTwistBones(const FReferenceSkeleton & RefSkel,TArray<int32> & SkelBoneIndices)
```

AST · строки 472–501

```
474 Вызывает check(UNeuralMorphEditorProjectSettings::Get())
478 Объявляет — const FString& TwistSubString = UNeuralMorphEditorProjectSettings::Get()->TwistBoneFilter;
479 Если (TwistSubString.IsEmpty())
481   Завершает вызов без значения
485 Объявляет — TArray<int32> TwistBones;
486 Перебор — for (const int32 AddedBoneIndex : SkelBoneIndices)
488   Цикл — for (int32 Index = 0; Index < RefSkel.GetNum(); ++Index)
490     Если (RefSkel.GetParentIndex(Index) == AddedBoneIndex && RefSkel.GetBoneName(Index).ToString().Contains(TwistSubString))
493       Вызывает TwistBones.AddUnique(Index)
497 Перебор — for (const int32 TwistBoneIndex : TwistBones)
499   Вызывает SkelBoneIndices.AddUnique(TwistBoneIndex)
```

<a id="sym-81857"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 503 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfo(int32 InputInfoBoneIndex,int32 HierarchyDepth)
```

AST · строки 503–544

```
505 Объявляет — UNeuralMorphModel* NeuralMorphModel = GetNeuralMorphModel();
506 Объявляет — USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
507 Объявляет — UNeuralMorphInputInfo* NeuralMorphInputInfo = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
508 Объявляет — const FReferenceSkeleton& RefSkel = SkeletalMesh->GetRefSkeleton();
509 Объявляет — const TArray<FName>& BoneNames = NeuralMorphInputInfo->GetBoneNames();
512 Объявляет — const FName BoneName = BoneNames[InputInfoBoneIndex];
513 Если (BoneName == NAME_None)
515   Завершает вызов без значения
519 Объявляет — const int32 SkeletonBoneIndex = RefSkel.FindBoneIndex(BoneName);
520 Если (SkeletonBoneIndex == INDEX_NONE)
522   Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Bone '%ls' cannot be found in the SkeletalMesh '%ls', ignoring during mask generation.", *BoneName.ToString(), *SkeletalMesh->GetName())
523   Завершает вызов без значения
527 Объявляет — TArray<int32> BonesAdded;
528 Вызывает RecursiveAddBoneToMaskUpwards(RefSkel, SkeletonBoneIndex, HierarchyDepth, BonesAdded)
529 Вызывает RecursiveAddBoneToMaskDownwards(RefSkel, SkeletonBoneIndex, HierarchyDepth, BonesAdded)
530 Вызывает AddTwistBones(RefSkel, BonesAdded)
533 Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneMaskInfoMap.Find(BoneName);
534 Если (MaskInfo == nullptr)
536   Записывает в MaskInfo значение &NeuralMorphModel->BoneMaskInfoMap.Add(BoneName, FMLDeformerMaskInfo())
538 Вызывает MaskInfo->BoneNames.Reset()
539 Перебор — for (int32 BoneIndex : BonesAdded)
541   Объявляет — const FName MaskBoneName = RefSkel.GetBoneName(BoneIndex);
542   Вызывает MaskInfo->BoneNames.Add(MaskBoneName)
```

<a id="sym-81858"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 546 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfo(int32 InputInfoBoneGroupIndex,int32 HierarchyDepth)
```

AST · строки 546–591

```
548 Объявляет — UNeuralMorphModel* NeuralMorphModel = GetNeuralMorphModel();
549 Объявляет — USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
550 Объявляет — const FReferenceSkeleton& RefSkel = SkeletalMesh->GetRefSkeleton();
553 Объявляет — TArray<int32> BonesAdded;
554 Объявляет — const FNeuralMorphBoneGroup& BoneGroup = NeuralMorphModel->GetBoneGroups()[InputInfoBoneGroupIndex];
555 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneGroup.BoneNames.Num(); ++BoneIndex)
558   Объявляет — const FName BoneName = BoneGroup.BoneNames[BoneIndex].BoneName;
559   Если (BoneName == NAME_None)
561     Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Bone index %d inside bone group %d has its name set to None, ignoring the bone inside the group's mask.", BoneIndex, InputInfoBoneGroupIndex)
562     Переходит к следующей итерации — continue;
566   Объявляет — const int32 SkeletonBoneIndex = RefSkel.FindBoneIndex(BoneName);
567   Если (SkeletonBoneIndex == INDEX_NONE)
569     Вызывает UE_LOGF(LogNeuralMorphModel, Warning, "Bone '%ls' cannot be found in the SkeletalMesh '%ls', ignoring the bone inside the group's mask.", *BoneName.ToString(), *SkeletalMesh->GetName())
570     Переходит к следующей итерации — continue;
574   Вызывает RecursiveAddBoneToMaskUpwards(RefSkel, SkeletonBoneIndex, HierarchyDepth, BonesAdded)
575   Вызывает RecursiveAddBoneToMaskDownwards(RefSkel, SkeletonBoneIndex, HierarchyDepth, BonesAdded)
576   Вызывает AddTwistBones(RefSkel, BonesAdded)
580 Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneGroupMaskInfoMap.Find(BoneGroup.GroupName);
581 Если (MaskInfo == nullptr)
583   Записывает в MaskInfo значение &NeuralMorphModel->BoneGroupMaskInfoMap.Add(BoneGroup.GroupName, FMLDeformerMaskInfo())
585 Вызывает MaskInfo->BoneNames.Reset()
586 Перебор — for (int32 BoneIndex : BonesAdded)
588   Объявляет — const FName MaskBoneName = RefSkel.GetBoneName(BoneIndex);
589   Вызывает MaskInfo->BoneNames.Add(MaskBoneName)
```

<a id="sym-81859"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 593 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfos(int32 HierarchyDepth)
```

AST · строки 593–605

```
595 Вызывает check(HierarchyDepth >= 1)
596 Вызывает ResetBoneMaskInfos()
599 Объявляет — UNeuralMorphInputInfo* NeuralMorphInputInfo = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
600 Объявляет — const int32 NumBones = NeuralMorphInputInfo->GetNumBones();
601 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
603   Вызывает GenerateBoneMaskInfo(Index, HierarchyDepth)
```

<a id="sym-81860"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 607 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfos(int32 HierarchyDepth)
```

AST · строки 607–620

```
609 Вызывает check(HierarchyDepth >= 1)
611 Вызывает ResetBoneGroupMaskInfos()
614 Объявляет — UNeuralMorphInputInfo* NeuralMorphInputInfo = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
615 Объявляет — const int32 NumBoneGroups = NeuralMorphInputInfo->GetBoneGroups().Num();
616 Цикл — for (int32 Index = 0; Index < NumBoneGroups; ++Index)
618   Вызывает GenerateBoneGroupMaskInfo(Index, HierarchyDepth)
```

<a id="sym-81861"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPostInputAssetChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 622 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPostInputAssetChanged()
```

AST · строки 622–630

```
624 Вызывает FMLDeformerMorphModelEditorModel::OnPostInputAssetChanged()
625 Вызывает RemoveNonExistingMaskInfos()
626 Если (GetNeuralMorphModel()->GetModelMode() == ENeuralMorphMode::Local)
628   Вызывает RebuildEditorMaskInfo()
```

<a id="sym-81862"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::RemoveNonExistingMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 632 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::RemoveNonExistingMaskInfos()
```

AST · строки 632–680

```
634 Объявляет — UNeuralMorphModel* NeuralMorphModel = GetNeuralMorphModel();
637 Объявляет — TArray<FName> BoneMaskInfosToRemove;
638 Перебор — for (const auto& MaskInfo : NeuralMorphModel->BoneMaskInfoMap)
640   Объявляет — const FName BoneName = MaskInfo.Key;
641   Если (!NeuralMorphModel->GetBoneIncludeList().Contains(BoneName))
643     Вызывает BoneMaskInfosToRemove.Add(BoneName)
648 Перебор — for (const FName BoneName : BoneMaskInfosToRemove)
650   Вызывает NeuralMorphModel->BoneMaskInfoMap.Remove(BoneName)
654 Вызывает BoneMaskInfosToRemove.Reset()
655 Перебор — for (const auto& MaskInfo : NeuralMorphModel->BoneGroupMaskInfoMap)
657   Объявляет — const FName GroupName = MaskInfo.Key;
659   Объявляет — bool bFound = false;
660   Перебор — for (const FNeuralMorphBoneGroup& BoneGroup : NeuralMorphModel->GetBoneGroups())
662     Если (BoneGroup.GroupName == GroupName)
664       Записывает в bFound значение true
665       Выходит из ближайшего цикла или switch — break;
669   Если (!bFound)
671     Вызывает BoneMaskInfosToRemove.Add(GroupName)
676 Перебор — for (const FName GroupName : BoneMaskInfosToRemove)
678   Вызывает NeuralMorphModel->BoneGroupMaskInfoMap.Remove(GroupName)
```

<a id="sym-81863"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::DebugDrawItemMask

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 682 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::DebugDrawItemMask(FPrimitiveDrawInterface * PDI,int32 MaskItemIndex,const FVector & DrawOffset)
```

AST · строки 682–744

```
684 Объявляет — FMLDeformerSampler* Sampler = GetSamplerForActiveAnim();
685 Если (!Sampler)
687   Завершает вызов без значения
690 Объявляет — const int32 NumVerts = Model->GetNumBaseMeshVerts();
691 Объявляет — const TArray<FVector3f>& UnskinnedPositions = Sampler->GetUnskinnedVertexPositions();
692 Если (MaskVizItemIndex == INDEX_NONE || NumVerts != Model->GetInputInfo()->GetNumBaseMeshVertices() || UnskinnedPositions.Num() != NumVerts)
696   Завершает вызов без значения
699 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(GetEditorInputInfo());
700 Объявляет — const int32 NumMaskItems = InputInfo->GetBoneNames().Num() + InputInfo->GetCurveNames().Num() + InputInfo->GetBoneGroups().Num() + InputInfo->GetCurveGroups().Num();
701 Объявляет — const int32 FinalMaskItemIndex = FMath::Clamp<int32>(MaskItemIndex, 0, NumMaskItems - 1);
702 Объявляет — const TArrayView<const float> MaskBuffer = InputInfo->GetMaskForItem(FinalMaskItemIndex);
705 Объявляет — FMLDeformerMaskInfo* MaskInfo = nullptr;
706 Если (FinalMaskItemIndex < InputInfo->GetBoneNames().Num())
708   Если (InputInfo->GetBoneNames().IsValidIndex(FinalMaskItemIndex))
710     Записывает в MaskInfo значение GetNeuralMorphModel()->BoneMaskInfoMap.Find(InputInfo->GetBoneNames()[FinalMaskItemIndex])
713 Иначе
715   Объявляет — const int32 GroupIndex = FinalMaskItemIndex - (InputInfo->GetBoneNames().Num() + InputInfo->GetCurveNames().Num());
716   Если (InputInfo->GetBoneGroups().IsValidIndex(GroupIndex))
718     Объявляет — const FName GroupName = InputInfo->GetBoneGroups()[GroupIndex].GroupName;
719     Записывает в MaskInfo значение GetNeuralMorphModel()->BoneGroupMaskInfoMap.Find(GroupName)
723 Если (!MaskBuffer.IsEmpty())
725   Вызывает check(MaskBuffer.Num() == NumVerts)
726   Вызывает check(NumVerts == UnskinnedPositions.Num())
728   Объявляет — const FLinearColor OrgIncludedColor = (MaskInfo && MaskInfo->MaskMode == EMLDeformerMaskingMode::VertexAttribute) ? FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Morphs.MaskIncludedVertexColorPainted") : FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Morphs.MaskIncludedVertexColor");
729   Объявляет — const FLinearColor ExcludedColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Morphs.MaskExcludedVertexColor");
730   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
732     Объявляет — const FVector StartPoint = FVector(UnskinnedPositions[VertexIndex]) + DrawOffset;
733     Если (MaskBuffer[VertexIndex] > 0.0f)
735       Объявляет — const FLinearColor IncludedColor = OrgIncludedColor * FMath::Clamp<float>(MaskBuffer[VertexIndex], 0.0f, 1.0f);
736       Вызывает PDI->DrawPoint(StartPoint, IncludedColor, 1.0f, 0)
738     Иначе
740       Вызывает PDI->DrawPoint(StartPoint, ExcludedColor, 0.75f, 0)
```

<a id="sym-81864"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::Render

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorModel.cpp, строка 746 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 746–774

```
748 Вызывает FMLDeformerMorphModelEditorModel::Render(View, Viewport, PDI)
750 Объявляет — const UNeuralMorphModelVizSettings* VizSettings = Cast<UNeuralMorphModelVizSettings>(Model->GetVizSettings());
751 Вызывает check(VizSettings)
752 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData && VizSettings->MaskVizMode != ENeuralMorphMaskVizMode::Off && GetNeuralMorphModel()->GetModelMode() == ENeuralMorphMode::Local && MaskVizItemIndex != INDEX_NONE)
757   Объявляет — bool bDrawMask = true;
758   Если (VizSettings->MaskVizMode == ENeuralMorphMaskVizMode::WhenInFocus && !InputWidget->HasFocusedDescendants())
760     Записывает в bDrawMask значение false
763   Если (bDrawMask)
765     Объявляет — FVector DrawOffset = -VizSettings->GetMeshSpacingOffsetVector();
766     Если (VizSettings->GetDrawMorphTargets() && !GetMorphModel()->GetMorphTargetDeltas().IsEmpty())
768       Обновляет DrawOffset операцией *= с 2.0f
771     Вызывает DebugDrawItemMask(PDI, MaskVizItemIndex, DrawOffset)
```

<a id="sym-81865"></a>

## UNeuralMorphEditorProjectSettings::Get

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorProjectSettings.cpp, строка 9 · function

```
const UNeuralMorphEditorProjectSettings * UNeuralMorphEditorProjectSettings::Get()
```

AST · строки 9–12

```
11 Возвращает GetDefault<UNeuralMorphEditorProjectSettings>()
```

<a id="sym-81866"></a>

## UNeuralMorphEditorProjectSettings::GetSectionText

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorProjectSettings.cpp, строка 15 · function

```
FText UNeuralMorphEditorProjectSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "NeuralMorphModelProjectSettingsName", "Neural Morph Model". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("NeuralMorphModelProjectSettingsName", "Neural Morph Model")
```

<a id="sym-81867"></a>

## UNeuralMorphEditorProjectSettings::GetSectionDescription

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphEditorProjectSettings.cpp, строка 20 · function

```
FText UNeuralMorphEditorProjectSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "NeuralMorphModelProjectSettingsDescription", "Configure project wide settings related to the Neural Morph Model, which is part of the ML Deformer.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("NeuralMorphModelProjectSettingsDescription", "Configure project wide settings related to the Neural Morph Model, which is part of the ML Deformer.")
```

<a id="sym-81868"></a>

## UE::NeuralMorphModel::FNeuralMorphModelDetails::MakeInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphModelDetails.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> UE::NeuralMorphModel::FNeuralMorphModelDetails::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FNeuralMorphModelDetails())
```

<a id="sym-81869"></a>

## UE::NeuralMorphModel::FNeuralMorphModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphModelDetails.cpp, строка 20 · function

```
void UE::NeuralMorphModel::FNeuralMorphModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–59

```
23 Вызывает FMLDeformerMorphModelDetails::CustomizeDetails(DetailBuilder)
25 Если (!EditorModel)
27   Завершает вызов без значения
30 Объявляет — UNeuralMorphModel* NeuralMorphModel = Cast<UNeuralMorphModel>(Model);
31 Вызывает check(NeuralMorphModel)
33 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, Mode), UNeuralMorphModel::StaticClass()) .Visibility(NeuralMorphModel->SupportsGlobalModeOnly() ? EVisibility::Collapsed : EVisibility::Visible)
37 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, LocalNumMorphTargetsPerBone), UNeuralMorphModel::StaticClass()) .Visibility(NeuralMorphModel->GetModelMode() == ENeuralMorphMode::Local ? EVisibility::Visible : EVisibility::Collapsed)
39 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, LocalNumHiddenLayers), UNeuralMorphModel::StaticClass()) .Visibility(NeuralMorphModel->GetModelMode() == ENeuralMorphMode::Local ? EVisibility::Visible : EVisibility::Collapsed)
41 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, LocalNumNeuronsPerLayer), UNeuralMorphModel::StaticClass()) .Visibility(NeuralMorphModel->GetModelMode() == ENeuralMorphMode::Local ? EVisibility::Visible : EVisibility::Collapsed)
45 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, GlobalNumMorphTargets), UNeuralMorphModel::StaticClass()) .Visibility(NeuralMorphModel->GetModelMode() == ENeuralMorphMode::Global ? EVisibility::Visible : EVisibility::Collapsed)
47 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, GlobalNumHiddenLayers), UNeuralMorphModel::StaticClass()) .Visibility(NeuralMorphModel->GetModelMode()== ENeuralMorphMode::Global ? EVisibility::Visible : EVisibility::Collapsed)
49 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, GlobalNumNeuronsPerLayer), UNeuralMorphModel::StaticClass()) .Visibility(NeuralMorphModel->GetModelMode() == ENeuralMorphMode::Global ? EVisibility::Visible : EVisibility::Collapsed)
52 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, NumIterations), UNeuralMorphModel::StaticClass())
53 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, BatchSize), UNeuralMorphModel::StaticClass())
54 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, LearningRate), UNeuralMorphModel::StaticClass())
55 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, RegularizationFactor), UNeuralMorphModel::StaticClass())
56 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, SmoothLossBeta), UNeuralMorphModel::StaticClass())
57 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, bEnableBoneMasks), UNeuralMorphModel::StaticClass())
58 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UNeuralMorphModel::GetSkinningModePropertyName(), UNeuralMorphModel::StaticClass())
```

<a id="sym-81870"></a>

## UE::NeuralMorphModel::FNeuralMorphModelEditorModule::StartupModule

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphModelEditorModule.cpp, строка 23 · prototype

```
void UE::NeuralMorphModel::FNeuralMorphModelEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0082.md#sym-81872)

Комментарий исходника

```
IModuleInterface overrides.
```

<a id="sym-81871"></a>

## UE::NeuralMorphModel::FNeuralMorphModelEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphModelEditorModule.cpp, строка 24 · prototype

```
void UE::NeuralMorphModel::FNeuralMorphModelEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0082.md#sym-81873)

<a id="sym-81872"></a>

## UE::NeuralMorphModel::FNeuralMorphModelEditorModule::StartupModule

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphModelEditorModule.cpp, строка 35 · function

```
void UE::NeuralMorphModel::FNeuralMorphModelEditorModule::StartupModule()
```

AST · строки 35–51

```
38 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
39 Вызывает PropertyModule.RegisterCustomClassLayout("NeuralMorphModelVizSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FNeuralMorphModelVizSettingsDetails::MakeInstance))
40 Вызывает PropertyModule.RegisterCustomClassLayout("NeuralMorphModel", FOnGetDetailCustomizationInstance::CreateStatic(&FNeuralMorphModelDetails::MakeInstance))
41 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
44 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
45 Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
46 Вызывает ModelRegistry.RegisterEditorModel(UNeuralMorphModel::StaticClass(), FOnGetEditorModelInstance::CreateStatic(&FNeuralMorphEditorModel::MakeInstance), /*ModelPriority*/100)
48 Вызывает FNeuralMorphInputWidgetCommands::Register()
49 Вызывает FNeuralMorphBoneGroupsCommands::Register()
50 Вызывает FNeuralMorphCurveGroupsCommands::Register()
```

<a id="sym-81873"></a>

## UE::NeuralMorphModel::FNeuralMorphModelEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphModelEditorModule.cpp, строка 53 · function

```
void UE::NeuralMorphModel::FNeuralMorphModelEditorModule::ShutdownModule()
```

AST · строки 53–71

```
56 Если (FModuleManager::Get().IsModuleLoaded(TEXT("MLDeformerFrameworkEditor")))
58   Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::GetModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
59   Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
60   Вызывает ModelRegistry.UnregisterEditorModel(UNeuralMorphModel::StaticClass())
64 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
66   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
67   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("NeuralMorphModelVizSettings"))
68   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("NeuralMorphModel"))
69   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-81874"></a>

## UNeuralMorphTrainingModel::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphTrainingModel.cpp, строка 11 · function

```
void UNeuralMorphTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

AST · строки 11–25

```
13 Вызывает Super::Init(InEditorModel)
15 Объявляет — UNeuralMorphModel* NeuralMorphModel = Cast<UNeuralMorphModel>(EditorModel->GetModel());
16 Вызывает check(NeuralMorphModel)
17 Цикл — for (int32 AnimIndex = 0; AnimIndex < EditorModel->GetNumTrainingInputAnims(); ++AnimIndex)
19   Объявляет — UE::MLDeformer::FMLDeformerSampler* Sampler = EditorModel->GetSamplerForTrainingAnim(AnimIndex);
20   Если (Sampler)
22     Вызывает Sampler->SetSkinningMode(NeuralMorphModel->GetSkinningMode())
```

<a id="sym-81875"></a>

## UNeuralMorphTrainingModel::GetNumBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphTrainingModel.cpp, строка 27 · function

```
int32 UNeuralMorphTrainingModel::GetNumBoneGroups() const
```

AST · строки 27–31

```
29 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
30 Возвращает InputInfo ? InputInfo->GetBoneGroups().Num() : 0
```

<a id="sym-81876"></a>

## UNeuralMorphTrainingModel::GetNumCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphTrainingModel.cpp, строка 33 · function

```
int32 UNeuralMorphTrainingModel::GetNumCurveGroups() const
```

AST · строки 33–37

```
35 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
36 Возвращает InputInfo ? InputInfo->GetCurveGroups().Num() : 0
```

<a id="sym-81877"></a>

## UNeuralMorphTrainingModel::GenerateBoneGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphTrainingModel.cpp, строка 39 · function

```
TArray<int32> UNeuralMorphTrainingModel::GenerateBoneGroupIndices() const
```

AST · строки 39–50

```
41 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
42 Если (InputInfo == nullptr)
44   Возвращает TArray<int32>()
47 Объявляет — TArray<int32> OutBoneGroupIndices;
48 Вызывает InputInfo->GenerateBoneGroupIndices(OutBoneGroupIndices)
49 Возвращает MoveTemp(OutBoneGroupIndices)
```

<a id="sym-81878"></a>

## UNeuralMorphTrainingModel::GenerateCurveGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphTrainingModel.cpp, строка 52 · function

```
TArray<int32> UNeuralMorphTrainingModel::GenerateCurveGroupIndices() const
```

AST · строки 52–63

```
54 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
55 Если (InputInfo == nullptr)
57   Возвращает TArray<int32>()
60 Объявляет — TArray<int32> OutCurveGroupIndices;
61 Вызывает InputInfo->GenerateCurveGroupIndices(OutCurveGroupIndices)
62 Возвращает MoveTemp(OutCurveGroupIndices)
```

<a id="sym-81879"></a>

## UNeuralMorphTrainingModel::GetMorphTargetMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/NeuralMorphTrainingModel.cpp, строка 65 · function

```
TArray<float> UNeuralMorphTrainingModel::GetMorphTargetMasks() const
```

AST · строки 65–81

```
67 Объявляет — using namespace UE::NeuralMorphModel;
68 Объявляет — FNeuralMorphEditorModel* NeuralMorphEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
69 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralMorphEditorModel->GetNeuralMorphModel();
70 Объявляет — UNeuralMorphInputInfo* NeuralInputInfo = Cast<UNeuralMorphInputInfo>(NeuralMorphEditorModel->GetEditorInputInfo());
71 Если (NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local || !NeuralMorphModel->IsBoneMaskingEnabled())
73   Вызывает NeuralInputInfo->GetInputItemMaskBuffer().Empty()
75 Иначе
77   Вызывает NeuralMorphEditorModel->RebuildEditorMaskInfo()
80 Возвращает NeuralInputInfo->GetInputItemMaskBuffer()
```

<a id="sym-81880"></a>

## UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::FNeuralMorphBoneGroupsCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 22 · function

```
UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::FNeuralMorphBoneGroupsCommands()
```

AST · строки 22–29

```
23 Инициализирует — : TCommands<FNeuralMorphBoneGroupsCommands> ( "Neural Morph Bone Groups", NSLOCTEXT("NeuralMorphBoneGroupsWidget", "NeuralMorphBoneGroupsDesc", "Neural Morph Bone Groups"), NAME_None, FMLDeformerEditorStyle::Get().GetStyleSetName())
28 Пустое тело функции.
```

<a id="sym-81881"></a>

## UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::RegisterCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 31 · function

```
void UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::RegisterCommands()
```

AST · строки 31–39

```
33 Вызывает UI_COMMAND(CreateGroup, "Create New Group", "Create a new bone group.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert))
34 Вызывает UI_COMMAND(DeleteSelectedItems, "Delete Selected Items", "Deletes the selected bones and/or groups.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
35 Вызывает UI_COMMAND(ClearGroups, "Clear All Groups", "Clears the entire list of bone groups.", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(AddBoneToGroup, "Add Bones To Group", "Add new bones to the group.", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(CopyBoneGroups, "Copy Input Bone Groups List", "Copies all bone groups, so that you can paste them into another model's input bone groups list.", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control))
38 Вызывает UI_COMMAND(PasteBoneGroups, "Paste Input Bones Groups List", "Pastes a previously copied bone group list. This will add bone groups to the existing list, not replace it fully.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control))
```

<a id="sym-81882"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BindCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 41 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

AST · строки 41–50

```
43 Объявляет — const FNeuralMorphBoneGroupsCommands& GroupCommands = FNeuralMorphBoneGroupsCommands::Get();
44 Вызывает CommandList->MapAction(GroupCommands.CreateGroup, FExecuteAction::CreateSP(this, &SNeuralMorphBoneGroupsWidget::OnCreateBoneGroup))
45 Вызывает CommandList->MapAction(GroupCommands.DeleteSelectedItems, FExecuteAction::CreateSP(this, &SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems))
46 Вызывает CommandList->MapAction(GroupCommands.ClearGroups, FExecuteAction::CreateSP(this, &SNeuralMorphBoneGroupsWidget::OnClearBoneGroups))
47 Вызывает CommandList->MapAction(GroupCommands.AddBoneToGroup, FExecuteAction::CreateSP(this, &SNeuralMorphBoneGroupsWidget::OnAddBoneToGroup))
48 Вызывает CommandList->MapAction(GroupCommands.CopyBoneGroups, FExecuteAction::CreateSP(this, &SNeuralMorphBoneGroupsWidget::OnCopyBoneGroups))
49 Вызывает CommandList->MapAction(GroupCommands.PasteBoneGroups, FExecuteAction::CreateSP(this, &SNeuralMorphBoneGroupsWidget::OnPasteBoneGroups))
```

<a id="sym-81883"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::Construct

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 52 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::Construct(const FArguments & InArgs)
```

AST · строки 52–70

```
54 Записывает в EditorModel значение InArgs._EditorModel
55 Записывает в InputWidget значение InArgs._InputWidget
57 Объявляет — STreeView<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>>::FArguments SuperArgs;
58 Вызывает SuperArgs.TreeItemsSource(&RootElements)
59 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
60 Вызывает SuperArgs.OnGenerateRow(this, &SNeuralMorphBoneGroupsWidget::MakeTableRowWidget)
61 Вызывает SuperArgs.OnGetChildren(this, &SNeuralMorphBoneGroupsWidget::HandleGetChildrenForTree)
62 Вызывает SuperArgs.OnSelectionChanged(this, &SNeuralMorphBoneGroupsWidget::OnSelectionChanged)
63 Вызывает SuperArgs.OnContextMenuOpening(this, &SNeuralMorphBoneGroupsWidget::CreateContextMenuWidget)
64 Вызывает SuperArgs.HighlightParentNodesForSelection(false)
65 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
67 Вызывает STreeView<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>>::Construct(SuperArgs)
69 Вызывает RefreshTree(false)
```

<a id="sym-81884"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 72 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnSelectionChanged(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 72–79

```
74 Объявляет — const TSharedPtr<SNeuralMorphInputWidget> NeuralInputWidget = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget);
75 Если (NeuralInputWidget.IsValid())
77   Вызывает NeuralInputWidget->OnSelectInputBoneGroup(Selection)
```

<a id="sym-81885"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextMenuWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 81 · function

```
TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextMenuWidget() const
```

AST · строки 81–133

```
83 Объявляет — const FNeuralMorphBoneGroupsCommands& Actions = FNeuralMorphBoneGroupsCommands::Get();
85 Объявляет — TSharedPtr<FUICommandList> CommandList = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget)->GetBoneGroupsCommandList();
86 Объявляет — FMenuBuilder Menu(true, CommandList);
88 Объявляет — const TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> CurSelectedItems = GetSelectedItems();
89 Вызывает Menu.BeginSection("BoneGroupActions", LOCTEXT("BoneGroupActionsHeading", "Bone Group Actions"))
91 Вызывает Menu.AddMenuEntry(Actions.CreateGroup)
93 Если (CurSelectedItems.Num() == 1 && CurSelectedItems[0]->IsGroup())
95   Вызывает Menu.AddMenuEntry(Actions.AddBoneToGroup)
98 Если (!CurSelectedItems.IsEmpty())
100   Вызывает Menu.AddMenuEntry(Actions.DeleteSelectedItems)
103 Если (!GetRootElements().IsEmpty())
105   Вызывает Menu.AddMenuEntry(Actions.ClearGroups)
108 Вызывает Menu.EndSection()
111 Объявляет — TSharedPtr<SNeuralMorphInputWidget> NeuralInputWidget = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget);
112 Если (NeuralInputWidget.IsValid())
114   Вызывает NeuralInputWidget->AddInputBoneGroupsMenuItems(Menu)
117 Вызывает Menu.BeginSection("CopyPasteActions", LOCTEXT("CopyPasteActionsHeading", "Copy/Paste Actions"))
119 Если (!RootElements.IsEmpty())
121   Вызывает Menu.AddMenuEntry(Actions.CopyBoneGroups)
124 Объявляет — TSharedPtr<FJsonObject> JsonObject;
125 Если (InputWidget->HasValidClipBoardData(TEXT("BoneGroups"), JsonObject))
127   Вызывает Menu.AddMenuEntry(Actions.PasteBoneGroups)
130 Вызывает Menu.EndSection()
132 Возвращает Menu.MakeWidget()
```

<a id="sym-81886"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCopyBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 135 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCopyBoneGroups() const
```

AST · строки 135–177

```
137 Объявляет — const UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
138 Если (NeuralMorphModel->GetBoneGroups().IsEmpty())
140   Завершает вызов без значения
143 Объявляет — const TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
144 Вызывает JsonObject->SetStringField(TEXT("DataId"), TEXT("BoneGroups"))
147 Объявляет — TArray<TSharedPtr<FJsonValue>> BoneGroupsArray;
148 Перебор — for (const FNeuralMorphBoneGroup& BoneGroup : NeuralMorphModel->GetBoneGroups())
150   Объявляет — TSharedRef<FJsonObject> JsonBoneGroup = MakeShared<FJsonObject>();
151   Вызывает JsonBoneGroup->SetStringField(TEXT("GroupName"), BoneGroup.GroupName.ToString())
153   Объявляет — TArray<TSharedPtr<FJsonValue>> BoneNames;
154   Перебор — for (const FBoneReference& BoneName : BoneGroup.BoneNames)
156     Если (BoneName.BoneName.IsValid() && !BoneName.BoneName.IsNone())
158       Вызывает BoneNames.Add(MakeShared<FJsonValueString>(BoneName.BoneName.ToString()))
162   Вызывает JsonBoneGroup->SetArrayField(TEXT("BoneNames"), BoneNames)
163   Вызывает BoneGroupsArray.Add(MakeShared<FJsonValueObject>(JsonBoneGroup))
166 Вызывает JsonObject->SetArrayField(TEXT("BoneGroups"), BoneGroupsArray)
169 Объявляет — FString OutputString;
170 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
171 Если (!FJsonSerializer::Serialize(JsonObject, Writer))
173   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to serialize JSON on Copy action in the Input Bone Groups widget.")
174   Завершает вызов без значения
176 Вызывает FPlatformApplicationMisc::ClipboardCopy(*OutputString)
```

<a id="sym-81887"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnPasteBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 179 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnPasteBoneGroups()
```

AST · строки 179–244

```
181 Объявляет — FString Text;
182 Вызывает FPlatformApplicationMisc::ClipboardPaste(Text)
184 Объявляет — TSharedPtr<FJsonObject> JsonObject;
185 Если (GetInputWidget()->HasValidClipBoardData(TEXT("BoneGroups"), JsonObject) && JsonObject.IsValid())
187   Объявляет — const TArray<TSharedPtr<FJsonValue>>* BoneGroupsArray;
188   Если (JsonObject->TryGetArrayField(TEXT("BoneGroups"), BoneGroupsArray))
190     Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
191     Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphBoneGroupsWidget"), LOCTEXT("PasteBoneGroupText", "Paste Bone Groups"), NeuralMorphModel);
192     Вызывает NeuralMorphModel->Modify()
194     Перебор — for (const TSharedPtr<FJsonValue>& GroupValue : *BoneGroupsArray)
196       Объявляет — TSharedPtr<FJsonObject> GroupObject = GroupValue->AsObject();
197       Если (!GroupObject.IsValid())
199         Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Skipping invalid group object when pasting bone groups.")
200         Переходит к следующей итерации — continue;
203       Объявляет — FString GroupNameString;
204       Если (!GroupObject->TryGetStringField(TEXT("GroupName"), GroupNameString))
206         Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to read bone group name when pasting bone groups.")
207         Переходит к следующей итерации — continue;
210       Объявляет — const TArray<TSharedPtr<FJsonValue>>* BoneArray;
211       Если (!GroupObject->TryGetArrayField(TEXT("BoneNames"), BoneArray))
213         Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to read bone group bone names array when pasting bone groups.")
214         Переходит к следующей итерации — continue;
218       Объявляет — bool bIsUniqueName = true;
219       Перебор — for (const FNeuralMorphBoneGroup& Group : NeuralMorphModel->BoneGroups)
221         Если (Group.GroupName == GroupNameString)
223           Записывает в bIsUniqueName значение false
224           Выходит из ближайшего цикла или switch — break;
228       Объявляет — const FName GroupName = bIsUniqueName ? FName(GroupNameString) : EditorModel->GenerateUniqueBoneGroupName();
229       Объявляет — FNeuralMorphBoneGroup& BoneGroup = NeuralMorphModel->BoneGroups.AddDefaulted_GetRef();
230       Записывает в BoneGroup.GroupName значение GroupName
233       Перебор — for (const TSharedPtr<FJsonValue>& BoneValue : *BoneArray)
235         Объявляет — const FString BoneName = BoneValue->AsString();
236         Вызывает BoneGroup.BoneNames.AddUnique(FName(BoneName))
241   Вызывает RefreshTree(true)
242   Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81888"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCreateBoneGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 247 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCreateBoneGroup()
```

AST · строки 247–292

```
249 Объявляет — using namespace UE::MLDeformer;
251 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
252 Если (!SkelMesh)
254   Завершает вызов без значения
258 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
260 Объявляет — const UNeuralMorphInputInfo* InputInfo = Cast<const UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
261 Вызывает check(InputInfo)
263 Объявляет — TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(&SkelMesh->GetRefSkeleton()) .AllowMultiSelect(true) .IncludeList(InputInfo->GetBoneNames()) .ExtraWidget(InputWidget->GetExtraBonePickerWidget());
270 Вызывает Dialog->ShowModal()
272 Объявляет — const TArray<FName>& BoneNames = Dialog->GetPickedBoneNames();
273 Если (BoneNames.IsEmpty())
275   Завершает вызов без значения
278 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphBoneGroupsWidget"), LOCTEXT("CreateBoneGroupText", "Create Bone Group"), NeuralMorphModel);
279 Вызывает NeuralMorphModel->Modify()
281 Вызывает NeuralMorphModel->BoneGroups.AddDefaulted()
282 Объявляет — FNeuralMorphBoneGroup& BoneGroup = NeuralMorphModel->BoneGroups.Last();
283 Записывает в BoneGroup.GroupName значение EditorModel->GenerateUniqueBoneGroupName()
284 Перебор — for (const FName BoneName : BoneNames)
286   Вызывает BoneGroup.BoneNames.AddUnique(BoneName)
289 Вызывает EditorModel->UpdateEditorInputInfo()
290 Вызывает RefreshTree(true)
291 Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81889"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 294 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems()
```

AST · строки 294–369

```
296 Объявляет — const TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> CurSelectedItems = GetSelectedItems();
298 Объявляет — TArray<int32> GroupsToRemove;
300 Объявляет — TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> SelectedGroups;
301 Объявляет — TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> SelectedBones;
304 Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& SelectedItem : CurSelectedItems)
306   Если (SelectedItem->IsGroup())
308     Вызывает SelectedGroups.Add(SelectedItem)
309     Вызывает GroupsToRemove.Add(SelectedItem->GroupIndex)
311   Иначе
313     Вызывает SelectedBones.Add(SelectedItem)
317 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
319 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphBoneGroupsWidget"), LOCTEXT("RemoveBoneGroupItemsText", "Remove Bone Group Items"), NeuralMorphModel);
320 Вызывает NeuralMorphModel->Modify()
323 Если (!SelectedBones.IsEmpty())
325   Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& BoneItem : SelectedBones)
327     Если (BoneItem.IsValid() && BoneItem->ParentGroup.IsValid())
329       Объявляет — const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& ParentGroup = BoneItem->ParentGroup.Pin();
331       Если (BoneItem->Name.IsNone())
334         Вызывает NeuralMorphModel->BoneGroups[ParentGroup->GroupIndex].BoneNames.RemoveAll( [](const FBoneReference& Item) { return Item.BoneName.IsNone(); })
340       Иначе
342         Вызывает NeuralMorphModel->BoneGroups[ParentGroup->GroupIndex].BoneNames.Remove(BoneItem->Name)
343         Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneGroupMaskInfoMap.Find(ParentGroup->Name);
344         Если (MaskInfo)
346           Вызывает MaskInfo->BoneNames.Remove(BoneItem->Name)
354 Если (!GroupsToRemove.IsEmpty())
356   Вызывает GroupsToRemove.Sort([](const int32& A, const int32& B){ return A > B; })
359   Перебор — for (const int32 Index : GroupsToRemove)
361     Вызывает NeuralMorphModel->BoneGroupMaskInfoMap.Remove(NeuralMorphModel->BoneGroups[Index].GroupName)
362     Вызывает NeuralMorphModel->BoneGroups.RemoveAt(Index)
366 Вызывает EditorModel->UpdateEditorInputInfo()
367 Вызывает RefreshTree(true)
368 Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81890"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems::__anonbc380a250102

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 336 · function

```
UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems::__anonbc380a250102(const FBoneReference& Item)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — []
337 Возвращает Item.BoneName.IsNone()
```

<a id="sym-81891"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems::__anonbc380a250202

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 356 · function

```
UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems::__anonbc380a250202(const int32& A, const int32& B)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — []
356 Возвращает A > B
```

<a id="sym-81892"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnClearBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 371 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnClearBoneGroups()
```

AST · строки 371–382

```
373 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
374 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphBoneGroupsWidget"), LOCTEXT("ClearBoneGroupItemsText", "Clear Bone Groups"), NeuralMorphModel);
375 Вызывает NeuralMorphModel->Modify()
377 Вызывает NeuralMorphModel->BoneGroups.Empty()
378 Вызывает NeuralMorphModel->BoneGroupMaskInfoMap.Empty()
379 Вызывает EditorModel->UpdateEditorInputInfo()
380 Вызывает RefreshTree(true)
381 Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81893"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnAddBoneToGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 384 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnAddBoneToGroup()
```

AST · строки 384–442

```
386 Объявляет — using namespace UE::MLDeformer;
388 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
389 Если (!SkelMesh)
391   Завершает вызов без значения
395 Вызывает check(GetSelectedItems().Num() == 1)
396 Объявляет — const int32 GroupIndex = GetSelectedItems()[0]->GroupIndex;
397 Вызывает check(GroupIndex != INDEX_NONE)
398 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
399 Объявляет — FNeuralMorphBoneGroup& BoneGroup = NeuralMorphModel->BoneGroups[GroupIndex];
402 Объявляет — TArray<FName> HighlightedBones;
403 Вызывает HighlightedBones.Reserve(BoneGroup.BoneNames.Num())
404 Перебор — for (const FBoneReference& BoneRef : BoneGroup.BoneNames)
406   Вызывает HighlightedBones.Add(BoneRef.BoneName)
409 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
410 Вызывает check(InputInfo)
412 Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
413 Объявляет — TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(&SkelMesh->GetRefSkeleton()) .AllowMultiSelect(true) .HighlightBoneNames(HighlightedBones) .HighlightBoneNamesColor(HighlightColor) .IncludeList(InputInfo->GetBoneNames()) .ExtraWidget(InputWidget->GetExtraBonePickerWidget());
422 Вызывает Dialog->ShowModal()
424 Объявляет — const TArray<FName>& BoneNames = Dialog->GetPickedBoneNames();
425 Если (!BoneNames.IsEmpty())
427   Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphBoneGroupsWidget"), LOCTEXT("AddBoneGroupItemsText", "Add Bones To Group"), NeuralMorphModel);
428   Вызывает NeuralMorphModel->Modify()
430   Перебор — for (const FName BoneName : BoneNames)
432     Вызывает BoneGroup.BoneNames.AddUnique(BoneName)
435   Объявляет — const int32 HierarchyDepth = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget)->GetHierarchyDepth();
436   Вызывает EditorModel->GenerateBoneGroupMaskInfo(GroupIndex, HierarchyDepth)
438   Вызывает EditorModel->UpdateEditorInputInfo()
439   Вызывает RefreshTree(true)
440   Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81894"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetNumSelectedGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 444 · function

```
int32 UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetNumSelectedGroups() const
```

AST · строки 444–455

```
446 Объявляет — int32 NumSelectedGroups = 0;
447 Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& Item : SelectedItems)
449   Если (Item->IsGroup())
451     Операция — NumSelectedGroups++
454 Возвращает NumSelectedGroups
```

<a id="sym-81895"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::AddElement

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 457 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::AddElement(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> Element,TSharedPtr<FNeuralMorphBoneGroupsTreeElement> ParentElement)
```

AST · строки 457–468

```
459 Если (!ParentElement)
461   Вызывает RootElements.Add(Element)
463 Иначе
465   Вызывает ParentElement->Children.Add(Element)
466   Записывает в Element->ParentGroup значение ParentElement->AsWeak()
```

<a id="sym-81896"></a>

## UE::NeuralMorphModel::FNeuralMorphBoneGroupsTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 470 · function

```
TSharedRef<ITableRow> UE::NeuralMorphModel::FNeuralMorphBoneGroupsTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FNeuralMorphBoneGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphBoneGroupsWidget> InTreeWidget)
```

Возвращает результат SNew с аргументами SNeuralMorphBoneGroupsTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает SNew(SNeuralMorphBoneGroupsTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget)
```

<a id="sym-81897"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 475 · function

```
TSharedRef<ITableRow> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::MakeTableRowWidget(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 475–478

```
477 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-81898"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 480 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::HandleGetChildrenForTree(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> InItem,TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> & OutChildren)
```

AST · строки 480–483

```
482 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-81899"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::UpdateTreeElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 485 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::UpdateTreeElements()
```

AST · строки 485–536

```
487 Вызывает RootElements.Reset()
489 Объявляет — const FLinearColor ErrorColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.ErrorColor");
491 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
493 Объявляет — const int32 NumGroups = NeuralMorphModel->GetBoneGroups().Num();
494 Цикл — for (int32 BoneGroupIndex = 0; BoneGroupIndex < NumGroups; ++BoneGroupIndex)
496   Объявляет — const FNeuralMorphBoneGroup& BoneGroup = NeuralMorphModel->GetBoneGroups()[BoneGroupIndex];
497   Объявляет — bool bGroupHasError = false;
499   Перебор — for (const FBoneReference& BoneRef : BoneGroup.BoneNames)
501     Если (!BoneRef.BoneName.IsValid() || BoneRef.BoneName.IsNone())
503       Записывает в bGroupHasError значение true
504       Выходит из ближайшего цикла или switch — break;
509   Объявляет — TSharedPtr<FNeuralMorphBoneGroupsTreeElement> GroupElement = MakeShared<FNeuralMorphBoneGroupsTreeElement>();
510   Записывает в GroupElement->Name значение BoneGroup.GroupName
511   Записывает в GroupElement->TextColor значение bGroupHasError ? FSlateColor(ErrorColor) : FSlateColor::UseForeground()
512   Записывает в GroupElement->GroupIndex значение BoneGroupIndex
513   Вызывает AddElement(GroupElement, nullptr)
514   Вызывает SetItemExpansion(GroupElement, true)
517   Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneGroup.BoneNames.Num(); ++BoneIndex)
519     Объявляет — const FName BoneName = BoneGroup.BoneNames[BoneIndex].BoneName;
520     Объявляет — const bool bBoneHasError = !EditorModel->GetEditorInputInfo()->GetBoneNames().Contains(BoneName);
522     Объявляет — TSharedPtr<FNeuralMorphBoneGroupsTreeElement> ItemElement = MakeShared<FNeuralMorphBoneGroupsTreeElement>();
523     Записывает в ItemElement->Name значение BoneName
524     Записывает в ItemElement->TextColor значение bBoneHasError ? FSlateColor(ErrorColor) : FSlateColor::UseForeground()
525     Записывает в ItemElement->GroupBoneIndex значение BoneIndex
526     Вызывает AddElement(ItemElement, GroupElement)
528     Обновляет bGroupHasError операцией |= с bBoneHasError
531   Если (bGroupHasError)
533     Записывает в GroupElement->TextColor значение FSlateColor(ErrorColor)
```

<a id="sym-81900"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnKeyDown

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 538 · function

```
FReply UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 538–547

```
540 Объявляет — TSharedPtr<FUICommandList> CommandList = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget)->GetBoneGroupsCommandList();
541 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
543   Возвращает FReply::Handled()
546 Возвращает STreeView<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>>::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-81901"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::RefreshTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 549 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::RefreshTree(bool bBroadcastPropertyChanged)
```

AST · строки 549–564

```
551 Если (bBroadcastPropertyChanged)
553   Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
554   Вызывает BroadcastModelPropertyChanged(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, BoneGroups))
557 Вызывает UpdateTreeElements()
559 Объявляет — FNeuralMorphEditorModel* NeuralMorphEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
560 Записывает в SectionTitle значение FText::Format(FTextFormat(LOCTEXT("BoneGroupsSectionTitle", "Bone Groups ({0})")), NeuralMorphEditorModel->GetNeuralMorphModel()->BoneGroups.Num())
563 Вызывает RequestTreeRefresh()
```

<a id="sym-81902"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 566 · function

```
TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextWidget() const
```

AST · строки 566–569

```
568 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-81903"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::Construct

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 571 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FNeuralMorphBoneGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphBoneGroupsWidget> InTreeView)
```

AST · строки 571–593

```
573 Записывает в WeakTreeElement значение InTreeElement
575 Вызывает STableRow<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>>::Construct ( STableRow<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>>::FArguments() .ShowWires(true) .Content() [ SNew(STextBlock) .Text(this, &SNeuralMorphBoneGroupsTreeRowWidget::GetName) .ColorAndOpacity_Lambda ( [this]() { return WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground(); } ) ], OwnerTable )
```

<a id="sym-81904"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::Construct::__anonbc380a250302

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 586 · function

```
UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::Construct::__anonbc380a250302()
```

Лямбда AST · строки 586–588

```
585 Захват лямбды — [this]
587 Возвращает WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-81905"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::GetName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 595 · function

```
FText UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::GetName() const
```

AST · строки 595–602

```
597 Если (WeakTreeElement.IsValid())
599   Возвращает FText::FromName(WeakTreeElement.Pin()->Name)
601 Возвращает FText()
```

<a id="sym-81906"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 604 · function

```
bool UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

AST · строки 604–618

```
606 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
608 Объявляет — FProperty* Property = Model->GetClass()->FindPropertyByName(PropertyName);
609 Если (Property == nullptr)
611   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to find property '%ls' in class '%ls'", *PropertyName.ToString(), *Model->GetName())
612   Возвращает false
615 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::ValueSet);
616 Вызывает Model->PostEditChangeProperty(Event)
617 Возвращает true
```

<a id="sym-81907"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::Refresh

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 621 · function

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::Refresh(bool bBroadcastPropertyChanged)
```

Передаёт управление RefreshTree с аргументами bBroadcastPropertyChanged. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает RefreshTree(bBroadcastPropertyChanged)
```

<a id="sym-81908"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetSectionTitle

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 626 · function

```
FText UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetSectionTitle() const
```

AST · строки 626–629

```
628 Возвращает SectionTitle
```

<a id="sym-81909"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetInputWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 631 · function

```
TSharedPtr<UE::MLDeformer::SMLDeformerInputWidget> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetInputWidget() const
```

AST · строки 631–634

```
633 Возвращает InputWidget
```

<a id="sym-81910"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetRootElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphBoneGroupsWidget.cpp, строка 636 · function

```
const TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> & UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetRootElements() const
```

Границы Ctags · строки 636–639

```
638 Возвращает RootElements
```

<a id="sym-81911"></a>

## UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::FNeuralMorphCurveGroupsCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 23 · function

```
UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::FNeuralMorphCurveGroupsCommands()
```

AST · строки 23–30

```
24 Инициализирует — : TCommands<FNeuralMorphCurveGroupsCommands> ( "Neural Morph Curve Groups", NSLOCTEXT("NeuralMorphCurveGroupsWidget", "NeuralMorphCurveGroupsDesc", "Neural Morph Curve Groups"), NAME_None, FMLDeformerEditorStyle::Get().GetStyleSetName())
29 Пустое тело функции.
```

<a id="sym-81912"></a>

## UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::RegisterCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 32 · function

```
void UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::RegisterCommands()
```

AST · строки 32–40

```
34 Вызывает UI_COMMAND(CreateGroup, "Create New Group", "Create a new curve group.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert))
35 Вызывает UI_COMMAND(DeleteSelectedItems, "Delete Selected Items", "Deletes the selected curves and/or groups.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
36 Вызывает UI_COMMAND(ClearGroups, "Clear All Groups", "Clears the entire list of curve groups.", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(AddCurveToGroup, "Add Curves To Group", "Add new curves to the group.", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(CopyCurveGroups, "Copy Input Curve Groups List", "Copies all curve groups, so that you can paste them into another model's input curve groups list.", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control))
39 Вызывает UI_COMMAND(PasteCurveGroups, "Paste Input Curve Groups List", "Pastes a previously copied curve group list. This will add curve groups to the existing list, not replace it fully.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control))
```

<a id="sym-81913"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BindCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 42 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

AST · строки 42–51

```
44 Объявляет — const FNeuralMorphCurveGroupsCommands& GroupCommands = FNeuralMorphCurveGroupsCommands::Get();
45 Вызывает CommandList->MapAction(GroupCommands.CreateGroup, FExecuteAction::CreateSP(this, &SNeuralMorphCurveGroupsWidget::OnCreateCurveGroup))
46 Вызывает CommandList->MapAction(GroupCommands.DeleteSelectedItems, FExecuteAction::CreateSP(this, &SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems))
47 Вызывает CommandList->MapAction(GroupCommands.ClearGroups, FExecuteAction::CreateSP(this, &SNeuralMorphCurveGroupsWidget::OnClearCurveGroups))
48 Вызывает CommandList->MapAction(GroupCommands.AddCurveToGroup, FExecuteAction::CreateSP(this, &SNeuralMorphCurveGroupsWidget::OnAddCurveToGroup))
49 Вызывает CommandList->MapAction(GroupCommands.CopyCurveGroups, FExecuteAction::CreateSP(this, &SNeuralMorphCurveGroupsWidget::OnCopyCurveGroups))
50 Вызывает CommandList->MapAction(GroupCommands.PasteCurveGroups, FExecuteAction::CreateSP(this, &SNeuralMorphCurveGroupsWidget::OnPasteCurveGroups))
```

<a id="sym-81914"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::Construct

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 53 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::Construct(const FArguments & InArgs)
```

AST · строки 53–71

```
55 Записывает в EditorModel значение InArgs._EditorModel
56 Записывает в InputWidget значение InArgs._InputWidget
58 Объявляет — STreeView<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>>::FArguments SuperArgs;
59 Вызывает SuperArgs.TreeItemsSource(&RootElements)
60 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
61 Вызывает SuperArgs.OnGenerateRow(this, &SNeuralMorphCurveGroupsWidget::MakeTableRowWidget)
62 Вызывает SuperArgs.OnGetChildren(this, &SNeuralMorphCurveGroupsWidget::HandleGetChildrenForTree)
63 Вызывает SuperArgs.OnSelectionChanged(this, &SNeuralMorphCurveGroupsWidget::OnSelectionChanged)
64 Вызывает SuperArgs.OnContextMenuOpening(this, &SNeuralMorphCurveGroupsWidget::CreateContextMenuWidget)
65 Вызывает SuperArgs.HighlightParentNodesForSelection(false)
66 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
68 Вызывает STreeView<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>>::Construct(SuperArgs)
70 Вызывает RefreshTree(false)
```

<a id="sym-81915"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 73 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnSelectionChanged(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 73–80

```
75 Объявляет — const TSharedPtr<SNeuralMorphInputWidget> NeuralInputWidget = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget);
76 Если (NeuralInputWidget.IsValid())
78   Вызывает NeuralInputWidget->OnSelectInputCurveGroup(Selection)
```

<a id="sym-81916"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCopyCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 82 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCopyCurveGroups() const
```

AST · строки 82–124

```
84 Объявляет — const UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
85 Если (NeuralMorphModel->GetCurveGroups().IsEmpty())
87   Завершает вызов без значения
90 Объявляет — const TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
91 Вызывает JsonObject->SetStringField(TEXT("DataId"), TEXT("CurveGroups"))
94 Объявляет — TArray<TSharedPtr<FJsonValue>> CurveGroupsArray;
95 Перебор — for (const FNeuralMorphCurveGroup& CurveGroup : NeuralMorphModel->GetCurveGroups())
97   Объявляет — TSharedRef<FJsonObject> JsonCurveroup = MakeShared<FJsonObject>();
98   Вызывает JsonCurveroup->SetStringField(TEXT("GroupName"), CurveGroup.GroupName.ToString())
100   Объявляет — TArray<TSharedPtr<FJsonValue>> CurveNames;
101   Перебор — for (const FMLDeformerCurveReference& CurveName : CurveGroup.CurveNames)
103     Если (CurveName.CurveName.IsValid() && !CurveName.CurveName.IsNone())
105       Вызывает CurveNames.Add(MakeShared<FJsonValueString>(CurveName.CurveName.ToString()))
109   Вызывает JsonCurveroup->SetArrayField(TEXT("CurveNames"), CurveNames)
110   Вызывает CurveGroupsArray.Add(MakeShared<FJsonValueObject>(JsonCurveroup))
113 Вызывает JsonObject->SetArrayField(TEXT("CurveGroups"), CurveGroupsArray)
116 Объявляет — FString OutputString;
117 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
118 Если (!FJsonSerializer::Serialize(JsonObject, Writer))
120   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to serialize JSON on Copy action in the Input Curve Groups widget.")
121   Завершает вызов без значения
123 Вызывает FPlatformApplicationMisc::ClipboardCopy(*OutputString)
```

<a id="sym-81917"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnPasteCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 126 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnPasteCurveGroups()
```

AST · строки 126–191

```
128 Объявляет — FString Text;
129 Вызывает FPlatformApplicationMisc::ClipboardPaste(Text)
131 Объявляет — TSharedPtr<FJsonObject> JsonObject;
132 Если (GetInputWidget()->HasValidClipBoardData(TEXT("CurveGroups"), JsonObject) && JsonObject.IsValid())
134   Объявляет — const TArray<TSharedPtr<FJsonValue>>* CurveGroupsArray;
135   Если (JsonObject->TryGetArrayField(TEXT("CurveGroups"), CurveGroupsArray))
137     Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
138     Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphCurveGroupsWidget"), LOCTEXT("PasteCurveGroupText", "Paste Curve Groups"), NeuralMorphModel);
139     Вызывает NeuralMorphModel->Modify()
141     Перебор — for (const TSharedPtr<FJsonValue>& GroupValue : *CurveGroupsArray)
143       Объявляет — TSharedPtr<FJsonObject> GroupObject = GroupValue->AsObject();
144       Если (!GroupObject.IsValid())
146         Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Skipping invalid group object when pasting curve groups.")
147         Переходит к следующей итерации — continue;
150       Объявляет — FString GroupNameString;
151       Если (!GroupObject->TryGetStringField(TEXT("GroupName"), GroupNameString))
153         Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to read curve group name when pasting curve groups.")
154         Переходит к следующей итерации — continue;
157       Объявляет — const TArray<TSharedPtr<FJsonValue>>* CurveArray;
158       Если (!GroupObject->TryGetArrayField(TEXT("CurveNames"), CurveArray))
160         Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to read curve group curve names array when pasting curve groups.")
161         Переходит к следующей итерации — continue;
165       Объявляет — bool bIsUniqueName = true;
166       Перебор — for (const FNeuralMorphCurveGroup& Group : NeuralMorphModel->CurveGroups)
168         Если (Group.GroupName == GroupNameString)
170           Записывает в bIsUniqueName значение false
171           Выходит из ближайшего цикла или switch — break;
175       Объявляет — const FName GroupName = bIsUniqueName ? FName(GroupNameString) : EditorModel->GenerateUniqueCurveGroupName();
176       Объявляет — FNeuralMorphCurveGroup& CurveGroup = NeuralMorphModel->CurveGroups.AddDefaulted_GetRef();
177       Записывает в CurveGroup.GroupName значение GroupName
180       Перебор — for (const TSharedPtr<FJsonValue>& CurveNameValue : *CurveArray)
182         Объявляет — const FString CurveName = CurveNameValue->AsString();
183         Вызывает CurveGroup.CurveNames.AddUnique(FName(CurveName))
188   Вызывает RefreshTree(true)
189   Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81918"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextMenuWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 193 · function

```
TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextMenuWidget() const
```

AST · строки 193–237

```
195 Объявляет — const FNeuralMorphCurveGroupsCommands& Actions = FNeuralMorphCurveGroupsCommands::Get();
197 Объявляет — TSharedPtr<FUICommandList> CommandList = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget)->GetCurveGroupsCommandList();
198 Объявляет — FMenuBuilder Menu(true, CommandList);
200 Объявляет — const TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> CurSelectedItems = GetSelectedItems();
202 Вызывает Menu.BeginSection("CurveGroupActions", LOCTEXT("CurveGroupActionsHeading", "Curve Group Actions"))
203 Вызывает Menu.AddMenuEntry(Actions.CreateGroup)
205 Если (CurSelectedItems.Num() == 1 && CurSelectedItems[0]->IsGroup())
207   Вызывает Menu.AddMenuEntry(Actions.AddCurveToGroup)
210 Если (!CurSelectedItems.IsEmpty())
212   Вызывает Menu.AddMenuEntry(Actions.DeleteSelectedItems)
215 Если (!GetRootElements().IsEmpty())
217   Вызывает Menu.AddMenuEntry(Actions.ClearGroups)
219 Вызывает Menu.EndSection()
221 Вызывает Menu.BeginSection("CopyPasteActions", LOCTEXT("CopyPasteActionsHeading", "Copy/Paste Actions"))
223 Если (!RootElements.IsEmpty())
225   Вызывает Menu.AddMenuEntry(Actions.CopyCurveGroups)
228 Объявляет — TSharedPtr<FJsonObject> JsonObject;
229 Если (InputWidget->HasValidClipBoardData(TEXT("CurveGroups"), JsonObject))
231   Вызывает Menu.AddMenuEntry(Actions.PasteCurveGroups)
234 Вызывает Menu.EndSection()
236 Возвращает Menu.MakeWidget()
```

<a id="sym-81919"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCreateCurveGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 239 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCreateCurveGroup()
```

AST · строки 239–281

```
241 Объявляет — using namespace UE::MLDeformer;
243 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
244 Если (!SkelMesh)
246   Завершает вызов без значения
249 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
250 Объявляет — const UNeuralMorphInputInfo* InputInfo = Cast<const UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
251 Вызывает check(InputInfo)
253 Объявляет — TSharedPtr<SMLDeformerCurvePickerDialog> Dialog = SNew(SMLDeformerCurvePickerDialog) .SkeletalMesh(SkelMesh) .AllowMultiSelect(true) .IncludeList(InputInfo->GetCurveNames());
259 Вызывает Dialog->ShowModal()
261 Объявляет — const TArray<FName>& CurveNames = Dialog->GetPickedCurveNames();
262 Если (CurveNames.IsEmpty())
264   Завершает вызов без значения
267 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphCurveGroupsWidget"), LOCTEXT("CreateCurveGroupText", "Create Curve Group"), NeuralMorphModel);
268 Вызывает NeuralMorphModel->Modify()
270 Вызывает NeuralMorphModel->CurveGroups.AddDefaulted()
271 Объявляет — FNeuralMorphCurveGroup& CurveGroup = NeuralMorphModel->CurveGroups.Last();
272 Записывает в CurveGroup.GroupName значение EditorModel->GenerateUniqueCurveGroupName()
273 Перебор — for (const FName CurveName : CurveNames)
275   Вызывает CurveGroup.CurveNames.Add(CurveName)
278 Вызывает EditorModel->UpdateEditorInputInfo()
279 Вызывает RefreshTree(true)
280 Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81920"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 283 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems()
```

AST · строки 283–351

```
285 Объявляет — const TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> CurSelectedItems = GetSelectedItems();
287 Объявляет — TArray<int32> GroupsToRemove;
288 Объявляет — TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> SelectedGroups;
289 Объявляет — TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> SelectedCurves;
292 Перебор — for (const TSharedPtr<FNeuralMorphCurveGroupsTreeElement>& SelectedItem : CurSelectedItems)
294   Если (SelectedItem->IsGroup())
296     Вызывает SelectedGroups.Add(SelectedItem)
297     Вызывает GroupsToRemove.Add(SelectedItem->GroupIndex)
299   Иначе
301     Вызывает SelectedCurves.Add(SelectedItem)
305 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
307 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphCurveGroupsWidget"), LOCTEXT("RemoveCurveGroupItemsText", "Remove Curve Group Items"), NeuralMorphModel);
308 Вызывает NeuralMorphModel->Modify()
311 Если (!SelectedCurves.IsEmpty())
313   Перебор — for (const TSharedPtr<FNeuralMorphCurveGroupsTreeElement>& CurveItem : SelectedCurves)
315     Если (CurveItem.IsValid() && CurveItem->ParentGroup.IsValid())
317       Объявляет — TSharedPtr<FNeuralMorphCurveGroupsTreeElement> ParentGroup = CurveItem->ParentGroup.Pin();
319       Если (CurveItem->Name.IsNone())
322         Вызывает NeuralMorphModel->CurveGroups[ParentGroup->GroupIndex].CurveNames.RemoveAll( [](const FMLDeformerCurveReference& Item) { return Item.CurveName.IsNone(); })
328       Иначе
330         Вызывает NeuralMorphModel->CurveGroups[ParentGroup->GroupIndex].CurveNames.Remove(CurveItem->Name)
337 Если (!GroupsToRemove.IsEmpty())
339   Вызывает GroupsToRemove.Sort([](const int32& A, const int32& B){ return A > B; })
342   Перебор — for (const int32 Index : GroupsToRemove)
344     Вызывает NeuralMorphModel->CurveGroups.RemoveAt(Index)
348 Вызывает EditorModel->UpdateEditorInputInfo()
349 Вызывает RefreshTree(true)
350 Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81921"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems::__anone3df3c860102

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 324 · function

```
UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems::__anone3df3c860102(const FMLDeformerCurveReference& Item)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — []
325 Возвращает Item.CurveName.IsNone()
```

<a id="sym-81922"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems::__anone3df3c860202

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 339 · function

```
UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems::__anone3df3c860202(const int32& A, const int32& B)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — []
339 Возвращает A > B
```

<a id="sym-81923"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnClearCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 353 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnClearCurveGroups()
```

AST · строки 353–364

```
355 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
357 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphCurveGroupsWidget"), LOCTEXT("ClearCurveGroupText", "Clear Curve Groups"), NeuralMorphModel);
358 Вызывает NeuralMorphModel->Modify()
360 Вызывает NeuralMorphModel->CurveGroups.Empty()
361 Вызывает EditorModel->UpdateEditorInputInfo()
362 Вызывает RefreshTree(true)
363 Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81924"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnAddCurveToGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 366 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnAddCurveToGroup()
```

AST · строки 366–419

```
368 Объявляет — using namespace UE::MLDeformer;
370 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
371 Если (!SkelMesh)
373   Завершает вызов без значения
377 Вызывает check(GetSelectedItems().Num() == 1)
378 Объявляет — const int32 GroupIndex = GetSelectedItems()[0]->GroupIndex;
379 Вызывает check(GroupIndex != INDEX_NONE)
380 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
381 Объявляет — FNeuralMorphCurveGroup& CurveGroup = NeuralMorphModel->CurveGroups[GroupIndex];
382 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
383 Вызывает check(InputInfo)
386 Объявляет — TArray<FName> HighlightedCurves;
387 Вызывает HighlightedCurves.Reserve(CurveGroup.CurveNames.Num())
388 Перебор — for (const FMLDeformerCurveReference& CurveRef : CurveGroup.CurveNames)
390   Вызывает HighlightedCurves.Add(CurveRef.CurveName)
393 Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
394 Объявляет — TSharedPtr<SMLDeformerCurvePickerDialog> Dialog = SNew(SMLDeformerCurvePickerDialog) .SkeletalMesh(SkelMesh) .AllowMultiSelect(true) .HighlightCurveNames(HighlightedCurves) .HighlightCurveNamesColor(HighlightColor) .IncludeList(InputInfo->GetCurveNames());
402 Вызывает Dialog->ShowModal()
404 Объявляет — const TArray<FName>& CurveNames = Dialog->GetPickedCurveNames();
405 Если (!CurveNames.IsEmpty())
407   Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphCurveGroupsWidget"), LOCTEXT("AddCurveToGroupText", "Add Curves To Group"), NeuralMorphModel);
408   Вызывает NeuralMorphModel->Modify()
410   Перебор — for (const FName CurveName : CurveNames)
412     Вызывает CurveGroup.CurveNames.Add(CurveName)
415   Вызывает EditorModel->UpdateEditorInputInfo()
416   Вызывает RefreshTree(true)
417   Вызывает EditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81925"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::AddElement

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 421 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::AddElement(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> Element,TSharedPtr<FNeuralMorphCurveGroupsTreeElement> ParentElement)
```

AST · строки 421–432

```
423 Если (!ParentElement)
425   Вызывает RootElements.Add(Element)
427 Иначе
429   Вызывает ParentElement->Children.Add(Element)
430   Записывает в Element->ParentGroup значение ParentElement->AsWeak()
```

<a id="sym-81926"></a>

## UE::NeuralMorphModel::FNeuralMorphCurveGroupsTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 434 · function

```
TSharedRef<ITableRow> UE::NeuralMorphModel::FNeuralMorphCurveGroupsTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FNeuralMorphCurveGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphCurveGroupsWidget> InTreeWidget)
```

Возвращает результат SNew с аргументами SNeuralMorphCurveGroupsTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает SNew(SNeuralMorphCurveGroupsTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget)
```

<a id="sym-81927"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 439 · function

```
TSharedRef<ITableRow> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::MakeTableRowWidget(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 439–442

```
441 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-81928"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 444 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::HandleGetChildrenForTree(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> InItem,TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> & OutChildren)
```

AST · строки 444–447

```
446 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-81929"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::UpdateTreeElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 449 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::UpdateTreeElements()
```

AST · строки 449–500

```
451 Вызывает RootElements.Reset()
453 Объявляет — const FLinearColor ErrorColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.ErrorColor");
455 Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
457 Объявляет — const int32 NumGroups = NeuralMorphModel->GetCurveGroups().Num();
458 Цикл — for (int32 CurveGroupIndex = 0; CurveGroupIndex < NumGroups; ++CurveGroupIndex)
460   Объявляет — const FNeuralMorphCurveGroup& CurveGroup = NeuralMorphModel->GetCurveGroups()[CurveGroupIndex];
461   Объявляет — bool bGroupHasError = false;
463   Перебор — for (const FMLDeformerCurveReference& CurveRef : CurveGroup.CurveNames)
465     Если (!CurveRef.CurveName.IsValid() || CurveRef.CurveName.IsNone())
467       Записывает в bGroupHasError значение true
468       Выходит из ближайшего цикла или switch — break;
473   Объявляет — TSharedPtr<FNeuralMorphCurveGroupsTreeElement> GroupElement = MakeShared<FNeuralMorphCurveGroupsTreeElement>();
474   Записывает в GroupElement->Name значение CurveGroup.GroupName
475   Записывает в GroupElement->TextColor значение bGroupHasError ? FSlateColor(ErrorColor) : FSlateColor::UseForeground()
476   Записывает в GroupElement->GroupIndex значение CurveGroupIndex
477   Вызывает AddElement(GroupElement, nullptr)
478   Вызывает SetItemExpansion(GroupElement, true)
481   Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveGroup.CurveNames.Num(); ++CurveIndex)
483     Объявляет — const FName CurveName = CurveGroup.CurveNames[CurveIndex].CurveName;
484     Объявляет — const bool bCurveHasError = !EditorModel->GetEditorInputInfo()->GetCurveNames().Contains(CurveName);
486     Объявляет — TSharedPtr<FNeuralMorphCurveGroupsTreeElement> ItemElement = MakeShared<FNeuralMorphCurveGroupsTreeElement>();
487     Записывает в ItemElement->Name значение CurveName
488     Записывает в ItemElement->TextColor значение bCurveHasError ? FSlateColor(ErrorColor) : FSlateColor::UseForeground()
489     Записывает в ItemElement->GroupCurveIndex значение CurveIndex
490     Вызывает AddElement(ItemElement, GroupElement)
492     Обновляет bGroupHasError операцией |= с bCurveHasError
495   Если (bGroupHasError)
497     Записывает в GroupElement->TextColor значение FSlateColor(ErrorColor)
```

<a id="sym-81930"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnKeyDown

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 502 · function

```
FReply UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 502–511

```
504 Объявляет — TSharedPtr<FUICommandList> CommandList = StaticCastSharedPtr<SNeuralMorphInputWidget>(InputWidget)->GetCurveGroupsCommandList();
505 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
507   Возвращает FReply::Handled()
510 Возвращает STreeView<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>>::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-81931"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::RefreshTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 513 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::RefreshTree(bool bBroadcastPropertyChanged)
```

AST · строки 513–528

```
515 Если (bBroadcastPropertyChanged)
517   Объявляет — UNeuralMorphModel* NeuralMorphModel = EditorModel->GetNeuralMorphModel();
518   Вызывает BroadcastModelPropertyChanged(GET_MEMBER_NAME_CHECKED(UNeuralMorphModel, CurveGroups))
521 Вызывает UpdateTreeElements()
523 Объявляет — FNeuralMorphEditorModel* NeuralMorphEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
524 Записывает в SectionTitle значение FText::Format(FTextFormat(LOCTEXT("CurveGroupsSectionTitle", "Curve Groups ({0})")), NeuralMorphEditorModel->GetNeuralMorphModel()->CurveGroups.Num())
527 Вызывает RequestTreeRefresh()
```

<a id="sym-81932"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 530 · function

```
TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextWidget() const
```

AST · строки 530–533

```
532 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-81933"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::Construct

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 535 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FNeuralMorphCurveGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphCurveGroupsWidget> InTreeView)
```

AST · строки 535–557

```
537 Записывает в WeakTreeElement значение InTreeElement
539 Вызывает STableRow<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>>::Construct ( STableRow<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>>::FArguments() .ShowWires(true) .Content() [ SNew(STextBlock) .Text(this, &SNeuralMorphCurveGroupsTreeRowWidget::GetName) .ColorAndOpacity_Lambda ( [this]() { return WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground(); } ) ], OwnerTable )
```

<a id="sym-81934"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::Construct::__anone3df3c860302

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 550 · function

```
UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::Construct::__anone3df3c860302()
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [this]
551 Возвращает WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-81935"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::GetName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 559 · function

```
FText UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::GetName() const
```

AST · строки 559–566

```
561 Если (WeakTreeElement.IsValid())
563   Возвращает FText::FromName(WeakTreeElement.Pin()->Name)
565 Возвращает FText()
```

<a id="sym-81936"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 568 · function

```
bool UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

AST · строки 568–582

```
570 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
572 Объявляет — FProperty* Property = Model->GetClass()->FindPropertyByName(PropertyName);
573 Если (Property == nullptr)
575   Вызывает UE_LOGF(LogNeuralMorphModel, Error, "Failed to find property '%ls' in class '%ls'", *PropertyName.ToString(), *Model->GetName())
576   Возвращает false
579 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::ValueSet);
580 Вызывает Model->PostEditChangeProperty(Event)
581 Возвращает true
```

<a id="sym-81937"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetNumSelectedGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 584 · function

```
int32 UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetNumSelectedGroups() const
```

AST · строки 584–595

```
586 Объявляет — int32 NumSelectedGroups = 0;
587 Перебор — for (const TSharedPtr<FNeuralMorphCurveGroupsTreeElement>& Item : SelectedItems)
589   Если (Item->IsGroup())
591     Операция — NumSelectedGroups++
594 Возвращает NumSelectedGroups
```

<a id="sym-81938"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetSectionTitle

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 597 · function

```
FText UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetSectionTitle() const
```

AST · строки 597–600

```
599 Возвращает SectionTitle
```

<a id="sym-81939"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::Refresh

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 602 · function

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::Refresh(bool bBroadcastPropertyChanged)
```

Передаёт управление RefreshTree с аргументами bBroadcastPropertyChanged. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает RefreshTree(bBroadcastPropertyChanged)
```

<a id="sym-81940"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetInputWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 607 · function

```
TSharedPtr<UE::MLDeformer::SMLDeformerInputWidget> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetInputWidget() const
```

AST · строки 607–610

```
609 Возвращает InputWidget
```

<a id="sym-81941"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetRootElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphCurveGroupsWidget.cpp, строка 612 · function

```
const TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> & UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetRootElements() const
```

Границы Ctags · строки 612–615

```
614 Возвращает RootElements
```

<a id="sym-81942"></a>

## UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::FNeuralMorphInputWidgetCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 38 · function

```
UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::FNeuralMorphInputWidgetCommands()
```

AST · строки 38–45

```
39 Инициализирует — : TCommands<FNeuralMorphInputWidgetCommands> ( "Neural Morph Input Widget", NSLOCTEXT("NeuralMorphInputWidget", "NeuralMorphInputWidgetDesc", "Neural Morph Input Widget"), NAME_None, FMLDeformerEditorStyle::Get().GetStyleSetName())
44 Пустое тело функции.
```

<a id="sym-81943"></a>

## UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 47 · function

```
void UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::RegisterCommands()
```

AST · строки 47–61

```
50 Вызывает UI_COMMAND(ResetAllBoneMasks, "Reset All Bone Masks", "Reset all masks for every bone in the input list.", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(ResetSelectedBoneMasks, "Reset Selected Bone Masks", "Reset the masks for all selected bones.", EUserInterfaceActionType::Button, FInputChord())
52 Вызывает UI_COMMAND(ExpandSelectedBoneMasks, "Edit Bone Mask", "Specify which bones to include inside the mask.", EUserInterfaceActionType::Button, FInputChord())
55 Вызывает UI_COMMAND(ResetAllBoneGroupMasks, "Reset All Bone Group Masks", "Reset all masks for every bone group.", EUserInterfaceActionType::Button, FInputChord())
56 Вызывает UI_COMMAND(ResetSelectedBoneGroupMasks, "Reset Selected Bone Group Masks", "Reset the masks for all selected bone groups.", EUserInterfaceActionType::Button, FInputChord())
57 Вызывает UI_COMMAND(ExpandSelectedBoneGroupMasks, "Edit Group Mask", "Specify which bones to include inside the mask for this group.", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(ConfigureBoneMask, "Configure Mask", "Configure settings specific to the bone masking.", EUserInterfaceActionType::Button, FInputChord())
60 Вызывает UI_COMMAND(ConfigureBoneGroupMask, "Configure Mask", "Configure settings specific to the bone group masking.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-81944"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::BindCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 63 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::BindCommands()
```

AST · строки 63–82

```
65 Объявляет — const FNeuralMorphInputWidgetCommands& Commands = FNeuralMorphInputWidgetCommands::Get();
67 Если (InputBonesWidget.IsValid())
69   Вызывает BonesCommandList->MapAction(Commands.ResetAllBoneMasks, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ResetAllBoneMasks))
70   Вызывает BonesCommandList->MapAction(Commands.ResetSelectedBoneMasks, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ResetSelectedBoneMasks))
71   Вызывает BonesCommandList->MapAction(Commands.ExpandSelectedBoneMasks, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ExpandBoneMasks))
72   Вызывает BonesCommandList->MapAction(Commands.ConfigureBoneMask, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ConfigureBoneMask))
75 Если (BoneGroupsWidget.IsValid())
77   Вызывает BoneGroupsCommandList->MapAction(Commands.ResetAllBoneGroupMasks, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ResetAllBoneGroupMasks))
78   Вызывает BoneGroupsCommandList->MapAction(Commands.ResetSelectedBoneGroupMasks, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ResetSelectedBoneGroupMasks))
79   Вызывает BoneGroupsCommandList->MapAction(Commands.ExpandSelectedBoneGroupMasks, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ExpandBoneGroupMasks))
80   Вызывает BoneGroupsCommandList->MapAction(Commands.ConfigureBoneGroupMask, FExecuteAction::CreateSP(this, &SNeuralMorphInputWidget::ConfigureBoneGroupMask))
```

<a id="sym-81945"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::Construct

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 84 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::Construct(const FArguments & InArgs)
```

AST · строки 84–102

```
86 Объявляет — SMLDeformerInputWidget::FArguments SuperArgs;
87 Вызывает SuperArgs.EditorModel(InArgs._EditorModel)
89 Вызывает SMLDeformerInputWidget::Construct(SuperArgs)
91 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
92 Если (NeuralEditorModel->GetNeuralMorphModel()->GetModelMode() == ENeuralMorphMode::Local)
94   Вызывает AddSectionSeparator()
95   Вызывает CreateBoneGroupsSection()
97   Вызывает AddSectionSeparator()
98   Вызывает CreateCurveGroupsSection()
101 Вызывает BindCommands()
```

<a id="sym-81946"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::Refresh

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 104 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::Refresh()
```

AST · строки 104–117

```
106 Вызывает SMLDeformerInputWidget::Refresh()
108 Если (BoneGroupsWidget.IsValid())
110   Вызывает BoneGroupsWidget->Refresh()
113 Если (CurveGroupsWidget.IsValid())
115   Вызывает CurveGroupsWidget->Refresh()
```

<a id="sym-81947"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 119 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneMasks()
```

AST · строки 119–139

```
121 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
122 Если (!SkelMesh)
124   Завершает вызов без значения
128 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
130 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
131 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("ResetAllBoneMaskText", "Reset All Bone Masks"), NeuralMorphModel);
132 Вызывает NeuralMorphModel->Modify()
134 Записывает в HierarchyDepth значение 1
135 Вызывает NeuralEditorModel->GenerateBoneMaskInfos(HierarchyDepth)
136 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
138 Вызывает InputBonesWidget->Refresh()
```

<a id="sym-81948"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 141 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneMasks()
```

AST · строки 141–179

```
143 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
144 Если (!SkelMesh)
146   Завершает вызов без значения
149 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
150 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
151 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("ResetSelectedBoneMaskText", "Reset Selected Bone Masks"), NeuralMorphModel);
152 Вызывает NeuralMorphModel->Modify()
155 Вызывает check(InputBonesWidget.IsValid())
156 Вызывает check(InputBonesWidget->GetTreeWidget().IsValid())
157 Объявляет — TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> SelectedItems = InputBonesWidget->GetTreeWidget()->GetSelectedItems();
159 Объявляет — UNeuralMorphInputInfo* EditorInputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
160 Вызывает check(EditorInputInfo)
163 Записывает в HierarchyDepth значение 1
164 Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& Item : SelectedItems)
166   Вызывает check(Item.IsValid())
167   Объявляет — const FName SelectedInputBoneName = Item->Name;
170   Объявляет — const int32 BoneIndex = EditorInputInfo->GetBoneNames().Find(SelectedInputBoneName);
171   Вызывает check(BoneIndex != INDEX_NONE)
172   Вызывает NeuralEditorModel->GenerateBoneMaskInfo(BoneIndex, HierarchyDepth)
176 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
178 Вызывает InputBonesWidget->Refresh()
```

<a id="sym-81949"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 181 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneMasks()
```

AST · строки 181–259

```
183 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
184 Если (!SkelMesh)
186   Завершает вызов без значения
189 Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
192 Вызывает check(InputBonesWidget.IsValid())
193 Вызывает check(InputBonesWidget->GetTreeWidget().IsValid())
194 Объявляет — TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> SelectedItems = InputBonesWidget->GetTreeWidget()->GetSelectedItems();
197 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
198 Объявляет — UNeuralMorphInputInfo* EditorInputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
199 Вызывает check(EditorInputInfo)
200 Объявляет — TArray<FName> HighlightedBones;
201 Если (SelectedItems.Num() == 1)
203   Вызывает check(SelectedItems[0].IsValid())
204   Объявляет — const FName BoneName = SelectedItems[0]->Name;
205   Объявляет — const FMLDeformerMaskInfo* MaskInfo = NeuralEditorModel->GetNeuralMorphModel()->BoneMaskInfoMap.Find(BoneName);
206   Если (MaskInfo)
208     Записывает в HighlightedBones значение MaskInfo->BoneNames
213 Объявляет — TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(&SkelMesh->GetRefSkeleton()) .AllowMultiSelect(true) .HighlightBoneNamesColor(FSlateColor(HighlightColor)) .HighlightBoneNames(HighlightedBones) .InitialSelectedBoneNames(HighlightedBones);
221 Вызывает Dialog->ShowModal()
224 Объявляет — const TArray<FName>& PickedBoneNames = Dialog->GetPickedBoneNames();
225 Если (!PickedBoneNames.IsEmpty())
227   Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
228   Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("EditBoneMaskText", "Edit Bone Mask"), NeuralMorphModel);
229   Вызывает NeuralMorphModel->Modify()
232   Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& Item : SelectedItems)
234     Вызывает check(Item.IsValid())
235     Объявляет — const FName SelectedInputBoneName = Item->Name;
238     Объявляет — const int32 BoneIndex = EditorInputInfo->GetBoneNames().Find(SelectedInputBoneName);
239     Вызывает check(BoneIndex != INDEX_NONE)
240     Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneMaskInfoMap.Find(SelectedInputBoneName);
241     Если (MaskInfo == nullptr)
243       Записывает в MaskInfo значение &NeuralMorphModel->BoneMaskInfoMap.Add(SelectedInputBoneName, FMLDeformerMaskInfo())
246     Вызывает check(MaskInfo)
247     Вызывает MaskInfo->BoneNames.Reset()
248     Перебор — for (const FName PickedBoneName : PickedBoneNames)
250       Вызывает MaskInfo->BoneNames.AddUnique(PickedBoneName)
255   Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
257   Вызывает InputBonesWidget->Refresh()
```

<a id="sym-81950"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneGroupMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 261 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneGroupMasks()
```

AST · строки 261–279

```
263 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
264 Если (!SkelMesh)
266   Завершает вызов без значения
269 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
270 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
271 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("ConfigureBoneMaskText", "Configure Bone Mask"), NeuralMorphModel);
272 Вызывает NeuralMorphModel->Modify()
274 Записывает в HierarchyDepth значение 1
275 Вызывает NeuralEditorModel->GenerateBoneGroupMaskInfos(HierarchyDepth)
276 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
278 Вызывает InputBonesWidget->Refresh()
```

<a id="sym-81951"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneGroupMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 281 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneGroupMasks()
```

AST · строки 281–318

```
283 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
284 Если (!SkelMesh)
286   Завершает вызов без значения
290 Вызывает check(BoneGroupsWidget.IsValid())
291 Объявляет — TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> SelectedItems = BoneGroupsWidget->GetSelectedItems();
293 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
294 Объявляет — UNeuralMorphInputInfo* EditorInputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
295 Вызывает check(EditorInputInfo)
297 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
298 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("ResetSelectedBoneGroupMask", "Reset Selected Bone Group Mask"), NeuralMorphModel);
299 Вызывает NeuralMorphModel->Modify()
302 Записывает в HierarchyDepth значение 1
303 Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& Item : SelectedItems)
305   Вызывает check(Item.IsValid())
306   Если (Item->IsGroup())
308     Объявляет — const int32 BoneGroupIndex = Item->GroupIndex;
309     Вызывает check(BoneGroupIndex != INDEX_NONE)
310     Вызывает NeuralEditorModel->GenerateBoneGroupMaskInfo(BoneGroupIndex, HierarchyDepth)
315 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
317 Вызывает InputBonesWidget->Refresh()
```

<a id="sym-81952"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneGroupMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 320 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneGroupMasks()
```

AST · строки 320–411

```
322 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
323 Если (!SkelMesh)
325   Завершает вызов без значения
328 Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
331 Вызывает check(BoneGroupsWidget.IsValid())
332 Объявляет — TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> SelectedItems = BoneGroupsWidget->GetSelectedItems();
335 Объявляет — int32 NumSelectedGroups = 0;
336 Объявляет — TSharedPtr<FNeuralMorphBoneGroupsTreeElement> LastSelectedGroup;
337 Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& Item : SelectedItems)
339   Если (Item->IsGroup())
341     Записывает в LastSelectedGroup значение Item
342     Операция — NumSelectedGroups++
347 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
348 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
349 Объявляет — UNeuralMorphInputInfo* EditorInputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
350 Вызывает check(EditorInputInfo)
351 Объявляет — TArray<FName> HighlightedBones;
352 Если (LastSelectedGroup.IsValid() && NumSelectedGroups == 1)
354   Вызывает check(LastSelectedGroup->IsGroup())
355   Объявляет — const int32 GroupIndex = LastSelectedGroup->GroupIndex;
356   Вызывает check(GroupIndex!= INDEX_NONE)
357   Объявляет — const FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneGroupMaskInfoMap.Find(LastSelectedGroup->Name);
358   Если (MaskInfo)
360     Записывает в HighlightedBones значение MaskInfo->BoneNames
365 Объявляет — TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(&SkelMesh->GetRefSkeleton()) .AllowMultiSelect(true) .HighlightBoneNamesColor(FSlateColor(HighlightColor)) .HighlightBoneNames(HighlightedBones) .InitialSelectedBoneNames(HighlightedBones);
373 Вызывает Dialog->ShowModal()
376 Объявляет — const TArray<FName>& PickedBoneNames = Dialog->GetPickedBoneNames();
377 Если (!PickedBoneNames.IsEmpty())
379   Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("EditBoneGroupMaskText", "Edit Bone Group Mask"), NeuralMorphModel);
380   Вызывает NeuralMorphModel->Modify()
383   Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& Item : SelectedItems)
385     Вызывает check(Item.IsValid())
387     Если (!Item->IsGroup())
389       Переходит к следующей итерации — continue;
393     Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneGroupMaskInfoMap.Find(Item->Name);
394     Если (MaskInfo == nullptr)
396       Записывает в MaskInfo значение &NeuralMorphModel->BoneGroupMaskInfoMap.Add(Item->Name, FMLDeformerMaskInfo())
398     Вызывает check(MaskInfo)
399     Вызывает MaskInfo->BoneNames.Reset()
400     Перебор — for (const FName PickedBoneName : PickedBoneNames)
402       Вызывает MaskInfo->BoneNames.AddUnique(PickedBoneName)
407   Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
409   Вызывает InputBonesWidget->Refresh()
```

<a id="sym-81953"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 413 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 413–463

```
415 Объявляет — UNeuralMorphModel* NeuralMorphModel = Cast<UNeuralMorphModel>(EditorModel->GetModel());
416 Если (NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local)
418   Завершает вызов без значения
421 Вызывает MenuBuilder.BeginSection("BoneMaskActions", LOCTEXT("BoneMaskActionsHeading", "Bone Masks"))
423 Объявляет — const FNeuralMorphInputWidgetCommands& Commands = FNeuralMorphInputWidgetCommands::Get();
426 Объявляет — bool bHasNonGeneratedMask = false;
427 Объявляет — const int32 NumSelectedItems = InputBonesWidget->GetTreeWidget()->GetNumItemsSelected();
428 Объявляет — const TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> SelectedItems = InputBonesWidget->GetTreeWidget()->GetSelectedItems();
429 Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& Item : SelectedItems)
431   Если (!Item.IsValid())
433     Переходит к следующей итерации — continue;
436   Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneMaskInfoMap.Find(Item->Name);
437   Если (MaskInfo && MaskInfo->MaskMode != EMLDeformerMaskingMode::Generated)
439     Записывает в bHasNonGeneratedMask значение true
443 Если (NumSelectedItems > 0)
445   Если (!bHasNonGeneratedMask)
447     Вызывает MenuBuilder.AddMenuEntry(Commands.ExpandSelectedBoneMasks)
448     Вызывает MenuBuilder.AddMenuEntry(Commands.ResetSelectedBoneMasks)
451   Если (NumSelectedItems == 1)
453     Если (!bHasNonGeneratedMask)
455       Вызывает MenuBuilder.AddMenuSeparator()
457     Вызывает MenuBuilder.AddMenuEntry(Commands.ConfigureBoneMask)
460 Вызывает MenuBuilder.EndSection()
```

<a id="sym-81954"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesPlusIconMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 465 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesPlusIconMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 465–483

```
467 Объявляет — UNeuralMorphModel* NeuralMorphModel = Cast<UNeuralMorphModel>(EditorModel->GetModel());
468 Если (NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local)
470   Завершает вызов без значения
473 Вызывает MenuBuilder.BeginSection("BoneMaskPlusIconActions", LOCTEXT("BoneMaskActionsPlusIconHeading", "Bone Masks"))
475 Объявляет — const FNeuralMorphInputWidgetCommands& Commands = FNeuralMorphInputWidgetCommands::Get();
476 Объявляет — const int32 NumItems = InputBonesWidget->GetTreeWidget()->GetNumItemsBeingObserved();
477 Если (NumItems > 0)
479   Вызывает MenuBuilder.AddMenuEntry(Commands.ResetAllBoneMasks)
482 Вызывает MenuBuilder.EndSection()
```

<a id="sym-81955"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnClearInputBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 485 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnClearInputBones()
```

AST · строки 485–492

```
487 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
488 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
489 Вызывает NeuralMorphModel->BoneMaskInfoMap.Empty()
490 Вызывает NeuralMorphModel->BoneGroupMaskInfoMap.Empty()
491 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81956"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 494 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputBones(const TArray<FName> & Names)
```

AST · строки 494–511

```
496 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
497 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
499 Перебор — for (const FName Name : Names)
501   Вызывает NeuralMorphModel->BoneMaskInfoMap.Remove(Name)
504   Перебор — for (auto& MaskInfo : NeuralMorphModel->BoneGroupMaskInfoMap)
506     Вызывает MaskInfo.Value.BoneNames.Remove(Name)
510 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81957"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 513 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputCurves(const TArray<FName> & Names)
```

AST · строки 513–518

```
515 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
516 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
517 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81958"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 520 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 520–564

```
522 Объявляет — UNeuralMorphModel* NeuralMorphModel = Cast<UNeuralMorphModel>(EditorModel->GetModel());
523 Если (NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local)
525   Завершает вызов без значения
528 Вызывает MenuBuilder.BeginSection("BoneGroupMaskActions", LOCTEXT("BoneGroupMaskActionsHeading", "Bone Group Masks"))
530 Объявляет — const FNeuralMorphInputWidgetCommands& Commands = FNeuralMorphInputWidgetCommands::Get();
531 Если (BoneGroupsWidget->GetNumSelectedGroups() > 0)
533   Объявляет — TSharedPtr<FNeuralMorphBoneGroupsTreeElement> LastSelectedGroup;
534   Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& Item : BoneGroupsWidget->GetSelectedItems())
536     Если (Item->IsGroup())
538       Записывает в LastSelectedGroup значение Item
541   Вызывает check(LastSelectedGroup.IsValid())
543   Объявляет — bool bIsNonGeneratedMask = false;
544   Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralMorphModel->BoneGroupMaskInfoMap.Find(LastSelectedGroup->Name);
545   Если (MaskInfo && MaskInfo->MaskMode != EMLDeformerMaskingMode::Generated)
547     Записывает в bIsNonGeneratedMask значение true
550   Если (BoneGroupsWidget->GetNumSelectedGroups() == 1)
552     Если (!bIsNonGeneratedMask)
554       Вызывает MenuBuilder.AddMenuEntry(Commands.ExpandSelectedBoneGroupMasks)
555       Вызывает MenuBuilder.AddMenuEntry(Commands.ResetSelectedBoneGroupMasks)
556       Вызывает MenuBuilder.AddMenuSeparator()
559     Вызывает MenuBuilder.AddMenuEntry(Commands.ConfigureBoneGroupMask)
563 Вызывает MenuBuilder.EndSection()
```

<a id="sym-81959"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsPlusIconMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 566 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsPlusIconMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 566–584

```
568 Объявляет — UNeuralMorphModel* NeuralMorphModel = Cast<UNeuralMorphModel>(EditorModel->GetModel());
569 Если (NeuralMorphModel->GetModelMode() != ENeuralMorphMode::Local)
571   Завершает вызов без значения
574 Вызывает MenuBuilder.BeginSection("BoneGroupMaskPlusIconActions", LOCTEXT("BoneGroupMaskPlusIconActionsHeading", "Bone Group Masks"))
576 Объявляет — const FNeuralMorphInputWidgetCommands& Commands = FNeuralMorphInputWidgetCommands::Get();
577 Объявляет — const int32 NumItems = BoneGroupsWidget->GetNumItemsBeingObserved();
578 Если (NumItems > 0)
580   Вызывает MenuBuilder.AddMenuEntry(Commands.ResetAllBoneGroupMasks)
583 Вызывает MenuBuilder.EndSection()
```

<a id="sym-81960"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowBoneGroupsManageContextMenu

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 586 · function

```
FReply UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowBoneGroupsManageContextMenu()
```

AST · строки 586–614

```
588 Объявляет — const FNeuralMorphBoneGroupsCommands& Actions = FNeuralMorphBoneGroupsCommands::Get();
589 Объявляет — FMenuBuilder Menu(true, BoneGroupsCommandList);
591 Вызывает Menu.BeginSection("BoneGroupManagementActions", LOCTEXT("BoneGroupManagementActionsHeading", "Bone Group Management"))
593 Вызывает Menu.AddMenuEntry(Actions.CreateGroup)
595 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
596 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
597 Если (!InputInfo->GetBoneGroups().IsEmpty())
599   Вызывает Menu.AddMenuEntry(Actions.ClearGroups)
602 Вызывает Menu.EndSection()
604 Вызывает AddInputBoneGroupsPlusIconMenuItems(Menu)
606 Вызывает FSlateApplication::Get().PushMenu( this->AsShared(), FWidgetPath(), Menu.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TopMenu))
613 Возвращает FReply::Handled()
```

<a id="sym-81961"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateBoneGroupsSection

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 616 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateBoneGroupsSection()
```

AST · строки 616–639

```
618 Записывает в BoneGroupsCommandList значение MakeShared<FUICommandList>()
620 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
622 Объявляет — const TSharedPtr<SWidget> MainWidget = SNew(SVerticalBox) +SVerticalBox::Slot() .MinHeight(75.0f) [ SAssignNew(BoneGroupsWidget, SNeuralMorphBoneGroupsWidget) .EditorModel(NeuralEditorModel) .InputWidget(SharedThis(this)) ];
632 Объявляет — FSectionInfo SectionInfo;
633 Записывает в SectionInfo.SectionTitle значение TAttribute<FText>::CreateSP(BoneGroupsWidget.Get(), &SNeuralMorphBoneGroupsWidget::GetSectionTitle)
634 Записывает в SectionInfo.PlusButtonPressed значение FOnClicked::CreateSP(this, &SNeuralMorphInputWidget::ShowBoneGroupsManageContextMenu)
635 Записывает в SectionInfo.PlusButtonTooltip значение LOCTEXT("BonesGroupsPlusButtonTooltip", "Manage bone groups.")
636 Вызывает AddSection(MainWidget, SectionInfo)
638 Вызывает BoneGroupsWidget->BindCommands(BoneGroupsCommandList)
```

<a id="sym-81962"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowCurveGroupsManageContextMenu

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 641 · function

```
FReply UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowCurveGroupsManageContextMenu()
```

AST · строки 641–668

```
643 Объявляет — const FNeuralMorphCurveGroupsCommands& Actions = FNeuralMorphCurveGroupsCommands::Get();
645 Объявляет — FMenuBuilder Menu(true, CurveGroupsCommandList);
647 Вызывает Menu.BeginSection("CurveGroupManagementActions", LOCTEXT("CurveGroupManagementActionsHeading", "Curve Group Management"))
649 Вызывает Menu.AddMenuEntry(Actions.CreateGroup)
651 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
652 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(EditorModel->GetEditorInputInfo());
653 Если (!InputInfo->GetCurveGroups().IsEmpty())
655   Вызывает Menu.AddMenuEntry(Actions.ClearGroups)
658 Вызывает Menu.EndSection()
660 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), Menu.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TopMenu))
667 Возвращает FReply::Handled()
```

<a id="sym-81963"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateCurveGroupsSection

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 671 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateCurveGroupsSection()
```

AST · строки 671–694

```
673 Записывает в CurveGroupsCommandList значение MakeShared<FUICommandList>()
675 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
677 Объявляет — const TSharedPtr<SWidget> MainWidget = SNew(SVerticalBox) +SVerticalBox::Slot() .MinHeight(75.0f) [ SAssignNew(CurveGroupsWidget, SNeuralMorphCurveGroupsWidget) .EditorModel(NeuralEditorModel) .InputWidget(SharedThis(this)) ];
687 Объявляет — FSectionInfo SectionInfo;
688 Записывает в SectionInfo.SectionTitle значение TAttribute<FText>::CreateSP(CurveGroupsWidget.Get(), &SNeuralMorphCurveGroupsWidget::GetSectionTitle)
689 Записывает в SectionInfo.PlusButtonPressed значение FOnClicked::CreateSP(this, &SNeuralMorphInputWidget::ShowCurveGroupsManageContextMenu)
690 Записывает в SectionInfo.PlusButtonTooltip значение LOCTEXT("CurveGroupsPlusButtonTooltip", "Manage curve groups.")
691 Вызывает AddSection(MainWidget, SectionInfo)
693 Вызывает CurveGroupsWidget->BindCommands(CurveGroupsCommandList)
```

<a id="sym-81964"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBone

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 696 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBone(FName BoneName)
```

AST · строки 696–705

```
698 Если (!BoneName.IsNone())
700   Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
701   Объявляет — const int32 MaskVizItemIndex = NeuralEditorModel->GetEditorInputInfo()->GetBoneNames().Find(BoneName);
702   Вызывает NeuralEditorModel->SetMaskVisualizationItemIndex(MaskVizItemIndex)
703   Вызывает ClearSelectionForAllWidgetsExceptThis(InputBonesWidget->GetTreeWidget())
```

<a id="sym-81965"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurve

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 707 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurve(FName CurveName)
```

AST · строки 707–725

```
709 Если (!CurveName.IsNone())
711   Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
712   Объявляет — const UNeuralMorphInputInfo* InputInfo = Cast<const UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
713   Объявляет — int32 MaskVizItemIndex = InputInfo->GetCurveNames().Find(CurveName);
714   Если (MaskVizItemIndex != INDEX_NONE)
716     Обновляет MaskVizItemIndex операцией += с InputInfo->GetBoneNames().Num()
718   Иначе
720     Записывает в MaskVizItemIndex значение INDEX_NONE
722   Вызывает NeuralEditorModel->SetMaskVisualizationItemIndex(MaskVizItemIndex)
723   Вызывает ClearSelectionForAllWidgetsExceptThis(InputCurvesWidget->GetListWidget())
```

<a id="sym-81966"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBoneGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 727 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBoneGroup(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> Element)
```

AST · строки 727–756

```
729 Если (!Element.IsValid())
731   Завершает вызов без значения
734 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
735 Объявляет — const UNeuralMorphInputInfo* InputInfo = Cast<const UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
737 Объявляет — const FName GroupName = Element->IsGroup() ? Element->Name : Element->ParentGroup.Pin()->Name;
738 Объявляет — int32 MaskVizItemIndex = INDEX_NONE;
739 Если (GroupName.IsValid() && !GroupName.IsNone())
743   Цикл — for (int32 Index = 0; Index < InputInfo->GetBoneGroups().Num(); ++Index)
745     Объявляет — const FNeuralMorphBoneGroup& BoneGroup = InputInfo->GetBoneGroups()[Index];
746     Если (BoneGroup.GroupName == GroupName)
748       Записывает в MaskVizItemIndex значение InputInfo->GetBoneNames().Num() + InputInfo->GetCurveNames().Num() + Index
749       Выходит из ближайшего цикла или switch — break;
754 Вызывает NeuralEditorModel->SetMaskVisualizationItemIndex(MaskVizItemIndex)
755 Вызывает ClearSelectionForAllWidgetsExceptThis(BoneGroupsWidget)
```

<a id="sym-81967"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurveGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 758 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurveGroup(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> Element)
```

AST · строки 758–787

```
760 Если (!Element.IsValid())
762   Завершает вызов без значения
765 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
766 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
768 Объявляет — const FName GroupName = Element->IsGroup() ? Element->Name : Element->ParentGroup.Pin()->Name;
769 Объявляет — int32 MaskVizItemIndex = INDEX_NONE;
770 Если (GroupName.IsValid() && !GroupName.IsNone())
774   Цикл — for (int32 Index = 0; Index < InputInfo->GetCurveGroups().Num(); ++Index)
776     Объявляет — const FNeuralMorphCurveGroup& CurveGroup = InputInfo->GetCurveGroups()[Index];
777     Если (CurveGroup.GroupName == GroupName)
779       Записывает в MaskVizItemIndex значение InputInfo->GetBoneNames().Num() + InputInfo->GetCurveNames().Num() + InputInfo->GetBoneGroups().Num() + Index
780       Выходит из ближайшего цикла или switch — break;
785 Вызывает NeuralEditorModel->SetMaskVisualizationItemIndex(MaskVizItemIndex)
786 Вызывает ClearSelectionForAllWidgetsExceptThis(CurveGroupsWidget)
```

<a id="sym-81968"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ClearSelectionForAllWidgetsExceptThis

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 789 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ClearSelectionForAllWidgetsExceptThis(TSharedPtr<SWidget> ExceptThisWidget)
```

AST · строки 789–802

```
791 Вызывает SMLDeformerInputWidget::ClearSelectionForAllWidgetsExceptThis(ExceptThisWidget)
793 Если (BoneGroupsWidget.IsValid() && ExceptThisWidget != BoneGroupsWidget)
795   Вызывает BoneGroupsWidget->ClearSelection()
798 Если (CurveGroupsWidget.IsValid() && ExceptThisWidget != CurveGroupsWidget)
800   Вызывает CurveGroupsWidget->ClearSelection()
```

<a id="sym-81969"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 804 · function

```
TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget()
```

AST · строки 804–845

```
806 Объявляет — const FText Tooltip = LOCTEXT("HierarchyDepthTooltip", "The hierarchy depth represents how many bones up and down the hierarchy to include in the mask.\n" \ "A value of 1 will generate a mask that includes the parent and child bones.\n" \ "A value of 2 will generate a mask that includes the parent and child bones, as well as the parent and child bones of those.\n" \ "You want to make sure the mask is never too small, as that will lead to visual errors.\n" \ "The disadvantage of a too large mask is that you can get deformations in unwanted areas and it can use more memory at runtime.");
813 Записывает в HierarchyDepth значение 1
815 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("MaskHierarchyDepthLabel", "Mask Hierarchy Depth:")) .ToolTipText(Tooltip) ] +SHorizontalBox::Slot() .MaxWidth(50) .HAlign(HAlign_Right) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SNumericEntryBox<int32>) .MinDesiredValueWidth(50) .MinValue(1) .MaxValue(100) .MinSliderValue(1) .MaxSliderValue(100) .ToolTipText(Tooltip) .Value_Lambda([this]() { return HierarchyDepth; }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda( [this](int32 Value) { HierarchyDepth = Value; })) ]
```

<a id="sym-81970"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget::__anon79d41c910102

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 838 · function

```
UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget::__anon79d41c910102()
```

Лямбда AST · строки 838–838

```
838 Захват лямбды — [this]
838 Возвращает HierarchyDepth
```

<a id="sym-81971"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget::__anon79d41c910202

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 841 · function

```
UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget::__anon79d41c910202(int32 Value)
```

Лямбда AST · строки 841–843

```
840 Захват лямбды — [this]
842 Записывает в HierarchyDepth значение Value
```

<a id="sym-81972"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 847 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputBones(const TArray<FName> & Names)
```

AST · строки 847–863

```
849 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
850 Перебор — for (const FName BoneName : Names)
852   Объявляет — const int32 InputBoneIndex = EditorModel->GetEditorInputInfo()->GetBoneNames().Find(BoneName);
853   Если (InputBoneIndex != INDEX_NONE)
855     Вызывает NeuralEditorModel->GenerateBoneMaskInfo(InputBoneIndex, HierarchyDepth)
858 Если (BoneGroupsWidget.IsValid())
860   Вызывает BoneGroupsWidget->Refresh(true)
862 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81973"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 865 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputCurves(const TArray<FName> & Names)
```

AST · строки 865–873

```
867 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
868 Если (CurveGroupsWidget.IsValid())
870   Вызывает CurveGroupsWidget->Refresh(true)
872 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81974"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 875 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedBones()
```

AST · строки 875–879

```
877 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
878 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81975"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 881 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedCurves()
```

AST · строки 881–885

```
883 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
884 Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81976"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneMask

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 887 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneMask()
```

AST · строки 887–941

```
889 Объявляет — using namespace UE::MLDeformer;
892 Вызывает check(InputBonesWidget.IsValid())
893 Вызывает check(InputBonesWidget->GetTreeWidget().IsValid())
894 Объявляет — TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> SelectedItems = InputBonesWidget->GetTreeWidget()->GetSelectedItems();
895 Вызывает check(SelectedItems.Num() == 1)
897 Объявляет — const FName BoneName = SelectedItems[0]->Name;
898 Объявляет — UNeuralMorphModel* NeuralModel = Cast<UNeuralMorphModel>(EditorModel->GetModel());
899 Объявляет — FMLDeformerMaskInfo NeuralMaskInfo;
900 Если (NeuralModel->BoneMaskInfoMap.Contains(BoneName))
902   Записывает в NeuralMaskInfo значение *NeuralModel->BoneMaskInfoMap.Find(BoneName)
905 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("ConfigureBoneMaskText", "Configure Bone Mask"), NeuralModel);
906 Вызывает NeuralModel->Modify()
909 Объявляет — TSharedPtr<SMLDeformerMaskConfigDialog> Dialog = SNew(SMLDeformerMaskConfigDialog, EditorModel) .InitialMaskInfo(NeuralMaskInfo) .OnSetNewVertexAttributeValues_Lambda([this, BoneName, NeuralModel](TVertexAttributesRef<float> AttributeRef) { // When a new vertex attribute is created in the mask config dialog, we want to initialize it with a generated mask. FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel); UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo()); USkeletalMesh* SkeletalMesh = NeuralModel->GetSkeletalMesh(); if (InputInfo && SkeletalMesh) { FMLDeformerMaskInfo* MaskInfo = NeuralModel->BoneMaskInfoMap.Find(BoneName); check(MaskInfo); NeuralEditorModel->ApplyGeneratedMaskToVertexAttributes(SkeletalMesh, *MaskInfo, AttributeRef); } });
925 Объявляет — const int32 ReturnCode = Dialog->ShowModal();
926 Если (ReturnCode == 0)
929   Если (!NeuralModel->BoneMaskInfoMap.Contains(BoneName))
931     Вызывает NeuralModel->BoneMaskInfoMap.Add(BoneName, Dialog->GetMaskInfo())
933   Иначе
935     Записывает в *NeuralModel->BoneMaskInfoMap.Find(BoneName) значение Dialog->GetMaskInfo()
938   Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
939   Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81977"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneMask::__anon79d41c910302

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 912 · function

```
UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneMask::__anon79d41c910302(TVertexAttributesRef<float> AttributeRef)
```

Лямбда AST · строки 912–923

```
911 Захват лямбды — [this, BoneName, NeuralModel]
914 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
915 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
916 Объявляет — USkeletalMesh* SkeletalMesh = NeuralModel->GetSkeletalMesh();
917 Если (InputInfo && SkeletalMesh)
919   Объявляет — FMLDeformerMaskInfo* MaskInfo = NeuralModel->BoneMaskInfoMap.Find(BoneName);
920   Вызывает check(MaskInfo)
921   Вызывает NeuralEditorModel->ApplyGeneratedMaskToVertexAttributes(SkeletalMesh, *MaskInfo, AttributeRef)
```

<a id="sym-81978"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneGroupMask

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 943 · function

```
void UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneGroupMask()
```

AST · строки 943–1029

```
945 Объявляет — using namespace UE::MLDeformer;
947 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
948 Если (!SkelMesh)
950   Завершает вызов без значения
954 Вызывает check(BoneGroupsWidget.IsValid())
955 Объявляет — TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> SelectedItems = BoneGroupsWidget->GetSelectedItems();
958 Объявляет — int32 NumSelectedGroups = 0;
959 Объявляет — TSharedPtr<FNeuralMorphBoneGroupsTreeElement> LastSelectedGroup;
960 Перебор — for (const TSharedPtr<FNeuralMorphBoneGroupsTreeElement>& Item : SelectedItems)
962   Если (Item->IsGroup())
964     Записывает в LastSelectedGroup значение Item
965     Операция — NumSelectedGroups++
970 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
971 Объявляет — UNeuralMorphModel* NeuralMorphModel = NeuralEditorModel->GetNeuralMorphModel();
972 Объявляет — UNeuralMorphInputInfo* EditorInputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
973 Вызывает check(EditorInputInfo)
975 Объявляет — FMLDeformerMaskInfo* GroupMaskInfo = nullptr;
976 Если (LastSelectedGroup.IsValid() && NumSelectedGroups == 1)
978   Вызывает check(LastSelectedGroup->IsGroup())
979   Объявляет — const int32 GroupIndex = LastSelectedGroup->GroupIndex;
980   Вызывает check(GroupIndex!= INDEX_NONE)
981   Записывает в GroupMaskInfo значение NeuralMorphModel->BoneGroupMaskInfoMap.Find(LastSelectedGroup->Name)
982   Если (!GroupMaskInfo)
984     Завершает вызов без значения
987 Иначе
989   Завершает вызов без значения
992 Вызывает check(GroupMaskInfo)
993 Объявляет — const FName GroupName = LastSelectedGroup->Name;
995 Объявляет — FScopedTransaction Transaction(TEXT("SNeuralMorphInputWidget"), LOCTEXT("ConfigureBoneGroupMaskText", "Configure Bone Group Mask"), NeuralMorphModel);
996 Вызывает NeuralMorphModel->Modify()
999 Объявляет — TSharedPtr<SMLDeformerMaskConfigDialog> Dialog = SNew(SMLDeformerMaskConfigDialog, EditorModel) .InitialMaskInfo(*GroupMaskInfo) .OnSetNewVertexAttributeValues_Lambda([this, GroupMaskInfo](TVertexAttributesRef<float> AttributeRef) { // When a new vertex attribute is created in the mask config dialog, we want to initialize it with a generated mask. FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel); UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo()); USkeletalMesh* SkeletalMesh = EditorModel->GetModel()->GetSkeletalMesh(); if (InputInfo && SkeletalMesh) { NeuralEditorModel->ApplyGeneratedMaskToVertexAttributes(SkeletalMesh, *GroupMaskInfo, AttributeRef); } });
1013 Объявляет — const int32 ReturnCode = Dialog->ShowModal();
1014 Если (ReturnCode == 0)
1017   Объявляет — UNeuralMorphModel* NeuralModel = Cast<UNeuralMorphModel>(EditorModel->GetModel());
1018   Если (!NeuralModel->BoneGroupMaskInfoMap.Contains(GroupName))
1020     Вызывает NeuralModel->BoneGroupMaskInfoMap.Add(GroupName, Dialog->GetMaskInfo())
1022   Иначе
1024     Записывает в *NeuralModel->BoneGroupMaskInfoMap.Find(GroupName) значение Dialog->GetMaskInfo()
1027   Вызывает NeuralEditorModel->RebuildEditorMaskInfo()
```

<a id="sym-81979"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneGroupMask::__anon79d41c910402

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Private/SNeuralMorphInputWidget.cpp, строка 1002 · function

```
UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneGroupMask::__anon79d41c910402(TVertexAttributesRef<float> AttributeRef)
```

Лямбда AST · строки 1002–1011

```
1001 Захват лямбды — [this, GroupMaskInfo]
1004 Объявляет — FNeuralMorphEditorModel* NeuralEditorModel = static_cast<FNeuralMorphEditorModel*>(EditorModel);
1005 Объявляет — UNeuralMorphInputInfo* InputInfo = Cast<UNeuralMorphInputInfo>(NeuralEditorModel->GetEditorInputInfo());
1006 Объявляет — USkeletalMesh* SkeletalMesh = EditorModel->GetModel()->GetSkeletalMesh();
1007 Если (InputInfo && SkeletalMesh)
1009   Вызывает NeuralEditorModel->ApplyGeneratedMaskToVertexAttributes(SkeletalMesh, *GroupMaskInfo, AttributeRef)
```

<a id="sym-81980"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::MakeInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 30 · prototype

```
UE_API FMLDeformerEditorModel * UE::NeuralMorphModel::FNeuralMorphEditorModel::MakeInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81838)

Комментарий исходника

```
We need to implement this static MakeInstance method.
```

<a id="sym-81981"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetReferencerName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 33 · function

```
FString UE::NeuralMorphModel::FNeuralMorphEditorModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNeuralMorphEditorModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("FNeuralMorphEditorModel")
```

<a id="sym-81982"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 37 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::Init(const InitSettings & Settings)
```

[Разбор связанной реализации](symbols-0082.md#sym-81844)

Комментарий исходника

```
FMLDeformerEditorModel overrides.
```

<a id="sym-81983"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::Train

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 38 · prototype

```
UE_API ETrainingResult UE::NeuralMorphModel::FNeuralMorphEditorModel::Train()
```

[Разбор связанной реализации](symbols-0082.md#sym-81845)

<a id="sym-81984"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::InitInputInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 39 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

[Разбор связанной реализации](symbols-0082.md#sym-81847)

<a id="sym-81985"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetOverlayText

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 40 · prototype

```
UE_API FText UE::NeuralMorphModel::FNeuralMorphEditorModel::GetOverlayText() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81849)

<a id="sym-81986"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 41 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0082.md#sym-81840)

<a id="sym-81987"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::CreateInputWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 42 · prototype

```
UE_API TSharedPtr<SMLDeformerInputWidget> UE::NeuralMorphModel::FNeuralMorphEditorModel::CreateInputWidget()
```

[Разбор связанной реализации](symbols-0082.md#sym-81841)

<a id="sym-81988"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPostInputAssetChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 43 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::OnPostInputAssetChanged()
```

[Разбор связанной реализации](symbols-0082.md#sym-81861)

<a id="sym-81989"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::Render

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 44 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0082.md#sym-81864)

<a id="sym-81990"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetSupportsPerTrainingInputAnimVertexMask

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 45 · function

```
bool UE::NeuralMorphModel::FNeuralMorphEditorModel::GetSupportsPerTrainingInputAnimVertexMask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-81991"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateTrainingDeviceList

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 46 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateTrainingDeviceList()
```

[Разбор связанной реализации](symbols-0082.md#sym-81842)

<a id="sym-81992"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetActiveHeatMapDeformer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 47 · prototype

```
UE_API UMeshDeformer * UE::NeuralMorphModel::FNeuralMorphEditorModel::GetActiveHeatMapDeformer() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81843)

<a id="sym-81993"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateIsReadyForTrainingState

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 48 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::UpdateIsReadyForTrainingState()
```

[Разбор связанной реализации](symbols-0082.md#sym-81848)

<a id="sym-81994"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::LoadTrainedNetwork

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 49 · prototype

```
UE_API bool UE::NeuralMorphModel::FNeuralMorphEditorModel::LoadTrainedNetwork() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81846)

<a id="sym-81995"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetMaskForMorphTarget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 53 · prototype

```
UE_API const TArrayView<const float> UE::NeuralMorphModel::FNeuralMorphEditorModel::GetMaskForMorphTarget(int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0082.md#sym-81850)

Комментарий исходника

```
FMLDeformerMorphModelEditorModel overrides.
```

<a id="sym-81996"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::IsInputMaskingSupported

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 54 · function

```
bool UE::NeuralMorphModel::FNeuralMorphEditorModel::IsInputMaskingSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-81997"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetNeuralMorphModel

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 58 · function

```
UNeuralMorphModel * UE::NeuralMorphModel::FNeuralMorphEditorModel::GetNeuralMorphModel() const
```

AST · строки 58–58

```
58 Возвращает Cast<UNeuralMorphModel>(Model)
```

<a id="sym-81998"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::BuildMaskBuffer

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 69 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::BuildMaskBuffer(TArray<float> & OutMaskBuffer)
```

[Разбор связанной реализации](symbols-0082.md#sym-81851)

Комментарий исходника

```
Build a set of masks, all concatenated into one flat array.
The number of masks is (NumBones + NumCurves + NumBoneGroups + NumCurveGroups).
Each mask contains Model->GetNumBaseMeshVerts() number of floats.
The masks for curves and curve groups are all set to 1.0.
The masks for bones and bone groups contain all the vertices they influence during skinning, as well as the ones from the parent bone.
This will modify the item mask buffer as returned by UMLDeformerMorphModel::GetInputItemMaskBuffer().
@param OutMaskBuffer The mask buffer to write to. This will automatically be resized.
```

<a id="sym-81999"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::RebuildEditorMaskInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 72 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::RebuildEditorMaskInfo()
```

[Разбор связанной реализации](symbols-0082.md#sym-81839)

Комментарий исходника

```
Rebuild the mask buffer.
```

<a id="sym-82000"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueBoneGroupName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 78 · prototype

```
UE_API FName UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueBoneGroupName() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81852)

Комментарий исходника

```
Generate a unique name for a bone group.
@return The unique name.
```

