# Записи 1523001–1524000

[По модулям](README.md) · [Предыдущий том](symbols-1523.md) · [Следующий том](symbols-1525.md)

<a id="sym-1523001"></a>

## TCopyResourceCS::GetFunctionName

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 145 · function

```
const TCHAR * TCopyResourceCS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "CopyTextureCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает TEXT("CopyTextureCS")
```

<a id="sym-1523002"></a>

## TCopyResourceCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 147 · function

```
bool TCopyResourceCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–150

```
149 Возвращает true
```

<a id="sym-1523003"></a>

## TCopyResourceCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 152 · function

```
void TCopyResourceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 152–194

```
154 Вызывает FCopyTextureCS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
156 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_X"), ThreadGroupSizeX)
157 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Y"), ThreadGroupSizeY)
158 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Z"), ThreadGroupSizeZ)
159 Вызывает OutEnvironment.SetDefine(TEXT("SRC_TYPE"), uint32(SrcType))
160 Вызывает OutEnvironment.SetDefine(TEXT("DST_TYPE"), uint32(DstType))
162 Выбор ветви — switch (ValueType)
164   Ветка ECopyTextureValueType::Float
165     Выбор ветви — switch (NumChannels)
167       Ветка 1
167         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float"))
167         Выходит из ближайшего цикла или switch — break;
168       Ветка 2
168         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float2"))
168         Выходит из ближайшего цикла или switch — break;
169       Ветка 3
169         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float3"))
169         Выходит из ближайшего цикла или switch — break;
170       Ветка 4
170         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float4"))
170         Выходит из ближайшего цикла или switch — break;
172     Выходит из ближайшего цикла или switch — break;
174   Ветка ECopyTextureValueType::Int32
175     Выбор ветви — switch (NumChannels)
177       Ветка 1
177         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int"))
177         Выходит из ближайшего цикла или switch — break;
178       Ветка 2
178         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int2"))
178         Выходит из ближайшего цикла или switch — break;
179       Ветка 3
179         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int3"))
179         Выходит из ближайшего цикла или switch — break;
180       Ветка 4
180         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int4"))
180         Выходит из ближайшего цикла или switch — break;
182     Выходит из ближайшего цикла или switch — break;
184   Ветка ECopyTextureValueType::Uint32
185     Выбор ветви — switch (NumChannels)
187       Ветка 1
187         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint"))
187         Выходит из ближайшего цикла или switch — break;
188       Ветка 2
188         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint2"))
188         Выходит из ближайшего цикла или switch — break;
189       Ветка 3
189         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint3"))
189         Выходит из ближайшего цикла или switch — break;
190       Ветка 4
190         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint4"))
190         Выходит из ближайшего цикла или switch — break;
192     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1523004"></a>

## TCopyResourceCS::GetDispatchContext

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 196 · function

```
void TCopyResourceCS::GetDispatchContext(CopyTextureCS::DispatchContext & OutContext)
```

AST · строки 196–205

```
198 Записывает в OutContext.ThreadGroupSizeX значение ThreadGroupSizeX
199 Записывает в OutContext.ThreadGroupSizeY значение ThreadGroupSizeY
200 Записывает в OutContext.ThreadGroupSizeZ значение ThreadGroupSizeZ
201 Записывает в OutContext.SrcType значение SrcType
202 Записывает в OutContext.DstType значение DstType
203 Записывает в OutContext.ValueType значение ValueType
204 Записывает в OutContext.NumChannels значение NumChannels
```

<a id="sym-1523005"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 209 · function

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,CopyTextureCS::DispatchContext & OutContext)
```

AST · строки 209–214

```
211 Объявляет — TShaderRef<ShaderType> Shader = GlobalShaderMap->GetShader<ShaderType>();
212 Вызывает Shader->GetDispatchContext(OutContext)
213 Возвращает Shader
```

<a id="sym-1523006"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 217 · function

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,ECopyTextureValueType ValueType,CopyTextureCS::DispatchContext & OutContext)
```

AST · строки 217–226

```
219 Выбор ветви — switch (ValueType)
221   Ветка default
221     Вызывает checkNoEntry()
222   Ветка ECopyTextureValueType::Float
222     Возвращает SelectShader<TCopyResourceCS<SrcType, DstType, ECopyTextureValueType::Float, 4>>(GlobalShaderMap, OutContext)
223   Ветка ECopyTextureValueType::Int32
223     Возвращает SelectShader<TCopyResourceCS<SrcType, DstType, ECopyTextureValueType::Int32, 4>>(GlobalShaderMap, OutContext)
224   Ветка ECopyTextureValueType::Uint32
224     Возвращает SelectShader<TCopyResourceCS<SrcType, DstType, ECopyTextureValueType::Uint32, 4>>(GlobalShaderMap, OutContext)
```

<a id="sym-1523007"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 229 · function

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,ECopyTextureResourceType DstType,ECopyTextureValueType ValueType,CopyTextureCS::DispatchContext & OutContext)
```

AST · строки 229–238

```
231 Выбор ветви — switch (DstType)
233   Ветка default
233     Вызывает checkNoEntry()
234   Ветка ECopyTextureResourceType::Texture2D
234     Возвращает FCopyTextureCS::SelectShader<SrcType, ECopyTextureResourceType::Texture2D >(GlobalShaderMap, ValueType, OutContext)
235   Ветка ECopyTextureResourceType::Texture2DArray
235     Возвращает FCopyTextureCS::SelectShader<SrcType, ECopyTextureResourceType::Texture2DArray>(GlobalShaderMap, ValueType, OutContext)
236   Ветка ECopyTextureResourceType::Texture3D
236     Возвращает FCopyTextureCS::SelectShader<SrcType, ECopyTextureResourceType::Texture3D >(GlobalShaderMap, ValueType, OutContext)
```

<a id="sym-1523008"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 240 · function

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,ECopyTextureResourceType SrcType,ECopyTextureResourceType DstType,ECopyTextureValueType ValueType,CopyTextureCS::DispatchContext & OutContext)
```

AST · строки 240–249

```
242 Выбор ветви — switch (SrcType)
244   Ветка default
244     Вызывает checkNoEntry()
245   Ветка ECopyTextureResourceType::Texture2D
245     Возвращает FCopyTextureCS::SelectShader<ECopyTextureResourceType::Texture2D >(GlobalShaderMap, DstType, ValueType, OutContext)
246   Ветка ECopyTextureResourceType::Texture2DArray
246     Возвращает FCopyTextureCS::SelectShader<ECopyTextureResourceType::Texture2DArray>(GlobalShaderMap, DstType, ValueType, OutContext)
247   Ветка ECopyTextureResourceType::Texture3D
247     Возвращает FCopyTextureCS::SelectShader<ECopyTextureResourceType::Texture3D >(GlobalShaderMap, DstType, ValueType, OutContext)
```

<a id="sym-1523009"></a>

## CrossCompiler::ShaderStageIndexToTypeName

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 75 · function

```
uint8 CrossCompiler::ShaderStageIndexToTypeName(uint8 ShaderStage)
```

AST · строки 75–87

```
77 Выбор ветви — switch (ShaderStage)
79   Ветка SHADER_STAGE_VERTEX
79     Возвращает 'v'
80   Ветка SHADER_STAGE_PIXEL
80     Возвращает 'p'
81   Ветка SHADER_STAGE_GEOMETRY
81     Возвращает 'g'
82   Ветка SHADER_STAGE_COMPUTE
82     Возвращает 'c'
83   Ветка default
83     Выходит из ближайшего цикла или switch — break;
85 Вызывает checkf(0, TEXT("invalid value: ShaderStageIndexToTypeName(ShaderStage = '%u')"), ShaderStage)
86 Возвращает 0
```

<a id="sym-1523010"></a>

## CrossCompiler::PackedTypeIndexToTypeName

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 89 · function

```
uint8 CrossCompiler::PackedTypeIndexToTypeName(uint8 ArrayType)
```

AST · строки 89–104

```
91 Выбор ветви — switch (ArrayType)
93   Ветка PACKED_TYPEINDEX_HIGHP
93     Возвращает PACKED_TYPENAME_HIGHP
94   Ветка PACKED_TYPEINDEX_MEDIUMP
94     Возвращает PACKED_TYPENAME_MEDIUMP
95   Ветка PACKED_TYPEINDEX_LOWP
95     Возвращает PACKED_TYPENAME_LOWP
96   Ветка PACKED_TYPEINDEX_INT
96     Возвращает PACKED_TYPENAME_INT
97   Ветка PACKED_TYPEINDEX_UINT
97     Возвращает PACKED_TYPENAME_UINT
98   Ветка PACKED_TYPEINDEX_SAMPLER
98     Возвращает PACKED_TYPENAME_SAMPLER
99   Ветка PACKED_TYPEINDEX_IMAGE
99     Возвращает PACKED_TYPENAME_IMAGE
100   Ветка default
100     Выходит из ближайшего цикла или switch — break;
102 Вызывает checkf(0, TEXT("invalid value: PackedTypeIndexToTypeName(ArrayType = %d)"), (int32)ArrayType)
103 Возвращает 0
```

<a id="sym-1523011"></a>

## CrossCompiler::PackedTypeNameToTypeIndex

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 106 · function

```
uint8 CrossCompiler::PackedTypeNameToTypeIndex(uint8 ArrayName)
```

AST · строки 106–122

```
108 Выбор ветви — switch (ArrayName)
110   Ветка 0
111   Ветка PACKED_TYPENAME_HIGHP
111     Возвращает PACKED_TYPEINDEX_HIGHP
112   Ветка PACKED_TYPENAME_MEDIUMP
112     Возвращает PACKED_TYPEINDEX_MEDIUMP
113   Ветка PACKED_TYPENAME_LOWP
113     Возвращает PACKED_TYPEINDEX_LOWP
114   Ветка PACKED_TYPENAME_INT
114     Возвращает PACKED_TYPEINDEX_INT
115   Ветка PACKED_TYPENAME_UINT
115     Возвращает PACKED_TYPEINDEX_UINT
116   Ветка PACKED_TYPENAME_SAMPLER
116     Возвращает PACKED_TYPEINDEX_SAMPLER
117   Ветка PACKED_TYPENAME_IMAGE
117     Возвращает PACKED_TYPEINDEX_IMAGE
118   Ветка default
118     Выходит из ближайшего цикла или switch — break;
120 Вызывает checkf(0, TEXT("invalid value: PackedTypeNameToTypeIndex(ArrayName = %d)"), (int32)ArrayName)
121 Возвращает 0
```

<a id="sym-1523012"></a>

## CrossCompiler::IsValidPackedTypeName

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 124 · function

```
bool CrossCompiler::IsValidPackedTypeName(EPackedTypeName TypeName)
```

AST · строки 124–140

```
126 Выбор ветви — switch (TypeName)
128   Ветка EPackedTypeName::HighP
129   Ветка EPackedTypeName::MediumP
130   Ветка EPackedTypeName::LowP
131   Ветка EPackedTypeName::Int
132   Ветка EPackedTypeName::Uint
133   Ветка EPackedTypeName::Sampler
134   Ветка EPackedTypeName::Image
135     Возвращает true
136   Ветка default
136     Выходит из ближайшего цикла или switch — break;
139 Возвращает false
```

<a id="sym-1523013"></a>

## CrossCompiler::PackedTypeIndexToTypeName

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 142 · function

```
EPackedTypeName CrossCompiler::PackedTypeIndexToTypeName(EPackedTypeIndex TypeIndex)
```

AST · строки 142–157

```
144 Выбор ветви — switch (TypeIndex)
146   Ветка EPackedTypeIndex::HighP
146     Возвращает EPackedTypeName::HighP
147   Ветка EPackedTypeIndex::MediumP
147     Возвращает EPackedTypeName::MediumP
148   Ветка EPackedTypeIndex::LowP
148     Возвращает EPackedTypeName::LowP
149   Ветка EPackedTypeIndex::Int
149     Возвращает EPackedTypeName::Int
150   Ветка EPackedTypeIndex::Uint
150     Возвращает EPackedTypeName::Uint
151   Ветка EPackedTypeIndex::Sampler
151     Возвращает EPackedTypeName::Sampler
152   Ветка EPackedTypeIndex::Image
152     Возвращает EPackedTypeName::Image
153   Ветка default
153     Выходит из ближайшего цикла или switch — break;
156 Возвращает EPackedTypeName::Invalid
```

<a id="sym-1523014"></a>

## CrossCompiler::PackedTypeNameToTypeIndex

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 159 · function

```
EPackedTypeIndex CrossCompiler::PackedTypeNameToTypeIndex(EPackedTypeName TypeName)
```

AST · строки 159–174

```
161 Выбор ветви — switch (TypeName)
163   Ветка EPackedTypeName::HighP
163     Возвращает EPackedTypeIndex::HighP
164   Ветка EPackedTypeName::MediumP
164     Возвращает EPackedTypeIndex::MediumP
165   Ветка EPackedTypeName::LowP
165     Возвращает EPackedTypeIndex::LowP
166   Ветка EPackedTypeName::Int
166     Возвращает EPackedTypeIndex::Int
167   Ветка EPackedTypeName::Uint
167     Возвращает EPackedTypeIndex::Uint
168   Ветка EPackedTypeName::Sampler
168     Возвращает EPackedTypeIndex::Sampler
169   Ветка EPackedTypeName::Image
169     Возвращает EPackedTypeIndex::Image
170   Ветка default
170     Выходит из ближайшего цикла или switch — break;
173 Возвращает EPackedTypeIndex::Invalid
```

<a id="sym-1523015"></a>

## CrossCompiler::operator <<

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 183 · function

```
FArchive & CrossCompiler::operator <<(FArchive & Ar,FPackedArrayInfo & Info)
```

Границы Ctags · строки 183–189

```
185 Операция — Ar << Info.Size
186 Операция — Ar << Info.TypeName
187 Операция — Ar << Info.TypeIndex
188 Возвращает Ar
```

<a id="sym-1523016"></a>

## CrossCompiler::FShaderBindingInOutMask::EnableField

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 204 · function

```
void CrossCompiler::FShaderBindingInOutMask::EnableField(int32 Index)
```

AST · строки 204–208

```
206 Вызывает ensure(Index >= 0 && Index <= FShaderBindingInOutMask::MaxIndex)
207 Обновляет Bitmask операцией |= с (1u << Index)
```

<a id="sym-1523017"></a>

## CrossCompiler::FShaderBindingInOutMask::IsFieldEnabled

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 211 · function

```
bool CrossCompiler::FShaderBindingInOutMask::IsFieldEnabled(int32 Index) const
```

AST · строки 211–215

```
213 Вызывает ensure(Index >= 0 && Index <= FShaderBindingInOutMask::MaxIndex)
214 Возвращает (Bitmask & (1u << Index)) != 0
```

<a id="sym-1523018"></a>

## CrossCompiler::operator ==

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 217 · function

```
bool CrossCompiler::operator ==(const FShaderBindingInOutMask & Lhs,const FShaderBindingInOutMask & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Bitmask и правого операнда Rhs.Bitmask.

AST · строки 217–220

```
219 Возвращает Lhs.Bitmask == Rhs.Bitmask
```

<a id="sym-1523019"></a>

## CrossCompiler::operator !=

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 222 · function

```
bool CrossCompiler::operator !=(const FShaderBindingInOutMask & Lhs,const FShaderBindingInOutMask & Rhs)
```

AST · строки 222–225

```
224 Возвращает !(Lhs == Rhs)
```

<a id="sym-1523020"></a>

## CrossCompiler::operator <<

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 229 · function

```
FArchive & CrossCompiler::operator <<(FArchive & Ar,FShaderBindingInOutMask & BindingInOutMask)
```

Границы Ctags · строки 229–233

```
231 Операция — Ar << BindingInOutMask.Bitmask
232 Возвращает Ar
```

<a id="sym-1523021"></a>

## CrossCompiler::operator <<

Source/Runtime/RenderCore/Public/CrossCompilerCommon.h, строка 261 · function

```
FArchive & CrossCompiler::operator <<(FArchive & Ar,FUniformBufferCopyInfo & Info)
```

Границы Ctags · строки 261–274

```
263 Операция — Ar << Info.SourceOffsetInFloats
264 Операция — Ar << Info.SourceUBIndex
265 Операция — Ar << Info.DestUBIndex
266 Операция — Ar << Info.DestUBTypeName
267 Если (Ar.IsLoading())
269   Записывает в Info.DestUBTypeIndex значение CrossCompiler::PackedTypeNameToTypeIndex(Info.DestUBTypeName)
271 Операция — Ar << Info.DestOffsetInFloats
272 Операция — Ar << Info.SizeInFloats
273 Возвращает Ar
```

<a id="sym-1523022"></a>

## ICustomResourcePool::~ICustomResourcePool

Source/Runtime/RenderCore/Public/CustomResourcePool.h, строка 11 · prototype

```
ICustomResourcePool::~ICustomResourcePool()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523023"></a>

## ICustomResourcePool::Tick

Source/Runtime/RenderCore/Public/CustomResourcePool.h, строка 12 · prototype

```
void ICustomResourcePool::Tick(FRHICommandListImmediate & RHICmdList)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523024"></a>

## ICustomResourcePool::TickPoolElements

Source/Runtime/RenderCore/Public/CustomResourcePool.h, строка 14 · prototype

```
void ICustomResourcePool::TickPoolElements(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519699)

<a id="sym-1523025"></a>

## IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFileContent

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 24 · prototype

```
FString IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFileContent() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519701)

<a id="sym-1523026"></a>

## IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFile

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 25 · prototype

```
bool IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFile() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519702)

<a id="sym-1523027"></a>

## IDumpGPUUploadServiceProvider::UploadDump

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 28 · prototype

```
void IDumpGPUUploadServiceProvider::UploadDump(const FDumpParameters & Parameters)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523028"></a>

## IDumpGPUUploadServiceProvider::~IDumpGPUUploadServiceProvider

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 29 · prototype

```
IDumpGPUUploadServiceProvider::~IDumpGPUUploadServiceProvider()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523029"></a>

## UE::RenderCore::DumpGPU::TickEndFrame

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 39 · prototype

```
void UE::RenderCore::DumpGPU::TickEndFrame()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519783)

<a id="sym-1523030"></a>

## UE::RenderCore::DumpGPU::IsDumpingFrame

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 41 · prototype

```
bool UE::RenderCore::DumpGPU::IsDumpingFrame()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519785)

<a id="sym-1523031"></a>

## UE::RenderCore::DumpGPU::ShouldCameraCut

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 43 · prototype

```
bool UE::RenderCore::DumpGPU::ShouldCameraCut()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519786)

<a id="sym-1523032"></a>

## UE::RenderCore::DumpGPU::FDumpScope::FDumpScope

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 48 · prototype

```
UE::RenderCore::DumpGPU::FDumpScope::FDumpScope(bool bInCondition=true,const TCHAR * Cmd=TEXT (""),const TCHAR * Context=TEXT (""))
```

[Разбор связанной реализации](symbols-1520.md#sym-1519782)

<a id="sym-1523033"></a>

## UE::RenderCore::DumpGPU::FDumpScope::~FDumpScope

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 50 · function

```
UE::RenderCore::DumpGPU::FDumpScope::~FDumpScope()
```

AST · строки 50–57

```
52 Если (bCondition)
55   Вызывает TickEndFrame()
```

<a id="sym-1523034"></a>

## UE::RenderCore::DumpGPU::FDumpScope::FDumpScope

Source/Runtime/RenderCore/Public/DumpGPU.h, строка 73 · function

```
UE::RenderCore::DumpGPU::FDumpScope::FDumpScope(bool bCondition=true)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1523035"></a>

## FDynamicAllocReadBuffer::Lock

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 26 · function

```
void FDynamicAllocReadBuffer::Lock(FRHICommandListBase & RHICmdList)
```

AST · строки 26–30

```
28 Вызывает SubAllocations.Reset()
29 Вызывает FDynamicReadBuffer::Lock(RHICmdList)
```

<a id="sym-1523036"></a>

## FDynamicAllocReadBuffer::Unlock

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 35 · function

```
void FDynamicAllocReadBuffer::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 35–40

```
37 Вызывает FDynamicReadBuffer::Unlock(RHICmdList)
38 Записывает в AllocatedByteCount значение 0
39 Записывает в NumFramesUnused значение 0
```

<a id="sym-1523037"></a>

## FGlobalDynamicReadBuffer::FAllocation::FAllocation

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 65 · function

```
FGlobalDynamicReadBuffer::FAllocation::FAllocation()
```

AST · строки 65–69

```
66 Инициализирует — : Buffer(NULL) , ReadBuffer(NULL)
68 Пустое тело функции.
```

<a id="sym-1523038"></a>

## FGlobalDynamicReadBuffer::FAllocation::IsValid

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 72 · function

```
bool FGlobalDynamicReadBuffer::FAllocation::IsValid() const
```

Результат определяет оператор != для левого операнда Buffer и правого операнда NULL.

AST · строки 72–75

```
74 Возвращает Buffer != NULL
```

<a id="sym-1523039"></a>

## FGlobalDynamicReadBuffer::FGlobalDynamicReadBuffer

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 78 · prototype

```
FGlobalDynamicReadBuffer::FGlobalDynamicReadBuffer()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519789)

<a id="sym-1523040"></a>

## FGlobalDynamicReadBuffer::~FGlobalDynamicReadBuffer

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 79 · prototype

```
FGlobalDynamicReadBuffer::~FGlobalDynamicReadBuffer()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519790)

<a id="sym-1523041"></a>

## FGlobalDynamicReadBuffer::AllocateHalf

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 81 · prototype

```
FAllocation FGlobalDynamicReadBuffer::AllocateHalf(uint32 Num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519797)

<a id="sym-1523042"></a>

## FGlobalDynamicReadBuffer::AllocateFloat

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 82 · prototype

```
FAllocation FGlobalDynamicReadBuffer::AllocateFloat(uint32 Num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519796)

<a id="sym-1523043"></a>

## FGlobalDynamicReadBuffer::AllocateInt32

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 83 · prototype

```
FAllocation FGlobalDynamicReadBuffer::AllocateInt32(uint32 Num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519798)

<a id="sym-1523044"></a>

## FGlobalDynamicReadBuffer::AllocateUInt32

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 84 · prototype

```
FAllocation FGlobalDynamicReadBuffer::AllocateUInt32(uint32 Num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519799)

<a id="sym-1523045"></a>

## FGlobalDynamicReadBuffer::Commit

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 91 · prototype

```
void FGlobalDynamicReadBuffer::Commit(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519802)

Комментарий исходника

```
Commits allocated memory to the GPU.
	WARNING: Once this buffer has been committed to the GPU, allocations
	remain valid only until the next call to Allocate!
```

<a id="sym-1523046"></a>

## FGlobalDynamicReadBuffer::IsRenderAlarmLoggingEnabled

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 94 · prototype

```
bool FGlobalDynamicReadBuffer::IsRenderAlarmLoggingEnabled() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519800)

Комментарий исходника

```
Returns true if log statements should be made because we exceeded GMaxVertexBytesAllocatedPerFrame
```

<a id="sym-1523047"></a>

## FGlobalDynamicReadBuffer::InitRHI

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 97 · prototype

```
void FGlobalDynamicReadBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519792)

<a id="sym-1523048"></a>

## FGlobalDynamicReadBuffer::ReleaseRHI

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 98 · prototype

```
void FGlobalDynamicReadBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519793)

<a id="sym-1523049"></a>

## FGlobalDynamicReadBuffer::Cleanup

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 99 · prototype

```
void FGlobalDynamicReadBuffer::Cleanup()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519791)

<a id="sym-1523050"></a>

## FGlobalDynamicReadBuffer::IncrementTotalAllocations

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 100 · prototype

```
void FGlobalDynamicReadBuffer::IncrementTotalAllocations(uint32 Num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519795)

<a id="sym-1523051"></a>

## FGlobalDynamicReadBuffer::AllocateInternal

Source/Runtime/RenderCore/Public/DynamicBufferAllocator.h, строка 103 · prototype

```
FAllocation FGlobalDynamicReadBuffer::AllocateInternal(FDynamicReadBufferPool * BufferPool,uint32 Num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519794)

<a id="sym-1523052"></a>

## DynamicRenderScaling::FHeuristicSettings::IsEnabled

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 59 · prototype

```
bool DynamicRenderScaling::FHeuristicSettings::IsEnabled() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519803)

Комментарий исходника

```
Returns whether the heuristic is enabled or not.
```

<a id="sym-1523053"></a>

## DynamicRenderScaling::FHeuristicSettings::GetTargetedMs

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 62 · prototype

```
float DynamicRenderScaling::FHeuristicSettings::GetTargetedMs(float BudgetMs) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519804)

Комментарий исходника

```
Returns the desired GPU cost to be targeted to have head room left to not go over budget.
```

<a id="sym-1523054"></a>

## DynamicRenderScaling::FHeuristicSettings::EstimateCostScale

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 65 · prototype

```
float DynamicRenderScaling::FHeuristicSettings::EstimateCostScale(float ResolutionFraction) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519805)

Комментарий исходника

```
Returns how much the GPU cost scales for a given ResolutionFraction.
```

<a id="sym-1523055"></a>

## DynamicRenderScaling::FHeuristicSettings::EstimateResolutionFactor

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 68 · prototype

```
float DynamicRenderScaling::FHeuristicSettings::EstimateResolutionFactor(float TargetMs,float TimingMs) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519806)

Комментарий исходника

```
Returns how much the ResolutionFraction should scale for a GPU timing to fit to target.
```

<a id="sym-1523056"></a>

## DynamicRenderScaling::FHeuristicSettings::EstimateTimeFactor

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 71 · prototype

```
float DynamicRenderScaling::FHeuristicSettings::EstimateTimeFactor(float CurrentResolutionFraction,float NewResolutionFraction) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519809)

Комментарий исходника

```
Returns how much the GPU time should scale between two different resolution fraction.
```

<a id="sym-1523057"></a>

## DynamicRenderScaling::FHeuristicSettings::CorrectNewResolutionFraction

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 74 · prototype

```
float DynamicRenderScaling::FHeuristicSettings::CorrectNewResolutionFraction(float CurrentResolutionFraction,float NewResolutionFraction,float ResolutionFractionScale) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519807)

Комментарий исходника

```
Corrects new resolution fraction to ensure it's within bounds, honor AmortizationFactor and FractionQuantization.
```

<a id="sym-1523058"></a>

## DynamicRenderScaling::FHeuristicSettings::DoesResolutionChangeEnough

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 77 · prototype

```
bool DynamicRenderScaling::FHeuristicSettings::DoesResolutionChangeEnough(float CurrentResolutionFraction,float NewResolutionFraction,bool bCanChangeResolution) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519808)

Комментарий исходника

```
Returns whether the ResolutionFraction is changing meaningfully enough.
```

<a id="sym-1523059"></a>

## DynamicRenderScaling::FBudget::FBudget

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 85 · prototype

```
DynamicRenderScaling::FBudget::FBudget(const TCHAR * Name,FHeuristicSettings (* HeuristicSettingsGetter)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1523060"></a>

## DynamicRenderScaling::FBudget::~FBudget

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 86 · prototype

```
DynamicRenderScaling::FBudget::~FBudget()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519811)

<a id="sym-1523061"></a>

## DynamicRenderScaling::FBudget::GetGlobalList

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 89 · prototype

```
TLinkedList<FBudget * > * & DynamicRenderScaling::FBudget::GetGlobalList()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519812)

Комментарий исходника

```
Returns the global list of all dynamic resolution budgets.
```

<a id="sym-1523062"></a>

## DynamicRenderScaling::FBudget::GetGlobalListSize

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 90 · prototype

```
int32 DynamicRenderScaling::FBudget::GetGlobalListSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1523063"></a>

## DynamicRenderScaling::FBudget::GetName

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 92 · function

```
const TCHAR * DynamicRenderScaling::FBudget::GetName() const
```

AST · строки 92–95

```
94 Возвращает Name
```

<a id="sym-1523064"></a>

## DynamicRenderScaling::FBudget::GetAnsiName

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 97 · function

```
const char * DynamicRenderScaling::FBudget::GetAnsiName() const
```

Возвращает результат AnsiName.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает AnsiName.GetData()
```

<a id="sym-1523065"></a>

## DynamicRenderScaling::FBudget::GetSettings

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 103 · function

```
const FHeuristicSettings & DynamicRenderScaling::FBudget::GetSettings() const
```

Границы Ctags · строки 103–106

```
105 Возвращает CachedSettings
```

<a id="sym-1523066"></a>

## DynamicRenderScaling::FBudget::GetBudgetId

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 108 · function

```
int32 DynamicRenderScaling::FBudget::GetBudgetId() const
```

AST · строки 108–111

```
110 Возвращает BudgetId
```

<a id="sym-1523067"></a>

## DynamicRenderScaling::FBudget::operator ==

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 113 · function

```
bool DynamicRenderScaling::FBudget::operator ==(const FBudget & Other) const
```

Результат определяет оператор == для левого операнда BudgetId и правого операнда Other.BudgetId.

AST · строки 113–116

```
115 Возвращает BudgetId == Other.BudgetId
```

<a id="sym-1523068"></a>

## DynamicRenderScaling::FBudget::GetStatId_TargetMs

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 119 · function

```
const TStatId & DynamicRenderScaling::FBudget::GetStatId_TargetMs() const
```

Границы Ctags · строки 119–122

```
121 Возвращает StatId_TargetMs
```

<a id="sym-1523069"></a>

## DynamicRenderScaling::FBudget::GetStatId_MeasuredMs

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 124 · function

```
const TStatId & DynamicRenderScaling::FBudget::GetStatId_MeasuredMs() const
```

Границы Ctags · строки 124–127

```
126 Возвращает StatId_MeasuredMs
```

<a id="sym-1523070"></a>

## DynamicRenderScaling::FBudget::GetStatId_MinScaling

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 129 · function

```
const TStatId & DynamicRenderScaling::FBudget::GetStatId_MinScaling() const
```

Границы Ctags · строки 129–132

```
131 Возвращает StatId_MinScaling
```

<a id="sym-1523071"></a>

## DynamicRenderScaling::FBudget::GetStatId_MaxScaling

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 134 · function

```
const TStatId & DynamicRenderScaling::FBudget::GetStatId_MaxScaling() const
```

Границы Ctags · строки 134–137

```
136 Возвращает StatId_MaxScaling
```

<a id="sym-1523072"></a>

## DynamicRenderScaling::FBudget::GetStatId_CurrentScaling

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 139 · function

```
const TStatId & DynamicRenderScaling::FBudget::GetStatId_CurrentScaling() const
```

Границы Ctags · строки 139–142

```
141 Возвращает StatId_CurrentScaling
```

<a id="sym-1523073"></a>

## DynamicRenderScaling::FBudget::UE_NONCOPYABLE

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 161 · prototype

```
DynamicRenderScaling::FBudget::UE_NONCOPYABLE(FBudget)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1523074"></a>

## DynamicRenderScaling::TMap::TMap

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 176 · function

```
DynamicRenderScaling::TMap::TMap()
```

AST · строки 176–185

```
178 Вызывает Array.SetNum(FBudget::GetGlobalListSize())
179 Ветка препроцессора — #if !UE_BUILD_SHIPPING
180   Цикл — for (TLinkedList<FBudget*>::TIterator BudgetIt(FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
182     Записывает в Array[BudgetIt->BudgetId].Name значение BudgetIt->GetName()
```

<a id="sym-1523075"></a>

## DynamicRenderScaling::TMap::TMap

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 187 · function

```
DynamicRenderScaling::TMap::TMap(const Type & Value)
```

AST · строки 187–191

```
188 Инициализирует — : TMap()
190 Вызывает SetAll(Value)
```

<a id="sym-1523076"></a>

## DynamicRenderScaling::TMap::TMap

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 193 · prototype

```
DynamicRenderScaling::TMap::TMap(const TMap<Type> & Map)
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523077"></a>

## DynamicRenderScaling::TMap::~TMap

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 194 · prototype

```
DynamicRenderScaling::TMap::~TMap()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523078"></a>

## DynamicRenderScaling::TMap::SetAll

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 196 · function

```
void DynamicRenderScaling::TMap::SetAll(const Type & Value)
```

AST · строки 196–203

```
198 Вызывает Array.SetNum(FBudget::GetGlobalListSize())
199 Цикл — for (int32 i = 0; i < Array.Num(); i++)
201   Записывает в Array[i].Value значение Value
```

<a id="sym-1523079"></a>

## DynamicRenderScaling::TMap::operator []

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 205 · function

```
const Type & DynamicRenderScaling::TMap::operator [](const FBudget & Budget) const
```

Границы Ctags · строки 205–209

```
207 Вызывает check(Array.Num() == FBudget::GetGlobalListSize())
208 Возвращает Array[Budget.BudgetId].Value
```

<a id="sym-1523080"></a>

## DynamicRenderScaling::TMap::operator []

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 211 · function

```
Type & DynamicRenderScaling::TMap::operator [](const FBudget & Budget)
```

Границы Ctags · строки 211–215

```
213 Вызывает check(Array.Num() == FBudget::GetGlobalListSize())
214 Возвращает Array[Budget.BudgetId].Value
```

<a id="sym-1523081"></a>

## DynamicRenderScaling::TMap::operator []

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 217 · function

```
const Type & DynamicRenderScaling::TMap::operator [](const int32 BudgetId) const
```

Границы Ctags · строки 217–221

```
219 Вызывает check(Array.Num() == FBudget::GetGlobalListSize())
220 Возвращает Array[BudgetId].Value
```

<a id="sym-1523082"></a>

## DynamicRenderScaling::TMap::operator []

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 223 · function

```
Type & DynamicRenderScaling::TMap::operator [](const int32 BudgetId)
```

Границы Ctags · строки 223–227

```
225 Вызывает check(Array.Num() == FBudget::GetGlobalListSize())
226 Возвращает Array[BudgetId].Value
```

<a id="sym-1523083"></a>

## DynamicRenderScaling::FractionToPercentage

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 241 · function

```
float DynamicRenderScaling::FractionToPercentage(float Fraction)
```

AST · строки 241–244

```
243 Возвращает Fraction * 100.0f
```

<a id="sym-1523084"></a>

## DynamicRenderScaling::PercentageToFraction

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 246 · function

```
float DynamicRenderScaling::PercentageToFraction(float Percentage)
```

AST · строки 246–249

```
248 Возвращает Percentage / 100.0f
```

<a id="sym-1523085"></a>

## DynamicRenderScaling::GetPercentageCVarToFraction

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 251 · function

```
float DynamicRenderScaling::GetPercentageCVarToFraction(const TAutoConsoleVariable<float> & Percentage)
```

AST · строки 251–254

```
253 Возвращает PercentageToFraction(Percentage.GetValueOnAnyThread())
```

<a id="sym-1523086"></a>

## DynamicRenderScaling::IsSupported

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 257 · prototype

```
bool DynamicRenderScaling::IsSupported()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520537)

Комментарий исходника

```
Returns whether the DynamicRenderScaling API is supported
```

<a id="sym-1523087"></a>

## DynamicRenderScaling::UpdateHeuristicsSettings

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 260 · prototype

```
void DynamicRenderScaling::UpdateHeuristicsSettings()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519814)

Комментарий исходника

```
Updates all FBudget::GetSettings() with their new FHeuristicSettings.
```

<a id="sym-1523088"></a>

## DynamicRenderScaling::BeginFrame

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 263 · prototype

```
void DynamicRenderScaling::BeginFrame(const TMap<bool> & bIsBudgetEnabled)
```

Комментарий исходника

```
Begins recording GPU timings in RDG for all the different FBudgets.
```

<a id="sym-1523089"></a>

## DynamicRenderScaling::EndFrame

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 266 · prototype

```
void DynamicRenderScaling::EndFrame()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520539)

Комментарий исходника

```
Ends recording GPU timings in RDG for all the different FBudgets.
```

<a id="sym-1523090"></a>

## DynamicRenderScaling::GetLatestTimings

Source/Runtime/RenderCore/Public/DynamicRenderScaling.h, строка 269 · prototype

```
const TMap<uint64> & DynamicRenderScaling::GetLatestTimings()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520540)

Комментарий исходника

```
Returns the latest available timings.
```

<a id="sym-1523091"></a>

## FExtensibleUniformBufferTypeRegistry::New

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 30 · function

```
FExtensibleUniformBufferTypeRegistry FExtensibleUniformBufferTypeRegistry::New()
```

AST · строки 30–42

```
32 Возвращает FExtensibleUniformBufferTypeRegistry { ParameterStructType::FSourceDefinition::LayoutName, ParameterStructType::FSourceDefinition::TypeName, ParameterStructType::FSourceDefinition::ShaderVariableName, ParameterStructType::FSourceDefinition::StaticSlotName, ParameterStructType::FTypeInfo::FileName, ParameterStructType::FTypeInfo::FileLine, ParameterStructType::MaxSize }
```

<a id="sym-1523092"></a>

## FExtensibleUniformBufferTypeRegistry::Get

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 45 · prototype

```
FExtensibleUniformBufferTypeRegistry & FExtensibleUniformBufferTypeRegistry::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1523093"></a>

## FExtensibleUniformBufferTypeRegistry::FExtensibleUniformBufferTypeRegistry

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 47 · prototype

```
FExtensibleUniformBufferTypeRegistry::FExtensibleUniformBufferTypeRegistry(const TCHAR * LayoutName,const TCHAR * StructTypeName,const TCHAR * ShaderVariableName,const TCHAR * StaticSlotName,const ANSICHAR * FileName,const int32 FileLine,const uint64 MaxStructSize)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519815)

<a id="sym-1523094"></a>

## FExtensibleUniformBufferTypeRegistry::~FExtensibleUniformBufferTypeRegistry

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 55 · prototype

```
FExtensibleUniformBufferTypeRegistry::~FExtensibleUniformBufferTypeRegistry()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519816)

<a id="sym-1523095"></a>

## FExtensibleUniformBufferTypeRegistry::RegisterMember

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 57 · prototype

```
FMemberId FExtensibleUniformBufferTypeRegistry::RegisterMember(const TCHAR * Name,const FShaderParametersMetadata & StructMetadata,FShaderParameterStructConstructor DefaultValueConstructor)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519818)

<a id="sym-1523096"></a>

## FExtensibleUniformBufferTypeRegistry::GetStructMetadata

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 63 · prototype

```
FShaderParametersMetadata * FExtensibleUniformBufferTypeRegistry::GetStructMetadata()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519822)

<a id="sym-1523097"></a>

## FExtensibleUniformBufferMemberRegistration::Commit

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 75 · prototype

```
void FExtensibleUniformBufferMemberRegistration::Commit()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523098"></a>

## FExtensibleUniformBufferMemberRegistration::CommitAll

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 76 · prototype

```
void FExtensibleUniformBufferMemberRegistration::CommitAll()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519819)

<a id="sym-1523099"></a>

## FExtensibleUniformBufferMemberRegistration::Register

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 83 · prototype

```
void FExtensibleUniformBufferMemberRegistration::Register(FExtensibleUniformBufferMemberRegistration & Entry)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519821)

<a id="sym-1523100"></a>

## FExtensibleUniformBufferMemberRegistration::FExtensibleUniformBufferMemberRegistration

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 86 · function

```
FExtensibleUniformBufferMemberRegistration::FExtensibleUniformBufferMemberRegistration(const TCHAR * Name)
```

AST · строки 86–90

```
87 Инициализирует — : Name(Name)
89 Вызывает Register(*this)
```

<a id="sym-1523101"></a>

## FExtensibleUniformBufferMemberRegistration::~FExtensibleUniformBufferMemberRegistration

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 91 · prototype

```
FExtensibleUniformBufferMemberRegistration::~FExtensibleUniformBufferMemberRegistration()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523102"></a>

## FExtensibleUniformBufferMemberRegistration::GetInstances

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 94 · prototype

```
TArray<FExtensibleUniformBufferMemberRegistration * > & FExtensibleUniformBufferMemberRegistration::GetInstances()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519820)

<a id="sym-1523103"></a>

## TExtensibleUniformBufferMemberRegistration::TExtensibleUniformBufferMemberRegistration

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 103 · function

```
TExtensibleUniformBufferMemberRegistration::TExtensibleUniformBufferMemberRegistration(const TCHAR * Name,TShaderParameterStructConstructor<TMember> TemplatedDefaultValueConstructor)
```

AST · строки 103–112

```
104 Инициализирует — : FExtensibleUniformBufferMemberRegistration(Name)
106 Записывает в DefaultValueConstructor значение [=](void* Obj, const FShaderParametersMetadata& Metadata, FRDGBuilder& GraphBuilder) { check(&Metadata == TMember::FTypeInfo::GetStructMetadata()); TMember& Member = *(new(Obj) TMember()); TemplatedDefaultValueConstructor(Member, GraphBuilder); }
```

<a id="sym-1523104"></a>

## TExtensibleUniformBufferMemberRegistration::TExtensibleUniformBufferMemberRegistration::__anon6f47fb010102

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 107 · function

```
TExtensibleUniformBufferMemberRegistration::TExtensibleUniformBufferMemberRegistration::__anon6f47fb010102(void* Obj, const FShaderParametersMetadata& Metadata, FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 107–111

```
106 Захват лямбды — [=]
108 Вызывает check(&Metadata == TMember::FTypeInfo::GetStructMetadata())
109 Объявляет — TMember& Member = *(new(Obj) TMember());
110 Вызывает TemplatedDefaultValueConstructor(Member, GraphBuilder)
```

<a id="sym-1523105"></a>

## TExtensibleUniformBufferMemberRegistration::Commit

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 114 · function

```
void TExtensibleUniformBufferMemberRegistration::Commit()
```

AST · строки 114–120

```
116 Записывает в MemberId значение FRegistry::Get<ParameterStructType>().RegisterMember( *Name, *TShaderParameterStructTypeInfo<TMember>::GetStructMetadata(), DefaultValueConstructor)
```

<a id="sym-1523106"></a>

## TExtensibleUniformParametersBase::FTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 140 · function

```
const FShaderParametersMetadata * TExtensibleUniformParametersBase::FTypeInfo::GetStructMetadata()
```

AST · строки 140–144

```
142 Объявляет — FExtensibleUniformBufferTypeRegistry& Registry = FExtensibleUniformBufferTypeRegistry::Get<SelfType>();
143 Возвращает Registry.GetStructMetadata()
```

<a id="sym-1523107"></a>

## TExtensibleUniformParametersBase::GetContents

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 147 · function

```
const void * TExtensibleUniformParametersBase::GetContents() const
```

AST · строки 147–150

```
149 Возвращает Data
```

<a id="sym-1523108"></a>

## FExtensibleUniformBufferBase::GetBufferGeneric

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 186 · prototype

```
FRDGUniformBuffer * FExtensibleUniformBufferBase::GetBufferGeneric(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519827)

Комментарий исходника

```
Get and re-create the UB if the cached parameters are modified.
```

<a id="sym-1523109"></a>

## FExtensibleUniformBufferBase::GetBufferRHI

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 188 · prototype

```
FRHIUniformBuffer * FExtensibleUniformBufferBase::GetBufferRHI(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519828)

<a id="sym-1523110"></a>

## FExtensibleUniformBufferBase::GetDebugInfo

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 197 · prototype

```
TArray<FDebugMemberInfo> FExtensibleUniformBufferBase::GetDebugInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1523111"></a>

## FExtensibleUniformBufferBase::FParameterTypeAdaptor::FParameterTypeAdaptor

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 207 · function

```
FExtensibleUniformBufferBase::FParameterTypeAdaptor::FParameterTypeAdaptor(const FShaderParametersMetadata & InStructMetadata,const FExtensibleUniformBufferTypeRegistry & InRegistry)
```

AST · строки 207–210

```
208 Инициализирует — : StructMetadata(InStructMetadata) , Registry(InRegistry)
210 Пустое тело функции.
```

<a id="sym-1523112"></a>

## FExtensibleUniformBufferBase::FParameterTypeAdaptor::~FParameterTypeAdaptor

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 211 · prototype

```
FExtensibleUniformBufferBase::FParameterTypeAdaptor::~FParameterTypeAdaptor()
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523113"></a>

## FExtensibleUniformBufferBase::FParameterTypeAdaptor::BuildRDGUniformBuffer

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 213 · prototype

```
FRDGUniformBuffer * FExtensibleUniformBufferBase::FParameterTypeAdaptor::BuildRDGUniformBuffer(FRDGBuilder & GraphBuilder,FExtensibleUniformBufferBase & Buffer) const
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523114"></a>

## FExtensibleUniformBufferBase::FExtensibleUniformBufferBase

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 218 · prototype

```
FExtensibleUniformBufferBase::FExtensibleUniformBufferBase(FParameterTypeAdaptor & InParameterTypeAdaptor)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519823)

<a id="sym-1523115"></a>

## FExtensibleUniformBufferBase::Set

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 225 · prototype

```
bool FExtensibleUniformBufferBase::Set(const FMemberId MemberId,const void * Value,const int32 ValueSize)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519824)

Комментарий исходника

```
Set a field in the parameter struct.
The change will be reflected in any buffer that GetBuffer() returns after this call.
Returns true if anything actually changed.
```

<a id="sym-1523116"></a>

## FExtensibleUniformBufferBase::Get

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 231 · prototype

```
const void * FExtensibleUniformBufferBase::Get(const FMemberId MemberId,const int32 ExpectedValueSize) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519825)

Комментарий исходника

```
Retrieve a field in the parameter struct.
If the field has not been set, this will return null;
```

<a id="sym-1523117"></a>

## FExtensibleUniformBufferBase::GetOrDefault

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 237 · prototype

```
const void * FExtensibleUniformBufferBase::GetOrDefault(const FMemberId MemberId,const int32 ExpectedValueSize,FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519826)

Комментарий исходника

```
Retrieve a field in the parameter struct.
If the field has not been set, this will set a default value;
```

<a id="sym-1523118"></a>

## TExtensibleUniformBuffer::TParameterTypeAdaptor::Get

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 260 · function

```
TParameterTypeAdaptor & TExtensibleUniformBuffer::TParameterTypeAdaptor::Get()
```

Границы Ctags · строки 260–264

```
262 Объявляет — static TParameterTypeAdaptor Instance{};
263 Возвращает Instance
```

<a id="sym-1523119"></a>

## TExtensibleUniformBuffer::TParameterTypeAdaptor::TParameterTypeAdaptor

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 266 · function

```
TExtensibleUniformBuffer::TParameterTypeAdaptor::TParameterTypeAdaptor()
```

AST · строки 266–268

```
267 Инициализирует — : FParameterTypeAdaptor(*ParameterStructType::FTypeInfo::GetStructMetadata(), FExtensibleUniformBufferTypeRegistry::Get<ParameterStructType>())
268 Пустое тело функции.
```

<a id="sym-1523120"></a>

## TExtensibleUniformBuffer::TParameterTypeAdaptor::~TParameterTypeAdaptor

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 270 · prototype

```
TExtensibleUniformBuffer::TParameterTypeAdaptor::~TParameterTypeAdaptor()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523121"></a>

## TExtensibleUniformBuffer::TParameterTypeAdaptor::BuildRDGUniformBuffer

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 272 · function

```
FRDGUniformBuffer * TExtensibleUniformBuffer::TParameterTypeAdaptor::BuildRDGUniformBuffer(FRDGBuilder & GraphBuilder,FExtensibleUniformBufferBase & Container) const
```

AST · строки 272–278

```
274 Объявляет — ParameterStructType* ParameterStruct = GraphBuilder.AllocObject<ParameterStructType>();
275 Объявляет — FDerivedExtensibleUniformBuffer& DerivedContainer = static_cast<FDerivedExtensibleUniformBuffer&>(Container);
276 Вызывает FPlatformMemory::Memcpy(ParameterStruct->Data, DerivedContainer.CachedData.GetData(), DerivedContainer.CachedData.Num())
277 Возвращает GraphBuilder.CreateUniformBuffer(ParameterStruct)
```

<a id="sym-1523122"></a>

## TExtensibleUniformBuffer::TExtensibleUniformBuffer

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 282 · function

```
TExtensibleUniformBuffer::TExtensibleUniformBuffer()
```

AST · строки 282–284

```
283 Инициализирует — : FExtensibleUniformBufferBase(TParameterTypeAdaptor::Get())
284 Пустое тело функции.
```

<a id="sym-1523123"></a>

## TExtensibleUniformBuffer::Set

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 292 · function

```
bool TExtensibleUniformBuffer::Set(const TMemberRegistration<TMember> & Registration,const TMember & Value)
```

AST · строки 292–295

```
294 Возвращает FExtensibleUniformBufferBase::Set(Registration.MemberId, &Value, TMember::FTypeInfo::GetStructMetadata()->GetSize())
```

<a id="sym-1523124"></a>

## TExtensibleUniformBuffer::Get

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 302 · function

```
const TMember & TExtensibleUniformBuffer::Get(const TMemberRegistration<TMember> & Registration) const
```

Границы Ctags · строки 302–307

```
304 Объявляет — const void* Ptr = FExtensibleUniformBufferBase::Get(Registration.MemberId, TMember::FTypeInfo::GetStructMetadata()->GetSize());
305 Вызывает checkf(Ptr, TEXT("%s has not been set yet"), *Registration.Name)
306 Возвращает *reinterpret_cast<const TMember*>(Ptr)
```

<a id="sym-1523125"></a>

## TExtensibleUniformBuffer::GetOrDefault

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 314 · function

```
const TMember & TExtensibleUniformBuffer::GetOrDefault(const TMemberRegistration<TMember> & Registration,FRDGBuilder & GraphBuilder) const
```

Границы Ctags · строки 314–317

```
316 Возвращает *reinterpret_cast<const TMember*>(FExtensibleUniformBufferBase::GetOrDefault(Registration.MemberId, TMember::FTypeInfo::GetStructMetadata()->GetSize(), GraphBuilder))
```

<a id="sym-1523126"></a>

## TExtensibleUniformBuffer::GetBuffer

Source/Runtime/RenderCore/Public/ExtensibleUniformBuffer.h, строка 320 · function

```
TRDGUniformBufferRef<ParameterStructType> TExtensibleUniformBuffer::GetBuffer(FRDGBuilder & GraphBuilder)
```

AST · строки 320–323

```
322 Возвращает static_cast<TRDGUniformBufferRef<ParameterStructType>>(FExtensibleUniformBufferBase::GetBufferGeneric(GraphBuilder))
```

<a id="sym-1523127"></a>

## FGBufferPacking::FGBufferPacking

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 130 · function

```
FGBufferPacking::FGBufferPacking()
```

AST · строки 130–140

```
132 Записывает в bIsValid значение false
133 Записывает в bFull значение false
134 Записывает в TargetIndex значение -1
135 Записывает в DstChannelIndex значение -1
136 Записывает в SrcChannelIndex значение -1
137 Записывает в DstBitStart значение -1
138 Записывает в SrcBitStart значение -1
139 Записывает в BitNum значение -1
```

<a id="sym-1523128"></a>

## FGBufferPacking::FGBufferPacking

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 143 · function

```
FGBufferPacking::FGBufferPacking(int32 InTargetIndex,int32 InSrcChannelIndex,int32 InDstChannelIndex)
```

AST · строки 143–153

```
145 Записывает в bIsValid значение true
146 Записывает в bFull значение true
147 Записывает в TargetIndex значение InTargetIndex
148 Записывает в DstChannelIndex значение InDstChannelIndex
149 Записывает в SrcChannelIndex значение InSrcChannelIndex
150 Записывает в DstBitStart значение -1
151 Записывает в SrcBitStart значение -1
152 Записывает в BitNum значение -1
```

<a id="sym-1523129"></a>

## FGBufferPacking::FGBufferPacking

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 156 · function

```
FGBufferPacking::FGBufferPacking(int32 InTargetIndex,int32 InSrcChannelIndex,int32 InDstChannelIndex,int32 InSrcBitStart,int32 InDstBitStart,int32 InBitNum)
```

AST · строки 156–166

```
158 Записывает в bIsValid значение true
159 Записывает в bFull значение false
160 Записывает в TargetIndex значение InTargetIndex
161 Записывает в DstChannelIndex значение InDstChannelIndex
162 Записывает в SrcChannelIndex значение InSrcChannelIndex
163 Записывает в DstBitStart значение InDstBitStart
164 Записывает в SrcBitStart значение InSrcBitStart
165 Записывает в BitNum значение InBitNum
```

<a id="sym-1523130"></a>

## FGBufferItem::FGBufferItem

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 182 · function

```
FGBufferItem::FGBufferItem()
```

AST · строки 182–194

```
184 Записывает в bIsValid значение false
185 Записывает в bQuantizationBias значение false
186 Записывает в BufferSlot значение GBS_Invalid
187 Записывает в Compression значение GBC_Invalid
188 Записывает в Checker значение GBCH_Invalid
190 Цикл — for (int32 I = 0; I < 4; I++)
192   Записывает в Packing[I] значение {}
```

<a id="sym-1523131"></a>

## FGBufferItem::FGBufferItem

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 196 · function

```
FGBufferItem::FGBufferItem(EGBufferSlot InBufferSlot,EGBufferCompression InCompression,EGBufferChecker InChecker)
```

AST · строки 196–208

```
198 Записывает в bIsValid значение true
199 Записывает в bQuantizationBias значение false
200 Записывает в BufferSlot значение InBufferSlot
201 Записывает в Compression значение InCompression
202 Записывает в Checker значение InChecker
204 Цикл — for (int32 I = 0; I < 4; I++)
206   Записывает в Packing[I] значение {}
```

<a id="sym-1523132"></a>

## FGBufferTarget::FGBufferTarget

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 222 · function

```
FGBufferTarget::FGBufferTarget()
```

AST · строки 222–229

```
224 Записывает в TargetType значение GBT_Invalid
225 Записывает в bIsSrgb значение false
226 Записывает в bIsRenderTargetable значение false
227 Записывает в bIsShaderResource значение false
228 Записывает в bIsUsingExtraFlags значение false
```

<a id="sym-1523133"></a>

## FGBufferTarget::operator ==

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 231 · function

```
bool FGBufferTarget::operator ==(const FGBufferTarget & Rhs) const
```

AST · строки 231–239

```
233 Возвращает TargetType == Rhs.TargetType && TargetName == Rhs.TargetName && bIsSrgb == Rhs.bIsSrgb && bIsRenderTargetable == Rhs.bIsRenderTargetable && bIsShaderResource == Rhs.bIsShaderResource && bIsUsingExtraFlags == Rhs.bIsUsingExtraFlags
```

<a id="sym-1523134"></a>

## FGBufferTarget::Init

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 241 · function

```
void FGBufferTarget::Init(EGBufferType InTargetType,FString InTargetName,bool bInIsSrgb,bool bInIsRenderTargetable,bool bInIsShaderResource,bool bInIsUsingExtraFlags)
```

AST · строки 241–254

```
248 Записывает в TargetType значение InTargetType
249 Записывает в TargetName значение InTargetName
250 Записывает в bIsSrgb значение bInIsSrgb
251 Записывает в bIsRenderTargetable значение bInIsRenderTargetable
252 Записывает в bIsShaderResource значение bInIsShaderResource
253 Записывает в bIsUsingExtraFlags значение bInIsUsingExtraFlags
```

<a id="sym-1523135"></a>

## FGBufferParams::operator ==

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 303 · function

```
bool FGBufferParams::operator ==(const FGBufferParams & RHS) const
```

AST · строки 303–313

```
305 Возвращает ShaderPlatform == RHS.ShaderPlatform && LegacyFormatIndex == RHS.LegacyFormatIndex && bHasVelocity == RHS.bHasVelocity && bHasTangent == RHS.bHasTangent && bHasPrecShadowFactor == RHS.bHasPrecShadowFactor && bUsesVelocityDepth == RHS.bUsesVelocityDepth && bHasSingleLayerWaterSeparatedMainLight == RHS.bHasSingleLayerWaterSeparatedMainLight
```

<a id="sym-1523136"></a>

## FGBufferParams::operator !=

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 315 · function

```
bool FGBufferParams::operator !=(const FGBufferParams & RHS) const
```

AST · строки 315–318

```
317 Возвращает !(*this == RHS)
```

<a id="sym-1523137"></a>

## FindGBufferTargetByName

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 322 · prototype

```
int32 FindGBufferTargetByName(const FGBufferInfo & GBufferInfo,const FString & Name)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519835)

<a id="sym-1523138"></a>

## FindGBufferBindingByName

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 324 · prototype

```
FGBufferBinding FindGBufferBindingByName(const FGBufferInfo & GBufferInfo,const FString & Name,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519836)

<a id="sym-1523139"></a>

## FetchFullGBufferInfo

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 326 · prototype

```
FGBufferInfo FetchFullGBufferInfo(const FGBufferParams & Params)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519839)

<a id="sym-1523140"></a>

## IsGBufferInfoEqual

Source/Runtime/RenderCore/Public/GBufferInfo.h, строка 328 · prototype

```
bool IsGBufferInfoEqual(const FGBufferInfo & Lhs,const FGBufferInfo & Rhs)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519833)

<a id="sym-1523141"></a>

## ScheduleGPUDebugCrash

Source/Runtime/RenderCore/Public/GPUDebugCrashUtils.h, строка 9 · prototype

```
void ScheduleGPUDebugCrash(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519841)

<a id="sym-1523142"></a>

## GPUMessage::FScope::FScope

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 27 · prototype

```
GPUMessage::FScope::FScope(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519853)

<a id="sym-1523143"></a>

## GPUMessage::FScope::~FScope

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 28 · prototype

```
GPUMessage::FScope::~FScope()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519854)

<a id="sym-1523144"></a>

## GPUMessage::FSocket::FSocket

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 42 · prototype

```
GPUMessage::FSocket::FSocket()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523145"></a>

## GPUMessage::FSocket::FSocket

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 44 · function

```
GPUMessage::FSocket::FSocket(FSocket && Other)
```

AST · строки 44–47

```
46 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1523146"></a>

## GPUMessage::FSocket::operator =

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 49 · function

```
FSocket & GPUMessage::FSocket::operator =(FSocket && Other)
```

Границы Ctags · строки 49–55

```
51 Вызывает Reset()
52 Записывает в MessageId значение Other.MessageId
53 Записывает в Other.MessageId значение FMessageId::Null
54 Возвращает *this
```

<a id="sym-1523147"></a>

## GPUMessage::FSocket::~FSocket

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 57 · function

```
GPUMessage::FSocket::~FSocket()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Reset()
```

<a id="sym-1523148"></a>

## GPUMessage::FSocket::GetMessageId

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 62 · function

```
const FMessageId GPUMessage::FSocket::GetMessageId() const
```

AST · строки 62–62

```
62 Возвращает MessageId
```

<a id="sym-1523149"></a>

## GPUMessage::FSocket::Reset

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 64 · prototype

```
void GPUMessage::FSocket::Reset()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519852)

<a id="sym-1523150"></a>

## GPUMessage::FSocket::FSocket

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 67 · function

```
GPUMessage::FSocket::FSocket(FMessageId InMessageId)
```

AST · строки 67–69

```
68 Инициализирует — : MessageId(InMessageId)
69 Пустое тело функции.
```

<a id="sym-1523151"></a>

## GPUMessage::FReader::Read

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 83 · function

```
DataType GPUMessage::FReader::Read(const DataType & DefaultValue={})
```

AST · строки 83–90

```
85 Если (ensure(ReadOffset < PayloadSize))
87   Возвращает PayloadData[ReadOffset++]
89 Возвращает DefaultValue
```

<a id="sym-1523152"></a>

## GPUMessage::FReader::ReadCount

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 93 · function

```
TConstArrayView<uint32> GPUMessage::FReader::ReadCount(int32 Count)
```

AST · строки 93–99

```
95 Объявляет — TConstArrayView<uint32> Payload(PayloadData, PayloadSize);
96 Вызывает Payload.MidInline(ReadOffset, Count)
97 Обновляет ReadOffset операцией += с Payload.Num()
98 Возвращает Payload
```

<a id="sym-1523153"></a>

## GPUMessage::FReader::GetPayloadSize

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 101 · function

```
uint32 GPUMessage::FReader::GetPayloadSize() const
```

AST · строки 101–101

```
101 Возвращает PayloadSize
```

<a id="sym-1523154"></a>

## GPUMessage::FReader::FReader

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 104 · function

```
GPUMessage::FReader::FReader(FMessageId InMessageId,uint32 InPayloadSize,const uint32 * InPayloadData)
```

AST · строки 104–108

```
105 Инициализирует — : MessageId(InMessageId) , PayloadSize(InPayloadSize) , PayloadData(InPayloadData)
108 Пустое тело функции.
```

<a id="sym-1523155"></a>

## GPUMessage::FHandler::FHandler

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 122 · function

```
GPUMessage::FHandler::FHandler(const TCHAR * InName)
```

AST · строки 122–124

```
123 Инициализирует — : Name(InName)
124 Пустое тело функции.
```

<a id="sym-1523156"></a>

## GPUMessage::FHandler::~FHandler

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 126 · prototype

```
GPUMessage::FHandler::~FHandler()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523157"></a>

## GPUMessage::FHandler::Execute

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 128 · prototype

```
void GPUMessage::FHandler::Execute(FReader Message)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523158"></a>

## GPUMessage::FHandler::GetName

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 130 · function

```
const TCHAR * GPUMessage::FHandler::GetName() const
```

AST · строки 130–130

```
130 Возвращает Name
```

<a id="sym-1523159"></a>

## GPUMessage::TLambdaHandler::TLambdaHandler

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 141 · function

```
GPUMessage::TLambdaHandler::TLambdaHandler(const TCHAR * InDebugId,LambdaType && InLambda)
```

AST · строки 141–144

```
142 Инициализирует — : FHandler(InDebugId) , Lambda(MoveTemp(InLambda))
144 Пустое тело функции.
```

<a id="sym-1523160"></a>

## GPUMessage::TLambdaHandler::Execute

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 146 · function

```
void GPUMessage::TLambdaHandler::Execute(FReader Message)
```

Передаёт управление Lambda с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Lambda(Message)
```

<a id="sym-1523161"></a>

## GPUMessage::RegisterHandler

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 160 · prototype

```
FSocket GPUMessage::RegisterHandler(const TSharedPtr<FHandler> & Handler)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519855)

Комментарий исходника

```
Registers a persistent handler with the system. The FSocket object controls the lifetime of the handler. The handler
 execute function is called when a message is received. Messages may be delayed by several frames.
```

<a id="sym-1523162"></a>

## GPUMessage::RegisterHandler

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 164 · function

```
FSocket GPUMessage::RegisterHandler(const TCHAR * MessageDebugId,LambdaType && Lambda)
```

AST · строки 164–167

```
166 Возвращает RegisterHandler(TSharedPtr<FHandler>(new TLambdaHandler(MessageDebugId, MoveTemp(Lambda))))
```

<a id="sym-1523163"></a>

## GPUMessage::SHADER_PARAMETER_RDG_BUFFER_UAV

Source/Runtime/RenderCore/Public/GPUMessaging.h, строка 171 · prototype

```
FParameters, GPUMessage::SHADER_PARAMETER_RDG_BUFFER_UAV(RWStructuredBuffer<uint>,GPUMessageDataBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1781)

<a id="sym-1523164"></a>

## FGenerateMips::WillFormatSupportCompute

Source/Runtime/RenderCore/Public/GenerateMips.h, строка 35 · prototype

```
bool FGenerateMips::WillFormatSupportCompute(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519870)

<a id="sym-1523165"></a>

## FGenerateMips::Execute

Source/Runtime/RenderCore/Public/GenerateMips.h, строка 38 · prototype

```
void FGenerateMips::Execute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FGenerateMipsParams Params={},EGenerateMipsPass Pass=EGenerateMipsPass::AutoDetect)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519871)

Комментарий исходника

```
(ES3.1+) Generates mips for the requested RHI texture using the feature-level appropriate means (Compute, Raster, or Fixed-Function).
```

<a id="sym-1523166"></a>

## FGenerateMips::Execute

Source/Runtime/RenderCore/Public/GenerateMips.h, строка 46 · prototype

```
void FGenerateMips::Execute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FRHISamplerState * Sampler,EGenerateMipsPass Pass=EGenerateMipsPass::AutoDetect)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519872)

Комментарий исходника

```
(SM5+) Generates mips for the requested RDG texture using the requested compute / raster pass.
```

<a id="sym-1523167"></a>

## FGenerateMips::ExecuteCompute

Source/Runtime/RenderCore/Public/GenerateMips.h, строка 53 · prototype

```
void FGenerateMips::ExecuteCompute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FRHISamplerState * Sampler)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519868)

<a id="sym-1523168"></a>

## FGenerateMips::ExecuteCompute

Source/Runtime/RenderCore/Public/GenerateMips.h, строка 62 · prototype

```
void FGenerateMips::ExecuteCompute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FRHISamplerState * Sampler,FRDGBufferRef ConditionBuffer,uint32 Offset=0)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519869)

Комментарий исходника

```
(SM5+) Generate mips for the requested RDG texture using the compute pass conditionally.
if( uint(ConditionBuffer[Offset]) > 0)
Execute(...)
```

<a id="sym-1523169"></a>

## FGenerateMips::ExecuteRaster

Source/Runtime/RenderCore/Public/GenerateMips.h, строка 69 · prototype

```
void FGenerateMips::ExecuteRaster(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FRHISamplerState * Sampler)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 390](symbols-1520.md#sym-1519872)

<a id="sym-1523170"></a>

## FNullColorVertexBuffer::FNullColorVertexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 96 · prototype

```
FNullColorVertexBuffer::FNullColorVertexBuffer()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519921)

<a id="sym-1523171"></a>

## FNullColorVertexBuffer::~FNullColorVertexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 97 · prototype

```
FNullColorVertexBuffer::~FNullColorVertexBuffer()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519922)

<a id="sym-1523172"></a>

## FNullColorVertexBuffer::InitRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 99 · prototype

```
void FNullColorVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519923)

<a id="sym-1523173"></a>

## FNullColorVertexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 100 · prototype

```
void FNullColorVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519924)

<a id="sym-1523174"></a>

## FNullVertexBuffer::FNullVertexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 114 · prototype

```
FNullVertexBuffer::FNullVertexBuffer()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519925)

<a id="sym-1523175"></a>

## FNullVertexBuffer::~FNullVertexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 115 · prototype

```
FNullVertexBuffer::~FNullVertexBuffer()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519926)

<a id="sym-1523176"></a>

## FNullVertexBuffer::InitRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 117 · prototype

```
void FNullVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519927)

<a id="sym-1523177"></a>

## FNullVertexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 118 · prototype

```
void FNullVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519928)

<a id="sym-1523178"></a>

## FScreenSpaceVertexBuffer::InitRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 132 · prototype

```
void FScreenSpaceVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519929)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-1523179"></a>

## FTileVertexDeclaration::FTileVertexDeclaration

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 140 · prototype

```
FTileVertexDeclaration::FTileVertexDeclaration()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519930)

<a id="sym-1523180"></a>

## FTileVertexDeclaration::~FTileVertexDeclaration

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 141 · prototype

```
FTileVertexDeclaration::~FTileVertexDeclaration()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519931)

<a id="sym-1523181"></a>

## FTileVertexDeclaration::InitRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 143 · prototype

```
void FTileVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519932)

<a id="sym-1523182"></a>

## FTileVertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 144 · prototype

```
void FTileVertexDeclaration::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519933)

<a id="sym-1523183"></a>

## FCubeIndexBuffer::InitRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 157 · prototype

```
void FCubeIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519934)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-1523184"></a>

## FTwoTrianglesIndexBuffer::InitRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 167 · prototype

```
void FTwoTrianglesIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519935)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-1523185"></a>

## FEmptyResourceCollection::FEmptyResourceCollection

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 174 · prototype

```
FEmptyResourceCollection::FEmptyResourceCollection()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523186"></a>

## FEmptyResourceCollection::~FEmptyResourceCollection

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 175 · prototype

```
FEmptyResourceCollection::~FEmptyResourceCollection()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523187"></a>

## FEmptyResourceCollection::InitRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 177 · prototype

```
void FEmptyResourceCollection::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519936)

<a id="sym-1523188"></a>

## FEmptyResourceCollection::ReleaseRHI

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 178 · prototype

```
void FEmptyResourceCollection::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519937)

<a id="sym-1523189"></a>

## FGlobalDynamicVertexBufferAllocation::IsValid

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 206 · function

```
bool FGlobalDynamicVertexBufferAllocation::IsValid() const
```

Результат определяет оператор != для левого операнда Buffer и правого операнда nullptr.

AST · строки 206–209

```
208 Возвращает Buffer != nullptr
```

<a id="sym-1523190"></a>

## FGlobalDynamicVertexBuffer::FGlobalDynamicVertexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 220 · prototype

```
FGlobalDynamicVertexBuffer::FGlobalDynamicVertexBuffer()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523191"></a>

## FGlobalDynamicVertexBuffer::FGlobalDynamicVertexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 222 · function

```
FGlobalDynamicVertexBuffer::FGlobalDynamicVertexBuffer(FRHICommandListBase & InRHICmdList)
```

AST · строки 222–224

```
223 Инициализирует — : RHICmdList(&InRHICmdList)
224 Пустое тело функции.
```

<a id="sym-1523192"></a>

## FGlobalDynamicVertexBuffer::~FGlobalDynamicVertexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 226 · function

```
FGlobalDynamicVertexBuffer::~FGlobalDynamicVertexBuffer()
```

Передаёт управление Commit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает Commit()
```

<a id="sym-1523193"></a>

## FGlobalDynamicVertexBuffer::Init

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 231 · function

```
void FGlobalDynamicVertexBuffer::Init(FRHICommandListBase & InRHICmdList)
```

AST · строки 231–235

```
233 Вызывает check(VertexBuffers.IsEmpty())
234 Записывает в RHICmdList значение &InRHICmdList
```

<a id="sym-1523194"></a>

## FGlobalDynamicVertexBuffer::Allocate

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 242 · prototype

```
FAllocation FGlobalDynamicVertexBuffer::Allocate(uint32 SizeInBytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519948)

Комментарий исходника

```
Allocates space in the global vertex buffer.
@param SizeInBytes - The amount of memory to allocate in bytes.
@returns An FAllocation with information regarding the allocated memory.
```

<a id="sym-1523195"></a>

## FGlobalDynamicVertexBuffer::Commit

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 249 · prototype

```
void FGlobalDynamicVertexBuffer::Commit()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519950)

Комментарий исходника

```
Commits allocated memory to the GPU.
	WARNING: Once this buffer has been committed to the GPU, allocations
	remain valid only until the next call to Allocate!
```

<a id="sym-1523196"></a>

## FGlobalDynamicVertexBuffer::IsRenderAlarmLoggingEnabled

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 252 · prototype

```
bool FGlobalDynamicVertexBuffer::IsRenderAlarmLoggingEnabled() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519949)

Комментарий исходника

```
Returns true if log statements should be made because we exceeded GMaxVertexBytesAllocatedPerFrame
```

<a id="sym-1523197"></a>

## FGlobalDynamicIndexBufferAllocation::IsValid

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 271 · function

```
bool FGlobalDynamicIndexBufferAllocation::IsValid() const
```

Результат определяет оператор != для левого операнда Buffer и правого операнда nullptr.

AST · строки 271–274

```
273 Возвращает Buffer != nullptr
```

<a id="sym-1523198"></a>

## FGlobalDynamicIndexBufferAllocationEx::FGlobalDynamicIndexBufferAllocationEx

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 279 · function

```
FGlobalDynamicIndexBufferAllocationEx::FGlobalDynamicIndexBufferAllocationEx(const FGlobalDynamicIndexBufferAllocation & InRef,uint32 InNumIndices,uint32 InIndexStride)
```

AST · строки 279–283

```
280 Инициализирует — : FGlobalDynamicIndexBufferAllocation(InRef) , NumIndices(InNumIndices) , IndexStride(InIndexStride)
283 Пустое тело функции.
```

<a id="sym-1523199"></a>

## FGlobalDynamicIndexBuffer::FGlobalDynamicIndexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 302 · prototype

```
FGlobalDynamicIndexBuffer::FGlobalDynamicIndexBuffer()
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523200"></a>

## FGlobalDynamicIndexBuffer::FGlobalDynamicIndexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 304 · function

```
FGlobalDynamicIndexBuffer::FGlobalDynamicIndexBuffer(FRHICommandListBase & InRHICmdList)
```

AST · строки 304–306

```
305 Инициализирует — : RHICmdList(&InRHICmdList)
306 Пустое тело функции.
```

<a id="sym-1523201"></a>

## FGlobalDynamicIndexBuffer::~FGlobalDynamicIndexBuffer

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 308 · function

```
FGlobalDynamicIndexBuffer::~FGlobalDynamicIndexBuffer()
```

Передаёт управление Commit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает Commit()
```

<a id="sym-1523202"></a>

## FGlobalDynamicIndexBuffer::Init

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 313 · function

```
void FGlobalDynamicIndexBuffer::Init(FRHICommandListBase & InRHICmdList)
```

AST · строки 313–317

```
315 Вызывает check(IndexBuffers16.IsEmpty() && IndexBuffers32.IsEmpty())
316 Записывает в RHICmdList значение &InRHICmdList
```

<a id="sym-1523203"></a>

## FGlobalDynamicIndexBuffer::Allocate

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 325 · prototype

```
FAllocation FGlobalDynamicIndexBuffer::Allocate(uint32 NumIndices,uint32 IndexStride)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519951)

Комментарий исходника

```
Allocates space in the global index buffer.
@param NumIndices - The number of indices to allocate.
@param IndexStride - The size of an index (2 or 4 bytes).
@returns An FAllocation with information regarding the allocated memory.
```

<a id="sym-1523204"></a>

## FGlobalDynamicIndexBuffer::Allocate

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 333 · function

```
FAllocationEx FGlobalDynamicIndexBuffer::Allocate(uint32 NumIndices)
```

AST · строки 333–336

```
335 Возвращает FAllocationEx(Allocate(NumIndices, sizeof(IndexType)), NumIndices, sizeof(IndexType))
```

<a id="sym-1523205"></a>

## FGlobalDynamicIndexBuffer::Commit

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 343 · prototype

```
void FGlobalDynamicIndexBuffer::Commit()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519952)

Комментарий исходника

```
Commits allocated memory to the GPU.
	WARNING: Once this buffer has been committed to the GPU, allocations
	remain valid only until the next call to Allocate!
```

<a id="sym-1523206"></a>

## GlobalDynamicBuffer::GarbageCollect

Source/Runtime/RenderCore/Public/GlobalRenderResources.h, строка 353 · prototype

```
void GlobalDynamicBuffer::GarbageCollect()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519953)

<a id="sym-1523207"></a>

## FGlobalShaderMapId::FGlobalShaderMapId

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 49 · prototype

```
FGlobalShaderMapId::FGlobalShaderMapId(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519970)

Комментарий исходника

```
Create a global shader map Id for the given platform.
```

<a id="sym-1523208"></a>

## FGlobalShaderMapId::AppendKeyString

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 52 · prototype

```
void FGlobalShaderMapId::AppendKeyString(FString & KeyString,const TArray<FShaderTypeDependency> & Dependencies) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519971)

Комментарий исходника

```
Append to a string that will be used as a DDC key.
```

<a id="sym-1523209"></a>

## FGlobalShaderMapId::GetShaderFilenameToDependeciesMap

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 54 · function

```
const TMap<FString,TArray<FShaderTypeDependency>> & FGlobalShaderMapId::GetShaderFilenameToDependeciesMap() const
```

Границы Ctags · строки 54–54

```
54 Возвращает ShaderFilenameToDependenciesMap
```

<a id="sym-1523210"></a>

## FGlobalShaderMapId::WithEditorOnly

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 56 · prototype

```
bool FGlobalShaderMapId::WithEditorOnly() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519972)

<a id="sym-1523211"></a>

## FGlobalShaderMapId::GetShaderPermutationFlags

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 58 · function

```
EShaderPermutationFlags FGlobalShaderMapId::GetShaderPermutationFlags() const
```

AST · строки 58–58

```
58 Возвращает ::GetShaderPermutationFlags(LayoutParams)
```

<a id="sym-1523212"></a>

## FGlobalShaderPermutationParameters::FGlobalShaderPermutationParameters

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 76 · function

```
FGlobalShaderPermutationParameters::FGlobalShaderPermutationParameters(FName InGlobalShaderName,EShaderPlatform InShaderPlatform,int32 InPermutationId=0,EShaderPermutationFlags InFlags=EShaderPermutationFlags::HasEditorOnlyData)
```

AST · строки 76–79

```
77 Инициализирует — : FShaderPermutationParameters(InShaderPlatform, InPermutationId, InFlags) , GlobalShaderName(InGlobalShaderName)
79 Пустое тело функции.
```

<a id="sym-1523213"></a>

## FGlobalShaderType::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 100 · function

```
bool FGlobalShaderType::ShouldCompilePermutation(EShaderPlatform Platform,int32 PermutationId,EShaderPermutationFlags Flags) const
```

AST · строки 100–103

```
102 Возвращает FShaderType::ShouldCompilePermutation(FGlobalShaderPermutationParameters(GetFName(), Platform, PermutationId, Flags))
```

<a id="sym-1523214"></a>

## FGlobalShaderType::ShouldPrecachePermutation

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 105 · function

```
EShaderPermutationPrecacheRequest FGlobalShaderType::ShouldPrecachePermutation(EShaderPlatform Platform,int32 PermutationId,EShaderPermutationFlags Flags) const
```

AST · строки 105–108

```
107 Возвращает FShaderType::ShouldPrecachePermutation(FGlobalShaderPermutationParameters(GetFName(), Platform, PermutationId, Flags))
```

<a id="sym-1523215"></a>

## FGlobalShaderType::SetupCompileEnvironment

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 116 · prototype

```
void FGlobalShaderType::SetupCompileEnvironment(EShaderPlatform Platform,int32 PermutationId,EShaderPermutationFlags Flags,FShaderCompilerEnvironment & Environment) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519976)

Комментарий исходника

```
Sets up the environment used to compile an instance of this shader type.
@param Platform - Platform to compile for.
@param Environment - The shader compile environment that the function modifies.
```

<a id="sym-1523216"></a>

## FGlobalShaderType::ShouldCompilePipeline

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 119 · prototype

```
bool FGlobalShaderType::ShouldCompilePipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,EShaderPermutationFlags Flags)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519973)

<a id="sym-1523217"></a>

## FGlobalShaderType::ForEachCompiledPermutation

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 121 · prototype

```
bool FGlobalShaderType::ForEachCompiledPermutation(EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,TFunction<bool (int32)> Function)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519974)

<a id="sym-1523218"></a>

## FGlobalShaderMapContent::DECLARE_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 129 · prototype

```
FGlobalShaderMapContent::DECLARE_TYPE_LAYOUT(FGlobalShaderMapContent,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1523219"></a>

## FGlobalShaderMapContent::GetHashedSourceFilename

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 131 · function

```
const FHashedName & FGlobalShaderMapContent::GetHashedSourceFilename() const
```

Границы Ctags · строки 131–131

```
131 Возвращает HashedSourceFilename
```

<a id="sym-1523220"></a>

## FGlobalShaderMapContent::FGlobalShaderMapContent

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 134 · function

```
FGlobalShaderMapContent::FGlobalShaderMapContent(EShaderPlatform InPlatform,const FHashedName & InHashedSourceFilename)
```

AST · строки 134–137

```
135 Инициализирует — : Super(InPlatform) , HashedSourceFilename(InHashedSourceFilename)
137 Пустое тело функции.
```

<a id="sym-1523221"></a>

## FGlobalShaderMapContent::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 139 · prototype

```
FGlobalShaderMapContent::LAYOUT_FIELD(FHashedName,HashedSourceFilename)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523222"></a>

## FGlobalShaderMapSection::CreateFromArchive

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 147 · prototype

```
FGlobalShaderMapSection * FGlobalShaderMapSection::CreateFromArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519979)

<a id="sym-1523223"></a>

## FGlobalShaderMapSection::CreateFromCache

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 150 · prototype

```
FGlobalShaderMapSection * FGlobalShaderMapSection::CreateFromCache(FShaderCacheLoadContext & Ctx)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519980)

<a id="sym-1523224"></a>

## FGlobalShaderMapSection::Serialize

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 153 · prototype

```
bool FGlobalShaderMapSection::Serialize(FShaderSerializeContext & Ctx)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519981)

<a id="sym-1523225"></a>

## FGlobalShaderMapSection::GetShaderList

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 154 · prototype

```
void FGlobalShaderMapSection::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519984)

<a id="sym-1523226"></a>

## FGlobalShaderMapSection::GetShaderPipelineList

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 155 · prototype

```
void FGlobalShaderMapSection::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519985)

<a id="sym-1523227"></a>

## FGlobalShaderMapSection::FGlobalShaderMapSection

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 157 · function

```
FGlobalShaderMapSection::FGlobalShaderMapSection()
```

AST · строки 157–163

```
159 Ветка препроцессора — #if WITH_EDITOR
161   Вызывает FShaderMapBase::AssociateWithAsset(NAME_None)
```

<a id="sym-1523228"></a>

## FGlobalShaderMapSection::FGlobalShaderMapSection

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 165 · function

```
FGlobalShaderMapSection::FGlobalShaderMapSection(EShaderPlatform InPlatform,const FHashedName & InHashedSourceFilename)
```

AST · строки 165–169

```
166 Инициализирует — : FGlobalShaderMapSection()
168 Вызывает AssignContent(new FGlobalShaderMapContent(InPlatform, InHashedSourceFilename))
```

<a id="sym-1523229"></a>

## FGlobalShaderMapSection::GetShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 172 · function

```
TShaderRef<FShader> FGlobalShaderMapSection::GetShader(FShaderType * ShaderType,int32 PermutationId=0) const
```

AST · строки 172–175

```
174 Возвращает GetShader(GetShaderPlatform(), ShaderType, PermutationId)
```

<a id="sym-1523230"></a>

## FGlobalShaderMapSection::GetShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 177 · prototype

```
TShaderRef<FShader> FGlobalShaderMapSection::GetShader(EShaderPlatform ShaderPlatform,FShaderType * ShaderType,int32 PermutationId=0) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519982)

<a id="sym-1523231"></a>

## FGlobalShaderMapSection::GetShaderPipeline

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 178 · prototype

```
FShaderPipelineRef FGlobalShaderMapSection::GetShaderPipeline(const FShaderPipelineType * PipelineType) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519983)

<a id="sym-1523232"></a>

## FGlobalShaderMap::FGlobalShaderMap

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 184 · prototype

```
FGlobalShaderMap::FGlobalShaderMap(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519986)

<a id="sym-1523233"></a>

## FGlobalShaderMap::~FGlobalShaderMap

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 185 · prototype

```
FGlobalShaderMap::~FGlobalShaderMap()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519987)

<a id="sym-1523234"></a>

## FGlobalShaderMap::GetShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 187 · prototype

```
TShaderRef<FShader> FGlobalShaderMap::GetShader(FShaderType * ShaderType,int32 PermutationId=0) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519988)

<a id="sym-1523235"></a>

## FGlobalShaderMap::GetShaderPipeline

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 188 · prototype

```
FShaderPipelineRef FGlobalShaderMap::GetShaderPipeline(const FShaderPipelineType * PipelineType) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519989)

<a id="sym-1523236"></a>

## FGlobalShaderMap::GetShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 191 · function

```
TShaderRef<ShaderType> FGlobalShaderMap::GetShader() const
```

AST · строки 191–195

```
193 Вызывает ensureMsgf(ShaderType::GetStaticType().GetPermutationCount() == 1, TEXT("Failed to provide PermutationId for shader type %s with %u permutations"), ShaderType::GetStaticType().GetName(), ShaderType::GetStaticType().GetPermutationCount())
194 Возвращает GetShader<ShaderType>(0)
```

<a id="sym-1523237"></a>

## FGlobalShaderMap::GetShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 198 · function

```
TShaderRef<ShaderType> FGlobalShaderMap::GetShader(int32 PermutationId) const
```

AST · строки 198–208

```
200 Объявляет — TShaderRef<FShader> Shader = GetShader(&ShaderType::GetStaticType(), PermutationId);
201 Вызывает checkf(Shader.IsValid(), TEXT("Failed to find permutation %d of shader type %s in Platform %s"), PermutationId, ShaderType::GetStaticType().GetName(), *LegacyShaderPlatformToShaderFormat(Platform).ToString())
204 Вызывает ensureMsgf(ShaderType::ShouldPrecachePermutation(FGlobalShaderPermutationParameters(ShaderType::GetStaticType().GetFName(), Platform, PermutationId)) != EShaderPermutationPrecacheRequest::NotUsed, TEXT("Using a global shader permutation of %s which hasn't been requested for precaching at runtime. Check the implementation of ShouldPrecachePermutation on the global shader and make sure all required or development only permutations are requested for PSO precaching"), ShaderType::GetStaticType().GetName())
207 Возвращает TShaderRef<ShaderType>::Cast(Shader)
```

<a id="sym-1523238"></a>

## FGlobalShaderMap::GetShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 212 · function

```
TShaderRef<ShaderType> FGlobalShaderMap::GetShader(const typename ShaderType::FPermutationDomain & PermutationVector) const
```

AST · строки 212–215

```
214 Возвращает GetShader<ShaderType>(PermutationVector.ToDimensionValueId())
```

<a id="sym-1523239"></a>

## FGlobalShaderMap::HasShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 217 · function

```
bool FGlobalShaderMap::HasShader(FShaderType * Type,int32 PermutationId) const
```

AST · строки 217–220

```
219 Возвращает GetShader(Type, PermutationId).IsValid()
```

<a id="sym-1523240"></a>

## FGlobalShaderMap::HasShaderPipeline

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 222 · function

```
bool FGlobalShaderMap::HasShaderPipeline(const FShaderPipelineType * ShaderPipelineType) const
```

AST · строки 222–225

```
224 Возвращает GetShaderPipeline(ShaderPipelineType).IsValid()
```

<a id="sym-1523241"></a>

## FGlobalShaderMap::GetPlatform

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 227 · function

```
EShaderPlatform FGlobalShaderMap::GetPlatform() const
```

AST · строки 227–230

```
229 Возвращает Platform
```

<a id="sym-1523242"></a>

## FGlobalShaderMap::IsEmpty

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 232 · prototype

```
bool FGlobalShaderMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519993)

<a id="sym-1523243"></a>

## FGlobalShaderMap::IsComplete

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 235 · prototype

```
bool FGlobalShaderMap::IsComplete(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519994)

Комментарий исходника

```
Whether the shadermap has all the shader types it needs (i.e. ones that returned ShouldCompilePermutation)
```

<a id="sym-1523244"></a>

## FGlobalShaderMap::Empty

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 237 · prototype

```
void FGlobalShaderMap::Empty()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519996)

<a id="sym-1523245"></a>

## FGlobalShaderMap::ReleaseAllSections

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 238 · prototype

```
void FGlobalShaderMap::ReleaseAllSections()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519997)

<a id="sym-1523246"></a>

## FGlobalShaderMap::FindOrAddShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 240 · prototype

```
FShader * FGlobalShaderMap::FindOrAddShader(const FShaderType * ShaderType,int32 PermutationId,FShader * Shader)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519998)

<a id="sym-1523247"></a>

## FGlobalShaderMap::FindOrAddShaderPipeline

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 241 · prototype

```
FShaderPipeline * FGlobalShaderMap::FindOrAddShaderPipeline(const FShaderPipelineType * ShaderPipelineType,FShaderPipeline * ShaderPipeline)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519999)

<a id="sym-1523248"></a>

## FGlobalShaderMap::RemoveShaderTypePermutaion

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 243 · prototype

```
void FGlobalShaderMap::RemoveShaderTypePermutaion(const FShaderType * Type,int32 PermutationId)
```

[Разбор связанной реализации](symbols-1520.md#sym-1520000)

<a id="sym-1523249"></a>

## FGlobalShaderMap::RemoveShaderPipelineType

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 244 · prototype

```
void FGlobalShaderMap::RemoveShaderPipelineType(const FShaderPipelineType * ShaderPipelineType)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520001)

<a id="sym-1523250"></a>

## FGlobalShaderMap::AddSection

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 246 · prototype

```
void FGlobalShaderMap::AddSection(FGlobalShaderMapSection * InSection)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520002)

<a id="sym-1523251"></a>

## FGlobalShaderMap::FindSection

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 247 · prototype

```
FGlobalShaderMapSection * FGlobalShaderMap::FindSection(const FHashedName & HashedShaderFilename)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520003)

<a id="sym-1523252"></a>

## FGlobalShaderMap::FindOrAddSection

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 248 · prototype

```
FGlobalShaderMapSection * FGlobalShaderMap::FindOrAddSection(const FShaderType * ShaderType)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520004)

<a id="sym-1523253"></a>

## FGlobalShaderMap::LoadFromGlobalArchive

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 250 · prototype

```
void FGlobalShaderMap::LoadFromGlobalArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520006)

<a id="sym-1523254"></a>

## FGlobalShaderMap::SaveToGlobalArchive

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 251 · prototype

```
void FGlobalShaderMap::SaveToGlobalArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520005)

<a id="sym-1523255"></a>

## FGlobalShaderMap::BeginCreateAllShaders

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 253 · prototype

```
void FGlobalShaderMap::BeginCreateAllShaders()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519990)

<a id="sym-1523256"></a>

## FGlobalShaderMap::GetOutdatedTypes

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 256 · prototype

```
void FGlobalShaderMap::GetOutdatedTypes(TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes) const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519991)

<a id="sym-1523257"></a>

## FGlobalShaderMap::SaveShaderStableKeys

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 257 · prototype

```
void FGlobalShaderMap::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519992)

<a id="sym-1523258"></a>

## FGlobalShaderMap::GetFirstSection

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 260 · function

```
const FGlobalShaderMapSection * FGlobalShaderMap::GetFirstSection()
```

AST · строки 260–267

```
262 Если (const auto It = SectionMap.CreateConstIterator())
264   Возвращает It.Value()
266 Возвращает nullptr
```

<a id="sym-1523259"></a>

## FGlobalShader::FGlobalShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 289 · prototype

```
FGlobalShader::FGlobalShader()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523260"></a>

## FGlobalShader::FGlobalShader

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 291 · prototype

```
FGlobalShader::FGlobalShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519975)

<a id="sym-1523261"></a>

## FGlobalShader::SetParameters

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 294 · function

```
void FGlobalShader::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHIUniformBuffer * ViewUniformBuffer)
```

AST · строки 294–298

```
296 Объявляет — const auto& ViewUniformBufferParameter = static_cast<const FShaderUniformBufferParameter&>(GetUniformBufferParameter<TViewUniformShaderParameters>());
297 Вызывает SetUniformBufferParameter(BatchedParameters, ViewUniformBufferParameter, ViewUniformBuffer)
```

<a id="sym-1523262"></a>

## FGlobalShader::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 303 · function

```
void FGlobalShader::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & Environment)
```

Границы Ctags · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1523263"></a>

## FNULLPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 314 · function

```
bool FNULLPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 314–317

```
316 Возвращает true
```

<a id="sym-1523264"></a>

## FNULLPS::FNULLPS

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 319 · function

```
FNULLPS::FNULLPS()
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-1523265"></a>

## FNULLPS::FNULLPS

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 320 · function

```
FNULLPS::FNULLPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 320–323

```
320 Инициализирует — : FGlobalShader(Initializer)
322 Пустое тело функции.
```

<a id="sym-1523266"></a>

## GetGlobalShaderMap

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 333 · prototype

```
FGlobalShaderMap * GetGlobalShaderMap(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519977)

Комментарий исходника

```
Accesses the global shader map.  This is a global FGlobalShaderMap which contains an instance of each global shader type.

@param Platform Which platform's global shader map to use
@param bRefreshShaderMap If true, the existing global shader map will be tossed first
@return A reference to the global shader map.
```

<a id="sym-1523267"></a>

## PrimeGlobalShaderSourceHashCache

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 335 · prototype

```
void PrimeGlobalShaderSourceHashCache(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519978)

<a id="sym-1523268"></a>

## PrimeGlobalShaderSourceHashCache

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 337 · function

```
void PrimeGlobalShaderSourceHashCache()
```

AST · строки 337–341

```
339 Объявляет — EShaderPlatform Platform = GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel];
340 Вызывает PrimeGlobalShaderSourceHashCache(Platform, nullptr)
```

<a id="sym-1523269"></a>

## GetGlobalShaderMap

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 351 · function

```
FGlobalShaderMap * GetGlobalShaderMap(ERHIFeatureLevel::Type FeatureLevel)
```

Возвращает результат GetGlobalShaderMap с аргументами GShaderPlatformForFeatureLevel[FeatureLevel]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает GetGlobalShaderMap(GShaderPlatformForFeatureLevel[FeatureLevel])
```

<a id="sym-1523270"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 452 · prototype

```
ENUM_CLASS_FLAGS(ERecursiveShader)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1523271"></a>

## CreateRecursiveShaders

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 462 · prototype

```
void CreateRecursiveShaders()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520008)

Комментарий исходника

```
Called on the render thread when the global shader map is available to force-init certain global shaders as specified by GRequiredRecursiveShaders.
```

<a id="sym-1523272"></a>

## ForceInitGlobalShaderType

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 464 · prototype

```
void ForceInitGlobalShaderType(FShaderType & ShaderType)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520007)

<a id="sym-1523273"></a>

## ForceInitGlobalShaderType

Source/Runtime/RenderCore/Public/GlobalShader.h, строка 467 · function

```
void ForceInitGlobalShaderType()
```

AST · строки 467–470

```
469 Вызывает ForceInitGlobalShaderType(TShaderType::GetStaticType())
```

<a id="sym-1523274"></a>

## IsHDREnabled

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 8 · prototype

```
bool IsHDREnabled()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520296)

<a id="sym-1523275"></a>

## IsHDRAllowed

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 9 · prototype

```
bool IsHDRAllowed()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520297)

<a id="sym-1523276"></a>

## IsDefaultBackBufferLinearSDR

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 11 · prototype

```
bool IsDefaultBackBufferLinearSDR()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520298)

<a id="sym-1523277"></a>

## HDRGetMetaData

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 13 · prototype

```
void HDRGetMetaData(EDisplayOutputFormat & OutDisplayOutputFormat,EDisplayColorGamut & OutDisplayColorGamut,bool & OutbHDRSupported,const FVector2D & WindowTopLeft,const FVector2D & WindowBottomRight,void * OSWindow)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520307)

<a id="sym-1523278"></a>

## HDRGetMetaDataForWindow

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 27 · prototype

```
void HDRGetMetaDataForWindow(FHDRMetaData & OutHDRMetaData,const FVector2D & WindowTopLeft,const FVector2D & WindowBottomRight,void * OSWindow)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520308)

<a id="sym-1523279"></a>

## HDRConfigureCVars

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 29 · prototype

```
void HDRConfigureCVars(bool bIsHDREnabled,uint32 DisplayNits,bool bFromGameSettings)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520312)

<a id="sym-1523280"></a>

## HDRGetDefaultDisplayOutputFormat

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 30 · prototype

```
EDisplayOutputFormat HDRGetDefaultDisplayOutputFormat()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520300)

<a id="sym-1523281"></a>

## HDRGetDefaultDisplayColorGamut

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 31 · prototype

```
EDisplayColorGamut HDRGetDefaultDisplayColorGamut()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520301)

<a id="sym-1523282"></a>

## HDRGetDisplayMaximumLuminance

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 32 · prototype

```
float HDRGetDisplayMaximumLuminance()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520309)

<a id="sym-1523283"></a>

## HDRAddCustomMetaData

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 33 · prototype

```
void HDRAddCustomMetaData(void * OSWindow,EDisplayOutputFormat DisplayOutputFormat,EDisplayColorGamut DisplayColorGamut,bool bHDREnabled)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520304)

<a id="sym-1523284"></a>

## HDRRemoveCustomMetaData

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 34 · prototype

```
void HDRRemoveCustomMetaData(void * OSWindow)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520305)

<a id="sym-1523285"></a>

## GamutToXYZMatrix

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 35 · prototype

```
FMatrix44f GamutToXYZMatrix(EDisplayColorGamut ColorGamut)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520313)

<a id="sym-1523286"></a>

## XYZToGamutMatrix

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 36 · prototype

```
FMatrix44f XYZToGamutMatrix(EDisplayColorGamut ColorGamut)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520314)

<a id="sym-1523287"></a>

## ConvertPixelDataToSCRGB

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 37 · prototype

```
void ConvertPixelDataToSCRGB(TArray<FLinearColor> & InOutRawPixels,EDisplayOutputFormat Pixelformat)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520326)

<a id="sym-1523288"></a>

## FACESTonemapParams::FACESTonemapParams

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 55 · function

```
FACESTonemapParams::FACESTonemapParams()
```

AST · строки 55–66

```
56 Инициализирует — : ACESMinMaxData(2.50898620e-06f, 1e-4f, 692.651123f, 1000.0f) , ACESMidData(0.0822144598f, 4.80000019f, 1.55f, 1.0f) , ACESCoefsLow_0(-4.00000000f, -4.00000000f, -3.15737653f, -0.485249996f) , ACESCoefsHigh_0(-0.332863420f, 1.69534576f, 2.75812411f, 3.00000000f) , ACESCoefsLow_4(1.84773231f) , ACESCoefsHigh_4(3.0f) , ACESSceneColorMultiplier(1.5f) , ACESGamutCompression(0.0f)
64 Пустое тело функции.
```

<a id="sym-1523289"></a>

## HDRGetACESTonemapParams

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 78 · prototype

```
FACESTonemapParams HDRGetACESTonemapParams()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520310)

<a id="sym-1523290"></a>

## GetACESTonemapParameters

Source/Runtime/RenderCore/Public/HDRHelper.h, строка 81 · function

```
void GetACESTonemapParameters(FACESTonemapParametersType & ACESTonemapParameters)
```

AST с фрагментами · строки 81–95

```
83 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FACESTonemapParams TonemapperParams = HDRGetACESTonemapParams();
85 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ACESTonemapParameters.ACESMinMaxData = TonemapperParams.ACESMinMaxData;
88 Записывает в ACESTonemapParameters.ACESMidData значение TonemapperParams.ACESMidData
89 Записывает в ACESTonemapParameters.ACESCoefsLow_0 значение TonemapperParams.ACESCoefsLow_0
90 Записывает в ACESTonemapParameters.ACESCoefsHigh_0 значение TonemapperParams.ACESCoefsHigh_0
91 Записывает в ACESTonemapParameters.ACESCoefsLow_4 значение TonemapperParams.ACESCoefsLow_4
92 Записывает в ACESTonemapParameters.ACESCoefsHigh_4 значение TonemapperParams.ACESCoefsHigh_4
93 Записывает в ACESTonemapParameters.ACESSceneColorMultiplier значение TonemapperParams.ACESSceneColorMultiplier
94 Записывает в ACESTonemapParameters.ACESGamutCompression значение FMath::Clamp(TonemapperParams.ACESGamutCompression, 0.0f, 1.0f)
```

<a id="sym-1523291"></a>

## IRenderCaptureProvider::GetModularFeatureName

Source/Runtime/RenderCore/Public/IRenderCaptureProvider.h, строка 18 · function

```
FName IRenderCaptureProvider::GetModularFeatureName()
```

AST · строки 18–22

```
20 Объявляет — static FName FeatureName = FName("RenderCaptureProvider");
21 Возвращает FeatureName
```

<a id="sym-1523292"></a>

## IRenderCaptureProvider::IsAvailable

Source/Runtime/RenderCore/Public/IRenderCaptureProvider.h, строка 29 · function

```
bool IRenderCaptureProvider::IsAvailable()
```

AST · строки 29–34

```
32 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
33 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName())
```

<a id="sym-1523293"></a>

## IRenderCaptureProvider::Get

Source/Runtime/RenderCore/Public/IRenderCaptureProvider.h, строка 42 · function

```
IRenderCaptureProvider & IRenderCaptureProvider::Get()
```

Границы Ctags · строки 42–47

```
45 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
46 Возвращает IModularFeatures::Get().GetModularFeature<IRenderCaptureProvider>(GetModularFeatureName())
```

<a id="sym-1523294"></a>

## IRenderCaptureProvider::CanSupportSubmissionThread

Source/Runtime/RenderCore/Public/IRenderCaptureProvider.h, строка 50 · function

```
bool IRenderCaptureProvider::CanSupportSubmissionThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1523295"></a>

## IRenderCaptureProvider::CaptureFrame

Source/Runtime/RenderCore/Public/IRenderCaptureProvider.h, строка 71 · prototype

```
void IRenderCaptureProvider::CaptureFrame(FViewport * InViewport=nullptr,uint32 InFlags=0,FString const & InDestFileName=FString ())
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523296"></a>

## IRenderCaptureProvider::BeginCapture

Source/Runtime/RenderCore/Public/IRenderCaptureProvider.h, строка 80 · prototype

```
void IRenderCaptureProvider::BeginCapture(FRHICommandListImmediate * InRHICommandList,uint32 InFlags=0,FString const & InDestFileName=FString ())
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523297"></a>

## IRenderCaptureProvider::EndCapture

Source/Runtime/RenderCore/Public/IRenderCaptureProvider.h, строка 88 · prototype

```
void IRenderCaptureProvider::EndCapture(FRHICommandListImmediate * InRHICommandList)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523298"></a>

## IssueScalableLongGPUTask

Source/Runtime/RenderCore/Public/LongGPUTask.h, строка 10 · prototype

```
void IssueScalableLongGPUTask(FRHICommandListImmediate & RHICmdList,int32 NumIteration=-1)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520011)

<a id="sym-1523299"></a>

## MeasureLongGPUTaskExecutionTime

Source/Runtime/RenderCore/Public/LongGPUTask.h, строка 11 · prototype

```
void MeasureLongGPUTaskExecutionTime(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520012)

<a id="sym-1523300"></a>

## MediaShaders::CombineColorTransformAndOffset

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 103 · prototype

```
FMatrix MediaShaders::CombineColorTransformAndOffset(const FMatrix & InMatrix,const FVector & InYUVOffset)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520018)

Комментарий исходника

```
Combine color transform matrix with yuv offset in a single matrix
```

<a id="sym-1523301"></a>

## FMediaElementVertex::FMediaElementVertex

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 115 · function

```
FMediaElementVertex::FMediaElementVertex()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1523302"></a>

## FMediaElementVertex::FMediaElementVertex

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 117 · function

```
FMediaElementVertex::FMediaElementVertex(const FVector4f & InPosition,const FVector2f & InTextureCoordinate)
```

AST · строки 117–120

```
118 Инициализирует — : Position(InPosition) , TextureCoordinate(InTextureCoordinate)
120 Пустое тело функции.
```

<a id="sym-1523303"></a>

## CreateTempMediaVertexBuffer

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 123 · function

```
FBufferRHIRef CreateTempMediaVertexBuffer(FRHICommandListBase & RHICmdList,float ULeft=0.0f,float URight=1.0f,float VTop=0.0f,float VBottom=1.0f)
```

AST · строки 123–144

```
125 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FMediaElementVertex>(TEXT("TempMediaVertexBuffer"), 4) .AddUsage(EBufferUsageFlags::Volatile) .DetermineInitialState() .SetInitActionInitializer();
131 Объявляет — TRHIBufferInitializer<FMediaElementVertex> Vertices = RHICmdList.CreateBufferInitializer(CreateDesc);
133 Вызывает Vertices[0].Position.Set(-1.0f, 1.0f, 1.0f, 1.0f)
134 Вызывает Vertices[1].Position.Set(1.0f, 1.0f, 1.0f, 1.0f)
135 Вызывает Vertices[2].Position.Set(-1.0f, -1.0f, 1.0f, 1.0f)
136 Вызывает Vertices[3].Position.Set(1.0f, -1.0f, 1.0f, 1.0f)
138 Вызывает Vertices[0].TextureCoordinate.Set(ULeft, VTop)
139 Вызывает Vertices[1].TextureCoordinate.Set(URight, VTop)
140 Вызывает Vertices[2].TextureCoordinate.Set(ULeft, VBottom)
141 Вызывает Vertices[3].TextureCoordinate.Set(URight, VBottom)
143 Возвращает Vertices.Finalize()
```

<a id="sym-1523304"></a>

## FMediaVertexDeclaration::FMediaVertexDeclaration

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 152 · prototype

```
FMediaVertexDeclaration::FMediaVertexDeclaration()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520014)

<a id="sym-1523305"></a>

## FMediaVertexDeclaration::~FMediaVertexDeclaration

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 153 · prototype

```
FMediaVertexDeclaration::~FMediaVertexDeclaration()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520015)

<a id="sym-1523306"></a>

## FMediaVertexDeclaration::InitRHI

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 155 · prototype

```
void FMediaVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520016)

<a id="sym-1523307"></a>

## FMediaVertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 156 · prototype

```
void FMediaVertexDeclaration::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520017)

<a id="sym-1523308"></a>

## FMediaShadersVS::FMediaShadersVS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 174 · function

```
FMediaShadersVS::FMediaShadersVS()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1523309"></a>

## FMediaShadersVS::FMediaShadersVS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 177 · function

```
FMediaShadersVS::FMediaShadersVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 177–179

```
178 Инициализирует — : FGlobalShader(Initializer)
179 Пустое тело функции.
```

<a id="sym-1523310"></a>

## FAYUVConvertPS::FAYUVConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 196 · function

```
FAYUVConvertPS::FAYUVConvertPS()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1523311"></a>

## FAYUVConvertPS::FAYUVConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 198 · function

```
FAYUVConvertPS::FAYUVConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 198–200

```
199 Инициализирует — : FGlobalShader(Initializer)
200 Пустое тело функции.
```

<a id="sym-1523312"></a>

## FAYUVConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 202 · prototype

```
void FAYUVConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> AYUVTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520020)

<a id="sym-1523313"></a>

## FBMPConvertPS::FBMPConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 217 · function

```
FBMPConvertPS::FBMPConvertPS()
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1523314"></a>

## FBMPConvertPS::FBMPConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 219 · function

```
FBMPConvertPS::FBMPConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 219–221

```
220 Инициализирует — : FGlobalShader(Initializer)
221 Пустое тело функции.
```

<a id="sym-1523315"></a>

## FBMPConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 223 · prototype

```
void FBMPConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> BMPTexture,const FIntPoint & OutputDimensions,bool SrgbToLinear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520022)

<a id="sym-1523316"></a>

## FNV12ConvertPS::FNV12ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 240 · function

```
FNV12ConvertPS::FNV12ConvertPS()
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-1523317"></a>

## FNV12ConvertPS::FNV12ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 242 · function

```
FNV12ConvertPS::FNV12ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 242–244

```
243 Инициализирует — : FGlobalShader(Initializer)
244 Пустое тело функции.
```

<a id="sym-1523318"></a>

## FNV12ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 246 · prototype

```
void FNV12ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,FShaderResourceViewRHIRef SRV_Y,FShaderResourceViewRHIRef SRV_UV,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bSwapChroma,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520024)

<a id="sym-1523319"></a>

## FNV12ConvertAsBytesPS::FNV12ConvertAsBytesPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 264 · function

```
FNV12ConvertAsBytesPS::FNV12ConvertAsBytesPS()
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1523320"></a>

## FNV12ConvertAsBytesPS::FNV12ConvertAsBytesPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 266 · function

```
FNV12ConvertAsBytesPS::FNV12ConvertAsBytesPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 266–268

```
267 Инициализирует — : FGlobalShader(Initializer)
268 Пустое тело функции.
```

<a id="sym-1523321"></a>

## FNV12ConvertAsBytesPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 270 · prototype

```
void FNV12ConvertAsBytesPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> NV12Texture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bSwapChroma,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520026)

<a id="sym-1523322"></a>

## FNV21ConvertPS::FNV21ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 287 · function

```
FNV21ConvertPS::FNV21ConvertPS()
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1523323"></a>

## FNV21ConvertPS::FNV21ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 289 · function

```
FNV21ConvertPS::FNV21ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 289–291

```
290 Инициализирует — : FGlobalShader(Initializer)
291 Пустое тело функции.
```

<a id="sym-1523324"></a>

## FNV21ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 293 · prototype

```
void FNV21ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> NV21Texture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520028)

<a id="sym-1523325"></a>

## FP010ConvertPS::FP010ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 306 · function

```
FP010ConvertPS::FP010ConvertPS()
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1523326"></a>

## FP010ConvertPS::FP010ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 308 · function

```
FP010ConvertPS::FP010ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 308–310

```
309 Инициализирует — : FGlobalShader(Initializer)
310 Пустое тело функции.
```

<a id="sym-1523327"></a>

## FP010ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 312 · prototype

```
void FP010ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,FShaderResourceViewRHIRef SRV_Y,FShaderResourceViewRHIRef SRV_UV,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,const FMatrix44f & CSTransform,UE::Color::EEncoding Encoding,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520030)

<a id="sym-1523328"></a>

## FP010ConvertAsUINT16sPS::FP010ConvertAsUINT16sPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 325 · function

```
FP010ConvertAsUINT16sPS::FP010ConvertAsUINT16sPS()
```

AST · строки 325–325

```
325 Пустое тело функции.
```

<a id="sym-1523329"></a>

## FP010ConvertAsUINT16sPS::FP010ConvertAsUINT16sPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 327 · function

```
FP010ConvertAsUINT16sPS::FP010ConvertAsUINT16sPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 327–329

```
328 Инициализирует — : FGlobalShader(Initializer)
329 Пустое тело функции.
```

<a id="sym-1523330"></a>

## FP010ConvertAsUINT16sPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 331 · prototype

```
void FP010ConvertAsUINT16sPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,TRefCountPtr<FRHITexture> NV12Texture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,const FMatrix44f & CSTransform,UE::Color::EEncoding Encoding,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520032)

<a id="sym-1523331"></a>

## FP010_2101010ConvertPS::FP010_2101010ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 344 · function

```
FP010_2101010ConvertPS::FP010_2101010ConvertPS()
```

AST · строки 344–344

```
344 Пустое тело функции.
```

<a id="sym-1523332"></a>

## FP010_2101010ConvertPS::FP010_2101010ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 346 · function

```
FP010_2101010ConvertPS::FP010_2101010ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 346–348

```
347 Инициализирует — : FGlobalShader(Initializer)
348 Пустое тело функции.
```

<a id="sym-1523333"></a>

## FP010_2101010ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 350 · prototype

```
void FP010_2101010ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,FShaderResourceViewRHIRef SRV_Y,FShaderResourceViewRHIRef SRV_U,FShaderResourceViewRHIRef SRV_V,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,const FMatrix44f & CSTransform,UE::Color::EEncoding Encoding,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520034)

<a id="sym-1523334"></a>

## FRGBConvertPS::FRGBConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 365 · function

```
FRGBConvertPS::FRGBConvertPS()
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-1523335"></a>

## FRGBConvertPS::FRGBConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 367 · function

```
FRGBConvertPS::FRGBConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 367–369

```
368 Инициализирует — : FGlobalShader(Initializer)
369 Пустое тело функции.
```

<a id="sym-1523336"></a>

## FRGBConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 372 · prototype

```
void FRGBConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> RGBTexture,const FIntPoint & OutputDimensions,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520036)

<a id="sym-1523337"></a>

## FYCoCgConvertPS::FYCoCgConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 387 · function

```
FYCoCgConvertPS::FYCoCgConvertPS()
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-1523338"></a>

## FYCoCgConvertPS::FYCoCgConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 389 · function

```
FYCoCgConvertPS::FYCoCgConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 389–391

```
390 Инициализирует — : FGlobalShader(Initializer)
391 Пустое тело функции.
```

<a id="sym-1523339"></a>

## FYCoCgConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 394 · prototype

```
void FYCoCgConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YCoCgTexture,const FIntPoint & OutputDimensions,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520038)

<a id="sym-1523340"></a>

## FYCbCrConvertPS::FYCbCrConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 413 · function

```
FYCbCrConvertPS::FYCbCrConvertPS()
```

AST · строки 413–413

```
413 Пустое тело функции.
```

<a id="sym-1523341"></a>

## FYCbCrConvertPS::FYCbCrConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 415 · function

```
FYCbCrConvertPS::FYCbCrConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 415–417

```
416 Инициализирует — : FGlobalShader(Initializer)
417 Пустое тело функции.
```

<a id="sym-1523342"></a>

## FYCbCrConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 419 · prototype

```
void FYCbCrConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> LumaTexture,TRefCountPtr<FRHITexture> CbCrTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520040)

<a id="sym-1523343"></a>

## FYCbCrConvertPS_4x4Matrix::FYCbCrConvertPS_4x4Matrix

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 427 · function

```
FYCbCrConvertPS_4x4Matrix::FYCbCrConvertPS_4x4Matrix()
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-1523344"></a>

## FYCbCrConvertPS_4x4Matrix::FYCbCrConvertPS_4x4Matrix

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 429 · function

```
FYCbCrConvertPS_4x4Matrix::FYCbCrConvertPS_4x4Matrix(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 429–431

```
430 Инициализирует — : FYCbCrConvertPS(Initializer)
431 Пустое тело функции.
```

<a id="sym-1523345"></a>

## FUYVYConvertPS::FUYVYConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 449 · function

```
FUYVYConvertPS::FUYVYConvertPS()
```

AST · строки 449–449

```
449 Пустое тело функции.
```

<a id="sym-1523346"></a>

## FUYVYConvertPS::FUYVYConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 451 · function

```
FUYVYConvertPS::FUYVYConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 451–453

```
452 Инициализирует — : FGlobalShader(Initializer)
453 Пустое тело функции.
```

<a id="sym-1523347"></a>

## FUYVYConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 455 · prototype

```
void FUYVYConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> UYVYTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520042)

<a id="sym-1523348"></a>

## FYUVConvertPS::FYUVConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 471 · function

```
FYUVConvertPS::FYUVConvertPS()
```

AST · строки 471–471

```
471 Пустое тело функции.
```

<a id="sym-1523349"></a>

## FYUVConvertPS::FYUVConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 473 · function

```
FYUVConvertPS::FYUVConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 473–475

```
474 Инициализирует — : FGlobalShader(Initializer)
475 Пустое тело функции.
```

<a id="sym-1523350"></a>

## FYUVConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 478 · prototype

```
void FYUVConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YTexture,TRefCountPtr<FRHITexture> UTexture,TRefCountPtr<FRHITexture> VTexture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520044)

<a id="sym-1523351"></a>

## FYUVScaledConvertPS::FYUVScaledConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 493 · function

```
FYUVScaledConvertPS::FYUVScaledConvertPS()
```

AST · строки 493–493

```
493 Пустое тело функции.
```

<a id="sym-1523352"></a>

## FYUVScaledConvertPS::FYUVScaledConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 495 · function

```
FYUVScaledConvertPS::FYUVScaledConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 495–497

```
496 Инициализирует — : FGlobalShader(Initializer)
497 Пустое тело функции.
```

<a id="sym-1523353"></a>

## FYUVScaledConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 500 · prototype

```
void FYUVScaledConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YTexture,TRefCountPtr<FRHITexture> UTexture,TRefCountPtr<FRHITexture> VTexture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear,float YUVScale)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520046)

<a id="sym-1523354"></a>

## FYUVv216ConvertPS::FYUVv216ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 515 · function

```
FYUVv216ConvertPS::FYUVv216ConvertPS()
```

AST · строки 515–515

```
515 Пустое тело функции.
```

<a id="sym-1523355"></a>

## FYUVv216ConvertPS::FYUVv216ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 517 · function

```
FYUVv216ConvertPS::FYUVv216ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 517–519

```
518 Инициализирует — : FGlobalShader(Initializer)
519 Пустое тело функции.
```

<a id="sym-1523356"></a>

## FYUVv216ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 521 · prototype

```
void FYUVv216ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YUVTexture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bIsCbY0CrY1,bool bIsARGBFmt,bool bSwapChroma,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None,bool bUseBilinearSamplingForChroma=false)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520048)

<a id="sym-1523357"></a>

## FYUVv210ConvertPS::FYUVv210ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 537 · function

```
FYUVv210ConvertPS::FYUVv210ConvertPS()
```

AST · строки 537–537

```
537 Пустое тело функции.
```

<a id="sym-1523358"></a>

## FYUVv210ConvertPS::FYUVv210ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 539 · function

```
FYUVv210ConvertPS::FYUVv210ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 539–541

```
540 Инициализирует — : FGlobalShader(Initializer)
541 Пустое тело функции.
```

<a id="sym-1523359"></a>

## FYUVv210ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 543 · prototype

```
void FYUVv210ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YUVTexture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bIsCbY0CrY1,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None,MediaShaders::EChromaInterpolation ChromaInterpolation=MediaShaders::EChromaInterpolation::Enabled)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520050)

<a id="sym-1523360"></a>

## FYUVY416ConvertPS::FYUVY416ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 558 · function

```
FYUVY416ConvertPS::FYUVY416ConvertPS()
```

AST · строки 558–558

```
558 Пустое тело функции.
```

<a id="sym-1523361"></a>

## FYUVY416ConvertPS::FYUVY416ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 560 · function

```
FYUVY416ConvertPS::FYUVY416ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 560–562

```
561 Инициализирует — : FGlobalShader(Initializer)
562 Пустое тело функции.
```

<a id="sym-1523362"></a>

## FYUVY416ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 564 · prototype

```
void FYUVY416ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FShaderResourceViewRHIRef SRV_Y,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bIsARGBFmt,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520052)

<a id="sym-1523363"></a>

## FYUY2ConvertPS::FYUY2ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 581 · function

```
FYUY2ConvertPS::FYUY2ConvertPS()
```

AST · строки 581–581

```
581 Пустое тело функции.
```

<a id="sym-1523364"></a>

## FYUY2ConvertPS::FYUY2ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 583 · function

```
FYUY2ConvertPS::FYUY2ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 583–585

```
584 Инициализирует — : FGlobalShader(Initializer)
585 Пустое тело функции.
```

<a id="sym-1523365"></a>

## FYUY2ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 587 · prototype

```
void FYUY2ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YUY2Texture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520056)

<a id="sym-1523366"></a>

## FARGB16BigConvertPS::FARGB16BigConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 601 · function

```
FARGB16BigConvertPS::FARGB16BigConvertPS()
```

AST · строки 601–601

```
601 Пустое тело функции.
```

<a id="sym-1523367"></a>

## FARGB16BigConvertPS::FARGB16BigConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 603 · function

```
FARGB16BigConvertPS::FARGB16BigConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 603–605

```
604 Инициализирует — : FGlobalShader(Initializer)
605 Пустое тело функции.
```

<a id="sym-1523368"></a>

## FARGB16BigConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 607 · prototype

```
void FARGB16BigConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FShaderResourceViewRHIRef SRV,const FIntPoint & OutputDimensions,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520054)

<a id="sym-1523369"></a>

## FYVYUConvertPS::FYVYUConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 625 · function

```
FYVYUConvertPS::FYVYUConvertPS()
```

AST · строки 625–625

```
625 Пустое тело функции.
```

<a id="sym-1523370"></a>

## FYVYUConvertPS::FYVYUConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 627 · function

```
FYVYUConvertPS::FYVYUConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 627–629

```
628 Инициализирует — : FGlobalShader(Initializer)
629 Пустое тело функции.
```

<a id="sym-1523371"></a>

## FYVYUConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 631 · prototype

```
void FYVYUConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YVYUTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520058)

<a id="sym-1523372"></a>

## FRGB8toY8ConvertPS::FRGB8toY8ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 646 · function

```
FRGB8toY8ConvertPS::FRGB8toY8ConvertPS()
```

AST · строки 646–646

```
646 Пустое тело функции.
```

<a id="sym-1523373"></a>

## FRGB8toY8ConvertPS::FRGB8toY8ConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 648 · function

```
FRGB8toY8ConvertPS::FRGB8toY8ConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 648–650

```
649 Инициализирует — : FGlobalShader(Initializer)
650 Пустое тело функции.
```

<a id="sym-1523374"></a>

## FRGB8toY8ConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 652 · prototype

```
void FRGB8toY8ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> RGBATexture,const FVector4f & ColorTransform,bool LinearToSrgb)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520060)

<a id="sym-1523375"></a>

## FReadTextureExternalPS::FReadTextureExternalPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 665 · function

```
FReadTextureExternalPS::FReadTextureExternalPS()
```

AST · строки 665–665

```
665 Пустое тело функции.
```

<a id="sym-1523376"></a>

## FReadTextureExternalPS::FReadTextureExternalPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 667 · function

```
FReadTextureExternalPS::FReadTextureExternalPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 667–671

```
668 Инициализирует — : FGlobalShader(Initializer)
670 Вызывает InTexture.Bind(Initializer.ParameterMap, TEXT("InExternalTexture"), SPF_Mandatory)
```

<a id="sym-1523377"></a>

## FReadTextureExternalPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 673 · prototype

```
void FReadTextureExternalPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FTextureRHIRef TextureExt,FSamplerStateRHIRef SamplerState,const FLinearColor & ScaleRotation,const FLinearColor & Offset)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520062)

<a id="sym-1523378"></a>

## FReadTextureExternalPS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 675 · prototype

```
FReadTextureExternalPS::LAYOUT_FIELD(FShaderResourceParameter,InTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523379"></a>

## FRGB8toUYVY8ConvertPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 696 · prototype

```
FRGB8toUYVY8ConvertPS::SHADER_USE_PARAMETER_STRUCT(FRGB8toUYVY8ConvertPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1523380"></a>

## FRGB8toUYVY8ConvertPS::AllocateAndSetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 705 · prototype

```
FRGB8toUYVY8ConvertPS::FParameters * FRGB8toUYVY8ConvertPS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef RGBATexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGTextureRef OutputTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520063)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-1523381"></a>

## FRGB10toYUVv210ConvertPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 717 · prototype

```
FRGB10toYUVv210ConvertPS::SHADER_USE_PARAMETER_STRUCT(FRGB10toYUVv210ConvertPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1523382"></a>

## FRGB10toYUVv210ConvertPS::AllocateAndSetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 727 · prototype

```
FRGB10toYUVv210ConvertPS::FParameters * FRGB10toYUVv210ConvertPS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef RGBATexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGTextureRef OutputTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520064)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-1523383"></a>

## FModifyAlphaSwizzleRgbaPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 740 · prototype

```
FModifyAlphaSwizzleRgbaPS::SHADER_USE_PARAMETER_STRUCT(FModifyAlphaSwizzleRgbaPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1523384"></a>

## FModifyAlphaSwizzleRgbaPS::AllocateAndSetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 753 · prototype

```
FModifyAlphaSwizzleRgbaPS::FParameters * FModifyAlphaSwizzleRgbaPS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef RGBATexture,FRDGTextureRef OutputTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520065)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-1523385"></a>

## FVYUConvertPS::FVYUConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 770 · function

```
FVYUConvertPS::FVYUConvertPS()
```

AST · строки 770–770

```
770 Пустое тело функции.
```

<a id="sym-1523386"></a>

## FVYUConvertPS::FVYUConvertPS

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 772 · function

```
FVYUConvertPS::FVYUConvertPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 772–774

```
773 Инициализирует — : FGlobalShader(Initializer)
774 Пустое тело функции.
```

<a id="sym-1523387"></a>

## FVYUConvertPS::SetParameters

Source/Runtime/RenderCore/Public/MediaShaders.h, строка 776 · prototype

```
void FVYUConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> VYUTexture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod=MediaShaders::EToneMapMethod::None,const FLinearColor & UVRotation=FLinearColor (1.0f,0.0f,0.0f,1.0f),const FLinearColor & UVRotOffset=FLinearColor (0.0f,0.0f,0.0f,0.0f))
```

[Разбор связанной реализации](symbols-1521.md#sym-1520067)

<a id="sym-1523388"></a>

## FOculusVertexShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 25 · function

```
bool FOculusVertexShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1523389"></a>

## FOculusVertexShader::FOculusVertexShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 27 · function

```
FOculusVertexShader::FOculusVertexShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 27–29

```
27 Инициализирует — : FGlobalShader(Initializer)
29 Пустое тело функции.
```

<a id="sym-1523390"></a>

## FOculusVertexShader::FOculusVertexShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 30 · function

```
FOculusVertexShader::FOculusVertexShader()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1523391"></a>

## FOculusWhiteShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 38 · function

```
bool FOculusWhiteShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1523392"></a>

## FOculusWhiteShader::FOculusWhiteShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 40 · function

```
FOculusWhiteShader::FOculusWhiteShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 40–43

```
40 Инициализирует — : FGlobalShader(Initializer)
42 Пустое тело функции.
```

<a id="sym-1523393"></a>

## FOculusWhiteShader::FOculusWhiteShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 45 · function

```
FOculusWhiteShader::FOculusWhiteShader()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1523394"></a>

## FOculusBlackShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 53 · function

```
bool FOculusBlackShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1523395"></a>

## FOculusBlackShader::FOculusBlackShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 55 · function

```
FOculusBlackShader::FOculusBlackShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 55–58

```
55 Инициализирует — : FGlobalShader(Initializer)
57 Пустое тело функции.
```

<a id="sym-1523396"></a>

## FOculusBlackShader::FOculusBlackShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 60 · function

```
FOculusBlackShader::FOculusBlackShader()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1523397"></a>

## FOculusAlphaInverseShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 68 · function

```
bool FOculusAlphaInverseShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1523398"></a>

## FOculusAlphaInverseShader::FOculusAlphaInverseShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 70 · function

```
FOculusAlphaInverseShader::FOculusAlphaInverseShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 70–75

```
70 Инициализирует — : FGlobalShader(Initializer)
73 Вызывает InTexture.Bind(Initializer.ParameterMap, TEXT("InTexture"), SPF_Mandatory)
74 Вызывает InTextureSampler.Bind(Initializer.ParameterMap, TEXT("InTextureSampler"))
```

<a id="sym-1523399"></a>

## FOculusAlphaInverseShader::FOculusAlphaInverseShader

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 76 · function

```
FOculusAlphaInverseShader::FOculusAlphaInverseShader()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1523400"></a>

## FOculusAlphaInverseShader::SetParameters

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 78 · function

```
void FOculusAlphaInverseShader::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * Texture)
```

Передаёт управление SetTextureParameter с аргументами BatchedParameters, InTexture, InTextureSampler, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает SetTextureParameter(BatchedParameters, InTexture, InTextureSampler, Texture)
```

<a id="sym-1523401"></a>

## FOculusAlphaInverseShader::SetParameters

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 83 · function

```
void FOculusAlphaInverseShader::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHISamplerState * SamplerStateRHI,FRHITexture * TextureRHI)
```

Передаёт управление SetTextureParameter с аргументами BatchedParameters, InTexture, InTextureSampler, SamplerStateRHI, TextureRHI. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает SetTextureParameter(BatchedParameters, InTexture, InTextureSampler, SamplerStateRHI, TextureRHI)
```

<a id="sym-1523402"></a>

## FOculusAlphaInverseShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 89 · prototype

```
FOculusAlphaInverseShader::LAYOUT_FIELD(FShaderResourceParameter,InTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523403"></a>

## FOculusAlphaInverseShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 90 · prototype

```
FOculusAlphaInverseShader::LAYOUT_FIELD(FShaderResourceParameter,InTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523404"></a>

## FOculusCubemapPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 103 · function

```
bool FOculusCubemapPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1523405"></a>

## FOculusCubemapPS::FOculusCubemapPS

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 105 · function

```
FOculusCubemapPS::FOculusCubemapPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 105–111

```
105 Инициализирует — : FGlobalShader(Initializer)
108 Вызывает InTexture.Bind(Initializer.ParameterMap, TEXT("InTextureCube"), SPF_Mandatory)
109 Вызывает InTextureSampler.Bind(Initializer.ParameterMap, TEXT("InTextureSampler"))
110 Вызывает InFaceIndexParameter.Bind(Initializer.ParameterMap, TEXT("CubeFaceIndex"))
```

<a id="sym-1523406"></a>

## FOculusCubemapPS::FOculusCubemapPS

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 112 · function

```
FOculusCubemapPS::FOculusCubemapPS()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1523407"></a>

## FOculusCubemapPS::SetParameters

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 114 · function

```
void FOculusCubemapPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * Texture,int FaceIndex)
```

AST · строки 114–118

```
116 Вызывает SetTextureParameter(BatchedParameters, InTexture, InTextureSampler, Texture)
117 Вызывает SetShaderValue(BatchedParameters, InFaceIndexParameter, FaceIndex)
```

<a id="sym-1523408"></a>

## FOculusCubemapPS::SetParameters

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 120 · function

```
void FOculusCubemapPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHISamplerState * SamplerStateRHI,FRHITexture * TextureRHI,int FaceIndex)
```

AST · строки 120–124

```
122 Вызывает SetTextureParameter(BatchedParameters, InTexture, InTextureSampler, SamplerStateRHI, TextureRHI)
123 Вызывает SetShaderValue(BatchedParameters, InFaceIndexParameter, FaceIndex)
```

<a id="sym-1523409"></a>

## FOculusCubemapPS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 127 · prototype

```
FOculusCubemapPS::LAYOUT_FIELD(FShaderResourceParameter,InTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523410"></a>

## FOculusCubemapPS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 128 · prototype

```
FOculusCubemapPS::LAYOUT_FIELD(FShaderResourceParameter,InTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523411"></a>

## FOculusCubemapPS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OculusShaders.h, строка 129 · prototype

```
FOculusCubemapPS::LAYOUT_FIELD(FShaderParameter,InFaceIndexParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523412"></a>

## TOneColorVS::TOneColorVS

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 34 · function

```
TOneColorVS::TOneColorVS()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1523413"></a>

## TOneColorVS::TOneColorVS

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 38 · function

```
TOneColorVS::TOneColorVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 38–42

```
39 Инициализирует — : FGlobalShader(Initializer)
41 Вызывает DepthParameter.Bind(Initializer.ParameterMap, TEXT("InputDepth"), SPF_Mandatory)
```

<a id="sym-1523414"></a>

## TOneColorVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 44 · function

```
void TOneColorVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 44–49

```
46 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
47 Вызывает OutEnvironment.SetDefine(TEXT("USING_NDC_POSITIONS"), (uint32)(bUsingNDCPositions ? 1 : 0))
48 Вызывает OutEnvironment.SetDefine(TEXT("USING_LAYERS"), (uint32)(bUsingVertexLayers ? 1 : 0))
```

<a id="sym-1523415"></a>

## TOneColorVS::SetParameters

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 51 · function

```
void TOneColorVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,float Depth)
```

Передаёт управление SetShaderValue с аргументами BatchedParameters, DepthParameter, Depth. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает SetShaderValue(BatchedParameters, DepthParameter, Depth)
```

<a id="sym-1523416"></a>

## TOneColorVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 56 · function

```
bool TOneColorVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-1523417"></a>

## TOneColorVS::GetSourceFilename

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 61 · function

```
const TCHAR * TOneColorVS::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/OneColorShader.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает TEXT("/Engine/Private/OneColorShader.usf")
```

<a id="sym-1523418"></a>

## TOneColorVS::GetFunctionName

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 66 · function

```
const TCHAR * TOneColorVS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "MainVertexShader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает TEXT("MainVertexShader")
```

<a id="sym-1523419"></a>

## TOneColorVS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 72 · prototype

```
TOneColorVS::LAYOUT_FIELD(FShaderParameter,DepthParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523420"></a>

## FOneColorPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 82 · prototype

```
FOneColorPS::SHADER_USE_PARAMETER_STRUCT(FOneColorPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1523421"></a>

## FOneColorPS::RENDER_TARGET_BINDING_SLOTS

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 86 · prototype

```
FOneColorPS::RENDER_TARGET_BINDING_SLOTS()
```

[Одноимённые определения макроса](macros.md#macro-1726)

<a id="sym-1523422"></a>

## TOneColorPixelShaderMRT::TOneColorPixelShaderMRT

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 104 · prototype

```
TOneColorPixelShaderMRT::TOneColorPixelShaderMRT()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520069)

<a id="sym-1523423"></a>

## TOneColorPixelShaderMRT::TOneColorPixelShaderMRT

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 105 · prototype

```
TOneColorPixelShaderMRT::TOneColorPixelShaderMRT(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520070)

<a id="sym-1523424"></a>

## TOneColorPixelShaderMRT::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 107 · prototype

```
bool TOneColorPixelShaderMRT::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520071)

<a id="sym-1523425"></a>

## TOneColorPixelShaderMRT::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 108 · prototype

```
void TOneColorPixelShaderMRT::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520072)

<a id="sym-1523426"></a>

## FFillTextureCS::FFillTextureCS

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 118 · prototype

```
FFillTextureCS::FFillTextureCS()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520073)

<a id="sym-1523427"></a>

## FFillTextureCS::FFillTextureCS

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 119 · prototype

```
FFillTextureCS::FFillTextureCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520074)

<a id="sym-1523428"></a>

## FFillTextureCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 121 · prototype

```
bool FFillTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520075)

<a id="sym-1523429"></a>

## FFillTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 123 · prototype

```
FFillTextureCS::LAYOUT_FIELD(FShaderParameter,FillValue)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523430"></a>

## FFillTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 124 · prototype

```
FFillTextureCS::LAYOUT_FIELD(FShaderParameter,Params0)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523431"></a>

## FFillTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 125 · prototype

```
FFillTextureCS::LAYOUT_FIELD(FShaderParameter,Params1)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523432"></a>

## FFillTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 126 · prototype

```
FFillTextureCS::LAYOUT_FIELD(FShaderParameter,Params2)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523433"></a>

## FFillTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 127 · prototype

```
FFillTextureCS::LAYOUT_FIELD(FShaderResourceParameter,FillTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523434"></a>

## FLongGPUTaskPS::FLongGPUTaskPS

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 134 · prototype

```
FLongGPUTaskPS::FLongGPUTaskPS()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520009)

<a id="sym-1523435"></a>

## FLongGPUTaskPS::FLongGPUTaskPS

Source/Runtime/RenderCore/Public/OneColorShader.h, строка 135 · prototype

```
FLongGPUTaskPS::FLongGPUTaskPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520010)

<a id="sym-1523436"></a>

## FPackedNormal::FPackedNormal

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 26 · function

```
FPackedNormal::FPackedNormal()
```

Выполняет присваивание Vector.Packed из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в Vector.Packed значение 0
```

<a id="sym-1523437"></a>

## FPackedNormal::FPackedNormal

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 27 · function

```
FPackedNormal::FPackedNormal(const FVector3f & InVector)
```

AST · строки 27–27

```
27 Записывает в *this значение InVector
```

<a id="sym-1523438"></a>

## FPackedNormal::FPackedNormal

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 28 · function

```
FPackedNormal::FPackedNormal(const FVector3d & InVector)
```

AST · строки 28–28

```
28 Записывает в *this значение InVector
```

<a id="sym-1523439"></a>

## FPackedNormal::FPackedNormal

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 29 · function

```
FPackedNormal::FPackedNormal(const FVector4f & InVector)
```

AST · строки 29–29

```
29 Записывает в *this значение InVector
```

<a id="sym-1523440"></a>

## FPackedNormal::FPackedNormal

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 30 · function

```
FPackedNormal::FPackedNormal(const FVector4d & InVector)
```

AST · строки 30–30

```
30 Записывает в *this значение InVector
```

<a id="sym-1523441"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 34 · prototype

```
void FPackedNormal::operator =(const FVector3f & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523459)

<a id="sym-1523442"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 35 · prototype

```
void FPackedNormal::operator =(const FVector3d & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523460)

<a id="sym-1523443"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 36 · prototype

```
void FPackedNormal::operator =(const FVector4f & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523461)

<a id="sym-1523444"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 37 · prototype

```
void FPackedNormal::operator =(const FVector4d & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523462)

<a id="sym-1523445"></a>

## FPackedNormal::GetVectorRegister

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 38 · prototype

```
VectorRegister4Float FPackedNormal::GetVectorRegister() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523469)

<a id="sym-1523446"></a>

## FPackedNormal::ToFVector

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 40 · prototype

```
FVector FPackedNormal::ToFVector() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523465)

<a id="sym-1523447"></a>

## FPackedNormal::ToFVector3f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 41 · prototype

```
FVector3f FPackedNormal::ToFVector3f() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523466)

<a id="sym-1523448"></a>

## FPackedNormal::ToFVector4

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 42 · prototype

```
FVector4 FPackedNormal::ToFVector4() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523467)

<a id="sym-1523449"></a>

## FPackedNormal::ToFVector4f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 43 · prototype

```
FVector4f FPackedNormal::ToFVector4f() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523468)

<a id="sym-1523450"></a>

## FPackedNormal::Set

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 46 · function

```
void FPackedNormal::Set(const FVector & InVector)
```

AST · строки 46–46

```
46 Записывает в *this значение InVector
```

<a id="sym-1523451"></a>

## FPackedNormal::operator ==

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 50 · prototype

```
bool FPackedNormal::operator ==(const FPackedNormal & B) const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523463)

<a id="sym-1523452"></a>

## FPackedNormal::operator !=

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 51 · prototype

```
bool FPackedNormal::operator !=(const FPackedNormal & B) const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523464)

<a id="sym-1523453"></a>

## FPackedNormal::ToString

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 55 · function

```
FString FPackedNormal::ToString() const
```

AST · строки 55–58

```
57 Возвращает FString::Printf(TEXT("X=%d Y=%d Z=%d W=%d"), Vector.X, Vector.Y, Vector.Z, Vector.W)
```

<a id="sym-1523454"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 63 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FPackedNormal)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1523455"></a>

## FDeprecatedSerializedPackedNormal::operator FVector3f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 77 · function

```
FDeprecatedSerializedPackedNormal::operator FVector3f() const
```

Границы Ctags · строки 77–87

```
80 Объявляет — VectorRegister4Float VectorToUnpack = VectorLoadByte4(this);
81 Записывает в VectorToUnpack значение VectorMultiplyAdd(VectorToUnpack, VectorSetFloat1(1.0f / 127.5f), VectorSetFloat1(-1.0f))
83 Объявляет — FVector3f UnpackedVector;
84 Вызывает VectorStoreFloat3(VectorToUnpack, &UnpackedVector)
86 Возвращает UnpackedVector
```

<a id="sym-1523456"></a>

## FDeprecatedSerializedPackedNormal::operator FVector3d

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 89 · function

```
FDeprecatedSerializedPackedNormal::operator FVector3d() const
```

Границы Ctags · строки 89–93

```
91 Объявляет — FVector3f AsFloat = *this;
92 Возвращает FVector3d(AsFloat)
```

<a id="sym-1523457"></a>

## FDeprecatedSerializedPackedNormal::operator FVector4f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 95 · function

```
FDeprecatedSerializedPackedNormal::operator FVector4f() const
```

Границы Ctags · строки 95–105

```
98 Объявляет — VectorRegister4Float VectorToUnpack = VectorLoadByte4(this);
99 Записывает в VectorToUnpack значение VectorMultiplyAdd(VectorToUnpack, VectorSetFloat1(1.0f / 127.5f), VectorSetFloat1(-1.0f))
101 Объявляет — FVector4f UnpackedVector;
102 Вызывает VectorStore(VectorToUnpack, &UnpackedVector)
104 Возвращает UnpackedVector
```

<a id="sym-1523458"></a>

## FDeprecatedSerializedPackedNormal::operator FVector4d

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 107 · function

```
FDeprecatedSerializedPackedNormal::operator FVector4d() const
```

Границы Ctags · строки 107–111

```
109 Объявляет — FVector4f AsFloat = *this;
110 Возвращает FVector4d(AsFloat)
```

<a id="sym-1523459"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 116 · function

```
void FPackedNormal::operator =(const FVector3f & InVector)
```

AST · строки 116–123

```
118 Объявляет — const float Scale = MAX_int8;
119 Записывает в Vector.X значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int8, MAX_int8)
120 Записывает в Vector.Y значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int8, MAX_int8)
121 Записывает в Vector.Z значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int8, MAX_int8)
122 Записывает в Vector.W значение MAX_int8
```

<a id="sym-1523460"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 125 · function

```
void FPackedNormal::operator =(const FVector3d & InVector)
```

AST · строки 125–132

```
127 Объявляет — const float Scale = MAX_int8;
128 Записывает в Vector.X значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int8, MAX_int8)
129 Записывает в Vector.Y значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int8, MAX_int8)
130 Записывает в Vector.Z значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int8, MAX_int8)
131 Записывает в Vector.W значение MAX_int8
```

<a id="sym-1523461"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 134 · function

```
void FPackedNormal::operator =(const FVector4f & InVector)
```

AST · строки 134–141

```
136 Объявляет — const float Scale = MAX_int8;
137 Записывает в Vector.X значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int8, MAX_int8)
138 Записывает в Vector.Y значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int8, MAX_int8)
139 Записывает в Vector.Z значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int8, MAX_int8)
140 Записывает в Vector.W значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.W * Scale), MIN_int8, MAX_int8)
```

<a id="sym-1523462"></a>

## FPackedNormal::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 143 · function

```
void FPackedNormal::operator =(const FVector4d & InVector)
```

AST · строки 143–150

```
145 Объявляет — const float Scale = MAX_int8;
146 Записывает в Vector.X значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int8, MAX_int8)
147 Записывает в Vector.Y значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int8, MAX_int8)
148 Записывает в Vector.Z значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int8, MAX_int8)
149 Записывает в Vector.W значение (int8)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.W * Scale), MIN_int8, MAX_int8)
```

<a id="sym-1523463"></a>

## FPackedNormal::operator ==

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 152 · function

```
bool FPackedNormal::operator ==(const FPackedNormal & B) const
```

Результат определяет оператор == для левого операнда Vector.Packed и правого операнда B.Vector.Packed.

AST · строки 152–155

```
154 Возвращает Vector.Packed == B.Vector.Packed
```

<a id="sym-1523464"></a>

## FPackedNormal::operator !=

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 157 · function

```
bool FPackedNormal::operator !=(const FPackedNormal & B) const
```

AST · строки 157–160

```
159 Возвращает !(*this == B)
```

<a id="sym-1523465"></a>

## FPackedNormal::ToFVector

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 162 · function

```
FVector FPackedNormal::ToFVector() const
```

AST · строки 162–166

```
165 Возвращает FVector(ToFVector3f())
```

<a id="sym-1523466"></a>

## FPackedNormal::ToFVector3f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 168 · function

```
FVector3f FPackedNormal::ToFVector3f() const
```

AST · строки 168–175

```
170 Объявляет — VectorRegister4Float VectorToUnpack = GetVectorRegister();
172 Объявляет — FVector3f UnpackedVector;
173 Вызывает VectorStoreFloat3(VectorToUnpack, &UnpackedVector)
174 Возвращает UnpackedVector
```

<a id="sym-1523467"></a>

## FPackedNormal::ToFVector4

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 177 · function

```
FVector4 FPackedNormal::ToFVector4() const
```

AST · строки 177–181

```
180 Возвращает FVector4(ToFVector4f())
```

<a id="sym-1523468"></a>

## FPackedNormal::ToFVector4f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 183 · function

```
FVector4f FPackedNormal::ToFVector4f() const
```

AST · строки 183–190

```
185 Объявляет — VectorRegister4Float VectorToUnpack = GetVectorRegister();
187 Объявляет — FVector4f UnpackedVector;
188 Вызывает VectorStore(VectorToUnpack, &UnpackedVector)
189 Возвращает UnpackedVector
```

<a id="sym-1523469"></a>

## FPackedNormal::GetVectorRegister

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 192 · function

```
VectorRegister4Float FPackedNormal::GetVectorRegister() const
```

AST · строки 192–199

```
195 Объявляет — VectorRegister4Float VectorToUnpack = VectorLoadSignedByte4( this );
196 Записывает в VectorToUnpack значение VectorMultiply(VectorToUnpack, VectorSetFloat1(1.0f / 127.0f))
198 Возвращает VectorToUnpack
```

<a id="sym-1523470"></a>

## FPackedRGB10A2N::FPackedRGB10A2N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 229 · function

```
FPackedRGB10A2N::FPackedRGB10A2N()
```

Выполняет присваивание Vector.Packed из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в Vector.Packed значение 0
```

<a id="sym-1523471"></a>

## FPackedRGB10A2N::FPackedRGB10A2N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 230 · function

```
FPackedRGB10A2N::FPackedRGB10A2N(const FVector3f & InVector)
```

AST · строки 230–230

```
230 Записывает в *this значение InVector
```

<a id="sym-1523472"></a>

## FPackedRGB10A2N::FPackedRGB10A2N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 231 · function

```
FPackedRGB10A2N::FPackedRGB10A2N(const FVector3d & InVector)
```

AST · строки 231–231

```
231 Записывает в *this значение InVector
```

<a id="sym-1523473"></a>

## FPackedRGB10A2N::FPackedRGB10A2N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 232 · function

```
FPackedRGB10A2N::FPackedRGB10A2N(const FVector4f & InVector)
```

AST · строки 232–232

```
232 Записывает в *this значение InVector
```

<a id="sym-1523474"></a>

## FPackedRGB10A2N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 236 · prototype

```
void FPackedRGB10A2N::operator =(const FVector3f & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523484)

<a id="sym-1523475"></a>

## FPackedRGB10A2N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 237 · prototype

```
void FPackedRGB10A2N::operator =(const FVector3d & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523485)

<a id="sym-1523476"></a>

## FPackedRGB10A2N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 238 · prototype

```
void FPackedRGB10A2N::operator =(const FVector4f & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523486)

<a id="sym-1523477"></a>

## FPackedRGB10A2N::GetVectorRegister

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 240 · prototype

```
VectorRegister4Float FPackedRGB10A2N::GetVectorRegister() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523489)

<a id="sym-1523478"></a>

## FPackedRGB10A2N::Set

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 243 · function

```
void FPackedRGB10A2N::Set(const FVector3f & InVector)
```

AST · строки 243–243

```
243 Записывает в *this значение InVector
```

<a id="sym-1523479"></a>

## FPackedRGB10A2N::Set

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 244 · function

```
void FPackedRGB10A2N::Set(const FVector3d & InVector)
```

AST · строки 244–244

```
244 Записывает в *this значение InVector
```

<a id="sym-1523480"></a>

## FPackedRGB10A2N::Set

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 245 · function

```
void FPackedRGB10A2N::Set(const FVector4f & InVector)
```

AST · строки 245–245

```
245 Записывает в *this значение InVector
```

<a id="sym-1523481"></a>

## FPackedRGB10A2N::operator ==

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 249 · prototype

```
bool FPackedRGB10A2N::operator ==(const FPackedRGB10A2N & B) const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523487)

<a id="sym-1523482"></a>

## FPackedRGB10A2N::operator !=

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 250 · prototype

```
bool FPackedRGB10A2N::operator !=(const FPackedRGB10A2N & B) const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523488)

<a id="sym-1523483"></a>

## FPackedRGB10A2N::ToString

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 256 · function

```
FString FPackedRGB10A2N::ToString() const
```

AST · строки 256–259

```
258 Возвращает FString::Printf(TEXT("X=%d Y=%d Z=%d W=%d"), Vector.X, Vector.Y, Vector.Z, Vector.W)
```

<a id="sym-1523484"></a>

## FPackedRGB10A2N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 264 · function

```
void FPackedRGB10A2N::operator =(const FVector3f & InVector)
```

AST · строки 264–270

```
266 Записывает в Vector.X значение FMath::Clamp(FMath::TruncToInt32(InVector.X * 511.5f + 511.5f), 0, 1023)
267 Записывает в Vector.Y значение FMath::Clamp(FMath::TruncToInt32(InVector.Y * 511.5f + 511.5f), 0, 1023)
268 Записывает в Vector.Z значение FMath::Clamp(FMath::TruncToInt32(InVector.Z * 511.5f + 511.5f), 0, 1023)
269 Записывает в Vector.W значение 3
```

<a id="sym-1523485"></a>

## FPackedRGB10A2N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 272 · function

```
void FPackedRGB10A2N::operator =(const FVector3d & InVector)
```

AST · строки 272–278

```
274 Записывает в Vector.X значение FMath::Clamp(FMath::TruncToInt32(InVector.X * 511.5f + 511.5f), 0, 1023)
275 Записывает в Vector.Y значение FMath::Clamp(FMath::TruncToInt32(InVector.Y * 511.5f + 511.5f), 0, 1023)
276 Записывает в Vector.Z значение FMath::Clamp(FMath::TruncToInt32(InVector.Z * 511.5f + 511.5f), 0, 1023)
277 Записывает в Vector.W значение 3
```

<a id="sym-1523486"></a>

## FPackedRGB10A2N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 280 · function

```
void FPackedRGB10A2N::operator =(const FVector4f & InVector)
```

AST · строки 280–286

```
282 Записывает в Vector.X значение FMath::Clamp(FMath::TruncToInt32(InVector.X * 511.5f + 511.5f), 0, 1023)
283 Записывает в Vector.Y значение FMath::Clamp(FMath::TruncToInt32(InVector.Y * 511.5f + 511.5f), 0, 1023)
284 Записывает в Vector.Z значение FMath::Clamp(FMath::TruncToInt32(InVector.Z * 511.5f + 511.5f), 0, 1023)
285 Записывает в Vector.W значение FMath::Clamp(FMath::TruncToInt32(InVector.W * 1.5f + 1.5f), 0, 3)
```

<a id="sym-1523487"></a>

## FPackedRGB10A2N::operator ==

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 288 · function

```
bool FPackedRGB10A2N::operator ==(const FPackedRGB10A2N & B) const
```

Результат определяет оператор == для левого операнда Vector.Packed и правого операнда B.Vector.Packed.

AST · строки 288–291

```
290 Возвращает Vector.Packed == B.Vector.Packed
```

<a id="sym-1523488"></a>

## FPackedRGB10A2N::operator !=

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 293 · function

```
bool FPackedRGB10A2N::operator !=(const FPackedRGB10A2N & B) const
```

AST · строки 293–296

```
295 Возвращает !(*this == B)
```

<a id="sym-1523489"></a>

## FPackedRGB10A2N::GetVectorRegister

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 298 · function

```
VectorRegister4Float FPackedRGB10A2N::GetVectorRegister() const
```

AST · строки 298–305

```
300 Объявляет — VectorRegister4Float VectorToUnpack = VectorLoadURGB10A2N((void*)this);
301 Записывает в VectorToUnpack значение VectorMultiplyAdd(VectorToUnpack, MakeVectorRegister(2.0f, 2.0f, 2.0f, 2.0f), MakeVectorRegister(-1.0f, -1.0f, -1.0f, -1.0f))
302 Вызывает VectorResetFloatRegisters()
304 Возвращает VectorToUnpack
```

<a id="sym-1523490"></a>

## FPackedRGBA16N::FPackedRGBA16N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 320 · function

```
FPackedRGBA16N::FPackedRGBA16N()
```

AST · строки 320–320

```
320 Записывает в X значение 0
320 Записывает в Y значение 0
320 Записывает в Z значение 0
320 Записывает в W значение 0
```

<a id="sym-1523491"></a>

## FPackedRGBA16N::FPackedRGBA16N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 321 · function

```
FPackedRGBA16N::FPackedRGBA16N(const FVector3d & InVector)
```

AST · строки 321–321

```
321 Записывает в *this значение InVector
```

<a id="sym-1523492"></a>

## FPackedRGBA16N::FPackedRGBA16N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 322 · function

```
FPackedRGBA16N::FPackedRGBA16N(const FVector3f & InVector)
```

AST · строки 322–322

```
322 Записывает в *this значение InVector
```

<a id="sym-1523493"></a>

## FPackedRGBA16N::FPackedRGBA16N

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 323 · function

```
FPackedRGBA16N::FPackedRGBA16N(const FVector4f & InVector)
```

AST · строки 323–323

```
323 Записывает в *this значение InVector
```

<a id="sym-1523494"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 328 · prototype

```
void FPackedRGBA16N::operator =(const FVector3d & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523511)

<a id="sym-1523495"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 329 · prototype

```
void FPackedRGBA16N::operator =(const FVector3f & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523510)

<a id="sym-1523496"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 330 · prototype

```
void FPackedRGBA16N::operator =(const FVector4f & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523512)

<a id="sym-1523497"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 331 · prototype

```
void FPackedRGBA16N::operator =(const FVector4d & InVector)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523513)

<a id="sym-1523498"></a>

## FPackedRGBA16N::ToFVector

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 333 · prototype

```
FVector FPackedRGBA16N::ToFVector() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523516)

<a id="sym-1523499"></a>

## FPackedRGBA16N::ToFVector3f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 334 · prototype

```
FVector3f FPackedRGBA16N::ToFVector3f() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523517)

<a id="sym-1523500"></a>

## FPackedRGBA16N::ToFVector4

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 335 · prototype

```
FVector4 FPackedRGBA16N::ToFVector4() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523518)

<a id="sym-1523501"></a>

## FPackedRGBA16N::ToFVector4f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 336 · prototype

```
FVector4f FPackedRGBA16N::ToFVector4f() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523519)

<a id="sym-1523502"></a>

## FPackedRGBA16N::GetVectorRegister

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 338 · prototype

```
VectorRegister4Float FPackedRGBA16N::GetVectorRegister() const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523520)

<a id="sym-1523503"></a>

## FPackedRGBA16N::Set

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 341 · function

```
void FPackedRGBA16N::Set(const FVector3d & InVector)
```

AST · строки 341–341

```
341 Записывает в *this значение InVector
```

<a id="sym-1523504"></a>

## FPackedRGBA16N::Set

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 342 · function

```
void FPackedRGBA16N::Set(const FVector3f & InVector)
```

AST · строки 342–342

```
342 Записывает в *this значение InVector
```

<a id="sym-1523505"></a>

## FPackedRGBA16N::Set

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 343 · function

```
void FPackedRGBA16N::Set(const FVector4f & InVector)
```

AST · строки 343–343

```
343 Записывает в *this значение InVector
```

<a id="sym-1523506"></a>

## FPackedRGBA16N::operator ==

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 347 · prototype

```
bool FPackedRGBA16N::operator ==(const FPackedRGBA16N & B) const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523514)

<a id="sym-1523507"></a>

## FPackedRGBA16N::operator !=

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 348 · prototype

```
bool FPackedRGBA16N::operator !=(const FPackedRGBA16N & B) const
```

[Разбор связанной реализации](symbols-1524.md#sym-1523515)

<a id="sym-1523508"></a>

## FPackedRGBA16N::ToString

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 350 · function

```
FString FPackedRGBA16N::ToString() const
```

AST · строки 350–353

```
352 Возвращает FString::Printf(TEXT("X=%d Y=%d Z=%d W=%d"), X, Y, Z, W)
```

<a id="sym-1523509"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 358 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FPackedRGBA16N)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1523510"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 360 · function

```
void FPackedRGBA16N::operator =(const FVector3f & InVector)
```

AST · строки 360–367

```
362 Объявляет — const float Scale = MAX_int16;
363 Записывает в X значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int16, MAX_int16)
364 Записывает в Y значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int16, MAX_int16)
365 Записывает в Z значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int16, MAX_int16)
366 Записывает в W значение MAX_int16
```

<a id="sym-1523511"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 369 · function

```
void FPackedRGBA16N::operator =(const FVector3d & InVector)
```

AST · строки 369–376

```
371 Объявляет — const float Scale = MAX_int16;
372 Записывает в X значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int16, MAX_int16)
373 Записывает в Y значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int16, MAX_int16)
374 Записывает в Z значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int16, MAX_int16)
375 Записывает в W значение MAX_int16
```

<a id="sym-1523512"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 378 · function

```
void FPackedRGBA16N::operator =(const FVector4f & InVector)
```

AST · строки 378–385

```
380 Объявляет — const float Scale = MAX_int16;
381 Записывает в X значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int16, MAX_int16)
382 Записывает в Y значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int16, MAX_int16)
383 Записывает в Z значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int16, MAX_int16)
384 Записывает в W значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.W * Scale), MIN_int16, MAX_int16)
```

<a id="sym-1523513"></a>

## FPackedRGBA16N::operator =

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 387 · function

```
void FPackedRGBA16N::operator =(const FVector4d & InVector)
```

AST · строки 387–394

```
389 Объявляет — const float Scale = MAX_int16;
390 Записывает в X значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.X * Scale), MIN_int16, MAX_int16)
391 Записывает в Y значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Y * Scale), MIN_int16, MAX_int16)
392 Записывает в Z значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.Z * Scale), MIN_int16, MAX_int16)
393 Записывает в W значение (int16)FMath::Clamp<int32>(FMath::RoundToInt32(InVector.W * Scale), MIN_int16, MAX_int16)
```

<a id="sym-1523514"></a>

## FPackedRGBA16N::operator ==

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 396 · function

```
bool FPackedRGBA16N::operator ==(const FPackedRGBA16N & B) const
```

AST · строки 396–399

```
398 Возвращает (X == B.X) && (Y == B.Y) && (Z == B.Z) && (W == B.W)
```

<a id="sym-1523515"></a>

## FPackedRGBA16N::operator !=

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 401 · function

```
bool FPackedRGBA16N::operator !=(const FPackedRGBA16N & B) const
```

AST · строки 401–404

```
403 Возвращает !(*this == B)
```

<a id="sym-1523516"></a>

## FPackedRGBA16N::ToFVector

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 406 · function

```
FVector FPackedRGBA16N::ToFVector() const
```

AST · строки 406–410

```
409 Возвращает FVector(ToFVector3f())
```

<a id="sym-1523517"></a>

## FPackedRGBA16N::ToFVector3f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 412 · function

```
FVector3f FPackedRGBA16N::ToFVector3f() const
```

AST · строки 412–419

```
414 Объявляет — VectorRegister4Float VectorToUnpack = GetVectorRegister();
416 Объявляет — FVector3f UnpackedVector;
417 Вызывает VectorStoreFloat3(VectorToUnpack, &UnpackedVector)
418 Возвращает UnpackedVector
```

<a id="sym-1523518"></a>

## FPackedRGBA16N::ToFVector4

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 421 · function

```
FVector4 FPackedRGBA16N::ToFVector4() const
```

AST · строки 421–425

```
424 Возвращает FVector4(ToFVector4f())
```

<a id="sym-1523519"></a>

## FPackedRGBA16N::ToFVector4f

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 427 · function

```
FVector4f FPackedRGBA16N::ToFVector4f() const
```

AST · строки 427–434

```
429 Объявляет — VectorRegister4Float VectorToUnpack = GetVectorRegister();
431 Объявляет — FVector4f UnpackedVector;
432 Вызывает VectorStore(VectorToUnpack, &UnpackedVector)
433 Возвращает UnpackedVector
```

<a id="sym-1523520"></a>

## FPackedRGBA16N::GetVectorRegister

Source/Runtime/RenderCore/Public/PackedNormal.h, строка 436 · function

```
VectorRegister4Float FPackedRGBA16N::GetVectorRegister() const
```

AST · строки 436–442

```
438 Объявляет — VectorRegister4Float VectorToUnpack = VectorLoadSRGBA16N((void*)this);
439 Записывает в VectorToUnpack значение VectorMultiply(VectorToUnpack, VectorSetFloat1(1.0f / 32767.0f))
441 Возвращает VectorToUnpack
```

<a id="sym-1523521"></a>

## UE::PipelineCacheUtilities::FPermsPerPSO::FPermsPerPSO

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 49 · function

```
UE::PipelineCacheUtilities::FPermsPerPSO::FPermsPerPSO()
```

AST · строки 49–56

```
50 Инициализирует — : PSO(nullptr)
52 Цикл — for (int32 Index = 0; Index < SF_NumFrequencies; Index++)
54   Записывает в ActivePerSlot[Index] значение false
```

<a id="sym-1523522"></a>

## UE::PipelineCacheUtilities::LoadStableKeysFile

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 68 · prototype

```
bool UE::PipelineCacheUtilities::LoadStableKeysFile(const FStringView & Filename,TArray<FStableShaderKeyAndValue> & InOutArray)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520086)

Комментарий исходника

```
Loads stable shader keys file (using a proprietary format). Stable key is a way to identify a shader independently of its output hash

@param Filename filename (with path if needed)
@param InOutArray array to put the file contents. Existing array contents will be preserved and appended to
@return true if successful
```

<a id="sym-1523523"></a>

## UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 79 · prototype

```
uint32 UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles(TArrayView<const FStringView> FileNames,FStableShaderSet & Values)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520088)

Комментарий исходника

```
Load Multiple stable shader keys file (using a proprietary format). Stable key is a way to identify a shader independently of its output hash

@param FileNames array of filenames (with path if needed)
@param Values destination for merged file values
@return Count of files read in and merged
```

<a id="sym-1523524"></a>

## UE::PipelineCacheUtilities::SaveStableKeysFile

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 88 · prototype

```
bool UE::PipelineCacheUtilities::SaveStableKeysFile(const FStringView & Filename,const FStableShaderSet & Values)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520091)

Комментарий исходника

```
Saves stable shader keys file (using a proprietary format). Stable key is a way to identify a shader independently of its output hash

@param Filename filename (with path if needed)
@param Values values to be saved
@return true if successful
```

<a id="sym-1523525"></a>

## UE::PipelineCacheUtilities::SaveStablePipelineCacheFile

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 99 · prototype

```
bool UE::PipelineCacheUtilities::SaveStablePipelineCacheFile(const FString & OutputFilename,const TArray<FPermsPerPSO> & StableResults,const TArray<FStableShaderKeyAndValue> & StableShaderKeyIndexTable)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520093)

Комментарий исходника

```
Saves stable pipeline cache file.

The cache file is saved together with the stable shader keys file that were used to map its hashes to the build-agnostic ("stable") shader identifier.

@param OutputFilename file name for the binary file
@param StableResults an array of PSOs together with all permutations allowed for it
@param StableShaderKeyIndexTable the table of build-agnostic shader keys
```

<a id="sym-1523526"></a>

## UE::PipelineCacheUtilities::LoadStablePipelineCacheFile

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 111 · prototype

```
bool UE::PipelineCacheUtilities::LoadStablePipelineCacheFile(const FString & Filename,const FStableShaderSet & StableMap,TSet<FPipelineCacheFileFormatPSO> & OutPSOs,FName & OutTargetPlatform,int32 & OutPSOsRejected,int32 & OutPSOsMerged)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520094)

Комментарий исходника

```
Loads stable pipeline cache file.

@param Filename file to be loaded
@param StableMap Mapping of the stable (build-agnostic) shader keys to the shader code hashes as of the current moment
@param OutPSOs the PSOs loaded from that file
@param OutTargetPlatform target platform for this file
@param OutPSOsRejected number of PSOs that were rejected during loading (usually because the stable key it used is no longer present in StableMap)
@param OutPSOsMerged number of PSOs that mapped to the same shader code hashes despite using different build-agnostic ("stable") shader keys.
```

<a id="sym-1523527"></a>

## UE::PipelineCacheUtilities::SaveChunkInfo

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 127 · prototype

```
bool UE::PipelineCacheUtilities::SaveChunkInfo(const FString & ShaderLibraryName,const int32 InChunkId,const TSet<FName> & InPackagesInChunk,const ITargetPlatform * TargetPlatform,const FString & PathToSaveTo,TArray<FString> & OutChunkFilenames)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520097)

Комментарий исходника

```
Saves description of assets in the chunk.

This file is later used to split the cache into several files. 
Note that it is assumed that all possible shader format of the target platform share the same subdivision into chunks (which is the current behavior of other code, too).

@param ShaderLibraryName shader library this info is associated with (usually either a project name or a DLC name)
@param InChunkId chunk id
@param InPackagesInChunk list of package names in chunk
@param TargetPlatform target platform for which we're cooking
@param PathToSaveTo directory where to save the info
@param OutChunkFilenames files that we need to include in this chunk
@return true if successfully saved
```

<a id="sym-1523528"></a>

## UE::PipelineCacheUtilities::FindAllChunkInfos

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 139 · prototype

```
void UE::PipelineCacheUtilities::FindAllChunkInfos(const FString & ShaderLibraryName,const FString & TargetPlatformName,const FString & PathToSearchIn,TArray<FString> & OutInfoFilenames)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520098)

Комментарий исходника

```
Finds all saved chunk info files for the given shaderlibrary and targetplatform.

Note that it is assumed that all possible shader format of the target platform share the same subdivision into chunks (which is the current behavior of other code, too).

@param ShaderLibraryName shader library that we chose to associate the info with (usually either a project name or a DLC name)
@param TargetPlatformName target platform name (ITargetPlatform::PlatformName()) of our target. Game and Client could have different packages
@param PathToSearchIn path where the search needs to be done (perhaps the same as where they were saved by SaveChunkInfo).
@param OutInfoFilenames found filenames, which can be loaded by LoadChunkInfo function when passed as is
```

<a id="sym-1523529"></a>

## UE::PipelineCacheUtilities::LoadChunkInfo

Source/Runtime/RenderCore/Public/PipelineCacheUtilities.h, строка 153 · prototype

```
bool UE::PipelineCacheUtilities::LoadChunkInfo(const FString & Filename,const FString & InShaderFormat,int32 & OutChunkId,FString & OutChunkedCacheFilename,TSet<FName> & OutPackages)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520099)

Комментарий исходника

```
Loads description of assets in the chunk

Note that it is assumed that all possible shader format of the target platform share the same subdivision into chunks (which is the current behavior of other code, too).

@param Filename file to be loaded
@param InShaderFormat shader format we're interested in (info file may have several, even if its contents aren't dependent on that)
@param OutChunkId chunk id this info is describing
@param OutPSOs the PSOs loaded from that file
@param OutChunkedCacheFilename filename of the PSO cache file that needs to be produced for this chunk.
@param OutPackages packages in this chunk
```

<a id="sym-1523530"></a>

## FPixelShaderUtils::FRasterizeToRectsVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 46 · prototype

```
FPixelShaderUtils::FRasterizeToRectsVS::SHADER_USE_PARAMETER_STRUCT(FRasterizeToRectsVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1523531"></a>

## FPixelShaderUtils::FRasterizeToRectsVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 60 · prototype

```
bool FPixelShaderUtils::FRasterizeToRectsVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520100)

<a id="sym-1523532"></a>

## FPixelShaderUtils::DrawFullscreenTriangle

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 64 · prototype

```
void FPixelShaderUtils::DrawFullscreenTriangle(FRHICommandList & RHICmdList,uint32 InstanceCount=1)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520101)

Комментарий исходника

```
Draw a single triangle on the entire viewport.
```

<a id="sym-1523533"></a>

## FPixelShaderUtils::DrawFullscreenQuad

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 67 · prototype

```
void FPixelShaderUtils::DrawFullscreenQuad(FRHICommandList & RHICmdList,uint32 InstanceCount=1)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520102)

Комментарий исходника

```
Draw a two triangle on the entire viewport.
```

<a id="sym-1523534"></a>

## FPixelShaderUtils::InitFullscreenPipelineState

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 70 · prototype

```
void FPixelShaderUtils::InitFullscreenPipelineState(FRHICommandList & RHICmdList,const FGlobalShaderMap * GlobalShaderMap,const TShaderRef<FShader> & PixelShader,FGraphicsPipelineStateInitializer & GraphicsPSOInit)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520103)

Комментарий исходника

```
Initialize a pipeline state object initializer with almost all the basics required to do a full viewport pass.
```

<a id="sym-1523535"></a>

## FPixelShaderUtils::InitFullscreenMultiviewportPipelineState

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 77 · prototype

```
void FPixelShaderUtils::InitFullscreenMultiviewportPipelineState(FRHICommandList & RHICmdList,const FGlobalShaderMap * GlobalShaderMap,const TShaderRef<FShader> & PixelShader,FGraphicsPipelineStateInitializer & GraphicsPSOInit)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520104)

Комментарий исходника

```
Initialize a pipeline state object initializer with almost all the basics required to do a full multi-viewport pass.
```

<a id="sym-1523536"></a>

## FPixelShaderUtils::DrawFullscreenPixelShader

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 85 · function

```
void FPixelShaderUtils::DrawFullscreenPixelShader(FRHICommandList & RHICmdList,const FGlobalShaderMap * GlobalShaderMap,const TShaderRef<TShaderClass> & PixelShader,const typename TShaderClass::FParameters & Parameters,const FIntRect & Viewport,FRHIBlendState * BlendState=nullptr,FRHIRasterizerState * RasterizerState=nullptr,FRHIDepthStencilState * DepthStencilState=nullptr,uint32 StencilRef=0)
```

AST · строки 85–110

```
96 Вызывает check(PixelShader.IsValid())
97 Вызывает RHICmdList.SetViewport((float)Viewport.Min.X, (float)Viewport.Min.Y, 0.0f, (float)Viewport.Max.X, (float)Viewport.Max.Y, 1.0f)
99 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
100 Вызывает InitFullscreenPipelineState(RHICmdList, GlobalShaderMap, PixelShader, /* out */ GraphicsPSOInit)
101 Записывает в GraphicsPSOInit.BlendState значение BlendState ? BlendState : GraphicsPSOInit.BlendState
102 Записывает в GraphicsPSOInit.RasterizerState значение RasterizerState ? RasterizerState : GraphicsPSOInit.RasterizerState
103 Записывает в GraphicsPSOInit.DepthStencilState значение DepthStencilState ? DepthStencilState : GraphicsPSOInit.DepthStencilState
105 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
107 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters)
109 Вызывает DrawFullscreenTriangle(RHICmdList)
```

<a id="sym-1523537"></a>

## FPixelShaderUtils::DrawFullscreenInstancedMultiViewportPixelShader

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 114 · function

```
void FPixelShaderUtils::DrawFullscreenInstancedMultiViewportPixelShader(FRHICommandList & RHICmdList,const FGlobalShaderMap * GlobalShaderMap,const TShaderRef<TShaderClass> & PixelShader,const typename TShaderClass::FParameters & Parameters,TArrayView<FIntRect const> Viewports,FRHIBlendState * BlendState=nullptr,FRHIRasterizerState * RasterizerState=nullptr,FRHIDepthStencilState * DepthStencilState=nullptr,uint32 StencilRef=0)
```

AST · строки 114–151

```
125 Вызывает check(PixelShader.IsValid())
126 Вызывает checkf(Viewports.Num() == 2, TEXT("Only two instanced viewports are currently supported"))
128 Объявляет — const FIntRect& LeftViewRect = Viewports[0];
129 Объявляет — const int32 LeftMinX = LeftViewRect.Min.X;
130 Объявляет — const int32 LeftMaxX = LeftViewRect.Max.X;
131 Объявляет — const int32 LeftMaxY = LeftViewRect.Max.Y;
133 Объявляет — const FIntRect& RightViewRect = Viewports[1];
134 Объявляет — const int32 RightMinX = RightViewRect.Min.X;
135 Объявляет — const int32 RightMaxX = RightViewRect.Max.X;
136 Объявляет — const int32 RightMaxY = RightViewRect.Max.Y;
137 Вызывает RHICmdList.SetStereoViewport((float)LeftMinX, (float)RightMinX, 0.0f, 0.0f, 0.0f, (float)LeftMaxX, (float)RightMaxX, (float)LeftMaxY, (float)RightMaxY, 1.0f)
140 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
141 Вызывает InitFullscreenMultiviewportPipelineState(RHICmdList, GlobalShaderMap, PixelShader, /* out */ GraphicsPSOInit)
142 Записывает в GraphicsPSOInit.BlendState значение BlendState ? BlendState : GraphicsPSOInit.BlendState
143 Записывает в GraphicsPSOInit.RasterizerState значение RasterizerState ? RasterizerState : GraphicsPSOInit.RasterizerState
144 Записывает в GraphicsPSOInit.DepthStencilState значение DepthStencilState ? DepthStencilState : GraphicsPSOInit.DepthStencilState
146 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
148 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters)
150 Вызывает DrawFullscreenTriangle(RHICmdList, Viewports.Num())
```

<a id="sym-1523538"></a>

## FPixelShaderUtils::AddFullscreenPass

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 155 · function

```
void FPixelShaderUtils::AddFullscreenPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * GlobalShaderMap,FRDGEventName && PassName,const TShaderRef<TShaderClass> & PixelShader,typename TShaderClass::FParameters * Parameters,const FIntRect & Viewport,FRHIBlendState * BlendState=nullptr,FRHIRasterizerState * RasterizerState=nullptr,FRHIDepthStencilState * DepthStencilState=nullptr,uint32 StencilRef=0,ERDGPassFlags AdditionalPassFlags=ERDGPassFlags::None)
```

AST · строки 155–183

```
168 Вызывает check(PixelShader.IsValid())
169 Вызывает ClearUnusedGraphResources(PixelShader, Parameters)
171 Объявляет — ERDGPassFlags PassFlags = ERDGPassFlags::Raster;
172 Обновляет PassFlags операцией |= с AdditionalPassFlags
174 Вызывает GraphBuilder.AddPass( Forward<FRDGEventName>(PassName), Parameters, PassFlags, [Parameters, GlobalShaderMap, PixelShader, Viewport, BlendState, RasterizerState, DepthStencilState, StencilRef](FRDGAsyncTask, FRHICommandList& RHICmdList) { FPixelShaderUtils::DrawFullscreenPixelShader(RHICmdList, GlobalShaderMap, PixelShader, *Parameters, Viewport, BlendState, RasterizerState, DepthStencilState, StencilRef); })
```

<a id="sym-1523539"></a>

## FPixelShaderUtils::AddFullscreenPass::__anon3696691e0102

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 179 · function

```
FPixelShaderUtils::AddFullscreenPass::__anon3696691e0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 179–182

```
178 Захват лямбды — [Parameters, GlobalShaderMap, PixelShader, Viewport, BlendState, RasterizerState, DepthStencilState, StencilRef]
180 Вызывает FPixelShaderUtils::DrawFullscreenPixelShader(RHICmdList, GlobalShaderMap, PixelShader, *Parameters, Viewport, BlendState, RasterizerState, DepthStencilState, StencilRef)
```

<a id="sym-1523540"></a>

## FPixelShaderUtils::AddFullscreenInstancedMultiViewportPass

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 187 · function

```
void FPixelShaderUtils::AddFullscreenInstancedMultiViewportPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * GlobalShaderMap,FRDGEventName && PassName,const TShaderRef<TShaderClass> & PixelShader,typename TShaderClass::FParameters * Parameters,TArray<FIntRect> && Viewports,FRHIBlendState * BlendState=nullptr,FRHIRasterizerState * RasterizerState=nullptr,FRHIDepthStencilState * DepthStencilState=nullptr,uint32 StencilRef=0,ERDGPassFlags AdditionalPassFlags=ERDGPassFlags::None)
```

AST · строки 187–215

```
200 Вызывает check(PixelShader.IsValid())
201 Вызывает ClearUnusedGraphResources(PixelShader, Parameters)
203 Объявляет — ERDGPassFlags PassFlags = ERDGPassFlags::Raster;
204 Обновляет PassFlags операцией |= с AdditionalPassFlags
206 Вызывает GraphBuilder.AddPass( Forward<FRDGEventName>(PassName), Parameters, PassFlags, [Parameters, GlobalShaderMap, PixelShader, Viewports, BlendState, RasterizerState, DepthStencilState, StencilRef](FRDGAsyncTask, FRHICommandList& RHICmdList) { FPixelShaderUtils::DrawFullscreenInstancedMultiViewportPixelShader(RHICmdList, GlobalShaderMap, PixelShader, *Parameters, Viewports, BlendState, RasterizerState, DepthStencilState, StencilRef); })
```

<a id="sym-1523541"></a>

## FPixelShaderUtils::AddFullscreenInstancedMultiViewportPass::__anon3696691e0202

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 211 · function

```
FPixelShaderUtils::AddFullscreenInstancedMultiViewportPass::__anon3696691e0202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [Parameters, GlobalShaderMap, PixelShader, Viewports, BlendState, RasterizerState, DepthStencilState, StencilRef]
212 Вызывает FPixelShaderUtils::DrawFullscreenInstancedMultiViewportPixelShader(RHICmdList, GlobalShaderMap, PixelShader, *Parameters, Viewports, BlendState, RasterizerState, DepthStencilState, StencilRef)
```

<a id="sym-1523542"></a>

## FPixelShaderUtils::AddRasterizeToRectsPass

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 219 · function

```
void FPixelShaderUtils::AddRasterizeToRectsPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * GlobalShaderMap,FRDGEventName && PassName,const TShaderRef<TPixelShaderClass> & PixelShader,TPassParameters * Parameters,FIntPoint ViewportSize,FRDGBufferSRVRef RectCoordBufferSRV,uint32 NumRects,FRHIBlendState * BlendState=nullptr,FRHIRasterizerState * RasterizerState=nullptr,FRHIDepthStencilState * DepthStencilState=nullptr,uint32 StencilRef=0,FIntPoint TextureSize=FIntPoint (1,1),FRDGBufferSRVRef RectUVBufferSRV=nullptr,uint32 DownsampleFactor=1,ERDGPassFlags AdditionalPassFlags=ERDGPassFlags::None,float DepthIncrement=0.0f)
```

AST · строки 219–300

```
238 Объявляет — FRasterizeToRectsVS::FPermutationDomain PermutationVector;
239 Вызывает PermutationVector.Set<FRasterizeToRectsVS::FRectUV>(RectUVBufferSRV != nullptr)
240 Объявляет — auto VertexShader = GlobalShaderMap->GetShader<FRasterizeToRectsVS>(PermutationVector);
242 Записывает в Parameters->VS.InvViewSize значение FVector2f(1.0f / ViewportSize.X, 1.0f / ViewportSize.Y)
243 Записывает в Parameters->VS.InvTextureSize значение FVector2f(1.0f / TextureSize.X, 1.0f / TextureSize.Y)
244 Записывает в Parameters->VS.DownsampleFactor значение 1.0f / DownsampleFactor
245 Записывает в Parameters->VS.RectCoordBuffer значение RectCoordBufferSRV
246 Записывает в Parameters->VS.RectUVBuffer значение RectUVBufferSRV
247 Записывает в Parameters->VS.DepthIncrement значение DepthIncrement
249 Вызывает ClearUnusedGraphResources(PixelShader, &Parameters->PS)
251 Объявляет — ERDGPassFlags PassFlags = ERDGPassFlags::Raster;
252 Обновляет PassFlags операцией |= с AdditionalPassFlags
253 Объявляет — const bool bSkipRenderPass = EnumHasAnyFlags(PassFlags, ERDGPassFlags::SkipRenderPass);
255 Вызывает GraphBuilder.AddPass( Forward<FRDGEventName>(PassName), Parameters, PassFlags, [Parameters, GlobalShaderMap, VertexShader, PixelShader, ViewportSize, BlendState, RasterizerState, DepthStencilState, StencilRef, bSkipRenderPass, NumRects](FRDGAsyncTask, FRHICommandList& RHICmdList) { if (bSkipRenderPass) { FRHIRenderPassInfo RPInfo; RPInfo.ResolveRect.X1 = 0; RPInfo.ResolveRect.Y1 = 0; RPInfo.ResolveRect.X2 = ViewportSize.X; RPInfo.ResolveRect.Y2 = ViewportSize.Y; RHICmdList.BeginRenderPass(RPInfo, TEXT("RasterizeToRects")); } FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)ViewportSize.X, (float)ViewportSize.Y, 1.0f); GraphicsPSOInit.BlendState = BlendState ? BlendState : TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = RasterizerState ? RasterizerState : TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = DepthStencilState ? DepthStencilState : TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.PrimitiveType = GRHISupportsRectTopology ? PT_RectList : PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GTileVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Parameters->VS); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters->PS); const uint32 NumPrimitives = GRHISupportsRectTopology ? 1 : 2; const uint32 NumInstances = NumRects; RHICmdList.DrawPrimitive(0, NumPrimitives, NumInstances); if (bSkipRenderPass) { RHICmdList.EndRenderPass(); } })
```

<a id="sym-1523543"></a>

## FPixelShaderUtils::AddRasterizeToRectsPass::__anon3696691e0302

Source/Runtime/RenderCore/Public/PixelShaderUtils.h, строка 260 · function

```
FPixelShaderUtils::AddRasterizeToRectsPass::__anon3696691e0302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 260–299

```
259 Захват лямбды — [Parameters, GlobalShaderMap, VertexShader, PixelShader, ViewportSize, BlendState, RasterizerState, DepthStencilState, StencilRef, bSkipRenderPass, NumRects]
261 Если (bSkipRenderPass)
263   Объявляет — FRHIRenderPassInfo RPInfo;
264   Записывает в RPInfo.ResolveRect.X1 значение 0
265   Записывает в RPInfo.ResolveRect.Y1 значение 0
266   Записывает в RPInfo.ResolveRect.X2 значение ViewportSize.X
267   Записывает в RPInfo.ResolveRect.Y2 значение ViewportSize.Y
268   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("RasterizeToRects"))
271 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
272 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
274 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)ViewportSize.X, (float)ViewportSize.Y, 1.0f)
276 Записывает в GraphicsPSOInit.BlendState значение BlendState ? BlendState : TStaticBlendState<>::GetRHI()
277 Записывает в GraphicsPSOInit.RasterizerState значение RasterizerState ? RasterizerState : TStaticRasterizerState<>::GetRHI()
278 Записывает в GraphicsPSOInit.DepthStencilState значение DepthStencilState ? DepthStencilState : TStaticDepthStencilState<false, CF_Always>::GetRHI()
280 Записывает в GraphicsPSOInit.PrimitiveType значение GRHISupportsRectTopology ? PT_RectList : PT_TriangleList
282 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GTileVertexDeclaration.VertexDeclarationRHI
283 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
284 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
286 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
288 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Parameters->VS)
289 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters->PS)
291 Объявляет — const uint32 NumPrimitives = GRHISupportsRectTopology ? 1 : 2;
292 Объявляет — const uint32 NumInstances = NumRects;
293 Вызывает RHICmdList.DrawPrimitive(0, NumPrimitives, NumInstances)
295 Если (bSkipRenderPass)
297   Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-1523544"></a>

## FPooledRenderTargetDesc::FPooledRenderTargetDesc

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 25 · function

```
FPooledRenderTargetDesc::FPooledRenderTargetDesc()
```

AST · строки 25–29

```
26 Инициализирует — : PackedBits(0)
28 Вызывает check(!IsValid())
```

<a id="sym-1523545"></a>

## FPooledRenderTargetDesc::Create2DDesc

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 35 · function

```
FPooledRenderTargetDesc FPooledRenderTargetDesc::Create2DDesc(FIntPoint InExtent,EPixelFormat InFormat,const FClearValueBinding & InClearValue,ETextureCreateFlags InFlags,ETextureCreateFlags InTargetableFlags,bool bInForceSeparateTargetAndShaderResource,uint8 InNumMips=1,bool InAutowritable=true,bool InCreateRTWriteMask=false,bool InCreateFmask=false)
```

AST · строки 35–64

```
47 Вызывает check(InExtent.X)
48 Вызывает check(InExtent.Y)
50 Объявляет — FPooledRenderTargetDesc NewDesc;
51 Записывает в NewDesc.ClearValue значение InClearValue
52 Записывает в NewDesc.Extent значение InExtent
53 Записывает в NewDesc.Depth значение 0
54 Записывает в NewDesc.ArraySize значение 1
55 Записывает в NewDesc.bIsArray значение false
56 Записывает в NewDesc.bIsCubemap значение false
57 Записывает в NewDesc.NumMips значение InNumMips
58 Записывает в NewDesc.NumSamples значение 1
59 Записывает в NewDesc.Format значение InFormat
60 Записывает в NewDesc.Flags значение InFlags | InTargetableFlags
61 Записывает в NewDesc.DebugName значение TEXT("UnknownTexture2D")
62 Вызывает check(NewDesc.Is2DTexture())
63 Возвращает NewDesc
```

<a id="sym-1523546"></a>

## FPooledRenderTargetDesc::Create2DArrayDesc

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 70 · function

```
FPooledRenderTargetDesc FPooledRenderTargetDesc::Create2DArrayDesc(FIntPoint InExtent,EPixelFormat InFormat,const FClearValueBinding & InClearValue,ETextureCreateFlags InFlags,ETextureCreateFlags InTargetableFlags,bool bInForceSeparateTargetAndShaderResource,uint16 InArraySize,uint8 InNumMips=1,bool InAutowritable=true,bool InCreateRTWriteMask=false,bool InCreateFmask=false)
```

AST · строки 70–101

```
83 Вызывает check(InExtent.X)
84 Вызывает check(InExtent.Y)
86 Объявляет — FPooledRenderTargetDesc NewDesc;
87 Записывает в NewDesc.ClearValue значение InClearValue
88 Записывает в NewDesc.Extent значение InExtent
89 Записывает в NewDesc.Depth значение 0
90 Записывает в NewDesc.ArraySize значение InArraySize
91 Записывает в NewDesc.bIsArray значение true
92 Записывает в NewDesc.bIsCubemap значение false
93 Записывает в NewDesc.NumMips значение InNumMips
94 Записывает в NewDesc.NumSamples значение 1
95 Записывает в NewDesc.Format значение InFormat
96 Записывает в NewDesc.Flags значение InFlags | InTargetableFlags
97 Записывает в NewDesc.DebugName значение TEXT("UnknownTexture2DArray")
98 Вызывает check(NewDesc.Is2DTexture())
100 Возвращает NewDesc
```

<a id="sym-1523547"></a>

## FPooledRenderTargetDesc::CreateVolumeDesc

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 107 · function

```
FPooledRenderTargetDesc FPooledRenderTargetDesc::CreateVolumeDesc(uint32 InSizeX,uint32 InSizeY,uint16 InSizeZ,EPixelFormat InFormat,const FClearValueBinding & InClearValue,ETextureCreateFlags InFlags,ETextureCreateFlags InTargetableFlags,bool bInForceSeparateTargetAndShaderResource,uint8 InNumMips=1,bool InAutowritable=true)
```

AST · строки 107–136

```
119 Вызывает check(InSizeX)
120 Вызывает check(InSizeY)
122 Объявляет — FPooledRenderTargetDesc NewDesc;
123 Записывает в NewDesc.ClearValue значение InClearValue
124 Записывает в NewDesc.Extent значение FIntPoint(InSizeX,InSizeY)
125 Записывает в NewDesc.Depth значение InSizeZ
126 Записывает в NewDesc.ArraySize значение 1
127 Записывает в NewDesc.bIsArray значение false
128 Записывает в NewDesc.bIsCubemap значение false
129 Записывает в NewDesc.NumMips значение InNumMips
130 Записывает в NewDesc.NumSamples значение 1
131 Записывает в NewDesc.Format значение InFormat
132 Записывает в NewDesc.Flags значение InFlags | InTargetableFlags
133 Записывает в NewDesc.DebugName значение TEXT("UnknownTextureVolume")
134 Вызывает check(NewDesc.Is3DTexture())
135 Возвращает NewDesc
```

<a id="sym-1523548"></a>

## FPooledRenderTargetDesc::CreateCubemapDesc

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 142 · function

```
FPooledRenderTargetDesc FPooledRenderTargetDesc::CreateCubemapDesc(uint32 InExtent,EPixelFormat InFormat,const FClearValueBinding & InClearValue,ETextureCreateFlags InFlags,ETextureCreateFlags InTargetableFlags,bool bInForceSeparateTargetAndShaderResource,uint16 InArraySize=1,uint8 InNumMips=1,bool InAutowritable=true)
```

AST · строки 142–171

```
153 Вызывает check(InExtent)
155 Объявляет — FPooledRenderTargetDesc NewDesc;
156 Записывает в NewDesc.ClearValue значение InClearValue
157 Записывает в NewDesc.Extent значение FIntPoint(InExtent, InExtent)
158 Записывает в NewDesc.Depth значение 0
159 Записывает в NewDesc.ArraySize значение InArraySize
161 Записывает в NewDesc.bIsArray значение InArraySize > 1
162 Записывает в NewDesc.bIsCubemap значение true
163 Записывает в NewDesc.NumMips значение InNumMips
164 Записывает в NewDesc.NumSamples значение 1
165 Записывает в NewDesc.Format значение InFormat
166 Записывает в NewDesc.Flags значение InFlags | InTargetableFlags
167 Записывает в NewDesc.DebugName значение TEXT("UnknownTextureCube")
168 Вызывает check(NewDesc.IsCubemap())
170 Возвращает NewDesc
```

<a id="sym-1523549"></a>

## FPooledRenderTargetDesc::CreateCubemapArrayDesc

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 177 · function

```
FPooledRenderTargetDesc FPooledRenderTargetDesc::CreateCubemapArrayDesc(uint32 InExtent,EPixelFormat InFormat,const FClearValueBinding & InClearValue,ETextureCreateFlags InFlags,ETextureCreateFlags InTargetableFlags,bool bInForceSeparateTargetAndShaderResource,uint16 InArraySize,uint8 InNumMips=1,bool InAutowritable=true)
```

AST · строки 177–205

```
188 Вызывает check(InExtent)
190 Объявляет — FPooledRenderTargetDesc NewDesc;
191 Записывает в NewDesc.ClearValue значение InClearValue
192 Записывает в NewDesc.Extent значение FIntPoint(InExtent, InExtent)
193 Записывает в NewDesc.Depth значение 0
194 Записывает в NewDesc.ArraySize значение InArraySize
195 Записывает в NewDesc.bIsArray значение true
196 Записывает в NewDesc.bIsCubemap значение true
197 Записывает в NewDesc.NumMips значение InNumMips
198 Записывает в NewDesc.NumSamples значение 1
199 Записывает в NewDesc.Format значение InFormat
200 Записывает в NewDesc.Flags значение InFlags | InTargetableFlags
201 Записывает в NewDesc.DebugName значение TEXT("UnknownTextureCubeArray")
202 Вызывает check(NewDesc.IsCubemap())
204 Возвращает NewDesc
```

<a id="sym-1523550"></a>

## FPooledRenderTargetDesc::Compare

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 208 · function

```
bool FPooledRenderTargetDesc::Compare(const FPooledRenderTargetDesc & rhs,bool bExact) const
```

AST · строки 208–231

```
210 Объявляет — auto LhsFlags = Flags;
211 Объявляет — auto RhsFlags = rhs.Flags;
213 Если (!bExact || !FPlatformMemory::SupportsFastVRAMMemory())
215   Обновляет LhsFlags операцией &= с (~TexCreate_FastVRAM)
216   Обновляет RhsFlags операцией &= с (~TexCreate_FastVRAM)
219 Возвращает ClearValue == rhs.ClearValue && LhsFlags == RhsFlags && Format == rhs.Format && UAVFormat == rhs.UAVFormat && Extent == rhs.Extent && Depth == rhs.Depth && ArraySize == rhs.ArraySize && NumMips == rhs.NumMips && NumSamples == rhs.NumSamples && PackedBits == rhs.PackedBits && FastVRAMPercentage == rhs.FastVRAMPercentage && AliasableFormats == rhs.AliasableFormats
```

<a id="sym-1523551"></a>

## FPooledRenderTargetDesc::IsCubemap

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 233 · function

```
bool FPooledRenderTargetDesc::IsCubemap() const
```

AST · строки 233–236

```
235 Возвращает bIsCubemap
```

<a id="sym-1523552"></a>

## FPooledRenderTargetDesc::Is2DTexture

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 238 · function

```
bool FPooledRenderTargetDesc::Is2DTexture() const
```

AST · строки 238–241

```
240 Возвращает Extent.X != 0 && Extent.Y != 0 && Depth == 0 && !bIsCubemap
```

<a id="sym-1523553"></a>

## FPooledRenderTargetDesc::Is3DTexture

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 243 · function

```
bool FPooledRenderTargetDesc::Is3DTexture() const
```

AST · строки 243–246

```
245 Возвращает Extent.X != 0 && Extent.Y != 0 && Depth != 0 && !bIsCubemap
```

<a id="sym-1523554"></a>

## FPooledRenderTargetDesc::IsArray

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 249 · function

```
bool FPooledRenderTargetDesc::IsArray() const
```

AST · строки 249–252

```
251 Возвращает bIsArray
```

<a id="sym-1523555"></a>

## FPooledRenderTargetDesc::IsValid

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 254 · function

```
bool FPooledRenderTargetDesc::IsValid() const
```

AST · строки 254–272

```
256 Если (NumSamples != 1)
258   Если (NumSamples < 1 || NumSamples > 8)
261     Возвращает false
264   Если (!Is2DTexture())
266     Возвращает false
270 Возвращает Extent.X != 0 && NumMips != 0 && NumSamples >=1 && NumSamples <=16 && Format != PF_Unknown && (EnumHasAnyFlags(Flags, TexCreate_UAV) || GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5 || GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1)
```

<a id="sym-1523556"></a>

## FPooledRenderTargetDesc::GetSize

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 274 · function

```
FIntVector FPooledRenderTargetDesc::GetSize() const
```

Возвращает результат FIntVector с аргументами Extent.X, Extent.Y, Depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает FIntVector(Extent.X, Extent.Y, Depth)
```

<a id="sym-1523557"></a>

## FPooledRenderTargetDesc::GenerateInfoString

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 283 · function

```
FString FPooledRenderTargetDesc::GenerateInfoString() const
```

AST · строки 283–336

```
285 Объявляет — const TCHAR* FormatString = GetPixelFormatString(Format);
287 Объявляет — FString FlagsString;
289 Объявляет — ETextureCreateFlags LocalFlags = Flags;
291 Если (EnumHasAnyFlags(LocalFlags, TexCreate_RenderTargetable))
293   Обновляет FlagsString операцией += с TEXT(" RT")
295 Если (EnumHasAnyFlags(LocalFlags, TexCreate_SRGB))
297   Обновляет FlagsString операцией += с TEXT(" sRGB")
299 Если (NumSamples > 1)
301   Обновляет FlagsString операцией += с FString::Printf(TEXT(" %dxMSAA"), NumSamples)
303 Если (EnumHasAnyFlags(LocalFlags, TexCreate_UAV))
305   Обновляет FlagsString операцией += с TEXT(" UAV")
308 Если (EnumHasAnyFlags(LocalFlags, TexCreate_FastVRAM))
310   Обновляет FlagsString операцией += с TEXT(" VRam")
313 Объявляет — FString ArrayString;
315 Если (IsArray())
317   Записывает в ArrayString значение FString::Printf(TEXT("[%d]"), ArraySize)
320 Если (Is2DTexture())
322   Возвращает FString::Printf(TEXT("(2D%s %dx%d %s%s)"), *ArrayString, Extent.X, Extent.Y, FormatString, *FlagsString)
324 Иначе
324   Если (Is3DTexture())
326     Возвращает FString::Printf(TEXT("(3D%s %dx%dx%d %s%s)"), *ArrayString, Extent.X, Extent.Y, Depth, FormatString, *FlagsString)
328   Иначе
328     Если (IsCubemap())
330       Возвращает FString::Printf(TEXT("(Cube%s %d %s%s)"), *ArrayString, Extent.X, FormatString, *FlagsString)
332     Иначе
334       Возвращает TEXT("(INVALID)")
```

<a id="sym-1523558"></a>

## FPooledRenderTargetDesc::Reset

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 339 · function

```
void FPooledRenderTargetDesc::Reset()
```

AST · строки 339–347

```
342 Записывает в NumSamples значение 1
345 Обновляет Flags операцией |= с TexCreate_RenderTargetable
346 Обновляет Flags операцией &= с (~TexCreate_UAV)
```

<a id="sym-1523559"></a>

## FSceneRenderTargetItem::FSceneRenderTargetItem

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 395 · function

```
FSceneRenderTargetItem::FSceneRenderTargetItem()
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-1523560"></a>

## FSceneRenderTargetItem::FSceneRenderTargetItem

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 398 · function

```
FSceneRenderTargetItem::FSceneRenderTargetItem(FRHITexture * InTargetableTexture,FRHITexture * InShaderResourceTexture,FUnorderedAccessViewRHIRef InUAV)
```

AST · строки 398–402

```
399 Инициализирует — : TargetableTexture(InTargetableTexture) , ShaderResourceTexture(InShaderResourceTexture) , UAV(InUAV)
402 Пустое тело функции.
```

<a id="sym-1523561"></a>

## FSceneRenderTargetItem::SafeRelease

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 404 · function

```
void FSceneRenderTargetItem::SafeRelease()
```

AST · строки 404–409

```
406 Вызывает TargetableTexture.SafeRelease()
407 Вызывает ShaderResourceTexture.SafeRelease()
408 Вызывает UAV.SafeRelease()
```

<a id="sym-1523562"></a>

## FSceneRenderTargetItem::IsValid

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 411 · function

```
bool FSceneRenderTargetItem::IsValid() const
```

AST · строки 411–416

```
413 Возвращает TargetableTexture != 0 || ShaderResourceTexture != 0 || UAV != 0
```

<a id="sym-1523563"></a>

## FSceneRenderTargetItem::GetRHI

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 418 · function

```
FRHITexture * FSceneRenderTargetItem::GetRHI() const
```

AST · строки 418–418

```
418 Возвращает TargetableTexture
```

<a id="sym-1523564"></a>

## IPooledRenderTarget::~IPooledRenderTarget

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 435 · prototype

```
IPooledRenderTarget::~IPooledRenderTarget()
```

Явное объявление · строки 435–435

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523565"></a>

## IPooledRenderTarget::IsFree

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 438 · prototype

```
bool IPooledRenderTarget::IsFree() const
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523566"></a>

## IPooledRenderTarget::GetDesc

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 441 · prototype

```
const FPooledRenderTargetDesc & IPooledRenderTarget::GetDesc() const
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523567"></a>

## IPooledRenderTarget::ComputeMemorySize

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 447 · prototype

```
uint32 IPooledRenderTarget::ComputeMemorySize() const
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523568"></a>

## IPooledRenderTarget::IsTracked

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 450 · prototype

```
bool IPooledRenderTarget::IsTracked() const
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523569"></a>

## IPooledRenderTarget::GetTransientTexture

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 453 · function

```
FRHITransientTexture * IPooledRenderTarget::GetTransientTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 453–453

```
453 Возвращает nullptr
```

<a id="sym-1523570"></a>

## IPooledRenderTarget::AddRef

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 456 · prototype

```
uint32 IPooledRenderTarget::AddRef() const
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523571"></a>

## IPooledRenderTarget::Release

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 457 · prototype

```
uint32 IPooledRenderTarget::Release()
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523572"></a>

## IPooledRenderTarget::GetRefCount

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 458 · prototype

```
uint32 IPooledRenderTarget::GetRefCount() const
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523573"></a>

## IPooledRenderTarget::GetRHI

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 460 · function

```
FRHITexture * IPooledRenderTarget::GetRHI() const
```

AST · строки 460–460

```
460 Возвращает RenderTargetItem.TargetableTexture
```

<a id="sym-1523574"></a>

## CreateRenderTarget

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 468 · prototype

```
TRefCountPtr<IPooledRenderTarget> CreateRenderTarget(FRHITexture * Texture,const TCHAR * Name)
```

Комментарий исходника

```
Creates an untracked pooled render target from an RHI texture.
```

<a id="sym-1523575"></a>

## CacheRenderTarget

Source/Runtime/RenderCore/Public/PooledRenderTarget.h, строка 475 · prototype

```
bool CacheRenderTarget(FRHITexture * Texture,const TCHAR * Name,TRefCountPtr<IPooledRenderTarget> & OutPooledRenderTarget)
```

Комментарий исходника

```
Creates an untracked pooled render target from the RHI texture, but only if the pooled render target is
 empty or doesn't match the input texture. If the pointer already exists and points at the input texture,
 the function just returns. Useful to cache a pooled render target for an RHI texture. Returns true if the
 render target was created, or false if it was reused.
```

<a id="sym-1523576"></a>

## FRHIBreadcrumbScope_GameThread::FRHIBreadcrumbScope_GameThread

Source/Runtime/RenderCore/Public/ProfilingDebugging/RealtimeGPUProfiler.h, строка 41 · function

```
FRHIBreadcrumbScope_GameThread::FRHIBreadcrumbScope_GameThread(TRHIBreadcrumbInitializer<TDesc,TValues...> && Args)
```

AST · строки 41–54

```
42 Инициализирует — : Event(new TOptional<FRHIBreadcrumbScope>)
44 Вызывает check(IsInGameThread())
46 Вызывает ENQUEUE_RENDER_COMMAND(FRHIBreadcrumbScope_GameThread_Begin)( [ Event = Event, Args = MoveTemp(Args) ](FRHICommandListImmediate& RHICmdList) mutable { Event->Emplace(RHICmdList, MoveTemp(Args)); })
```

<a id="sym-1523577"></a>

## FRHIBreadcrumbScope_GameThread::FRHIBreadcrumbScope_GameThread::__anonf21c7d7b0102

Source/Runtime/RenderCore/Public/ProfilingDebugging/RealtimeGPUProfiler.h, строка 51 · function

```
FRHIBreadcrumbScope_GameThread::FRHIBreadcrumbScope_GameThread::__anonf21c7d7b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 51–53

```
47 Захват лямбды — [ Event = Event, Args = MoveTemp(Args) ]
52 Вызывает Event->Emplace(RHICmdList, MoveTemp(Args))
```

<a id="sym-1523578"></a>

## FRHIBreadcrumbScope_GameThread::~FRHIBreadcrumbScope_GameThread

Source/Runtime/RenderCore/Public/ProfilingDebugging/RealtimeGPUProfiler.h, строка 56 · function

```
FRHIBreadcrumbScope_GameThread::~FRHIBreadcrumbScope_GameThread()
```

AST · строки 56–64

```
58 Вызывает check(IsInGameThread())
60 Вызывает ENQUEUE_RENDER_COMMAND(FRHIBreadcrumbScope_GameThread_End)([Event = Event](FRHICommandListImmediate&) { delete Event; })
```

<a id="sym-1523579"></a>

## FRHIBreadcrumbScope_GameThread::~FRHIBreadcrumbScope_GameThread::__anonf21c7d7b0202

Source/Runtime/RenderCore/Public/ProfilingDebugging/RealtimeGPUProfiler.h, строка 61 · function

```
FRHIBreadcrumbScope_GameThread::~FRHIBreadcrumbScope_GameThread::__anonf21c7d7b0202(FRHICommandListImmediate&)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [Event = Event]
62 Операция — delete Event
```

<a id="sym-1523580"></a>

## TStaticStateRHI::GetRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 26 · function

```
TRHIResourceType * TStaticStateRHI::GetRHI()
```

AST · строки 26–30

```
28 Вызывает checkSlow(StaticResource.StateRHI)
29 Возвращает StaticResource.StateRHI
```

<a id="sym-1523581"></a>

## TStaticStateRHI::FStaticStateResource::InitRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 38 · function

```
void TStaticStateRHI::FStaticStateResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 38–41

```
40 Записывает в StateRHI значение TInitializerType::CreateRHI()
```

<a id="sym-1523582"></a>

## TStaticStateRHI::FStaticStateResource::ReleaseRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 43 · function

```
void TStaticStateRHI::FStaticStateResource::ReleaseRHI()
```

Передаёт управление StateRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает StateRHI.SafeRelease()
```

<a id="sym-1523583"></a>

## TStaticSamplerState::CreateRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 75 · function

```
FSamplerStateRHIRef TStaticSamplerState::CreateRHI()
```

AST · строки 75–79

```
77 Объявляет — FSamplerStateInitializerRHI Initializer(Filter, AddressU, AddressV, AddressW, MipBias, MaxAnisotropy, 0, FLT_MAX, BorderColor, SamplerComparisonFunction);
78 Возвращает RHICreateSamplerState(Initializer)
```

<a id="sym-1523584"></a>

## TStaticRasterizerState::CreateRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 90 · function

```
FRasterizerStateRHIRef TStaticRasterizerState::CreateRHI()
```

AST · строки 90–94

```
92 Объявляет — const FRasterizerStateInitializerRHI Initializer(FillMode, CullMode, 0.0f, 0.0f, DepthClipMode, bEnableMSAA);
93 Возвращает RHICreateRasterizerState(Initializer)
```

<a id="sym-1523585"></a>

## GetStaticRasterizerState

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 99 · function

```
FRHIRasterizerState * GetStaticRasterizerState(ERasterizerFillMode FillMode,ERasterizerCullMode CullMode)
```

AST · строки 99–133

```
101 Объявляет — constexpr ERasterizerDepthClipMode DepthClipMode = ERasterizerDepthClipMode::DepthClip;
102 Выбор ветви — switch(FillMode)
104   Ветка default
105   Ветка FM_Solid
106     Выбор ветви — switch(CullMode)
108       Ветка default
109       Ветка CM_CW
109         Возвращает TStaticRasterizerState<FM_Solid,CM_CW , DepthClipMode, bEnableMSAA>::GetRHI()
110       Ветка CM_CCW
110         Возвращает TStaticRasterizerState<FM_Solid,CM_CCW , DepthClipMode, bEnableMSAA>::GetRHI()
111       Ветка CM_None
111         Возвращает TStaticRasterizerState<FM_Solid,CM_None, DepthClipMode, bEnableMSAA>::GetRHI()
112     Операция — ;
113     Выходит из ближайшего цикла или switch — break;
114   Ветка FM_Wireframe
115     Выбор ветви — switch(CullMode)
117       Ветка default
118       Ветка CM_CW
118         Возвращает TStaticRasterizerState<FM_Wireframe,CM_CW , DepthClipMode, bEnableMSAA>::GetRHI()
119       Ветка CM_CCW
119         Возвращает TStaticRasterizerState<FM_Wireframe,CM_CCW , DepthClipMode, bEnableMSAA>::GetRHI()
120       Ветка CM_None
120         Возвращает TStaticRasterizerState<FM_Wireframe,CM_None, DepthClipMode, bEnableMSAA>::GetRHI()
121     Операция — ;
122     Выходит из ближайшего цикла или switch — break;
123   Ветка FM_Point
124     Выбор ветви — switch(CullMode)
126       Ветка default
127       Ветка CM_CW
127         Возвращает TStaticRasterizerState<FM_Point,CM_CW , DepthClipMode, bEnableMSAA>::GetRHI()
128       Ветка CM_CCW
128         Возвращает TStaticRasterizerState<FM_Point,CM_CCW , DepthClipMode, bEnableMSAA>::GetRHI()
129       Ветка CM_None
129         Возвращает TStaticRasterizerState<FM_Point,CM_None, DepthClipMode, bEnableMSAA>::GetRHI()
130     Операция — ;
131     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1523586"></a>

## TStaticDepthStencilState::CreateRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 176 · function

```
FDepthStencilStateRHIRef TStaticDepthStencilState::CreateRHI()
```

AST · строки 176–195

```
178 Объявляет — FDepthStencilStateInitializerRHI Initializer( bEnableDepthWrite, DepthTest, bEnableFrontFaceStencil, FrontFaceStencilTest, FrontFaceStencilFailStencilOp, FrontFaceDepthFailStencilOp, FrontFacePassStencilOp, bEnableBackFaceStencil, BackFaceStencilTest, BackFaceStencilFailStencilOp, BackFaceDepthFailStencilOp, BackFacePassStencilOp, StencilReadMask, StencilWriteMask);
194 Возвращает RHICreateDepthStencilState(Initializer)
```

<a id="sym-1523587"></a>

## TStaticBlendState::CreateRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 290 · function

```
FBlendStateRHIRef TStaticBlendState::CreateRHI()
```

AST · строки 290–303

```
292 Объявляет — TStaticArray<FBlendStateInitializerRHI::FRenderTarget, 8> RenderTargetBlendStates;
293 Записывает в RenderTargetBlendStates[0] значение FBlendStateInitializerRHI::FRenderTarget(RT0ColorBlendOp, RT0ColorSrcBlend, RT0ColorDestBlend, RT0AlphaBlendOp, RT0AlphaSrcBlend, RT0AlphaDestBlend, RT0ColorWriteMask)
294 Записывает в RenderTargetBlendStates[1] значение FBlendStateInitializerRHI::FRenderTarget(RT1ColorBlendOp, RT1ColorSrcBlend, RT1ColorDestBlend, RT1AlphaBlendOp, RT1AlphaSrcBlend, RT1AlphaDestBlend, RT1ColorWriteMask)
295 Записывает в RenderTargetBlendStates[2] значение FBlendStateInitializerRHI::FRenderTarget(RT2ColorBlendOp, RT2ColorSrcBlend, RT2ColorDestBlend, RT2AlphaBlendOp, RT2AlphaSrcBlend, RT2AlphaDestBlend, RT2ColorWriteMask)
296 Записывает в RenderTargetBlendStates[3] значение FBlendStateInitializerRHI::FRenderTarget(RT3ColorBlendOp, RT3ColorSrcBlend, RT3ColorDestBlend, RT3AlphaBlendOp, RT3AlphaSrcBlend, RT3AlphaDestBlend, RT3ColorWriteMask)
297 Записывает в RenderTargetBlendStates[4] значение FBlendStateInitializerRHI::FRenderTarget(RT4ColorBlendOp, RT4ColorSrcBlend, RT4ColorDestBlend, RT4AlphaBlendOp, RT4AlphaSrcBlend, RT4AlphaDestBlend, RT4ColorWriteMask)
298 Записывает в RenderTargetBlendStates[5] значение FBlendStateInitializerRHI::FRenderTarget(RT5ColorBlendOp, RT5ColorSrcBlend, RT5ColorDestBlend, RT5AlphaBlendOp, RT5AlphaSrcBlend, RT5AlphaDestBlend, RT5ColorWriteMask)
299 Записывает в RenderTargetBlendStates[6] значение FBlendStateInitializerRHI::FRenderTarget(RT6ColorBlendOp, RT6ColorSrcBlend, RT6ColorDestBlend, RT6AlphaBlendOp, RT6AlphaSrcBlend, RT6AlphaDestBlend, RT6ColorWriteMask)
300 Записывает в RenderTargetBlendStates[7] значение FBlendStateInitializerRHI::FRenderTarget(RT7ColorBlendOp, RT7ColorSrcBlend, RT7ColorDestBlend, RT7AlphaBlendOp, RT7AlphaSrcBlend, RT7AlphaDestBlend, RT7ColorWriteMask)
302 Возвращает RHICreateBlendState(FBlendStateInitializerRHI(RenderTargetBlendStates, bUseAlphaToCoverage))
```

<a id="sym-1523588"></a>

## TStaticBlendStateWriteMask::CreateRHI

Source/Runtime/RenderCore/Public/RHIStaticStates.h, строка 334 · function

```
FBlendStateRHIRef TStaticBlendStateWriteMask::CreateRHI()
```

AST · строки 334–348

```
336 Возвращает TStaticBlendState< RT0ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, RT1ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, RT2ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, RT3ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, RT4ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, RT5ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, RT6ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, RT7ColorWriteMask, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, bUseAlphaToCoverage > ::CreateRHI()
```

<a id="sym-1523589"></a>

## FRayGenShaderUtils::AddRayTraceDispatchPass

Source/Runtime/RenderCore/Public/RayGenShaderUtils.h, строка 22 · function

```
void FRayGenShaderUtils::AddRayTraceDispatchPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,const TShaderRef<TShaderClass> & RayGenerationShader,typename TShaderClass::FParameters * Parameters,FIntPoint Resolution)
```

AST · строки 22–47

```
29 Вызывает ClearUnusedGraphResources(RayGenerationShader, Parameters)
31 Вызывает GraphBuilder.AddPass( Forward<FRDGEventName>(PassName), Parameters, ERDGPassFlags::Compute, [RayGenerationShader, Parameters, Resolution](FRDGAsyncTask, FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenerationShader, *Parameters); FRayTracingPipelineStateInitializer Initializer; FRHIRayTracingShader* RayGenShaderTable[] = { RayGenerationShader.GetRayTracingShader() }; Initializer.SetRayGenShaderTable(RayGenShaderTable); FRayTracingPipelineState* Pipeline = PipelineStateCache::GetAndOrCreateRayTracingPipelineState(RHICmdList, Initializer); RHICmdList.RayTraceDispatch(Pipeline, RayGenerationShader.GetRayTracingShader(), GlobalResources, Resolution.X, Resolution.Y); })
```

<a id="sym-1523590"></a>

## FRayGenShaderUtils::AddRayTraceDispatchPass::__anonc7d9a5220102

Source/Runtime/RenderCore/Public/RayGenShaderUtils.h, строка 36 · function

```
FRayGenShaderUtils::AddRayTraceDispatchPass::__anonc7d9a5220102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 36–46

```
35 Захват лямбды — [RayGenerationShader, Parameters, Resolution]
37 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
38 Вызывает SetShaderParameters(GlobalResources, RayGenerationShader, *Parameters)
40 Объявляет — FRayTracingPipelineStateInitializer Initializer;
41 Объявляет — FRHIRayTracingShader* RayGenShaderTable[] = { RayGenerationShader.GetRayTracingShader() };
42 Вызывает Initializer.SetRayGenShaderTable(RayGenShaderTable)
44 Объявляет — FRayTracingPipelineState* Pipeline = PipelineStateCache::GetAndOrCreateRayTracingPipelineState(RHICmdList, Initializer);
45 Вызывает RHICmdList.RayTraceDispatch(Pipeline, RayGenerationShader.GetRayTracingShader(), GlobalResources, Resolution.X, Resolution.Y)
```

<a id="sym-1523591"></a>

## RayTracing::ShouldForceRuntimeBLAS

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 15 · prototype

```
bool RayTracing::ShouldForceRuntimeBLAS()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520105)

<a id="sym-1523592"></a>

## FRayTracingGeometry::GetRHI

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 55 · function

```
FRHIRayTracingGeometry * FRayTracingGeometry::GetRHI() const
```

AST · строки 55–58

```
57 Возвращает RayTracingGeometryRHI
```

<a id="sym-1523593"></a>

## FRayTracingGeometry::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 93 · prototype

```
FRayTracingGeometry::FRIEND_ENUM_CLASS_FLAGS(EGeometryStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1523594"></a>

## FRayTracingGeometry::SetInitializer

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 95 · prototype

```
void FRayTracingGeometry::SetInitializer(FRayTracingGeometryInitializer InInitializer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520107)

<a id="sym-1523595"></a>

## FRayTracingGeometry::GetInitializer

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 96 · function

```
const FRayTracingGeometryInitializer & FRayTracingGeometry::GetInitializer() const
```

Границы Ctags с фрагментами · строки 96–101

```
98 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Initializer;
100 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1523596"></a>

## FRayTracingGeometry::HasValidInitializer

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 103 · prototype

```
bool FRayTracingGeometry::HasValidInitializer() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520106)

<a id="sym-1523597"></a>

## FRayTracingGeometry::IsValid

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 104 · prototype

```
bool FRayTracingGeometry::IsValid() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520114)

<a id="sym-1523598"></a>

## FRayTracingGeometry::IsEvicted

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 105 · prototype

```
bool FRayTracingGeometry::IsEvicted() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520115)

<a id="sym-1523599"></a>

## FRayTracingGeometry::SetAsStreamedIn

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 107 · function

```
void FRayTracingGeometry::SetAsStreamedIn()
```

Передаёт управление EnumAddFlags с аргументами GeometryState, EGeometryStateFlags::StreamedIn. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::StreamedIn)
```

<a id="sym-1523600"></a>

## FRayTracingGeometry::GetRequiresBuild

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 112 · function

```
bool FRayTracingGeometry::GetRequiresBuild() const
```

Возвращает результат EnumHasAnyFlags с аргументами GeometryState, EGeometryStateFlags::RequiresBuild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает EnumHasAnyFlags(GeometryState, EGeometryStateFlags::RequiresBuild)
```

<a id="sym-1523601"></a>

## FRayTracingGeometry::SetRequiresBuild

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 117 · function

```
void FRayTracingGeometry::SetRequiresBuild(bool bBuild)
```

AST · строки 117–127

```
119 Если (bBuild)
121   Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::RequiresBuild)
123 Иначе
125   Вызывает EnumRemoveFlags(GeometryState, EGeometryStateFlags::RequiresBuild)
```

<a id="sym-1523602"></a>

## FRayTracingGeometry::GetRequiresUpdate

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 129 · function

```
bool FRayTracingGeometry::GetRequiresUpdate() const
```

Возвращает результат EnumHasAnyFlags с аргументами GeometryState, EGeometryStateFlags::RequiresUpdate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает EnumHasAnyFlags(GeometryState, EGeometryStateFlags::RequiresUpdate)
```

<a id="sym-1523603"></a>

## FRayTracingGeometry::SetRequiresUpdate

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 134 · function

```
void FRayTracingGeometry::SetRequiresUpdate(bool bUpdate)
```

AST · строки 134–144

```
136 Если (bUpdate)
138   Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::RequiresUpdate)
140 Иначе
142   Вызывает EnumRemoveFlags(GeometryState, EGeometryStateFlags::RequiresUpdate)
```

<a id="sym-1523604"></a>

## FRayTracingGeometry::GetGeometryState

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 146 · function

```
EGeometryStateFlags FRayTracingGeometry::GetGeometryState() const
```

AST · строки 146–149

```
148 Возвращает GeometryState
```

<a id="sym-1523605"></a>

## FRayTracingGeometry::InitRHIForStreaming

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 151 · prototype

```
void FRayTracingGeometry::InitRHIForStreaming(FRHIRayTracingGeometry * IntermediateGeometry,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520108)

<a id="sym-1523606"></a>

## FRayTracingGeometry::ReleaseRHIForStreaming

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 152 · prototype

```
void FRayTracingGeometry::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520109)

<a id="sym-1523607"></a>

## FRayTracingGeometry::RequestBuildIfNeeded

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 154 · prototype

```
void FRayTracingGeometry::RequestBuildIfNeeded(FRHICommandListBase & RHICmdList,ERTAccelerationStructureBuildPriority InBuildPriority)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520110)

<a id="sym-1523608"></a>

## FRayTracingGeometry::CreateRayTracingGeometry

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 156 · prototype

```
void FRayTracingGeometry::CreateRayTracingGeometry(FRHICommandListBase & RHICmdList,ERTAccelerationStructureBuildPriority InBuildPriority)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520113)

<a id="sym-1523609"></a>

## FRayTracingGeometry::MakeResident

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 158 · prototype

```
void FRayTracingGeometry::MakeResident(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520111)

<a id="sym-1523610"></a>

## FRayTracingGeometry::Evict

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 159 · prototype

```
void FRayTracingGeometry::Evict()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520112)

<a id="sym-1523611"></a>

## FRayTracingGeometry::HasPendingBuildRequest

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 161 · prototype

```
bool FRayTracingGeometry::HasPendingBuildRequest() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520121)

<a id="sym-1523612"></a>

## FRayTracingGeometry::BoostBuildPriority

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 163 · prototype

```
void FRayTracingGeometry::BoostBuildPriority(float InBoostValue=0.01f) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520122)

<a id="sym-1523613"></a>

## FRayTracingGeometry::GetFriendlyName

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 167 · function

```
FString FRayTracingGeometry::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FRayTracingGeometry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает TEXT("FRayTracingGeometry")
```

<a id="sym-1523614"></a>

## FRayTracingGeometry::InitRHI

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 169 · prototype

```
void FRayTracingGeometry::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520116)

<a id="sym-1523615"></a>

## FRayTracingGeometry::ReleaseRHI

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 170 · prototype

```
void FRayTracingGeometry::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520117)

<a id="sym-1523616"></a>

## FRayTracingGeometry::InitResource

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 172 · prototype

```
void FRayTracingGeometry::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520119)

<a id="sym-1523617"></a>

## FRayTracingGeometry::ReleaseResource

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 173 · prototype

```
void FRayTracingGeometry::ReleaseResource()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520120)

<a id="sym-1523618"></a>

## FRayTracingGeometry::GetGeometryHandle

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 175 · function

```
RayTracing::FGeometryHandle FRayTracingGeometry::GetGeometryHandle() const
```

AST · строки 175–175

```
175 Возвращает RayTracingGeometryHandle
```

<a id="sym-1523619"></a>

## FRayTracingGeometry::RemoveBuildRequest

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 178 · prototype

```
void FRayTracingGeometry::RemoveBuildRequest()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520118)

<a id="sym-1523620"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RayTracingGeometry.h, строка 192 · prototype

```
ENUM_CLASS_FLAGS(FRayTracingGeometry::EGeometryStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1523621"></a>

## IRayTracingGeometryManager::~IRayTracingGeometryManager

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 22 · prototype

```
IRayTracingGeometryManager::~IRayTracingGeometryManager()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523622"></a>

## IRayTracingGeometryManager::RequestBuildAccelerationStructure

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 24 · prototype

```
RayTracing::FBuildRequestHandle IRayTracingGeometryManager::RequestBuildAccelerationStructure(FRayTracingGeometry * InGeometry,ERTAccelerationStructureBuildPriority InPriority,EAccelerationStructureBuildMode InBuildMode)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523623"></a>

## IRayTracingGeometryManager::RequestBuildAccelerationStructure

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 26 · function

```
RayTracing::FBuildRequestHandle IRayTracingGeometryManager::RequestBuildAccelerationStructure(FRayTracingGeometry * InGeometry,ERTAccelerationStructureBuildPriority InPriority)
```

Возвращает результат RequestBuildAccelerationStructure с аргументами InGeometry, InPriority, EAccelerationStructureBuildMode::Build. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает RequestBuildAccelerationStructure(InGeometry, InPriority, EAccelerationStructureBuildMode::Build)
```

<a id="sym-1523624"></a>

## IRayTracingGeometryManager::RemoveBuildRequest

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 31 · prototype

```
void IRayTracingGeometryManager::RemoveBuildRequest(RayTracing::FBuildRequestHandle RequestHandle)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523625"></a>

## IRayTracingGeometryManager::BoostPriority

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 32 · prototype

```
void IRayTracingGeometryManager::BoostPriority(RayTracing::FBuildRequestHandle RequestHandle,float InBoostValue)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523626"></a>

## IRayTracingGeometryManager::ForceBuildIfPending

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 33 · prototype

```
void IRayTracingGeometryManager::ForceBuildIfPending(FRHIComputeCommandList & InCmdList,const TArrayView<const FRayTracingGeometry * > InGeometries)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523627"></a>

## IRayTracingGeometryManager::ProcessBuildRequests

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 34 · prototype

```
void IRayTracingGeometryManager::ProcessBuildRequests(FRHIComputeCommandList & InCmdList,bool bInBuildAll=false)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523628"></a>

## IRayTracingGeometryManager::RegisterRayTracingGeometry

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 36 · prototype

```
RayTracing::FGeometryHandle IRayTracingGeometryManager::RegisterRayTracingGeometry(FRayTracingGeometry * InGeometry)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523629"></a>

## IRayTracingGeometryManager::ReleaseRayTracingGeometryHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 37 · prototype

```
void IRayTracingGeometryManager::ReleaseRayTracingGeometryHandle(RayTracing::FGeometryHandle Handle)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523630"></a>

## IRayTracingGeometryManager::RegisterRayTracingGeometryGroup

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 44 · prototype

```
RayTracing::FGeometryGroupHandle IRayTracingGeometryManager::RegisterRayTracingGeometryGroup(uint32 NumLODs,uint32 CurrentFirstLODIdx=0)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523631"></a>

## IRayTracingGeometryManager::ReleaseRayTracingGeometryGroup

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 45 · prototype

```
void IRayTracingGeometryManager::ReleaseRayTracingGeometryGroup(RayTracing::FGeometryGroupHandle Handle)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523632"></a>

## IRayTracingGeometryManager::RequestUpdateCachedRenderState

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 47 · prototype

```
void IRayTracingGeometryManager::RequestUpdateCachedRenderState(RayTracing::FGeometryGroupHandle InRayTracingGeometryGroupHandle)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523633"></a>

## IRayTracingGeometryManager::RefreshRegisteredGeometry

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 49 · prototype

```
void IRayTracingGeometryManager::RefreshRegisteredGeometry(RayTracing::FGeometryHandle Handle)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523634"></a>

## IRayTracingGeometryManager::PreRender

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 51 · prototype

```
void IRayTracingGeometryManager::PreRender()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523635"></a>

## IRayTracingGeometryManager::Update

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 52 · prototype

```
void IRayTracingGeometryManager::Update(FRHICommandList & RHICmdList)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523636"></a>

## IRayTracingGeometryManager::Tick

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 53 · prototype

```
void IRayTracingGeometryManager::Tick(FRHICommandList & RHICmdList)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523637"></a>

## IRayTracingGeometryManager::IsGeometryVisible

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 55 · prototype

```
bool IRayTracingGeometryManager::IsGeometryVisible(RayTracing::FGeometryHandle GeometryHandle) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523638"></a>

## IRayTracingGeometryManager::AddVisibleGeometry

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 56 · prototype

```
void IRayTracingGeometryManager::AddVisibleGeometry(RayTracing::FGeometryHandle GeometryHandle)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1523639"></a>

## IRayTracingGeometryManager::GetHandleVersion

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 63 · function

```
uint32 IRayTracingGeometryManager::GetHandleVersion(const RayTracing::FGeometryManagerHandle & Handle)
```

AST · строки 63–66

```
65 Возвращает Handle.Internal >> HandleIndexNumBits
```

<a id="sym-1523640"></a>

## IRayTracingGeometryManager::GetHandleIndex

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 68 · function

```
uint32 IRayTracingGeometryManager::GetHandleIndex(const RayTracing::FGeometryManagerHandle & Handle)
```

AST · строки 68–71

```
70 Возвращает Handle.Internal & HandleIndexMask
```

<a id="sym-1523641"></a>

## IRayTracingGeometryManager::MakeGeometryHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 73 · function

```
RayTracing::FGeometryHandle IRayTracingGeometryManager::MakeGeometryHandle(uint32 Version,uint32 Index)
```

AST · строки 73–77

```
75 Вызывает check(Version <= HandleVersionMask && Index < HandleIndexMask)
76 Возвращает RayTracing::FGeometryHandle((Version << HandleIndexNumBits) | (Index & HandleIndexMask))
```

<a id="sym-1523642"></a>

## IRayTracingGeometryManager::MakeGeometryGroupHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 79 · function

```
RayTracing::FGeometryGroupHandle IRayTracingGeometryManager::MakeGeometryGroupHandle(uint32 Version,uint32 Index)
```

AST · строки 79–83

```
81 Вызывает check(Version <= HandleVersionMask && Index < HandleIndexMask)
82 Возвращает RayTracing::FGeometryGroupHandle((Version << HandleIndexNumBits) | (Index & HandleIndexMask))
```

<a id="sym-1523643"></a>

## IRayTracingGeometryManager::MakeBuildRequestHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerInterface.h, строка 85 · function

```
RayTracing::FBuildRequestHandle IRayTracingGeometryManager::MakeBuildRequestHandle(uint32 Version,uint32 Index)
```

AST · строки 85–89

```
87 Вызывает check(Version <= HandleVersionMask && Index < HandleIndexMask)
88 Возвращает RayTracing::FBuildRequestHandle((Version << HandleIndexNumBits) | (Index & HandleIndexMask))
```

<a id="sym-1523644"></a>

## RayTracing::FGeometryManagerHandle::FGeometryManagerHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 16 · function

```
RayTracing::FGeometryManagerHandle::FGeometryManagerHandle()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1523645"></a>

## RayTracing::FGeometryManagerHandle::IsNull

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 20 · function

```
bool RayTracing::FGeometryManagerHandle::IsNull() const
```

Результат определяет оператор == для левого операнда Internal и правого операнда UINT32_MAX.

AST · строки 20–23

```
22 Возвращает Internal == UINT32_MAX
```

<a id="sym-1523646"></a>

## RayTracing::GetTypeHash

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 25 · function

```
uint32 RayTracing::GetTypeHash(const FGeometryManagerHandle & Handle)
```

AST · строки 25–28

```
27 Возвращает Handle.Internal
```

<a id="sym-1523647"></a>

## RayTracing::FGeometryManagerHandle::FGeometryManagerHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 31 · function

```
RayTracing::FGeometryManagerHandle::FGeometryManagerHandle(uint32 InInternal)
```

AST · строки 31–34

```
32 Инициализирует — : Internal(InInternal)
33 Пустое тело функции.
```

<a id="sym-1523648"></a>

## RayTracing::FGeometryHandle::FGeometryHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 45 · function

```
RayTracing::FGeometryHandle::FGeometryHandle()
```

AST · строки 45–48

```
46 Инициализирует — : FGeometryManagerHandle()
47 Пустое тело функции.
```

<a id="sym-1523649"></a>

## RayTracing::FGeometryHandle::FGeometryHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 51 · function

```
RayTracing::FGeometryHandle::FGeometryHandle(int32 InInternal)
```

AST · строки 51–54

```
52 Инициализирует — : FGeometryManagerHandle(InInternal)
53 Пустое тело функции.
```

<a id="sym-1523650"></a>

## RayTracing::FGeometryHandle::operator ==

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 57 · function

```
bool RayTracing::FGeometryHandle::operator ==(int32 Handle) const
```

Результат определяет оператор == для левого операнда Internal и правого операнда Handle.

AST · строки 57–60

```
59 Возвращает Internal == Handle
```

<a id="sym-1523651"></a>

## RayTracing::FGeometryHandle::operator ==

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 63 · prototype

```
bool RayTracing::FGeometryHandle::operator ==(const FGeometryManagerHandle &) const
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1523652"></a>

## RayTracing::FGeometryHandle::FGeometryHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 66 · function

```
RayTracing::FGeometryHandle::FGeometryHandle(uint32 InInternal)
```

AST · строки 66–69

```
67 Инициализирует — : FGeometryManagerHandle(InInternal)
68 Пустое тело функции.
```

<a id="sym-1523653"></a>

## RayTracing::FGeometryGroupHandle::FGeometryGroupHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 77 · function

```
RayTracing::FGeometryGroupHandle::FGeometryGroupHandle()
```

AST · строки 77–80

```
78 Инициализирует — : FGeometryManagerHandle()
79 Пустое тело функции.
```

<a id="sym-1523654"></a>

## RayTracing::FGeometryGroupHandle::FGeometryGroupHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 83 · function

```
RayTracing::FGeometryGroupHandle::FGeometryGroupHandle(int32 InInternal)
```

AST · строки 83–86

```
84 Инициализирует — : FGeometryManagerHandle(InInternal)
85 Пустое тело функции.
```

<a id="sym-1523655"></a>

## RayTracing::FGeometryGroupHandle::operator ==

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 89 · function

```
bool RayTracing::FGeometryGroupHandle::operator ==(int32 Handle) const
```

Результат определяет оператор == для левого операнда Internal и правого операнда Handle.

AST · строки 89–92

```
91 Возвращает Internal == Handle
```

<a id="sym-1523656"></a>

## RayTracing::FGeometryGroupHandle::operator ==

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 95 · prototype

```
bool RayTracing::FGeometryGroupHandle::operator ==(const FGeometryManagerHandle &) const
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1523657"></a>

## RayTracing::FGeometryGroupHandle::FGeometryGroupHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 98 · function

```
RayTracing::FGeometryGroupHandle::FGeometryGroupHandle(uint32 InInternal)
```

AST · строки 98–101

```
99 Инициализирует — : FGeometryManagerHandle(InInternal)
100 Пустое тело функции.
```

<a id="sym-1523658"></a>

## RayTracing::FBuildRequestHandle::FBuildRequestHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 108 · function

```
RayTracing::FBuildRequestHandle::FBuildRequestHandle()
```

AST · строки 108–111

```
109 Инициализирует — : FGeometryManagerHandle()
110 Пустое тело функции.
```

<a id="sym-1523659"></a>

## RayTracing::FBuildRequestHandle::FBuildRequestHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 114 · function

```
RayTracing::FBuildRequestHandle::FBuildRequestHandle(int32 InInternal)
```

AST · строки 114–117

```
115 Инициализирует — : FGeometryManagerHandle(InInternal)
116 Пустое тело функции.
```

<a id="sym-1523660"></a>

## RayTracing::FBuildRequestHandle::operator ==

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 120 · function

```
bool RayTracing::FBuildRequestHandle::operator ==(int32 Handle) const
```

Результат определяет оператор == для левого операнда Internal и правого операнда Handle.

AST · строки 120–123

```
122 Возвращает Internal == Handle
```

<a id="sym-1523661"></a>

## RayTracing::FBuildRequestHandle::operator ==

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 126 · prototype

```
bool RayTracing::FBuildRequestHandle::operator ==(const FGeometryManagerHandle &) const
```

Явное объявление · строки 126–126

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1523662"></a>

## RayTracing::FBuildRequestHandle::FBuildRequestHandle

Source/Runtime/RenderCore/Public/RayTracingGeometryManagerTypes.h, строка 129 · function

```
RayTracing::FBuildRequestHandle::FBuildRequestHandle(uint32 InInternal)
```

AST · строки 129–132

```
130 Инициализирует — : FGeometryManagerHandle(InInternal)
131 Пустое тело функции.
```

<a id="sym-1523663"></a>

## FRayTracingValidateGeometryBuildParamsCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 13 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::DECLARE_GLOBAL_SHADER(FRayTracingValidateGeometryBuildParamsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1523664"></a>

## FRayTracingValidateGeometryBuildParamsCS::FRayTracingValidateGeometryBuildParamsCS

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 16 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::FRayTracingValidateGeometryBuildParamsCS()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523665"></a>

## FRayTracingValidateGeometryBuildParamsCS::FRayTracingValidateGeometryBuildParamsCS

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 17 · function

```
FRayTracingValidateGeometryBuildParamsCS::FRayTracingValidateGeometryBuildParamsCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 17–28

```
18 Инициализирует — : FBuiltInRayTracingShader(Initializer)
20 Вызывает IndexBufferParam.Bind(Initializer.ParameterMap, TEXT("IndexBuffer"), SPF_Optional)
21 Вызывает VertexBufferParam.Bind(Initializer.ParameterMap, TEXT("VertexBuffer"), SPF_Optional)
22 Вызывает VertexBufferStrideParam.Bind(Initializer.ParameterMap, TEXT("VertexBufferStride"), SPF_Optional)
23 Вызывает VertexBufferOffsetInBytesParam.Bind(Initializer.ParameterMap, TEXT("VertexBufferOffsetInBytes"), SPF_Optional)
24 Вызывает IndexBufferOffsetInBytesParam.Bind(Initializer.ParameterMap, TEXT("IndexBufferOffsetInBytes"), SPF_Optional)
25 Вызывает IndexBufferStrideParam.Bind(Initializer.ParameterMap, TEXT("IndexBufferStride"), SPF_Optional)
26 Вызывает NumPrimitivesParam.Bind(Initializer.ParameterMap, TEXT("NumPrimitives"), SPF_Optional)
27 Вызывает MaxVerticesParam.Bind(Initializer.ParameterMap, TEXT("MaxVertices"), SPF_Optional)
```

<a id="sym-1523666"></a>

## FRayTracingValidateGeometryBuildParamsCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 30 · function

```
bool FRayTracingValidateGeometryBuildParamsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 30–33

```
32 Возвращает FBuiltInRayTracingShader::ShouldCompilePermutation(Parameters) && RHISupportsWaveOperations(Parameters.Platform)
```

<a id="sym-1523667"></a>

## FRayTracingValidateGeometryBuildParamsCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 38 · function

```
void FRayTracingValidateGeometryBuildParamsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 38–43

```
40 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
41 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_X"), NumThreadsX)
42 Вызывает FBuiltInRayTracingShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1523668"></a>

## FRayTracingValidateGeometryBuildParamsCS::Dispatch

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 45 · prototype

```
void FRayTracingValidateGeometryBuildParamsCS::Dispatch(FRHICommandList & RHICmdList,const FRayTracingGeometryBuildParams & Params)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520123)

<a id="sym-1523669"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 47 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderResourceParameter,IndexBufferParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523670"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 48 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderResourceParameter,VertexBufferParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523671"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 49 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderParameter,VertexBufferStrideParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523672"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 50 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderParameter,VertexBufferOffsetInBytesParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523673"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 51 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderParameter,IndexBufferOffsetInBytesParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523674"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 52 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderParameter,IndexBufferStrideParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523675"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 53 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderParameter,NumPrimitivesParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523676"></a>

## FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 54 · prototype

```
FRayTracingValidateGeometryBuildParamsCS::LAYOUT_FIELD(FShaderParameter,MaxVerticesParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523677"></a>

## FRayTracingValidateSceneBuildParamsCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 60 · prototype

```
FRayTracingValidateSceneBuildParamsCS::DECLARE_GLOBAL_SHADER(FRayTracingValidateSceneBuildParamsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1523678"></a>

## FRayTracingValidateSceneBuildParamsCS::FRayTracingValidateSceneBuildParamsCS

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 63 · prototype

```
FRayTracingValidateSceneBuildParamsCS::FRayTracingValidateSceneBuildParamsCS()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523679"></a>

## FRayTracingValidateSceneBuildParamsCS::FRayTracingValidateSceneBuildParamsCS

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 64 · function

```
FRayTracingValidateSceneBuildParamsCS::FRayTracingValidateSceneBuildParamsCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 64–72

```
65 Инициализирует — : FBuiltInRayTracingShader(Initializer)
67 Вызывает InstanceBufferParam.Bind(Initializer.ParameterMap, TEXT("InstanceBuffer"), SPF_Optional)
68 Вызывает InstanceBufferOffsetInBytesParam.Bind(Initializer.ParameterMap, TEXT("InstanceBufferOffsetInBytes"), SPF_Optional)
69 Вызывает InstanceBufferStrideInBytesParam.Bind(Initializer.ParameterMap, TEXT("InstanceBufferStrideInBytes"), SPF_Optional)
70 Вызывает NumInstancesParam.Bind(Initializer.ParameterMap, TEXT("NumInstances"), SPF_Optional)
71 Вызывает NumHitGroupsParam.Bind(Initializer.ParameterMap, TEXT("NumHitGroups"), SPF_Optional)
```

<a id="sym-1523680"></a>

## FRayTracingValidateSceneBuildParamsCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 74 · function

```
bool FRayTracingValidateSceneBuildParamsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 74–77

```
76 Возвращает FBuiltInRayTracingShader::ShouldCompilePermutation(Parameters) && RHISupportsWaveOperations(Parameters.Platform)
```

<a id="sym-1523681"></a>

## FRayTracingValidateSceneBuildParamsCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 82 · function

```
void FRayTracingValidateSceneBuildParamsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 82–87

```
84 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
85 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_X"), NumThreadsX)
86 Вызывает FBuiltInRayTracingShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1523682"></a>

## FRayTracingValidateSceneBuildParamsCS::Dispatch

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 89 · prototype

```
void FRayTracingValidateSceneBuildParamsCS::Dispatch(FRHICommandList & RHICmdList,uint32 NumHitGroups,uint32 NumInstances,FRHIBuffer * InstanceBuffer,uint32 InstanceBufferOffset,uint32 InstanceBufferStride)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520124)

<a id="sym-1523683"></a>

## FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 93 · prototype

```
FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD(FShaderResourceParameter,InstanceBufferParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523684"></a>

## FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 94 · prototype

```
FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD(FShaderParameter,InstanceBufferOffsetInBytesParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523685"></a>

## FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 95 · prototype

```
FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD(FShaderParameter,InstanceBufferStrideInBytesParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523686"></a>

## FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 96 · prototype

```
FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD(FShaderParameter,NumInstancesParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523687"></a>

## FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/RayTracingValidationShaders.h, строка 97 · prototype

```
FRayTracingValidateSceneBuildParamsCS::LAYOUT_FIELD(FShaderParameter,NumHitGroupsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1523688"></a>

## FReadOnlyCVARCache::Initialize

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 15 · prototype

```
void FReadOnlyCVARCache::Initialize()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520132)

<a id="sym-1523689"></a>

## FReadOnlyCVARCache::AllowStaticLighting

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 17 · function

```
bool FReadOnlyCVARCache::AllowStaticLighting()
```

AST · строки 17–25

```
19 Вызывает checkSlow(bInitialized)
20 Ветка препроцессора — #ifdef PROJECT_CVAR_ALLOW_STATIC_LIGHTING
21   Возвращает PROJECT_CVAR_ALLOW_STATIC_LIGHTING
22   Ветка препроцессора — #else
23     Возвращает bAllowStaticLighting
```

<a id="sym-1523690"></a>

## FReadOnlyCVARCache::EnablePointLightShadows

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 27 · function

```
bool FReadOnlyCVARCache::EnablePointLightShadows(const FStaticShaderPlatform Platform)
```

AST · строки 27–38

```
29 Если (!IsMobilePlatform(Platform))
31   Возвращает bEnablePointLightShadows
33 Иначе
35   Объявляет — static FShaderPlatformCachedIniValue<bool> MobileMovablePointLightShadowsIniValue(TEXT("r.Mobile.EnableMovablePointLightsShadows"));
36   Возвращает MobileMovablePointLightShadowsIniValue.Get(Platform) && FReadOnlyCVARCache::MobileSupportsGPUScene()
```

<a id="sym-1523691"></a>

## FReadOnlyCVARCache::EnableStationarySkylight

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 40 · function

```
bool FReadOnlyCVARCache::EnableStationarySkylight()
```

AST · строки 40–43

```
42 Возвращает bEnableStationarySkylight
```

<a id="sym-1523692"></a>

## FReadOnlyCVARCache::EnableLowQualityLightmaps

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 45 · function

```
bool FReadOnlyCVARCache::EnableLowQualityLightmaps()
```

AST · строки 45–48

```
47 Возвращает bEnableLowQualityLightmaps
```

<a id="sym-1523693"></a>

## FReadOnlyCVARCache::SupportSkyAtmosphere

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 50 · function

```
bool FReadOnlyCVARCache::SupportSkyAtmosphere()
```

AST · строки 50–53

```
52 Возвращает bSupportSkyAtmosphere
```

<a id="sym-1523694"></a>

## FReadOnlyCVARCache::MobileHDR

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 56 · function

```
bool FReadOnlyCVARCache::MobileHDR()
```

AST · строки 56–64

```
58 Вызывает checkSlow(bInitialized)
59 Ветка препроцессора — #ifdef PROJECT_CVAR_MOBILE_HDR
60   Возвращает PROJECT_CVAR_MOBILE_HDR
61   Ветка препроцессора — #else
62     Возвращает bMobileHDR
```

<a id="sym-1523695"></a>

## FReadOnlyCVARCache::MobileSupportsGPUScene

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 66 · function

```
bool FReadOnlyCVARCache::MobileSupportsGPUScene()
```

AST · строки 66–74

```
68 Вызывает checkSlow(bInitialized)
69 Ветка препроцессора — #ifdef PROJECT_CVAR_MOBILE_SUPPORTS_GPUSCENE
70   Возвращает PROJECT_CVAR_MOBILE_SUPPORTS_GPUSCENE
71   Ветка препроцессора — #else
72     Возвращает bMobileSupportsGPUScene
```

<a id="sym-1523696"></a>

## FReadOnlyCVARCache::MobileAllowDistanceFieldShadows

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 76 · function

```
bool FReadOnlyCVARCache::MobileAllowDistanceFieldShadows()
```

AST · строки 76–79

```
78 Возвращает bMobileAllowDistanceFieldShadows
```

<a id="sym-1523697"></a>

## FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 81 · function

```
bool FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers()
```

AST · строки 81–84

```
83 Возвращает bMobileEnableStaticAndCSMShadowReceivers
```

<a id="sym-1523698"></a>

## FReadOnlyCVARCache::MobileEnableMovableLightCSMShaderCulling

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 86 · function

```
bool FReadOnlyCVARCache::MobileEnableMovableLightCSMShaderCulling()
```

AST · строки 86–89

```
88 Возвращает bMobileEnableMovableLightCSMShaderCulling
```

<a id="sym-1523699"></a>

## FReadOnlyCVARCache::MobileForwardDecalLighting

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 91 · function

```
int32 FReadOnlyCVARCache::MobileForwardDecalLighting()
```

AST · строки 91–94

```
93 Возвращает MobileForwardDecalLightingValue
```

<a id="sym-1523700"></a>

## FReadOnlyCVARCache::MobileEarlyZPass

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 96 · function

```
int32 FReadOnlyCVARCache::MobileEarlyZPass(EShaderPlatform Platform)
```

AST · строки 96–103

```
98 Ветка препроцессора — #if WITH_EDITOR
99   Возвращает MobileEarlyZPassIniValue(Platform)
100   Ветка препроцессора — #else
101     Возвращает MobileEarlyZPassValue
```

<a id="sym-1523701"></a>

## FReadOnlyCVARCache::MobileForwardLocalLights

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 105 · function

```
int32 FReadOnlyCVARCache::MobileForwardLocalLights(EShaderPlatform Platform)
```

AST · строки 105–114

```
107 Ветка препроцессора — #if WITH_EDITOR
108   Возвращает MobileForwardLocalLightsIniValue(Platform)
109   Ветка препроцессора — #elif defined PROJECT_CVAR_MOBILE_FORWARD_LOCALLIGHTS
110     Возвращает PROJECT_CVAR_MOBILE_FORWARD_LOCALLIGHTS
111     Ветка препроцессора — #else
112       Возвращает MobileForwardLocalLightsValue
```

<a id="sym-1523702"></a>

## FReadOnlyCVARCache::MobileForwardParticleLights

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 116 · function

```
int32 FReadOnlyCVARCache::MobileForwardParticleLights(EShaderPlatform Platform)
```

AST · строки 116–125

```
118 Ветка препроцессора — #if WITH_EDITOR
119   Возвращает MobileForwardParticleLightsIniValue(Platform)
120   Ветка препроцессора — #elif defined PROJECT_CVAR_MOBILE_FORWARD_PARTICLELIGHTS
121     Возвращает PROJECT_CVAR_MOBILE_FORWARD_PARTICLELIGHTS
122     Ветка препроцессора — #else
123       Возвращает bMobileForwardParticleLights
```

<a id="sym-1523703"></a>

## FReadOnlyCVARCache::MobileDeferredShading

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 127 · function

```
bool FReadOnlyCVARCache::MobileDeferredShading(EShaderPlatform Platform)
```

AST · строки 127–136

```
129 Ветка препроцессора — #if WITH_EDITOR
130   Возвращает MobileDeferredShadingIniValue(Platform)
131   Ветка препроцессора — #elif defined PROJECT_CVAR_MOBILE_DEFERRED_SHADING
132     Возвращает PROJECT_CVAR_MOBILE_DEFERRED_SHADING
133     Ветка препроцессора — #else
134       Возвращает bMobileDeferredShadingValue
```

<a id="sym-1523704"></a>

## FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadow

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 138 · function

```
bool FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadow(EShaderPlatform Platform)
```

AST · строки 138–145

```
140 Ветка препроцессора — #if WITH_EDITOR
141   Возвращает MobileEnableMovableSpotlightsShadowIniValue(Platform)
142   Ветка препроцессора — #else
143     Возвращает bMobileEnableMovableSpotlightsShadowValue
```

<a id="sym-1523705"></a>

## FReadOnlyCVARCache::MobileAllowDitheredLODTransition

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 147 · function

```
bool FReadOnlyCVARCache::MobileAllowDitheredLODTransition(EShaderPlatform Platform)
```

AST · строки 147–154

```
149 Ветка препроцессора — #if WITH_EDITOR
150   Возвращает MobileAllowDitheredLODTransitionValueIniValue(Platform)
151   Ветка препроцессора — #else
152     Возвращает bMobileAllowDitheredLODTransitionValue
```

<a id="sym-1523706"></a>

## FReadOnlyCVARCache::MobileAllowFramebufferFetch

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 156 · function

```
bool FReadOnlyCVARCache::MobileAllowFramebufferFetch(EShaderPlatform Platform)
```

AST · строки 156–163

```
158 Ветка препроцессора — #if WITH_EDITOR
159   Возвращает MobileAllowFramebufferFetchIniValue(Platform)
160   Ветка препроцессора — #else
161     Возвращает bMobileAllowFramebufferFetchValue
```

<a id="sym-1523707"></a>

## FReadOnlyCVARCache::MobileEarlyZPassIniValue

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 190 · prototype

```
int32 FReadOnlyCVARCache::MobileEarlyZPassIniValue(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520125)

<a id="sym-1523708"></a>

## FReadOnlyCVARCache::MobileForwardLocalLightsIniValue

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 191 · prototype

```
int32 FReadOnlyCVARCache::MobileForwardLocalLightsIniValue(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520126)

<a id="sym-1523709"></a>

## FReadOnlyCVARCache::MobileForwardParticleLightsIniValue

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 192 · prototype

```
bool FReadOnlyCVARCache::MobileForwardParticleLightsIniValue(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520127)

<a id="sym-1523710"></a>

## FReadOnlyCVARCache::MobileDeferredShadingIniValue

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 193 · prototype

```
bool FReadOnlyCVARCache::MobileDeferredShadingIniValue(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520128)

<a id="sym-1523711"></a>

## FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadowIniValue

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 194 · prototype

```
bool FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadowIniValue(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520129)

<a id="sym-1523712"></a>

## FReadOnlyCVARCache::MobileAllowDitheredLODTransitionValueIniValue

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 195 · prototype

```
bool FReadOnlyCVARCache::MobileAllowDitheredLODTransitionValueIniValue(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520130)

<a id="sym-1523713"></a>

## FReadOnlyCVARCache::MobileAllowFramebufferFetchIniValue

Source/Runtime/RenderCore/Public/ReadOnlyCVARCache.h, строка 196 · prototype

```
bool FReadOnlyCVARCache::MobileAllowFramebufferFetchIniValue(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520131)

<a id="sym-1523714"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture

Source/Runtime/RenderCore/Public/RenderCaptureInterface.h, строка 24 · prototype

```
RenderCaptureInterface::FScopedCapture::FScopedCapture(bool bEnable,TCHAR const * InEventName=nullptr,TCHAR const * InFileName=nullptr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520133)

Комментарий исходника

```
Use this constructor if not on rendering thread. Use bEnable to allow control over the capture frequency.
```

<a id="sym-1523715"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture

Source/Runtime/RenderCore/Public/RenderCaptureInterface.h, строка 26 · prototype

```
RenderCaptureInterface::FScopedCapture::FScopedCapture(bool bEnable,FRHICommandList * InRHICommandList,TCHAR const * InEventName=nullptr,TCHAR const * InFileName=nullptr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520135)

Комментарий исходника

```
Use this constructor if on rendering thread. Use bEnable to allow control over the capture frequency.
```

<a id="sym-1523716"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture

Source/Runtime/RenderCore/Public/RenderCaptureInterface.h, строка 28 · prototype

```
RenderCaptureInterface::FScopedCapture::FScopedCapture(bool bEnable,FRDGBuilder & InGraphBuilder,TCHAR const * InEventName=nullptr,TCHAR const * InFileName=nullptr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520136)

Комментарий исходника

```
Use this constructor if using RenderGraph to schedule work. Use bEnable to allow control over the capture frequency.
```

<a id="sym-1523717"></a>

## RenderCaptureInterface::FScopedCapture::~FScopedCapture

Source/Runtime/RenderCore/Public/RenderCaptureInterface.h, строка 30 · prototype

```
RenderCaptureInterface::FScopedCapture::~FScopedCapture()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520138)

<a id="sym-1523718"></a>

## FRenderCommandFence::BeginFence

Source/Runtime/RenderCore/Public/RenderCommandFence.h, строка 35 · prototype

```
void FRenderCommandFence::BeginFence(ESyncDepth SyncDepth=ESyncDepth::RenderThread)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521276)

Комментарий исходника

```
Inserts this fence in the rendering pipeline.
@param SyncDepth, determines which stage of the pipeline will signal the fence.
```

<a id="sym-1523719"></a>

## FRenderCommandFence::Wait

Source/Runtime/RenderCore/Public/RenderCommandFence.h, строка 41 · prototype

```
void FRenderCommandFence::Wait(bool bProcessGameThreadTasks=false) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521284)

Комментарий исходника

```
Waits for pending fence commands to retire.
@param bProcessGameThreadTasks, if true we are on a short callstack where it is safe to process arbitrary game thread tasks while we wait
```

<a id="sym-1523720"></a>

## FRenderCommandFence::IsFenceComplete

Source/Runtime/RenderCore/Public/RenderCommandFence.h, строка 44 · prototype

```
bool FRenderCommandFence::IsFenceComplete() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521280)

Комментарий исходника

```
return true if the fence is complete
```

<a id="sym-1523721"></a>

## FRenderCommandFence::FRenderCommandFence

Source/Runtime/RenderCore/Public/RenderCommandFence.h, строка 47 · prototype

```
FRenderCommandFence::FRenderCommandFence()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521274)

Комментарий исходника

```
Ctor/dtor
```

<a id="sym-1523722"></a>

## FRenderCommandFence::~FRenderCommandFence

Source/Runtime/RenderCore/Public/RenderCommandFence.h, строка 48 · prototype

```
FRenderCommandFence::~FRenderCommandFence()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521275)

<a id="sym-1523723"></a>

## FRenderCommandTag::GetName

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 23 · function

```
const TCHAR * FRenderCommandTag::GetName() const
```

AST · строки 23–26

```
25 Возвращает Name
```

<a id="sym-1523724"></a>

## FRenderCommandTag::GetStatId

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 28 · function

```
TStatId FRenderCommandTag::GetStatId() const
```

AST · строки 28–31

```
30 Возвращает StatId
```

<a id="sym-1523725"></a>

## FRenderCommandTag::GetSpecId

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 33 · function

```
uint32 & FRenderCommandTag::GetSpecId() const
```

Границы Ctags · строки 33–36

```
35 Возвращает SpecId
```

<a id="sym-1523726"></a>

## FRenderCommandTag::GetCategory

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 38 · function

```
ERenderCommandCategory FRenderCommandTag::GetCategory() const
```

AST · строки 38–41

```
40 Возвращает Category
```

<a id="sym-1523727"></a>

## FRenderCommandTag::FRenderCommandTag

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 44 · function

```
FRenderCommandTag::FRenderCommandTag(const TCHAR * InName,TStatId InStatId,ERenderCommandCategory InCategory)
```

AST · строки 44–48

```
45 Инициализирует — : Name(InName) , StatId(InStatId) , Category(InCategory)
48 Пустое тело функции.
```

<a id="sym-1523728"></a>

## TRenderCommandTag::Get

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 68 · function

```
const TRenderCommandTag & TRenderCommandTag::Get()
```

Границы Ctags · строки 68–106

```
70 Ветка препроцессора — #if STATS
71   Операция — struct FStatData { typedef FStatGroup_STATGROUP_RenderThreadCommands TGroup; static inline const char* GetStatName() { return TSTR::CStr(); } static inline const TCHAR* GetDescription() { return TSTR::TStr(); } static inline EStatDataType::Type GetStatType() { return EStatDataType::ST_int64; } static inline bool IsClearEveryFrame() { return true; } static inline bool IsCycleStat() { return true; } static inline FPlatformMemory::EMemoryCounterRegion GetMemoryRegion() { return FPlatformMemory::MCR_Invalid; } }
99   Объявляет — static FThreadSafeStaticStat<FStatData> Stat;
100   Объявляет — static TRenderCommandTag Tag(Stat.GetStatId());
101   Ветка препроцессора — #else
102     Объявляет — static TRenderCommandTag Tag({});
105 Возвращает Tag
```

<a id="sym-1523729"></a>

## TRenderCommandTag::Get::FStatData::GetStatName

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 74 · function

```
const char * TRenderCommandTag::Get::FStatData::GetStatName()
```

Возвращает результат TSTR::CStr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает TSTR::CStr()
```

<a id="sym-1523730"></a>

## TRenderCommandTag::Get::FStatData::GetDescription

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 78 · function

```
const TCHAR * TRenderCommandTag::Get::FStatData::GetDescription()
```

Возвращает результат TSTR::TStr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает TSTR::TStr()
```

<a id="sym-1523731"></a>

## TRenderCommandTag::Get::FStatData::GetStatType

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 82 · function

```
EStatDataType::Type TRenderCommandTag::Get::FStatData::GetStatType()
```

AST · строки 82–85

```
84 Возвращает EStatDataType::ST_int64
```

<a id="sym-1523732"></a>

## TRenderCommandTag::Get::FStatData::IsClearEveryFrame

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 86 · function

```
bool TRenderCommandTag::Get::FStatData::IsClearEveryFrame()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–89

```
88 Возвращает true
```

<a id="sym-1523733"></a>

## TRenderCommandTag::Get::FStatData::IsCycleStat

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 90 · function

```
bool TRenderCommandTag::Get::FStatData::IsCycleStat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-1523734"></a>

## TRenderCommandTag::Get::FStatData::GetMemoryRegion

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 94 · function

```
FPlatformMemory::EMemoryCounterRegion TRenderCommandTag::Get::FStatData::GetMemoryRegion()
```

AST · строки 94–97

```
96 Возвращает FPlatformMemory::MCR_Invalid
```

<a id="sym-1523735"></a>

## TRenderCommandTag::TRenderCommandTag

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 109 · function

```
TRenderCommandTag::TRenderCommandTag(TStatId InStatId)
```

AST · строки 109–111

```
110 Инициализирует — : FRenderCommandTag(TSTR::TStr(), InStatId, TSTR::GetCategory())
111 Пустое тело функции.
```

<a id="sym-1523736"></a>

## TRenderCommandTagNoMarker::Get

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 121 · function

```
const TRenderCommandTagNoMarker & TRenderCommandTagNoMarker::Get()
```

Границы Ctags · строки 121–125

```
123 Объявляет — static TRenderCommandTagNoMarker Tag;
124 Возвращает Tag
```

<a id="sym-1523737"></a>

## TRenderCommandTagNoMarker::TRenderCommandTagNoMarker

Source/Runtime/RenderCore/Public/RenderCommandTag.h, строка 128 · function

```
TRenderCommandTagNoMarker::TRenderCommandTagNoMarker()
```

AST · строки 128–131

```
129 Инициализирует — : FRenderCommandTag(TSTR::TStr(), TStatId(), TSTR::GetCategory())
130 Пустое тело функции.
```

<a id="sym-1523738"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RenderCore/Public/RenderCore.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRendererCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1523739"></a>

## GetCVarForceLOD

Source/Runtime/RenderCore/Public/RenderCore.h, строка 158 · prototype

```
int32 GetCVarForceLOD()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520290)

Комментарий исходника

```
shared by renderer and engine, compiles down to a constant in final release
```

<a id="sym-1523740"></a>

## GetCVarForceLOD_AnyThread

Source/Runtime/RenderCore/Public/RenderCore.h, строка 159 · prototype

```
int32 GetCVarForceLOD_AnyThread()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520291)

<a id="sym-1523741"></a>

## GetCVarForceLODShadow

Source/Runtime/RenderCore/Public/RenderCore.h, строка 161 · prototype

```
int32 GetCVarForceLODShadow()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520292)

<a id="sym-1523742"></a>

## GetCVarForceLODShadow_AnyThread

Source/Runtime/RenderCore/Public/RenderCore.h, строка 162 · prototype

```
int32 GetCVarForceLODShadow_AnyThread()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520293)

<a id="sym-1523743"></a>

## SetNearClipPlaneGlobals

Source/Runtime/RenderCore/Public/RenderCore.h, строка 164 · prototype

```
void SetNearClipPlaneGlobals(float NewNearClipPlane)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520294)

<a id="sym-1523744"></a>

## FPixelRenderCounters::GetResolutionFraction

Source/Runtime/RenderCore/Public/RenderCounters.h, строка 10 · function

```
float FPixelRenderCounters::GetResolutionFraction() const
```

AST · строки 10–13

```
12 Возвращает ResolutionFraction
```

<a id="sym-1523745"></a>

## FPixelRenderCounters::GetRenderResolution

Source/Runtime/RenderCore/Public/RenderCounters.h, строка 15 · function

```
FIntPoint FPixelRenderCounters::GetRenderResolution() const
```

AST · строки 15–18

```
17 Возвращает RenderResolution
```

<a id="sym-1523746"></a>

## FPixelRenderCounters::GetPixelRenderCount

Source/Runtime/RenderCore/Public/RenderCounters.h, строка 20 · function

```
uint32 FPixelRenderCounters::GetPixelRenderCount() const
```

AST · строки 20–23

```
22 Возвращает PrevPixelRenderCount
```

<a id="sym-1523747"></a>

## FPixelRenderCounters::GetPixelDisplayCount

Source/Runtime/RenderCore/Public/RenderCounters.h, строка 25 · function

```
uint32 FPixelRenderCounters::GetPixelDisplayCount() const
```

AST · строки 25–28

```
27 Возвращает PrevPixelDisplayCount
```

<a id="sym-1523748"></a>

## FPixelRenderCounters::AddViewStatistics

Source/Runtime/RenderCore/Public/RenderCounters.h, строка 30 · function

```
void FPixelRenderCounters::AddViewStatistics(float InResolutionFraction,FIntPoint InRenderResolution,uint32 PixelDisplayCount)
```

AST · строки 30–36

```
32 Записывает в ResolutionFraction значение InResolutionFraction
33 Записывает в RenderResolution значение InRenderResolution
34 Обновляет CurrentPixelRenderCount операцией += с InRenderResolution.X * InRenderResolution.Y
35 Обновляет CurrentPixelDisplayCount операцией += с PixelDisplayCount
```

<a id="sym-1523749"></a>

## FDeferredCleanupInterface::~FDeferredCleanupInterface

Source/Runtime/RenderCore/Public/RenderDeferredCleanup.h, строка 13 · prototype

```
FDeferredCleanupInterface::~FDeferredCleanupInterface()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523750"></a>

## FPendingCleanupObjects::IsEmpty

Source/Runtime/RenderCore/Public/RenderDeferredCleanup.h, строка 24 · function

```
bool FPendingCleanupObjects::IsEmpty() const
```

Возвращает результат CleanupArray.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает CleanupArray.IsEmpty()
```

<a id="sym-1523751"></a>

## FPendingCleanupObjects::FPendingCleanupObjects

Source/Runtime/RenderCore/Public/RenderDeferredCleanup.h, строка 25 · prototype

```
FPendingCleanupObjects::FPendingCleanupObjects()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1522.md#sym-1521288) · [вариант 2](symbols-1522.md#sym-1521291)

<a id="sym-1523752"></a>

## FPendingCleanupObjects::~FPendingCleanupObjects

Source/Runtime/RenderCore/Public/RenderDeferredCleanup.h, строка 26 · prototype

```
FPendingCleanupObjects::~FPendingCleanupObjects()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1522.md#sym-1521289) · [вариант 2](symbols-1522.md#sym-1521292)

<a id="sym-1523753"></a>

## BeginCleanup

Source/Runtime/RenderCore/Public/RenderDeferredCleanup.h, строка 32 · prototype

```
void BeginCleanup(FDeferredCleanupInterface * CleanupObject)
```

Комментарий исходника

```
Adds the specified deferred cleanup object to the current set of pending cleanup objects.
```

<a id="sym-1523754"></a>

## GetPendingCleanupObjects

Source/Runtime/RenderCore/Public/RenderDeferredCleanup.h, строка 38 · prototype

```
FPendingCleanupObjects * GetPendingCleanupObjects()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521294)

Комментарий исходника

```
Transfers ownership of the current set of pending cleanup objects to the caller.  A new set is created for subsequent BeginCleanup calls.
@return A pointer to the set of pending cleanup objects.  The called is responsible for deletion.
```

<a id="sym-1523755"></a>

## FRDGAllocator::FObject::~FObject

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 29 · prototype

```
FRDGAllocator::FObject::~FObject()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523756"></a>

## FRDGAllocator::TObject::TObject

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 38 · function

```
FRDGAllocator::TObject::TObject(TArgs &&...Args)
```

AST · строки 38–40

```
39 Инициализирует — : Alloc(Forward<TArgs&&>(Args)...)
40 Пустое тело функции.
```

<a id="sym-1523757"></a>

## FRDGAllocator::GetTLS

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 45 · prototype

```
FRDGAllocator & FRDGAllocator::GetTLS()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520334)

<a id="sym-1523758"></a>

## FRDGAllocator::FRDGAllocator

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 47 · prototype

```
FRDGAllocator::FRDGAllocator()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520330)

<a id="sym-1523759"></a>

## FRDGAllocator::FRDGAllocator

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 48 · prototype

```
FRDGAllocator::FRDGAllocator(FRDGAllocator &&)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520331)

<a id="sym-1523760"></a>

## FRDGAllocator::operator =

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 49 · prototype

```
FRDGAllocator & FRDGAllocator::operator =(FRDGAllocator &&)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520332)

<a id="sym-1523761"></a>

## FRDGAllocator::~FRDGAllocator

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 50 · prototype

```
FRDGAllocator::~FRDGAllocator()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520333)

<a id="sym-1523762"></a>

## FRDGAllocator::Alloc

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 53 · function

```
void * FRDGAllocator::Alloc(uint64 SizeInBytes,uint32 AlignInBytes)
```

AST · строки 53–74

```
55 Объявляет — void* Memory;
57 Ветка препроцессора — #if RDG_ALLOCATOR_DEBUG
58   Вызывает AcquireAccess()
61 Ветка препроцессора — #if RDG_USE_MALLOC
62   Записывает в Memory значение FMemory::Malloc(SizeInBytes, AlignInBytes)
63   Вызывает Mallocs.Emplace(Memory)
64   Обновляет NumMallocBytes операцией += с SizeInBytes
65   Ветка препроцессора — #else
66     Записывает в Memory значение MemStack.Alloc(SizeInBytes, AlignInBytes)
69 Ветка препроцессора — #if RDG_ALLOCATOR_DEBUG
70   Вызывает ReleaseAccess()
73 Возвращает Memory
```

<a id="sym-1523763"></a>

## FRDGAllocator::AllocUninitialized

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 78 · function

```
PODType * FRDGAllocator::AllocUninitialized(uint64 Count=1)
```

AST · строки 78–81

```
80 Возвращает reinterpret_cast<PODType*>(Alloc(sizeof(PODType) * Count, alignof(PODType)))
```

<a id="sym-1523764"></a>

## FRDGAllocator::Alloc

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 85 · function

```
T * FRDGAllocator::Alloc(TArgs &&...Args)
```

AST · строки 85–104

```
87 Ветка препроцессора — #if RDG_ALLOCATOR_DEBUG
88   Вызывает AcquireAccess()
91 Ветка препроцессора — #if RDG_USE_MALLOC
92   Объявляет — TObject<T>* Object = new TObject<T>(Forward<TArgs&&>(Args)...);
93   Обновляет NumMallocBytes операцией += с sizeof(Object)
94   Ветка препроцессора — #else
95     Объявляет — TObject<T>* Object = new(MemStack) TObject<T>(Forward<TArgs&&>(Args)...);
97 Вызывает check(Object)
98 Вызывает Objects.Add(Object)
100 Ветка препроцессора — #if RDG_ALLOCATOR_DEBUG
101   Вызывает ReleaseAccess()
103 Возвращает &Object->Alloc
```

<a id="sym-1523765"></a>

## FRDGAllocator::AllocNoDestruct

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 108 · function

```
T * FRDGAllocator::AllocNoDestruct(TArgs &&...Args)
```

AST · строки 108–111

```
110 Возвращает new (AllocUninitialized<T>(1)) T(Forward<TArgs&&>(Args)...)
```

<a id="sym-1523766"></a>

## FRDGAllocator::GetByteCount

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 113 · function

```
int32 FRDGAllocator::GetByteCount() const
```

AST · строки 113–120

```
115 Ветка препроцессора — #if RDG_USE_MALLOC
116   Возвращает static_cast<int32>(NumMallocBytes)
117   Ветка препроцессора — #else
118     Возвращает MemStack.GetByteCount()
```

<a id="sym-1523767"></a>

## FRDGAllocator::ReleaseAll

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 122 · prototype

```
void FRDGAllocator::ReleaseAll()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520337)

<a id="sym-1523768"></a>

## FRDGAllocator::AcquireAccess

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 134 · prototype

```
void FRDGAllocator::AcquireAccess()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520335)

<a id="sym-1523769"></a>

## FRDGAllocator::ReleaseAccess

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 135 · prototype

```
void FRDGAllocator::ReleaseAccess()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520336)

<a id="sym-1523770"></a>

## FRDGAllocatorScope::FRDGAllocatorScope

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 148 · prototype

```
FRDGAllocatorScope::FRDGAllocatorScope(FRDGAllocator & Allocator)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520338)

<a id="sym-1523771"></a>

## FRDGAllocatorScope::~FRDGAllocatorScope

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 149 · prototype

```
FRDGAllocatorScope::~FRDGAllocatorScope()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520339)

<a id="sym-1523772"></a>

## UE::RenderCore::Private::OnInvalidRDGAllocatorNum

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 159 · prototype

```
void UE::RenderCore::Private::OnInvalidRDGAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 201](symbols-1524.md#sym-1523776)

<a id="sym-1523773"></a>

## TRDGArrayAllocator::ForElementType::ForElementType

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 176 · prototype

```
TRDGArrayAllocator::ForElementType::ForElementType()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523774"></a>

## TRDGArrayAllocator::ForElementType::MoveToEmpty

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 178 · function

```
void TRDGArrayAllocator::ForElementType::MoveToEmpty(ForElementType & Other)
```

AST · строки 178–184

```
180 Вызывает checkSlow(this != &Other)
182 Записывает в Data значение Other.Data
183 Записывает в Other.Data значение nullptr
```

<a id="sym-1523775"></a>

## TRDGArrayAllocator::ForElementType::GetAllocation

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 186 · function

```
ElementType * TRDGArrayAllocator::ForElementType::GetAllocation() const
```

AST · строки 186–189

```
188 Возвращает Data
```

<a id="sym-1523776"></a>

## TRDGArrayAllocator::ForElementType::ResizeAllocation

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 191 · function

```
void TRDGArrayAllocator::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 191–216

```
193 Объявляет — void* OldData = Data;
194 Если (NewMax)
196   Операция — static_assert(sizeof(int32) <= sizeof(SIZE_T), "SIZE_T is expected to be larger than int32");
199   Если (UNLIKELY(NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32))
201     Вызывает UE::RenderCore::Private::OnInvalidRDGAllocatorNum(NewMax, NumBytesPerElement)
205   Объявляет — const int32 AllocSize = (int32)(NewMax * NumBytesPerElement);
206   Объявляет — const int32 AllocAlignment = FMath::Max(Alignment, (uint32)alignof(ElementType));
207   Записывает в Data значение (ElementType*)FRDGAllocator::GetTLS().Alloc(AllocSize, FMath::Max(AllocSize >= 16 ? (int32)16 : (int32)8, AllocAlignment))
210   Если (OldData && CurrentNum)
212     Объявляет — const SizeType NumCopiedElements = FMath::Min(NewMax, CurrentNum);
213     Вызывает FMemory::Memcpy(Data, OldData, NumCopiedElements * NumBytesPerElement)
```

<a id="sym-1523777"></a>

## TRDGArrayAllocator::ForElementType::CalculateSlackReserve

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 217 · function

```
SizeType TRDGArrayAllocator::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, false, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, false, Alignment)
```

<a id="sym-1523778"></a>

## TRDGArrayAllocator::ForElementType::CalculateSlackShrink

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 222 · function

```
SizeType TRDGArrayAllocator::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, false, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, false, Alignment)
```

<a id="sym-1523779"></a>

## TRDGArrayAllocator::ForElementType::CalculateSlackGrow

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 227 · function

```
SizeType TRDGArrayAllocator::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, false, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, false, Alignment)
```

<a id="sym-1523780"></a>

## TRDGArrayAllocator::ForElementType::GetAllocatedSize

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 232 · function

```
SIZE_T TRDGArrayAllocator::ForElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 232–235

```
234 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1523781"></a>

## TRDGArrayAllocator::ForElementType::HasAllocation

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 237 · function

```
bool TRDGArrayAllocator::ForElementType::HasAllocation() const
```

AST · строки 237–240

```
239 Возвращает !!Data
```

<a id="sym-1523782"></a>

## TRDGArrayAllocator::ForElementType::GetInitialCapacity

Source/Runtime/RenderCore/Public/RenderGraphAllocator.h, строка 242 · function

```
SizeType TRDGArrayAllocator::ForElementType::GetInitialCapacity() const
```

AST · строки 242–245

```
244 Возвращает 0
```

<a id="sym-1523783"></a>

## FRDGBlackboard::Create

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 61 · function

```
StructType & FRDGBlackboard::Create(ArgsType &&...Args)
```

Границы Ctags · строки 61–76

```
63 Операция — using HelperStructType = TStruct<StructType>;
65 Объявляет — const int32 StructIndex = GetStructIndex<StructType>();
66 Если (StructIndex >= Blackboard.Num())
68   Вызывает Blackboard.SetNumZeroed(StructIndex + 1)
71 Вызывает checkf(!Blackboard[StructIndex], TEXT("RDGBlackboard duplicate Create called on struct '%s'. Only one Create call per struct is allowed."), GetGeneratedTypeName<StructType>())
72 Объявляет — FStruct* Result = Allocator.Alloc<HelperStructType>(Forward<ArgsType&&>(Args)...);
73 Вызывает check(Result)
74 Записывает в Blackboard[StructIndex] значение Result
75 Возвращает static_cast<HelperStructType*>(Result)->Struct
```

<a id="sym-1523784"></a>

## FRDGBlackboard::GetMutable

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 80 · function

```
StructType * FRDGBlackboard::GetMutable() const
```

AST · строки 80–93

```
82 Операция — using HelperStructType = TStruct<StructType>;
84 Объявляет — const int32 StructIndex = GetStructIndex<StructType>();
85 Если (StructIndex < Blackboard.Num())
87   Если (HelperStructType* Element = static_cast<HelperStructType*>(Blackboard[StructIndex]))
89     Возвращает &Element->Struct
92 Возвращает nullptr
```

<a id="sym-1523785"></a>

## FRDGBlackboard::Get

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 97 · function

```
const StructType * FRDGBlackboard::Get() const
```

AST · строки 97–100

```
99 Возвращает GetMutable<StructType>()
```

<a id="sym-1523786"></a>

## FRDGBlackboard::GetOrCreate

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 103 · function

```
StructType & FRDGBlackboard::GetOrCreate(ArgsType &&...Args)
```

Границы Ctags · строки 103–110

```
105 Если (StructType* Struct = GetMutable<StructType>())
107   Возвращает *Struct
109 Возвращает Create<StructType>(Forward<ArgsType&&>(Args)...)
```

<a id="sym-1523787"></a>

## FRDGBlackboard::GetMutableChecked

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 114 · function

```
StructType & FRDGBlackboard::GetMutableChecked() const
```

Границы Ctags · строки 114–119

```
116 Объявляет — StructType* Struct = GetMutable<StructType>();
117 Вызывает checkf(Struct, TEXT("RDGBlackboard Get failed to find instance of struct '%s' in the blackboard."), GetGeneratedTypeName<StructType>())
118 Возвращает *Struct
```

<a id="sym-1523788"></a>

## FRDGBlackboard::GetChecked

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 123 · function

```
const StructType & FRDGBlackboard::GetChecked() const
```

Границы Ctags · строки 123–126

```
125 Возвращает GetMutableChecked<StructType>()
```

<a id="sym-1523789"></a>

## FRDGBlackboard::FRDGBlackboard

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 129 · function

```
FRDGBlackboard::FRDGBlackboard(FRDGAllocator & InAllocator)
```

AST · строки 129–131

```
130 Инициализирует — : Allocator(InAllocator)
131 Пустое тело функции.
```

<a id="sym-1523790"></a>

## FRDGBlackboard::Clear

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 133 · function

```
void FRDGBlackboard::Clear()
```

Передаёт управление Blackboard.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Blackboard.Empty()
```

<a id="sym-1523791"></a>

## FRDGBlackboard::FStruct::~FStruct

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 140 · prototype

```
FRDGBlackboard::FStruct::~FStruct()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523792"></a>

## FRDGBlackboard::TStruct::TStruct

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 147 · function

```
FRDGBlackboard::TStruct::TStruct(TArgs &&...Args)
```

AST · строки 147–149

```
148 Инициализирует — : Struct(Forward<TArgs&&>(Args)...)
149 Пустое тело функции.
```

<a id="sym-1523793"></a>

## FRDGBlackboard::GetTypeName

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 155 · function

```
FString FRDGBlackboard::GetTypeName()
```

AST · строки 155–160

```
158 Операция — static_assert(sizeof(StructType) == 0, "Struct has not been registered with the RDG blackboard. Use RDG_REGISTER_BLACKBOARD_STRUCT to do this.");
159 Возвращает FString()
```

<a id="sym-1523794"></a>

## FRDGBlackboard::GetTypeName

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 162 · prototype

```
FString FRDGBlackboard::GetTypeName(const TCHAR * ClassName,const TCHAR * FileName,uint32 LineNumber)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520341)

<a id="sym-1523795"></a>

## FRDGBlackboard::AllocateIndex

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 163 · prototype

```
uint32 FRDGBlackboard::AllocateIndex(FString && TypeName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520342)

<a id="sym-1523796"></a>

## FRDGBlackboard::GetStructIndex

Source/Runtime/RenderCore/Public/RenderGraphBlackboard.h, строка 166 · function

```
uint32 FRDGBlackboard::GetStructIndex()
```

AST · строки 166–174

```
168 Объявляет — static uint32 Index = UINT_MAX;
169 Если (Index == UINT_MAX)
171   Записывает в Index значение AllocateIndex(GetTypeName<StructType>())
173 Возвращает Index
```

<a id="sym-1523797"></a>

## FRDGBuilder::FAsyncDeleter::~FAsyncDeleter

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 59 · prototype

```
FRDGBuilder::FAsyncDeleter::~FAsyncDeleter()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520367)

<a id="sym-1523798"></a>

## FRDGBuilder::FRDGBuilder

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 66 · prototype

```
FRDGBuilder::FRDGBuilder(FRHICommandListImmediate & RHICmdList,FRDGEventName Name={},ERDGBuilderFlags Flags=ERDGBuilderFlags::None,EShaderPlatform ShaderPlatform=GMaxRHIShaderPlatform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520366)

<a id="sym-1523799"></a>

## FRDGBuilder::FRDGBuilder

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 67 · prototype

```
FRDGBuilder::FRDGBuilder(const FRDGBuilder &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1523800"></a>

## FRDGBuilder::~FRDGBuilder

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 68 · prototype

```
FRDGBuilder::~FRDGBuilder()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520373)

<a id="sym-1523801"></a>

## FRDGBuilder::FindExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 71 · prototype

```
FRDGTexture * FRDGBuilder::FindExternalTexture(FRHITexture * Texture) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524029)

Комментарий исходника

```
Finds an RDG texture associated with the external texture, or returns null if none is found.
```

<a id="sym-1523802"></a>

## FRDGBuilder::FindExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 72 · prototype

```
FRDGTexture * FRDGBuilder::FindExternalTexture(IPooledRenderTarget * ExternalPooledTexture) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524030)

<a id="sym-1523803"></a>

## FRDGBuilder::FindExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 75 · prototype

```
FRDGBuffer * FRDGBuilder::FindExternalBuffer(FRHIBuffer * Buffer) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524031)

Комментарий исходника

```
Finds an RDG buffer associated with the external buffer, or returns null if none is found.
```

<a id="sym-1523804"></a>

## FRDGBuilder::FindExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 76 · prototype

```
FRDGBuffer * FRDGBuilder::FindExternalBuffer(FRDGPooledBuffer * ExternalPooledBuffer) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524032)

<a id="sym-1523805"></a>

## FRDGBuilder::RegisterExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 79 · prototype

```
FRDGTextureRef FRDGBuilder::RegisterExternalTexture(const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,ERDGTextureFlags Flags=ERDGTextureFlags::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520387)

Комментарий исходника

```
Registers a external pooled render target texture to be tracked by the render graph. The name of the registered RDG texture is pulled from the pooled render target.
```

<a id="sym-1523806"></a>

## FRDGBuilder::RegisterExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 84 · prototype

```
FRDGTextureRef FRDGBuilder::RegisterExternalTexture(const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,const TCHAR * NameIfNotRegistered,ERDGTextureFlags Flags=ERDGTextureFlags::None)
```

Комментарий исходника

```
Register an external texture with a custom name. The name is only used if the texture has not already been registered.
```

<a id="sym-1523807"></a>

## FRDGBuilder::RegisterExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 90 · prototype

```
FRDGBufferRef FRDGBuilder::RegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,ERDGBufferFlags Flags=ERDGBufferFlags::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520389)

Комментарий исходника

```
Register a external buffer to be tracked by the render graph.
```

<a id="sym-1523808"></a>

## FRDGBuilder::RegisterExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 91 · prototype

```
FRDGBufferRef FRDGBuilder::RegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,ERDGBufferFlags Flags,ERHIAccess AccessFinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523809"></a>

## FRDGBuilder::RegisterExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 94 · prototype

```
FRDGBufferRef FRDGBuilder::RegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,const TCHAR * NameIfNotRegistered,ERDGBufferFlags Flags=ERDGBufferFlags::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520390)

Комментарий исходника

```
Register an external buffer with a custom name. The name is only used if the buffer has not already been registered.
```

<a id="sym-1523810"></a>

## FRDGBuilder::CreateTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 104 · prototype

```
FRDGTextureRef FRDGBuilder::CreateTexture(const FRDGTextureDesc & Desc,const TCHAR * Name,ERDGTextureFlags Flags=ERDGTextureFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524033)

Комментарий исходника

```
Create graph tracked texture from a descriptor. The CPU memory is guaranteed to be valid through execution of
 the graph, at which point it is released. The underlying RHI texture lifetime is only guaranteed for passes which
 declare the texture in the pass parameter struct. The name is the name used for GPU debugging tools and the the
 VisualizeTexture/Vis command.
```

<a id="sym-1523811"></a>

## FRDGBuilder::CreateBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 110 · prototype

```
FRDGBufferRef FRDGBuilder::CreateBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGBufferFlags Flags=ERDGBufferFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524034)

Комментарий исходника

```
Create graph tracked buffer from a descriptor. The CPU memory is guaranteed to be valid through execution of
 the graph, at which point it is released. The underlying RHI buffer lifetime is only guaranteed for passes which
 declare the buffer in the pass parameter struct. The name is the name used for GPU debugging tools.
```

<a id="sym-1523812"></a>

## FRDGBuilder::CreateBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 116 · prototype

```
FRDGBufferRef FRDGBuilder::CreateBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,FRDGBufferNumElementsCallback && NumElementsCallback,ERDGBufferFlags Flags=ERDGBufferFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524035)

Комментарий исходника

```
A variant of CreateBuffer where users supply NumElements through a callback. This allows creating buffers with
 sizes unknown at creation time. The callback is called before executing the most recent RDG pass that references
 the buffer so data must be ready before that.
```

<a id="sym-1523813"></a>

## FRDGBuilder::CreateSRV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 119 · prototype

```
FRDGTextureSRVRef FRDGBuilder::CreateSRV(const FRDGTextureSRVDesc & Desc)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524036)

Комментарий исходника

```
Create graph tracked SRV for a texture from a descriptor.
```

<a id="sym-1523814"></a>

## FRDGBuilder::CreateSRV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 122 · prototype

```
FRDGBufferSRVRef FRDGBuilder::CreateSRV(const FRDGBufferSRVDesc & Desc)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524037)

Комментарий исходника

```
Create graph tracked SRV for a buffer from a descriptor.
```

<a id="sym-1523815"></a>

## FRDGBuilder::CreateSRV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 124 · function

```
FRDGBufferSRVRef FRDGBuilder::CreateSRV(FRDGBufferRef Buffer,EPixelFormat Format)
```

AST · строки 124–127

```
126 Возвращает CreateSRV(FRDGBufferSRVDesc(Buffer, Format))
```

<a id="sym-1523816"></a>

## FRDGBuilder::CreateUAV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 130 · prototype

```
FRDGTextureUAVRef FRDGBuilder::CreateUAV(const FRDGTextureUAVDesc & Desc,ERDGUnorderedAccessViewFlags Flags=ERDGUnorderedAccessViewFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524038)

Комментарий исходника

```
Create graph tracked UAV for a texture from a descriptor.
```

<a id="sym-1523817"></a>

## FRDGBuilder::CreateUAV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 132 · function

```
FRDGTextureUAVRef FRDGBuilder::CreateUAV(FRDGTextureRef Texture,ERDGUnorderedAccessViewFlags Flags=ERDGUnorderedAccessViewFlags::None,EPixelFormat Format=PF_Unknown)
```

AST · строки 132–135

```
134 Возвращает CreateUAV(FRDGTextureUAVDesc(Texture, /* MipLevel */ 0, Format), Flags)
```

<a id="sym-1523818"></a>

## FRDGBuilder::CreateUAV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 138 · prototype

```
FRDGBufferUAVRef FRDGBuilder::CreateUAV(const FRDGBufferUAVDesc & Desc,ERDGUnorderedAccessViewFlags Flags=ERDGUnorderedAccessViewFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524039)

Комментарий исходника

```
Create graph tracked UAV for a buffer from a descriptor.
```

<a id="sym-1523819"></a>

## FRDGBuilder::CreateUAV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 140 · function

```
FRDGBufferUAVRef FRDGBuilder::CreateUAV(FRDGBufferRef Buffer,EPixelFormat Format,ERDGUnorderedAccessViewFlags Flags=ERDGUnorderedAccessViewFlags::None)
```

AST · строки 140–143

```
142 Возвращает CreateUAV(FRDGBufferUAVDesc(Buffer, Format), Flags)
```

<a id="sym-1523820"></a>

## FRDGBuilder::CreateUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 150 · prototype

```
TRDGUniformBufferRef<ParameterStructType> FRDGBuilder::CreateUniformBuffer(const ParameterStructType * ParameterStruct)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524054)

Комментарий исходника

```
Creates a graph tracked uniform buffer which can be attached to passes. These uniform buffers require some care
 because they will bulk transition all resources. The graph will only transition resources which are not also
 bound for write access by the pass.
```

<a id="sym-1523821"></a>

## FRDGBuilder::Alloc

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 156 · prototype

```
void * FRDGBuilder::Alloc(uint64 SizeInBytes,uint32 AlignInBytes=16)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524040)

Комментарий исходника

```
Allocates raw memory using an allocator tied to the lifetime of the graph.
```

<a id="sym-1523822"></a>

## FRDGBuilder::AllocPOD

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 160 · prototype

```
PODType * FRDGBuilder::AllocPOD()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524041)

Комментарий исходника

```
Allocates POD memory using an allocator tied to the lifetime of the graph. Does not construct / destruct.
```

<a id="sym-1523823"></a>

## FRDGBuilder::AllocPODArray

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 164 · prototype

```
PODType * FRDGBuilder::AllocPODArray(uint32 Count)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524042)

Комментарий исходника

```
Allocates POD memory using an allocator tied to the lifetime of the graph. Does not construct / destruct.
```

<a id="sym-1523824"></a>

## FRDGBuilder::AllocPODArrayView

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 168 · prototype

```
TArrayView<PODType> FRDGBuilder::AllocPODArrayView(uint32 Count)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524043)

Комментарий исходника

```
Allocates POD memory using an allocator tied to the lifetime of the graph. Does not construct / destruct.
```

<a id="sym-1523825"></a>

## FRDGBuilder::AllocObject

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 172 · prototype

```
ObjectType * FRDGBuilder::AllocObject(TArgs &&...Args)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524044)

Комментарий исходника

```
Allocates a C++ object using an allocator tied to the lifetime of the graph. Will destruct the object.
```

<a id="sym-1523826"></a>

## FRDGBuilder::AllocArray

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 176 · prototype

```
TArray<ObjectType,SceneRenderingAllocator> & FRDGBuilder::AllocArray()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524045)

Комментарий исходника

```
Allocates a C++ array where both the array and the data are tied to the lifetime of the graph. The array itself is safe to pass into an RDG lambda.
```

<a id="sym-1523827"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 180 · prototype

```
ParameterStructType * FRDGBuilder::AllocParameters()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524046)

Комментарий исходника

```
Allocates a parameter struct with a lifetime tied to graph execution.
```

<a id="sym-1523828"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 184 · prototype

```
ParameterStructType * FRDGBuilder::AllocParameters(const ParameterStructType * StructToCopy)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524047)

Комментарий исходника

```
Allocates a parameter struct with a lifetime tied to graph execution, and copies contents from an existing parameters struct.
```

<a id="sym-1523829"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 188 · prototype

```
BaseParameterStructType * FRDGBuilder::AllocParameters(const FShaderParametersMetadata * ParametersMetadata)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524048)

Комментарий исходника

```
Allocates a data-driven parameter struct with a lifetime tied to graph execution.
```

<a id="sym-1523830"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 192 · prototype

```
TStridedView<BaseParameterStructType> FRDGBuilder::AllocParameters(const FShaderParametersMetadata * ParametersMetadata,uint32 NumStructs)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524049)

Комментарий исходника

```
Allocates an array of data-driven parameter structs with a lifetime tied to graph execution.
```

<a id="sym-1523831"></a>

## FRDGBuilder::AddPostExecuteCallback

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 197 · function

```
void FRDGBuilder::AddPostExecuteCallback(TUniqueFunction<void ()> && Callback)
```

AST · строки 197–201

```
199 Вызывает check(Callback)
200 Вызывает PostExecuteCallbacks.Emplace(Forward<TUniqueFunction<void()>&&>(Callback))
```

<a id="sym-1523832"></a>

## FRDGBuilder::AddPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 221 · prototype

```
FRDGPassRef FRDGBuilder::AddPass(FRDGEventName && Name,const ParameterStructType * ParameterStruct,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

Комментарий исходника

```
Adds a lambda pass to the graph with an accompanied pass parameter struct.

 RDG resources declared in the struct (via _RDG parameter macros) are safe to access in the lambda. The pass parameter struct
 should be allocated by AllocParameters(), and once passed in, should not be mutated. It is safe to provide the same parameter
 struct to multiple passes, so long as it is kept immutable. The lambda is deferred until execution unless the immediate debug
 mode is enabled. All lambda captures should assume deferral of execution.

 The lambda must include a single RHI command list as its parameter. The exact type of command list depends on the workload.
 For example, use FRHIComputeCommandList& for Compute / AsyncCompute workloads. Raster passes should use FRHICommandList&.
 Prefer not to use FRHICommandListImmediate& unless actually required.

 Declare the type of GPU workload (i.e. Copy, Compute / AsyncCompute, Graphics) to the pass via the Flags argument. This is
 used to determine async compute regions, render pass setup / merging, RHI transition accesses, etc. Other flags exist for
 specialized purposes, like forcing a pass to never be culled (NeverCull). See ERDGPassFlags for more info.

 The pass name is used by debugging / profiling tools.
```

<a id="sym-1523833"></a>

## FRDGBuilder::AddPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 225 · prototype

```
FRDGPassRef FRDGBuilder::AddPass(FRDGEventName && Name,const FShaderParametersMetadata * ParametersMetadata,const void * ParameterStruct,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

Комментарий исходника

```
Adds a lambda pass to the graph with a runtime-generated parameter struct.
```

<a id="sym-1523834"></a>

## FRDGBuilder::AddPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 233 · prototype

```
FRDGPassRef FRDGBuilder::AddPass(FRDGEventName && Name,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

Комментарий исходника

```
Adds a lambda pass to the graph without any parameters. This useful for deferring RHI work onto the graph timeline,
 or incrementally porting code to use the graph system. NeverCull and SkipRenderPass (if Raster) are implicitly added
 to Flags. AsyncCompute is not allowed. It is never permitted to access a created (i.e. not externally registered) RDG
 resource outside of passes it is registered with, as the RHI lifetime is not guaranteed.
```

<a id="sym-1523835"></a>

## FRDGBuilder::AddDispatchPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 240 · prototype

```
FRDGPassRef FRDGBuilder::AddDispatchPass(FRDGEventName && Name,const ParameterStructType * ParameterStruct,ERDGPassFlags Flags,LaunchLambdaType && LaunchLambda)
```

Комментарий исходника

```
Adds a pass that takes a FRDGDispatchPassBuilder instead of a RHI command list. The lambda should create command lists
 and launch tasks to record commands into them. Each task should call EndRenderPass() (if raster) and FinishRecording()
 to complete each command list. The user is responsible for task management of dispatched command lists.
```

<a id="sym-1523836"></a>

## FRDGBuilder::SetPassWorkload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 246 · prototype

```
void FRDGBuilder::SetPassWorkload(FRDGPass * Pass,uint32 Workload)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524060)

Комментарий исходника

```
Sets the expected workload of the pass execution lambda. The default workload is 1 and is more or less the 'average cost' of a pass.
 Recommended usage is to set a workload equal to the number of complex draw / dispatch calls (each with its own parameters, etc), and
 only as a performance tweak if a particular pass is very expensive relative to other passes.
```

<a id="sym-1523837"></a>

## FRDGBuilder::AddPassDependency

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 249 · prototype

```
void FRDGBuilder::AddPassDependency(FRDGPass * Producer,FRDGPass * Consumer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520391)

Комментарий исходника

```
Adds a user-defined dependency between two passes. This can be used to fine-tune async compute overlap by forcing a sync point.
```

<a id="sym-1523838"></a>

## FRDGBuilder::AddDispatchHint

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 252 · prototype

```
void FRDGBuilder::AddDispatchHint()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524072)

Комментарий исходника

```
A hint to the builder to flush work to the RHI thread after the last queued pass on the execution timeline.
```

<a id="sym-1523839"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 256 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambda && Task,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Употребления имени в той же области · [строка 1913](symbols-1521.md#sym-1520408)

Комментарий исходника

```
Launches a task that is synced prior to graph execution. If parallel execution is not enabled, the lambda is run immediately.
```

<a id="sym-1523840"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 259 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambda && Task,UE::Tasks::ETaskPriority Priority,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1913](symbols-1521.md#sym-1520408)

<a id="sym-1523841"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 262 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambda && Task,UE::Tasks::FPipe * Pipe,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1913](symbols-1521.md#sym-1520408)

<a id="sym-1523842"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 265 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambda && Task,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1913](symbols-1521.md#sym-1520408)

<a id="sym-1523843"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 268 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambda && Task,UE::Tasks::FPipe * Pipe,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1913](symbols-1521.md#sym-1520408)

<a id="sym-1523844"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 272 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambda && Task,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Комментарий исходника

```
Launches a task that is synced prior to graph execution. If parallel execution is not enabled, the lambda is run immediately.
```

<a id="sym-1523845"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 275 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambda && Task,UE::Tasks::ETaskPriority Priority,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523846"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 278 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambda && Task,UE::Tasks::FPipe * Pipe,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523847"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 281 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambda && Task,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523848"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 284 · prototype

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambda && Task,UE::Tasks::FPipe * Pipe,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal,bool bCondition=true,ERDGSetupTaskWaitPoint WaitPoint=ERDGSetupTaskWaitPoint::Compile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523849"></a>

## FRDGBuilder::IsParallelSetupEnabled

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 287 · function

```
bool FRDGBuilder::IsParallelSetupEnabled() const
```

AST · строки 287–290

```
289 Возвращает ParallelSetup.bEnabled
```

<a id="sym-1523850"></a>

## FRDGBuilder::IsAsyncComputeEnabled

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 292 · function

```
bool FRDGBuilder::IsAsyncComputeEnabled() const
```

AST · строки 292–295

```
294 Возвращает bSupportsAsyncCompute
```

<a id="sym-1523851"></a>

## FRDGBuilder::SetFlushResourcesRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 301 · prototype

```
void FRDGBuilder::SetFlushResourcesRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520357)

Комментарий исходника

```
Tells the builder to delete unused RHI resources. The behavior of this method depends on whether RDG immediate mode is enabled:
  Deferred:  RHI resource flushes are performed prior to execution.
  Immediate: RHI resource flushes are performed immediately.
```

<a id="sym-1523852"></a>

## FRDGBuilder::SkipInitialAsyncComputeFence

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 306 · prototype

```
void FRDGBuilder::SkipInitialAsyncComputeFence()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524061)

Комментарий исходника

```
Tells the RDG Builder that it is safe not to issue a fence from Async Compute -> Graphics at the start of the graph.
 By default RDG will issue the fence to keep new work from overlapping with work from prior builders.
```

<a id="sym-1523853"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 309 · prototype

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524062)

Комментарий исходника

```
Queues a buffer upload operation prior to execution. The resource lifetime is extended and the data is uploaded prior to executing passes.
```

<a id="sym-1523854"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 312 · function

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,TArrayView<ElementType,int32> Container,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

AST · строки 312–315

```
314 Вызывает QueueBufferUpload(Buffer, Container.GetData(), Container.Num() * sizeof(ElementType), InitialDataFlags)
```

<a id="sym-1523855"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 318 · prototype

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize,FRDGBufferInitialDataFreeCallback && InitialDataFreeCallback)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524063)

Комментарий исходника

```
Queues a buffer upload operation prior to execution. The resource lifetime is extended and the data is uploaded prior to executing passes.
```

<a id="sym-1523856"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 321 · function

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,TArrayView<ElementType,int32> Container,FRDGBufferInitialDataFreeCallback && InitialDataFreeCallback)
```

AST · строки 321–324

```
323 Вызывает QueueBufferUpload(Buffer, Container.GetData(), Container.Num() * sizeof(ElementType), InitialDataFreeCallback)
```

<a id="sym-1523857"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 327 · prototype

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,FRDGBufferInitialDataFillCallback && InitialDataFillCallback)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524064)

Комментарий исходника

```
A variant where the buffer is mapped and the pointer / size is provided to the callback to fill the buffer pointer.
```

<a id="sym-1523858"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 332 · prototype

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524065)

Комментарий исходника

```
A variant where InitialData and InitialDataSize are supplied through callbacks. This allows queuing an upload with information unknown at
 creation time. The callbacks are called before RDG pass execution so data must be ready before that.
```

<a id="sym-1523859"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 333 · prototype

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback,FRDGBufferInitialDataFreeCallback && InitialDataFreeCallback)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524066)

<a id="sym-1523860"></a>

## FRDGBuilder::QueueCommitReservedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 339 · prototype

```
void FRDGBuilder::QueueCommitReservedBuffer(FRDGBufferRef Buffer,uint64 CommitSizeInBytes)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524067)

Комментарий исходника

```
Queues a reserved buffer commit on first use of the buffer in the graph. The commit is applied at the start of the graph and
 synced at the pass when the resource is first used, or at the end of the graph if the resource is unused and external. A resource
 may only be assigned a commit size once.
```

<a id="sym-1523861"></a>

## FRDGBuilder::QueueTextureExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 345 · prototype

```
void FRDGBuilder::QueueTextureExtraction(FRDGTextureRef Texture,TRefCountPtr<IPooledRenderTarget> * OutPooledTexturePtr,ERDGResourceExtractionFlags Flags=ERDGResourceExtractionFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524069)

Комментарий исходника

```
Queues a pooled render target extraction to happen at the end of graph execution. For graph-created textures, this extends
 the lifetime of the GPU resource until execution, at which point the pointer is filled. If specified, the texture is transitioned
 to the AccessFinal state, or kDefaultAccessFinal otherwise.
```

<a id="sym-1523862"></a>

## FRDGBuilder::QueueTextureExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 346 · prototype

```
void FRDGBuilder::QueueTextureExtraction(FRDGTextureRef Texture,TRefCountPtr<IPooledRenderTarget> * OutPooledTexturePtr,ERHIAccess AccessFinal,ERDGResourceExtractionFlags Flags=ERDGResourceExtractionFlags::None)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524068)

<a id="sym-1523863"></a>

## FRDGBuilder::QueueBufferExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 352 · prototype

```
void FRDGBuilder::QueueBufferExtraction(FRDGBufferRef Buffer,TRefCountPtr<FRDGPooledBuffer> * OutPooledBufferPtr)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524070)

Комментарий исходника

```
Queues a pooled buffer extraction to happen at the end of graph execution. For graph-created buffers, this extends the lifetime
 of the GPU resource until execution, at which point the pointer is filled. If specified, the buffer is transitioned to the
 AccessFinal state, or kDefaultAccessFinal otherwise.
```

<a id="sym-1523864"></a>

## FRDGBuilder::QueueBufferExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 353 · prototype

```
void FRDGBuilder::QueueBufferExtraction(FRDGBufferRef Buffer,TRefCountPtr<FRDGPooledBuffer> * OutPooledBufferPtr,ERHIAccess AccessFinal)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524071)

<a id="sym-1523865"></a>

## FRDGBuilder::ConvertToExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 359 · prototype

```
const TRefCountPtr<IPooledRenderTarget> & FRDGBuilder::ConvertToExternalTexture(FRDGTextureRef Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520376)

Комментарий исходника

```
For graph-created resources, this forces immediate allocation of the underlying pooled resource, effectively promoting it
 to an external resource. This will increase memory pressure, but allows for querying the pooled resource with GetPooled{Texture, Buffer}.
 This is primarily used as an aid for porting code incrementally to RDG.
```

<a id="sym-1523866"></a>

## FRDGBuilder::ConvertToExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 360 · prototype

```
const TRefCountPtr<FRDGPooledBuffer> & FRDGBuilder::ConvertToExternalBuffer(FRDGBufferRef Buffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520375)

<a id="sym-1523867"></a>

## FRDGBuilder::ConvertToExternalUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 366 · prototype

```
FRHIUniformBuffer * FRDGBuilder::ConvertToExternalUniformBuffer(FRDGUniformBufferRef UniformBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520377)

Комментарий исходника

```
For a graph-created uniform buffer, this forces immediate allocation of the underlying resource, effectively promoting it
 to an external resource. This will increase memory pressure, but allows access to the RHI resource.
 Graph resources that are referenced in the buffer will be converted to external.
 This is primarily used as an aid for porting code incrementally to RDG.
```

<a id="sym-1523868"></a>

## FRDGBuilder::GetPooledTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 369 · prototype

```
const TRefCountPtr<IPooledRenderTarget> & FRDGBuilder::GetPooledTexture(FRDGTextureRef Texture) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524089)

Комментарий исходника

```
Performs an immediate query for the underlying pooled resource. This is only allowed for external or extracted resources.
```

<a id="sym-1523869"></a>

## FRDGBuilder::GetPooledBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 370 · prototype

```
const TRefCountPtr<FRDGPooledBuffer> & FRDGBuilder::GetPooledBuffer(FRDGBufferRef Buffer) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524090)

<a id="sym-1523870"></a>

## FRDGBuilder::SetTextureAccessFinal

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 373 · prototype

```
void FRDGBuilder::SetTextureAccessFinal(FRDGTextureRef Texture,ERHIAccess Access)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524091)

Комментарий исходника

```
(External | Extracted only) Sets the access to transition to after execution at the end of the graph. Overwrites any previously set final access.
```

<a id="sym-1523871"></a>

## FRDGBuilder::SetBufferAccessFinal

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 376 · prototype

```
void FRDGBuilder::SetBufferAccessFinal(FRDGBufferRef Buffer,ERHIAccess Access)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524092)

Комментарий исходника

```
(External | Extracted only) Sets the access to transition to after execution at the end of the graph. Overwrites any previously set final access.
```

<a id="sym-1523872"></a>

## FRDGBuilder::UseExternalAccessMode

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 384 · prototype

```
void FRDGBuilder::UseExternalAccessMode(FRDGViewableResource * Resource,ERHIAccess ReadOnlyAccess,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

Комментарий исходника

```
Configures the resource for external access for all subsequent passes, or until UseInternalAccessMode is called.
 Only read-only access states are allowed. When in external access mode, it is safe to access the underlying RHI
 resource directly in later RDG passes. This method is only allowed for registered or externally converted resources.
 The method effectively guarantees that RDG will transition the resource into the desired state for all subsequent
 passes so long as the resource remains externally accessible.
```

<a id="sym-1523873"></a>

## FRDGBuilder::UseExternalAccessMode

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 386 · function

```
void FRDGBuilder::UseExternalAccessMode(TArrayView<FRDGViewableResource * const> Resources,ERHIAccess ReadOnlyAccess,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

AST · строки 386–392

```
388 Перебор — for (FRDGViewableResource* Resource : Resources)
390   Вызывает UseExternalAccessMode(Resource, ReadOnlyAccess, Pipelines)
```

<a id="sym-1523874"></a>

## FRDGBuilder::UseInternalAccessMode

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 398 · prototype

```
void FRDGBuilder::UseInternalAccessMode(FRDGViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520383)

Комментарий исходника

```
Use this method to resume tracking of a resource after calling UseExternalAccessMode. It is safe to call this method
 even if external access mode was not enabled (it will simply no-op). It is not valid to access the underlying RHI
 resource in any pass added after calling this method.
```

<a id="sym-1523875"></a>

## FRDGBuilder::UseInternalAccessMode

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 400 · function

```
void FRDGBuilder::UseInternalAccessMode(TArrayView<FRDGViewableResource * const> Resources)
```

AST · строки 400–406

```
402 Перебор — for (FRDGViewableResource* Resource : Resources)
404   Вызывает UseInternalAccessMode(Resource)
```

<a id="sym-1523876"></a>

## FRDGBuilder::FlushSetupQueue

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 409 · prototype

```
void FRDGBuilder::FlushSetupQueue()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520405)

Комментарий исходника

```
Flushes all queued passes to an async task to perform setup work.
```

<a id="sym-1523877"></a>

## FRDGBuilder::Execute

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 412 · prototype

```
void FRDGBuilder::Execute()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520408)

Комментарий исходника

```
Executes the queued passes, managing setting of render targets (RHI RenderPasses), resource transitions and queued texture extraction.
```

<a id="sym-1523878"></a>

## FRDGBuilder::TickPoolElements

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 415 · prototype

```
void FRDGBuilder::TickPoolElements()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520360)

Комментарий исходника

```
Per-frame update of the render graph resource pool.
```

<a id="sym-1523879"></a>

## FRDGBuilder::IsImmediateMode

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 418 · prototype

```
bool FRDGBuilder::IsImmediateMode()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520361)

Комментарий исходника

```
Whether RDG is running in immediate mode.
```

<a id="sym-1523880"></a>

## FRDGBuilder::WaitForAsyncDeleteTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 421 · prototype

```
void FRDGBuilder::WaitForAsyncDeleteTask()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520369)

Комментарий исходника

```
Waits for the last RDG async delete task that was launched. If the event is valid it is consumed. Thus, it is not thread safe to wait from multiple threads at once.
```

<a id="sym-1523881"></a>

## FRDGBuilder::GetAsyncDeleteTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 424 · prototype

```
const UE::Tasks::FTask & FRDGBuilder::GetAsyncDeleteTask()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520370)

Комментарий исходника

```
Returns the last RDG chained deletion task that was launched.
```

<a id="sym-1523882"></a>

## FRDGBuilder::WaitForAsyncExecuteTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 427 · prototype

```
void FRDGBuilder::WaitForAsyncExecuteTask()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520371)

Комментарий исходника

```
Waits for the last RDG chained execution task that was launched.
```

<a id="sym-1523883"></a>

## FRDGBuilder::GetAsyncExecuteTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 430 · prototype

```
const UE::Tasks::FTask & FRDGBuilder::GetAsyncExecuteTask()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520372)

Комментарий исходника

```
Returns the last RDG chained execution task that was launched.
```

<a id="sym-1523884"></a>

## FRDGBuilder::BeginResourceDump

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 436 · prototype

```
FString FRDGBuilder::BeginResourceDump(const TCHAR * Cmd=TEXT (""),const TCHAR * Context=TEXT (""))
```

[Разбор связанной реализации](symbols-1520.md#sym-1519768)

<a id="sym-1523885"></a>

## FRDGBuilder::IsDumpingFrame

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 437 · prototype

```
bool FRDGBuilder::IsDumpingFrame()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1520.md#sym-1519781) · [вариант 2](symbols-1524.md#sym-1523886)

<a id="sym-1523886"></a>

## FRDGBuilder::IsDumpingFrame

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 439 · function

```
bool FRDGBuilder::IsDumpingFrame()
```

Внешние ветви препроцессора по исходному тексту

```
#if RDG_DUMP_RESOURCES → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 439–439

```
439 Возвращает false
```

<a id="sym-1523887"></a>

## FRDGBuilder::EnableForceCopyCrossGPU

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 444 · function

```
void FRDGBuilder::EnableForceCopyCrossGPU()
```

Выполняет присваивание bForceCopyCrossGPU из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–447

```
446 Записывает в bForceCopyCrossGPU значение true
```

<a id="sym-1523888"></a>

## FRDGBuilder::OverridePassFlags

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 477 · prototype

```
ERDGPassFlags FRDGBuilder::OverridePassFlags(const TCHAR * PassName,ERDGPassFlags Flags) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520362)

<a id="sym-1523889"></a>

## FRDGBuilder::GetProloguePass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 479 · function

```
FRDGPass * FRDGBuilder::GetProloguePass() const
```

AST · строки 479–482

```
481 Возвращает ProloguePass
```

<a id="sym-1523890"></a>

## FRDGBuilder::GetProloguePassHandle

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 485 · function

```
FRDGPassHandle FRDGBuilder::GetProloguePassHandle() const
```

Возвращает результат FRDGPassHandle с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает FRDGPassHandle(0)
```

<a id="sym-1523891"></a>

## FRDGBuilder::GetEpiloguePassHandle

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 491 · function

```
FRDGPassHandle FRDGBuilder::GetEpiloguePassHandle() const
```

AST · строки 491–495

```
493 Вызывает checkf(EpiloguePass, TEXT("The handle is not valid until the epilogue has been added to the graph during execution."))
494 Возвращает Passes.Last()
```

<a id="sym-1523892"></a>

## FRDGBuilder::GetRenderPassInfo

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 497 · prototype

```
FRHIRenderPassInfo FRDGBuilder::GetRenderPassInfo(const FRDGPass * Pass) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1523893"></a>

## FRDGBuilder::AddPassInternal

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 500 · prototype

```
FRDGPass * FRDGBuilder::AddPassInternal(FRDGEventName && Name,const FShaderParametersMetadata * ParametersMetadata,const ParameterStructType * ParameterStruct,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524055)

<a id="sym-1523894"></a>

## FRDGBuilder::MarkResourcesAsProduced

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 507 · prototype

```
void FRDGBuilder::MarkResourcesAsProduced(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520429)

<a id="sym-1523895"></a>

## FRDGBuilder::SetupEmptyPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 509 · prototype

```
FRDGPass * FRDGBuilder::SetupEmptyPass(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520444)

<a id="sym-1523896"></a>

## FRDGBuilder::SetupParameterPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 510 · prototype

```
FRDGPass * FRDGBuilder::SetupParameterPass(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520443)

<a id="sym-1523897"></a>

## FRDGBuilder::SetupPassInternals

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 512 · prototype

```
void FRDGBuilder::SetupPassInternals(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520441)

<a id="sym-1523898"></a>

## FRDGBuilder::SetupPassResources

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 513 · prototype

```
void FRDGBuilder::SetupPassResources(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520435)

<a id="sym-1523899"></a>

## FRDGBuilder::SetupPassDependencies

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 514 · prototype

```
void FRDGBuilder::SetupPassDependencies(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520434)

<a id="sym-1523900"></a>

## FRDGBuilder::Compile

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 516 · prototype

```
void FRDGBuilder::Compile()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520398)

<a id="sym-1523901"></a>

## FRDGBuilder::CompilePassOps

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 517 · prototype

```
void FRDGBuilder::CompilePassOps(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520445)

<a id="sym-1523902"></a>

## FRDGBuilder::ExecuteSerialPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 519 · prototype

```
void FRDGBuilder::ExecuteSerialPass(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520466)

<a id="sym-1523903"></a>

## FRDGBuilder::ExecutePass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 521 · prototype

```
void FRDGBuilder::ExecutePass(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520465)

<a id="sym-1523904"></a>

## FRDGBuilder::ExecutePassPrologue

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 522 · prototype

```
void FRDGBuilder::ExecutePassPrologue(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520463)

<a id="sym-1523905"></a>

## FRDGBuilder::ExecutePassEpilogue

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 523 · prototype

```
void FRDGBuilder::ExecutePassEpilogue(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520464)

<a id="sym-1523906"></a>

## FRDGBuilder::PushPreScopes

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 525 · prototype

```
void FRDGBuilder::PushPreScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * FirstPass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520457)

<a id="sym-1523907"></a>

## FRDGBuilder::PushPassScopes

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 526 · prototype

```
void FRDGBuilder::PushPassScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520459)

<a id="sym-1523908"></a>

## FRDGBuilder::PopPassScopes

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 527 · prototype

```
void FRDGBuilder::PopPassScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520461)

<a id="sym-1523909"></a>

## FRDGBuilder::PopPreScopes

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 528 · prototype

```
void FRDGBuilder::PopPreScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * LastPass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520462)

<a id="sym-1523910"></a>

## FRDGBuilder::FExtractedTexture::FExtractedTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 541 · prototype

```
FRDGBuilder::FExtractedTexture::FExtractedTexture()
```

Явное объявление · строки 541–541

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523911"></a>

## FRDGBuilder::FExtractedTexture::FExtractedTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 543 · function

```
FRDGBuilder::FExtractedTexture::FExtractedTexture(FRDGTexture * InTexture,TRefCountPtr<IPooledRenderTarget> * InPooledTexture)
```

AST · строки 543–546

```
544 Инициализирует — : Texture(InTexture) , PooledTexture(InPooledTexture)
546 Пустое тело функции.
```

<a id="sym-1523912"></a>

## FRDGBuilder::FExtractedBuffer::FExtractedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 556 · prototype

```
FRDGBuilder::FExtractedBuffer::FExtractedBuffer()
```

Явное объявление · строки 556–556

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523913"></a>

## FRDGBuilder::FExtractedBuffer::FExtractedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 558 · function

```
FRDGBuilder::FExtractedBuffer::FExtractedBuffer(FRDGBuffer * InBuffer,TRefCountPtr<FRDGPooledBuffer> * InPooledBuffer)
```

AST · строки 558–561

```
559 Инициализирует — : Buffer(InBuffer) , PooledBuffer(InPooledBuffer)
561 Пустое тело функции.
```

<a id="sym-1523914"></a>

## FRDGBuilder::IsTransient

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 583 · prototype

```
bool FRDGBuilder::IsTransient(FRDGTextureRef Texture) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520364)

<a id="sym-1523915"></a>

## FRDGBuilder::IsTransient

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 584 · prototype

```
bool FRDGBuilder::IsTransient(FRDGBufferRef Buffer) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520363)

<a id="sym-1523916"></a>

## FRDGBuilder::IsTransientInternal

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 585 · prototype

```
bool FRDGBuilder::IsTransientInternal(FRDGViewableResource * Resource,bool bFastVRAM) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520365)

<a id="sym-1523917"></a>

## FRDGBuilder::FCollectResourceOp::Allocate

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 595 · function

```
FCollectResourceOp FRDGBuilder::FCollectResourceOp::Allocate(FRDGBufferHandle BufferHandle)
```

AST · строки 595–598

```
597 Возвращает FCollectResourceOp(BufferHandle.GetIndex(), ERDGViewableResourceType::Buffer, EOp::Allocate)
```

<a id="sym-1523918"></a>

## FRDGBuilder::FCollectResourceOp::Allocate

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 600 · function

```
FCollectResourceOp FRDGBuilder::FCollectResourceOp::Allocate(FRDGTextureHandle TextureHandle)
```

AST · строки 600–603

```
602 Возвращает FCollectResourceOp(TextureHandle.GetIndex(), ERDGViewableResourceType::Texture, EOp::Allocate)
```

<a id="sym-1523919"></a>

## FRDGBuilder::FCollectResourceOp::Deallocate

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 605 · function

```
FCollectResourceOp FRDGBuilder::FCollectResourceOp::Deallocate(FRDGBufferHandle BufferHandle)
```

AST · строки 605–608

```
607 Возвращает FCollectResourceOp(BufferHandle.GetIndex(), ERDGViewableResourceType::Buffer, EOp::Deallocate)
```

<a id="sym-1523920"></a>

## FRDGBuilder::FCollectResourceOp::Deallocate

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 610 · function

```
FCollectResourceOp FRDGBuilder::FCollectResourceOp::Deallocate(FRDGTextureHandle TextureHandle)
```

AST · строки 610–613

```
612 Возвращает FCollectResourceOp(TextureHandle.GetIndex(), ERDGViewableResourceType::Texture, EOp::Deallocate)
```

<a id="sym-1523921"></a>

## FRDGBuilder::FCollectResourceOp::FCollectResourceOp

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 615 · prototype

```
FRDGBuilder::FCollectResourceOp::FCollectResourceOp()
```

Явное объявление · строки 615–615

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1523922"></a>

## FRDGBuilder::FCollectResourceOp::FCollectResourceOp

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 616 · function

```
FRDGBuilder::FCollectResourceOp::FCollectResourceOp(uint32 InResourceIndex,ERDGViewableResourceType InResourceType,EOp InOp)
```

AST · строки 616–620

```
617 Инициализирует — : ResourceIndex(InResourceIndex) , ResourceType(static_cast<uint32>(InResourceType)) , Op(static_cast<uint32>(InOp))
620 Пустое тело функции.
```

<a id="sym-1523923"></a>

## FRDGBuilder::FCollectResourceOp::GetOp

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 622 · function

```
EOp FRDGBuilder::FCollectResourceOp::GetOp() const
```

AST · строки 622–625

```
624 Возвращает static_cast<EOp>(Op)
```

<a id="sym-1523924"></a>

## FRDGBuilder::FCollectResourceOp::GetResourceType

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 627 · function

```
ERDGViewableResourceType FRDGBuilder::FCollectResourceOp::GetResourceType() const
```

AST · строки 627–630

```
629 Возвращает static_cast<ERDGViewableResourceType>(ResourceType)
```

<a id="sym-1523925"></a>

## FRDGBuilder::FCollectResourceOp::GetTextureHandle

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 632 · function

```
FRDGTextureHandle FRDGBuilder::FCollectResourceOp::GetTextureHandle() const
```

AST · строки 632–636

```
634 Вызывает check(GetResourceType() == ERDGViewableResourceType::Texture)
635 Возвращает FRDGTextureHandle(ResourceIndex)
```

<a id="sym-1523926"></a>

## FRDGBuilder::FCollectResourceOp::GetBufferHandle

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 638 · function

```
FRDGBufferHandle FRDGBuilder::FCollectResourceOp::GetBufferHandle() const
```

AST · строки 638–642

```
640 Вызывает check(GetResourceType() == ERDGViewableResourceType::Buffer)
641 Возвращает FRDGBufferHandle(ResourceIndex)
```

<a id="sym-1523927"></a>

## FRDGBuilder::FinalizeDescs

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 668 · prototype

```
void FRDGBuilder::FinalizeDescs()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520467)

Комментарий исходника

```
Finalizes the resource descriptors by calling callbacks to gather resource sizes.
```

<a id="sym-1523928"></a>

## FRDGBuilder::CollectAllocations

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 671 · prototype

```
void FRDGBuilder::CollectAllocations(FCollectResourceContext & Context,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520468)

Комментарий исходника

```
Collects new resource allocations for the pass into the provided context.
```

<a id="sym-1523929"></a>

## FRDGBuilder::CollectAllocateTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 672 · prototype

```
void FRDGBuilder::CollectAllocateTexture(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGTexture * Texture)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3596](symbols-1521.md#sym-1520468)

<a id="sym-1523930"></a>

## FRDGBuilder::CollectAllocateBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 673 · prototype

```
void FRDGBuilder::CollectAllocateBuffer(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520472)

<a id="sym-1523931"></a>

## FRDGBuilder::CollectDeallocations

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 676 · prototype

```
void FRDGBuilder::CollectDeallocations(FCollectResourceContext & Context,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520469)

Комментарий исходника

```
Collects new resource deallocations for the pass into the provided context.
```

<a id="sym-1523932"></a>

## FRDGBuilder::CollectDeallocateTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 677 · prototype

```
void FRDGBuilder::CollectDeallocateTexture(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGTexture * Texture,uint32 ReferenceCount)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520471)

<a id="sym-1523933"></a>

## FRDGBuilder::CollectDeallocateBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 678 · prototype

```
void FRDGBuilder::CollectDeallocateBuffer(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGBuffer * Buffer,uint32 ReferenceCount)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520473)

<a id="sym-1523934"></a>

## FRDGBuilder::AllocateTransientResources

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 681 · prototype

```
void FRDGBuilder::AllocateTransientResources(TConstArrayView<FCollectResourceOp> Ops)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520454)

Комментарий исходника

```
Allocates resources using the provided lifetime op arrays.
```

<a id="sym-1523935"></a>

## FRDGBuilder::AllocatePooledTextures

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 682 · prototype

```
void FRDGBuilder::AllocatePooledTextures(FRHICommandListBase & RHICmdList,TConstArrayView<FCollectResourceOp> Ops)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520452)

<a id="sym-1523936"></a>

## FRDGBuilder::AllocatePooledBuffers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 683 · prototype

```
void FRDGBuilder::AllocatePooledBuffers(FRHICommandListBase & RHICmdList,TConstArrayView<FCollectResourceOp> Ops)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520453)

<a id="sym-1523937"></a>

## FRDGBuilder::CreateViews

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 686 · prototype

```
void FRDGBuilder::CreateViews(FRHICommandListBase & RHICmdList,TConstArrayView<FRDGViewHandle> ViewsToCreate)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520455)

Комментарий исходника

```
Creates resources for the provided handles.
```

<a id="sym-1523938"></a>

## FRDGBuilder::CreateUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 687 · prototype

```
void FRDGBuilder::CreateUniformBuffers(TConstArrayView<FRDGUniformBufferHandle> UniformBuffersToCreate)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520456)

<a id="sym-1523939"></a>

## FRDGBuilder::AllocatePooledRenderTargetRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 690 · prototype

```
TRefCountPtr<IPooledRenderTarget> FRDGBuilder::AllocatePooledRenderTargetRHI(FRHICommandListBase & RHICmdList,FRDGTextureRef Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520498)

Комментарий исходника

```
Allocates and returns a pooled resource for the RDG resource. Does not assign it.
```

<a id="sym-1523940"></a>

## FRDGBuilder::AllocatePooledBufferRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 691 · prototype

```
TRefCountPtr<FRDGPooledBuffer> FRDGBuilder::AllocatePooledBufferRHI(FRHICommandListBase & RHICmdList,FRDGBufferRef Buffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520499)

<a id="sym-1523941"></a>

## FRDGBuilder::SetExternalPooledRenderTargetRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 694 · prototype

```
void FRDGBuilder::SetExternalPooledRenderTargetRHI(FRDGTexture * Texture,IPooledRenderTarget * RenderTarget)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520500)

Комментарий исходника

```
Assigns an underlying RHI resource to an RDG resource.
```

<a id="sym-1523942"></a>

## FRDGBuilder::SetPooledTextureRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 695 · prototype

```
void FRDGBuilder::SetPooledTextureRHI(FRDGTexture * Texture,FRDGPooledTexture * PooledTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520501)

<a id="sym-1523943"></a>

## FRDGBuilder::SetTransientTextureRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 696 · prototype

```
void FRDGBuilder::SetTransientTextureRHI(FRDGTexture * Texture,FRHITransientTexture * TransientTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520503)

<a id="sym-1523944"></a>

## FRDGBuilder::SetDiscardPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 697 · prototype

```
void FRDGBuilder::SetDiscardPass(FRDGTexture * Texture,FRHITransientTexture * TransientTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520502)

<a id="sym-1523945"></a>

## FRDGBuilder::SetExternalPooledBufferRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 698 · prototype

```
void FRDGBuilder::SetExternalPooledBufferRHI(FRDGBuffer * Buffer,const TRefCountPtr<FRDGPooledBuffer> & PooledBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520504)

<a id="sym-1523946"></a>

## FRDGBuilder::SetPooledBufferRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 699 · prototype

```
void FRDGBuilder::SetPooledBufferRHI(FRDGBuffer * Buffer,FRDGPooledBuffer * PooledBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520505)

<a id="sym-1523947"></a>

## FRDGBuilder::SetTransientBufferRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 700 · prototype

```
void FRDGBuilder::SetTransientBufferRHI(FRDGBuffer * Buffer,FRHITransientBuffer * TransientBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520506)

<a id="sym-1523948"></a>

## FRDGBuilder::InitViewRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 703 · prototype

```
void FRDGBuilder::InitViewRHI(FRHICommandListBase & RHICmdList,FRDGView * View)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520511)

Комментарий исходника

```
Initializes various view types. Assumes that the underlying RHI viewable resource type is assigned.
```

<a id="sym-1523949"></a>

## FRDGBuilder::InitBufferViewRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 704 · prototype

```
void FRDGBuilder::InitBufferViewRHI(FRHICommandListBase & RHICmdList,FRDGBufferSRV * SRV)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4891](symbols-1521.md#sym-1520511)

<a id="sym-1523950"></a>

## FRDGBuilder::InitBufferViewRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 705 · prototype

```
void FRDGBuilder::InitBufferViewRHI(FRHICommandListBase & RHICmdList,FRDGBufferUAV * UAV)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520510)

<a id="sym-1523951"></a>

## FRDGBuilder::InitTextureViewRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 706 · prototype

```
void FRDGBuilder::InitTextureViewRHI(FRHICommandListBase & RHICmdList,FRDGTextureSRV * SRV)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4885](symbols-1521.md#sym-1520511)

<a id="sym-1523952"></a>

## FRDGBuilder::InitTextureViewRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 707 · prototype

```
void FRDGBuilder::InitTextureViewRHI(FRHICommandListBase & RHICmdList,FRDGTextureUAV * UAV)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4885](symbols-1521.md#sym-1520511)

<a id="sym-1523953"></a>

## FRDGBuilder::CompilePassBarriers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 731 · prototype

```
void FRDGBuilder::CompilePassBarriers()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520474)

<a id="sym-1523954"></a>

## FRDGBuilder::CollectPassBarriers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 732 · prototype

```
void FRDGBuilder::CollectPassBarriers()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520476)

<a id="sym-1523955"></a>

## FRDGBuilder::CollectPassBarriers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 733 · prototype

```
void FRDGBuilder::CollectPassBarriers(FRDGPassHandle PassHandle)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520477)

<a id="sym-1523956"></a>

## FRDGBuilder::CreatePassBarriers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 734 · prototype

```
void FRDGBuilder::CreatePassBarriers()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520480)

<a id="sym-1523957"></a>

## FRDGBuilder::FinalizeResources

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 735 · prototype

```
void FRDGBuilder::FinalizeResources()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520483)

<a id="sym-1523958"></a>

## FRDGBuilder::AddFirstTextureTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 737 · prototype

```
void FRDGBuilder::AddFirstTextureTransition(FRDGTextureRef Texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523959"></a>

## FRDGBuilder::AddFirstBufferTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 738 · prototype

```
void FRDGBuilder::AddFirstBufferTransition(FRDGBufferRef Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523960"></a>

## FRDGBuilder::AddLastTextureTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 740 · prototype

```
void FRDGBuilder::AddLastTextureTransition(FRDGTextureRef Texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523961"></a>

## FRDGBuilder::AddLastBufferTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 741 · prototype

```
void FRDGBuilder::AddLastBufferTransition(FRDGBufferRef Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1523962"></a>

## FRDGBuilder::AddCulledReservedCommitTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 743 · prototype

```
void FRDGBuilder::AddCulledReservedCommitTransition(FRDGBufferRef Buffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520490)

<a id="sym-1523963"></a>

## FRDGBuilder::AddTextureTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 746 · prototype

```
void FRDGBuilder::AddTextureTransition(FRDGTextureRef Texture,FRDGTextureSubresourceState & StateBefore,FRDGTextureSubresourceState & StateAfter,FilterSubresourceLambdaType && FilterSubresourceLambda)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3899](symbols-1521.md#sym-1520477) · [строка 4089](symbols-1521.md#sym-1520486) · [строка 4192](symbols-1521.md#sym-1520487)

<a id="sym-1523964"></a>

## FRDGBuilder::AddTextureTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 752 · function

```
void FRDGBuilder::AddTextureTransition(FRDGTextureRef Texture,FRDGTextureSubresourceState & StateBefore,FRDGTextureSubresourceState & StateAfter)
```

AST · строки 752–758

```
757 Вызывает AddTextureTransition(Texture, StateBefore, StateAfter, [](FRDGSubresourceState*, int32) { return true; })
```

<a id="sym-1523965"></a>

## FRDGBuilder::AddTextureTransition::__anon83098c6d0102

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 757 · function

```
FRDGBuilder::AddTextureTransition::__anon83098c6d0102(FRDGSubresourceState*, int32)
```

Лямбда AST · строки 757–757

```
757 Захват лямбды — []
757 Возвращает true
```

<a id="sym-1523966"></a>

## FRDGBuilder::AddBufferTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 761 · prototype

```
void FRDGBuilder::AddBufferTransition(FRDGBufferRef Buffer,FRDGSubresourceState * & StateBefore,FRDGSubresourceState * StateAfter,FilterSubresourceLambdaType && FilterSubresourceLambda)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520492)

<a id="sym-1523967"></a>

## FRDGBuilder::AddBufferTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 767 · function

```
void FRDGBuilder::AddBufferTransition(FRDGBufferRef Buffer,FRDGSubresourceState * & StateBefore,FRDGSubresourceState * StateAfter)
```

AST · строки 767–773

```
772 Вызывает AddBufferTransition(Buffer, StateBefore, StateAfter, [](FRDGSubresourceState*) { return true; })
```

<a id="sym-1523968"></a>

## FRDGBuilder::AddBufferTransition::__anon83098c6d0202

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 772 · function

```
FRDGBuilder::AddBufferTransition::__anon83098c6d0202(FRDGSubresourceState*)
```

Лямбда AST · строки 772–772

```
772 Захват лямбды — []
772 Возвращает true
```

<a id="sym-1523969"></a>

## FRDGBuilder::AddTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 775 · prototype

```
void FRDGBuilder::AddTransition(FRDGViewableResource * Resource,FRDGSubresourceState StateBefore,FRDGSubresourceState StateAfter,FRDGTransitionInfo TransitionInfo)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520493)

<a id="sym-1523970"></a>

## FRDGBuilder::AddAliasingTransition

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 781 · prototype

```
void FRDGBuilder::AddAliasingTransition(FRDGPassHandle BeginPassHandle,FRDGPassHandle EndPassHandle,FRDGViewableResource * Resource,const FRHITransientAliasingInfo & Info)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520495)

<a id="sym-1523971"></a>

## FRDGBuilder::GetEpilogueBarrierPassHandle

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 793 · function

```
FRDGPassHandle FRDGBuilder::GetEpilogueBarrierPassHandle(FRDGPassHandle Handle)
```

AST · строки 793–796

```
795 Возвращает Passes[Handle]->EpilogueBarrierPass
```

<a id="sym-1523972"></a>

## FRDGBuilder::GetPrologueBarrierPassHandle

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 798 · function

```
FRDGPassHandle FRDGBuilder::GetPrologueBarrierPassHandle(FRDGPassHandle Handle)
```

AST · строки 798–801

```
800 Возвращает Passes[Handle]->PrologueBarrierPass
```

<a id="sym-1523973"></a>

## FRDGBuilder::GetEpilogueBarrierPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 803 · function

```
FRDGPass * FRDGBuilder::GetEpilogueBarrierPass(FRDGPassHandle Handle)
```

AST · строки 803–806

```
805 Возвращает Passes[GetEpilogueBarrierPassHandle(Handle)]
```

<a id="sym-1523974"></a>

## FRDGBuilder::GetPrologueBarrierPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 808 · function

```
FRDGPass * FRDGBuilder::GetPrologueBarrierPass(FRDGPassHandle Handle)
```

AST · строки 808–811

```
810 Возвращает Passes[GetPrologueBarrierPassHandle(Handle)]
```

<a id="sym-1523975"></a>

## FRDGBuilder::AddToPrologueBarriersToEnd

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 814 · function

```
void FRDGBuilder::AddToPrologueBarriersToEnd(FRDGPassHandle Handle,FRDGBarrierBatchBegin & BarriersToBegin)
```

AST · строки 814–818

```
816 Объявляет — FRDGPass* Pass = GetPrologueBarrierPass(Handle);
817 Вызывает Pass->GetPrologueBarriersToEnd(Allocators.Transition).AddDependency(&BarriersToBegin)
```

<a id="sym-1523976"></a>

## FRDGBuilder::AddToEpilogueBarriersToEnd

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 821 · function

```
void FRDGBuilder::AddToEpilogueBarriersToEnd(FRDGPassHandle Handle,FRDGBarrierBatchBegin & BarriersToBegin)
```

AST · строки 821–825

```
823 Объявляет — FRDGPass* Pass = GetEpilogueBarrierPass(Handle);
824 Вызывает Pass->GetEpilogueBarriersToEnd(Allocators.Transition).AddDependency(&BarriersToBegin)
```

<a id="sym-1523977"></a>

## FRDGBuilder::AddToPrologueBarriers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 829 · function

```
void FRDGBuilder::AddToPrologueBarriers(FRDGPassHandle PassHandle,FunctionType Function)
```

AST · строки 829–835

```
831 Объявляет — FRDGPass* Pass = GetPrologueBarrierPass(PassHandle);
832 Объявляет — FRDGBarrierBatchBegin& BarriersToBegin = Pass->GetPrologueBarriersToBegin(Allocators.Transition, TransitionCreateQueue);
833 Вызывает Function(BarriersToBegin)
834 Вызывает Pass->GetPrologueBarriersToEnd(Allocators.Transition).AddDependency(&BarriersToBegin)
```

<a id="sym-1523978"></a>

## FRDGBuilder::AddToEpilogueBarriers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 839 · function

```
void FRDGBuilder::AddToEpilogueBarriers(FRDGPassHandle PassHandle,FunctionType Function)
```

AST · строки 839–845

```
841 Объявляет — FRDGPass* Pass = GetEpilogueBarrierPass(PassHandle);
842 Объявляет — FRDGBarrierBatchBegin& BarriersToBegin = Pass->GetEpilogueBarriersToBeginFor(Allocators.Transition, TransitionCreateQueue, Pass->GetPipeline());
843 Вызывает Function(BarriersToBegin)
844 Вызывает Pass->GetEpilogueBarriersToEnd(Allocators.Transition).AddDependency(&BarriersToBegin)
```

<a id="sym-1523979"></a>

## FRDGBuilder::GetAllocateFences

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 848 · prototype

```
FRHITransientAllocationFences FRDGBuilder::GetAllocateFences(FRDGViewableResource * Resource) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520496)

Комментарий исходника

```
Returns fences representing an allocation event, which can only happen on one pipeline at a time.
```

<a id="sym-1523980"></a>

## FRDGBuilder::GetDeallocateFences

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 851 · prototype

```
FRHITransientAllocationFences FRDGBuilder::GetDeallocateFences(FRDGViewableResource * Resource) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520497)

Комментарий исходника

```
Returns fences representing a deallocation event, which can happen on multiple pipes.
```

<a id="sym-1523981"></a>

## FRDGBuilder::GetPassPipeline

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 853 · function

```
ERHIPipeline FRDGBuilder::GetPassPipeline(FRDGPassHandle PassHandle) const
```

AST · строки 853–856

```
855 Возвращает Passes[PassHandle]->Pipeline
```

<a id="sym-1523982"></a>

## FRDGBuilder::AllocSubresource

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 858 · prototype

```
FRDGSubresourceState * FRDGBuilder::AllocSubresource(const FRDGSubresourceState & Other)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524052)

<a id="sym-1523983"></a>

## FRDGBuilder::AllocSubresource

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 859 · prototype

```
FRDGSubresourceState * FRDGBuilder::AllocSubresource()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524053)

<a id="sym-1523984"></a>

## FRDGBuilder::FAsyncSetupOp::SetupPassResources

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 874 · function

```
FAsyncSetupOp FRDGBuilder::FAsyncSetupOp::SetupPassResources(FRDGPass * Pass)
```

AST · строки 874–879

```
876 Объявляет — FAsyncSetupOp Op(EType::SetupPassResources);
877 Записывает в Op.Pass значение Pass
878 Возвращает Op
```

<a id="sym-1523985"></a>

## FRDGBuilder::FAsyncSetupOp::CullRootBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 881 · function

```
FAsyncSetupOp FRDGBuilder::FAsyncSetupOp::CullRootBuffer(FRDGBuffer * Buffer)
```

AST · строки 881–886

```
883 Объявляет — FAsyncSetupOp Op(EType::CullRootBuffer);
884 Записывает в Op.Buffer значение Buffer
885 Возвращает Op
```

<a id="sym-1523986"></a>

## FRDGBuilder::FAsyncSetupOp::CullRootTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 888 · function

```
FAsyncSetupOp FRDGBuilder::FAsyncSetupOp::CullRootTexture(FRDGTexture * Texture)
```

AST · строки 888–893

```
890 Объявляет — FAsyncSetupOp Op(EType::CullRootTexture);
891 Записывает в Op.Texture значение Texture
892 Возвращает Op
```

<a id="sym-1523987"></a>

## FRDGBuilder::FAsyncSetupOp::ReservedBufferCommit

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 895 · function

```
FAsyncSetupOp FRDGBuilder::FAsyncSetupOp::ReservedBufferCommit(FRDGBuffer * Buffer,uint64 CommitSizeInBytes)
```

AST · строки 895–900

```
897 Объявляет — FAsyncSetupOp Op(EType::ReservedBufferCommit, CommitSizeInBytes);
898 Записывает в Op.Buffer значение Buffer
899 Возвращает Op
```

<a id="sym-1523988"></a>

## FRDGBuilder::FAsyncSetupOp::GetType

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 902 · function

```
EType FRDGBuilder::FAsyncSetupOp::GetType() const
```

AST · строки 902–905

```
904 Возвращает (EType)Type
```

<a id="sym-1523989"></a>

## FRDGBuilder::FAsyncSetupOp::FAsyncSetupOp

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 910 · function

```
FRDGBuilder::FAsyncSetupOp::FAsyncSetupOp(EType InType,uint64 InPayload=0)
```

AST · строки 910–915

```
911 Инициализирует — : Type((uint8)InType) , Payload(InPayload)
914 Вызывает check(InPayload < (1ull << 48ull))
```

<a id="sym-1523990"></a>

## FRDGBuilder::FAsyncSetupQueue::Push

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 927 · function

```
void FRDGBuilder::FAsyncSetupQueue::Push(FAsyncSetupOp Op)
```

AST · строки 927–931

```
929 Объявляет — UE::TScopeLock Lock(Mutex);
930 Вызывает Ops.Emplace(Op)
```

<a id="sym-1523991"></a>

## FRDGBuilder::LaunchAsyncSetupQueueTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 940 · prototype

```
void FRDGBuilder::LaunchAsyncSetupQueueTask()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520402)

<a id="sym-1523992"></a>

## FRDGBuilder::ProcessAsyncSetupQueue

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 941 · prototype

```
void FRDGBuilder::ProcessAsyncSetupQueue()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520404)

<a id="sym-1523993"></a>

## FRDGBuilder::AcquireReservedCommitHandle

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 946 · function

```
FRDGBufferReservedCommitHandle FRDGBuilder::AcquireReservedCommitHandle(FRDGBuffer * Buffer)
```

AST · строки 946–958

```
948 Объявляет — FRDGBufferReservedCommitHandle Handle;
950 Если (Buffer->PendingCommitSize > 0)
952   Записывает в Handle значение FRDGBufferReservedCommitHandle(ReservedBufferCommitSizes.Num())
953   Вызывает ReservedBufferCommitSizes.Emplace(Buffer->PendingCommitSize)
954   Записывает в Buffer->PendingCommitSize значение 0
957 Возвращает Handle
```

<a id="sym-1523994"></a>

## FRDGBuilder::GetReservedCommitSize

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 960 · function

```
uint64 FRDGBuilder::GetReservedCommitSize(FRDGBufferReservedCommitHandle Handle)
```

AST · строки 960–963

```
962 Возвращает Handle.IsValid() ? ReservedBufferCommitSizes[Handle.GetIndex()] : 0
```

<a id="sym-1523995"></a>

## FRDGBuilder::AddCullingDependency

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 972 · prototype

```
bool FRDGBuilder::AddCullingDependency(FRDGProducerStatesByPipeline & LastProducers,const FRDGProducerState & NextState,ERHIPipeline NextPipeline)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520393)

<a id="sym-1523996"></a>

## FRDGBuilder::AddCullRootBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 973 · prototype

```
void FRDGBuilder::AddCullRootBuffer(FRDGBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520395)

<a id="sym-1523997"></a>

## FRDGBuilder::AddCullRootTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 974 · prototype

```
void FRDGBuilder::AddCullRootTexture(FRDGTexture * Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520394)

<a id="sym-1523998"></a>

## FRDGBuilder::AddLastProducersToCullStack

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 975 · prototype

```
void FRDGBuilder::AddLastProducersToCullStack(const FRDGProducerStatesByPipeline & LastProducers)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520396)

<a id="sym-1523999"></a>

## FRDGBuilder::FlushCullStack

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 976 · prototype

```
void FRDGBuilder::FlushCullStack()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520397)

<a id="sym-1524000"></a>

## FRDGBuilder::__anon83098c6d0408::GetTaskPriority

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 989 · function

```
UE::Tasks::ETaskPriority FRDGBuilder::__anon83098c6d0408::GetTaskPriority(UE::Tasks::ETaskPriority TaskPriority) const
```

AST · строки 989–992

```
991 Возвращает (UE::Tasks::ETaskPriority)FMath::Clamp((int32)TaskPriority - TaskPriorityBias, 0, (int32)UE::Tasks::ETaskPriority::Count - 1)
```

