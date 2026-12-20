# Записи 1911001–1912000

[По модулям](README.md) · [Предыдущий том](symbols-1911.md) · [Следующий том](symbols-1913.md)

<a id="sym-1911001"></a>

## DxcResult::SetOutputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 567 · function

```
HRESULT DxcResult::SetOutputs(const llvm::ArrayRef<DxcOutputObject> outputs)
```

AST · строки 567–576

```
568 Цикл — for (unsigned i = 0; i < outputs.size(); i++)
569   Объявляет — const DxcOutputObject &output = outputs.data()[i];
571   Если (output.kind == DXC_OUT_NONE || !output.object)
572     Переходит к следующей итерации — continue;
573   Вызывает IFR(SetOutput(output))
575 Возвращает S_OK
```

<a id="sym-1911002"></a>

## DxcResult::CopyOutputsFromResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 578 · function

```
HRESULT DxcResult::CopyOutputsFromResult(IDxcResult * pResult)
```

AST · строки 578–591

```
579 Если (!pResult)
580   Возвращает E_INVALIDARG
581 Цикл — for (unsigned i = 0; i < kNumDxcOutputTypes; i++)
582   Объявляет — DxcOutputObject &output = m_outputs[i];
583   Объявляет — DXC_OUT_KIND kind = (DXC_OUT_KIND)(i + 1);
584   Если (pResult->HasOutput(kind))
585     Вызывает IFR(pResult->GetOutput(kind, IID_PPV_ARGS(&output.object), &output.name))
587     Записывает в output.kind значение kind
590 Возвращает S_OK
```

<a id="sym-1911003"></a>

## DxcResult::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 594 · function

```
HRESULT DxcResult::Init(HRESULT status,DXC_OUT_KIND resultType,const llvm::ArrayRef<DxcOutputObject> outputs)
```

AST · строки 594–599

```
596 Записывает в m_status значение status
597 Записывает в m_resultType значение resultType
598 Возвращает SetOutputs(outputs)
```

<a id="sym-1911004"></a>

## DxcResult::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 603 · function

```
HRESULT DxcResult::Create(HRESULT status,DXC_OUT_KIND resultType,const DxcOutputObject * pOutputs,unsigned numOutputs,IDxcResult ** ppResult)
```

AST · строки 603–613

```
606 Записывает в *ppResult значение nullptr
607 Объявляет — CComPtr<DxcResult> result = DxcResult::Alloc(DxcGetThreadMallocNoRef());
608 Вызывает IFROOM(result.p)
609 Вызывает IFR(result->Init(status, resultType, llvm::ArrayRef<DxcOutputObject>(pOutputs, numOutputs)))
611 Записывает в *ppResult значение result.Detach()
612 Возвращает S_OK
```

<a id="sym-1911005"></a>

## DxcResult::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 614 · function

```
HRESULT DxcResult::Create(HRESULT status,DXC_OUT_KIND resultType,const llvm::ArrayRef<DxcOutputObject> outputs,IDxcResult ** ppResult)
```

AST · строки 614–618

```
617 Возвращает Create(status, resultType, outputs.data(), outputs.size(), ppResult)
```

<a id="sym-1911006"></a>

## DxcResult::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 620 · function

```
HRESULT DxcResult::Create(HRESULT status,DXC_OUT_KIND resultType,const llvm::ArrayRef<DxcOutputObject> outputs,IDxcOperationResult ** ppResult)
```

AST · строки 620–627

```
623 Объявляет — IDxcResult *pResult;
624 Вызывает IFR(Create(status, resultType, outputs.data(), outputs.size(), &pResult))
625 Записывает в *ppResult значение pResult
626 Возвращает S_OK
```

<a id="sym-1911007"></a>

## dxc::DxcDllSupport::InitializeInternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 29 · function

```
HRESULT dxc::DxcDllSupport::InitializeInternal(LPCSTR dllName,LPCSTR fnName)
```

AST · строки 29–74

```
30 Если (m_dll != nullptr)
31   Возвращает S_OK
33 Ветка препроцессора — #ifdef _WIN32
34   Записывает в m_dll значение LoadLibraryA(dllName)
35   Если (m_dll == nullptr)
36     Возвращает HRESULT_FROM_WIN32(GetLastError())
37   Записывает в m_createFn значение (DxcCreateInstanceProc)GetProcAddress(m_dll, fnName)
39   Если (m_createFn == nullptr)
40     Объявляет — HRESULT hr = HRESULT_FROM_WIN32(GetLastError());
41     Вызывает FreeLibrary(m_dll)
42     Записывает в m_dll значение nullptr
43     Возвращает hr
45   Ветка препроцессора — #else
46     Записывает в m_dll значение ::dlopen(dllName, RTLD_LAZY)
47     Если (m_dll == nullptr)
48       Возвращает E_FAIL
49     Записывает в m_createFn значение (DxcCreateInstanceProc)::dlsym(m_dll, fnName)
51     Если (m_createFn == nullptr)
52       Вызывает ::dlclose(m_dll)
53       Записывает в m_dll значение nullptr
54       Возвращает E_FAIL
59 Записывает в m_createFn2 значение nullptr
60 Объявляет — char fnName2[128];
61 Объявляет — size_t s = strlen(fnName);
62 Если (s < sizeof(fnName2) - 2)
63   Вызывает memcpy(fnName2, fnName, s)
64   Записывает в fnName2[s] значение '2'
65   Записывает в fnName2[s + 1] значение '\0'
66   Ветка препроцессора — #ifdef _WIN32
67     Записывает в m_createFn2 значение (DxcCreateInstance2Proc)GetProcAddress(m_dll, fnName2)
68     Ветка препроцессора — #else
69       Записывает в m_createFn2 значение (DxcCreateInstance2Proc)::dlsym(m_dll, fnName2)
73 Возвращает S_OK
```

<a id="sym-1911008"></a>

## dxc::DxcDllSupport::DxcDllSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 77 · function

```
dxc::DxcDllSupport::DxcDllSupport()
```

AST · строки 77–77

```
77 Инициализирует — : m_dll(nullptr), m_createFn(nullptr), m_createFn2(nullptr)
77 Пустое тело функции.
```

<a id="sym-1911009"></a>

## dxc::DxcDllSupport::DxcDllSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 79 · function

```
dxc::DxcDllSupport::DxcDllSupport(DxcDllSupport && other)
```

AST · строки 79–86

```
80 Записывает в m_dll значение other.m_dll
81 Записывает в other.m_dll значение nullptr
82 Записывает в m_createFn значение other.m_createFn
83 Записывает в other.m_createFn значение nullptr
84 Записывает в m_createFn2 значение other.m_createFn2
85 Записывает в other.m_createFn2 значение nullptr
```

<a id="sym-1911010"></a>

## dxc::DxcDllSupport::~DxcDllSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 88 · function

```
dxc::DxcDllSupport::~DxcDllSupport()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает Cleanup()
```

<a id="sym-1911011"></a>

## dxc::DxcDllSupport::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 90 · function

```
HRESULT dxc::DxcDllSupport::Initialize()
```

AST · строки 90–101

```
93 Ветка препроцессора — #ifdef _WIN32
94   Возвращает InitializeInternal("dxcompiler.dll", "DxcCreateInstance")
95   Ветка препроцессора — #elif __APPLE__
96     Возвращает InitializeInternal("libdxcompiler.dylib", "DxcCreateInstance")
97     Ветка препроцессора — #else
98       Возвращает InitializeInternal("libdxcompiler.so", "DxcCreateInstance")
```

<a id="sym-1911012"></a>

## dxc::DxcDllSupport::InitializeForDll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 103 · function

```
HRESULT dxc::DxcDllSupport::InitializeForDll(LPCSTR dll,LPCSTR entryPoint)
```

Возвращает результат InitializeInternal с аргументами dll, entryPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает InitializeInternal(dll, entryPoint)
```

<a id="sym-1911013"></a>

## dxc::DxcDllSupport::CreateInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 108 · function

```
HRESULT dxc::DxcDllSupport::CreateInstance(REFCLSID clsid,TInterface ** pResult)
```

AST · строки 108–110

```
109 Возвращает CreateInstance(clsid, __uuidof(TInterface), (IUnknown **)pResult)
```

<a id="sym-1911014"></a>

## dxc::DxcDllSupport::CreateInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 112 · function

```
HRESULT dxc::DxcDllSupport::CreateInstance(REFCLSID clsid,REFIID riid,IUnknown ** pResult)
```

AST · строки 112–119

```
113 Если (pResult == nullptr)
114   Возвращает E_POINTER
115 Если (m_dll == nullptr)
116   Возвращает E_FAIL
117 Объявляет — HRESULT hr = m_createFn(clsid, riid, (LPVOID *)pResult);
118 Возвращает hr
```

<a id="sym-1911015"></a>

## dxc::DxcDllSupport::CreateInstance2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 122 · function

```
HRESULT dxc::DxcDllSupport::CreateInstance2(IMalloc * pMalloc,REFCLSID clsid,TInterface ** pResult)
```

AST · строки 122–126

```
124 Возвращает CreateInstance2(pMalloc, clsid, __uuidof(TInterface), (IUnknown **)pResult)
```

<a id="sym-1911016"></a>

## dxc::DxcDllSupport::CreateInstance2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 128 · function

```
HRESULT dxc::DxcDllSupport::CreateInstance2(IMalloc * pMalloc,REFCLSID clsid,REFIID riid,IUnknown ** pResult)
```

AST · строки 128–138

```
130 Если (pResult == nullptr)
131   Возвращает E_POINTER
132 Если (m_dll == nullptr)
133   Возвращает E_FAIL
134 Если (m_createFn2 == nullptr)
135   Возвращает E_FAIL
136 Объявляет — HRESULT hr = m_createFn2(pMalloc, clsid, riid, (LPVOID *)pResult);
137 Возвращает hr
```

<a id="sym-1911017"></a>

## dxc::DxcDllSupport::HasCreateWithMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 140 · function

```
bool dxc::DxcDllSupport::HasCreateWithMalloc() const
```

Результат определяет оператор != для левого операнда m_createFn2 и правого операнда nullptr.

AST · строки 140–140

```
140 Возвращает m_createFn2 != nullptr
```

<a id="sym-1911018"></a>

## dxc::DxcDllSupport::IsEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 142 · function

```
bool dxc::DxcDllSupport::IsEnabled() const
```

Результат определяет оператор != для левого операнда m_dll и правого операнда nullptr.

AST · строки 142–142

```
142 Возвращает m_dll != nullptr
```

<a id="sym-1911019"></a>

## dxc::DxcDllSupport::Cleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 144 · function

```
void dxc::DxcDllSupport::Cleanup()
```

AST · строки 144–155

```
145 Если (m_dll != nullptr)
146   Записывает в m_createFn значение nullptr
147   Записывает в m_createFn2 значение nullptr
148   Ветка препроцессора — #ifdef _WIN32
149     Вызывает FreeLibrary(m_dll)
150     Ветка препроцессора — #else
151       Вызывает ::dlclose(m_dll)
153   Записывает в m_dll значение nullptr
```

<a id="sym-1911020"></a>

## dxc::DxcDllSupport::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 157 · function

```
HMODULE dxc::DxcDllSupport::Detach()
```

AST · строки 157–161

```
158 Объявляет — HMODULE hModule = m_dll;
159 Записывает в m_dll значение nullptr
160 Возвращает hModule
```

<a id="sym-1911021"></a>

## dxc::GetDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 164 · function

```
DxcDefine dxc::GetDefine(LPCWSTR name,LPCWSTR value)
```

AST · строки 164–169

```
165 Объявляет — DxcDefine result;
166 Записывает в result.Name значение name
167 Записывает в result.Value значение value
168 Возвращает result
```

<a id="sym-1911022"></a>

## dxc::IFT_Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 172 · prototype

```
void dxc::IFT_Data(HRESULT hr,LPCWSTR data)
```

Комментарий исходника

```
Checks an HRESULT and formats an error message with the appended data.
```

<a id="sym-1911023"></a>

## dxc::EnsureEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 174 · prototype

```
void dxc::EnsureEnabled(DxcDllSupport & dxcSupport)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911024"></a>

## dxc::ReadFileIntoBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 175 · prototype

```
void dxc::ReadFileIntoBlob(DxcDllSupport & dxcSupport,LPCWSTR pFileName,IDxcBlobEncoding ** ppBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911025"></a>

## dxc::WriteBlobToConsole

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 177 · prototype

```
void dxc::WriteBlobToConsole(IDxcBlob * pBlob,DWORD streamType=STD_OUTPUT_HANDLE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911026"></a>

## dxc::WriteBlobToFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 178 · prototype

```
void dxc::WriteBlobToFile(IDxcBlob * pBlob,LPCWSTR pFileName,UINT32 textCodePage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911027"></a>

## dxc::WriteBlobToHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 179 · prototype

```
void dxc::WriteBlobToHandle(IDxcBlob * pBlob,HANDLE hFile,LPCWSTR pFileName,UINT32 textCodePage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911028"></a>

## dxc::WriteUtf8ToConsole

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 181 · prototype

```
void dxc::WriteUtf8ToConsole(const char * pText,int charCount,DWORD streamType=STD_OUTPUT_HANDLE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911029"></a>

## dxc::WriteUtf8ToConsoleSizeT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 183 · prototype

```
void dxc::WriteUtf8ToConsoleSizeT(const char * pText,size_t charCount,DWORD streamType=STD_OUTPUT_HANDLE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911030"></a>

## dxc::WriteOperationErrorsToConsole

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 185 · prototype

```
void dxc::WriteOperationErrorsToConsole(IDxcOperationResult * pResult,bool outputWarnings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911031"></a>

## dxc::WriteOperationResultToConsole

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.use.h, строка 187 · prototype

```
void dxc::WriteOperationResultToConsole(IDxcOperationResult * pRewriteResult,bool outputWarnings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911032"></a>

## dxcutil::DxcArgsFileSystem::~DxcArgsFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 35 · function

```
dxcutil::DxcArgsFileSystem::~DxcArgsFileSystem()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1911033"></a>

## dxcutil::DxcArgsFileSystem::SetupForCompilerInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 36 · prototype

```
void dxcutil::DxcArgsFileSystem::SetupForCompilerInstance(clang::CompilerInstance & compiler)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911034"></a>

## dxcutil::DxcArgsFileSystem::GetStdOutputHandleStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 37 · prototype

```
void dxcutil::DxcArgsFileSystem::GetStdOutputHandleStream(IStream ** ppResultStream)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911035"></a>

## dxcutil::DxcArgsFileSystem::GetStdErrorHandleStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 38 · prototype

```
void dxcutil::DxcArgsFileSystem::GetStdErrorHandleStream(IStream ** ppResultStream)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911036"></a>

## dxcutil::DxcArgsFileSystem::WriteStdErrToStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 39 · prototype

```
void dxcutil::DxcArgsFileSystem::WriteStdErrToStream(llvm::raw_string_ostream & s)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911037"></a>

## dxcutil::DxcArgsFileSystem::WriteStdOutToStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 40 · prototype

```
void dxcutil::DxcArgsFileSystem::WriteStdOutToStream(llvm::raw_string_ostream & s)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911038"></a>

## dxcutil::DxcArgsFileSystem::EnableDisplayIncludeProcess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 41 · prototype

```
void dxcutil::DxcArgsFileSystem::EnableDisplayIncludeProcess()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911039"></a>

## dxcutil::DxcArgsFileSystem::CreateStdStreams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 42 · prototype

```
HRESULT dxcutil::DxcArgsFileSystem::CreateStdStreams(IMalloc * pMalloc)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911040"></a>

## dxcutil::DxcArgsFileSystem::RegisterOutputStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 43 · prototype

```
HRESULT dxcutil::DxcArgsFileSystem::RegisterOutputStream(LPCWSTR pName,IStream * pStream)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911041"></a>

## dxcutil::DxcArgsFileSystem::UnRegisterOutputStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 44 · prototype

```
HRESULT dxcutil::DxcArgsFileSystem::UnRegisterOutputStream()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911042"></a>

## dxcutil::CreateDxcArgsFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 47 · prototype

```
DxcArgsFileSystem * dxcutil::CreateDxcArgsFileSystem(IDxcBlobUtf8 * pSource,LPCWSTR pSourceName,IDxcIncludeHandler * pIncludeHandler,UINT32 defaultCodePage=CP_ACP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911043"></a>

## dxcutil::MakeAbsoluteOrCurDirRelativeW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcfilesystem.h, строка 52 · prototype

```
void dxcutil::MakeAbsoluteOrCurDirRelativeW(LPCWSTR & Path,std::wstring & PathStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911044"></a>

## hlsl::Exception::Exception

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/exception.h, строка 29 · function

```
hlsl::Exception::Exception(HRESULT errCode)
```

AST · строки 29–29

```
29 Инициализирует — : hr(errCode)
29 Пустое тело функции.
```

<a id="sym-1911045"></a>

## hlsl::Exception::Exception

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/exception.h, строка 30 · function

```
hlsl::Exception::Exception(HRESULT errCode,const std::string & errMsg)
```

AST · строки 30–31

```
31 Инициализирует — : hr(errCode), msg(errMsg)
31 Пустое тело функции.
```

<a id="sym-1911046"></a>

## hlsl::Exception::what

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/exception.h, строка 35 · function

```
const char * hlsl::Exception::what() const
```

Возвращает результат msg.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает msg.c_str()
```

<a id="sym-1911047"></a>

## CComInterfaceArray::CComInterfaceArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 25 · function

```
CComInterfaceArray::CComInterfaceArray()
```

AST · строки 25–25

```
25 Инициализирует — : m_pData(nullptr), m_length(0)
25 Пустое тело функции.
```

<a id="sym-1911048"></a>

## CComInterfaceArray::~CComInterfaceArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 26 · function

```
CComInterfaceArray::~CComInterfaceArray()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает clear()
```

<a id="sym-1911049"></a>

## CComInterfaceArray::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 27 · function

```
bool CComInterfaceArray::empty() const
```

Результат определяет оператор == для левого операнда m_length и правого операнда 0.

AST · строки 27–27

```
27 Возвращает m_length == 0
```

<a id="sym-1911050"></a>

## CComInterfaceArray::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 28 · function

```
unsigned CComInterfaceArray::size() const
```

AST · строки 28–28

```
28 Возвращает m_length
```

<a id="sym-1911051"></a>

## CComInterfaceArray::data_ref

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 29 · function

```
TIface *** CComInterfaceArray::data_ref()
```

Применяет унарный оператор & к m_pData и возвращает результат.

AST · строки 29–29

```
29 Возвращает &m_pData
```

<a id="sym-1911052"></a>

## CComInterfaceArray::size_ref

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 30 · function

```
unsigned * CComInterfaceArray::size_ref()
```

Применяет унарный оператор & к m_length и возвращает результат.

AST · строки 30–30

```
30 Возвращает &m_length
```

<a id="sym-1911053"></a>

## CComInterfaceArray::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 31 · function

```
TIface ** CComInterfaceArray::begin()
```

AST · строки 31–31

```
31 Возвращает m_pData
```

<a id="sym-1911054"></a>

## CComInterfaceArray::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 32 · function

```
TIface ** CComInterfaceArray::end()
```

AST · строки 32–32

```
32 Возвращает m_pData + m_length
```

<a id="sym-1911055"></a>

## CComInterfaceArray::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 33 · function

```
void CComInterfaceArray::clear()
```

AST · строки 33–47

```
34 Если (m_length)
35   Цикл — for (unsigned i = 0; i < m_length; ++i)
36     Если (m_pData[i] != nullptr)
37       Вызывает m_pData[i]->Release()
38       Записывает в m_pData[i] значение nullptr
41   Записывает в m_length значение 0
43 Если (m_pData)
44   Вызывает CoTaskMemFree(m_pData)
45   Записывает в m_pData значение nullptr
```

<a id="sym-1911056"></a>

## CComInterfaceArray::alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 48 · function

```
HRESULT CComInterfaceArray::alloc(unsigned count)
```

AST · строки 48–56

```
49 Вызывает clear()
50 Записывает в m_pData значение (TIface **)CoTaskMemAlloc(sizeof(TIface *) * count)
51 Если (m_pData == nullptr)
52   Возвращает E_OUTOFMEMORY
53 Записывает в m_length значение count
54 Вызывает ZeroMemory(m_pData, sizeof(TIface *) * count)
55 Возвращает S_OK
```

<a id="sym-1911057"></a>

## CComInterfaceArray::get_address_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 57 · function

```
TIface ** CComInterfaceArray::get_address_of(unsigned index)
```

AST · строки 57–57

```
57 Возвращает &(m_pData[index])
```

<a id="sym-1911058"></a>

## CComInterfaceArray::release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 58 · function

```
TIface ** CComInterfaceArray::release()
```

AST · строки 58–63

```
59 Объявляет — TIface **result = m_pData;
60 Записывает в m_pData значение nullptr
61 Записывает в m_length значение 0
62 Возвращает result
```

<a id="sym-1911059"></a>

## CComInterfaceArray::release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 64 · function

```
void CComInterfaceArray::release(TIface *** pValues,unsigned * length)
```

AST · строки 64–69

```
65 Записывает в *pValues значение m_pData
66 Записывает в m_pData значение nullptr
67 Записывает в *length значение m_length
68 Записывает в m_length значение 0
```

<a id="sym-1911060"></a>

## DxcCallDestructor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 72 · function

```
void DxcCallDestructor(T * obj)
```

AST с фрагментами · строки 72–72

```
72 Вызывает obj->T::~T()
```

<a id="sym-1911061"></a>

## CreateOnMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 92 · function

```
T * CreateOnMalloc(IMalloc * pMalloc,Args &&...args)
```

AST · строки 92–102

```
93 Объявляет — void *P = pMalloc->Alloc(sizeof(T));
94 Защищённый блок — try
95   Если (P)
96     Операция — new (P) T(pMalloc, std::forward<Args>(args)...)
97   Обработчик исключения — catch (...)
98     Вызывает pMalloc->Free(P)
99     Выбрасывает исключение — throw;
101 Возвращает (T *)P
```

<a id="sym-1911062"></a>

## DoBasicQueryInterface_recurse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 152 · function

```
HRESULT DoBasicQueryInterface_recurse(TObject * self,REFIID iid,void ** ppvObject)
```

AST · строки 152–155

```
154 Возвращает E_NOINTERFACE
```

<a id="sym-1911063"></a>

## DoBasicQueryInterface_recurse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 157 · function

```
HRESULT DoBasicQueryInterface_recurse(TObject * self,REFIID iid,void ** ppvObject)
```

AST · строки 157–167

```
159 Если (ppvObject == nullptr)
160   Возвращает E_POINTER
161 Если (IsEqualIID(iid, __uuidof(TInterface)))
162   Записывает в *(TInterface **)ppvObject значение self
163   Вызывает self->AddRef()
164   Возвращает S_OK
166 Возвращает DoBasicQueryInterface_recurse<TObject, Ts...>(self, iid, ppvObject)
```

<a id="sym-1911064"></a>

## DoBasicQueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 169 · function

```
HRESULT DoBasicQueryInterface(TObject * self,REFIID iid,void ** ppvObject)
```

AST · строки 169–182

```
170 Если (ppvObject == nullptr)
171   Возвращает E_POINTER
174 Если (IsEqualIID(iid, __uuidof(IUnknown)) || IsEqualIID(iid, __uuidof(INoMarshal)))
176   Записывает в *ppvObject значение reinterpret_cast<IUnknown *>(self)
177   Вызывает reinterpret_cast<IUnknown *>(self)->AddRef()
178   Возвращает S_OK
181 Возвращает DoBasicQueryInterface_recurse<TObject, Ts...>(self, iid, ppvObject)
```

<a id="sym-1911065"></a>

## AssignToOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 184 · function

```
HRESULT AssignToOut(T value,T * pResult)
```

AST · строки 184–189

```
185 Если (pResult == nullptr)
186   Возвращает E_POINTER
187 Записывает в *pResult значение value
188 Возвращает S_OK
```

<a id="sym-1911066"></a>

## AssignToOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 190 · function

```
HRESULT AssignToOut(nullptr_t value,T * pResult)
```

AST · строки 190–195

```
191 Если (pResult == nullptr)
192   Возвращает E_POINTER
193 Записывает в *pResult значение value
194 Возвращает S_OK
```

<a id="sym-1911067"></a>

## ZeroMemoryToOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 196 · function

```
HRESULT ZeroMemoryToOut(T * pResult)
```

AST · строки 196–201

```
197 Если (pResult == nullptr)
198   Возвращает E_POINTER
199 Вызывает ZeroMemory(pResult, sizeof(*pResult))
200 Возвращает S_OK
```

<a id="sym-1911068"></a>

## AssignToOutOpt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 203 · function

```
void AssignToOutOpt(T value,T * pResult)
```

AST · строки 203–206

```
204 Если (pResult != nullptr)
205   Записывает в *pResult значение value
```

<a id="sym-1911069"></a>

## AssignToOutOpt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/microcom.h, строка 207 · function

```
void AssignToOutOpt(nullptr_t value,T * pResult)
```

AST · строки 207–210

```
208 Если (pResult != nullptr)
209   Записывает в *pResult значение value
```

<a id="sym-1911070"></a>

## IFE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 30 · function

```
HRESULT IFE(HRESULT hr)
```

AST · строки 30–35

```
31 Если (FAILED(hr))
32   Выбрасывает исключение — throw std::runtime_error("COM call failed");
34 Возвращает hr
```

<a id="sym-1911071"></a>

## GetFirstChildFromCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 37 · function

```
HRESULT GetFirstChildFromCursor(IDxcCursor * cursor,IDxcCursor ** pResult)
```

AST · строки 37–51

```
39 Объявляет — HRESULT hr;
40 Объявляет — IDxcCursor **children = nullptr;
41 Объявляет — unsigned childrenCount;
42 Записывает в hr значение cursor->GetChildren(0, 1, &childrenCount, &children)
43 Если (SUCCEEDED(hr) && childrenCount == 1)
44   Записывает в *pResult значение children[0]
45 Иначе
46   Записывает в *pResult значение nullptr
47   Записывает в hr значение E_FAIL
49 Вызывает CoTaskMemFree(children)
50 Возвращает hr
```

<a id="sym-1911072"></a>

## TrivialDxcUnsavedFile::DXC_MICROCOM_REF_FIELD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 55 · prototype

```
TrivialDxcUnsavedFile::DXC_MICROCOM_REF_FIELD(m_dwRef)
```

[Одноимённые определения макроса](macros.md#macro-472)

<a id="sym-1911073"></a>

## TrivialDxcUnsavedFile::TrivialDxcUnsavedFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 62 · function

```
m_dwRef TrivialDxcUnsavedFile::TrivialDxcUnsavedFile(LPCSTR fileName,LPCSTR contents)
```

AST · строки 62–65

```
63 Инициализирует — : m_dwRef(0), m_fileName(fileName), m_contents(contents)
64 Записывает в m_length значение (unsigned)strlen(m_contents)
```

<a id="sym-1911074"></a>

## TrivialDxcUnsavedFile::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 67 · function

```
HRESULT TrivialDxcUnsavedFile::Create(LPCSTR fileName,LPCSTR contents,IDxcUnsavedFile ** pResult)
```

AST · строки 67–72

```
69 Объявляет — CComPtr<TrivialDxcUnsavedFile> pNewValue = new TrivialDxcUnsavedFile(fileName, contents);
71 Возвращает pNewValue.QueryInterface(pResult)
```

<a id="sym-1911075"></a>

## TrivialDxcUnsavedFile::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 74 · function

```
HRESULT STDMETHODCALLTYPE TrivialDxcUnsavedFile::QueryInterface(REFIID iid,void ** ppvObject)
```

AST · строки 74–87

```
76 Если (ppvObject == nullptr)
77   Возвращает E_POINTER
78 Если (IsEqualIID(iid, __uuidof(IUnknown)) || IsEqualIID(iid, __uuidof(INoMarshal)) || IsEqualIID(iid, __uuidof(IDxcUnsavedFile)))
81   Записывает в *ppvObject значение reinterpret_cast<IDxcUnsavedFile *>(this)
82   Вызывает reinterpret_cast<IDxcUnsavedFile *>(this)->AddRef()
83   Возвращает S_OK
86 Возвращает E_NOINTERFACE
```

<a id="sym-1911076"></a>

## TrivialDxcUnsavedFile::GetFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 88 · function

```
HRESULT STDMETHODCALLTYPE TrivialDxcUnsavedFile::GetFileName(LPSTR * pFileName)
```

AST · строки 88–92

```
89 Записывает в *pFileName значение (LPSTR)CoTaskMemAlloc(1 + strlen(m_fileName))
90 Вызывает strcpy(*pFileName, m_fileName)
91 Возвращает S_OK
```

<a id="sym-1911077"></a>

## TrivialDxcUnsavedFile::GetContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 93 · function

```
HRESULT STDMETHODCALLTYPE TrivialDxcUnsavedFile::GetContents(LPSTR * pContents)
```

AST · строки 93–97

```
94 Записывает в *pContents значение (LPSTR)CoTaskMemAlloc(m_length + 1)
95 Вызывает memcpy(*pContents, m_contents, m_length + 1)
96 Возвращает S_OK
```

<a id="sym-1911078"></a>

## TrivialDxcUnsavedFile::GetLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 98 · function

```
HRESULT STDMETHODCALLTYPE TrivialDxcUnsavedFile::GetLength(unsigned * pLength)
```

AST · строки 98–101

```
99 Записывает в *pLength значение m_length
100 Возвращает S_OK
```

<a id="sym-1911079"></a>

## HlslIntellisenseSupport::HlslIntellisenseSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 106 · function

```
HlslIntellisenseSupport::HlslIntellisenseSupport()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1911080"></a>

## HlslIntellisenseSupport::HlslIntellisenseSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 107 · function

```
HlslIntellisenseSupport::HlslIntellisenseSupport(HlslIntellisenseSupport && other)
```

AST · строки 107–108

```
108 Инициализирует — : dxc::DxcDllSupport(std::move(other))
108 Пустое тело функции.
```

<a id="sym-1911081"></a>

## HlslIntellisenseSupport::CreateIntellisense

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 110 · function

```
HRESULT HlslIntellisenseSupport::CreateIntellisense(IDxcIntelliSense ** pResult)
```

Возвращает результат CreateInstance с аргументами CLSID_DxcIntelliSense, pResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–112

```
111 Возвращает CreateInstance(CLSID_DxcIntelliSense, pResult)
```

<a id="sym-1911082"></a>

## CompilationResult::CompilationResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 139 · prototype

```
CompilationResult::CompilationResult(const CompilationResult &)
```

Комментарий исходника

```
Hide the copy constructor.
```

<a id="sym-1911083"></a>

## CompilationResult::CompilationResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 142 · function

```
CompilationResult::CompilationResult(std::shared_ptr<HlslIntellisenseSupport> support,IDxcIntelliSense * isense,IDxcIndex * index,IDxcTranslationUnit * tu)
```

AST · строки 142–178

```
145 Инициализирует — : IsenseSupport(support), Intellisense(isense), Index(index), NumErrorDiagnostics(0), TU(tu)
147 Если (tu)
148   Вызывает IFE(tu->GetNumDiagnostics(&NumDiagnostics))
149 Иначе
150   Записывает в NumDiagnostics значение 0
153 Объявляет — DxcDiagnosticDisplayOptions diagnosticOptions;
154 Вызывает IFE(isense->GetDefaultDiagnosticDisplayOptions(&diagnosticOptions))
155 Цикл — for (unsigned i = 0; i < NumDiagnostics; i++)
156   Объявляет — CComPtr<IDxcDiagnostic> diagnostic;
157   Вызывает IFE(tu->GetDiagnostic(i, &diagnostic))
159   Объявляет — LPSTR format;
160   Вызывает IFE(diagnostic->FormatDiagnostic(diagnosticOptions, &format))
161   Вызывает DiagnosticMessages.push_back(std::string(format))
162   Вызывает CoTaskMemFree(format)
164   Объявляет — DxcDiagnosticSeverity severity;
165   Вызывает IFE(diagnostic->GetSeverity(&severity))
166   Вызывает DiagnosticSeverities.push_back(severity)
167   Если (IsErrorSeverity(severity))
168     Операция — NumErrorDiagnostics++
172 Вызывает assert(NumErrorDiagnostics <= NumDiagnostics && "else counting code in loop is incorrect")
174 Вызывает assert(DiagnosticMessages.size() == NumDiagnostics && "else some diagnostics have no message")
176 Вызывает assert(DiagnosticSeverities.size() == NumDiagnostics && "else some diagnostics have no severity")
```

<a id="sym-1911084"></a>

## CompilationResult::CompilationResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 180 · function

```
CompilationResult::CompilationResult(CompilationResult && other)
```

AST · строки 180–193

```
181 Инициализирует — : IsenseSupport(std::move(other.IsenseSupport))
183 Записывает в Intellisense значение other.Intellisense
184 Записывает в other.Intellisense значение nullptr
185 Записывает в Index значение other.Index
186 Записывает в other.Index значение nullptr
187 Записывает в TU значение other.TU
188 Записывает в other.TU значение nullptr
189 Записывает в NumDiagnostics значение other.NumDiagnostics
190 Записывает в NumErrorDiagnostics значение other.NumErrorDiagnostics
191 Записывает в DiagnosticMessages значение std::move(other.DiagnosticMessages)
192 Записывает в DiagnosticSeverities значение std::move(other.DiagnosticSeverities)
```

<a id="sym-1911085"></a>

## CompilationResult::~CompilationResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 195 · function

```
CompilationResult::~CompilationResult()
```

Передаёт управление Dispose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–195

```
195 Вызывает Dispose()
```

<a id="sym-1911086"></a>

## CompilationResult::getDefaultFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 200 · function

```
const char * CompilationResult::getDefaultFileName()
```

AST · строки 200–200

```
200 Возвращает "filename.hlsl"
```

<a id="sym-1911087"></a>

## CompilationResult::GetHlslSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 204 · function

```
std::shared_ptr<HlslIntellisenseSupport> CompilationResult::GetHlslSupport()
```

AST · строки 204–212

```
205 Если (DefaultHlslSupport.get() != nullptr)
206   Возвращает DefaultHlslSupport
208 Объявляет — std::shared_ptr<HlslIntellisenseSupport> result = std::make_shared<HlslIntellisenseSupport>();
210 Вызывает IFE(result->Initialize())
211 Возвращает result
```

<a id="sym-1911088"></a>

## CompilationResult::CreateForProgramAndArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 215 · function

```
CompilationResult CompilationResult::CreateForProgramAndArgs(const char * text,size_t textLen,const char * commandLineArgs[],unsigned commandLineArgsCount,DxcTranslationUnitFlags * options=nullptr)
```

AST · строки 215–245

```
219 Объявляет — std::shared_ptr<HlslIntellisenseSupport> support(GetHlslSupport());
221 Объявляет — CComPtr<IDxcIntelliSense> isense;
222 Вызывает IFE(support->CreateIntellisense(&isense))
223 Объявляет — CComPtr<IDxcIndex> tuIndex;
224 Объявляет — CComPtr<IDxcTranslationUnit> tu;
225 Объявляет — const char *fileName = getDefaultFileName();
226 Если (textLen == 0)
227   Записывает в textLen значение strlen(text)
229 Вызывает IFE(isense->CreateIndex(&tuIndex))
231 Объявляет — CComPtr<IDxcUnsavedFile> unsavedFile;
232 Вызывает IFE(TrivialDxcUnsavedFile::Create(fileName, text, &unsavedFile))
234 Объявляет — DxcTranslationUnitFlags localOptions;
235 Если (options == nullptr)
236   Вызывает IFE(isense->GetDefaultEditingTUOptions(&localOptions))
237 Иначе
238   Записывает в localOptions значение *options
240 Вызывает IFE(tuIndex->ParseTranslationUnit(fileName, commandLineArgs, commandLineArgsCount, &(unsavedFile.p), 1, localOptions, &tu))
244 Возвращает CompilationResult(support, isense.p, tuIndex.p, tu.p)
```

<a id="sym-1911089"></a>

## CompilationResult::CreateForProgram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 248 · function

```
CompilationResult CompilationResult::CreateForProgram(const char * text,size_t textLen,DxcTranslationUnitFlags * options=nullptr)
```

AST · строки 248–254

```
250 Объявляет — const char *commandLineArgs[] = {"-c", "-ferror-limit=200"};
251 Объявляет — unsigned commandLineArgsCount = _countof(commandLineArgs);
252 Возвращает CreateForProgramAndArgs(text, textLen, commandLineArgs, commandLineArgsCount, options)
```

<a id="sym-1911090"></a>

## CompilationResult::CreateForCommandLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 256 · function

```
CompilationResult CompilationResult::CreateForCommandLine(char * arguments,const char * fileName)
```

AST · строки 256–260

```
258 Объявляет — std::shared_ptr<HlslIntellisenseSupport> support(GetHlslSupport());
259 Возвращает CreateForCommandLine(arguments, fileName, support)
```

<a id="sym-1911091"></a>

## CompilationResult::CreateForCommandLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 263 · function

```
CompilationResult CompilationResult::CreateForCommandLine(char * arguments,const char * fileName,std::shared_ptr<HlslIntellisenseSupport> support)
```

AST · строки 263–308

```
265 Объявляет — CComPtr<IDxcIntelliSense> isense;
266 Вызывает IFE(support->CreateIntellisense(&isense))
267 Объявляет — CComPtr<IDxcIndex> tuIndex;
268 Объявляет — CComPtr<IDxcTranslationUnit> tu;
269 Объявляет — const char *commandLineArgs[32];
270 Объявляет — unsigned commandLineArgsCount = 0;
271 Объявляет — char *nextArg = arguments;
274 Записывает в commandLineArgs[commandLineArgsCount++] значение "-ferror-limit=2000"
278 Записывает в commandLineArgs[commandLineArgsCount++] значение "-fspell-checking"
282 Записывает в commandLineArgs[commandLineArgsCount++] значение "-fno-color-diagnostics"
284 Вызывает IFE(isense->CreateIndex(&tuIndex))
287 Если (nextArg)
289   Цикл с условием — while (*nextArg == ' ')
290     Операция — nextArg++
291   Записывает в commandLineArgs[commandLineArgsCount++] значение nextArg
292   Цикл с условием — while ((*nextArg != '\0'))
293     Если (*nextArg == ' ')
294       Записывает в *nextArg значение 0
295       Записывает в commandLineArgs[commandLineArgsCount++] значение nextArg + 1
297     Операция — nextArg++
301 Объявляет — DxcTranslationUnitFlags options;
302 Вызывает IFE(isense->GetDefaultEditingTUOptions(&options))
303 Вызывает IFE(tuIndex->ParseTranslationUnit(fileName, commandLineArgs, commandLineArgsCount, nullptr, 0, options, &tu))
307 Возвращает CompilationResult(support, isense.p, tuIndex.p, tu.p)
```

<a id="sym-1911092"></a>

## CompilationResult::IsTUAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 310 · function

```
bool CompilationResult::IsTUAvailable() const
```

Результат определяет оператор != для левого операнда TU и правого операнда nullptr.

AST · строки 310–310

```
310 Возвращает TU != nullptr
```

<a id="sym-1911093"></a>

## CompilationResult::ParseSucceeded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 311 · function

```
bool CompilationResult::ParseSucceeded() const
```

AST · строки 311–313

```
312 Возвращает TU != nullptr && NumErrorDiagnostics == 0
```

<a id="sym-1911094"></a>

## CompilationResult::IsErrorSeverity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 315 · function

```
bool CompilationResult::IsErrorSeverity(DxcDiagnosticSeverity severity)
```

AST · строки 315–317

```
316 Возвращает (severity == DxcDiagnostic_Error || severity == DxcDiagnostic_Fatal)
```

<a id="sym-1911095"></a>

## CompilationResult::GetTextForErrors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 320 · function

```
std::string CompilationResult::GetTextForErrors() const
```

AST · строки 320–334

```
321 Вызывает assert(DiagnosticMessages.size() == NumDiagnostics && "otherwise some diagnostics have no message")
323 Вызывает assert(DiagnosticSeverities.size() == NumDiagnostics && "otherwise some diagnostics have no severity")
326 Объявляет — std::stringstream ostr;
327 Цикл — for (size_t i = 0; i < DiagnosticMessages.size(); i++)
328   Если (IsErrorSeverity(DiagnosticSeverities[i]))
329     Операция — ostr << DiagnosticMessages[i] << '\n'
333 Возвращает ostr.str()
```

<a id="sym-1911096"></a>

## CompilationResult::Dispose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 337 · function

```
void CompilationResult::Dispose()
```

AST · строки 337–342

```
338 Записывает в TU значение nullptr
339 Записывает в Index значение nullptr
340 Записывает в Intellisense значение nullptr
341 Записывает в IsenseSupport значение nullptr
```

<a id="sym-1911097"></a>

## CompilationResult::CursorStringData::CursorStringData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 349 · function

```
CompilationResult::CursorStringData::CursorStringData(std::stringstream & the_ostr)
```

AST · строки 349–349

```
349 Инициализирует — : ostr(the_ostr)
349 Пустое тело функции.
```

<a id="sym-1911098"></a>

## CompilationResult::AppendCursorStringCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 353 · function

```
CXChildVisitResult CompilationResult::AppendCursorStringCallback(CXCursor cursor,CXCursor parent,CXClientData client_data)
```

AST · строки 353–365

```
355 Объявляет — CursorStringData *d = (CursorStringData *)client_data;
356 Объявляет — auto cursorsStart = std::begin(d->cursors);
357 Объявляет — auto cursorsEnd = std::end(d->cursors);
358 Объявляет — auto parentLocation = std::find(cursorsStart, cursorsEnd, parent);
359 Вызывает assert(parentLocation != cursorsEnd && "otherwise the parent was not visited previously")
361 Вызывает AppendCursorString(cursor, parentLocation - cursorsStart, d->ostr)
362 Вызывает d->cursors.resize(1 + (parentLocation - cursorsStart))
363 Вызывает d->cursors.push_back(cursor)
364 Возвращает CXChildVisit_Recurse
```

<a id="sym-1911099"></a>

## CompilationResult::AppendCursorString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 367 · function

```
void CompilationResult::AppendCursorString(IDxcCursor * cursor,size_t indent,std::stringstream & ostr)
```

AST с фрагментами · строки 367–838

```
369 Если (indent > 0)
370   Объявляет — std::streamsize prior = ostr.width();
371   Вызывает ostr.width(indent)
372   Операция — ostr << ' '
373   Вызывает ostr.width(prior)
376 Объявляет — CComPtr<IDxcType> type;
377 Объявляет — DxcCursorKind kind;
378 Вызывает cursor->GetKind(&kind)
379 Вызывает cursor->GetCursorType(&type)
380 Выбор ветви — switch (kind)
381   Ветка DxcCursor_UnexposedDecl
382     Операция — ostr << "UnexposedDecl"
383     Выходит из ближайшего цикла или switch — break;
384   Ветка DxcCursor_StructDecl
385     Операция — ostr << "StructDecl"
386     Выходит из ближайшего цикла или switch — break;
387   Ветка DxcCursor_UnionDecl
388     Операция — ostr << "UnionDecl"
389     Выходит из ближайшего цикла или switch — break;
390   Ветка DxcCursor_ClassDecl
391     Операция — ostr << "ClassDecl"
392     Выходит из ближайшего цикла или switch — break;
393   Ветка DxcCursor_EnumDecl
394     Операция — ostr << "EnumDecl"
395     Выходит из ближайшего цикла или switch — break;
396   Ветка DxcCursor_FieldDecl
397     Операция — ostr << "FieldDecl"
398     Выходит из ближайшего цикла или switch — break;
399   Ветка DxcCursor_EnumConstantDecl
400     Операция — ostr << "EnumConstantDecl"
401     Выходит из ближайшего цикла или switch — break;
402   Ветка DxcCursor_FunctionDecl
403     Операция — ostr << "FunctionDecl"
404     Выходит из ближайшего цикла или switch — break;
405   Ветка DxcCursor_VarDecl
406     Операция — ostr << "VarDecl"
407     Выходит из ближайшего цикла или switch — break;
408   Ветка DxcCursor_ParmDecl
409     Операция — ostr << "ParmDecl"
410     Выходит из ближайшего цикла или switch — break;
411   Ветка DxcCursor_ObjCInterfaceDecl
412     Операция — ostr << "ObjCInterfaceDecl"
413     Выходит из ближайшего цикла или switch — break;
414   Ветка DxcCursor_ObjCCategoryDecl
415     Операция — ostr << "ObjCCategoryDecl"
416     Выходит из ближайшего цикла или switch — break;
417   Ветка DxcCursor_ObjCProtocolDecl
418     Операция — ostr << "ObjCProtocolDecl"
419     Выходит из ближайшего цикла или switch — break;
420   Ветка DxcCursor_ObjCPropertyDecl
421     Операция — ostr << "ObjCPropertyDecl"
422     Выходит из ближайшего цикла или switch — break;
423   Ветка DxcCursor_ObjCIvarDecl
424     Операция — ostr << "ObjCIvarDecl"
425     Выходит из ближайшего цикла или switch — break;
426   Ветка DxcCursor_ObjCInstanceMethodDecl
427     Операция — ostr << "ObjCInstanceMethodDecl"
428     Выходит из ближайшего цикла или switch — break;
429   Ветка DxcCursor_ObjCClassMethodDecl
430     Операция — ostr << "ObjCClassMethodDecl"
431     Выходит из ближайшего цикла или switch — break;
432   Ветка DxcCursor_ObjCImplementationDecl
433     Операция — ostr << "ObjCImplementationDecl"
434     Выходит из ближайшего цикла или switch — break;
435   Ветка DxcCursor_ObjCCategoryImplDecl
436     Операция — ostr << "ObjCCategoryImplDecl"
437     Выходит из ближайшего цикла или switch — break;
438   Ветка DxcCursor_TypedefDecl
439     Операция — ostr << "TypedefDecl"
440     Выходит из ближайшего цикла или switch — break;
441   Ветка DxcCursor_CXXMethod
442     Операция — ostr << "CXXMethod"
443     Выходит из ближайшего цикла или switch — break;
444   Ветка DxcCursor_Namespace
445     Операция — ostr << "Namespace"
446     Выходит из ближайшего цикла или switch — break;
447   Ветка DxcCursor_LinkageSpec
448     Операция — ostr << "LinkageSpec"
449     Выходит из ближайшего цикла или switch — break;
450   Ветка DxcCursor_Constructor
451     Операция — ostr << "Constructor"
452     Выходит из ближайшего цикла или switch — break;
453   Ветка DxcCursor_Destructor
454     Операция — ostr << "Destructor"
455     Выходит из ближайшего цикла или switch — break;
456   Ветка DxcCursor_ConversionFunction
457     Операция — ostr << "ConversionFunction"
458     Выходит из ближайшего цикла или switch — break;
459   Ветка DxcCursor_TemplateTypeParameter
460     Операция — ostr << "TemplateTypeParameter"
461     Выходит из ближайшего цикла или switch — break;
462   Ветка DxcCursor_NonTypeTemplateParameter
463     Операция — ostr << "NonTypeTemplateParameter"
464     Выходит из ближайшего цикла или switch — break;
465   Ветка DxcCursor_TemplateTemplateParameter
466     Операция — ostr << "TemplateTemplateParameter"
467     Выходит из ближайшего цикла или switch — break;
468   Ветка DxcCursor_FunctionTemplate
469     Операция — ostr << "FunctionTemplate"
470     Выходит из ближайшего цикла или switch — break;
471   Ветка DxcCursor_ClassTemplate
472     Операция — ostr << "ClassTemplate"
473     Выходит из ближайшего цикла или switch — break;
474   Ветка DxcCursor_ClassTemplatePartialSpecialization
475     Операция — ostr << "ClassTemplatePartialSpecialization"
476     Выходит из ближайшего цикла или switch — break;
477   Ветка DxcCursor_NamespaceAlias
478     Операция — ostr << "NamespaceAlias"
479     Выходит из ближайшего цикла или switch — break;
480   Ветка DxcCursor_UsingDirective
481     Операция — ostr << "UsingDirective"
482     Выходит из ближайшего цикла или switch — break;
483   Ветка DxcCursor_UsingDeclaration
484     Операция — ostr << "UsingDeclaration"
485     Выходит из ближайшего цикла или switch — break;
486   Ветка DxcCursor_TypeAliasDecl
487     Операция — ostr << "TypeAliasDecl"
488     Выходит из ближайшего цикла или switch — break;
489   Ветка DxcCursor_ObjCSynthesizeDecl
490     Операция — ostr << "ObjCSynthesizeDecl"
491     Выходит из ближайшего цикла или switch — break;
492   Ветка DxcCursor_ObjCDynamicDecl
493     Операция — ostr << "ObjCDynamicDecl"
494     Выходит из ближайшего цикла или switch — break;
495   Ветка DxcCursor_CXXAccessSpecifier
496     Операция — ostr << "CXXAccessSpecifier"
497     Выходит из ближайшего цикла или switch — break;
498   Ветка DxcCursor_ObjCSuperClassRef
499     Операция — ostr << "ObjCSuperClassRef"
500     Выходит из ближайшего цикла или switch — break;
501   Ветка DxcCursor_ObjCProtocolRef
502     Операция — ostr << "ObjCProtocolRef"
503     Выходит из ближайшего цикла или switch — break;
504   Ветка DxcCursor_ObjCClassRef
505     Операция — ostr << "ObjCClassRef"
506     Выходит из ближайшего цикла или switch — break;
507   Ветка DxcCursor_TypeRef
508     Операция — ostr << "TypeRef"
509     Выходит из ближайшего цикла или switch — break;
510   Ветка DxcCursor_CXXBaseSpecifier
511     Операция — ostr << "CXXBaseSpecifier"
512     Выходит из ближайшего цикла или switch — break;
513   Ветка DxcCursor_TemplateRef
514     Операция — ostr << "TemplateRef"
515     Выходит из ближайшего цикла или switch — break;
516   Ветка DxcCursor_NamespaceRef
517     Операция — ostr << "NamespaceRef"
518     Выходит из ближайшего цикла или switch — break;
519   Ветка DxcCursor_MemberRef
520     Операция — ostr << "MemberRef"
521     Выходит из ближайшего цикла или switch — break;
522   Ветка DxcCursor_LabelRef
523     Операция — ostr << "LabelRef"
524     Выходит из ближайшего цикла или switch — break;
525   Ветка DxcCursor_OverloadedDeclRef
526     Операция — ostr << "OverloadedDeclRef"
527     Выходит из ближайшего цикла или switch — break;
528   Ветка DxcCursor_VariableRef
529     Операция — ostr << "VariableRef"
530     Выходит из ближайшего цикла или switch — break;
531   Ветка DxcCursor_InvalidFile
532     Операция — ostr << "InvalidFile"
533     Выходит из ближайшего цикла или switch — break;
534   Ветка DxcCursor_NoDeclFound
535     Операция — ostr << "NoDeclFound"
536     Выходит из ближайшего цикла или switch — break;
537   Ветка DxcCursor_NotImplemented
538     Операция — ostr << "NotImplemented"
539     Выходит из ближайшего цикла или switch — break;
540   Ветка DxcCursor_InvalidCode
541     Операция — ostr << "InvalidCode"
542     Выходит из ближайшего цикла или switch — break;
543   Ветка DxcCursor_UnexposedExpr
544     Операция — ostr << "UnexposedExpr"
545     Выходит из ближайшего цикла или switch — break;
546   Ветка DxcCursor_DeclRefExpr
547     Операция — ostr << "DeclRefExpr"
548     Выходит из ближайшего цикла или switch — break;
549   Ветка DxcCursor_MemberRefExpr
550     Операция — ostr << "MemberRefExpr"
551     Выходит из ближайшего цикла или switch — break;
552   Ветка DxcCursor_CallExpr
553     Операция — ostr << "CallExpr"
554     Выходит из ближайшего цикла или switch — break;
555   Ветка DxcCursor_ObjCMessageExpr
556     Операция — ostr << "ObjCMessageExpr"
557     Выходит из ближайшего цикла или switch — break;
558   Ветка DxcCursor_BlockExpr
559     Операция — ostr << "BlockExpr"
560     Выходит из ближайшего цикла или switch — break;
561   Ветка DxcCursor_IntegerLiteral
562     Операция — ostr << "IntegerLiteral"
563     Выходит из ближайшего цикла или switch — break;
564   Ветка DxcCursor_FloatingLiteral
565     Операция — ostr << "FloatingLiteral"
566     Выходит из ближайшего цикла или switch — break;
567   Ветка DxcCursor_ImaginaryLiteral
568     Операция — ostr << "ImaginaryLiteral"
569     Выходит из ближайшего цикла или switch — break;
570   Ветка DxcCursor_StringLiteral
571     Операция — ostr << "StringLiteral"
572     Выходит из ближайшего цикла или switch — break;
573   Ветка DxcCursor_CharacterLiteral
574     Операция — ostr << "CharacterLiteral"
575     Выходит из ближайшего цикла или switch — break;
576   Ветка DxcCursor_ParenExpr
577     Операция — ostr << "ParenExpr"
578     Выходит из ближайшего цикла или switch — break;
579   Ветка DxcCursor_UnaryOperator
580     Операция — ostr << "UnaryOperator"
581     Выходит из ближайшего цикла или switch — break;
582   Ветка DxcCursor_ArraySubscriptExpr
583     Операция — ostr << "ArraySubscriptExpr"
584     Выходит из ближайшего цикла или switch — break;
585   Ветка DxcCursor_BinaryOperator
586     Операция — ostr << "BinaryOperator"
587     Выходит из ближайшего цикла или switch — break;
588   Ветка DxcCursor_CompoundAssignOperator
589     Операция — ostr << "CompoundAssignOperator"
590     Выходит из ближайшего цикла или switch — break;
591   Ветка DxcCursor_ConditionalOperator
592     Операция — ostr << "ConditionalOperator"
593     Выходит из ближайшего цикла или switch — break;
594   Ветка DxcCursor_CStyleCastExpr
595     Операция — ostr << "CStyleCastExpr"
596     Выходит из ближайшего цикла или switch — break;
597   Ветка DxcCursor_CompoundLiteralExpr
598     Операция — ostr << "CompoundLiteralExpr"
599     Выходит из ближайшего цикла или switch — break;
600   Ветка DxcCursor_InitListExpr
601     Операция — ostr << "InitListExpr"
602     Выходит из ближайшего цикла или switch — break;
603   Ветка DxcCursor_AddrLabelExpr
604     Операция — ostr << "AddrLabelExpr"
605     Выходит из ближайшего цикла или switch — break;
606   Ветка DxcCursor_StmtExpr
607     Операция — ostr << "StmtExpr"
608     Выходит из ближайшего цикла или switch — break;
609   Ветка DxcCursor_GenericSelectionExpr
610     Операция — ostr << "GenericSelectionExpr"
611     Выходит из ближайшего цикла или switch — break;
612   Ветка DxcCursor_GNUNullExpr
613     Операция — ostr << "GNUNullExpr"
614     Выходит из ближайшего цикла или switch — break;
615   Ветка DxcCursor_CXXStaticCastExpr
616     Операция — ostr << "CXXStaticCastExpr"
617     Выходит из ближайшего цикла или switch — break;
618   Ветка DxcCursor_CXXDynamicCastExpr
619     Операция — ostr << "CXXDynamicCastExpr"
620     Выходит из ближайшего цикла или switch — break;
621   Ветка DxcCursor_CXXReinterpretCastExpr
622     Операция — ostr << "CXXReinterpretCastExpr"
623     Выходит из ближайшего цикла или switch — break;
624   Ветка DxcCursor_CXXConstCastExpr
625     Операция — ostr << "CXXConstCastExpr"
626     Выходит из ближайшего цикла или switch — break;
627   Ветка DxcCursor_CXXFunctionalCastExpr
628     Операция — ostr << "CXXFunctionalCastExpr"
629     Выходит из ближайшего цикла или switch — break;
630   Ветка DxcCursor_CXXTypeidExpr
631     Операция — ostr << "CXXTypeidExpr"
632     Выходит из ближайшего цикла или switch — break;
633   Ветка DxcCursor_CXXBoolLiteralExpr
634     Операция — ostr << "CXXBoolLiteralExpr"
635     Выходит из ближайшего цикла или switch — break;
636   Ветка DxcCursor_CXXNullPtrLiteralExpr
637     Операция — ostr << "CXXNullPtrLiteralExpr"
638     Выходит из ближайшего цикла или switch — break;
639   Ветка DxcCursor_CXXThisExpr
640     Операция — ostr << "CXXThisExpr"
641     Выходит из ближайшего цикла или switch — break;
642   Ветка DxcCursor_CXXThrowExpr
643     Операция — ostr << "CXXThrowExpr"
644     Выходит из ближайшего цикла или switch — break;
645   Ветка DxcCursor_CXXNewExpr
646     Операция — ostr << "CXXNewExpr"
647     Выходит из ближайшего цикла или switch — break;
648   Ветка DxcCursor_CXXDeleteExpr
649     Операция — ostr << "CXXDeleteExpr"
650     Выходит из ближайшего цикла или switch — break;
651   Ветка DxcCursor_UnaryExpr
652     Операция — ostr << "UnaryExpr"
653     Выходит из ближайшего цикла или switch — break;
654   Ветка DxcCursor_ObjCStringLiteral
655     Операция — ostr << "ObjCStringLiteral"
656     Выходит из ближайшего цикла или switch — break;
657   Ветка DxcCursor_ObjCEncodeExpr
658     Операция — ostr << "ObjCEncodeExpr"
659     Выходит из ближайшего цикла или switch — break;
660   Ветка DxcCursor_ObjCSelectorExpr
661     Операция — ostr << "ObjCSelectorExpr"
662     Выходит из ближайшего цикла или switch — break;
663   Ветка DxcCursor_ObjCProtocolExpr
664     Операция — ostr << "ObjCProtocolExpr"
665     Выходит из ближайшего цикла или switch — break;
666   Ветка DxcCursor_ObjCBridgedCastExpr
667     Операция — ostr << "ObjCBridgedCastExpr"
668     Выходит из ближайшего цикла или switch — break;
669   Ветка DxcCursor_PackExpansionExpr
670     Операция — ostr << "PackExpansionExpr"
671     Выходит из ближайшего цикла или switch — break;
672   Ветка DxcCursor_SizeOfPackExpr
673     Операция — ostr << "SizeOfPackExpr"
674     Выходит из ближайшего цикла или switch — break;
675   Ветка DxcCursor_LambdaExpr
676     Операция — ostr << "LambdaExpr"
677     Выходит из ближайшего цикла или switch — break;
678   Ветка DxcCursor_ObjCBoolLiteralExpr
679     Операция — ostr << "ObjCBoolLiteralExpr"
680     Выходит из ближайшего цикла или switch — break;
681   Ветка DxcCursor_ObjCSelfExpr
682     Операция — ostr << "ObjCSelfExpr"
683     Выходит из ближайшего цикла или switch — break;
684   Ветка DxcCursor_UnexposedStmt
685     Операция — ostr << "UnexposedStmt"
686     Выходит из ближайшего цикла или switch — break;
687   Ветка DxcCursor_LabelStmt
688     Операция — ostr << "LabelStmt"
689     Выходит из ближайшего цикла или switch — break;
690   Ветка DxcCursor_CompoundStmt
691     Операция — ostr << "CompoundStmt"
692     Выходит из ближайшего цикла или switch — break;
693   Ветка DxcCursor_CaseStmt
694     Операция — ostr << "CaseStmt"
695     Выходит из ближайшего цикла или switch — break;
696   Ветка DxcCursor_DefaultStmt
697     Операция — ostr << "DefaultStmt"
698     Выходит из ближайшего цикла или switch — break;
699   Ветка DxcCursor_IfStmt
700     Операция — ostr << "IfStmt"
701     Выходит из ближайшего цикла или switch — break;
702   Ветка DxcCursor_SwitchStmt
703     Операция — ostr << "SwitchStmt"
704     Выходит из ближайшего цикла или switch — break;
705   Ветка DxcCursor_WhileStmt
706     Операция — ostr << "WhileStmt"
707     Выходит из ближайшего цикла или switch — break;
708   Ветка DxcCursor_DoStmt
709     Операция — ostr << "DoStmt"
710     Выходит из ближайшего цикла или switch — break;
711   Ветка DxcCursor_ForStmt
712     Операция — ostr << "ForStmt"
713     Выходит из ближайшего цикла или switch — break;
714   Ветка DxcCursor_GotoStmt
715     Операция — ostr << "GotoStmt"
716     Выходит из ближайшего цикла или switch — break;
717   Ветка DxcCursor_IndirectGotoStmt
718     Операция — ostr << "IndirectGotoStmt"
719     Выходит из ближайшего цикла или switch — break;
720   Ветка DxcCursor_ContinueStmt
721     Операция — ostr << "ContinueStmt"
722     Выходит из ближайшего цикла или switch — break;
723   Ветка DxcCursor_BreakStmt
724     Операция — ostr << "BreakStmt"
725     Выходит из ближайшего цикла или switch — break;
726   Ветка DxcCursor_ReturnStmt
727     Операция — ostr << "ReturnStmt"
728     Выходит из ближайшего цикла или switch — break;
729   Ветка DxcCursor_GCCAsmStmt
730     Операция — ostr << "GCCAsmStmt"
731     Выходит из ближайшего цикла или switch — break;
732   Ветка DxcCursor_ObjCAtTryStmt
733     Операция — ostr << "ObjCAtTryStmt"
734     Выходит из ближайшего цикла или switch — break;
735   Ветка DxcCursor_ObjCAtCatchStmt
736     Операция — ostr << "ObjCAtCatchStmt"
737     Выходит из ближайшего цикла или switch — break;
738   Ветка DxcCursor_ObjCAtFinallyStmt
739     Операция — ostr << "ObjCAtFinallyStmt"
740     Выходит из ближайшего цикла или switch — break;
741   Ветка DxcCursor_ObjCAtThrowStmt
742     Операция — ostr << "ObjCAtThrowStmt"
743     Выходит из ближайшего цикла или switch — break;
744   Ветка DxcCursor_ObjCAtSynchronizedStmt
745     Операция — ostr << "ObjCAtSynchronizedStmt"
746     Выходит из ближайшего цикла или switch — break;
747   Ветка DxcCursor_ObjCAutoreleasePoolStmt
748     Операция — ostr << "ObjCAutoreleasePoolStmt"
749     Выходит из ближайшего цикла или switch — break;
750   Ветка DxcCursor_ObjCForCollectionStmt
751     Операция — ostr << "ObjCForCollectionStmt"
752     Выходит из ближайшего цикла или switch — break;
753   Ветка DxcCursor_CXXCatchStmt
754     Операция — ostr << "CXXCatchStmt"
755     Выходит из ближайшего цикла или switch — break;
756   Ветка DxcCursor_CXXTryStmt
757     Операция — ostr << "CXXTryStmt"
758     Выходит из ближайшего цикла или switch — break;
759   Ветка DxcCursor_CXXForRangeStmt
760     Операция — ostr << "CXXForRangeStmt"
761     Выходит из ближайшего цикла или switch — break;
762   Ветка DxcCursor_SEHTryStmt
763     Операция — ostr << "SEHTryStmt"
764     Выходит из ближайшего цикла или switch — break;
765   Ветка DxcCursor_SEHExceptStmt
766     Операция — ostr << "SEHExceptStmt"
767     Выходит из ближайшего цикла или switch — break;
768   Ветка DxcCursor_SEHFinallyStmt
769     Операция — ostr << "SEHFinallyStmt"
770     Выходит из ближайшего цикла или switch — break;
771   Ветка DxcCursor_MSAsmStmt
772     Операция — ostr << "MSAsmStmt"
773     Выходит из ближайшего цикла или switch — break;
774   Ветка DxcCursor_NullStmt
775     Операция — ostr << "NullStmt"
776     Выходит из ближайшего цикла или switch — break;
777   Ветка DxcCursor_DeclStmt
778     Операция — ostr << "DeclStmt"
779     Выходит из ближайшего цикла или switch — break;
780   Ветка DxcCursor_OMPParallelDirective
781     Операция — ostr << "OMPParallelDirective"
782     Выходит из ближайшего цикла или switch — break;
783   Ветка DxcCursor_TranslationUnit
784     Операция — ostr << "TranslationUnit"
785     Выходит из ближайшего цикла или switch — break;
786   Ветка DxcCursor_UnexposedAttr
787     Операция — ostr << "UnexposedAttr"
788     Выходит из ближайшего цикла или switch — break;
789   Ветка препроцессора — #if 0
790     Операция — CXCursor_IBActionAttr = 401, CXCursor_IBOutletAttr = 402, CXCursor_IBOutletCollectionAttr = 403, CXCursor_CXXFinalAttr = 404, CXCursor_CXXOverrideAttr = 405, CXCursor_AnnotateAttr = 406, CXCursor_AsmLabelAttr = 407, CXCursor_PackedAttr = 408, /* Preprocessing */ CXCursor_PreprocessingDirective = 500, CXCursor_MacroDefinition = 501, CXCursor_MacroExpansion = 502, CXCursor_InclusionDirective = 503, case
806     Ветка CXCursor_ClassDecl
807       Операция — ostr << "class decl"
808       Выходит из ближайшего цикла или switch — break;
809     Ветка CXCursor_TranslationUnit
810       Операция — ostr << "translation unit"
811       Выходит из ближайшего цикла или switch — break;
813   Ветка default
814     Операция — ostr << "unknown/unhandled cursor kind " << kind
815     Выходит из ближайшего цикла или switch — break;
818 Объявляет — DxcTypeKind typeKind;
819 Если (type != nullptr && SUCCEEDED(type->GetKind(&typeKind)) && typeKind != DxcTypeKind_Invalid)
821   Объявляет — LPSTR name;
822   Вызывает type->GetSpelling(&name)
823   Операция — ostr << " [type " << name << "]"
824   Вызывает CoTaskMemFree(name)
827 Операция — ostr << '\n'
830 Объявляет — IDxcCursor **children = nullptr;
831 Объявляет — unsigned childrenCount;
832 Вызывает cursor->GetChildren(0, 64, &childrenCount, &children)
833 Цикл — for (unsigned i = 0; i < childrenCount; i++)
834   Вызывает AppendCursorString(children[i], indent + 1, ostr)
835   Вызывает children[i]->Release()
837 Вызывает CoTaskMemFree(children)
```

<a id="sym-1911100"></a>

## CompilationResult::BuildASTString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/CompilationResult.h, строка 841 · function

```
std::string CompilationResult::BuildASTString()
```

AST · строки 841–851

```
842 Если (TU == nullptr)
843   Возвращает "<failed to build - TU is null>"
846 Объявляет — CComPtr<IDxcCursor> cursor;
847 Объявляет — std::stringstream ostr;
848 Вызывает this->TU->GetCursor(&cursor)
849 Вызывает AppendCursorString(cursor, 0, ostr)
850 Возвращает ostr.str()
```

<a id="sym-1911101"></a>

## hlsl::dump::D3DReflectionDumper::SetLastName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 25 · function

```
void hlsl::dump::D3DReflectionDumper::SetLastName(const char * Name=nullptr)
```

AST · строки 25–27

```
26 Записывает в m_LastName значение Name ? Name : "<nullptr>"
```

<a id="sym-1911102"></a>

## hlsl::dump::D3DReflectionDumper::D3DReflectionDumper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 30 · function

```
hlsl::dump::D3DReflectionDumper::D3DReflectionDumper(std::ostream & outStream)
```

AST · строки 30–30

```
30 Инициализирует — : DumpContext(outStream)
30 Пустое тело функции.
```

<a id="sym-1911103"></a>

## hlsl::dump::D3DReflectionDumper::SetCheckByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 31 · function

```
void hlsl::dump::D3DReflectionDumper::SetCheckByName(bool bCheckByName)
```

Выполняет присваивание m_bCheckByName из bCheckByName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в m_bCheckByName значение bCheckByName
```

<a id="sym-1911104"></a>

## hlsl::dump::D3DReflectionDumper::DumpShaderVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 33 · prototype

```
void hlsl::dump::D3DReflectionDumper::DumpShaderVersion(UINT Version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911105"></a>

## hlsl::dump::D3DReflectionDumper::DumpDefaultValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 34 · prototype

```
void hlsl::dump::D3DReflectionDumper::DumpDefaultValue(LPCVOID pDefaultValue,UINT Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911106"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 36 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_SHADER_TYPE_DESC & tyDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911107"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 37 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_SHADER_VARIABLE_DESC & varDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911108"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 38 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_SHADER_BUFFER_DESC & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911109"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 39 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_SHADER_INPUT_BIND_DESC & resDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911110"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 40 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_SIGNATURE_PARAMETER_DESC & elDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911111"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 41 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_SHADER_DESC & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911112"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 42 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_FUNCTION_DESC & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911113"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 43 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(D3D12_LIBRARY_DESC & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911114"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 45 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(ID3D12ShaderReflectionType * pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911115"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 46 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(ID3D12ShaderReflectionVariable * pVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911116"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 48 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(ID3D12ShaderReflectionConstantBuffer * pCBReflection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911117"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 50 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(ID3D12ShaderReflection * pShaderReflection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911118"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 51 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(ID3D12FunctionReflection * pFunctionReflection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911119"></a>

## hlsl::dump::D3DReflectionDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionDumper.h, строка 52 · prototype

```
void hlsl::dump::D3DReflectionDumper::Dump(ID3D12LibraryReflection * pLibraryReflection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911120"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 24 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_CBUFFER_TYPE CBType)
```

Комментарий исходника

```
ToString functions for D3D types
```

<a id="sym-1911121"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 25 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_SHADER_INPUT_TYPE Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911122"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 26 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_RESOURCE_RETURN_TYPE ReturnType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911123"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 27 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_SRV_DIMENSION Dimension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911124"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 28 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_PRIMITIVE_TOPOLOGY GSOutputTopology)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911125"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 29 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_PRIMITIVE InputPrimitive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911126"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 30 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_TESSELLATOR_OUTPUT_PRIMITIVE HSOutputPrimitive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911127"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 31 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_TESSELLATOR_PARTITIONING HSPartitioning)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911128"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 32 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_TESSELLATOR_DOMAIN TessellatorDomain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911129"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 33 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_SHADER_VARIABLE_CLASS Class)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911130"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 34 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_SHADER_VARIABLE_TYPE Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911131"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 35 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_SHADER_VARIABLE_FLAGS Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911132"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 36 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_SHADER_INPUT_FLAGS Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911133"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 37 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_SHADER_CBUFFER_FLAGS Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911134"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 38 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_PARAMETER_FLAGS Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911135"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 39 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_NAME Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911136"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 40 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_REGISTER_COMPONENT_TYPE CompTy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911137"></a>

## hlsl::dump::ToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 41 · prototype

```
LPCSTR hlsl::dump::ToString(D3D_MIN_PRECISION MinPrec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911138"></a>

## hlsl::dump::CompMaskToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/D3DReflectionStrings.h, строка 42 · prototype

```
LPCSTR hlsl::dump::CompMaskToString(unsigned CompMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911139"></a>

## hlsl::dump::EnumValue::EnumValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 28 · function

```
hlsl::dump::EnumValue::EnumValue(const _T & e)
```

AST · строки 28–28

```
28 Инициализирует — : eValue(e)
28 Пустое тело функции.
```

<a id="sym-1911140"></a>

## hlsl::dump::FlagsValue::FlagsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 34 · function

```
hlsl::dump::FlagsValue::FlagsValue(const _StoreT & f)
```

AST · строки 34–34

```
34 Инициализирует — : Flags(f)
34 Пустое тело функции.
```

<a id="sym-1911141"></a>

## hlsl::dump::QuotedStringValue::QuotedStringValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 40 · function

```
hlsl::dump::QuotedStringValue::QuotedStringValue(const char * str)
```

AST · строки 40–40

```
40 Инициализирует — : Str(str)
40 Пустое тело функции.
```

<a id="sym-1911142"></a>

## hlsl::dump::DumpContext::DoIndent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 50 · function

```
std::ostream & hlsl::dump::DumpContext::DoIndent()
```

Границы Ctags · строки 50–53

```
51 Возвращает m_out << std::setfill(' ') << std::setw((m_indent > 16) ? 32 : m_indent * 2) << ""
```

<a id="sym-1911143"></a>

## hlsl::dump::DumpContext::DumpContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 56 · function

```
hlsl::dump::DumpContext::DumpContext(std::ostream & outStream)
```

AST · строки 56–56

```
56 Инициализирует — : m_out(outStream)
56 Пустое тело функции.
```

<a id="sym-1911144"></a>

## hlsl::dump::DumpContext::Indent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 58 · function

```
void hlsl::dump::DumpContext::Indent()
```

AST · строки 58–61

```
59 Если (m_indent < (1 << 30))
60   Операция — m_indent++
```

<a id="sym-1911145"></a>

## hlsl::dump::DumpContext::Dedent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 62 · function

```
void hlsl::dump::DumpContext::Dedent()
```

AST · строки 62–65

```
63 Если (m_indent > 0)
64   Операция — m_indent--
```

<a id="sym-1911146"></a>

## hlsl::dump::DumpContext::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 67 · function

```
std::ostream & hlsl::dump::DumpContext::Write(_T t)
```

Возвращает результат Write с аргументами m_out, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–67

```
67 Возвращает Write(m_out, t)
```

<a id="sym-1911147"></a>

## hlsl::dump::DumpContext::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 69 · function

```
std::ostream & hlsl::dump::DumpContext::Write(_T t,Args...args)
```

Границы Ctags · строки 69–71

```
70 Возвращает Write(Write(m_out, t), args...)
```

<a id="sym-1911148"></a>

## hlsl::dump::DumpContext::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 72 · function

```
std::ostream & hlsl::dump::DumpContext::Write(std::ostream & out,_T t)
```

Границы Ctags · строки 72–74

```
73 Возвращает out << t
```

<a id="sym-1911149"></a>

## hlsl::dump::DumpContext::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 76 · function

```
std::ostream & hlsl::dump::DumpContext::Write(std::ostream & out,_T t,Args...args)
```

Границы Ctags · строки 76–78

```
77 Возвращает Write(Write(out, t), args...)
```

<a id="sym-1911150"></a>

## hlsl::dump::DumpContext::WriteLn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 80 · function

```
std::ostream & hlsl::dump::DumpContext::WriteLn(_T t)
```

Границы Ctags · строки 80–84

```
81 Возвращает Write(DoIndent(), t) << std::endl << std::resetiosflags(std::ios_base::basefield | std::ios_base::showbase)
```

<a id="sym-1911151"></a>

## hlsl::dump::DumpContext::WriteLn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 86 · function

```
std::ostream & hlsl::dump::DumpContext::WriteLn(_T t,Args...args)
```

Границы Ctags · строки 86–91

```
87 Возвращает Write(Write(DoIndent(), t), args...) << std::endl << std::resetiosflags(std::ios_base::basefield | std::ios_base::showbase)
```

<a id="sym-1911152"></a>

## hlsl::dump::DumpContext::WriteEnumValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 93 · function

```
std::ostream & hlsl::dump::DumpContext::WriteEnumValue(_T eValue)
```

Границы Ctags · строки 93–99

```
94 Объявляет — const char *szValue = ToString(eValue);
95 Если (szValue)
96   Возвращает Write(szValue)
97 Иначе
98   Возвращает Write("<unknown: ", std::hex, std::showbase, (UINT)eValue, ">")
```

<a id="sym-1911153"></a>

## hlsl::dump::DumpContext::DumpEnum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 101 · function

```
void hlsl::dump::DumpContext::DumpEnum(const char * Name,_T eValue)
```

AST · строки 101–103

```
102 Вызывает WriteLn(Name, ": ", EnumValue<_T>(eValue))
```

<a id="sym-1911154"></a>

## hlsl::dump::DumpContext::DumpFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 105 · function

```
void hlsl::dump::DumpContext::DumpFlags(const char * Name,_StoreT Flags)
```

AST · строки 105–107

```
106 Вызывает WriteLn(Name, ": ", FlagsValue<_T, _StoreT>(Flags))
```

<a id="sym-1911155"></a>

## hlsl::dump::DumpContext::Failure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 109 · function

```
void hlsl::dump::DumpContext::Failure(Args...args)
```

Передаёт управление WriteLn с аргументами "Failed: ", args.... Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает WriteLn("Failed: ", args...)
```

<a id="sym-1911156"></a>

## hlsl::dump::DumpContext::Visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 114 · function

```
bool hlsl::dump::DumpContext::Visit(size_t value)
```

AST · строки 114–114

```
114 Возвращает m_visited.insert(value).second
```

<a id="sym-1911157"></a>

## hlsl::dump::DumpContext::Visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 115 · function

```
bool hlsl::dump::DumpContext::Visit(const void * ptr)
```

AST · строки 115–115

```
115 Возвращает ptr ? Visit((size_t)ptr) : false
```

<a id="sym-1911158"></a>

## hlsl::dump::DumpContext::VisitReset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 116 · function

```
void hlsl::dump::DumpContext::VisitReset()
```

Передаёт управление m_visited.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает m_visited.clear()
```

<a id="sym-1911159"></a>

## hlsl::dump::DumpContext::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 120 · function

```
std::ostream & hlsl::dump::DumpContext::Write(std::ostream & out,uint8_t t)
```

Границы Ctags · строки 120–122

```
121 Возвращает out << (unsigned)t
```

<a id="sym-1911160"></a>

## hlsl::dump::hexdigit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 125 · function

```
char hlsl::dump::hexdigit(unsigned X,bool LowerCase=false)
```

AST · строки 125–128

```
126 Объявляет — const char HexChar = LowerCase ? 'a' : 'A';
127 Возвращает X < 10 ? '0' + X : HexChar + X - 10
```

<a id="sym-1911161"></a>

## hlsl::dump::EscapedString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 132 · function

```
std::string hlsl::dump::EscapedString(const char * text)
```

AST · строки 132–143

```
133 Объявляет — std::ostringstream ss;
134 Объявляет — size_t size = strlen(text);
135 Цикл — for (unsigned i = 0, e = size; i != e; ++i)
136   Объявляет — unsigned char C = text[i];
137   Если (isprint(C) && C != '\\' && C != '"')
138     Операция — ss << C
139   Иначе
140     Операция — ss << '\\' << hexdigit(C >> 4) << hexdigit(C & 0x0F)
142 Возвращает ss.str()
```

<a id="sym-1911162"></a>

## hlsl::dump::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 146 · function

```
std::ostream & hlsl::dump::operator <<(std::ostream & out,const EnumValue<_T> & obj)
```

Границы Ctags · строки 146–152

```
147 Если (const char *szValue = ToString(obj.eValue))
148   Возвращает out << szValue
149 Иначе
150   Возвращает out << "<unknown: " << std::hex << std::showbase << (UINT)obj.eValue << ">"
```

<a id="sym-1911163"></a>

## hlsl::dump::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 155 · function

```
std::ostream & hlsl::dump::operator <<(std::ostream & out,const FlagsValue<_T,_StoreT> & obj)
```

Границы Ctags · строки 155–176

```
157 Объявляет — _StoreT Flags = obj.Flags;
158 Если (!Flags)
159   Объявляет — const char *szValue = ToString((_T)0);
160   Если (szValue)
161     Возвращает out << "0 (" << szValue << ")"
162   Иначе
163     Возвращает out << "0"
165 Объявляет — uint32_t flag = 0;
166 Операция — out << "("
167 Цикл с условием — while (Flags)
168   Если (flag)
169     Операция — out << " | "
170   Записывает в flag значение (Flags & ~(Flags - 1))
171   Обновляет Flags операцией ^= с flag
172   Операция — out << EnumValue<_T>((_T)flag)
174 Операция — out << ")"
175 Возвращает out
```

<a id="sym-1911164"></a>

## hlsl::dump::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DumpContext.h, строка 178 · function

```
std::ostream & hlsl::dump::operator <<(std::ostream & out,const QuotedStringValue & obj)
```

Границы Ctags · строки 178–183

```
180 Если (!obj.Str)
181   Возвращает out << "<null string pointer>"
182 Возвращает out << "\"" << EscapedString(obj.Str) << "\""
```

<a id="sym-1911165"></a>

## FileCheckForTest::FileCheckForTest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 36 · prototype

```
FileCheckForTest::FileCheckForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1911166"></a>

## FileCheckForTest::Run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 63 · prototype

```
int FileCheckForTest::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1911167"></a>

## FileRunCommandResult::Success

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 78 · function

```
FileRunCommandResult FileRunCommandResult::Success()
```

AST · строки 78–82

```
79 Объявляет — FileRunCommandResult result;
80 Записывает в result.ExitCode значение 0
81 Возвращает result
```

<a id="sym-1911168"></a>

## FileRunCommandResult::Success

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 84 · function

```
FileRunCommandResult FileRunCommandResult::Success(std::string StdOut)
```

AST · строки 84–89

```
85 Объявляет — FileRunCommandResult result;
86 Записывает в result.ExitCode значение 0
87 Записывает в result.StdOut значение std::move(StdOut)
88 Возвращает result
```

<a id="sym-1911169"></a>

## FileRunCommandResult::Error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 91 · function

```
FileRunCommandResult FileRunCommandResult::Error(int ExitCode,std::string StdErr)
```

AST · строки 91–96

```
92 Объявляет — FileRunCommandResult result;
93 Записывает в result.ExitCode значение ExitCode
94 Записывает в result.StdErr значение std::move(StdErr)
95 Возвращает result
```

<a id="sym-1911170"></a>

## FileRunCommandResult::Error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 98 · function

```
FileRunCommandResult FileRunCommandResult::Error(std::string StdErr)
```

Возвращает результат Error с аргументами 1, StdErr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает Error(1, StdErr)
```

<a id="sym-1911171"></a>

## FileRunCommandPart::FileRunCommandPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 107 · prototype

```
FileRunCommandPart::FileRunCommandPart(const std::string & command,const std::string & arguments,LPCWSTR commandFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911172"></a>

## FileRunCommandPart::FileRunCommandPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 109 · prototype

```
FileRunCommandPart::FileRunCommandPart(const FileRunCommandPart &)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1911173"></a>

## FileRunCommandPart::FileRunCommandPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 110 · prototype

```
FileRunCommandPart::FileRunCommandPart(FileRunCommandPart &&)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1911174"></a>

## FileRunCommandPart::Run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 112 · prototype

```
FileRunCommandResult FileRunCommandPart::Run(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior,PluginToolsPaths * pPluginToolsPaths=nullptr,LPCWSTR dumpName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911175"></a>

## FileRunCommandPart::RunHashTests

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 116 · prototype

```
FileRunCommandResult FileRunCommandPart::RunHashTests(dxc::DxcDllSupport & DllSupport)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911176"></a>

## FileRunCommandPart::ReadOptsForDxc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 118 · prototype

```
FileRunCommandResult FileRunCommandPart::ReadOptsForDxc(hlsl::options::MainArgs & argStrings,hlsl::options::DxcOpts & Opts,unsigned flagsToInclude=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911177"></a>

## FileRunCommandPart::RunFileChecker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 128 · prototype

```
FileRunCommandResult FileRunCommandPart::RunFileChecker(const FileRunCommandResult * Prior,LPCWSTR dumpName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911178"></a>

## FileRunCommandPart::RunDxc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 130 · prototype

```
FileRunCommandResult FileRunCommandPart::RunDxc(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911179"></a>

## FileRunCommandPart::RunDxv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 132 · prototype

```
FileRunCommandResult FileRunCommandPart::RunDxv(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911180"></a>

## FileRunCommandPart::RunOpt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 134 · prototype

```
FileRunCommandResult FileRunCommandPart::RunOpt(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911181"></a>

## FileRunCommandPart::RunListParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 136 · prototype

```
FileRunCommandResult FileRunCommandPart::RunListParts(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911182"></a>

## FileRunCommandPart::RunD3DReflect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 138 · prototype

```
FileRunCommandResult FileRunCommandPart::RunD3DReflect(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911183"></a>

## FileRunCommandPart::RunDxr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 140 · prototype

```
FileRunCommandResult FileRunCommandPart::RunDxr(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911184"></a>

## FileRunCommandPart::RunLink

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 142 · prototype

```
FileRunCommandResult FileRunCommandPart::RunLink(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911185"></a>

## FileRunCommandPart::RunTee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 144 · prototype

```
FileRunCommandResult FileRunCommandPart::RunTee(const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911186"></a>

## FileRunCommandPart::RunXFail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 145 · prototype

```
FileRunCommandResult FileRunCommandPart::RunXFail(const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911187"></a>

## FileRunCommandPart::RunDxilVer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 146 · prototype

```
FileRunCommandResult FileRunCommandPart::RunDxilVer(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911188"></a>

## FileRunCommandPart::RunDxcHashTest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 148 · prototype

```
FileRunCommandResult FileRunCommandPart::RunDxcHashTest(dxc::DxcDllSupport & DllSupport)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911189"></a>

## FileRunCommandPart::RunFromPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 149 · prototype

```
FileRunCommandResult FileRunCommandPart::RunFromPath(const std::string & path,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911190"></a>

## FileRunCommandPart::RunFileCompareText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 151 · prototype

```
FileRunCommandResult FileRunCommandPart::RunFileCompareText(const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911191"></a>

## FileRunCommandPart::RunFxc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 153 · prototype

```
FileRunCommandResult FileRunCommandPart::RunFxc(dxc::DxcDllSupport & DllSupport,const FileRunCommandResult * Prior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911192"></a>

## FileRunCommandPart::SubstituteFilenameVars

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 157 · prototype

```
void FileRunCommandPart::SubstituteFilenameVars(std::string & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911193"></a>

## FileRunCommandPart::ReadFileContentToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 159 · prototype

```
bool FileRunCommandPart::ReadFileContentToString(HANDLE hFile,std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911194"></a>

## ParseCommandParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 163 · prototype

```
void ParseCommandParts(LPCSTR commands,LPCWSTR fileName,std::vector<FileRunCommandPart> & parts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911195"></a>

## ParseCommandPartsFromFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 165 · prototype

```
void ParseCommandPartsFromFile(LPCWSTR fileName,std::vector<FileRunCommandPart> & parts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911196"></a>

## FileRunTestResult::RunHashTestFromFileCommands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 172 · prototype

```
FileRunTestResult FileRunTestResult::RunHashTestFromFileCommands(LPCWSTR fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911197"></a>

## FileRunTestResult::RunFromFileCommands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 174 · prototype

```
FileRunTestResult FileRunTestResult::RunFromFileCommands(LPCWSTR fileName,PluginToolsPaths * pPluginToolsPaths=nullptr,LPCWSTR dumpName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911198"></a>

## FileRunTestResult::RunFromFileCommands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 178 · prototype

```
FileRunTestResult FileRunTestResult::RunFromFileCommands(LPCWSTR fileName,dxc::DxcDllSupport & dllSupport,PluginToolsPaths * pPluginToolsPaths=nullptr,LPCWSTR dumpName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911199"></a>

## AssembleToContainer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 183 · prototype

```
void AssembleToContainer(dxc::DxcDllSupport & dllSupport,IDxcBlob * pModule,IDxcBlob ** pContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911200"></a>

## BlobToUtf8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 185 · prototype

```
std::string BlobToUtf8(IDxcBlob * pBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911201"></a>

## BlobToWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 186 · prototype

```
std::wstring BlobToWide(IDxcBlob * pBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911202"></a>

## CheckOperationSucceeded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 187 · prototype

```
void CheckOperationSucceeded(IDxcOperationResult * pResult,IDxcBlob ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911203"></a>

## CheckOperationResultMsgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 188 · prototype

```
bool CheckOperationResultMsgs(IDxcOperationResult * pResult,llvm::ArrayRef<LPCSTR> pErrorMsgs,bool maySucceedAnyway,bool bRegex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911204"></a>

## CheckOperationResultMsgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 191 · prototype

```
bool CheckOperationResultMsgs(IDxcOperationResult * pResult,const LPCSTR * pErrorMsgs,size_t errorMsgCount,bool maySucceedAnyway,bool bRegex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911205"></a>

## CheckMsgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 194 · prototype

```
bool CheckMsgs(const LPCSTR pText,size_t TextCount,const LPCSTR * pErrorMsgs,size_t errorMsgCount,bool bRegex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911206"></a>

## CheckNotMsgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 196 · prototype

```
bool CheckNotMsgs(const LPCSTR pText,size_t TextCount,const LPCSTR * pErrorMsgs,size_t errorMsgCount,bool bRegex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911207"></a>

## GetDxilPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 198 · prototype

```
void GetDxilPart(dxc::DxcDllSupport & dllSupport,IDxcBlob * pProgram,IDxcBlob ** pDxilPart)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911208"></a>

## DisassembleProgram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 200 · prototype

```
std::string DisassembleProgram(dxc::DxcDllSupport & dllSupport,IDxcBlob * pProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911209"></a>

## SplitPassList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 202 · prototype

```
void SplitPassList(LPWSTR pPassesBuffer,std::vector<LPCWSTR> & passes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911210"></a>

## MultiByteStringToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 203 · prototype

```
void MultiByteStringToBlob(dxc::DxcDllSupport & dllSupport,const std::string & val,UINT32 codePoint,IDxcBlob ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911211"></a>

## MultiByteStringToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 206 · prototype

```
void MultiByteStringToBlob(dxc::DxcDllSupport & dllSupport,const std::string & val,UINT32 codePoint,IDxcBlobEncoding ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911212"></a>

## Utf8ToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 209 · prototype

```
void Utf8ToBlob(dxc::DxcDllSupport & dllSupport,const std::string & val,IDxcBlob ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911213"></a>

## Utf8ToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 211 · prototype

```
void Utf8ToBlob(dxc::DxcDllSupport & dllSupport,const std::string & val,IDxcBlobEncoding ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911214"></a>

## Utf8ToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 213 · prototype

```
void Utf8ToBlob(dxc::DxcDllSupport & dllSupport,const char * pVal,IDxcBlobEncoding ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911215"></a>

## WideToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 215 · prototype

```
void WideToBlob(dxc::DxcDllSupport & dllSupport,const std::wstring & val,IDxcBlob ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911216"></a>

## WideToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 217 · prototype

```
void WideToBlob(dxc::DxcDllSupport & dllSupport,const std::wstring & val,IDxcBlobEncoding ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911217"></a>

## VerifyCompileOK

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 219 · prototype

```
void VerifyCompileOK(dxc::DxcDllSupport & dllSupport,LPCSTR pText,LPCWSTR pTargetProfile,LPCWSTR pArgs,IDxcBlob ** ppResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911218"></a>

## VerifyCompileOK

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 222 · prototype

```
void VerifyCompileOK(dxc::DxcDllSupport & dllSupport,LPCSTR pText,LPCWSTR pTargetProfile,std::vector<LPCWSTR> & args,IDxcBlob ** ppResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911219"></a>

## GetVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 226 · prototype

```
HRESULT GetVersion(dxc::DxcDllSupport & DllSupport,REFCLSID clsid,unsigned & Major,unsigned & Minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911220"></a>

## ParseTargetProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 228 · prototype

```
bool ParseTargetProfile(llvm::StringRef targetProfile,llvm::StringRef & outStage,unsigned & outMajor,unsigned & outMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911221"></a>

## VersionSupportInfo::VersionSupportInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 241 · prototype

```
VersionSupportInfo::VersionSupportInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1911222"></a>

## VersionSupportInfo::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 243 · prototype

```
void VersionSupportInfo::Initialize(dxc::DxcDllSupport & dllSupport)
```

Комментарий исходника

```
Initialize version info structure.  TODO: add device shader model support
```

<a id="sym-1911223"></a>

## VersionSupportInfo::SkipIRSensitiveTest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 245 · prototype

```
bool VersionSupportInfo::SkipIRSensitiveTest()
```

Комментарий исходника

```
Return true if IR sensitive test should be skipped, and log comment
```

<a id="sym-1911224"></a>

## VersionSupportInfo::SkipDxilVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 248 · prototype

```
bool VersionSupportInfo::SkipDxilVersion(unsigned major,unsigned minor)
```

Комментарий исходника

```
Return true if test requiring DXIL of given version should be skipped, and
log comment
```

<a id="sym-1911225"></a>

## VersionSupportInfo::SkipOutOfMemoryTest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/DxcTestUtils.h, строка 250 · prototype

```
bool VersionSupportInfo::SkipOutOfMemoryTest()
```

Комментарий исходника

```
Return true if out-of-memory test should be skipped, and log comment
```

<a id="sym-1911226"></a>

## strltrim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 120 · function

```
std::string strltrim(const std::string & value)
```

AST · строки 120–123

```
121 Объявляет — size_t first = value.find_first_not_of(whitespaceChars);
122 Возвращает first == string::npos ? value : value.substr(first)
```

<a id="sym-1911227"></a>

## strrtrim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 125 · function

```
std::string strrtrim(const std::string & value)
```

AST · строки 125–128

```
126 Объявляет — size_t last = value.find_last_not_of(whitespaceChars);
127 Возвращает last == string::npos ? value : value.substr(0, last + 1)
```

<a id="sym-1911228"></a>

## strtrim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 130 · function

```
std::string strtrim(const std::string & value)
```

AST · строки 130–132

```
131 Возвращает strltrim(strrtrim(value))
```

<a id="sym-1911229"></a>

## strstartswith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 134 · function

```
bool strstartswith(const std::string & value,const char * pattern)
```

AST · строки 134–141

```
135 Цикл — for (size_t i = 0;; ++i)
136   Если (pattern[i] == '\0')
137     Возвращает true
138   Если (i == value.size() || value[i] != pattern[i])
139     Возвращает false
```

<a id="sym-1911230"></a>

## strtok

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 144 · function

```
std::vector<std::string> strtok(const std::string & value,const char * delimiters=whitespaceChars)
```

AST · строки 144–159

```
145 Объявляет — size_t searchOffset = 0;
146 Объявляет — std::vector<std::string> tokens;
147 Цикл с условием — while (searchOffset != value.size())
148   Объявляет — size_t tokenStartIndex = value.find_first_not_of(delimiters, searchOffset);
149   Если (tokenStartIndex == std::string::npos)
150     Выходит из ближайшего цикла или switch — break;
151   Объявляет — size_t tokenEndIndex = value.find_first_of(delimiters, tokenStartIndex);
152   Если (tokenEndIndex == std::string::npos)
153     Записывает в tokenEndIndex значение value.size()
154   Вызывает tokens.emplace_back( value.substr(tokenStartIndex, tokenEndIndex - tokenStartIndex))
156   Записывает в searchOffset значение tokenEndIndex
158 Возвращает tokens
```

<a id="sym-1911231"></a>

## strtok

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 162 · function

```
std::vector<std::wstring> strtok(const std::wstring & value,const wchar_t * delimiters=wideWhitespaceChars)
```

AST · строки 162–178

```
164 Объявляет — size_t searchOffset = 0;
165 Объявляет — std::vector<std::wstring> tokens;
166 Цикл с условием — while (searchOffset != value.size())
167   Объявляет — size_t tokenStartIndex = value.find_first_not_of(delimiters, searchOffset);
168   Если (tokenStartIndex == std::string::npos)
169     Выходит из ближайшего цикла или switch — break;
170   Объявляет — size_t tokenEndIndex = value.find_first_of(delimiters, tokenStartIndex);
171   Если (tokenEndIndex == std::string::npos)
172     Записывает в tokenEndIndex значение value.size()
173   Вызывает tokens.emplace_back( value.substr(tokenStartIndex, tokenEndIndex - tokenStartIndex))
175   Записывает в searchOffset значение tokenEndIndex
177 Возвращает tokens
```

<a id="sym-1911232"></a>

## strreplace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 183 · function

```
void strreplace(const std::vector<std::string> & lookFors,const std::vector<std::string> & replacements,std::string & str)
```

AST · строки 183–217

```
186 Цикл — for (unsigned i = 0; i < lookFors.size(); ++i)
187   Объявляет — bool bOptional = false;
188   Объявляет — bool found = false;
189   Объявляет — size_t pos = 0;
190   Объявляет — LPCSTR pLookFor = lookFors[i].data();
191   Объявляет — size_t lookForLen = lookFors[i].size();
192   Если (pLookFor[0] == '?')
193     Записывает в bOptional значение true
194     Операция — pLookFor++
195     Операция — lookForLen--
197   Если (!pLookFor || !*pLookFor)
198     Переходит к следующей итерации — continue;
200   Цикл — for (;;)
201     Записывает в pos значение str.find(pLookFor, pos)
202     Если (pos == std::string::npos)
203       Выходит из ближайшего цикла или switch — break;
204     Записывает в found значение true
205     Вызывает str.replace(pos, lookForLen, replacements[i])
206     Обновляет pos операцией += с replacements[i].size()
208   Если (!bOptional)
209     Если (!found)
210       Вызывает WEX::Logging::Log::Comment(WEX::Common::String().Format( L"String not found: '%S' in text:\r\n%.*S", pLookFor, (unsigned)str.size(), str.data()))
214     Вызывает VERIFY_IS_TRUE(found)
```

<a id="sym-1911233"></a>

## hlsl_test::vFormatToWString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 221 · function

```
std::wstring hlsl_test::vFormatToWString(const wchar_t * fmt,va_list argptr)
```

AST · строки 221–235

```
222 Объявляет — std::wstring result;
223 Ветка препроцессора — #ifdef _WIN32
224   Объявляет — int len = _vscwprintf(fmt, argptr);
225   Вызывает result.resize(len + 1)
226   Вызывает vswprintf_s((wchar_t *)result.data(), len + 1, fmt, argptr)
227   Ветка препроцессора — #else
228     Объявляет — wchar_t fmtOut[1000];
229     Объявляет — int len = vswprintf(fmtOut, 1000, fmt, argptr);
230     Вызывает DXASSERT_LOCALVAR(len, len >= 0, "Too long formatted string in vFormatToWstring")
232     Записывает в result значение fmtOut
234 Возвращает result
```

<a id="sym-1911234"></a>

## hlsl_test::FormatToWString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 237 · function

```
std::wstring hlsl_test::FormatToWString(const wchar_t * fmt,...)
```

AST · строки 237–243

```
238 Объявляет — va_list args;
239 Вызывает va_start(args, fmt)
240 Объявляет — std::wstring result(vFormatToWString(fmt, args));
241 Вызывает va_end(args)
242 Возвращает result
```

<a id="sym-1911235"></a>

## hlsl_test::LogCommentFmt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 245 · function

```
void hlsl_test::LogCommentFmt(const wchar_t * fmt,...)
```

AST · строки 245–251

```
246 Объявляет — va_list args;
247 Вызывает va_start(args, fmt)
248 Объявляет — std::wstring buf(vFormatToWString(fmt, args));
249 Вызывает va_end(args)
250 Вызывает WEX::Logging::Log::Comment(buf.data())
```

<a id="sym-1911236"></a>

## hlsl_test::LogErrorFmt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 253 · function

```
void hlsl_test::LogErrorFmt(const wchar_t * fmt,...)
```

AST · строки 253–259

```
254 Объявляет — va_list args;
255 Вызывает va_start(args, fmt)
256 Объявляет — std::wstring buf(vFormatToWString(fmt, args));
257 Вызывает va_end(args)
258 Вызывает WEX::Logging::Log::Error(buf.data())
```

<a id="sym-1911237"></a>

## hlsl_test::GetPathToHlslDataFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 262 · function

```
std::wstring hlsl_test::GetPathToHlslDataFile(const wchar_t * relative,LPCWSTR paramName=HLSLDATAFILEPARAM,LPCWSTR defaultDataDir=DEFAULT_TEST_DIR)
```

AST · строки 262–288

```
265 Объявляет — WEX::TestExecution::SetVerifyOutput verifySettings( WEX::TestExecution::VerifyOutputSettings::LogOnlyFailures);
267 Объявляет — WEX::Common::String HlslDataDirValue;
268 Если (std::wstring(paramName).compare(HLSLDATAFILEPARAM) != 0)
271   Если (FAILED(WEX::TestExecution::RuntimeParameters::TryGetValue( paramName, HlslDataDirValue)))
273     Возвращает std::wstring()
274 Иначе
275   Если (FAILED(WEX::TestExecution::RuntimeParameters::TryGetValue( HLSLDATAFILEPARAM, HlslDataDirValue)))
277     Записывает в HlslDataDirValue значение defaultDataDir
280 Объявляет — wchar_t envPath[MAX_PATH];
281 Объявляет — wchar_t expanded[MAX_PATH];
282 Вызывает swprintf_s(envPath, _countof(envPath), L"%ls\\%ls", reinterpret_cast<const wchar_t *>(HlslDataDirValue.GetBuffer()), relative)
285 Вызывает VERIFY_WIN32_BOOL_SUCCEEDED( ExpandEnvironmentStringsW(envPath, expanded, _countof(expanded)))
287 Возвращает std::wstring(expanded)
```

<a id="sym-1911238"></a>

## hlsl_test::PathLooksAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 290 · function

```
bool hlsl_test::PathLooksAbsolute(LPCWSTR name)
```

AST · строки 290–297

```
292 Ветка препроцессора — #ifdef _WIN32
293   Возвращает name && *name && ((*name == L'\\') || (name[1] == L':'))
294   Ветка препроцессора — #else
295     Возвращает name && *name && (*name == L'/')
```

<a id="sym-1911239"></a>

## hlsl_test::HasRunLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 299 · function

```
bool hlsl_test::HasRunLine(std::string & line)
```

AST · строки 299–303

```
300 Объявляет — const char *delimiters = " ;/";
301 Объявляет — auto lineelems = strtok(line, delimiters);
302 Возвращает !lineelems.empty() && lineelems.front().compare("RUN:") == 0
```

<a id="sym-1911240"></a>

## hlsl_test::GetRunLines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 305 · function

```
std::vector<std::string> hlsl_test::GetRunLines(const LPCWSTR name)
```

AST · строки 305–333

```
306 Объявляет — const std::wstring path = PathLooksAbsolute(name) ? std::wstring(name) : hlsl_test::GetPathToHlslDataFile(name);
309 Ветка препроцессора — #ifdef _WIN32
310   Объявляет — std::ifstream infile(path);
311   Ветка препроцессора — #else
312     Объявляет — std::ifstream infile((CW2A(path.c_str())));
314 Если (infile.fail() || infile.bad())
315   Объявляет — std::wstring errMsg(L"Unable to read file ");
316   Обновляет errMsg операцией += с path
317   Вызывает WEX::Logging::Log::Error(errMsg.c_str())
318   Вызывает VERIFY_FAIL()
321 Объявляет — std::vector<std::string> runlines;
322 Объявляет — std::string line;
323 Объявляет — constexpr size_t runlinesize = 300;
324 Цикл с условием — while (std::getline(infile, line))
325   Если (!HasRunLine(line))
326     Переходит к следующей итерации — continue;
327   Объявляет — char runline[runlinesize];
328   Вызывает memset(runline, 0, runlinesize)
329   Вызывает memcpy(runline, line.c_str(), min(runlinesize, line.size()))
330   Вызывает runlines.emplace_back(runline)
332 Возвращает runlines
```

<a id="sym-1911241"></a>

## hlsl_test::GetFirstLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 335 · function

```
std::string hlsl_test::GetFirstLine(LPCWSTR name)
```

AST · строки 335–356

```
336 Объявляет — char firstLine[300];
337 Вызывает memset(firstLine, 0, sizeof(firstLine))
339 Объявляет — const std::wstring path = PathLooksAbsolute(name) ? std::wstring(name) : hlsl_test::GetPathToHlslDataFile(name);
342 Ветка препроцессора — #ifdef _WIN32
343   Объявляет — std::ifstream infile(path);
344   Ветка препроцессора — #else
345     Объявляет — std::ifstream infile((CW2A(path.c_str())));
347 Если (infile.bad())
348   Объявляет — std::wstring errMsg(L"Unable to read file ");
349   Обновляет errMsg операцией += с path
350   Вызывает WEX::Logging::Log::Error(errMsg.c_str())
351   Вызывает VERIFY_FAIL()
354 Вызывает infile.getline(firstLine, _countof(firstLine))
355 Возвращает firstLine
```

<a id="sym-1911242"></a>

## hlsl_test::CreateFileForReading

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 358 · function

```
HANDLE hlsl_test::CreateFileForReading(LPCWSTR path)
```

AST · строки 358–369

```
359 Объявляет — HANDLE sourceHandle = CreateFileW(path, GENERIC_READ, 0, 0, OPEN_EXISTING, 0, 0);
361 Если (sourceHandle == INVALID_HANDLE_VALUE)
362   Объявляет — DWORD err = GetLastError();
363   Объявляет — std::wstring errorMessage( FormatToWString(L"Unable to open file '%s', err=%u", path, err) .c_str());
366   Вызывает VERIFY_SUCCEEDED(HRESULT_FROM_WIN32(err), errorMessage.c_str())
368 Возвращает sourceHandle
```

<a id="sym-1911243"></a>

## hlsl_test::CreateNewFileForReadWrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 371 · function

```
HANDLE hlsl_test::CreateNewFileForReadWrite(LPCWSTR path)
```

AST · строки 371–382

```
372 Объявляет — HANDLE sourceHandle = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, 0, CREATE_ALWAYS, 0, 0);
374 Если (sourceHandle == INVALID_HANDLE_VALUE)
375   Объявляет — DWORD err = GetLastError();
376   Объявляет — std::wstring errorMessage( FormatToWString(L"Unable to create file '%s', err=%u", path, err) .c_str());
379   Вызывает VERIFY_SUCCEEDED(HRESULT_FROM_WIN32(err), errorMessage.c_str())
381 Возвращает sourceHandle
```

<a id="sym-1911244"></a>

## hlsl_test::IsStarMatchT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 387 · function

```
bool hlsl_test::IsStarMatchT(const TChar * pMask,size_t maskLen,const TChar * pName,size_t nameLen,TChar star)
```

AST · строки 387–414

```
390 Если (maskLen == 0 && nameLen == 0)
391   Возвращает true
393 Если (maskLen == 0 || nameLen == 0)
394   Возвращает false
397 Если (pMask[maskLen - 1] == star)
399   Если (maskLen == 1)
400     Возвращает true
402   Операция — --maskLen
403   Если (maskLen > nameLen)
404     Возвращает false
406   Возвращает 0 == memcmp(pMask, pName, sizeof(TChar) * maskLen)
407 Иначе
409   Если (nameLen != maskLen)
410     Возвращает false
412   Возвращает 0 == memcmp(pMask, pName, sizeof(TChar) * nameLen)
```

<a id="sym-1911245"></a>

## hlsl_test::IsStarMatchWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 416 · function

```
bool hlsl_test::IsStarMatchWide(const wchar_t * pMask,size_t maskLen,const wchar_t * pName,size_t nameLen)
```

AST · строки 416–419

```
418 Возвращает IsStarMatchT<wchar_t>(pMask, maskLen, pName, nameLen, L'*')
```

<a id="sym-1911246"></a>

## hlsl_test::GetTestParamBool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 421 · function

```
bool hlsl_test::GetTestParamBool(LPCWSTR name)
```

AST · строки 421–442

```
422 Объявляет — WEX::Common::String ParamValue;
423 Объявляет — WEX::Common::String NameValue;
424 Если (FAILED(WEX::TestExecution::RuntimeParameters::TryGetValue(name, ParamValue)))
426   Возвращает false
428 Если (ParamValue.IsEmpty())
429   Возвращает false
431 Если (0 == wcscmp(ParamValue, L"*"))
432   Возвращает true
434 Вызывает VERIFY_SUCCEEDED(WEX::TestExecution::RuntimeParameters::TryGetValue( L"TestName", NameValue))
436 Если (NameValue.IsEmpty())
437   Возвращает false
440 Возвращает hlsl_test::IsStarMatchWide(ParamValue, ParamValue.GetLength(), NameValue, NameValue.GetLength())
```

<a id="sym-1911247"></a>

## hlsl_test::GetTestParamUseWARP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 444 · function

```
bool hlsl_test::GetTestParamUseWARP(bool defaultVal)
```

AST · строки 444–455

```
445 Объявляет — WEX::Common::String AdapterValue;
446 Если (FAILED(WEX::TestExecution::RuntimeParameters::TryGetValue( L"Adapter", AdapterValue)))
448   Возвращает defaultVal
450 Если ((defaultVal && AdapterValue.IsEmpty()) || AdapterValue.CompareNoCase(L"WARP") == 0)
452   Возвращает true
454 Возвращает false
```

<a id="sym-1911248"></a>

## isdenorm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 461 · function

```
bool isdenorm(float f)
```

AST · строки 461–461

```
461 Возвращает FP_SUBNORMAL == std::fpclassify(f)
```

<a id="sym-1911249"></a>

## isdenorm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 465 · function

```
bool isdenorm(float f)
```

AST · строки 465–470

```
466 Возвращает (std::numeric_limits<float>::denorm_min() <= f && f < std::numeric_limits<float>::min()) || (-std::numeric_limits<float>::min() < f && f <= -std::numeric_limits<float>::denorm_min())
```

<a id="sym-1911250"></a>

## ifdenorm_flushf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 474 · function

```
float ifdenorm_flushf(float a)
```

AST · строки 474–476

```
475 Возвращает isdenorm(a) ? copysign(0.0f, a) : a
```

<a id="sym-1911251"></a>

## ifdenorm_flushf_eq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 478 · function

```
bool ifdenorm_flushf_eq(float a,float b)
```

AST · строки 478–480

```
479 Возвращает ifdenorm_flushf(a) == ifdenorm_flushf(b)
```

<a id="sym-1911252"></a>

## GetSign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 490 · function

```
bool GetSign(float x)
```

Возвращает результат std::signbit с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает std::signbit(x)
```

<a id="sym-1911253"></a>

## GetMantissa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 492 · function

```
int GetMantissa(float x)
```

AST · строки 492–495

```
493 Объявляет — int bits = reinterpret_cast<int &>(x);
494 Возвращает bits & 0x7fffff
```

<a id="sym-1911254"></a>

## GetExponent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 497 · function

```
int GetExponent(float x)
```

AST · строки 497–500

```
498 Объявляет — int bits = reinterpret_cast<int &>(x);
499 Возвращает (bits >> 23) & 0xff
```

<a id="sym-1911255"></a>

## isnanFloat16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 508 · function

```
bool isnanFloat16(uint16_t val)
```

AST · строки 508–511

```
509 Возвращает (val & FLOAT16_BIT_EXP) == FLOAT16_BIT_EXP && (val & FLOAT16_BIT_MANTISSA) != 0
```

<a id="sym-1911256"></a>

## ConvertFloat32ToFloat16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 514 · prototype

```
uint16_t ConvertFloat32ToFloat16(float val)
```

Комментарий исходника

```
These are defined in ShaderOpTest.cpp using DirectXPackedVector functions.
```

<a id="sym-1911257"></a>

## ConvertFloat16ToFloat32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 515 · prototype

```
float ConvertFloat16ToFloat32(uint16_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911258"></a>

## CompareFloatULP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 517 · function

```
bool CompareFloatULP(const float & fsrc,const float & fref,int ULPTolerance,hlsl::DXIL::Float32DenormMode mode=hlsl::DXIL::Float32DenormMode::Any)
```

AST · строки 517–537

```
520 Если (fsrc == fref)
521   Возвращает true
523 Если (std::isnan(fsrc))
524   Возвращает std::isnan(fref)
526 Если (mode == hlsl::DXIL::Float32DenormMode::Any)
529   Если (isdenorm(fref) && fsrc == 0 && std::signbit(fsrc) == std::signbit(fref))
530     Возвращает true
534 Объявляет — int diff = *((const DWORD *)&fsrc) - *((const DWORD *)&fref);
535 Объявляет — unsigned int uDiff = diff < 0 ? -diff : diff;
536 Возвращает uDiff <= (unsigned int)ULPTolerance
```

<a id="sym-1911259"></a>

## CompareFloatEpsilon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 539 · function

```
bool CompareFloatEpsilon(const float & fsrc,const float & fref,float epsilon,hlsl::DXIL::Float32DenormMode mode=hlsl::DXIL::Float32DenormMode::Any)
```

AST · строки 539–557

```
542 Если (fsrc == fref)
543   Возвращает true
545 Если (std::isnan(fsrc))
546   Возвращает std::isnan(fref)
548 Если (mode == hlsl::DXIL::Float32DenormMode::Any)
551   Если (isdenorm(fref) && fsrc == 0 && std::signbit(fsrc) == std::signbit(fref))
552     Возвращает true
556 Возвращает fabsf(fsrc - fref) < epsilon
```

<a id="sym-1911260"></a>

## CompareFloatRelativeEpsilon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 560 · function

```
bool CompareFloatRelativeEpsilon(const float & fsrc,const float & fref,int nRelativeExp,hlsl::DXIL::Float32DenormMode mode=hlsl::DXIL::Float32DenormMode::Any)
```

Возвращает результат CompareFloatULP с аргументами fsrc, fref, 23 - nRelativeExp, mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–564

```
563 Возвращает CompareFloatULP(fsrc, fref, 23 - nRelativeExp, mode)
```

<a id="sym-1911261"></a>

## CompareHalfULP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 566 · function

```
bool CompareHalfULP(const uint16_t & fsrc,const uint16_t & fref,float ULPTolerance)
```

AST · строки 566–576

```
568 Если (fsrc == fref)
569   Возвращает true
570 Если (isnanFloat16(fsrc))
571   Возвращает isnanFloat16(fref)
573 Объявляет — int diff = fsrc - fref;
574 Объявляет — unsigned int uDiff = diff < 0 ? -diff : diff;
575 Возвращает uDiff <= (unsigned int)ULPTolerance
```

<a id="sym-1911262"></a>

## CompareHalfEpsilon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 578 · function

```
bool CompareHalfEpsilon(const uint16_t & fsrc,const uint16_t & fref,float epsilon)
```

AST · строки 578–587

```
580 Если (fsrc == fref)
581   Возвращает true
582 Если (isnanFloat16(fsrc))
583   Возвращает isnanFloat16(fref)
584 Объявляет — float src_f32 = ConvertFloat16ToFloat32(fsrc);
585 Объявляет — float ref_f32 = ConvertFloat16ToFloat32(fref);
586 Возвращает std::abs(src_f32 - ref_f32) < epsilon
```

<a id="sym-1911263"></a>

## CompareHalfRelativeEpsilon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 589 · function

```
bool CompareHalfRelativeEpsilon(const uint16_t & fsrc,const uint16_t & fref,int nRelativeExp)
```

AST · строки 589–592

```
591 Возвращает CompareHalfULP(fsrc, fref, (float)(10 - nRelativeExp))
```

<a id="sym-1911264"></a>

## GetByteSizeForFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/HlslTestUtils.h, строка 597 · function

```
UINT GetByteSizeForFormat(DXGI_FORMAT value)
```

AST · строки 597–735

```
598 Выбор ветви — switch (value)
599   Ветка DXGI_FORMAT_R32G32B32A32_TYPELESS
600     Возвращает 16
601   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
602     Возвращает 16
603   Ветка DXGI_FORMAT_R32G32B32A32_UINT
604     Возвращает 16
605   Ветка DXGI_FORMAT_R32G32B32A32_SINT
606     Возвращает 16
607   Ветка DXGI_FORMAT_R32G32B32_TYPELESS
608     Возвращает 12
609   Ветка DXGI_FORMAT_R32G32B32_FLOAT
610     Возвращает 12
611   Ветка DXGI_FORMAT_R32G32B32_UINT
612     Возвращает 12
613   Ветка DXGI_FORMAT_R32G32B32_SINT
614     Возвращает 12
615   Ветка DXGI_FORMAT_R16G16B16A16_TYPELESS
616     Возвращает 8
617   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
618     Возвращает 8
619   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
620     Возвращает 8
621   Ветка DXGI_FORMAT_R16G16B16A16_UINT
622     Возвращает 8
623   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
624     Возвращает 8
625   Ветка DXGI_FORMAT_R16G16B16A16_SINT
626     Возвращает 8
627   Ветка DXGI_FORMAT_R32G32_TYPELESS
628     Возвращает 8
629   Ветка DXGI_FORMAT_R32G32_FLOAT
630     Возвращает 8
631   Ветка DXGI_FORMAT_R32G32_UINT
632     Возвращает 8
633   Ветка DXGI_FORMAT_R32G32_SINT
634     Возвращает 8
635   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
636     Возвращает 8
637   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
638     Возвращает 4
639   Ветка DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
640     Возвращает 4
641   Ветка DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
642     Возвращает 4
643   Ветка DXGI_FORMAT_R10G10B10A2_TYPELESS
644     Возвращает 4
645   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
646     Возвращает 4
647   Ветка DXGI_FORMAT_R10G10B10A2_UINT
648     Возвращает 4
649   Ветка DXGI_FORMAT_R11G11B10_FLOAT
650     Возвращает 4
651   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
652     Возвращает 4
653   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
654     Возвращает 4
655   Ветка DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
656     Возвращает 4
657   Ветка DXGI_FORMAT_R8G8B8A8_UINT
658     Возвращает 4
659   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
660     Возвращает 4
661   Ветка DXGI_FORMAT_R8G8B8A8_SINT
662     Возвращает 4
663   Ветка DXGI_FORMAT_R16G16_TYPELESS
664     Возвращает 4
665   Ветка DXGI_FORMAT_R16G16_FLOAT
666     Возвращает 4
667   Ветка DXGI_FORMAT_R16G16_UNORM
668     Возвращает 4
669   Ветка DXGI_FORMAT_R16G16_UINT
670     Возвращает 4
671   Ветка DXGI_FORMAT_R16G16_SNORM
672     Возвращает 4
673   Ветка DXGI_FORMAT_R16G16_SINT
674     Возвращает 4
675   Ветка DXGI_FORMAT_R32_TYPELESS
676     Возвращает 4
677   Ветка DXGI_FORMAT_D32_FLOAT
678     Возвращает 4
679   Ветка DXGI_FORMAT_R32_FLOAT
680     Возвращает 4
681   Ветка DXGI_FORMAT_R32_UINT
682     Возвращает 4
683   Ветка DXGI_FORMAT_R32_SINT
684     Возвращает 4
685   Ветка DXGI_FORMAT_R24G8_TYPELESS
686     Возвращает 4
687   Ветка DXGI_FORMAT_D24_UNORM_S8_UINT
688     Возвращает 4
689   Ветка DXGI_FORMAT_R24_UNORM_X8_TYPELESS
690     Возвращает 4
691   Ветка DXGI_FORMAT_X24_TYPELESS_G8_UINT
692     Возвращает 4
693   Ветка DXGI_FORMAT_R8G8_TYPELESS
694     Возвращает 2
695   Ветка DXGI_FORMAT_R8G8_UNORM
696     Возвращает 2
697   Ветка DXGI_FORMAT_R8G8_UINT
698     Возвращает 2
699   Ветка DXGI_FORMAT_R8G8_SNORM
700     Возвращает 2
701   Ветка DXGI_FORMAT_R8G8_SINT
702     Возвращает 2
703   Ветка DXGI_FORMAT_R16_TYPELESS
704     Возвращает 2
705   Ветка DXGI_FORMAT_R16_FLOAT
706     Возвращает 2
707   Ветка DXGI_FORMAT_D16_UNORM
708     Возвращает 2
709   Ветка DXGI_FORMAT_R16_UNORM
710     Возвращает 2
711   Ветка DXGI_FORMAT_R16_UINT
712     Возвращает 2
713   Ветка DXGI_FORMAT_R16_SNORM
714     Возвращает 2
715   Ветка DXGI_FORMAT_R16_SINT
716     Возвращает 2
717   Ветка DXGI_FORMAT_R8_TYPELESS
718     Возвращает 1
719   Ветка DXGI_FORMAT_R8_UNORM
720     Возвращает 1
721   Ветка DXGI_FORMAT_R8_UINT
722     Возвращает 1
723   Ветка DXGI_FORMAT_R8_SNORM
724     Возвращает 1
725   Ветка DXGI_FORMAT_R8_SINT
726     Возвращает 1
727   Ветка DXGI_FORMAT_A8_UNORM
728     Возвращает 1
729   Ветка DXGI_FORMAT_R1_UNORM
730     Возвращает 1
731   Ветка default
732     Вызывает VERIFY_FAILED(E_INVALIDARG)
733     Возвращает 0
```

<a id="sym-1911265"></a>

## hlsl::dump::DumpRuntimeData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 22 · prototype

```
void hlsl::dump::DumpRuntimeData(const RDAT::DxilRuntimeData & RDAT,DumpContext & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911266"></a>

## hlsl::dump::DumpRecordTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 24 · prototype

```
void hlsl::dump::DumpRecordTable(const RDAT::RDATContext & ctx,DumpContext & d,const char * tableName,const RDAT::TableReader & table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911267"></a>

## hlsl::dump::DumpRecordTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 27 · prototype

```
void hlsl::dump::DumpRecordTableEntry(const RDAT::RDATContext & ctx,DumpContext & d,uint32_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911268"></a>

## hlsl::dump::RecordDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 32 · prototype

```
void hlsl::dump::RecordDumper::Dump(const hlsl::RDAT::RDATContext & ctx,DumpContext & d) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1911269"></a>

## hlsl::dump::DumpWithBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 38 · function

```
void hlsl::dump::DumpWithBase(const hlsl::RDAT::RDATContext & ctx,DumpContext & d,const _RecordType * pRecord)
```

AST · строки 38–41

```
40 Вызывает static_cast<const RecordDumper<_RecordType> *>(pRecord)->Dump(ctx, d)
```

<a id="sym-1911270"></a>

## hlsl::dump::RecordRefDumper::RecordRefDumper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 46 · function

```
hlsl::dump::RecordRefDumper::RecordRefDumper(uint32_t index)
```

Выполняет присваивание this->Index из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в this->Index значение index
```

<a id="sym-1911271"></a>

## hlsl::dump::RecordRefDumper::TypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 48 · function

```
const char * hlsl::dump::RecordRefDumper::TypeName(const hlsl::RDAT::RDATContext & ctx) const
```

AST · строки 48–56

```
49 Если (const char *name = RecordRefDumper<_DumpTy>(this->Index).TypeNameDerived(ctx))
51   Возвращает name
52 Объявляет — RecordRef<_DumpTy> rr = {this->Index};
53 Если (rr.Get(ctx))
54   Возвращает RecordTraits<_DumpTy>::TypeName()
55 Возвращает nullptr
```

<a id="sym-1911272"></a>

## hlsl::dump::RecordRefDumper::Dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 58 · function

```
void hlsl::dump::RecordRefDumper::Dump(const hlsl::RDAT::RDATContext & ctx,DumpContext & d) const
```

AST · строки 58–64

```
59 Объявляет — RecordRefDumper<_DumpTy> rrDumper(this->Index);
60 Если (const _DumpTy *ptr = rrDumper.Get(ctx))
61   Вызывает static_cast<const RecordDumper<_DumpTy> *>(ptr)->Dump(ctx, d)
62   Вызывает rrDumper.DumpDerived(ctx, d)
```

<a id="sym-1911273"></a>

## hlsl::dump::RecordRefDumper::TypeNameDerived

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 66 · function

```
const char * hlsl::dump::RecordRefDumper::TypeNameDerived(const hlsl::RDAT::RDATContext & ctx) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–68

```
67 Возвращает nullptr
```

<a id="sym-1911274"></a>

## hlsl::dump::RecordRefDumper::DumpDerived

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 69 · function

```
void hlsl::dump::RecordRefDumper::DumpDerived(const hlsl::RDAT::RDATContext & ctx,DumpContext & d) const
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1911275"></a>

## hlsl::dump::DumpRecordValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 73 · prototype

```
void hlsl::dump::DumpRecordValue(const hlsl::RDAT::RDATContext & ctx,DumpContext & d,const char * tyName,const char * memberName,const _T * memberPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911276"></a>

## hlsl::dump::DumpRecordRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 78 · prototype

```
void hlsl::dump::DumpRecordRef(const hlsl::RDAT::RDATContext & ctx,DumpContext & d,const char * tyName,const char * memberName,hlsl::RDAT::RecordRef<_T> rr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911277"></a>

## hlsl::dump::DumpRecordArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 83 · prototype

```
void hlsl::dump::DumpRecordArrayRef(const hlsl::RDAT::RDATContext & ctx,DumpContext & d,const char * tyName,const char * memberName,hlsl::RDAT::RecordArrayRef<_T> rar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911278"></a>

## hlsl::dump::DumpStringArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 87 · prototype

```
void hlsl::dump::DumpStringArray(const hlsl::RDAT::RDATContext & ctx,DumpContext & d,const char * memberName,hlsl::RDAT::RDATStringArray sa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911279"></a>

## hlsl::dump::DumpIndexArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 90 · prototype

```
void hlsl::dump::DumpIndexArray(const hlsl::RDAT::RDATContext & ctx,DumpContext & d,const char * memberName,uint32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911280"></a>

## hlsl::dump::DumpBytesRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 93 · prototype

```
void hlsl::dump::DumpBytesRef(const hlsl::RDAT::RDATContext & ctx,DumpContext & d,const char * memberName,hlsl::RDAT::BytesRef bytesRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911281"></a>

## hlsl::dump::DumpValueArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/RDATDumper.h, строка 97 · prototype

```
void hlsl::dump::DumpValueArray(DumpContext & d,const char * memberName,const char * typeName,const void * valueArray,unsigned arraySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911282"></a>

## moduleSetup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 99 · prototype

```
bool moduleSetup()
```

Комментарий исходника

```
gtest lacks any module setup/cleanup. These functions are called by the
main() function before and after tests are run. This approximates the
behavior.
```

<a id="sym-1911283"></a>

## moduleTeardown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 100 · prototype

```
bool moduleTeardown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1911284"></a>

## ExpandEnvironmentStringsW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 109 · function

```
DWORD ExpandEnvironmentStringsW(LPCWSTR lpSrc,LPWSTR lpDst,DWORD nSize)
```

AST · строки 109–125

```
111 Объявляет — unsigned i;
112 Объявляет — bool wasSlash = false;
113 Цикл — for (i = 0; i < nSize && *lpSrc; i++, lpSrc++)
114   Если (*lpSrc == L'\\' || *lpSrc == L'/')
115     Если (!wasSlash)
116       Записывает в *lpDst++ значение L'/'
117     Записывает в wasSlash значение true
118   Иначе
119     Записывает в *lpDst++ значение *lpSrc
120     Записывает в wasSlash значение false
123 Записывает в *lpDst значение L'\0'
124 Возвращает i
```

<a id="sym-1911285"></a>

## WEX::Common::String::String

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 138 · prototype

```
WEX::Common::String::String()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1911286"></a>

## WEX::Common::String::String

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 139 · function

```
WEX::Common::String::String(const wchar_t * S)
```

AST · строки 139–139

```
139 Инициализирует — : std::wstring(S)
139 Пустое тело функции.
```

<a id="sym-1911287"></a>

## WEX::Common::String::GetLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 140 · function

```
size_t WEX::Common::String::GetLength()
```

Возвращает результат length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает length()
```

<a id="sym-1911288"></a>

## WEX::Common::String::IsEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 141 · function

```
bool WEX::Common::String::IsEmpty()
```

Возвращает результат empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает empty()
```

<a id="sym-1911289"></a>

## WEX::Common::String::CompareNoCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 142 · function

```
int WEX::Common::String::CompareNoCase(std::wstring str) const
```

AST · строки 142–145

```
143 Возвращает -1
144 Вызывает assert(!"unimplemented")
```

<a id="sym-1911290"></a>

## WEX::Common::String::operator const wchar_t*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 146 · function

```
WEX::Common::String::operator const wchar_t*()
```

Возвращает результат c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 146–146

```
146 Возвращает c_str()
```

<a id="sym-1911291"></a>

## WEX::Common::String::GetBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 147 · function

```
const wchar_t * WEX::Common::String::GetBuffer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 147–147

```
147 Возвращает *this
```

<a id="sym-1911292"></a>

## WEX::Common::String::Format

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 148 · function

```
wchar_t * WEX::Common::String::Format(const wchar_t * fmt,...)
```

AST · строки 148–155

```
149 Объявляет — static wchar_t msg[512];
150 Объявляет — va_list args;
151 Вызывает va_start(args, fmt)
152 Вызывает vswprintf(msg, 512, fmt, args)
153 Вызывает va_end(args)
154 Возвращает msg
```

<a id="sym-1911293"></a>

## WEX::TestExecution::SetVerifyOutput::SetVerifyOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 162 · function

```
WEX::TestExecution::SetVerifyOutput::SetVerifyOutput(VerifyOutputSettings)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1911294"></a>

## WEX::TestExecution::DisableVerifyExceptions::DisableVerifyExceptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 166 · function

```
WEX::TestExecution::DisableVerifyExceptions::DisableVerifyExceptions()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1911295"></a>

## WEX::TestExecution::RuntimeParameters::TryGetValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 169 · prototype

```
HRESULT WEX::TestExecution::RuntimeParameters::TryGetValue(const wchar_t * param,Common::String & retStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911296"></a>

## WEX::Logging::Log::StartGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 174 · function

```
void WEX::Logging::Log::StartGroup(const wchar_t * name)
```

AST · строки 174–176

```
175 Вызывает wprintf(L"BEGIN TEST(S): <%ls>\n", name)
```

<a id="sym-1911297"></a>

## WEX::Logging::Log::EndGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 177 · function

```
void WEX::Logging::Log::EndGroup(const wchar_t * name)
```

AST · строки 177–179

```
178 Вызывает wprintf(L"END TEST(S): <%ls>\n", name)
```

<a id="sym-1911298"></a>

## WEX::Logging::Log::Comment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 180 · function

```
void WEX::Logging::Log::Comment(const wchar_t * msg)
```

AST · строки 180–183

```
181 Вызывает fputws(msg, stdout)
182 Вызывает fputwc(L'\n', stdout)
```

<a id="sym-1911299"></a>

## WEX::Logging::Log::Error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Test/WEXAdapter.h, строка 184 · function

```
void WEX::Logging::Log::Error(const wchar_t * msg)
```

AST · строки 184–188

```
185 Вызывает fputws(msg, stderr)
186 Вызывает fputwc(L'\n', stderr)
187 Вызывает ADD_FAILURE()
```

<a id="sym-1911300"></a>

## DECLARE_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 368 · prototype

```
DECLARE_HANDLE(HINSTANCE)
```

[Одноимённые определения макроса](macros.md#macro-320)

<a id="sym-1911301"></a>

## IsEqualGUID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 402 · function

```
bool IsEqualGUID(REFGUID rguid1,REFGUID rguid2)
```

AST · строки 402–408

```
404 Если (&rguid1 == &rguid2)
405   Возвращает true
407 Возвращает !memcmp(&rguid1, &rguid2, sizeof(GUID))
```

<a id="sym-1911302"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 410 · function

```
bool operator ==(REFGUID guidOne,REFGUID guidOther)
```

AST · строки 410–412

```
411 Возвращает !!IsEqualGUID(guidOne, guidOther)
```

<a id="sym-1911303"></a>

## operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 414 · function

```
bool operator !=(REFGUID guidOne,REFGUID guidOther)
```

AST · строки 414–416

```
415 Возвращает !(guidOne == guidOther)
```

<a id="sym-1911304"></a>

## IsEqualIID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 418 · function

```
bool IsEqualIID(REFIID riid1,REFIID riid2)
```

Возвращает результат IsEqualGUID с аргументами riid1, riid2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает IsEqualGUID(riid1, riid2)
```

<a id="sym-1911305"></a>

## IsEqualCLSID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 422 · function

```
bool IsEqualCLSID(REFCLSID rclsid1,REFCLSID rclsid2)
```

Возвращает результат IsEqualGUID с аргументами rclsid1, rclsid2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–424

```
423 Возвращает IsEqualGUID(rclsid1, rclsid2)
```

<a id="sym-1911306"></a>

## nybble_from_hex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 506 · function

```
uint8_t nybble_from_hex(char c)
```

AST · строки 506–513

```
507 Возвращает ((c >= '0' && c <= '9') ? (c - '0') : ((c >= 'a' && c <= 'f') ? (c - 'a' + 10) : ((c >= 'A' && c <= 'F') ? (c - 'A' + 10) : /* Should be an error */ -1)))
```

<a id="sym-1911307"></a>

## byte_from_hex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 515 · function

```
uint8_t byte_from_hex(char c1,char c2)
```

AST · строки 515–517

```
516 Возвращает nybble_from_hex(c1) << 4 | nybble_from_hex(c2)
```

<a id="sym-1911308"></a>

## byte_from_hexstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 519 · function

```
uint8_t byte_from_hexstr(const char str[2])
```

AST · строки 519–521

```
520 Возвращает nybble_from_hex(str[0]) << 4 | nybble_from_hex(str[1])
```

<a id="sym-1911309"></a>

## guid_from_string

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 523 · function

```
GUID guid_from_string(const char str[37])
```

AST · строки 523–538

```
524 Возвращает GUID{static_cast<uint32_t>(byte_from_hexstr(str)) << 24 | static_cast<uint32_t>(byte_from_hexstr(str + 2)) << 16 | static_cast<uint32_t>(byte_from_hexstr(str + 4)) << 8 | byte_from_hexstr(str + 6), static_cast<uint16_t>( static_cast<uint16_t>(byte_from_hexstr(str + 9)) << 8 | byte_from_hexstr(str + 11)), static_cast<uint16_t>( static_cast<uint16_t>(byte_from_hexstr(str + 14)) << 8 | byte_from_hexstr(str + 16)), {byte_from_hexstr(str + 19), byte_from_hexstr(str + 21), byte_from_hexstr(str + 24), byte_from_hexstr(str + 26), byte_from_hexstr(str + 28), byte_from_hexstr(str + 30), byte_from_hexstr(str + 32), byte_from_hexstr(str + 34)}}
```

<a id="sym-1911310"></a>

## __emulated_uuidof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 540 · prototype

```
GUID __emulated_uuidof()
```

Реализация для этой записи пока не установлена.

<a id="sym-1911311"></a>

## IID_PPV_ARGS_Helper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 566 · function

```
void ** IID_PPV_ARGS_Helper(T ** pp)
```

AST · строки 566–568

```
567 Возвращает reinterpret_cast<void **>(pp)
```

<a id="sym-1911312"></a>

## IUnknown::IUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 585 · function

```
IUnknown::IUnknown()
```

AST · строки 585–585

```
585 Пустое тело функции.
```

<a id="sym-1911313"></a>

## IUnknown::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 586 · prototype

```
HRESULT IUnknown::QueryInterface(REFIID riid,void ** ppvObject)
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911314"></a>

## IUnknown::AddRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 587 · prototype

```
ULONG IUnknown::AddRef()
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911315"></a>

## IUnknown::Release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 588 · prototype

```
ULONG IUnknown::Release()
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911316"></a>

## IUnknown::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 589 · function

```
HRESULT IUnknown::QueryInterface(Q ** pp)
```

AST · строки 589–591

```
590 Возвращает QueryInterface(__uuidof(Q), (void **)pp)
```

<a id="sym-1911317"></a>

## IMalloc::Alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 599 · prototype

```
void * IMalloc::Alloc(SIZE_T size)
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911318"></a>

## IMalloc::Realloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 600 · prototype

```
void * IMalloc::Realloc(void * ptr,SIZE_T size)
```

Явное объявление · строки 600–600

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911319"></a>

## IMalloc::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 601 · prototype

```
void IMalloc::Free(void * ptr)
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911320"></a>

## IMalloc::GetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 602 · prototype

```
SIZE_T IMalloc::GetSize(void * pv)
```

Явное объявление · строки 602–602

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911321"></a>

## IMalloc::DidAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 603 · prototype

```
int IMalloc::DidAlloc(void * pv)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911322"></a>

## IMalloc::HeapMinimize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 604 · prototype

```
void IMalloc::HeapMinimize(void)
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911323"></a>

## ISequentialStream::Read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 609 · prototype

```
HRESULT ISequentialStream::Read(void * pv,ULONG cb,ULONG * pcbRead)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911324"></a>

## ISequentialStream::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 610 · prototype

```
HRESULT ISequentialStream::Write(const void * pv,ULONG cb,ULONG * pcbWritten)
```

Явное объявление · строки 610–610

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911325"></a>

## IStream::Seek

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 615 · prototype

```
HRESULT IStream::Seek(LARGE_INTEGER dlibMove,DWORD dwOrigin,ULARGE_INTEGER * plibNewPosition)
```

Явное объявление · строки 615–615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911326"></a>

## IStream::SetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 617 · prototype

```
HRESULT IStream::SetSize(ULARGE_INTEGER libNewSize)
```

Явное объявление · строки 617–617

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911327"></a>

## IStream::CopyTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 618 · prototype

```
HRESULT IStream::CopyTo(IStream * pstm,ULARGE_INTEGER cb,ULARGE_INTEGER * pcbRead,ULARGE_INTEGER * pcbWritten)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911328"></a>

## IStream::Commit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 622 · prototype

```
HRESULT IStream::Commit(DWORD grfCommitFlags)
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911329"></a>

## IStream::Revert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 624 · prototype

```
HRESULT IStream::Revert(void)
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911330"></a>

## IStream::LockRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 626 · prototype

```
HRESULT IStream::LockRegion(ULARGE_INTEGER libOffset,ULARGE_INTEGER cb,DWORD dwLockType)
```

Явное объявление · строки 626–626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911331"></a>

## IStream::UnlockRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 629 · prototype

```
HRESULT IStream::UnlockRegion(ULARGE_INTEGER libOffset,ULARGE_INTEGER cb,DWORD dwLockType)
```

Явное объявление · строки 629–629

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911332"></a>

## IStream::Stat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 632 · prototype

```
HRESULT IStream::Stat(STATSTG * pstatstg,DWORD grfStatFlag)
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911333"></a>

## IStream::Clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 634 · prototype

```
HRESULT IStream::Clone(IStream ** ppstm)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911334"></a>

## CAllocator::Reallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 648 · prototype

```
void * CAllocator::Reallocate(void * p,size_t nBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911335"></a>

## CAllocator::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 649 · prototype

```
void * CAllocator::Allocate(size_t nBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911336"></a>

## CAllocator::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 650 · prototype

```
void CAllocator::Free(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911337"></a>

## CComPtrBase::CComPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 655 · function

```
CComPtrBase::CComPtrBase()
```

Выполняет присваивание p из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 655–655

```
655 Записывает в p значение nullptr
```

<a id="sym-1911338"></a>

## CComPtrBase::CComPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 656 · function

```
CComPtrBase::CComPtrBase(T * lp)
```

AST · строки 656–660

```
657 Записывает в p значение lp
658 Если (p != nullptr)
659   Вызывает p->AddRef()
```

<a id="sym-1911339"></a>

## CComPtrBase::Swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 661 · function

```
void CComPtrBase::Swap(CComPtrBase & other)
```

AST · строки 661–665

```
662 Объявляет — T *pTemp = p;
663 Записывает в p значение other.p
664 Записывает в other.p значение pTemp
```

<a id="sym-1911340"></a>

## CComPtrBase::~CComPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 668 · function

```
CComPtrBase::~CComPtrBase()
```

AST · строки 668–673

```
669 Если (p)
670   Вызывает p->Release()
671   Записывает в p значение nullptr
```

<a id="sym-1911341"></a>

## CComPtrBase::operator T*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 674 · function

```
CComPtrBase::operator T*() const
```

Границы Ctags · строки 674–674

```
674 Возвращает p
```

<a id="sym-1911342"></a>

## CComPtrBase::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 675 · function

```
T & CComPtrBase::operator *() const
```

Границы Ctags · строки 675–675

```
675 Возвращает *p
```

<a id="sym-1911343"></a>

## CComPtrBase::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 676 · function

```
T * CComPtrBase::operator ->() const
```

AST · строки 676–676

```
676 Возвращает p
```

<a id="sym-1911344"></a>

## CComPtrBase::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 677 · function

```
T ** CComPtrBase::operator &()
```

AST · строки 677–680

```
678 Вызывает assert(p == nullptr)
679 Возвращает &p
```

<a id="sym-1911345"></a>

## CComPtrBase::operator !

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 681 · function

```
bool CComPtrBase::operator !() const
```

AST · строки 681–681

```
681 Возвращает (p == nullptr)
```

<a id="sym-1911346"></a>

## CComPtrBase::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 682 · function

```
bool CComPtrBase::operator <(T * pT) const
```

Результат определяет оператор < для левого операнда p и правого операнда pT.

AST · строки 682–682

```
682 Возвращает p < pT
```

<a id="sym-1911347"></a>

## CComPtrBase::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 683 · function

```
bool CComPtrBase::operator !=(T * pT) const
```

AST · строки 683–683

```
683 Возвращает !operator==(pT)
```

<a id="sym-1911348"></a>

## CComPtrBase::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 684 · function

```
bool CComPtrBase::operator ==(T * pT) const
```

Результат определяет оператор == для левого операнда p и правого операнда pT.

AST · строки 684–684

```
684 Возвращает p == pT
```

<a id="sym-1911349"></a>

## CComPtrBase::Release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 687 · function

```
void CComPtrBase::Release()
```

AST · строки 687–693

```
688 Объявляет — T *pTemp = p;
689 Если (pTemp)
690   Записывает в p значение nullptr
691   Вызывает pTemp->Release()
```

<a id="sym-1911350"></a>

## CComPtrBase::Attach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 696 · function

```
void CComPtrBase::Attach(T * p2)
```

AST · строки 696–706

```
697 Если (p)
698   Объявляет — ULONG ref = p->Release();
699   Операция — (void)(ref)
703   Вызывает assert(ref != 0 || p2 != p)
705 Записывает в p значение p2
```

<a id="sym-1911351"></a>

## CComPtrBase::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 709 · function

```
T * CComPtrBase::Detach()
```

AST · строки 709–713

```
710 Объявляет — T *pt = p;
711 Записывает в p значение nullptr
712 Возвращает pt
```

<a id="sym-1911352"></a>

## CComPtrBase::CopyTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 715 · function

```
HRESULT CComPtrBase::CopyTo(T ** ppT)
```

AST · строки 715–723

```
716 Вызывает assert(ppT != nullptr)
717 Если (ppT == nullptr)
718   Возвращает E_POINTER
719 Записывает в *ppT значение p
720 Если (p)
721   Вызывает p->AddRef()
722 Возвращает S_OK
```

<a id="sym-1911353"></a>

## CComPtrBase::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 725 · function

```
HRESULT CComPtrBase::QueryInterface(Q ** pp) const
```

AST · строки 725–728

```
726 Вызывает assert(pp != nullptr)
727 Возвращает p->QueryInterface(__uuidof(Q), (void **)pp)
```

<a id="sym-1911354"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 735 · function

```
CComPtr::CComPtr()
```

AST · строки 735–735

```
735 Пустое тело функции.
```

<a id="sym-1911355"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 736 · function

```
CComPtr::CComPtr(T * lp)
```

AST · строки 736–736

```
736 Инициализирует — : CComPtrBase<T>(lp)
736 Пустое тело функции.
```

<a id="sym-1911356"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 737 · function

```
CComPtr::CComPtr(const CComPtr<T> & lp)
```

AST · строки 737–737

```
737 Инициализирует — : CComPtrBase<T>(lp.p)
737 Пустое тело функции.
```

<a id="sym-1911357"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 738 · function

```
T * CComPtr::operator =(T * lp)
```

AST · строки 738–743

```
739 Если (*this != lp)
740   Вызывает CComPtr(lp).Swap(*this)
742 Возвращает *this
```

<a id="sym-1911358"></a>

## CComPtr::IsEqualObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 745 · function

```
bool CComPtr::IsEqualObject(IUnknown * pOther)
```

AST · строки 745–757

```
746 Если (this->p == nullptr && pOther == nullptr)
747   Возвращает true
749 Если (this->p == nullptr || pOther == nullptr)
750   Возвращает false
752 Объявляет — CComPtr<IUnknown> punk1;
753 Объявляет — CComPtr<IUnknown> punk2;
754 Вызывает this->p->QueryInterface(__uuidof(IUnknown), (void **)&punk1)
755 Вызывает pOther->QueryInterface(__uuidof(IUnknown), (void **)&punk2)
756 Возвращает punk1 == punk2
```

<a id="sym-1911359"></a>

## CComPtr::ComPtrAssign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 759 · function

```
void CComPtr::ComPtrAssign(IUnknown ** pp,IUnknown * lp,REFIID riid)
```

AST · строки 759–765

```
760 Объявляет — IUnknown *pTemp = *pp;
761 Если (lp == nullptr || FAILED(lp->QueryInterface(riid, (void **)pp)))
762   Записывает в *pp значение nullptr
763 Если (pTemp)
764   Вызывает pTemp->Release()
```

<a id="sym-1911360"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 767 · function

```
T * CComPtr::operator =(const CComPtr<Q> & lp)
```

AST · строки 767–772

```
768 Если (!this->IsEqualObject(lp))
769   Вызывает ComPtrAssign((IUnknown **)&this->p, lp, __uuidof(T))
771 Возвращает *this
```

<a id="sym-1911361"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 780 · function

```
CComPtr::CComPtr(const CComPtr<Q> & lp)
```

AST · строки 780–780

```
780 Инициализирует — : CComPtrBase<T>(lp.p)
780 Пустое тело функции.
```

<a id="sym-1911362"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 782 · function

```
T * CComPtr::operator =(const CComPtr<T> & lp)
```

AST · строки 782–787

```
783 Если (*this != lp)
784   Вызывает CComPtr(lp).Swap(*this)
786 Возвращает *this
```

<a id="sym-1911363"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 789 · function

```
CComPtr::CComPtr(CComPtr<T> && lp)
```

AST · строки 789–789

```
789 Инициализирует — : CComPtrBase<T>()
789 Вызывает lp.Swap(*this)
```

<a id="sym-1911364"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 791 · function

```
T * CComPtr::operator =(CComPtr<T> && lp)
```

AST · строки 791–796

```
792 Если (*this != lp)
793   Вызывает CComPtr(static_cast<CComPtr &&>(lp)).Swap(*this)
795 Возвращает *this
```

<a id="sym-1911365"></a>

## CSimpleArray::Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 801 · function

```
bool CSimpleArray::Add(const T & t)
```

AST · строки 801–804

```
802 Вызывает this->push_back(t)
803 Возвращает true
```

<a id="sym-1911366"></a>

## CSimpleArray::GetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 805 · function

```
int CSimpleArray::GetSize()
```

Возвращает результат this->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–805

```
805 Возвращает this->size()
```

<a id="sym-1911367"></a>

## CSimpleArray::GetData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 806 · function

```
T * CSimpleArray::GetData()
```

Возвращает результат this->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает this->data()
```

<a id="sym-1911368"></a>

## CSimpleArray::RemoveAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 807 · function

```
void CSimpleArray::RemoveAll()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 807–807

```
807 Вызывает this->clear()
```

<a id="sym-1911369"></a>

## CHeapPtrBase::CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 812 · function

```
CHeapPtrBase::CHeapPtrBase()
```

AST · строки 812–812

```
812 Инициализирует — : m_pData(NULL)
812 Пустое тело функции.
```

<a id="sym-1911370"></a>

## CHeapPtrBase::CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 813 · function

```
CHeapPtrBase::CHeapPtrBase(CHeapPtrBase<T,Allocator> & p)
```

AST · строки 813–815

```
814 Записывает в m_pData значение p.Detach()
```

<a id="sym-1911371"></a>

## CHeapPtrBase::CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 816 · function

```
CHeapPtrBase::CHeapPtrBase(T * pData)
```

AST · строки 816–816

```
816 Инициализирует — : m_pData(pData)
816 Пустое тело функции.
```

<a id="sym-1911372"></a>

## CHeapPtrBase::~CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 819 · function

```
CHeapPtrBase::~CHeapPtrBase()
```

Передаёт управление Free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 819–819

```
819 Вызывает Free()
```

<a id="sym-1911373"></a>

## CHeapPtrBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 822 · function

```
CHeapPtrBase<T,Allocator> & CHeapPtrBase::operator =(CHeapPtrBase<T,Allocator> & p)
```

Границы Ctags · строки 822–826

```
823 Если (m_pData != p.m_pData)
824   Вызывает Attach(p.Detach())
825 Возвращает *this
```

<a id="sym-1911374"></a>

## CHeapPtrBase::operator T*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 829 · function

```
CHeapPtrBase::operator T*() const
```

Границы Ctags · строки 829–829

```
829 Возвращает m_pData
```

<a id="sym-1911375"></a>

## CHeapPtrBase::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 830 · function

```
T * CHeapPtrBase::operator ->() const
```

AST · строки 830–833

```
831 Вызывает assert(m_pData != NULL)
832 Возвращает m_pData
```

<a id="sym-1911376"></a>

## CHeapPtrBase::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 835 · function

```
T ** CHeapPtrBase::operator &()
```

AST · строки 835–838

```
836 Вызывает assert(m_pData == NULL)
837 Возвращает &m_pData
```

<a id="sym-1911377"></a>

## CHeapPtrBase::AllocateBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 841 · function

```
bool CHeapPtrBase::AllocateBytes(size_t nBytes)
```

AST · строки 841–848

```
842 Вызывает assert(m_pData == NULL)
843 Записывает в m_pData значение static_cast<T *>(Allocator::Allocate(nBytes * sizeof(char)))
844 Если (m_pData == NULL)
845   Возвращает false
847 Возвращает true
```

<a id="sym-1911378"></a>

## CHeapPtrBase::Attach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 851 · function

```
void CHeapPtrBase::Attach(T * pData)
```

AST · строки 851–854

```
852 Вызывает Allocator::Free(m_pData)
853 Записывает в m_pData значение pData
```

<a id="sym-1911379"></a>

## CHeapPtrBase::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 857 · function

```
T * CHeapPtrBase::Detach()
```

AST · строки 857–861

```
858 Объявляет — T *pTemp = m_pData;
859 Записывает в m_pData значение NULL
860 Возвращает pTemp
```

<a id="sym-1911380"></a>

## CHeapPtrBase::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 864 · function

```
void CHeapPtrBase::Free()
```

AST · строки 864–867

```
865 Вызывает Allocator::Free(m_pData)
866 Записывает в m_pData значение NULL
```

<a id="sym-1911381"></a>

## CHeapPtrBase::ReallocateBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 870 · function

```
bool CHeapPtrBase::ReallocateBytes(size_t nBytes)
```

AST · строки 870–879

```
871 Объявляет — T *pNew;
872 Записывает в pNew значение static_cast<T *>(Allocator::Reallocate(m_pData, nBytes * sizeof(char)))
874 Если (pNew == NULL)
875   Возвращает false
876 Записывает в m_pData значение pNew
878 Возвращает true
```

<a id="sym-1911382"></a>

## CHeapPtr::CHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 888 · function

```
CHeapPtr::CHeapPtr()
```

AST · строки 888–888

```
888 Пустое тело функции.
```

<a id="sym-1911383"></a>

## CHeapPtr::CHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 889 · function

```
CHeapPtr::CHeapPtr(CHeapPtr<T,Allocator> & p)
```

AST · строки 889–889

```
889 Инициализирует — : CHeapPtrBase<T, Allocator>(p)
889 Пустое тело функции.
```

<a id="sym-1911384"></a>

## CHeapPtr::CHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 890 · function

```
CHeapPtr::CHeapPtr(T * p)
```

AST · строки 890–890

```
890 Инициализирует — : CHeapPtrBase<T, Allocator>(p)
890 Пустое тело функции.
```

<a id="sym-1911385"></a>

## CHeapPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 891 · function

```
CHeapPtr<T> & CHeapPtr::operator =(CHeapPtr<T,Allocator> & p)
```

Границы Ctags · строки 891–894

```
892 Вызывает CHeapPtrBase<T, Allocator>::operator=(p)
893 Возвращает *this
```

<a id="sym-1911386"></a>

## CHeapPtr::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 897 · function

```
bool CHeapPtr::Allocate(size_t nElements=1)
```

AST · строки 897–900

```
898 Объявляет — size_t nBytes = nElements * sizeof(T);
899 Возвращает this->AllocateBytes(nBytes)
```

<a id="sym-1911387"></a>

## CHeapPtr::Reallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 903 · function

```
bool CHeapPtr::Reallocate(size_t nElements)
```

AST · строки 903–906

```
904 Объявляет — size_t nBytes = nElements * sizeof(T);
905 Возвращает this->ReallocateBytes(nBytes)
```

<a id="sym-1911388"></a>

## SysFreeString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 913 · prototype

```
void SysFreeString(BSTR bstrString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911389"></a>

## SysAllocStringLen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 915 · prototype

```
BSTR SysAllocStringLen(const OLECHAR * strIn,UINT ui)
```

Комментарий исходника

```
Allocate string with length prefix
```

<a id="sym-1911390"></a>

## SysStringLen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 918 · prototype

```
unsigned int SysStringLen(const BSTR bstrString)
```

Комментарий исходника

```
===--------------------------- BSTR Length ------------------------------===//
```

<a id="sym-1911391"></a>

## CPToLocale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 927 · prototype

```
const char * CPToLocale(uint32_t CodePage)
```

Комментарий исходника

```
Convert Windows codepage value to locale string
```

<a id="sym-1911392"></a>

## CW2AEX::CW2AEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 933 · function

```
CW2AEX::CW2AEX(LPCWSTR psz,UINT nCodePage=CP_UTF8)
```

AST · строки 933–952

```
934 Объявляет — const char *locale = CPToLocale(nCodePage);
935 Если (locale == nullptr)
937   Вызывает assert(false && "CW2AEX implementation for Linux only handles " "UTF8 and ACP code pages")
939   Завершает вызов без значения
942 Если (!psz)
943   Записывает в m_psz значение NULL
944   Завершает вызов без значения
947 Записывает в locale значение setlocale(LC_ALL, locale)
948 Объявляет — int len = (wcslen(psz) + 1) * 4;
949 Записывает в m_psz значение new char[len]
950 Вызывает std::wcstombs(m_psz, psz, len)
951 Вызывает setlocale(LC_ALL, locale)
```

<a id="sym-1911393"></a>

## CW2AEX::~CW2AEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 954 · function

```
CW2AEX::~CW2AEX()
```

AST · строки 954–954

```
954 Операция — delete[] m_psz
```

<a id="sym-1911394"></a>

## CW2AEX::operator LPSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 956 · function

```
CW2AEX::operator LPSTR() const
```

Границы Ctags · строки 956–956

```
956 Возвращает m_psz
```

<a id="sym-1911395"></a>

## CA2WEX::CA2WEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 966 · function

```
CA2WEX::CA2WEX(LPCSTR psz,UINT nCodePage=CP_UTF8)
```

AST · строки 966–985

```
967 Объявляет — const char *locale = CPToLocale(nCodePage);
968 Если (locale == nullptr)
970   Вызывает assert(false && "CA2WEX implementation for Linux only handles " "UTF8 and ACP code pages")
972   Завершает вызов без значения
975 Если (!psz)
976   Записывает в m_psz значение NULL
977   Завершает вызов без значения
980 Записывает в locale значение setlocale(LC_ALL, locale)
981 Объявляет — int len = strlen(psz) + 1;
982 Записывает в m_psz значение new wchar_t[len]
983 Вызывает std::mbstowcs(m_psz, psz, len)
984 Вызывает setlocale(LC_ALL, locale)
```

<a id="sym-1911396"></a>

## CA2WEX::~CA2WEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 987 · function

```
CA2WEX::~CA2WEX()
```

AST · строки 987–987

```
987 Операция — delete[] m_psz
```

<a id="sym-1911397"></a>

## CA2WEX::operator LPWSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 989 · function

```
CA2WEX::operator LPWSTR() const
```

Границы Ctags · строки 989–989

```
989 Возвращает m_psz
```

<a id="sym-1911398"></a>

## CHandle::CHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1000 · prototype

```
CHandle::CHandle(HANDLE h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911399"></a>

## CHandle::~CHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1001 · prototype

```
CHandle::~CHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1911400"></a>

## CHandle::operator HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1002 · prototype

```
CHandle::operator HANDLE() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1911401"></a>

## CComBSTR::CComBSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1014 · function

```
CComBSTR::CComBSTR()
```

AST · строки 1014–1014

```
1014 Инициализирует — : m_str(nullptr)
1014 Пустое тело функции.
```

<a id="sym-1911402"></a>

## CComBSTR::CComBSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1015 · prototype

```
CComBSTR::CComBSTR(int nSize,LPCWSTR sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911403"></a>

## CComBSTR::~CComBSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1016 · function

```
CComBSTR::~CComBSTR()
```

Передаёт управление SysFreeString с аргументами m_str. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1016

```
1016 Вызывает SysFreeString(m_str)
```

<a id="sym-1911404"></a>

## CComBSTR::Length

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1017 · function

```
unsigned int CComBSTR::Length() const
```

Возвращает результат SysStringLen с аргументами m_str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1017–1017

```
1017 Возвращает SysStringLen(m_str)
```

<a id="sym-1911405"></a>

## CComBSTR::operator BSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1018 · function

```
CComBSTR::operator BSTR() const
```

Границы Ctags · строки 1018–1018

```
1018 Возвращает m_str
```

<a id="sym-1911406"></a>

## CComBSTR::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1020 · prototype

```
bool CComBSTR::operator ==(const CComBSTR & bstrSrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1911407"></a>

## CComBSTR::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1022 · function

```
BSTR * CComBSTR::operator &()
```

Применяет унарный оператор & к m_str и возвращает результат.

AST · строки 1022–1022

```
1022 Возвращает &m_str
```

<a id="sym-1911408"></a>

## CComBSTR::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1024 · function

```
BSTR CComBSTR::Detach()
```

AST · строки 1024–1028

```
1025 Объявляет — BSTR s = m_str;
1026 Записывает в m_str значение NULL
1027 Возвращает s
```

<a id="sym-1911409"></a>

## CComBSTR::Empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1030 · function

```
void CComBSTR::Empty()
```

AST · строки 1030–1033

```
1031 Вызывает SysFreeString(m_str)
1032 Записывает в m_str значение NULL
```

<a id="sym-1911410"></a>

## WArgV::WArgV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1042 · prototype

```
WArgV::WArgV(int argc,const char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911411"></a>

## WArgV::argv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/WinAdapter.h, строка 1043 · function

```
const wchar_t ** WArgV::argv()
```

Возвращает результат WCharPtrVector.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1043

```
1043 Возвращает WCharPtrVector.data()
```

<a id="sym-1911412"></a>

## DxcCreateInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 75 · prototype

```
DXC_API_IMPORT HRESULT __stdcall DxcCreateInstance(_In_ REFCLSID rclsid,_In_ REFIID riid,_Out_ LPVOID * ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911413"></a>

## DxcCreateInstance2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 83 · prototype

```
DXC_API_IMPORT HRESULT __stdcall DxcCreateInstance2(_In_ IMalloc * pMalloc,_In_ REFCLSID rclsid,_In_ REFIID riid,_Out_ LPVOID * ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911414"></a>

## IDxcBlob::GetBufferPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 157 · prototype

```
LPVOID STDMETHODCALLTYPE IDxcBlob::GetBufferPointer(void)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911415"></a>

## IDxcBlob::GetBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 160 · prototype

```
SIZE_T STDMETHODCALLTYPE IDxcBlob::GetBufferSize(void)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911416"></a>

## IDxcBlobEncoding::GetEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 176 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcBlobEncoding::GetEncoding(_Out_ BOOL * pKnown,_Out_ UINT32 * pCodePage)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911417"></a>

## IDxcBlobWide::GetStringPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 196 · prototype

```
LPCWSTR STDMETHODCALLTYPE IDxcBlobWide::GetStringPointer(void)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911418"></a>

## IDxcBlobWide::GetStringLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 200 · prototype

```
SIZE_T STDMETHODCALLTYPE IDxcBlobWide::GetStringLength(void)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911419"></a>

## IDxcBlobUtf8::GetStringPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 215 · prototype

```
LPCSTR STDMETHODCALLTYPE IDxcBlobUtf8::GetStringPointer(void)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911420"></a>

## IDxcBlobUtf8::GetStringLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 219 · prototype

```
SIZE_T STDMETHODCALLTYPE IDxcBlobUtf8::GetStringLength(void)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911421"></a>

## IDxcIncludeHandler::LoadSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 245 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIncludeHandler::LoadSource(_In_z_ LPCWSTR pFilename,_COM_Outptr_result_maybenull_ IDxcBlob ** ppIncludeSource)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911422"></a>

## IDxcCompilerArgs::GetArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 278 · prototype

```
LPCWSTR * STDMETHODCALLTYPE IDxcCompilerArgs::GetArguments()
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911423"></a>

## IDxcCompilerArgs::GetCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 284 · prototype

```
UINT32 STDMETHODCALLTYPE IDxcCompilerArgs::GetCount()
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911424"></a>

## IDxcCompilerArgs::AddArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 287 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompilerArgs::AddArguments(_In_opt_count_ (argCount)LPCWSTR * pArguments,_In_ UINT32 argCount)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911425"></a>

## IDxcCompilerArgs::AddArgumentsUTF8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 295 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompilerArgs::AddArgumentsUTF8(_In_opt_count_ (argCount)LPCSTR * pArguments,_In_ UINT32 argCount)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911426"></a>

## IDxcCompilerArgs::AddDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 302 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompilerArgs::AddDefines(_In_count_ (defineCount)const DxcDefine * pDefines,_In_ UINT32 defineCount)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911427"></a>

## IDxcLibrary::SetMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 316 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::SetMalloc(_In_opt_ IMalloc * pMalloc)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911428"></a>

## IDxcLibrary::CreateBlobFromBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 320 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::CreateBlobFromBlob(_In_ IDxcBlob * pBlob,UINT32 offset,UINT32 length,_COM_Outptr_ IDxcBlob ** ppResult)
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911429"></a>

## IDxcLibrary::CreateBlobFromFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 325 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::CreateBlobFromFile(_In_z_ LPCWSTR pFileName,_In_opt_ UINT32 * codePage,_COM_Outptr_ IDxcBlobEncoding ** pBlobEncoding)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911430"></a>

## IDxcLibrary::CreateBlobWithEncodingFromPinned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 329 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::CreateBlobWithEncodingFromPinned(_In_bytecount_ (size)LPCVOID pText,UINT32 size,UINT32 codePage,_COM_Outptr_ IDxcBlobEncoding ** pBlobEncoding)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911431"></a>

## IDxcLibrary::CreateBlobWithEncodingOnHeapCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 334 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::CreateBlobWithEncodingOnHeapCopy(_In_bytecount_ (size)LPCVOID pText,UINT32 size,UINT32 codePage,_COM_Outptr_ IDxcBlobEncoding ** pBlobEncoding)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911432"></a>

## IDxcLibrary::CreateBlobWithEncodingOnMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 339 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::CreateBlobWithEncodingOnMalloc(_In_bytecount_ (size)LPCVOID pText,IMalloc * pIMalloc,UINT32 size,UINT32 codePage,_COM_Outptr_ IDxcBlobEncoding ** pBlobEncoding)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911433"></a>

## IDxcLibrary::CreateIncludeHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 345 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::CreateIncludeHandler(_COM_Outptr_ IDxcIncludeHandler ** ppResult)
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911434"></a>

## IDxcLibrary::CreateStreamFromBlobReadOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 348 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::CreateStreamFromBlobReadOnly(_In_ IDxcBlob * pBlob,_COM_Outptr_ IStream ** ppStream)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911435"></a>

## IDxcLibrary::GetBlobAsUtf8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 352 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::GetBlobAsUtf8(_In_ IDxcBlob * pBlob,_COM_Outptr_ IDxcBlobEncoding ** pBlobEncoding)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911436"></a>

## IDxcLibrary::GetBlobAsWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 357 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLibrary::GetBlobAsWide(_In_ IDxcBlob * pBlob,_COM_Outptr_ IDxcBlobEncoding ** pBlobEncoding)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911437"></a>

## IDxcLibrary::GetBlobAsUtf16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 363 · function

```
HRESULT IDxcLibrary::GetBlobAsUtf16(_In_ IDxcBlob * pBlob,_COM_Outptr_ IDxcBlobEncoding ** pBlobEncoding)
```

Возвращает результат this->GetBlobAsWide с аргументами pBlob, pBlobEncoding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает this->GetBlobAsWide(pBlob, pBlobEncoding)
```

<a id="sym-1911438"></a>

## IDxcOperationResult::GetStatus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 378 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOperationResult::GetStatus(_Out_ HRESULT * pStatus)
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911439"></a>

## IDxcOperationResult::GetResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 388 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOperationResult::GetResult(_COM_Outptr_result_maybenull_ IDxcBlob ** ppResult)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911440"></a>

## IDxcOperationResult::GetErrorBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 394 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOperationResult::GetErrorBuffer(_COM_Outptr_result_maybenull_ IDxcBlobEncoding ** ppErrors)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911441"></a>

## IDxcCompiler::Compile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 403 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompiler::Compile(_In_ IDxcBlob * pSource,_In_opt_z_ LPCWSTR pSourceName,_In_opt_z_ LPCWSTR pEntryPoint,_In_z_ LPCWSTR pTargetProfile,_In_opt_count_ (argCount)LPCWSTR * pArguments,_In_ UINT32 argCount,_In_count_ (defineCount)const DxcDefine * pDefines,_In_ UINT32 defineCount,_In_opt_ IDxcIncludeHandler * pIncludeHandler,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911442"></a>

## IDxcCompiler::Preprocess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 425 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompiler::Preprocess(_In_ IDxcBlob * pSource,_In_opt_z_ LPCWSTR pSourceName,_In_opt_count_ (argCount)LPCWSTR * pArguments,_In_ UINT32 argCount,_In_count_ (defineCount)const DxcDefine * pDefines,_In_ UINT32 defineCount,_In_opt_ IDxcIncludeHandler * pIncludeHandler,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911443"></a>

## IDxcCompiler::Disassemble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 444 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompiler::Disassemble(_In_ IDxcBlob * pSource,_COM_Outptr_ IDxcBlobEncoding ** ppDisassembly)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911444"></a>

## IDxcCompiler2::CompileWithDebug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 457 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompiler2::CompileWithDebug(_In_ IDxcBlob * pSource,_In_opt_z_ LPCWSTR pSourceName,_In_opt_z_ LPCWSTR pEntryPoint,_In_z_ LPCWSTR pTargetProfile,_In_opt_count_ (argCount)LPCWSTR * pArguments,_In_ UINT32 argCount,_In_count_ (defineCount)const DxcDefine * pDefines,_In_ UINT32 defineCount,_In_opt_ IDxcIncludeHandler * pIncludeHandler,_COM_Outptr_ IDxcOperationResult ** ppResult,_Outptr_opt_result_z_ LPWSTR * ppDebugBlobName,_COM_Outptr_opt_ IDxcBlob ** ppDebugBlob)
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911445"></a>

## IDxcLinker::RegisterLibrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 489 · prototype

```
HRESULT IDxcLinker::RegisterLibrary(_In_opt_ LPCWSTR pLibName,_In_ IDxcBlob * pLib)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911446"></a>

## IDxcLinker::Link

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 495 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLinker::Link(_In_opt_ LPCWSTR pEntryName,_In_ LPCWSTR pTargetProfile,_In_count_ (libCount)const LPCWSTR * pLibNames,_In_ UINT32 libCount,_In_opt_count_ (argCount)const LPCWSTR * pArguments,_In_ UINT32 argCount,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 495–495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911447"></a>

## IDxcUtils::CreateBlobFromBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 534 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::CreateBlobFromBlob(_In_ IDxcBlob * pBlob,UINT32 offset,UINT32 length,_COM_Outptr_ IDxcBlob ** ppResult)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911448"></a>

## IDxcUtils::CreateBlobFromPinned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 554 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::CreateBlobFromPinned(_In_bytecount_ (size)LPCVOID pData,UINT32 size,UINT32 codePage,_COM_Outptr_ IDxcBlobEncoding ** ppBlobEncoding)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911449"></a>

## IDxcUtils::MoveToBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 574 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::MoveToBlob(_In_bytecount_ (size)LPCVOID pData,IMalloc * pIMalloc,UINT32 size,UINT32 codePage,_COM_Outptr_ IDxcBlobEncoding ** ppBlobEncoding)
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911450"></a>

## IDxcUtils::CreateBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 593 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::CreateBlob(_In_bytecount_ (size)LPCVOID pData,UINT32 size,UINT32 codePage,_COM_Outptr_ IDxcBlobEncoding ** ppBlobEncoding)
```

Явное объявление · строки 593–593

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911451"></a>

## IDxcUtils::LoadFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 609 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::LoadFile(_In_z_ LPCWSTR pFileName,_In_opt_ UINT32 * pCodePage,_COM_Outptr_ IDxcBlobEncoding ** ppBlobEncoding)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911452"></a>

## IDxcUtils::CreateReadOnlyStreamFromBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 618 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::CreateReadOnlyStreamFromBlob(_In_ IDxcBlob * pBlob,_COM_Outptr_ IStream ** ppStream)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911453"></a>

## IDxcUtils::CreateDefaultIncludeHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 626 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::CreateDefaultIncludeHandler(_COM_Outptr_ IDxcIncludeHandler ** ppResult)
```

Явное объявление · строки 626–626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911454"></a>

## IDxcUtils::GetBlobAsUtf8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 634 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::GetBlobAsUtf8(_In_ IDxcBlob * pBlob,_COM_Outptr_ IDxcBlobUtf8 ** ppBlobEncoding)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911455"></a>

## IDxcUtils::GetBlobAsWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 643 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::GetBlobAsWide(_In_ IDxcBlob * pBlob,_COM_Outptr_ IDxcBlobWide ** ppBlobEncoding)
```

Явное объявление · строки 643–643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911456"></a>

## IDxcUtils::GetBlobAsUtf16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 655 · function

```
HRESULT IDxcUtils::GetBlobAsUtf16(_In_ IDxcBlob * pBlob,_COM_Outptr_ IDxcBlobWide ** ppBlobEncoding)
```

Возвращает результат this->GetBlobAsWide с аргументами pBlob, ppBlobEncoding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает this->GetBlobAsWide(pBlob, ppBlobEncoding)
```

<a id="sym-1911457"></a>

## IDxcUtils::GetDxilContainerPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 675 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::GetDxilContainerPart(_In_ const DxcBuffer * pShader,_In_ UINT32 DxcPart,_Outptr_result_nullonfailure_ void ** ppPartData,_Out_ UINT32 * pPartSizeInBytes)
```

Явное объявление · строки 675–675

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911458"></a>

## IDxcUtils::CreateReflection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 690 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::CreateReflection(_In_ const DxcBuffer * pData,REFIID iid,void ** ppvReflection)
```

Явное объявление · строки 690–690

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911459"></a>

## IDxcUtils::BuildArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 694 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::BuildArguments(_In_opt_z_ LPCWSTR pSourceName,_In_opt_z_ LPCWSTR pEntryPoint,_In_z_ LPCWSTR pTargetProfile,_In_opt_count_ (argCount)LPCWSTR * pArguments,_In_ UINT32 argCount,_In_count_ (defineCount)const DxcDefine * pDefines,_In_ UINT32 defineCount,_COM_Outptr_ IDxcCompilerArgs ** ppArgs)
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911460"></a>

## IDxcUtils::GetPDBContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 719 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUtils::GetPDBContents(_In_ IDxcBlob * pPDBBlob,_COM_Outptr_ IDxcBlob ** ppHash,_COM_Outptr_ IDxcBlob ** ppContainer)
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911461"></a>

## IDxcResult::HasOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 767 · prototype

```
BOOL STDMETHODCALLTYPE IDxcResult::HasOutput(_In_ DXC_OUT_KIND dxcOutKind)
```

Явное объявление · строки 767–767

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911462"></a>

## IDxcResult::GetOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 781 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcResult::GetOutput(_In_ DXC_OUT_KIND dxcOutKind,_In_ REFIID iid,_COM_Outptr_opt_result_maybenull_ void ** ppvObject,_COM_Outptr_ IDxcBlobWide ** ppOutputName)
```

Явное объявление · строки 781–781

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911463"></a>

## IDxcResult::GetNumOutputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 786 · prototype

```
UINT32 IDxcResult::GetNumOutputs()
```

Явное объявление · строки 786–786

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911464"></a>

## IDxcResult::GetOutputByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 789 · prototype

```
DXC_OUT_KIND IDxcResult::GetOutputByIndex(UINT32 Index)
```

Явное объявление · строки 789–789

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911465"></a>

## IDxcResult::PrimaryOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 795 · prototype

```
DXC_OUT_KIND IDxcResult::PrimaryOutput()
```

Явное объявление · строки 795–795

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911466"></a>

## IDxcExtraOutputs::GetOutputCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 809 · prototype

```
UINT32 STDMETHODCALLTYPE IDxcExtraOutputs::GetOutputCount()
```

Явное объявление · строки 809–809

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911467"></a>

## IDxcExtraOutputs::GetOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 826 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcExtraOutputs::GetOutput(_In_ UINT32 uIndex,_In_ REFIID iid,_COM_Outptr_opt_result_maybenull_ void ** ppvObject,_COM_Outptr_opt_result_maybenull_ IDxcBlobWide ** ppOutputType,_COM_Outptr_opt_result_maybenull_ IDxcBlobWide ** ppOutputName)
```

Явное объявление · строки 826–826

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911468"></a>

## IDxcCompiler3::Compile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 849 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompiler3::Compile(_In_ const DxcBuffer * pSource,_In_opt_count_ (argCount)LPCWSTR * pArguments,_In_ UINT32 argCount,_In_opt_ IDxcIncludeHandler * pIncludeHandler,_In_ REFIID riid,_Out_ LPVOID * ppResult)
```

Явное объявление · строки 849–849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911469"></a>

## IDxcCompiler3::Disassemble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 862 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompiler3::Disassemble(_In_ const DxcBuffer * pObject,_In_ REFIID riid,_Out_ LPVOID * ppResult)
```

Явное объявление · строки 862–862

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911470"></a>

## IDxcValidator::Validate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 884 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcValidator::Validate(_In_ IDxcBlob * pShader,_In_ UINT32 Flags,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 884–884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911471"></a>

## IDxcValidator2::ValidateWithDebug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 898 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcValidator2::ValidateWithDebug(_In_ IDxcBlob * pShader,_In_ UINT32 Flags,_In_opt_ DxcBuffer * pOptDebugBitcode,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 898–898

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911472"></a>

## IDxcContainerBuilder::Load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 917 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerBuilder::Load(_In_ IDxcBlob * pDxilContainerHeader)
```

Явное объявление · строки 917–917

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911473"></a>

## IDxcContainerBuilder::AddPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 924 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerBuilder::AddPart(_In_ UINT32 fourCC,_In_ IDxcBlob * pSource)
```

Явное объявление · строки 924–924

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911474"></a>

## IDxcContainerBuilder::RemovePart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 933 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerBuilder::RemovePart(_In_ UINT32 fourCC)
```

Явное объявление · строки 933–933

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911475"></a>

## IDxcContainerBuilder::SerializeContainer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 939 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerBuilder::SerializeContainer(_Out_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 939–939

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911476"></a>

## IDxcAssembler::AssembleToContainer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 948 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcAssembler::AssembleToContainer(_In_ IDxcBlob * pShader,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 948–948

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911477"></a>

## IDxcContainerReflection::Load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 966 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerReflection::Load(_In_ IDxcBlob * pContainer)
```

Явное объявление · строки 966–966

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911478"></a>

## IDxcContainerReflection::GetPartCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 974 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerReflection::GetPartCount(_Out_ UINT32 * pResult)
```

Явное объявление · строки 974–974

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911479"></a>

## IDxcContainerReflection::GetPartKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 985 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerReflection::GetPartKind(UINT32 idx,_Out_ UINT32 * pResult)
```

Явное объявление · строки 985–985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911480"></a>

## IDxcContainerReflection::GetPartContent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 998 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerReflection::GetPartContent(UINT32 idx,_COM_Outptr_ IDxcBlob ** ppResult)
```

Явное объявление · строки 998–998

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911481"></a>

## IDxcContainerReflection::FindFirstPartKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1011 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerReflection::FindFirstPartKind(UINT32 kind,_Out_ UINT32 * pResult)
```

Явное объявление · строки 1011–1011

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911482"></a>

## IDxcContainerReflection::GetPartReflection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1026 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerReflection::GetPartReflection(UINT32 idx,REFIID iid,void ** ppvObject)
```

Явное объявление · строки 1026–1026

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911483"></a>

## IDxcOptimizerPass::GetOptionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1036 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizerPass::GetOptionName(_COM_Outptr_ LPWSTR * ppResult)
```

Явное объявление · строки 1036–1036

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911484"></a>

## IDxcOptimizerPass::GetDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1038 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizerPass::GetDescription(_COM_Outptr_ LPWSTR * ppResult)
```

Явное объявление · строки 1038–1038

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911485"></a>

## IDxcOptimizerPass::GetOptionArgCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1039 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizerPass::GetOptionArgCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1039–1039

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911486"></a>

## IDxcOptimizerPass::GetOptionArgName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1041 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizerPass::GetOptionArgName(UINT32 argIndex,_COM_Outptr_ LPWSTR * ppResult)
```

Явное объявление · строки 1041–1041

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911487"></a>

## IDxcOptimizerPass::GetOptionArgDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1043 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizerPass::GetOptionArgDescription(UINT32 argIndex,_COM_Outptr_ LPWSTR * ppResult)
```

Явное объявление · строки 1043–1043

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911488"></a>

## IDxcOptimizer::GetAvailablePassCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1052 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizer::GetAvailablePassCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1052–1052

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911489"></a>

## IDxcOptimizer::GetAvailablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1054 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizer::GetAvailablePass(UINT32 index,_COM_Outptr_ IDxcOptimizerPass ** ppResult)
```

Явное объявление · строки 1054–1054

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911490"></a>

## IDxcOptimizer::RunOptimizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1056 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcOptimizer::RunOptimizer(IDxcBlob * pBlob,_In_count_ (optionCount)LPCWSTR * ppOptions,UINT32 optionCount,_COM_Outptr_ IDxcBlob ** pOutputModule,_COM_Outptr_opt_ IDxcBlobEncoding ** ppOutputText)
```

Явное объявление · строки 1056–1056

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911491"></a>

## IDxcVersionInfo::GetVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1071 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcVersionInfo::GetVersion(_Out_ UINT32 * pMajor,_Out_ UINT32 * pMinor)
```

Явное объявление · строки 1071–1071

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911492"></a>

## IDxcVersionInfo::GetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1073 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcVersionInfo::GetFlags(_Out_ UINT32 * pFlags)
```

Явное объявление · строки 1073–1073

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911493"></a>

## IDxcVersionInfo2::GetCommitInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1082 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcVersionInfo2::GetCommitInfo(_Out_ UINT32 * pCommitCount,_Outptr_result_z_ char ** pCommitHash)
```

Явное объявление · строки 1082–1082

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911494"></a>

## IDxcVersionInfo3::GetCustomVersionString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1095 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcVersionInfo3::GetCustomVersionString(_Outptr_result_z_ char ** pVersionString)
```

Явное объявление · строки 1095–1095

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911495"></a>

## IDxcPdbUtils::Load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1110 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::Load(_In_ IDxcBlob * pPdbOrDxil)
```

Явное объявление · строки 1110–1110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911496"></a>

## IDxcPdbUtils::GetSourceCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1112 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetSourceCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1112–1112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911497"></a>

## IDxcPdbUtils::GetSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1114 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetSource(_In_ UINT32 uIndex,_COM_Outptr_ IDxcBlobEncoding ** ppResult)
```

Явное объявление · строки 1114–1114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911498"></a>

## IDxcPdbUtils::GetSourceName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1116 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetSourceName(_In_ UINT32 uIndex,_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1116–1116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911499"></a>

## IDxcPdbUtils::GetFlagCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1118 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetFlagCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1118–1118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911500"></a>

## IDxcPdbUtils::GetFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1120 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetFlag(_In_ UINT32 uIndex,_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1120–1120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911501"></a>

## IDxcPdbUtils::GetArgCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1122 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetArgCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1122–1122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911502"></a>

## IDxcPdbUtils::GetArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1123 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetArg(_In_ UINT32 uIndex,_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1123–1123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911503"></a>

## IDxcPdbUtils::GetArgPairCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1126 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetArgPairCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1126–1126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911504"></a>

## IDxcPdbUtils::GetArgPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1128 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetArgPair(_In_ UINT32 uIndex,_Outptr_result_z_ BSTR * pName,_Outptr_result_z_ BSTR * pValue)
```

Явное объявление · строки 1128–1128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911505"></a>

## IDxcPdbUtils::GetDefineCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1131 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetDefineCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1131–1131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911506"></a>

## IDxcPdbUtils::GetDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1133 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetDefine(_In_ UINT32 uIndex,_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1133–1133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911507"></a>

## IDxcPdbUtils::GetTargetProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1136 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetTargetProfile(_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1136–1136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911508"></a>

## IDxcPdbUtils::GetEntryPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1138 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetEntryPoint(_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1138–1138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911509"></a>

## IDxcPdbUtils::GetMainFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1140 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetMainFileName(_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1140–1140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911510"></a>

## IDxcPdbUtils::GetHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1143 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetHash(_COM_Outptr_ IDxcBlob ** ppResult)
```

Явное объявление · строки 1143–1143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911511"></a>

## IDxcPdbUtils::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1145 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetName(_Outptr_result_z_ BSTR * pResult)
```

Явное объявление · строки 1145–1145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911512"></a>

## IDxcPdbUtils::IsFullPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1147 · prototype

```
BOOL STDMETHODCALLTYPE IDxcPdbUtils::IsFullPDB()
```

Явное объявление · строки 1147–1147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911513"></a>

## IDxcPdbUtils::GetFullPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1149 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetFullPDB(_COM_Outptr_ IDxcBlob ** ppFullPDB)
```

Явное объявление · строки 1149–1149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911514"></a>

## IDxcPdbUtils::GetVersionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1152 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::GetVersionInfo(_COM_Outptr_ IDxcVersionInfo ** ppVersionInfo)
```

Явное объявление · строки 1152–1152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911515"></a>

## IDxcPdbUtils::SetCompiler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1155 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::SetCompiler(_In_ IDxcCompiler3 * pCompiler)
```

Явное объявление · строки 1155–1155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911516"></a>

## IDxcPdbUtils::CompileForFullPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1157 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::CompileForFullPDB(_COM_Outptr_ IDxcResult ** ppResult)
```

Явное объявление · строки 1157–1157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911517"></a>

## IDxcPdbUtils::OverrideArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1158 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::OverrideArgs(_In_ DxcArgPair * pArgPairs,UINT32 uNumArgPairs)
```

Явное объявление · строки 1158–1158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911518"></a>

## IDxcPdbUtils::OverrideRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1161 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils::OverrideRootSignature(_In_ const WCHAR * pRootSignature)
```

Явное объявление · строки 1161–1161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911519"></a>

## IDxcPdbUtils2::Load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1169 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::Load(_In_ IDxcBlob * pPdbOrDxil)
```

Явное объявление · строки 1169–1169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911520"></a>

## IDxcPdbUtils2::GetSourceCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1171 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetSourceCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1171–1171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911521"></a>

## IDxcPdbUtils2::GetSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1173 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetSource(_In_ UINT32 uIndex,_COM_Outptr_ IDxcBlobEncoding ** ppResult)
```

Явное объявление · строки 1173–1173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911522"></a>

## IDxcPdbUtils2::GetSourceName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1175 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetSourceName(_In_ UINT32 uIndex,_COM_Outptr_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1175–1175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911523"></a>

## IDxcPdbUtils2::GetLibraryPDBCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1177 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetLibraryPDBCount(UINT32 * pCount)
```

Явное объявление · строки 1177–1177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911524"></a>

## IDxcPdbUtils2::GetLibraryPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1178 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetLibraryPDB(_In_ UINT32 uIndex,_COM_Outptr_ IDxcPdbUtils2 ** ppOutPdbUtils,_COM_Outptr_opt_result_maybenull_ IDxcBlobWide ** ppLibraryName)
```

Явное объявление · строки 1178–1178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911525"></a>

## IDxcPdbUtils2::GetFlagCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1182 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetFlagCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1182–1182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911526"></a>

## IDxcPdbUtils2::GetFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1184 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetFlag(_In_ UINT32 uIndex,_COM_Outptr_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1184–1184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911527"></a>

## IDxcPdbUtils2::GetArgCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1186 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetArgCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1186–1186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911528"></a>

## IDxcPdbUtils2::GetArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1188 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetArg(_In_ UINT32 uIndex,_COM_Outptr_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1188–1188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911529"></a>

## IDxcPdbUtils2::GetArgPairCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1190 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetArgPairCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1190–1190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911530"></a>

## IDxcPdbUtils2::GetArgPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1191 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetArgPair(_In_ UINT32 uIndex,_COM_Outptr_result_maybenull_ IDxcBlobWide ** ppName,_COM_Outptr_result_maybenull_ IDxcBlobWide ** ppValue)
```

Явное объявление · строки 1191–1191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911531"></a>

## IDxcPdbUtils2::GetDefineCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1195 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetDefineCount(_Out_ UINT32 * pCount)
```

Явное объявление · строки 1195–1195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911532"></a>

## IDxcPdbUtils2::GetDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1197 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetDefine(_In_ UINT32 uIndex,_COM_Outptr_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1197–1197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911533"></a>

## IDxcPdbUtils2::GetTargetProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1200 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetTargetProfile(_COM_Outptr_result_maybenull_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1200–1200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911534"></a>

## IDxcPdbUtils2::GetEntryPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1202 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetEntryPoint(_COM_Outptr_result_maybenull_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1202–1202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911535"></a>

## IDxcPdbUtils2::GetMainFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1204 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetMainFileName(_COM_Outptr_result_maybenull_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1204–1204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911536"></a>

## IDxcPdbUtils2::GetHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1207 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetHash(_COM_Outptr_result_maybenull_ IDxcBlob ** ppResult)
```

Явное объявление · строки 1207–1207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911537"></a>

## IDxcPdbUtils2::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1209 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetName(_COM_Outptr_result_maybenull_ IDxcBlobWide ** ppResult)
```

Явное объявление · строки 1209–1209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911538"></a>

## IDxcPdbUtils2::GetVersionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1211 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetVersionInfo(_COM_Outptr_result_maybenull_ IDxcVersionInfo ** ppVersionInfo)
```

Явное объявление · строки 1211–1211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911539"></a>

## IDxcPdbUtils2::GetCustomToolchainID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1214 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetCustomToolchainID(_Out_ UINT32 * pID)
```

Явное объявление · строки 1214–1214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911540"></a>

## IDxcPdbUtils2::GetCustomToolchainData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1216 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetCustomToolchainData(_COM_Outptr_result_maybenull_ IDxcBlob ** ppBlob)
```

Явное объявление · строки 1216–1216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911541"></a>

## IDxcPdbUtils2::GetWholeDxil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1219 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcPdbUtils2::GetWholeDxil(_COM_Outptr_result_maybenull_ IDxcBlob ** ppResult)
```

Явное объявление · строки 1219–1219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911542"></a>

## IDxcPdbUtils2::IsFullPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1221 · prototype

```
BOOL STDMETHODCALLTYPE IDxcPdbUtils2::IsFullPDB()
```

Явное объявление · строки 1221–1221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911543"></a>

## IDxcPdbUtils2::IsPDBRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.h, строка 1222 · prototype

```
BOOL STDMETHODCALLTYPE IDxcPdbUtils2::IsPDBRef()
```

Явное объявление · строки 1222–1222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911544"></a>

## IDxcIntrinsicTable::GetTableName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 186 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntrinsicTable::GetTableName(LPCSTR * pTableName)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911545"></a>

## IDxcIntrinsicTable::LookupIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 188 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntrinsicTable::LookupIntrinsic(LPCWSTR typeName,LPCWSTR functionName,const HLSL_INTRINSIC ** pIntrinsic,UINT64 * pLookupCookie)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911546"></a>

## IDxcIntrinsicTable::GetLoweringStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 192 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntrinsicTable::GetLoweringStrategy(UINT opcode,LPCSTR * pStrategy)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911547"></a>

## IDxcIntrinsicTable::GetIntrinsicName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 202 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntrinsicTable::GetIntrinsicName(UINT opcode,LPCSTR * pName)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911548"></a>

## IDxcIntrinsicTable::GetDxilOpCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 207 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntrinsicTable::GetDxilOpCode(UINT opcode,UINT * pDxilOpcode)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911549"></a>

## IDxcSemanticDefineValidator::GetSemanticDefineWarningsAndErrors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 215 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSemanticDefineValidator::GetSemanticDefineWarningsAndErrors(LPCSTR pName,LPCSTR pValue,IDxcBlobEncoding ** ppWarningBlob,IDxcBlobEncoding ** ppErrorBlob)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911550"></a>

## IDxcLangExtensions::RegisterSemanticDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 228 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions::RegisterSemanticDefine(LPCWSTR name)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911551"></a>

## IDxcLangExtensions::RegisterSemanticDefineExclusion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 231 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions::RegisterSemanticDefineExclusion(LPCWSTR name)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911552"></a>

## IDxcLangExtensions::RegisterDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 233 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions::RegisterDefine(LPCWSTR name)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911553"></a>

## IDxcLangExtensions::RegisterIntrinsicTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 236 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions::RegisterIntrinsicTable(IDxcIntrinsicTable * pTable)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911554"></a>

## IDxcLangExtensions::SetSemanticDefineValidator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 242 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions::SetSemanticDefineValidator(IDxcSemanticDefineValidator * pValidator)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911555"></a>

## IDxcLangExtensions::SetSemanticDefineMetaDataName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 246 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions::SetSemanticDefineMetaDataName(LPCSTR name)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911556"></a>

## IDxcLangExtensions2::SetTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 253 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions2::SetTargetTriple(LPCSTR name)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911557"></a>

## IDxcLangExtensions3::RegisterNonOptSemanticDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 263 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcLangExtensions3::RegisterNonOptSemanticDefine(LPCWSTR name)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911558"></a>

## IDxcSystemAccess::EnumFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 269 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::EnumFiles(LPCWSTR fileName,IEnumSTATSTG ** pResult)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911559"></a>

## IDxcSystemAccess::OpenStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 271 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::OpenStorage(LPCWSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,DWORD dwCreationDisposition,DWORD dwFlagsAndAttributes,IUnknown ** pResult)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911560"></a>

## IDxcSystemAccess::SetStorageTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 277 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::SetStorageTime(IUnknown * storage,const FILETIME * lpCreationTime,const FILETIME * lpLastAccessTime,const FILETIME * lpLastWriteTime)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911561"></a>

## IDxcSystemAccess::GetFileInformationForStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 280 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::GetFileInformationForStorage(IUnknown * storage,LPBY_HANDLE_FILE_INFORMATION lpFileInformation)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911562"></a>

## IDxcSystemAccess::GetFileTypeForStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 282 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::GetFileTypeForStorage(IUnknown * storage,DWORD * fileType)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911563"></a>

## IDxcSystemAccess::CreateHardLinkInStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 285 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::CreateHardLinkInStorage(LPCWSTR lpFileName,LPCWSTR lpExistingFileName)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911564"></a>

## IDxcSystemAccess::MoveStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 286 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::MoveStorage(LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,DWORD dwFlags)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911565"></a>

## IDxcSystemAccess::GetFileAttributesForStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 290 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::GetFileAttributesForStorage(LPCWSTR lpFileName,DWORD * pResult)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911566"></a>

## IDxcSystemAccess::DeleteStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 291 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::DeleteStorage(LPCWSTR lpFileName)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911567"></a>

## IDxcSystemAccess::RemoveDirectoryStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 293 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::RemoveDirectoryStorage(LPCWSTR lpFileName)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911568"></a>

## IDxcSystemAccess::CreateDirectoryStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 295 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::CreateDirectoryStorage(LPCWSTR lpPathName)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911569"></a>

## IDxcSystemAccess::GetCurrentDirectoryForStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 296 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::GetCurrentDirectoryForStorage(DWORD nBufferLength,LPWSTR lpBuffer,DWORD * written)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911570"></a>

## IDxcSystemAccess::GetMainModuleFileNameW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 298 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::GetMainModuleFileNameW(DWORD nBufferLength,LPWSTR lpBuffer,DWORD * written)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911571"></a>

## IDxcSystemAccess::GetTempStoragePath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 301 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::GetTempStoragePath(DWORD nBufferLength,LPWSTR lpBuffer,DWORD * written)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911572"></a>

## IDxcSystemAccess::SupportsCreateSymbolicLink

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 305 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::SupportsCreateSymbolicLink(BOOL * pResult)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911573"></a>

## IDxcSystemAccess::CreateSymbolicLinkInStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 306 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::CreateSymbolicLinkInStorage(LPCWSTR lpSymlinkFileName,LPCWSTR lpTargetFileName,DWORD dwFlags)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911574"></a>

## IDxcSystemAccess::CreateStorageMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 308 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::CreateStorageMapping(IUnknown * hFile,DWORD flProtect,DWORD dwMaximumSizeHigh,DWORD dwMaximumSizeLow,IUnknown ** pResult)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911575"></a>

## IDxcSystemAccess::MapViewOfFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 311 · prototype

```
HRESULT IDxcSystemAccess::MapViewOfFile(IUnknown * hFileMappingObject,DWORD dwDesiredAccess,DWORD dwFileOffsetHigh,DWORD dwFileOffsetLow,SIZE_T dwNumberOfBytesToMap,ID3D10Blob ** pResult)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911576"></a>

## IDxcSystemAccess::OpenStdStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 316 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::OpenStdStorage(int standardFD,IUnknown ** pResult)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911577"></a>

## IDxcSystemAccess::GetStreamDisplay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 318 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSystemAccess::GetStreamDisplay(ITextFont ** textFont,unsigned * columnCount)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911578"></a>

## IDxcContainerEventsHandler::OnDxilContainerBuilt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 327 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerEventsHandler::OnDxilContainerBuilt(IDxcBlob * pSource,IDxcBlob ** ppTarget)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911579"></a>

## IDxcContainerEvent::RegisterDxilContainerEventHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 334 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerEvent::RegisterDxilContainerEventHandler(IDxcContainerEventsHandler * pHandler,UINT64 * pCookie)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911580"></a>

## IDxcContainerEvent::UnRegisterDxilContainerEventHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcapi.internal.h, строка 337 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcContainerEvent::UnRegisterDxilContainerEventHandler(UINT64 cookie)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911581"></a>

## IDxcDxrFallbackCompiler::SetFindCalledShaders

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcdxrfallbackcompiler.h, строка 50 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDxrFallbackCompiler::SetFindCalledShaders(bool val)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911582"></a>

## IDxcDxrFallbackCompiler::SetDebugOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcdxrfallbackcompiler.h, строка 52 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDxrFallbackCompiler::SetDebugOutput(int val)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911583"></a>

## IDxcDxrFallbackCompiler::RenameAndLink

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcdxrfallbackcompiler.h, строка 54 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDxrFallbackCompiler::RenameAndLink(DxcShaderBytecode * pLibs,UINT32 libCount,DxcExportDesc * pExports,UINT32 ExportCount,IDxcOperationResult ** ppResult)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911584"></a>

## IDxcDxrFallbackCompiler::PatchShaderBindingTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcdxrfallbackcompiler.h, строка 58 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDxrFallbackCompiler::PatchShaderBindingTables(const LPCWSTR pEntryName,DxcShaderBytecode * pShaderBytecode,void * pShaderInfo,IDxcOperationResult ** ppResult)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911585"></a>

## IDxcDxrFallbackCompiler::Compile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcdxrfallbackcompiler.h, строка 66 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDxrFallbackCompiler::Compile(DxcShaderBytecode * pLibs,UINT32 libCount,const LPCWSTR * pShaderNames,DxcShaderInfo * pShaderInfo,UINT32 shaderCount,UINT32 maxAttributeSize,IDxcOperationResult ** ppResult)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911586"></a>

## IDxcDxrFallbackCompiler::Link

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcdxrfallbackcompiler.h, строка 78 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDxrFallbackCompiler::Link(const LPCWSTR pEntryName,IDxcBlob ** pLibs,UINT32 libCount,const LPCWSTR * pShaderNames,DxcShaderInfo * pShaderInfo,UINT32 shaderCount,UINT32 maxAttributeSize,UINT32 stackSizeInBytes,IDxcOperationResult ** ppResult)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911587"></a>

## IDxcCursor::GetExtent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 668 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetExtent(_Outptr_result_nullonfailure_ IDxcSourceRange ** pRange)
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911588"></a>

## IDxcCursor::GetLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 670 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetLocation(_Outptr_result_nullonfailure_ IDxcSourceLocation ** pResult)
```

Явное объявление · строки 670–670

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911589"></a>

## IDxcCursor::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 671 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetKind(_Out_ DxcCursorKind * pResult)
```

Явное объявление · строки 671–671

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911590"></a>

## IDxcCursor::GetKindFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 673 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetKindFlags(_Out_ DxcCursorKindFlags * pResult)
```

Явное объявление · строки 673–673

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911591"></a>

## IDxcCursor::GetSemanticParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 675 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetSemanticParent(_Outptr_result_nullonfailure_ IDxcCursor ** pResult)
```

Явное объявление · строки 675–675

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911592"></a>

## IDxcCursor::GetLexicalParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 677 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetLexicalParent(_Outptr_result_nullonfailure_ IDxcCursor ** pResult)
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911593"></a>

## IDxcCursor::GetCursorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 679 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetCursorType(_Outptr_result_nullonfailure_ IDxcType ** pResult)
```

Явное объявление · строки 679–679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911594"></a>

## IDxcCursor::GetNumArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 680 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetNumArguments(_Out_ int * pResult)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911595"></a>

## IDxcCursor::GetArgumentAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 681 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetArgumentAt(int index,_Outptr_result_nullonfailure_ IDxcCursor ** pResult)
```

Явное объявление · строки 681–681

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911596"></a>

## IDxcCursor::GetReferencedCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 684 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetReferencedCursor(_Outptr_result_nullonfailure_ IDxcCursor ** pResult)
```

Явное объявление · строки 684–684

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911597"></a>

## IDxcCursor::GetDefinitionCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 693 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetDefinitionCursor(_Outptr_result_nullonfailure_ IDxcCursor ** pResult)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911598"></a>

## IDxcCursor::FindReferencesInFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 695 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::FindReferencesInFile(_In_ IDxcFile * file,unsigned skip,unsigned top,_Out_ unsigned * pResultLength,_Outptr_result_buffer_maybenull_ (* pResultLength)IDxcCursor *** pResult)
```

Явное объявление · строки 695–695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911599"></a>

## IDxcCursor::GetSpelling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 702 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetSpelling(_Outptr_result_maybenull_ LPSTR * pResult)
```

Явное объявление · строки 702–702

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911600"></a>

## IDxcCursor::IsEqualTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 703 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::IsEqualTo(_In_ IDxcCursor * other,_Out_ BOOL * pResult)
```

Явное объявление · строки 703–703

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911601"></a>

## IDxcCursor::IsNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 705 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::IsNull(_Out_ BOOL * pResult)
```

Явное объявление · строки 705–705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911602"></a>

## IDxcCursor::IsDefinition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 706 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::IsDefinition(_Out_ BOOL * pResult)
```

Явное объявление · строки 706–706

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911603"></a>

## IDxcCursor::GetDisplayName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 709 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetDisplayName(_Out_ BSTR * pResult)
```

Явное объявление · строки 709–709

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911604"></a>

## IDxcCursor::GetQualifiedName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 712 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetQualifiedName(BOOL includeTemplateArgs,_Outptr_result_maybenull_ BSTR * pResult)
```

Явное объявление · строки 712–712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911605"></a>

## IDxcCursor::GetFormattedName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 717 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetFormattedName(DxcCursorFormatting formatting,_Outptr_result_maybenull_ BSTR * pResult)
```

Явное объявление · строки 717–717

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911606"></a>

## IDxcCursor::GetChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 721 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetChildren(unsigned skip,unsigned top,_Out_ unsigned * pResultLength,_Outptr_result_buffer_maybenull_ (* pResultLength)IDxcCursor *** pResult)
```

Явное объявление · строки 721–721

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911607"></a>

## IDxcCursor::GetSnappedChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 727 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCursor::GetSnappedChild(_In_ IDxcSourceLocation * location,_Outptr_result_maybenull_ IDxcCursor ** pResult)
```

Явное объявление · строки 727–727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911608"></a>

## IDxcDiagnostic::FormatDiagnostic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 734 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::FormatDiagnostic(DxcDiagnosticDisplayOptions options,_Outptr_result_maybenull_ LPSTR * pResult)
```

Явное объявление · строки 734–734

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911609"></a>

## IDxcDiagnostic::GetSeverity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 737 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetSeverity(_Out_ DxcDiagnosticSeverity * pResult)
```

Явное объявление · строки 737–737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911610"></a>

## IDxcDiagnostic::GetLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 739 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetLocation(_Outptr_result_nullonfailure_ IDxcSourceLocation ** pResult)
```

Явное объявление · строки 739–739

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911611"></a>

## IDxcDiagnostic::GetSpelling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 741 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetSpelling(_Outptr_result_maybenull_ LPSTR * pResult)
```

Явное объявление · строки 741–741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911612"></a>

## IDxcDiagnostic::GetCategoryText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 743 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetCategoryText(_Outptr_result_maybenull_ LPSTR * pResult)
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911613"></a>

## IDxcDiagnostic::GetNumRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 744 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetNumRanges(_Out_ unsigned * pResult)
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911614"></a>

## IDxcDiagnostic::GetRangeAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 746 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetRangeAt(unsigned index,_Outptr_result_nullonfailure_ IDxcSourceRange ** pResult)
```

Явное объявление · строки 746–746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911615"></a>

## IDxcDiagnostic::GetNumFixIts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 748 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetNumFixIts(_Out_ unsigned * pResult)
```

Явное объявление · строки 748–748

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911616"></a>

## IDxcDiagnostic::GetFixItAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 750 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcDiagnostic::GetFixItAt(unsigned index,_Outptr_result_nullonfailure_ IDxcSourceRange ** pReplacementRange,_Outptr_result_maybenull_ LPSTR * pText)
```

Явное объявление · строки 750–750

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911617"></a>

## IDxcFile::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 759 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcFile::GetName(_Outptr_result_maybenull_ LPSTR * pResult)
```

Явное объявление · строки 759–759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911618"></a>

## IDxcFile::IsEqualTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 762 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcFile::IsEqualTo(_In_ IDxcFile * other,_Out_ BOOL * pResult)
```

Явное объявление · строки 762–762

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911619"></a>

## IDxcInclusion::GetIncludedFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 769 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcInclusion::GetIncludedFile(_Outptr_result_nullonfailure_ IDxcFile ** pResult)
```

Явное объявление · строки 769–769

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911620"></a>

## IDxcInclusion::GetStackLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 770 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcInclusion::GetStackLength(_Out_ unsigned * pResult)
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911621"></a>

## IDxcInclusion::GetStackItem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 772 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcInclusion::GetStackItem(unsigned index,_Outptr_result_nullonfailure_ IDxcSourceLocation ** pResult)
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911622"></a>

## IDxcIntelliSense::CreateIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 779 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntelliSense::CreateIndex(_Outptr_result_nullonfailure_ IDxcIndex ** index)
```

Явное объявление · строки 779–779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911623"></a>

## IDxcIntelliSense::GetNullLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 780 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntelliSense::GetNullLocation(_Outptr_result_nullonfailure_ IDxcSourceLocation ** location)
```

Явное объявление · строки 780–780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911624"></a>

## IDxcIntelliSense::GetNullRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 783 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntelliSense::GetNullRange(_Outptr_result_nullonfailure_ IDxcSourceRange ** location)
```

Явное объявление · строки 783–783

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911625"></a>

## IDxcIntelliSense::GetRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 785 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntelliSense::GetRange(_In_ IDxcSourceLocation * start,_In_ IDxcSourceLocation * end,_Outptr_result_nullonfailure_ IDxcSourceRange ** location)
```

Явное объявление · строки 785–785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911626"></a>

## IDxcIntelliSense::GetDefaultDiagnosticDisplayOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 787 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntelliSense::GetDefaultDiagnosticDisplayOptions(_Out_ DxcDiagnosticDisplayOptions * pValue)
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911627"></a>

## IDxcIntelliSense::GetDefaultEditingTUOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 790 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntelliSense::GetDefaultEditingTUOptions(_Out_ DxcTranslationUnitFlags * pValue)
```

Явное объявление · строки 790–790

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911628"></a>

## IDxcIntelliSense::CreateUnsavedFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 791 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIntelliSense::CreateUnsavedFile(_In_ LPCSTR fileName,_In_ LPCSTR contents,unsigned contentLength,_Outptr_result_nullonfailure_ IDxcUnsavedFile ** pResult)
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911629"></a>

## IDxcIndex::SetGlobalOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 799 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIndex::SetGlobalOptions(DxcGlobalOptions options)
```

Явное объявление · строки 799–799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911630"></a>

## IDxcIndex::GetGlobalOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 801 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIndex::GetGlobalOptions(_Out_ DxcGlobalOptions * options)
```

Явное объявление · строки 801–801

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911631"></a>

## IDxcIndex::ParseTranslationUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 802 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcIndex::ParseTranslationUnit(_In_z_ const char * source_filename,_In_count_ (num_command_line_args)const char * const * command_line_args,int num_command_line_args,_In_count_ (num_unsaved_files)IDxcUnsavedFile ** unsaved_files,unsigned num_unsaved_files,DxcTranslationUnitFlags options,_Out_ IDxcTranslationUnit ** pTranslationUnit)
```

Явное объявление · строки 802–802

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911632"></a>

## IDxcSourceLocation::IsEqualTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 814 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceLocation::IsEqualTo(_In_ IDxcSourceLocation * other,_Out_ BOOL * pResult)
```

Явное объявление · строки 814–814

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911633"></a>

## IDxcSourceLocation::GetSpellingLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 816 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceLocation::GetSpellingLocation(_Outptr_opt_ IDxcFile ** pFile,_Out_opt_ unsigned * pLine,_Out_opt_ unsigned * pCol,_Out_opt_ unsigned * pOffset)
```

Явное объявление · строки 816–816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911634"></a>

## IDxcSourceLocation::IsNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 819 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceLocation::IsNull(_Out_ BOOL * pResult)
```

Явное объявление · строки 819–819

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911635"></a>

## IDxcSourceLocation::GetPresumedLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 821 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceLocation::GetPresumedLocation(_Outptr_opt_ LPSTR * pFilename,_Out_opt_ unsigned * pLine,_Out_opt_ unsigned * pCol)
```

Явное объявление · строки 821–821

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911636"></a>

## IDxcSourceRange::IsNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 827 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceRange::IsNull(_Out_ BOOL * pValue)
```

Явное объявление · строки 827–827

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911637"></a>

## IDxcSourceRange::GetStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 829 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceRange::GetStart(_Out_ IDxcSourceLocation ** pValue)
```

Явное объявление · строки 829–829

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911638"></a>

## IDxcSourceRange::GetEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 831 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceRange::GetEnd(_Out_ IDxcSourceLocation ** pValue)
```

Явное объявление · строки 831–831

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911639"></a>

## IDxcSourceRange::GetOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 832 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcSourceRange::GetOffsets(_Out_ unsigned * startOffset,_Out_ unsigned * endOffset)
```

Явное объявление · строки 832–832

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911640"></a>

## IDxcToken::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 838 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcToken::GetKind(_Out_ DxcTokenKind * pValue)
```

Явное объявление · строки 838–838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911641"></a>

## IDxcToken::GetLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 840 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcToken::GetLocation(_Out_ IDxcSourceLocation ** pValue)
```

Явное объявление · строки 840–840

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911642"></a>

## IDxcToken::GetExtent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 842 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcToken::GetExtent(_Out_ IDxcSourceRange ** pValue)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911643"></a>

## IDxcToken::GetSpelling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 843 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcToken::GetSpelling(_Out_ LPSTR * pValue)
```

Явное объявление · строки 843–843

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911644"></a>

## IDxcTranslationUnit::GetCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 849 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetCursor(_Out_ IDxcCursor ** pCursor)
```

Явное объявление · строки 849–849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911645"></a>

## IDxcTranslationUnit::Tokenize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 851 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::Tokenize(_In_ IDxcSourceRange * range,_Outptr_result_buffer_maybenull_ (* pTokenCount)IDxcToken *** pTokens,_Out_ unsigned * pTokenCount)
```

Явное объявление · строки 851–851

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911646"></a>

## IDxcTranslationUnit::GetLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 855 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetLocation(_In_ IDxcFile * file,unsigned line,unsigned column,_Outptr_result_nullonfailure_ IDxcSourceLocation ** pResult)
```

Явное объявление · строки 855–855

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911647"></a>

## IDxcTranslationUnit::GetNumDiagnostics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 858 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetNumDiagnostics(_Out_ unsigned * pValue)
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911648"></a>

## IDxcTranslationUnit::GetDiagnostic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 860 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetDiagnostic(unsigned index,_Outptr_result_nullonfailure_ IDxcDiagnostic ** pValue)
```

Явное объявление · строки 860–860

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911649"></a>

## IDxcTranslationUnit::GetFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 863 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetFile(_In_ const char * name,_Outptr_result_nullonfailure_ IDxcFile ** pResult)
```

Явное объявление · строки 863–863

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911650"></a>

## IDxcTranslationUnit::GetFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 866 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetFileName(_Outptr_result_maybenull_ LPSTR * pResult)
```

Явное объявление · строки 866–866

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911651"></a>

## IDxcTranslationUnit::Reparse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 867 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::Reparse(_In_count_ (num_unsaved_files)IDxcUnsavedFile ** unsaved_files,unsigned num_unsaved_files)
```

Явное объявление · строки 867–867

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911652"></a>

## IDxcTranslationUnit::GetCursorForLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 871 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetCursorForLocation(_In_ IDxcSourceLocation * location,_Outptr_result_nullonfailure_ IDxcCursor ** pResult)
```

Явное объявление · строки 871–871

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911653"></a>

## IDxcTranslationUnit::GetLocationForOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 873 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetLocationForOffset(_In_ IDxcFile * file,unsigned offset,_Outptr_result_nullonfailure_ IDxcSourceLocation ** pResult)
```

Явное объявление · строки 873–873

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911654"></a>

## IDxcTranslationUnit::GetSkippedRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 876 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetSkippedRanges(_In_ IDxcFile * file,_Out_ unsigned * pResultCount,_Outptr_result_buffer_ (* pResultCount)IDxcSourceRange *** pResult)
```

Явное объявление · строки 876–876

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911655"></a>

## IDxcTranslationUnit::GetDiagnosticDetails

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 880 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetDiagnosticDetails(unsigned index,DxcDiagnosticDisplayOptions options,_Out_ unsigned * errorCode,_Out_ unsigned * errorLine,_Out_ unsigned * errorColumn,_Out_ BSTR * errorFile,_Out_ unsigned * errorOffset,_Out_ unsigned * errorLength,_Out_ BSTR * errorMessage)
```

Явное объявление · строки 880–880

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911656"></a>

## IDxcTranslationUnit::GetInclusionList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 885 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::GetInclusionList(_Out_ unsigned * pResultCount,_Outptr_result_buffer_ (* pResultCount)IDxcInclusion *** pResult)
```

Явное объявление · строки 885–885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911657"></a>

## IDxcTranslationUnit::CodeCompleteAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 888 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcTranslationUnit::CodeCompleteAt(_In_ const char * fileName,unsigned line,unsigned column,_In_ IDxcUnsavedFile ** pUnsavedFiles,unsigned numUnsavedFiles,_In_ DxcCodeCompleteFlags options,_Outptr_result_nullonfailure_ IDxcCodeCompleteResults ** pResult)
```

Явное объявление · строки 888–888

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911658"></a>

## IDxcType::GetSpelling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 898 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcType::GetSpelling(_Outptr_result_z_ LPSTR * pResult)
```

Явное объявление · строки 898–898

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911659"></a>

## IDxcType::IsEqualTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 899 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcType::IsEqualTo(_In_ IDxcType * other,_Out_ BOOL * pResult)
```

Явное объявление · строки 899–899

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911660"></a>

## IDxcType::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 901 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcType::GetKind(_Out_ DxcTypeKind * pResult)
```

Явное объявление · строки 901–901

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911661"></a>

## IDxcUnsavedFile::GetFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 907 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUnsavedFile::GetFileName(_Outptr_result_z_ LPSTR * pFileName)
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911662"></a>

## IDxcUnsavedFile::GetContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 909 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUnsavedFile::GetContents(_Outptr_result_z_ LPSTR * pContents)
```

Явное объявление · строки 909–909

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911663"></a>

## IDxcUnsavedFile::GetLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 910 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcUnsavedFile::GetLength(_Out_ unsigned * pLength)
```

Явное объявление · строки 910–910

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911664"></a>

## IDxcCodeCompleteResults::GetNumResults

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 916 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCodeCompleteResults::GetNumResults(_Out_ unsigned * pResult)
```

Явное объявление · строки 916–916

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911665"></a>

## IDxcCodeCompleteResults::GetResultAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 918 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCodeCompleteResults::GetResultAt(unsigned index,_Outptr_result_nullonfailure_ IDxcCompletionResult ** pResult)
```

Явное объявление · строки 918–918

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911666"></a>

## IDxcCompletionResult::GetCursorKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 926 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompletionResult::GetCursorKind(_Out_ DxcCursorKind * pResult)
```

Явное объявление · строки 926–926

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911667"></a>

## IDxcCompletionResult::GetCompletionString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 927 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompletionResult::GetCompletionString(_Outptr_result_nullonfailure_ IDxcCompletionString ** pResult)
```

Явное объявление · строки 927–927

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911668"></a>

## IDxcCompletionString::GetNumCompletionChunks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 935 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompletionString::GetNumCompletionChunks(_Out_ unsigned * pResult)
```

Явное объявление · строки 935–935

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911669"></a>

## IDxcCompletionString::GetCompletionChunkKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 936 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompletionString::GetCompletionChunkKind(unsigned chunkNumber,_Out_ DxcCompletionChunkKind * pResult)
```

Явное объявление · строки 936–936

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911670"></a>

## IDxcCompletionString::GetCompletionChunkText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcisense.h, строка 939 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcCompletionString::GetCompletionChunkText(unsigned chunkNumber,_Out_ LPSTR * pResult)
```

Явное объявление · строки 939–939

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911671"></a>

## IDxcPixType::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 22 · prototype

```
STDMETHODIMP IDxcPixType::GetName(_Outptr_result_z_ BSTR * Name)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911672"></a>

## IDxcPixType::GetSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 24 · prototype

```
STDMETHODIMP IDxcPixType::GetSizeInBits(_Out_ DWORD * GetSizeInBits)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911673"></a>

## IDxcPixType::UnAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 26 · prototype

```
STDMETHODIMP IDxcPixType::UnAlias(_COM_Outptr_ IDxcPixType ** ppBaseType)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911674"></a>

## IDxcPixArrayType::GetNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 40 · prototype

```
STDMETHODIMP IDxcPixArrayType::GetNumElements(_Out_ DWORD * ppNumElements)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911675"></a>

## IDxcPixArrayType::GetIndexedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 43 · prototype

```
STDMETHODIMP IDxcPixArrayType::GetIndexedType(_COM_Outptr_ IDxcPixType ** ppElementType)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911676"></a>

## IDxcPixArrayType::GetElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 46 · prototype

```
STDMETHODIMP IDxcPixArrayType::GetElementType(_COM_Outptr_ IDxcPixType ** ppElementType)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911677"></a>

## IDxcPixStructField0::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 51 · prototype

```
STDMETHODIMP IDxcPixStructField0::GetName(_Outptr_result_z_ BSTR * Name)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911678"></a>

## IDxcPixStructField0::GetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 53 · prototype

```
STDMETHODIMP IDxcPixStructField0::GetType(_COM_Outptr_ IDxcPixType ** ppType)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911679"></a>

## IDxcPixStructField0::GetOffsetInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 55 · prototype

```
STDMETHODIMP IDxcPixStructField0::GetOffsetInBits(_Out_ DWORD * pOffsetInBits)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911680"></a>

## IDxcPixStructField::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 60 · prototype

```
STDMETHODIMP IDxcPixStructField::GetName(_Outptr_result_z_ BSTR * Name)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911681"></a>

## IDxcPixStructField::GetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 62 · prototype

```
STDMETHODIMP IDxcPixStructField::GetType(_COM_Outptr_ IDxcPixType ** ppType)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911682"></a>

## IDxcPixStructField::GetOffsetInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 64 · prototype

```
STDMETHODIMP IDxcPixStructField::GetOffsetInBits(_Out_ DWORD * pOffsetInBits)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911683"></a>

## IDxcPixStructField::GetFieldSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 66 · prototype

```
STDMETHODIMP IDxcPixStructField::GetFieldSizeInBits(_Out_ DWORD * pFieldSizeInBits)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911684"></a>

## IDxcPixStructType::GetNumFields

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 71 · prototype

```
STDMETHODIMP IDxcPixStructType::GetNumFields(_Out_ DWORD * ppNumFields)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911685"></a>

## IDxcPixStructType::GetFieldByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 74 · prototype

```
STDMETHODIMP IDxcPixStructType::GetFieldByIndex(DWORD dwIndex,_COM_Outptr_ IDxcPixStructField ** ppField)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911686"></a>

## IDxcPixStructType::GetFieldByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 77 · prototype

```
STDMETHODIMP IDxcPixStructType::GetFieldByName(_In_ LPCWSTR lpName,_COM_Outptr_ IDxcPixStructField ** ppField)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911687"></a>

## IDxcPixStructType2::GetBaseType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 83 · prototype

```
STDMETHODIMP IDxcPixStructType2::GetBaseType(_COM_Outptr_ IDxcPixType ** ppType)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911688"></a>

## IDxcPixDxilStorage::AccessField

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 89 · prototype

```
STDMETHODIMP IDxcPixDxilStorage::AccessField(_In_ LPCWSTR Name,_COM_Outptr_ IDxcPixDxilStorage ** ppResult)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911689"></a>

## IDxcPixDxilStorage::Index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 92 · prototype

```
STDMETHODIMP IDxcPixDxilStorage::Index(_In_ DWORD Index,_COM_Outptr_ IDxcPixDxilStorage ** ppResult)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911690"></a>

## IDxcPixDxilStorage::GetRegisterNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 95 · prototype

```
STDMETHODIMP IDxcPixDxilStorage::GetRegisterNumber(_Out_ DWORD * pRegNum)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911691"></a>

## IDxcPixDxilStorage::GetIsAlive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 97 · prototype

```
STDMETHODIMP IDxcPixDxilStorage::GetIsAlive()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911692"></a>

## IDxcPixDxilStorage::GetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 99 · prototype

```
STDMETHODIMP IDxcPixDxilStorage::GetType(_COM_Outptr_ IDxcPixType ** ppType)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911693"></a>

## IDxcPixVariable::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 104 · prototype

```
STDMETHODIMP IDxcPixVariable::GetName(_Outptr_result_z_ BSTR * Name)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911694"></a>

## IDxcPixVariable::GetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 106 · prototype

```
STDMETHODIMP IDxcPixVariable::GetType(_COM_Outptr_ IDxcPixType ** ppType)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911695"></a>

## IDxcPixVariable::GetStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 109 · prototype

```
STDMETHODIMP IDxcPixVariable::GetStorage(_COM_Outptr_ IDxcPixDxilStorage ** ppStorage)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911696"></a>

## IDxcPixDxilLiveVariables::GetCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 114 · prototype

```
STDMETHODIMP IDxcPixDxilLiveVariables::GetCount(_Out_ DWORD * dwSize)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911697"></a>

## IDxcPixDxilLiveVariables::GetVariableByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 117 · prototype

```
STDMETHODIMP IDxcPixDxilLiveVariables::GetVariableByIndex(_In_ DWORD Index,_COM_Outptr_ IDxcPixVariable ** ppVariable)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911698"></a>

## IDxcPixDxilLiveVariables::GetVariableByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 121 · prototype

```
STDMETHODIMP IDxcPixDxilLiveVariables::GetVariableByName(_In_ LPCWSTR Name,_COM_Outptr_ IDxcPixVariable ** ppVariable)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911699"></a>

## IDxcPixDxilInstructionOffsets::GetCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 127 · prototype

```
DWORD IDxcPixDxilInstructionOffsets::GetCount()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911700"></a>

## IDxcPixDxilInstructionOffsets::GetOffsetByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 129 · prototype

```
DWORD IDxcPixDxilInstructionOffsets::GetOffsetByIndex(_In_ DWORD Index)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911701"></a>

## IDxcPixDxilSourceLocations::GetCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 134 · prototype

```
DWORD IDxcPixDxilSourceLocations::GetCount()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911702"></a>

## IDxcPixDxilSourceLocations::GetLineNumberByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 135 · prototype

```
DWORD IDxcPixDxilSourceLocations::GetLineNumberByIndex(_In_ DWORD Index)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911703"></a>

## IDxcPixDxilSourceLocations::GetColumnByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 136 · prototype

```
DWORD IDxcPixDxilSourceLocations::GetColumnByIndex(_In_ DWORD Index)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911704"></a>

## IDxcPixDxilSourceLocations::GetFileNameByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 137 · prototype

```
STDMETHODIMP IDxcPixDxilSourceLocations::GetFileNameByIndex(_In_ DWORD Index,_Outptr_result_z_ BSTR * Name)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911705"></a>

## IDxcPixDxilDebugInfo::GetLiveVariablesAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 143 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfo::GetLiveVariablesAt(_In_ DWORD InstructionOffset,_COM_Outptr_ IDxcPixDxilLiveVariables ** ppLiveVariables)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911706"></a>

## IDxcPixDxilDebugInfo::IsVariableInRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 148 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfo::IsVariableInRegister(_In_ DWORD InstructionOffset,_In_ const wchar_t * VariableName)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911707"></a>

## IDxcPixDxilDebugInfo::GetFunctionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 152 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfo::GetFunctionName(_In_ DWORD InstructionOffset,_Outptr_result_z_ BSTR * ppFunctionName)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911708"></a>

## IDxcPixDxilDebugInfo::GetStackDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 155 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfo::GetStackDepth(_In_ DWORD InstructionOffset,_Out_ DWORD * StackDepth)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911709"></a>

## IDxcPixDxilDebugInfo::InstructionOffsetsFromSourceLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 158 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfo::InstructionOffsetsFromSourceLocation(_In_ const wchar_t * FileName,_In_ DWORD SourceLine,_In_ DWORD SourceColumn,_COM_Outptr_ IDxcPixDxilInstructionOffsets ** ppOffsets)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911710"></a>

## IDxcPixDxilDebugInfo::SourceLocationsFromInstructionOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 163 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfo::SourceLocationsFromInstructionOffset(_In_ DWORD InstructionOffset,_COM_Outptr_ IDxcPixDxilSourceLocations ** ppSourceLocations)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911711"></a>

## IDxcPixCompilationInfo::GetSourceFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 171 · prototype

```
STDMETHODIMP IDxcPixCompilationInfo::GetSourceFile(_In_ DWORD SourceFileOrdinal,_Outptr_result_z_ BSTR * pSourceName,_Outptr_result_z_ BSTR * pSourceContents)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911712"></a>

## IDxcPixCompilationInfo::GetArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 174 · prototype

```
STDMETHODIMP IDxcPixCompilationInfo::GetArguments(_Outptr_result_z_ BSTR * pArguments)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911713"></a>

## IDxcPixCompilationInfo::GetMacroDefinitions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 176 · prototype

```
STDMETHODIMP IDxcPixCompilationInfo::GetMacroDefinitions(_Outptr_result_z_ BSTR * pMacroDefinitions)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911714"></a>

## IDxcPixCompilationInfo::GetEntryPointFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 178 · prototype

```
STDMETHODIMP IDxcPixCompilationInfo::GetEntryPointFile(_Outptr_result_z_ BSTR * pEntryPointFile)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911715"></a>

## IDxcPixCompilationInfo::GetHlslTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 179 · prototype

```
STDMETHODIMP IDxcPixCompilationInfo::GetHlslTarget(_Outptr_result_z_ BSTR * pHlslTarget)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911716"></a>

## IDxcPixCompilationInfo::GetEntryPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 180 · prototype

```
STDMETHODIMP IDxcPixCompilationInfo::GetEntryPoint(_Outptr_result_z_ BSTR * pEntryPoint)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911717"></a>

## IDxcPixDxilDebugInfoFactory::NewDxcPixDxilDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 185 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfoFactory::NewDxcPixDxilDebugInfo(_COM_Outptr_ IDxcPixDxilDebugInfo ** ppDxilDebugInfo)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911718"></a>

## IDxcPixDxilDebugInfoFactory::NewDxcPixCompilationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxcpix.h, строка 187 · prototype

```
STDMETHODIMP IDxcPixDxilDebugInfoFactory::NewDxcPixCompilationInfo(_COM_Outptr_ IDxcPixCompilationInfo ** ppCompilationInfo)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911719"></a>

## IDxcRewriter::RemoveUnusedGlobals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxctools.h, строка 28 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcRewriter::RemoveUnusedGlobals(_In_ IDxcBlobEncoding * pSource,_In_z_ LPCWSTR entryPoint,_In_count_ (defineCount)DxcDefine * pDefines,_In_ UINT32 defineCount,_In_count_ (argCount)LPCSTR * pArgs,_In_ UINT32 argCount,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911720"></a>

## IDxcRewriter::RewriteUnchanged

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxctools.h, строка 36 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcRewriter::RewriteUnchanged(_In_ IDxcBlobEncoding * pSource,_In_count_ (defineCount)DxcDefine * pDefines,_In_ UINT32 defineCount,_In_count_ (argCount)LPCSTR * pArgs,_In_ UINT32 argCount,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911721"></a>

## IDxcRewriter::RewriteUnchangedWithInclude

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxctools.h, строка 42 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcRewriter::RewriteUnchangedWithInclude(_In_ IDxcBlobEncoding * pSource,_In_opt_ LPCWSTR pSourceName,_In_count_ (defineCount)DxcDefine * pDefines,_In_ UINT32 defineCount,_In_count_ (argCount)LPCSTR * pArgs,_In_ UINT32 argCount,_In_opt_ IDxcIncludeHandler * pIncludeHandler,_In_ UINT32 rewriteOption,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911722"></a>

## IDxcRewriter2::RewriteWithOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/dxctools.h, строка 70 · prototype

```
HRESULT STDMETHODCALLTYPE IDxcRewriter2::RewriteWithOptions(_In_ IDxcBlobEncoding * pSource,_In_opt_ LPCWSTR pSourceName,_In_count_ (argCount)LPCWSTR * pArguments,_In_ UINT32 argCount,_In_count_ (defineCount)DxcDefine * pDefines,_In_ UINT32 defineCount,_In_opt_ IDxcIncludeHandler * pIncludeHandler,_COM_Outptr_ IDxcOperationResult ** ppResult)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1911723"></a>

## LLVMVerifyModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Analysis.h, строка 45 · prototype

```
LLVMBool LLVMVerifyModule(LLVMModuleRef M,LLVMVerifierFailureAction Action,char ** OutMessage)
```

Комментарий исходника

```
Verifies that a module is valid, taking the specified action if not.
Optionally returns a human-readable description of any invalid constructs.
OutMessage must be disposed with LLVMDisposeMessage.
```

<a id="sym-1911724"></a>

## LLVMVerifyFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Analysis.h, строка 50 · prototype

```
LLVMBool LLVMVerifyFunction(LLVMValueRef Fn,LLVMVerifierFailureAction Action)
```

Комментарий исходника

```
Verifies that a single function is valid, taking the specified action. Useful
for debugging.
```

<a id="sym-1911725"></a>

## LLVMViewFunctionCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Analysis.h, строка 54 · prototype

```
void LLVMViewFunctionCFG(LLVMValueRef Fn)
```

Комментарий исходника

```
Open up a ghostview window that displays the CFG of the current function.
Useful for debugging.
```

<a id="sym-1911726"></a>

## LLVMViewFunctionCFGOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Analysis.h, строка 55 · prototype

```
void LLVMViewFunctionCFGOnly(LLVMValueRef Fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911727"></a>

## LLVMParseBitcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitReader.h, строка 38 · prototype

```
LLVMBool LLVMParseBitcode(LLVMMemoryBufferRef MemBuf,LLVMModuleRef * OutModule,char ** OutMessage)
```

Комментарий исходника

```
Builds a module from the bitcode in the specified memory buffer, returning a
reference to the module via the OutModule parameter. Returns 0 on success.
Optionally returns a human-readable error message via OutMessage.
```

<a id="sym-1911728"></a>

## LLVMParseBitcodeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitReader.h, строка 41 · prototype

```
LLVMBool LLVMParseBitcodeInContext(LLVMContextRef ContextRef,LLVMMemoryBufferRef MemBuf,LLVMModuleRef * OutModule,char ** OutMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911729"></a>

## LLVMGetBitcodeModuleInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitReader.h, строка 48 · prototype

```
LLVMBool LLVMGetBitcodeModuleInContext(LLVMContextRef ContextRef,LLVMMemoryBufferRef MemBuf,LLVMModuleRef * OutM,char ** OutMessage)
```

Комментарий исходника

```
Reads a module from the specified path, returning via the OutMP parameter
a module provider which performs lazy deserialization. Returns 0 on success.
Optionally returns a human-readable error message via OutMessage.
```

<a id="sym-1911730"></a>

## LLVMGetBitcodeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitReader.h, строка 53 · prototype

```
LLVMBool LLVMGetBitcodeModule(LLVMMemoryBufferRef MemBuf,LLVMModuleRef * OutM,char ** OutMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911731"></a>

## LLVMGetBitcodeModuleProviderInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitReader.h, строка 58 · prototype

```
LLVMBool LLVMGetBitcodeModuleProviderInContext(LLVMContextRef ContextRef,LLVMMemoryBufferRef MemBuf,LLVMModuleProviderRef * OutMP,char ** OutMessage)
```

Комментарий исходника

```
Deprecated: Use LLVMGetBitcodeModuleInContext instead.
```

<a id="sym-1911732"></a>

## LLVMGetBitcodeModuleProvider

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitReader.h, строка 64 · prototype

```
LLVMBool LLVMGetBitcodeModuleProvider(LLVMMemoryBufferRef MemBuf,LLVMModuleProviderRef * OutMP,char ** OutMessage)
```

Комментарий исходника

```
Deprecated: Use LLVMGetBitcodeModule instead.
```

<a id="sym-1911733"></a>

## LLVMWriteBitcodeToFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitWriter.h, строка 38 · prototype

```
int LLVMWriteBitcodeToFile(LLVMModuleRef M,const char * Path)
```

Комментарий исходника

```
Writes a module to the specified path. Returns 0 on success.
```

<a id="sym-1911734"></a>

## LLVMWriteBitcodeToFD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitWriter.h, строка 41 · prototype

```
int LLVMWriteBitcodeToFD(LLVMModuleRef M,int FD,int ShouldClose,int Unbuffered)
```

Комментарий исходника

```
Writes a module to an open file descriptor. Returns 0 on success.
```

<a id="sym-1911735"></a>

## LLVMWriteBitcodeToFileHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitWriter.h, строка 46 · prototype

```
int LLVMWriteBitcodeToFileHandle(LLVMModuleRef M,int Handle)
```

Комментарий исходника

```
Deprecated for LLVMWriteBitcodeToFD. Writes a module to an open file
descriptor. Returns 0 on success. Closes the Handle.
```

<a id="sym-1911736"></a>

## LLVMWriteBitcodeToMemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/BitWriter.h, строка 49 · prototype

```
LLVMMemoryBufferRef LLVMWriteBitcodeToMemoryBuffer(LLVMModuleRef M)
```

Комментарий исходника

```
Writes a module to a new memory buffer and returns it.
```

<a id="sym-1911737"></a>

## LLVMInitializeCore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 424 · prototype

```
void LLVMInitializeCore(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911738"></a>

## LLVMShutdown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 429 · prototype

```
void LLVMShutdown(void)
```

Комментарий исходника

```
Deallocate and destroy all ManagedStatic variables.
@see llvm::llvm_shutdown
@see ManagedStatic
```

<a id="sym-1911739"></a>

## LLVMCreateMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 434 · prototype

```
char * LLVMCreateMessage(const char * Message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911740"></a>

## LLVMDisposeMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 435 · prototype

```
void LLVMDisposeMessage(char * Message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911741"></a>

## LLVMInstallFatalErrorHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 446 · prototype

```
void LLVMInstallFatalErrorHandler(LLVMFatalErrorHandler Handler)
```

Комментарий исходника

```
Install a fatal error handler. By default, if LLVM detects a fatal error, it
will call exit(1). This may not be appropriate in many contexts. For example,
doing exit(1) will bypass many crash reporting/tracing system tools. This
function allows you to install a callback that will be invoked prior to the
call to exit(1).
```

<a id="sym-1911742"></a>

## LLVMResetFatalErrorHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 452 · prototype

```
void LLVMResetFatalErrorHandler(void)
```

Комментарий исходника

```
Reset the fatal error handler. This resets LLVM's fatal error handling
behavior to the default.
```

<a id="sym-1911743"></a>

## LLVMEnablePrettyStackTrace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 459 · prototype

```
void LLVMEnablePrettyStackTrace(void)
```

Комментарий исходника

```
Enable LLVM's built-in stack trace code. This intercepts the OS's crash
signals and prints which component of LLVM you were in at the time if the
crash.
```

<a id="sym-1911744"></a>

## LLVMContextCreate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 482 · prototype

```
LLVMContextRef LLVMContextCreate(void)
```

Комментарий исходника

```
Create a new context.

Every call to this function should be paired with a call to
LLVMContextDispose() or the context will leak memory.
```

<a id="sym-1911745"></a>

## LLVMGetGlobalContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 487 · prototype

```
LLVMContextRef LLVMGetGlobalContext(void)
```

Комментарий исходника

```
Obtain the global context instance.
```

<a id="sym-1911746"></a>

## LLVMContextSetDiagnosticHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 492 · prototype

```
void LLVMContextSetDiagnosticHandler(LLVMContextRef C,LLVMDiagnosticHandler Handler,void * DiagnosticContext)
```

Комментарий исходника

```
Set the diagnostic handler for this context.
```

<a id="sym-1911747"></a>

## LLVMContextSetYieldCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 501 · prototype

```
void LLVMContextSetYieldCallback(LLVMContextRef C,LLVMYieldCallback Callback,void * OpaqueHandle)
```

Комментарий исходника

```
Set the yield callback function for this context.

@see LLVMContext::setYieldCallback()
```

<a id="sym-1911748"></a>

## LLVMContextDispose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 510 · prototype

```
void LLVMContextDispose(LLVMContextRef C)
```

Комментарий исходника

```
Destroy a context instance.

This should be called for every call to LLVMContextCreate() or memory
will be leaked.
```

<a id="sym-1911749"></a>

## LLVMGetDiagInfoDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 518 · prototype

```
char * LLVMGetDiagInfoDescription(LLVMDiagnosticInfoRef DI)
```

Комментарий исходника

```
Return a string representation of the DiagnosticInfo. Use
LLVMDisposeMessage to free the string.

@see DiagnosticInfo::print()
```

<a id="sym-1911750"></a>

## LLVMGetDiagInfoSeverity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 525 · prototype

```
LLVMDiagnosticSeverity LLVMGetDiagInfoSeverity(LLVMDiagnosticInfoRef DI)
```

Комментарий исходника

```
Return an enum LLVMDiagnosticSeverity.

@see DiagnosticInfo::getSeverity()
```

<a id="sym-1911751"></a>

## LLVMGetMDKindIDInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 527 · prototype

```
unsigned LLVMGetMDKindIDInContext(LLVMContextRef C,const char * Name,unsigned SLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911752"></a>

## LLVMGetMDKindID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 529 · prototype

```
unsigned LLVMGetMDKindID(const char * Name,unsigned SLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911753"></a>

## LLVMModuleCreateWithName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 554 · prototype

```
LLVMModuleRef LLVMModuleCreateWithName(const char * ModuleID)
```

Комментарий исходника

```
Create a new, empty module in the global context.

This is equivalent to calling LLVMModuleCreateWithNameInContext with
LLVMGetGlobalContext() as the context parameter.

Every invocation should be paired with LLVMDisposeModule() or memory
will be leaked.
```

<a id="sym-1911754"></a>

## LLVMModuleCreateWithNameInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 562 · prototype

```
LLVMModuleRef LLVMModuleCreateWithNameInContext(const char * ModuleID,LLVMContextRef C)
```

Комментарий исходника

```
Create a new, empty module in a specific context.

Every invocation should be paired with LLVMDisposeModule() or memory
will be leaked.
```

<a id="sym-1911755"></a>

## LLVMCloneModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 567 · prototype

```
LLVMModuleRef LLVMCloneModule(LLVMModuleRef M)
```

Комментарий исходника

```
Return an exact copy of the specified module.
```

<a id="sym-1911756"></a>

## LLVMDisposeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 575 · prototype

```
void LLVMDisposeModule(LLVMModuleRef M)
```

Комментарий исходника

```
Destroy a module instance.

This must be called for every created module or memory will be
leaked.
```

<a id="sym-1911757"></a>

## LLVMGetDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 582 · prototype

```
const char * LLVMGetDataLayout(LLVMModuleRef M)
```

Комментарий исходника

```
Obtain the data layout for a module.

@see Module::getDataLayout()
```

<a id="sym-1911758"></a>

## LLVMSetDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 589 · prototype

```
void LLVMSetDataLayout(LLVMModuleRef M,const char * Triple)
```

Комментарий исходника

```
Set the data layout for a module.

@see Module::setDataLayout()
```

<a id="sym-1911759"></a>

## LLVMGetTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 596 · prototype

```
const char * LLVMGetTarget(LLVMModuleRef M)
```

Комментарий исходника

```
Obtain the target triple for a module.

@see Module::getTargetTriple()
```

<a id="sym-1911760"></a>

## LLVMSetTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 603 · prototype

```
void LLVMSetTarget(LLVMModuleRef M,const char * Triple)
```

Комментарий исходника

```
Set the target triple for a module.

@see Module::setTargetTriple()
```

<a id="sym-1911761"></a>

## LLVMDumpModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 610 · prototype

```
void LLVMDumpModule(LLVMModuleRef M)
```

Комментарий исходника

```
Dump a representation of a module to stderr.

@see Module::dump()
```

<a id="sym-1911762"></a>

## LLVMPrintModuleToFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 618 · prototype

```
LLVMBool LLVMPrintModuleToFile(LLVMModuleRef M,const char * Filename,char ** ErrorMessage)
```

Комментарий исходника

```
Print a representation of a module to a file. The ErrorMessage needs to be
disposed with LLVMDisposeMessage. Returns 0 on success, 1 otherwise.

@see Module::print()
```

<a id="sym-1911763"></a>

## LLVMPrintModuleToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 627 · prototype

```
char * LLVMPrintModuleToString(LLVMModuleRef M)
```

Комментарий исходника

```
Return a string representation of the module. Use
LLVMDisposeMessage to free the string.

@see Module::print()
```

<a id="sym-1911764"></a>

## LLVMSetModuleInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 634 · prototype

```
void LLVMSetModuleInlineAsm(LLVMModuleRef M,const char * Asm)
```

Комментарий исходника

```
Set inline assembly for a module.

@see Module::setModuleInlineAsm()
```

<a id="sym-1911765"></a>

## LLVMGetModuleContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 641 · prototype

```
LLVMContextRef LLVMGetModuleContext(LLVMModuleRef M)
```

Комментарий исходника

```
Obtain the context to which this module is associated.

@see Module::getContext()
```

<a id="sym-1911766"></a>

## LLVMGetTypeByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 646 · prototype

```
LLVMTypeRef LLVMGetTypeByName(LLVMModuleRef M,const char * Name)
```

Комментарий исходника

```
Obtain a Type from a module by its registered name.
```

<a id="sym-1911767"></a>

## LLVMGetNamedMetadataNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 653 · prototype

```
unsigned LLVMGetNamedMetadataNumOperands(LLVMModuleRef M,const char * name)
```

Комментарий исходника

```
Obtain the number of operands for named metadata in a module.

@see llvm::Module::getNamedMetadata()
```

<a id="sym-1911768"></a>

## LLVMGetNamedMetadataOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 666 · prototype

```
void LLVMGetNamedMetadataOperands(LLVMModuleRef M,const char * name,LLVMValueRef * Dest)
```

Комментарий исходника

```
Obtain the named metadata operands for a module.

The passed LLVMValueRef pointer should refer to an array of
LLVMValueRef at least LLVMGetNamedMetadataNumOperands long. This
array will be populated with the LLVMValueRef instances. Each
instance corresponds to a llvm::MDNode.

@see llvm::Module::getNamedMetadata()
@see llvm::MDNode::getOperand()
```

<a id="sym-1911769"></a>

## LLVMAddNamedMetadataOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 674 · prototype

```
void LLVMAddNamedMetadataOperand(LLVMModuleRef M,const char * name,LLVMValueRef Val)
```

Комментарий исходника

```
Add an operand to named metadata.

@see llvm::Module::getNamedMetadata()
@see llvm::MDNode::addOperand()
```

<a id="sym-1911770"></a>

## LLVMAddFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 682 · prototype

```
LLVMValueRef LLVMAddFunction(LLVMModuleRef M,const char * Name,LLVMTypeRef FunctionTy)
```

Комментарий исходника

```
Add a function to a module under a specified name.

@see llvm::Function::Create()
```

<a id="sym-1911771"></a>

## LLVMGetNamedFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 692 · prototype

```
LLVMValueRef LLVMGetNamedFunction(LLVMModuleRef M,const char * Name)
```

Комментарий исходника

```
Obtain a Function value from a Module by its name.

The returned value corresponds to a llvm::Function value.

@see llvm::Module::getFunction()
```

<a id="sym-1911772"></a>

## LLVMGetFirstFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 699 · prototype

```
LLVMValueRef LLVMGetFirstFunction(LLVMModuleRef M)
```

Комментарий исходника

```
Obtain an iterator to the first Function in a Module.

@see llvm::Module::begin()
```

<a id="sym-1911773"></a>

## LLVMGetLastFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 706 · prototype

```
LLVMValueRef LLVMGetLastFunction(LLVMModuleRef M)
```

Комментарий исходника

```
Obtain an iterator to the last Function in a Module.

@see llvm::Module::end()
```

<a id="sym-1911774"></a>

## LLVMGetNextFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 714 · prototype

```
LLVMValueRef LLVMGetNextFunction(LLVMValueRef Fn)
```

Комментарий исходника

```
Advance a Function iterator to the next Function.

Returns NULL if the iterator was already at the end and there are no more
functions.
```

<a id="sym-1911775"></a>

## LLVMGetPreviousFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 722 · prototype

```
LLVMValueRef LLVMGetPreviousFunction(LLVMValueRef Fn)
```

Комментарий исходника

```
Decrement a Function iterator to the previous Function.

Returns NULL if the iterator was already at the beginning and there are
no previous functions.
```

<a id="sym-1911776"></a>

## LLVMGetTypeKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 762 · prototype

```
LLVMTypeKind LLVMGetTypeKind(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain the enumerated type of a Type instance.

@see llvm::Type:getTypeID()
```

<a id="sym-1911777"></a>

## LLVMTypeIsSized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 771 · prototype

```
LLVMBool LLVMTypeIsSized(LLVMTypeRef Ty)
```

Комментарий исходника

```
Whether the type has a known size.

Things that don't have a size are abstract types, labels, and void.a

@see llvm::Type::isSized()
```

<a id="sym-1911778"></a>

## LLVMGetTypeContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 778 · prototype

```
LLVMContextRef LLVMGetTypeContext(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain the context to which this type instance is associated.

@see llvm::Type::getContext()
```

<a id="sym-1911779"></a>

## LLVMDumpType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 785 · prototype

```
void LLVMDumpType(LLVMTypeRef Val)
```

Комментарий исходника

```
Dump a representation of a type to stderr.

@see llvm::Type::dump()
```

<a id="sym-1911780"></a>

## LLVMPrintTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 793 · prototype

```
char * LLVMPrintTypeToString(LLVMTypeRef Val)
```

Комментарий исходника

```
Return a string representation of the type. Use
LLVMDisposeMessage to free the string.

@see llvm::Type::print()
```

<a id="sym-1911781"></a>

## LLVMInt1TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 806 · prototype

```
LLVMTypeRef LLVMInt1TypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Obtain an integer type from a context with specified bit width.
```

<a id="sym-1911782"></a>

## LLVMInt8TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 807 · prototype

```
LLVMTypeRef LLVMInt8TypeInContext(LLVMContextRef C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911783"></a>

## LLVMInt16TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 808 · prototype

```
LLVMTypeRef LLVMInt16TypeInContext(LLVMContextRef C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911784"></a>

## LLVMInt32TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 809 · prototype

```
LLVMTypeRef LLVMInt32TypeInContext(LLVMContextRef C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911785"></a>

## LLVMInt64TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 810 · prototype

```
LLVMTypeRef LLVMInt64TypeInContext(LLVMContextRef C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911786"></a>

## LLVMIntTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 811 · prototype

```
LLVMTypeRef LLVMIntTypeInContext(LLVMContextRef C,unsigned NumBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911787"></a>

## LLVMInt1Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 817 · prototype

```
LLVMTypeRef LLVMInt1Type(void)
```

Комментарий исходника

```
Obtain an integer type from the global context with a specified bit
width.
```

<a id="sym-1911788"></a>

## LLVMInt8Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 818 · prototype

```
LLVMTypeRef LLVMInt8Type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911789"></a>

## LLVMInt16Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 819 · prototype

```
LLVMTypeRef LLVMInt16Type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911790"></a>

## LLVMInt32Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 820 · prototype

```
LLVMTypeRef LLVMInt32Type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911791"></a>

## LLVMInt64Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 821 · prototype

```
LLVMTypeRef LLVMInt64Type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911792"></a>

## LLVMIntType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 822 · prototype

```
LLVMTypeRef LLVMIntType(unsigned NumBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911793"></a>

## LLVMGetIntTypeWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 823 · prototype

```
unsigned LLVMGetIntTypeWidth(LLVMTypeRef IntegerTy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911794"></a>

## LLVMHalfTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 838 · prototype

```
LLVMTypeRef LLVMHalfTypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Obtain a 16-bit floating point type from a context.
```

<a id="sym-1911795"></a>

## LLVMFloatTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 843 · prototype

```
LLVMTypeRef LLVMFloatTypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Obtain a 32-bit floating point type from a context.
```

<a id="sym-1911796"></a>

## LLVMDoubleTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 848 · prototype

```
LLVMTypeRef LLVMDoubleTypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Obtain a 64-bit floating point type from a context.
```

<a id="sym-1911797"></a>

## LLVMX86FP80TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 853 · prototype

```
LLVMTypeRef LLVMX86FP80TypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Obtain a 80-bit floating point type (X87) from a context.
```

<a id="sym-1911798"></a>

## LLVMFP128TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 859 · prototype

```
LLVMTypeRef LLVMFP128TypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Obtain a 128-bit floating point type (112-bit mantissa) from a
context.
```

<a id="sym-1911799"></a>

## LLVMPPCFP128TypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 864 · prototype

```
LLVMTypeRef LLVMPPCFP128TypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Obtain a 128-bit floating point type (two 64-bits) from a context.
```

<a id="sym-1911800"></a>

## LLVMHalfType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 871 · prototype

```
LLVMTypeRef LLVMHalfType(void)
```

Комментарий исходника

```
Obtain a floating point type from the global context.

These map to the functions in this group of the same name.
```

<a id="sym-1911801"></a>

## LLVMFloatType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 872 · prototype

```
LLVMTypeRef LLVMFloatType(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911802"></a>

## LLVMDoubleType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 873 · prototype

```
LLVMTypeRef LLVMDoubleType(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911803"></a>

## LLVMX86FP80Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 874 · prototype

```
LLVMTypeRef LLVMX86FP80Type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911804"></a>

## LLVMFP128Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 875 · prototype

```
LLVMTypeRef LLVMFP128Type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911805"></a>

## LLVMPPCFP128Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 876 · prototype

```
LLVMTypeRef LLVMPPCFP128Type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911806"></a>

## LLVMFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 894 · prototype

```
LLVMTypeRef LLVMFunctionType(LLVMTypeRef ReturnType,LLVMTypeRef * ParamTypes,unsigned ParamCount,LLVMBool IsVarArg)
```

Комментарий исходника

```
Obtain a function type consisting of a specified signature.

The function is defined as a tuple of a return Type, a list of
parameter types, and whether the function is variadic.
```

<a id="sym-1911807"></a>

## LLVMIsFunctionVarArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 901 · prototype

```
LLVMBool LLVMIsFunctionVarArg(LLVMTypeRef FunctionTy)
```

Комментарий исходника

```
Returns whether a function type is variadic.
```

<a id="sym-1911808"></a>

## LLVMGetReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 906 · prototype

```
LLVMTypeRef LLVMGetReturnType(LLVMTypeRef FunctionTy)
```

Комментарий исходника

```
Obtain the Type this function Type returns.
```

<a id="sym-1911809"></a>

## LLVMCountParamTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 911 · prototype

```
unsigned LLVMCountParamTypes(LLVMTypeRef FunctionTy)
```

Комментарий исходника

```
Obtain the number of parameters this function accepts.
```

<a id="sym-1911810"></a>

## LLVMGetParamTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 924 · prototype

```
void LLVMGetParamTypes(LLVMTypeRef FunctionTy,LLVMTypeRef * Dest)
```

Комментарий исходника

```
Obtain the types of a function's parameters.

The Dest parameter should point to a pre-allocated array of
LLVMTypeRef at least LLVMCountParamTypes() large. On return, the
first LLVMCountParamTypes() entries in the array will be populated
with LLVMTypeRef instances.

@param FunctionTy The function type to operate on.
@param Dest Memory address of an array to be filled with result.
```

<a id="sym-1911811"></a>

## LLVMStructTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 948 · prototype

```
LLVMTypeRef LLVMStructTypeInContext(LLVMContextRef C,LLVMTypeRef * ElementTypes,unsigned ElementCount,LLVMBool Packed)
```

Комментарий исходника

```
Create a new structure type in a context.

A structure is specified by a list of inner elements/types and
whether these can be packed together.

@see llvm::StructType::create()
```

<a id="sym-1911812"></a>

## LLVMStructType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 956 · prototype

```
LLVMTypeRef LLVMStructType(LLVMTypeRef * ElementTypes,unsigned ElementCount,LLVMBool Packed)
```

Комментарий исходника

```
Create a new structure type in the global context.

@see llvm::StructType::create()
```

<a id="sym-1911813"></a>

## LLVMStructCreateNamed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 964 · prototype

```
LLVMTypeRef LLVMStructCreateNamed(LLVMContextRef C,const char * Name)
```

Комментарий исходника

```
Create an empty structure in a context having a specified name.

@see llvm::StructType::create()
```

<a id="sym-1911814"></a>

## LLVMGetStructName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 971 · prototype

```
const char * LLVMGetStructName(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain the name of a structure.

@see llvm::StructType::getName()
```

<a id="sym-1911815"></a>

## LLVMStructSetBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 978 · prototype

```
void LLVMStructSetBody(LLVMTypeRef StructTy,LLVMTypeRef * ElementTypes,unsigned ElementCount,LLVMBool Packed)
```

Комментарий исходника

```
Set the contents of a structure type.

@see llvm::StructType::setBody()
```

<a id="sym-1911816"></a>

## LLVMCountStructElementTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 986 · prototype

```
unsigned LLVMCountStructElementTypes(LLVMTypeRef StructTy)
```

Комментарий исходника

```
Get the number of elements defined inside the structure.

@see llvm::StructType::getNumElements()
```

<a id="sym-1911817"></a>

## LLVMGetStructElementTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 998 · prototype

```
void LLVMGetStructElementTypes(LLVMTypeRef StructTy,LLVMTypeRef * Dest)
```

Комментарий исходника

```
Get the elements within a structure.

The function is passed the address of a pre-allocated array of
LLVMTypeRef at least LLVMCountStructElementTypes() long. After
invocation, this array will be populated with the structure's
elements. The objects in the destination array will have a lifetime
of the structure type itself, which is the lifetime of the context it
is contained in.
```

<a id="sym-1911818"></a>

## LLVMStructGetTypeAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1005 · prototype

```
LLVMTypeRef LLVMStructGetTypeAtIndex(LLVMTypeRef StructTy,unsigned i)
```

Комментарий исходника

```
Get the type of the element at a given index in the structure.

@see llvm::StructType::getTypeAtIndex()
```

<a id="sym-1911819"></a>

## LLVMIsPackedStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1012 · prototype

```
LLVMBool LLVMIsPackedStruct(LLVMTypeRef StructTy)
```

Комментарий исходника

```
Determine whether a structure is packed.

@see llvm::StructType::isPacked()
```

<a id="sym-1911820"></a>

## LLVMIsOpaqueStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1019 · prototype

```
LLVMBool LLVMIsOpaqueStruct(LLVMTypeRef StructTy)
```

Комментарий исходника

```
Determine whether a structure is opaque.

@see llvm::StructType::isOpaque()
```

<a id="sym-1911821"></a>

## LLVMGetElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1042 · prototype

```
LLVMTypeRef LLVMGetElementType(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain the type of elements within a sequential type.

This works on array, vector, and pointer types.

@see llvm::SequentialType::getElementType()
```

<a id="sym-1911822"></a>

## LLVMArrayType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1052 · prototype

```
LLVMTypeRef LLVMArrayType(LLVMTypeRef ElementType,unsigned ElementCount)
```

Комментарий исходника

```
Create a fixed size array type that refers to a specific type.

The created type will exist in the context that its element type
exists in.

@see llvm::ArrayType::get()
```

<a id="sym-1911823"></a>

## LLVMGetArrayLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1061 · prototype

```
unsigned LLVMGetArrayLength(LLVMTypeRef ArrayTy)
```

Комментарий исходника

```
Obtain the length of an array type.

This only works on types that represent arrays.

@see llvm::ArrayType::getNumElements()
```

<a id="sym-1911824"></a>

## LLVMPointerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1071 · prototype

```
LLVMTypeRef LLVMPointerType(LLVMTypeRef ElementType,unsigned AddressSpace)
```

Комментарий исходника

```
Create a pointer type that points to a defined type.

The created type will exist in the context that its pointee type
exists in.

@see llvm::PointerType::get()
```

<a id="sym-1911825"></a>

## LLVMGetPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1080 · prototype

```
unsigned LLVMGetPointerAddressSpace(LLVMTypeRef PointerTy)
```

Комментарий исходника

```
Obtain the address space of a pointer type.

This only works on types that represent pointers.

@see llvm::PointerType::getAddressSpace()
```

<a id="sym-1911826"></a>

## LLVMVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1091 · prototype

```
LLVMTypeRef LLVMVectorType(LLVMTypeRef ElementType,unsigned ElementCount)
```

Комментарий исходника

```
Create a vector type that contains a defined type and has a specific
number of elements.

The created type will exist in the context thats its element type
exists in.

@see llvm::VectorType::get()
```

<a id="sym-1911827"></a>

## LLVMGetVectorSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1100 · prototype

```
unsigned LLVMGetVectorSize(LLVMTypeRef VectorTy)
```

Комментарий исходника

```
Obtain the number of elements in a vector type.

This only works on types that represent vectors.

@see llvm::VectorType::getNumElements()
```

<a id="sym-1911828"></a>

## LLVMVoidTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1115 · prototype

```
LLVMTypeRef LLVMVoidTypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Create a void type in a context.
```

<a id="sym-1911829"></a>

## LLVMLabelTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1120 · prototype

```
LLVMTypeRef LLVMLabelTypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Create a label type in a context.
```

<a id="sym-1911830"></a>

## LLVMX86MMXTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1125 · prototype

```
LLVMTypeRef LLVMX86MMXTypeInContext(LLVMContextRef C)
```

Комментарий исходника

```
Create a X86 MMX type in a context.
```

<a id="sym-1911831"></a>

## LLVMVoidType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1131 · prototype

```
LLVMTypeRef LLVMVoidType(void)
```

Комментарий исходника

```
These are similar to the above functions except they operate on the
global context.
```

<a id="sym-1911832"></a>

## LLVMLabelType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1132 · prototype

```
LLVMTypeRef LLVMLabelType(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911833"></a>

## LLVMX86MMXType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1133 · prototype

```
LLVMTypeRef LLVMX86MMXType(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911834"></a>

## LLVMTypeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1253 · prototype

```
LLVMTypeRef LLVMTypeOf(LLVMValueRef Val)
```

Комментарий исходника

```
Obtain the type of a value.

@see llvm::Value::getType()
```

<a id="sym-1911835"></a>

## LLVMGetValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1260 · prototype

```
const char * LLVMGetValueName(LLVMValueRef Val)
```

Комментарий исходника

```
Obtain the string name of a value.

@see llvm::Value::getName()
```

<a id="sym-1911836"></a>

## LLVMSetValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1267 · prototype

```
void LLVMSetValueName(LLVMValueRef Val,const char * Name)
```

Комментарий исходника

```
Set the string name of a value.

@see llvm::Value::setName()
```

<a id="sym-1911837"></a>

## LLVMDumpValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1274 · prototype

```
void LLVMDumpValue(LLVMValueRef Val)
```

Комментарий исходника

```
Dump a representation of a value to stderr.

@see llvm::Value::dump()
```

<a id="sym-1911838"></a>

## LLVMPrintValueToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1282 · prototype

```
char * LLVMPrintValueToString(LLVMValueRef Val)
```

Комментарий исходника

```
Return a string representation of the value. Use
LLVMDisposeMessage to free the string.

@see llvm::Value::print()
```

<a id="sym-1911839"></a>

## LLVMReplaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1289 · prototype

```
void LLVMReplaceAllUsesWith(LLVMValueRef OldVal,LLVMValueRef NewVal)
```

Комментарий исходника

```
Replace all uses of a value with another one.

@see llvm::Value::replaceAllUsesWith()
```

<a id="sym-1911840"></a>

## LLVMIsConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1294 · prototype

```
LLVMBool LLVMIsConstant(LLVMValueRef Val)
```

Комментарий исходника

```
Determine whether the specified constant instance is constant.
```

<a id="sym-1911841"></a>

## LLVMIsUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1299 · prototype

```
LLVMBool LLVMIsUndef(LLVMValueRef Val)
```

Комментарий исходника

```
Determine whether a value instance is undefined.
```

<a id="sym-1911842"></a>

## LLVM_FOR_EACH_VALUE_SUBCLASS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1314 · prototype

```
LLVM_FOR_EACH_VALUE_SUBCLASS(LLVM_DECLARE_VALUE_CAST)
```

[Одноимённые определения макроса](macros.md#macro-1528)

<a id="sym-1911843"></a>

## LLVMIsAMDString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1317 · prototype

```
LLVMValueRef LLVMIsAMDString(LLVMValueRef Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911844"></a>

## LLVMGetFirstUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1346 · prototype

```
LLVMUseRef LLVMGetFirstUse(LLVMValueRef Val)
```

Комментарий исходника

```
Obtain the first use of a value.

Uses are obtained in an iterator fashion. First, call this function
to obtain a reference to the first use. Then, call LLVMGetNextUse()
on that instance and all subsequently obtained instances until
LLVMGetNextUse() returns NULL.

@see llvm::Value::use_begin()
```

<a id="sym-1911845"></a>

## LLVMGetNextUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1354 · prototype

```
LLVMUseRef LLVMGetNextUse(LLVMUseRef U)
```

Комментарий исходника

```
Obtain the next use of a value.

This effectively advances the iterator. It returns NULL if you are on
the final use and no more are available.
```

<a id="sym-1911846"></a>

## LLVMGetUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1363 · prototype

```
LLVMValueRef LLVMGetUser(LLVMUseRef U)
```

Комментарий исходника

```
Obtain the user value for a user.

The returned value corresponds to a llvm::User type.

@see llvm::Use::getUser()
```

<a id="sym-1911847"></a>

## LLVMGetUsedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1370 · prototype

```
LLVMValueRef LLVMGetUsedValue(LLVMUseRef U)
```

Комментарий исходника

```
Obtain the value this use corresponds to.

@see llvm::Use::get().
```

<a id="sym-1911848"></a>

## LLVMGetOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1391 · prototype

```
LLVMValueRef LLVMGetOperand(LLVMValueRef Val,unsigned Index)
```

Комментарий исходника

```
Obtain an operand at a specific index in a llvm::User value.

@see llvm::User::getOperand()
```

<a id="sym-1911849"></a>

## LLVMGetOperandUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1398 · prototype

```
LLVMUseRef LLVMGetOperandUse(LLVMValueRef Val,unsigned Index)
```

Комментарий исходника

```
Obtain the use of an operand at a specific index in a llvm::User value.

@see llvm::User::getOperandUse()
```

<a id="sym-1911850"></a>

## LLVMSetOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1405 · prototype

```
void LLVMSetOperand(LLVMValueRef User,unsigned Index,LLVMValueRef Val)
```

Комментарий исходника

```
Set an operand at a specific index in a llvm::User value.

@see llvm::User::setOperand()
```

<a id="sym-1911851"></a>

## LLVMGetNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1412 · prototype

```
int LLVMGetNumOperands(LLVMValueRef Val)
```

Комментарий исходника

```
Obtain the number of operands in a llvm::User value.

@see llvm::User::getNumOperands()
```

<a id="sym-1911852"></a>

## LLVMConstNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1435 · prototype

```
LLVMValueRef LLVMConstNull(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain a constant value referring to the null instance of a type.

@see llvm::Constant::getNullValue()
```

<a id="sym-1911853"></a>

## LLVMConstAllOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1445 · prototype

```
LLVMValueRef LLVMConstAllOnes(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain a constant value referring to the instance of a type
consisting of all ones.

This is only valid for integer types.

@see llvm::Constant::getAllOnesValue()
```

<a id="sym-1911854"></a>

## LLVMGetUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1452 · prototype

```
LLVMValueRef LLVMGetUndef(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain a constant value referring to an undefined value of a type.

@see llvm::UndefValue::get()
```

<a id="sym-1911855"></a>

## LLVMIsNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1459 · prototype

```
LLVMBool LLVMIsNull(LLVMValueRef Val)
```

Комментарий исходника

```
Determine whether a value instance is null.

@see llvm::Constant::isNullValue()
```

<a id="sym-1911856"></a>

## LLVMConstPointerNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1465 · prototype

```
LLVMValueRef LLVMConstPointerNull(LLVMTypeRef Ty)
```

Комментарий исходника

```
Obtain a constant that is a constant pointer pointing to NULL for a
specified type.
```

<a id="sym-1911857"></a>

## LLVMConstInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1494 · prototype

```
LLVMValueRef LLVMConstInt(LLVMTypeRef IntTy,unsigned long long N,LLVMBool SignExtend)
```

Комментарий исходника

```
Obtain a constant value for an integer type.

The returned value corresponds to a llvm::ConstantInt.

@see llvm::ConstantInt::get()

@param IntTy Integer type to obtain value of.
@param N The value the returned instance should refer to.
@param SignExtend Whether to sign extend the produced value.
```

<a id="sym-1911858"></a>

## LLVMConstIntOfArbitraryPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1502 · prototype

```
LLVMValueRef LLVMConstIntOfArbitraryPrecision(LLVMTypeRef IntTy,unsigned NumWords,const uint64_t Words[])
```

Комментарий исходника

```
Obtain a constant value for an integer of arbitrary precision.

@see llvm::ConstantInt::get()
```

<a id="sym-1911859"></a>

## LLVMConstIntOfString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1515 · prototype

```
LLVMValueRef LLVMConstIntOfString(LLVMTypeRef IntTy,const char * Text,uint8_t Radix)
```

Комментарий исходника

```
Obtain a constant value for an integer parsed from a string.

A similar API, LLVMConstIntOfStringAndSize is also available. If the
string's length is available, it is preferred to call that function
instead.

@see llvm::ConstantInt::get()
```

<a id="sym-1911860"></a>

## LLVMConstIntOfStringAndSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1524 · prototype

```
LLVMValueRef LLVMConstIntOfStringAndSize(LLVMTypeRef IntTy,const char * Text,unsigned SLen,uint8_t Radix)
```

Комментарий исходника

```
Obtain a constant value for an integer parsed from a string with
specified length.

@see llvm::ConstantInt::get()
```

<a id="sym-1911861"></a>

## LLVMConstReal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1530 · prototype

```
LLVMValueRef LLVMConstReal(LLVMTypeRef RealTy,double N)
```

Комментарий исходника

```
Obtain a constant value referring to a double floating point value.
```

<a id="sym-1911862"></a>

## LLVMConstRealOfString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1538 · prototype

```
LLVMValueRef LLVMConstRealOfString(LLVMTypeRef RealTy,const char * Text)
```

Комментарий исходника

```
Obtain a constant for a floating point value parsed from a string.

A similar API, LLVMConstRealOfStringAndSize is also available. It
should be used if the input string's length is known.
```

<a id="sym-1911863"></a>

## LLVMConstRealOfStringAndSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1543 · prototype

```
LLVMValueRef LLVMConstRealOfStringAndSize(LLVMTypeRef RealTy,const char * Text,unsigned SLen)
```

Комментарий исходника

```
Obtain a constant for a floating point value parsed from a string.
```

<a id="sym-1911864"></a>

## LLVMConstIntGetZExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1551 · prototype

```
unsigned long long LLVMConstIntGetZExtValue(LLVMValueRef ConstantVal)
```

Комментарий исходника

```
Obtain the zero extended value for an integer constant value.

@see llvm::ConstantInt::getZExtValue()
```

<a id="sym-1911865"></a>

## LLVMConstIntGetSExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1558 · prototype

```
long long LLVMConstIntGetSExtValue(LLVMValueRef ConstantVal)
```

Комментарий исходника

```
Obtain the sign extended value for an integer constant value.

@see llvm::ConstantInt::getSExtValue()
```

<a id="sym-1911866"></a>

## LLVMConstRealGetDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1566 · prototype

```
double LLVMConstRealGetDouble(LLVMValueRef ConstantVal,LLVMBool * losesInfo)
```

Комментарий исходника

```
Obtain the double value for an floating point constant value.
losesInfo indicates if some precision was lost in the conversion.

@see llvm::ConstantFP::getDoubleValue
```

<a id="sym-1911867"></a>

## LLVMConstStringInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1585 · prototype

```
LLVMValueRef LLVMConstStringInContext(LLVMContextRef C,const char * Str,unsigned Length,LLVMBool DontNullTerminate)
```

Комментарий исходника

```
Create a ConstantDataSequential and initialize it with a string.

@see llvm::ConstantDataArray::getString()
```

<a id="sym-1911868"></a>

## LLVMConstString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1597 · prototype

```
LLVMValueRef LLVMConstString(const char * Str,unsigned Length,LLVMBool DontNullTerminate)
```

Комментарий исходника

```
Create a ConstantDataSequential with string content in the global context.

This is the same as LLVMConstStringInContext except it operates on the
global context.

@see LLVMConstStringInContext()
@see llvm::ConstantDataArray::getString()
```

<a id="sym-1911869"></a>

## LLVMIsConstantString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1605 · prototype

```
LLVMBool LLVMIsConstantString(LLVMValueRef c)
```

Комментарий исходника

```
Returns true if the specified constant is an array of i8.

@see ConstantDataSequential::getAsString()
```

<a id="sym-1911870"></a>

## LLVMGetAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1612 · prototype

```
const char * LLVMGetAsString(LLVMValueRef c,size_t * out)
```

Комментарий исходника

```
Get the given constant data sequential as a string.

@see ConstantDataSequential::getAsString()
```

<a id="sym-1911871"></a>

## LLVMConstStructInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1619 · prototype

```
LLVMValueRef LLVMConstStructInContext(LLVMContextRef C,LLVMValueRef * ConstantVals,unsigned Count,LLVMBool Packed)
```

Комментарий исходника

```
Create an anonymous ConstantStruct with the specified values.

@see llvm::ConstantStruct::getAnon()
```

<a id="sym-1911872"></a>

## LLVMConstStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1631 · prototype

```
LLVMValueRef LLVMConstStruct(LLVMValueRef * ConstantVals,unsigned Count,LLVMBool Packed)
```

Комментарий исходника

```
Create a ConstantStruct in the global Context.

This is the same as LLVMConstStructInContext except it operates on the
global Context.

@see LLVMConstStructInContext()
```

<a id="sym-1911873"></a>

## LLVMConstArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1639 · prototype

```
LLVMValueRef LLVMConstArray(LLVMTypeRef ElementTy,LLVMValueRef * ConstantVals,unsigned Length)
```

Комментарий исходника

```
Create a ConstantArray from values.

@see llvm::ConstantArray::get()
```

<a id="sym-1911874"></a>

## LLVMConstNamedStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1647 · prototype

```
LLVMValueRef LLVMConstNamedStruct(LLVMTypeRef StructTy,LLVMValueRef * ConstantVals,unsigned Count)
```

Комментарий исходника

```
Create a non-anonymous ConstantStruct from values.

@see llvm::ConstantStruct::get()
```

<a id="sym-1911875"></a>

## LLVMGetElementAsConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1656 · prototype

```
LLVMValueRef LLVMGetElementAsConstant(LLVMValueRef c,unsigned idx)
```

Комментарий исходника

```
Get an element at specified index as a constant.

@see ConstantDataSequential::getElementAsConstant()
```

<a id="sym-1911876"></a>

## LLVMConstVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1663 · prototype

```
LLVMValueRef LLVMConstVector(LLVMValueRef * ScalarConstantVals,unsigned Size)
```

Комментарий исходника

```
Create a ConstantVector from values.

@see llvm::ConstantVector::get()
```

<a id="sym-1911877"></a>

## LLVMGetConstOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1678 · prototype

```
LLVMOpcode LLVMGetConstOpcode(LLVMValueRef ConstantVal)
```

Комментарий исходника

```
@defgroup LLVMCCoreValueConstantExpressions Constant Expressions

Functions in this group correspond to APIs on llvm::ConstantExpr.

@see llvm::ConstantExpr.

@{
```

<a id="sym-1911878"></a>

## LLVMAlignOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1679 · prototype

```
LLVMValueRef LLVMAlignOf(LLVMTypeRef Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911879"></a>

## LLVMSizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1680 · prototype

```
LLVMValueRef LLVMSizeOf(LLVMTypeRef Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911880"></a>

## LLVMConstNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1681 · prototype

```
LLVMValueRef LLVMConstNeg(LLVMValueRef ConstantVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911881"></a>

## LLVMConstNSWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1682 · prototype

```
LLVMValueRef LLVMConstNSWNeg(LLVMValueRef ConstantVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911882"></a>

## LLVMConstNUWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1683 · prototype

```
LLVMValueRef LLVMConstNUWNeg(LLVMValueRef ConstantVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911883"></a>

## LLVMConstFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1684 · prototype

```
LLVMValueRef LLVMConstFNeg(LLVMValueRef ConstantVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911884"></a>

## LLVMConstNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1685 · prototype

```
LLVMValueRef LLVMConstNot(LLVMValueRef ConstantVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911885"></a>

## LLVMConstAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1686 · prototype

```
LLVMValueRef LLVMConstAdd(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911886"></a>

## LLVMConstNSWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1687 · prototype

```
LLVMValueRef LLVMConstNSWAdd(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911887"></a>

## LLVMConstNUWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1688 · prototype

```
LLVMValueRef LLVMConstNUWAdd(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911888"></a>

## LLVMConstFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1689 · prototype

```
LLVMValueRef LLVMConstFAdd(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911889"></a>

## LLVMConstSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1690 · prototype

```
LLVMValueRef LLVMConstSub(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911890"></a>

## LLVMConstNSWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1691 · prototype

```
LLVMValueRef LLVMConstNSWSub(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911891"></a>

## LLVMConstNUWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1692 · prototype

```
LLVMValueRef LLVMConstNUWSub(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911892"></a>

## LLVMConstFSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1693 · prototype

```
LLVMValueRef LLVMConstFSub(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911893"></a>

## LLVMConstMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1694 · prototype

```
LLVMValueRef LLVMConstMul(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911894"></a>

## LLVMConstNSWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1695 · prototype

```
LLVMValueRef LLVMConstNSWMul(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911895"></a>

## LLVMConstNUWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1696 · prototype

```
LLVMValueRef LLVMConstNUWMul(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911896"></a>

## LLVMConstFMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1697 · prototype

```
LLVMValueRef LLVMConstFMul(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911897"></a>

## LLVMConstUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1698 · prototype

```
LLVMValueRef LLVMConstUDiv(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911898"></a>

## LLVMConstSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1699 · prototype

```
LLVMValueRef LLVMConstSDiv(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911899"></a>

## LLVMConstExactSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1700 · prototype

```
LLVMValueRef LLVMConstExactSDiv(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911900"></a>

## LLVMConstFDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1701 · prototype

```
LLVMValueRef LLVMConstFDiv(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911901"></a>

## LLVMConstURem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1702 · prototype

```
LLVMValueRef LLVMConstURem(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911902"></a>

## LLVMConstSRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1703 · prototype

```
LLVMValueRef LLVMConstSRem(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911903"></a>

## LLVMConstFRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1704 · prototype

```
LLVMValueRef LLVMConstFRem(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911904"></a>

## LLVMConstAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1705 · prototype

```
LLVMValueRef LLVMConstAnd(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911905"></a>

## LLVMConstOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1706 · prototype

```
LLVMValueRef LLVMConstOr(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911906"></a>

## LLVMConstXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1707 · prototype

```
LLVMValueRef LLVMConstXor(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911907"></a>

## LLVMConstICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1708 · prototype

```
LLVMValueRef LLVMConstICmp(LLVMIntPredicate Predicate,LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911908"></a>

## LLVMConstFCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1710 · prototype

```
LLVMValueRef LLVMConstFCmp(LLVMRealPredicate Predicate,LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911909"></a>

## LLVMConstShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1712 · prototype

```
LLVMValueRef LLVMConstShl(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911910"></a>

## LLVMConstLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1713 · prototype

```
LLVMValueRef LLVMConstLShr(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911911"></a>

## LLVMConstAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1714 · prototype

```
LLVMValueRef LLVMConstAShr(LLVMValueRef LHSConstant,LLVMValueRef RHSConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911912"></a>

## LLVMConstGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1715 · prototype

```
LLVMValueRef LLVMConstGEP(LLVMValueRef ConstantVal,LLVMValueRef * ConstantIndices,unsigned NumIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911913"></a>

## LLVMConstInBoundsGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1717 · prototype

```
LLVMValueRef LLVMConstInBoundsGEP(LLVMValueRef ConstantVal,LLVMValueRef * ConstantIndices,unsigned NumIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911914"></a>

## LLVMConstTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1720 · prototype

```
LLVMValueRef LLVMConstTrunc(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911915"></a>

## LLVMConstSExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1721 · prototype

```
LLVMValueRef LLVMConstSExt(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911916"></a>

## LLVMConstZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1722 · prototype

```
LLVMValueRef LLVMConstZExt(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911917"></a>

## LLVMConstFPTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1723 · prototype

```
LLVMValueRef LLVMConstFPTrunc(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911918"></a>

## LLVMConstFPExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1724 · prototype

```
LLVMValueRef LLVMConstFPExt(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911919"></a>

## LLVMConstUIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1725 · prototype

```
LLVMValueRef LLVMConstUIToFP(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911920"></a>

## LLVMConstSIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1726 · prototype

```
LLVMValueRef LLVMConstSIToFP(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911921"></a>

## LLVMConstFPToUI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1727 · prototype

```
LLVMValueRef LLVMConstFPToUI(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911922"></a>

## LLVMConstFPToSI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1728 · prototype

```
LLVMValueRef LLVMConstFPToSI(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911923"></a>

## LLVMConstPtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1729 · prototype

```
LLVMValueRef LLVMConstPtrToInt(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911924"></a>

## LLVMConstIntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1730 · prototype

```
LLVMValueRef LLVMConstIntToPtr(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911925"></a>

## LLVMConstBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1731 · prototype

```
LLVMValueRef LLVMConstBitCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911926"></a>

## LLVMConstAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1732 · prototype

```
LLVMValueRef LLVMConstAddrSpaceCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911927"></a>

## LLVMConstZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1733 · prototype

```
LLVMValueRef LLVMConstZExtOrBitCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911928"></a>

## LLVMConstSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1735 · prototype

```
LLVMValueRef LLVMConstSExtOrBitCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911929"></a>

## LLVMConstTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1737 · prototype

```
LLVMValueRef LLVMConstTruncOrBitCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911930"></a>

## LLVMConstPointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1739 · prototype

```
LLVMValueRef LLVMConstPointerCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911931"></a>

## LLVMConstIntCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1741 · prototype

```
LLVMValueRef LLVMConstIntCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType,LLVMBool isSigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911932"></a>

## LLVMConstFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1743 · prototype

```
LLVMValueRef LLVMConstFPCast(LLVMValueRef ConstantVal,LLVMTypeRef ToType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911933"></a>

## LLVMConstSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1744 · prototype

```
LLVMValueRef LLVMConstSelect(LLVMValueRef ConstantCondition,LLVMValueRef ConstantIfTrue,LLVMValueRef ConstantIfFalse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911934"></a>

## LLVMConstExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1747 · prototype

```
LLVMValueRef LLVMConstExtractElement(LLVMValueRef VectorConstant,LLVMValueRef IndexConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911935"></a>

## LLVMConstInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1749 · prototype

```
LLVMValueRef LLVMConstInsertElement(LLVMValueRef VectorConstant,LLVMValueRef ElementValueConstant,LLVMValueRef IndexConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911936"></a>

## LLVMConstShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1752 · prototype

```
LLVMValueRef LLVMConstShuffleVector(LLVMValueRef VectorAConstant,LLVMValueRef VectorBConstant,LLVMValueRef MaskConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911937"></a>

## LLVMConstExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1755 · prototype

```
LLVMValueRef LLVMConstExtractValue(LLVMValueRef AggConstant,unsigned * IdxList,unsigned NumIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911938"></a>

## LLVMConstInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1757 · prototype

```
LLVMValueRef LLVMConstInsertValue(LLVMValueRef AggConstant,LLVMValueRef ElementValueConstant,unsigned * IdxList,unsigned NumIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911939"></a>

## LLVMConstInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1760 · prototype

```
LLVMValueRef LLVMConstInlineAsm(LLVMTypeRef Ty,const char * AsmString,const char * Constraints,LLVMBool HasSideEffects,LLVMBool IsAlignStack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911940"></a>

## LLVMBlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1763 · prototype

```
LLVMValueRef LLVMBlockAddress(LLVMValueRef F,LLVMBasicBlockRef BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911941"></a>

## LLVMGetGlobalParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1780 · prototype

```
LLVMModuleRef LLVMGetGlobalParent(LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911942"></a>

## LLVMIsDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1781 · prototype

```
LLVMBool LLVMIsDeclaration(LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911943"></a>

## LLVMGetLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1782 · prototype

```
LLVMLinkage LLVMGetLinkage(LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911944"></a>

## LLVMSetLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1783 · prototype

```
void LLVMSetLinkage(LLVMValueRef Global,LLVMLinkage Linkage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911945"></a>

## LLVMGetSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1784 · prototype

```
const char * LLVMGetSection(LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911946"></a>

## LLVMSetSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1785 · prototype

```
void LLVMSetSection(LLVMValueRef Global,const char * Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911947"></a>

## LLVMGetVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1786 · prototype

```
LLVMVisibility LLVMGetVisibility(LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911948"></a>

## LLVMSetVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1787 · prototype

```
void LLVMSetVisibility(LLVMValueRef Global,LLVMVisibility Viz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911949"></a>

## LLVMGetDLLStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1788 · prototype

```
LLVMDLLStorageClass LLVMGetDLLStorageClass(LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911950"></a>

## LLVMSetDLLStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1789 · prototype

```
void LLVMSetDLLStorageClass(LLVMValueRef Global,LLVMDLLStorageClass Class)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911951"></a>

## LLVMHasUnnamedAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1790 · prototype

```
LLVMBool LLVMHasUnnamedAddr(LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911952"></a>

## LLVMSetUnnamedAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1791 · prototype

```
void LLVMSetUnnamedAddr(LLVMValueRef Global,LLVMBool HasUnnamedAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911953"></a>

## LLVMGetAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1807 · prototype

```
unsigned LLVMGetAlignment(LLVMValueRef V)
```

Комментарий исходника

```
Obtain the preferred alignment of the value.
@see llvm::AllocaInst::getAlignment()
@see llvm::LoadInst::getAlignment()
@see llvm::StoreInst::getAlignment()
@see llvm::GlobalValue::getAlignment()
```

<a id="sym-1911954"></a>

## LLVMSetAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1816 · prototype

```
void LLVMSetAlignment(LLVMValueRef V,unsigned Bytes)
```

Комментарий исходника

```
Set the preferred alignment of the value.
@see llvm::AllocaInst::setAlignment()
@see llvm::LoadInst::setAlignment()
@see llvm::StoreInst::setAlignment()
@see llvm::GlobalValue::setAlignment()
```

<a id="sym-1911955"></a>

## LLVMAddGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1831 · prototype

```
LLVMValueRef LLVMAddGlobal(LLVMModuleRef M,LLVMTypeRef Ty,const char * Name)
```

Комментарий исходника

```
@defgroup LLVMCoreValueConstantGlobalVariable Global Variables

This group contains functions that operate on global variable values.

@see llvm::GlobalVariable

@{
```

<a id="sym-1911956"></a>

## LLVMAddGlobalInAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1832 · prototype

```
LLVMValueRef LLVMAddGlobalInAddressSpace(LLVMModuleRef M,LLVMTypeRef Ty,const char * Name,unsigned AddressSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911957"></a>

## LLVMGetNamedGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1835 · prototype

```
LLVMValueRef LLVMGetNamedGlobal(LLVMModuleRef M,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911958"></a>

## LLVMGetFirstGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1836 · prototype

```
LLVMValueRef LLVMGetFirstGlobal(LLVMModuleRef M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911959"></a>

## LLVMGetLastGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1837 · prototype

```
LLVMValueRef LLVMGetLastGlobal(LLVMModuleRef M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911960"></a>

## LLVMGetNextGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1838 · prototype

```
LLVMValueRef LLVMGetNextGlobal(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911961"></a>

## LLVMGetPreviousGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1839 · prototype

```
LLVMValueRef LLVMGetPreviousGlobal(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911962"></a>

## LLVMDeleteGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1840 · prototype

```
void LLVMDeleteGlobal(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911963"></a>

## LLVMGetInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1841 · prototype

```
LLVMValueRef LLVMGetInitializer(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911964"></a>

## LLVMSetInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1842 · prototype

```
void LLVMSetInitializer(LLVMValueRef GlobalVar,LLVMValueRef ConstantVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911965"></a>

## LLVMIsThreadLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1843 · prototype

```
LLVMBool LLVMIsThreadLocal(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911966"></a>

## LLVMSetThreadLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1844 · prototype

```
void LLVMSetThreadLocal(LLVMValueRef GlobalVar,LLVMBool IsThreadLocal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911967"></a>

## LLVMIsGlobalConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1845 · prototype

```
LLVMBool LLVMIsGlobalConstant(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911968"></a>

## LLVMSetGlobalConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1846 · prototype

```
void LLVMSetGlobalConstant(LLVMValueRef GlobalVar,LLVMBool IsConstant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911969"></a>

## LLVMGetThreadLocalMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1847 · prototype

```
LLVMThreadLocalMode LLVMGetThreadLocalMode(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911970"></a>

## LLVMSetThreadLocalMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1848 · prototype

```
void LLVMSetThreadLocalMode(LLVMValueRef GlobalVar,LLVMThreadLocalMode Mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911971"></a>

## LLVMIsExternallyInitialized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1849 · prototype

```
LLVMBool LLVMIsExternallyInitialized(LLVMValueRef GlobalVar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911972"></a>

## LLVMSetExternallyInitialized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1850 · prototype

```
void LLVMSetExternallyInitialized(LLVMValueRef GlobalVar,LLVMBool IsExtInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1911973"></a>

## LLVMAddAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1865 · prototype

```
LLVMValueRef LLVMAddAlias(LLVMModuleRef M,LLVMTypeRef Ty,LLVMValueRef Aliasee,const char * Name)
```

Комментарий исходника

```
@defgroup LLVMCoreValueConstantGlobalAlias Global Aliases

This group contains function that operate on global alias values.

@see llvm::GlobalAlias

@{
```

<a id="sym-1911974"></a>

## LLVMDeleteFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1888 · prototype

```
void LLVMDeleteFunction(LLVMValueRef Fn)
```

Комментарий исходника

```
Remove a function from its containing module and deletes it.

@see llvm::Function::eraseFromParent()
```

<a id="sym-1911975"></a>

## LLVMGetPersonalityFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1895 · prototype

```
LLVMValueRef LLVMGetPersonalityFn(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the personality function attached to the function.

@see llvm::Function::getPersonalityFn()
```

<a id="sym-1911976"></a>

## LLVMSetPersonalityFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1902 · prototype

```
void LLVMSetPersonalityFn(LLVMValueRef Fn,LLVMValueRef PersonalityFn)
```

Комментарий исходника

```
Set the personality function attached to the function.

@see llvm::Function::setPersonalityFn()
```

<a id="sym-1911977"></a>

## LLVMGetIntrinsicID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1909 · prototype

```
unsigned LLVMGetIntrinsicID(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the ID number from a function instance.

@see llvm::Function::getIntrinsicID()
```

<a id="sym-1911978"></a>

## LLVMGetFunctionCallConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1918 · prototype

```
unsigned LLVMGetFunctionCallConv(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the calling function of a function.

The returned value corresponds to the LLVMCallConv enumeration.

@see llvm::Function::getCallingConv()
```

<a id="sym-1911979"></a>

## LLVMSetFunctionCallConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1928 · prototype

```
void LLVMSetFunctionCallConv(LLVMValueRef Fn,unsigned CC)
```

Комментарий исходника

```
Set the calling convention of a function.

@see llvm::Function::setCallingConv()

@param Fn Function to operate on
@param CC LLVMCallConv to set calling convention to
```

<a id="sym-1911980"></a>

## LLVMGetGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1936 · prototype

```
const char * LLVMGetGC(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the name of the garbage collector to use during code
generation.

@see llvm::Function::getGC()
```

<a id="sym-1911981"></a>

## LLVMSetGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1943 · prototype

```
void LLVMSetGC(LLVMValueRef Fn,const char * Name)
```

Комментарий исходника

```
Define the garbage collector to use during code generation.

@see llvm::Function::setGC()
```

<a id="sym-1911982"></a>

## LLVMAddFunctionAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1950 · prototype

```
void LLVMAddFunctionAttr(LLVMValueRef Fn,LLVMAttribute PA)
```

Комментарий исходника

```
Add an attribute to a function.

@see llvm::Function::addAttribute()
```

<a id="sym-1911983"></a>

## LLVMAddTargetDependentFunctionAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1956 · prototype

```
void LLVMAddTargetDependentFunctionAttr(LLVMValueRef Fn,const char * A,const char * V)
```

Комментарий исходника

```
Add a target-dependent attribute to a fuction
@see llvm::AttrBuilder::addAttribute()
```

<a id="sym-1911984"></a>

## LLVMGetFunctionAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1964 · prototype

```
LLVMAttribute LLVMGetFunctionAttr(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain an attribute from a function.

@see llvm::Function::getAttributes()
```

<a id="sym-1911985"></a>

## LLVMRemoveFunctionAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1969 · prototype

```
void LLVMRemoveFunctionAttr(LLVMValueRef Fn,LLVMAttribute PA)
```

Комментарий исходника

```
Remove an attribute from a function.
```

<a id="sym-1911986"></a>

## LLVMCountParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 1987 · prototype

```
unsigned LLVMCountParams(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the number of parameters in a function.

@see llvm::Function::arg_size()
```

<a id="sym-1911987"></a>

## LLVMGetParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2000 · prototype

```
void LLVMGetParams(LLVMValueRef Fn,LLVMValueRef * Params)
```

Комментарий исходника

```
Obtain the parameters in a function.

The takes a pointer to a pre-allocated array of LLVMValueRef that is
at least LLVMCountParams() long. This array will be filled with
LLVMValueRef instances which correspond to the parameters the
function receives. Each LLVMValueRef corresponds to a llvm::Argument
instance.

@see llvm::Function::arg_begin()
```

<a id="sym-1911988"></a>

## LLVMGetParam

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2009 · prototype

```
LLVMValueRef LLVMGetParam(LLVMValueRef Fn,unsigned Index)
```

Комментарий исходника

```
Obtain the parameter at the specified index.

Parameters are indexed from 0.

@see llvm::Function::arg_begin()
```

<a id="sym-1911989"></a>

## LLVMGetParamParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2020 · prototype

```
LLVMValueRef LLVMGetParamParent(LLVMValueRef Inst)
```

Комментарий исходника

```
Obtain the function to which this argument belongs.

Unlike other functions in this group, this one takes an LLVMValueRef
that corresponds to a llvm::Attribute.

The returned LLVMValueRef is the llvm::Function to which this
argument belongs.
```

<a id="sym-1911990"></a>

## LLVMGetFirstParam

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2027 · prototype

```
LLVMValueRef LLVMGetFirstParam(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the first parameter to a function.

@see llvm::Function::arg_begin()
```

<a id="sym-1911991"></a>

## LLVMGetLastParam

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2034 · prototype

```
LLVMValueRef LLVMGetLastParam(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the last parameter to a function.

@see llvm::Function::arg_end()
```

<a id="sym-1911992"></a>

## LLVMGetNextParam

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2043 · prototype

```
LLVMValueRef LLVMGetNextParam(LLVMValueRef Arg)
```

Комментарий исходника

```
Obtain the next parameter to a function.

This takes an LLVMValueRef obtained from LLVMGetFirstParam() (which is
actually a wrapped iterator) and obtains the next parameter from the
underlying iterator.
```

<a id="sym-1911993"></a>

## LLVMGetPreviousParam

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2050 · prototype

```
LLVMValueRef LLVMGetPreviousParam(LLVMValueRef Arg)
```

Комментарий исходника

```
Obtain the previous parameter to a function.

This is the opposite of LLVMGetNextParam().
```

<a id="sym-1911994"></a>

## LLVMAddAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2057 · prototype

```
void LLVMAddAttribute(LLVMValueRef Arg,LLVMAttribute PA)
```

Комментарий исходника

```
Add an attribute to a function argument.

@see llvm::Argument::addAttr()
```

<a id="sym-1911995"></a>

## LLVMRemoveAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2064 · prototype

```
void LLVMRemoveAttribute(LLVMValueRef Arg,LLVMAttribute PA)
```

Комментарий исходника

```
Remove an attribute from a function argument.

@see llvm::Argument::removeAttr()
```

<a id="sym-1911996"></a>

## LLVMGetAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2069 · prototype

```
LLVMAttribute LLVMGetAttribute(LLVMValueRef Arg)
```

Комментарий исходника

```
Get an attribute from a function argument.
```

<a id="sym-1911997"></a>

## LLVMSetParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2077 · prototype

```
void LLVMSetParamAlignment(LLVMValueRef Arg,unsigned align)
```

Комментарий исходника

```
Set the alignment for a function parameter.

@see llvm::Argument::addAttr()
@see llvm::AttrBuilder::addAlignmentAttr()
```

<a id="sym-1911998"></a>

## LLVMMDStringInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2110 · prototype

```
LLVMValueRef LLVMMDStringInContext(LLVMContextRef C,const char * Str,unsigned SLen)
```

Комментарий исходника

```
Obtain a MDString value from a context.

The returned instance corresponds to the llvm::MDString class.

The instance is specified by string data of a specified length. The
string content is copied, so the backing memory can be freed after
this function returns.
```

<a id="sym-1911999"></a>

## LLVMMDString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2116 · prototype

```
LLVMValueRef LLVMMDString(const char * Str,unsigned SLen)
```

Комментарий исходника

```
Obtain a MDString value from the global context.
```

<a id="sym-1912000"></a>

## LLVMMDNodeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2123 · prototype

```
LLVMValueRef LLVMMDNodeInContext(LLVMContextRef C,LLVMValueRef * Vals,unsigned Count)
```

Комментарий исходника

```
Obtain a MDNode value from a context.

The returned value corresponds to the llvm::MDNode class.
```

