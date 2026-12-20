# Записи 351001–352000

[По модулям](README.md) · [Предыдущий том](symbols-0351.md) · [Следующий том](symbols-0353.md)

<a id="sym-351001"></a>

## wrapExtAssetDefinition::__anonf9e153a30302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 72 · function

```
pxr::SdfAssetPath wrapExtAssetDefinition::__anonf9e153a30302(const This& defn)
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — []
73 Возвращает defn.GetIdentifier()
```

<a id="sym-351002"></a>

## wrapExtAssetDefinition::__anonf9e153a30402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 76 · function

```
std::string wrapExtAssetDefinition::__anonf9e153a30402(const This& defn)
```

Лямбда AST · строки 76–78

```
76 Захват лямбды — []
77 Возвращает defn.GetUniqueId()
```

<a id="sym-351003"></a>

## wrapExtAssetDefinition::__anonf9e153a30502

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 80 · function

```
py::object wrapExtAssetDefinition::__anonf9e153a30502(const This& defn)
```

Лямбда AST · строки 80–83

```
80 Захват лямбды — []
81 Объявляет — const auto& metadata = defn.GetMetadata();
82 Возвращает metadata ? py::object(*metadata) : py::object()
```

<a id="sym-351004"></a>

## wrapExtAssetDefinition::__anonf9e153a30602

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 89 · function

```
bool wrapExtAssetDefinition::__anonf9e153a30602(const This& defn)
```

Лямбда AST · строки 89–91

```
89 Захват лямбды — []
90 Возвращает defn.IsValid()
```

<a id="sym-351005"></a>

## wrapExtAssetDefinition::__anonf9e153a30702

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 98 · function

```
std::string wrapExtAssetDefinition::__anonf9e153a30702(const This& defn)
```

Лямбда AST · строки 98–111

```
98 Захват лямбды — []
99 Объявляет — std::string reason;
100 Если (defn.IsValid(&reason))
101   Возвращает pxr::TfStringPrintf( "ExtAssetDefinition(name='%s', version='%s', identifier'%s', uniqueId='%s')" , defn.GetName().c_str() , defn.GetVersion().c_str() , defn.GetIdentifier().GetAuthoredPath().c_str() , defn.GetUniqueId().c_str() )
110 Возвращает pxr::TfStringPrintf("invalid definition - %s", reason.c_str())
```

<a id="sym-351006"></a>

## wrapExtAssetDefinition::__anonf9e153a30802

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 113 · function

```
std::size_t wrapExtAssetDefinition::__anonf9e153a30802(const This & defn)
```

Лямбда AST · строки 113–115

```
113 Захват лямбды — []
114 Возвращает std::hash<std::string>{}(defn.GetUniqueId())
```

<a id="sym-351007"></a>

## wrapJsonManifestSerializer

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 17 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE void wrapJsonManifestSerializer()
```

AST · строки 17–59

```
19 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
21 Операция — using This = JsonManifestSerializer;
23 Вызывает py::class_<This, py::bases<ManifestSerializer>> ("JsonManifestSerializer", py::init<>()) .def("Serialize", +[](const This& serializer, const Manifest& manifest, ManifestPayload& payload) { return serializer.Serialize(manifest, payload); }) .def("Deserialize", +[](const This& serializer, const ManifestPayload& payload) { return serializer.Deserialize(payload); }) .def("GetSchemaName", +[]() { return This::GetSchemaName(); }) .staticmethod("GetSchemaName") .def("GetSchemaVersion", +[]() { return This::GetSchemaVersion(); }) .staticmethod("GetSchemaVersion") .def("Encoding", +[]() { return This::Encoding(); }) .staticmethod("Encoding") .def("FileExtension", +[]() { return This::FileExtension(); }) .staticmethod("FileExtension") .def("__repr__", +[](const This&) { return pxr::TfStringPrintf( "JsonManifestSerializer(schema='%s', version=%d)", This::GetSchemaName().c_str(), This::GetSchemaVersion()); })
```

<a id="sym-351008"></a>

## wrapJsonManifestSerializer::__anon02a8b9340102

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 28 · function

```
wrapJsonManifestSerializer::__anon02a8b9340102(const This& serializer, const Manifest& manifest, ManifestPayload& payload)
```

Лямбда AST · строки 28–30

```
26 Захват лямбды — []
29 Возвращает serializer.Serialize(manifest, payload)
```

<a id="sym-351009"></a>

## wrapJsonManifestSerializer::__anon02a8b9340202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 32 · function

```
wrapJsonManifestSerializer::__anon02a8b9340202(const This& serializer, const ManifestPayload& payload)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Возвращает serializer.Deserialize(payload)
```

<a id="sym-351010"></a>

## wrapJsonManifestSerializer::__anon02a8b9340302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 35 · function

```
wrapJsonManifestSerializer::__anon02a8b9340302()
```

Лямбда AST · строки 35–37

```
35 Захват лямбды — []
36 Возвращает This::GetSchemaName()
```

<a id="sym-351011"></a>

## wrapJsonManifestSerializer::__anon02a8b9340402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 39 · function

```
wrapJsonManifestSerializer::__anon02a8b9340402()
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — []
40 Возвращает This::GetSchemaVersion()
```

<a id="sym-351012"></a>

## wrapJsonManifestSerializer::__anon02a8b9340502

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 43 · function

```
wrapJsonManifestSerializer::__anon02a8b9340502()
```

Лямбда AST · строки 43–45

```
43 Захват лямбды — []
44 Возвращает This::Encoding()
```

<a id="sym-351013"></a>

## wrapJsonManifestSerializer::__anon02a8b9340602

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 47 · function

```
wrapJsonManifestSerializer::__anon02a8b9340602()
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает This::FileExtension()
```

<a id="sym-351014"></a>

## wrapJsonManifestSerializer::__anon02a8b9340702

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonManifestSerializer.cpp, строка 52 · function

```
wrapJsonManifestSerializer::__anon02a8b9340702(const This&)
```

Лямбда AST · строки 52–57

```
52 Захват лямбды — []
53 Возвращает pxr::TfStringPrintf( "JsonManifestSerializer(schema='%s', version=%d)", This::GetSchemaName().c_str(), This::GetSchemaVersion())
```

<a id="sym-351015"></a>

## wrapJsonStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapJsonStoragePlugin.cpp, строка 22 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE void wrapJsonStoragePlugin()
```

AST · строки 22–51

```
24 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
26 Операция — using This = JsonStoragePlugin;
28 Вызывает py::class_<This, JsonStoragePluginRefPtr, py::bases<StoragePlugin>, py::noncopyable> ("JsonStoragePlugin", py::init<const StorageOptions&>( (py::arg("options") = StorageOptions{}))) .def("LoadManifestPayload", &This::LoadManifestPayload, (py::arg("targetUid"))) .def("StoreManifestPayload", &This::StoreManifestPayload, (py::arg("targetUid"), py::arg("payload"))) .def("PersistManifestPayload", &This::PersistManifestPayload, (py::arg("targetUid"))) .def("SerializeManifest", &This::SerializeManifest, (py::arg("manifest"))) .def("DeserializeManifestPayload", &This::DeserializeManifestPayload, (py::arg("payload"))) .def("GetPathForManifest", &This::GetPathForManifest, (py::arg("targetUid")))
```

<a id="sym-351016"></a>

## wrapManifest

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifest.cpp, строка 17 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE void wrapManifest()
```

AST · строки 17–64

```
19 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
21 Операция — using This = Manifest;
23 Вызывает py::class_<Product>("Product") .def_readwrite("upackagePath", &Product::upackagePath) .def_readwrite("uclass", &Product::uclass) .def_readwrite("unodeId", &Product::unodeId) .def_readwrite("usdPrimType", &Product::usdPrimType) .def_readwrite("usdPrimPath", &Product::usdPrimPath) .def("__repr__", +[](const Product& product) -> std::string { return pxr::TfStringPrintf( "Product(upackagePath='%s', uclass='%s', unodeId='%s')", product.upackagePath.c_str(), product.uclass.c_str(), product.unodeId.c_str()); })
39 Вызывает py::class_<This>("Manifest", py::init<>()) .def("GetTargetUid", +[](const This& manifest) -> TargetUid { return manifest.GetTargetUid(); }) .def("AddProduct", &This::AddProduct) .def("GetProducts", +[](const This& manifest) -> std::vector<Product> { return manifest.GetProducts(); }, py::return_value_policy<pxr::TfPySequenceToList>()) .def("SetTargetData", &This::SetTargetData) .def("GetTargetData", +[](const This& manifest) -> TargetDataRefPtr { return manifest.GetTargetData(); }) .def("IsValid", &This::IsValid) .def("__bool__", +[](const This& manifest) { return manifest.IsValid(); }) .def("__repr__", +[](const This& manifest) -> std::string { return pxr::TfStringPrintf( "Manifest(targetUid='%s', numProducts=%zu)", pxr::TfStringify(manifest.GetTargetUid()).c_str(), manifest.GetProducts().size()); })
```

<a id="sym-351017"></a>

## wrapManifest::__anon6a3217e00102

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifest.cpp, строка 30 · function

```
std::string wrapManifest::__anon6a3217e00102(const Product& product)
```

Лямбда AST · строки 30–36

```
30 Захват лямбды — []
31 Возвращает pxr::TfStringPrintf( "Product(upackagePath='%s', uclass='%s', unodeId='%s')", product.upackagePath.c_str(), product.uclass.c_str(), product.unodeId.c_str())
```

<a id="sym-351018"></a>

## wrapManifest::__anon6a3217e00202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifest.cpp, строка 40 · function

```
TargetUid wrapManifest::__anon6a3217e00202(const This& manifest)
```

Лямбда AST · строки 40–42

```
40 Захват лямбды — []
41 Возвращает manifest.GetTargetUid()
```

<a id="sym-351019"></a>

## wrapManifest::__anon6a3217e00302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifest.cpp, строка 44 · function

```
std::vector<Product> wrapManifest::__anon6a3217e00302(const This& manifest)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — []
45 Возвращает manifest.GetProducts()
```

<a id="sym-351020"></a>

## wrapManifest::__anon6a3217e00402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifest.cpp, строка 49 · function

```
TargetDataRefPtr wrapManifest::__anon6a3217e00402(const This& manifest)
```

Лямбда AST · строки 49–51

```
49 Захват лямбды — []
50 Возвращает manifest.GetTargetData()
```

<a id="sym-351021"></a>

## wrapManifest::__anon6a3217e00502

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifest.cpp, строка 53 · function

```
wrapManifest::__anon6a3217e00502(const This& manifest)
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — []
54 Возвращает manifest.IsValid()
```

<a id="sym-351022"></a>

## wrapManifest::__anon6a3217e00602

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifest.cpp, строка 57 · function

```
std::string wrapManifest::__anon6a3217e00602(const This& manifest)
```

Лямбда AST · строки 57–62

```
57 Захват лямбды — []
58 Возвращает pxr::TfStringPrintf( "Manifest(targetUid='%s', numProducts=%zu)", pxr::TfStringify(manifest.GetTargetUid()).c_str(), manifest.GetProducts().size())
```

<a id="sym-351023"></a>

## wrapManifestSerializer

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestSerializer.cpp, строка 17 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE void wrapManifestSerializer()
```

AST · строки 17–51

```
19 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
21 Операция — using This = ManifestSerializer;
23 Вызывает py::class_<This, py::noncopyable> ("ManifestSerializer", py::no_init) .def("GetEncoding", +[](const This& s) -> std::string { return s.GetEncoding(); }) .def("GetFileExtension", +[](const This& s) -> std::string { return s.GetFileExtension(); }) .def("Serialize", +[](const This& s, const Manifest& manifest, ManifestPayload& payload) { return s.Serialize(manifest, payload); }) .def("Deserialize", +[](const This& s, const ManifestPayload& payload) { return s.Deserialize(payload); }) .def("__repr__", +[](const This&) { return "ManifestSerializer()"; })
```

<a id="sym-351024"></a>

## wrapManifestSerializer::__anon780269ba0102

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestSerializer.cpp, строка 26 · function

```
std::string wrapManifestSerializer::__anon780269ba0102(const This& s)
```

Лямбда AST · строки 26–28

```
26 Захват лямбды — []
27 Возвращает s.GetEncoding()
```

<a id="sym-351025"></a>

## wrapManifestSerializer::__anon780269ba0202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestSerializer.cpp, строка 30 · function

```
std::string wrapManifestSerializer::__anon780269ba0202(const This& s)
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — []
31 Возвращает s.GetFileExtension()
```

<a id="sym-351026"></a>

## wrapManifestSerializer::__anon780269ba0302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestSerializer.cpp, строка 37 · function

```
wrapManifestSerializer::__anon780269ba0302(const This& s, const Manifest& manifest, ManifestPayload& payload)
```

Лямбда AST · строки 37–39

```
34 Захват лямбды — []
38 Возвращает s.Serialize(manifest, payload)
```

<a id="sym-351027"></a>

## wrapManifestSerializer::__anon780269ba0402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestSerializer.cpp, строка 43 · function

```
wrapManifestSerializer::__anon780269ba0402(const This& s, const ManifestPayload& payload)
```

Лямбда AST · строки 43–45

```
41 Захват лямбды — []
44 Возвращает s.Deserialize(payload)
```

<a id="sym-351028"></a>

## wrapManifestSerializer::__anon780269ba0502

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestSerializer.cpp, строка 47 · function

```
wrapManifestSerializer::__anon780269ba0502(const This&)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает "ManifestSerializer()"
```

<a id="sym-351029"></a>

## __anond15045d50111::_wrapManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 20 · function

```
void __anond15045d50111::_wrapManifestPayload()
```

AST · строки 20–108

```
22 Операция — using This = ManifestPayload;
24 Вызывает py::class_<This>("ManifestPayload") .def_readwrite("encoding", &This::encoding) .add_property("data", // getter +[](const This& payload) { const size_t size = payload.data.size(); if (size > static_cast<size_t>(PY_SSIZE_T_MAX)) { PyErr_SetString(PyExc_OverflowError, "payload too large for Python bytes"); py::throw_error_already_set(); } const char* buf = size > 0 ? reinterpret_cast<const char*>(payload.data.data()) : nullptr; PyObject* pyBytes = PyBytes_FromStringAndSize(buf, static_cast<Py_ssize_t>(size)); if (!pyBytes) { py::throw_error_already_set(); } return py::object(py::handle<>(pyBytes)); }, // setter +[](This& payload, py::object obj) { Py_buffer view; if (PyObject_GetBuffer(obj.ptr(), &view, PyBUF_SIMPLE) != 0) py::throw_error_already_set(); struct FPyBufferRelease { Py_buffer* View; ~FPyBufferRelease() { if (View) { PyBuffer_Release(View); } } } release{ &view }; constexpr Py_ssize_t MaxPayloadSize = 64 * 1024 * 1024; if (view.len < 0) { PyErr_SetString(PyExc_ValueError, "buffer length is negative"); py::throw_error_already_set(); } if (view.len > MaxPayloadSize) { PyErr_Format( PyExc_ValueError, "buffer too large (%zd bytes, max %zd)", view.len, MaxPayloadSize); py::throw_error_already_set(); } const size_t size = static_cast<size_t>(view.len); payload.data.resize(size); if (size > 0) { memcpy(payload.data.data(), view.buf, size); } } ) .def("__repr__", +[](const This& payload) -> std::string { return pxr::TfStringPrintf( "ManifestPayload(encoding='%s', size=%zu)", payload.encoding.c_str(), payload.data.size()); })
```

<a id="sym-351030"></a>

## __anond15045d50111::_wrapManifestPayload::__anond15045d50202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 30 · function

```
__anond15045d50111::_wrapManifestPayload::__anond15045d50202(const This& payload)
```

Лямбда AST · строки 30–51

```
29 Захват лямбды — []
31 Объявляет — const size_t size = payload.data.size();
32 Если (size > static_cast<size_t>(PY_SSIZE_T_MAX))
34   Вызывает PyErr_SetString(PyExc_OverflowError, "payload too large for Python bytes")
35   Вызывает py::throw_error_already_set()
38 Объявляет — const char* buf = size > 0 ? reinterpret_cast<const char*>(payload.data.data()) : nullptr;
42 Объявляет — PyObject* pyBytes = PyBytes_FromStringAndSize(buf, static_cast<Py_ssize_t>(size));
45 Если (!pyBytes)
47   Вызывает py::throw_error_already_set()
50 Возвращает py::object(py::handle<>(pyBytes))
```

<a id="sym-351031"></a>

## __anond15045d50111::_wrapManifestPayload::__anond15045d50302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 55 · function

```
__anond15045d50111::_wrapManifestPayload::__anond15045d50302(This& payload, py::object obj)
```

Лямбда AST · строки 55–98

```
54 Захват лямбды — []
56 Объявляет — Py_buffer view;
58 Если (PyObject_GetBuffer(obj.ptr(), &view, PyBUF_SIMPLE) != 0)
59   Вызывает py::throw_error_already_set()
61 Объявляет — struct FPyBufferRelease { Py_buffer* View; ~FPyBufferRelease() { if (View) { PyBuffer_Release(View); } } } release{ &view };
73 Объявляет — constexpr Py_ssize_t MaxPayloadSize = 64 * 1024 * 1024;
75 Если (view.len < 0)
77   Вызывает PyErr_SetString(PyExc_ValueError, "buffer length is negative")
78   Вызывает py::throw_error_already_set()
81 Если (view.len > MaxPayloadSize)
83   Вызывает PyErr_Format( PyExc_ValueError, "buffer too large (%zd bytes, max %zd)", view.len, MaxPayloadSize)
88   Вызывает py::throw_error_already_set()
91 Объявляет — const size_t size = static_cast<size_t>(view.len);
93 Вызывает payload.data.resize(size)
94 Если (size > 0)
96   Вызывает memcpy(payload.data.data(), view.buf, size)
```

<a id="sym-351032"></a>

## __anond15045d50111::_wrapManifestPayload::__anond15045d50302::FPyBufferRelease::~FPyBufferRelease

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 64 · function

```
__anond15045d50111::_wrapManifestPayload::__anond15045d50302::FPyBufferRelease::~FPyBufferRelease()
```

AST · строки 64–70

```
66 Если (View)
68   Вызывает PyBuffer_Release(View)
```

<a id="sym-351033"></a>

## __anond15045d50111::_wrapManifestPayload::__anond15045d50402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 101 · function

```
std::string __anond15045d50111::_wrapManifestPayload::__anond15045d50402(const This& payload)
```

Лямбда AST · строки 101–106

```
101 Захват лямбды — []
102 Возвращает pxr::TfStringPrintf( "ManifestPayload(encoding='%s', size=%zu)", payload.encoding.c_str(), payload.data.size())
```

<a id="sym-351034"></a>

## __anond15045d50111::_wrapManifestLoad

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 110 · function

```
void __anond15045d50111::_wrapManifestLoad()
```

AST · строки 110–134

```
112 Вызывает pxr::TfPyWrapEnum<ManifestLoadStatus>()
114 Операция — using This = ManifestLoadResult;
116 Вызывает py::class_<This>("ManifestLoadResult") .def_readwrite("status", &This::status) .def_readwrite("payload", &This::payload) .def_readwrite("message", &This::message) .def("__bool__", +[](const This& r) { return r.status != ManifestLoadStatus::Error; }) .def("__repr__", +[](const This& r) -> std::string { return pxr::TfStringPrintf( "ManifestLoadResult(status=%d, message='%s')", static_cast<int>(r.status), r.message.c_str()); })
```

<a id="sym-351035"></a>

## __anond15045d50111::_wrapManifestLoad::__anond15045d50502

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 122 · function

```
__anond15045d50111::_wrapManifestLoad::__anond15045d50502(const This& r)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Возвращает r.status != ManifestLoadStatus::Error
```

<a id="sym-351036"></a>

## __anond15045d50111::_wrapManifestLoad::__anond15045d50602

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 127 · function

```
std::string __anond15045d50111::_wrapManifestLoad::__anond15045d50602(const This& r)
```

Лямбда AST · строки 127–132

```
126 Захват лямбды — []
128 Возвращает pxr::TfStringPrintf( "ManifestLoadResult(status=%d, message='%s')", static_cast<int>(r.status), r.message.c_str())
```

<a id="sym-351037"></a>

## __anond15045d50111::_wrapManifestSave

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 136 · function

```
void __anond15045d50111::_wrapManifestSave()
```

AST · строки 136–159

```
138 Вызывает pxr::TfPyWrapEnum<ManifestSaveStatus>()
140 Операция — using This = ManifestSaveResult;
142 Вызывает py::class_<This>("ManifestSaveResult") .def_readwrite("status", &This::status) .def_readwrite("message", &This::message) .def("__bool__", +[](const This& r) { return r.status != ManifestSaveStatus::Error; }) .def("__repr__", +[](const This& r) -> std::string { return pxr::TfStringPrintf( "ManifestSaveResult(status=%d, message='%s')", static_cast<int>(r.status), r.message.c_str()); })
```

<a id="sym-351038"></a>

## __anond15045d50111::_wrapManifestSave::__anond15045d50702

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 147 · function

```
__anond15045d50111::_wrapManifestSave::__anond15045d50702(const This& r)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает r.status != ManifestSaveStatus::Error
```

<a id="sym-351039"></a>

## __anond15045d50111::_wrapManifestSave::__anond15045d50802

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 152 · function

```
std::string __anond15045d50111::_wrapManifestSave::__anond15045d50802(const This& r)
```

Лямбда AST · строки 152–157

```
151 Захват лямбды — []
153 Возвращает pxr::TfStringPrintf( "ManifestSaveResult(status=%d, message='%s')", static_cast<int>(r.status), r.message.c_str())
```

<a id="sym-351040"></a>

## wrapManifestTypes

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapManifestTypes.cpp, строка 163 · function

```
void wrapManifestTypes()
```

AST · строки 163–168

```
165 Вызывает _wrapManifestPayload()
166 Вызывает _wrapManifestLoad()
167 Вызывает _wrapManifestSave()
```

<a id="sym-351041"></a>

## PXR_BOOST_PYTHON_MODULE

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapModule.cpp, строка 12 · function

```
PXR_BOOST_PYTHON_MODULE(UsdPregen)
```

AST · строки 12–43

```
14 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
17 Защищённый блок — try
18   Вызывает py::import("pxr.Sdf")
19   Вызывает py::import("pxr.Tf")
20   Обработчик исключения — catch (...)
21     Вызывает PyErr_Print()
24 Вызывает _WRAP(StoragePlugin)
25 Вызывает _WRAP(ManifestSerializer)
27 Вызывает _WRAP(AssetDefinitionRegistry)
28 Вызывает _WRAP(StorageOptions)
29 Вызывает _WRAP(JsonStoragePlugin)
30 Вызывает _WRAP(DiscoveryOptions)
31 Вызывает _WRAP(DiscoveryPlugin)
32 Вызывает _WRAP(ExtAssetDefinition)
33 Вызывает _WRAP(JsonManifestSerializer)
34 Вызывает _WRAP(Manifest)
35 Вызывает _WRAP(ManifestTypes)
36 Вызывает _WRAP(PermutationOps)
37 Вызывает _WRAP(PrimPermutation)
38 Вызывает _WRAP(SceneDiscovery)
39 Вызывает _WRAP(SceneTracker)
40 Вызывает _WRAP(Target)
41 Вызывает _WRAP(TrackedPrim)
```

<a id="sym-351042"></a>

## __anonccee10d30111::_wrapPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPermutationOps.cpp, строка 23 · function

```
void __anonccee10d30111::_wrapPermutationOp()
```

AST · строки 23–32

```
25 Операция — using This = PermutationOp;
27 Вызывает py::class_<This, PermutationOpRefPtr, py::noncopyable> ("PermutationOp", py::no_init) .def("GetUniqueId", &This::GetUniqueId) .def("Apply", &This::Apply)
```

<a id="sym-351043"></a>

## __anonccee10d30111::_wrapUsdVariantPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPermutationOps.cpp, строка 34 · function

```
void __anonccee10d30111::_wrapUsdVariantPermutationOp()
```

AST · строки 34–48

```
36 Операция — using This = UsdVariantPermutationOp;
38 Вызывает py::class_<This, UsdVariantPermutationOpRefPtr, py::bases<PermutationOp>, py::noncopyable> ("UsdVariantPermutationOp", py::no_init) .def(py::init<const std::string&, const std::string&>( (py::arg("variantSet"), py::arg("variant")))) .def("GetVariantSelection", &This::GetVariantSelection) .def("FromSerialized", &This::FromSerialized, (py::arg("variantSet"), py::arg("variant"))) .staticmethod("FromSerialized")
```

<a id="sym-351044"></a>

## __anonccee10d30111::_wrapUsdInheritPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPermutationOps.cpp, строка 50 · function

```
void __anonccee10d30111::_wrapUsdInheritPermutationOp()
```

AST · строки 50–67

```
52 Операция — using This = UsdInheritPermutationOp;
54 Вызывает py::class_<This, UsdInheritPermutationOpRefPtr, py::bases<PermutationOp>, py::noncopyable> ("UsdInheritPermutationOp", py::no_init) .def(py::init<const pxr::SdfPath&, pxr::SdfListOpType>( (py::arg("pathToInherit"), py::arg("listOpType") = pxr::SdfListOpTypePrepended))) .def("GetPathToInherit", &This::GetPathToInherit, py::return_value_policy<py::return_by_value>()) .def("GetListOpType", &This::GetListOpType) .def("FromSerialized", &This::FromSerialized, (py::arg("pathToInherit"), py::arg("listOpType") = pxr::SdfListOpTypePrepended)) .staticmethod("FromSerialized")
```

<a id="sym-351045"></a>

## __anonccee10d30111::_wrapSchemaApplyPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPermutationOps.cpp, строка 69 · function

```
void __anonccee10d30111::_wrapSchemaApplyPermutationOp()
```

AST · строки 69–80

```
71 Операция — using This = SchemaApplyPermutationOp;
73 Вызывает py::class_<This, SchemaApplyPermutationOpRefPtr, py::bases<PermutationOp>, py::noncopyable> ("SchemaApplyPermutationOp", py::no_init) .def(py::init<const std::string&>((py::arg("schemaName")))) .def("GetSchemaName", &This::GetSchemaName) .def("FromSerialized", &This::FromSerialized, (py::arg("schemaName"))) .staticmethod("FromSerialized")
```

<a id="sym-351046"></a>

## wrapPermutationOps

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPermutationOps.cpp, строка 84 · function

```
void wrapPermutationOps()
```

AST · строки 84–90

```
86 Вызывает _wrapPermutationOp()
87 Вызывает _wrapUsdVariantPermutationOp()
88 Вызывает _wrapUsdInheritPermutationOp()
89 Вызывает _wrapSchemaApplyPermutationOp()
```

<a id="sym-351047"></a>

## wrapPrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPrimPermutation.cpp, строка 17 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE void wrapPrimPermutation()
```

AST · строки 17–67

```
19 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
21 Операция — using This = PrimPermutation;
23 Вызывает py::class_<This> ("PrimPermutation") .def(py::init<>()) .def(py::init<const pxr::SdfPath&>((py::arg("path")))) .def("GetPath", +[](const This& perm) -> pxr::SdfPath { return perm.GetPath(); }) .def("GetUniqueId", &This::GetUniqueId) .def("AppendOp", &This::AppendOp) .def("GetOps", +[](const This& perm) -> PermutationOpVector { return perm.GetOps(); }, py::return_value_policy<pxr::TfPySequenceToList>()) .def("GetConsumesDescendants", &This::GetConsumesDescendants) .def("SetConsumesDescendants", &This::SetConsumesDescendants) .def("IsEmpty", &This::IsEmpty) .def("__repr__", +[](const This& perm) -> std::string { return pxr::TfStringPrintf( "PrimPermutation(uid='%s')" , perm.GetUniqueId().c_str() ); })
62 Операция — using Vec = std::vector<PrimPermutation>;
63 Вызывает py::to_python_converter<Vec, pxr::TfPySequenceToPython<Vec>>()
64 Вызывает pxr::TfPyContainerConversions::from_python_sequence< Vec, pxr::TfPyContainerConversions:: variable_capacity_all_items_convertible_policy>()
```

<a id="sym-351048"></a>

## wrapPrimPermutation::__anona4b4b5190102

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPrimPermutation.cpp, строка 31 · function

```
pxr::SdfPath wrapPrimPermutation::__anona4b4b5190102(const This& perm)
```

Лямбда AST · строки 31–33

```
31 Захват лямбды — []
32 Возвращает perm.GetPath()
```

<a id="sym-351049"></a>

## wrapPrimPermutation::__anona4b4b5190202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPrimPermutation.cpp, строка 40 · function

```
PermutationOpVector wrapPrimPermutation::__anona4b4b5190202(const This& perm)
```

Лямбда AST · строки 40–42

```
40 Захват лямбды — []
41 Возвращает perm.GetOps()
```

<a id="sym-351050"></a>

## wrapPrimPermutation::__anona4b4b5190302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapPrimPermutation.cpp, строка 52 · function

```
std::string wrapPrimPermutation::__anona4b4b5190302(const This& perm)
```

Лямбда AST · строки 52–58

```
52 Захват лямбды — []
53 Возвращает pxr::TfStringPrintf( "PrimPermutation(uid='%s')" , perm.GetUniqueId().c_str() )
```

<a id="sym-351051"></a>

## __anoncee1652f0111::_TraverseAndFindTargets

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneDiscovery.cpp, строка 24 · function

```
py::object __anoncee1652f0111::_TraverseAndFindTargets(SceneDiscovery & traversal)
```

AST · строки 24–40

```
26 Объявляет — SceneDiscovery::ResultMap results;
27 Объявляет — bool success = traversal.TraverseAndFindTargets(results);
28 Объявляет — py::dict py_results;
29 Перебор — for (auto const& [path, vec] : results)
31   Объявляет — py::list py_list;
32   Перебор — for (const TargetUid& uid : vec)
34     Вызывает py_list.append(uid)
36   Записывает в py_results[path] значение py::tuple(py_list)
39 Возвращает py::make_tuple(success, py_results)
```

<a id="sym-351052"></a>

## wrapSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneDiscovery.cpp, строка 44 · function

```
void wrapSceneDiscovery()
```

AST · строки 44–62

```
46 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
48 Операция — typedef SceneDiscovery This;
50 Вызывает py::class_<This, py::noncopyable> ("SceneDiscovery", py::no_init) .def(py::init<pxr::UsdStageRefPtr>( (py::arg("stage")) )) .def(py::init<pxr::UsdStageRefPtr, DiscoveryOptions>( (py::arg("stage"), py::arg("options")) )) .def("GetTargetData", &This::GetTargetData) .def("TraverseAndFindTargets", &_TraverseAndFindTargets) .def("SaveDiscoveryData", &This::SaveDiscoveryData)
```

<a id="sym-351053"></a>

## __anon6d48ecc30111::_TrackedPrim_enter

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneTracker.cpp, строка 28 · function

```
std::shared_ptr<TrackedPrim> __anon6d48ecc30111::_TrackedPrim_enter(std::shared_ptr<TrackedPrim> trackedPrim)
```

AST · строки 28–31

```
30 Возвращает trackedPrim
```

<a id="sym-351054"></a>

## __anon6d48ecc30111::_TrackedPrim_exit

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneTracker.cpp, строка 34 · function

```
bool __anon6d48ecc30111::_TrackedPrim_exit(std::shared_ptr<TrackedPrim> trackedPrim,py::object exc_type,py::object exc,py::object tb)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–39

```
38 Возвращает false
```

<a id="sym-351055"></a>

## wrapTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneTracker.cpp, строка 43 · function

```
void wrapTrackedPrim()
```

AST · строки 43–58

```
45 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
47 Операция — typedef TrackedPrim This;
49 Вызывает py::class_<This, std::shared_ptr<TrackedPrim>, py::noncopyable> ("TrackedPrim", py::no_init) .def("HasUnprocessedPermutations", &This::HasUnprocessedPermutations) .def("PrepareNextPermutation", &This::PrepareNextPermutation) // context manager support .def("__enter__", &_TrackedPrim_enter) .def("__exit__", &_TrackedPrim_exit)
```

<a id="sym-351056"></a>

## __anon6d48ecc30211::_StartTrackingPrim

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneTracker.cpp, строка 66 · function

```
py::object __anon6d48ecc30211::_StartTrackingPrim(SceneTracker & tracker,const pxr::UsdPrim & prim)
```

AST · строки 66–72

```
68 Объявляет — py::object py_self{ std::make_shared<TrackedPrim>(tracker.StartTrackingPrim(prim)) };
71 Возвращает py_self
```

<a id="sym-351057"></a>

## wrapSceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneTracker.cpp, строка 76 · function

```
void wrapSceneTracker()
```

AST · строки 76–118

```
78 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
80 Операция — typedef SceneTracker This;
82 Вызывает pxr::TfPyFunctionFromPython<void(const pxr::SdfPath&, const TargetUid&)>()
84 Объявляет — py::scope s = py::class_<This, SceneTrackerRefPtr, py::noncopyable> ("SceneTracker", py::no_init) .def("__init__", py::make_constructor( +[](const pxr::UsdStageRefPtr& stage) { SceneTrackerRefPtr tracker = SceneTracker::Create(stage); if (!tracker) { PyErr_SetString(PyExc_RuntimeError, "Failed to create SceneTracker"); py::throw_error_already_set(); } return tracker; }, py::default_call_policies(), (py::arg("stage")))) .def("__init__", py::make_constructor( +[](const pxr::UsdStageRefPtr& stage, const DiscoveryOptions& options) { SceneTrackerRefPtr tracker = SceneTracker::Create(stage, options); if (!tracker) { PyErr_SetString(PyExc_RuntimeError, "Failed to create SceneTracker"); py::throw_error_already_set(); } return tracker; }, py::default_call_policies(), (py::arg("stage"), py::arg("options")))) .def("GetTargetData", &This::GetTargetData) .def("HasErrors", &This::HasErrors) .def("SaveDataLayer", &This::SaveDataLayer) .def("SetTargetCreatedCallback", &This::SetTargetCreatedCallback) .def("RemoveTargetCreatedCallback", &This::RemoveTargetCreatedCallback) .def("StartTrackingPrim", &_StartTrackingPrim) ;
```

<a id="sym-351058"></a>

## wrapSceneTracker::__anon6d48ecc30302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneTracker.cpp, строка 87 · function

```
wrapSceneTracker::__anon6d48ecc30302(const pxr::UsdStageRefPtr& stage)
```

Лямбда AST · строки 87–95

```
87 Захват лямбды — []
88 Объявляет — SceneTrackerRefPtr tracker = SceneTracker::Create(stage);
89 Если (!tracker)
91   Вызывает PyErr_SetString(PyExc_RuntimeError, "Failed to create SceneTracker")
92   Вызывает py::throw_error_already_set()
94 Возвращает tracker
```

<a id="sym-351059"></a>

## wrapSceneTracker::__anon6d48ecc30402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapSceneTracker.cpp, строка 99 · function

```
wrapSceneTracker::__anon6d48ecc30402(const pxr::UsdStageRefPtr& stage, const DiscoveryOptions& options)
```

Лямбда AST · строки 99–107

```
99 Захват лямбды — []
100 Объявляет — SceneTrackerRefPtr tracker = SceneTracker::Create(stage, options);
101 Если (!tracker)
103   Вызывает PyErr_SetString(PyExc_RuntimeError, "Failed to create SceneTracker")
104   Вызывает py::throw_error_already_set()
106 Возвращает tracker
```

<a id="sym-351060"></a>

## __anon7255faca0111::_Options_setattr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStorageOptions.cpp, строка 22 · function

```
void __anon7255faca0111::_Options_setattr(py::object obj,py::str name,py::object value)
```

AST · строки 22–48

```
26 Объявляет — static const std::set<std::string> fieldNames { "storagePluginName", "manifestDir", "packageSubPathTemplate" };
33 Объявляет — const std::string nameStr = py::extract<std::string>(name);
35 Если (fieldNames.count(nameStr))
38   Объявляет — py::object object_type(py::handle<>(py::borrowed((PyObject*)&PyBaseObject_Type)));
39   Объявляет — py::object base_setattr = object_type.attr("__setattr__");
40   Вызывает base_setattr(obj, name, value)
42 Иначе
44   Вызывает PyErr_SetString(PyExc_AttributeError, ("Unknown attribute: " + nameStr).c_str())
46   Вызывает py::throw_error_already_set()
```

<a id="sym-351061"></a>

## wrapStorageOptions

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStorageOptions.cpp, строка 52 · function

```
void wrapStorageOptions()
```

AST · строки 52–76

```
54 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
56 Операция — typedef StorageOptions This;
58 Вызывает py::class_<This>("StorageOptions") .def(py::init<>()) .def_readwrite("storagePluginName", &This::storagePluginName) .def_readwrite("manifestDir", &This::manifestDir) .def_readwrite("packageSubPathTemplate", &This::packageSubPathTemplate) .def("__repr__", &This::DumpToString) .def("__setattr__", &_Options_setattr) .def(py::self == py::self) .def(py::self != py::self)
```

<a id="sym-351062"></a>

## __anon6a3558cd0111::StoragePluginWrapper::StoragePluginWrapper

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 51 · function

```
__anon6a3558cd0111::StoragePluginWrapper::StoragePluginWrapper(const StorageOptions & options)
```

AST · строки 51–54

```
52 Инициализирует — : StoragePlugin(options)
53 Пустое тело функции.
```

<a id="sym-351063"></a>

## __anon6a3558cd0111::StoragePluginWrapper::~StoragePluginWrapper

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 56 · prototype

```
__anon6a3558cd0111::StoragePluginWrapper::~StoragePluginWrapper()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351064"></a>

## __anon6a3558cd0111::StoragePluginWrapper::default_Initialize

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 62 · function

```
bool __anon6a3558cd0111::StoragePluginWrapper::default_Initialize()
```

Возвращает результат StoragePlugin::Initialize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает StoragePlugin::Initialize()
```

<a id="sym-351065"></a>

## __anon6a3558cd0111::StoragePluginWrapper::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 68 · function

```
bool __anon6a3558cd0111::StoragePluginWrapper::Initialize()
```

Возвращает результат CallPythonOverride с аргументами this, "Initialize", // Default implementation &This::default_Initialize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–76

```
70 Возвращает CallPythonOverride(this, "Initialize", // Default implementation &This::default_Initialize)
```

<a id="sym-351066"></a>

## __anon6a3558cd0111::StoragePluginWrapper::default_Shutdown

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 82 · function

```
bool __anon6a3558cd0111::StoragePluginWrapper::default_Shutdown()
```

Возвращает результат StoragePlugin::Shutdown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает StoragePlugin::Shutdown()
```

<a id="sym-351067"></a>

## __anon6a3558cd0111::StoragePluginWrapper::Shutdown

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 88 · function

```
bool __anon6a3558cd0111::StoragePluginWrapper::Shutdown()
```

Возвращает результат CallPythonOverride с аргументами this, "Shutdown", // Default implementation &This::default_Shutdown. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–96

```
90 Возвращает CallPythonOverride(this, "Shutdown", // Default implementation &This::default_Shutdown)
```

<a id="sym-351068"></a>

## __anon6a3558cd0111::StoragePluginWrapper::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 102 · function

```
ManifestSaveResult __anon6a3558cd0111::StoragePluginWrapper::StoreManifestPayload(const TargetUid & targetUid,const ManifestPayload & payload)
```

AST · строки 102–113

```
106 Возвращает CallPythonPureVirtual<ManifestSaveResult>(this, "StoreManifestPayload", // Args targetUid, payload)
```

<a id="sym-351069"></a>

## __anon6a3558cd0111::StoragePluginWrapper::default_PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 119 · function

```
ManifestSaveResult __anon6a3558cd0111::StoragePluginWrapper::default_PersistManifestPayload(const TargetUid & targetUid)
```

Возвращает результат StoragePlugin::PersistManifestPayload с аргументами targetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает StoragePlugin::PersistManifestPayload(targetUid)
```

<a id="sym-351070"></a>

## __anon6a3558cd0111::StoragePluginWrapper::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 125 · function

```
ManifestSaveResult __anon6a3558cd0111::StoragePluginWrapper::PersistManifestPayload(const TargetUid & targetUid)
```

Возвращает результат CallPythonOverride с аргументами this, "PersistManifestPayload", // Default implementation &This::default_PersistManifestPayload, // Args targetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–136

```
127 Возвращает CallPythonOverride(this, "PersistManifestPayload", // Default implementation &This::default_PersistManifestPayload, // Args targetUid)
```

<a id="sym-351071"></a>

## __anon6a3558cd0111::StoragePluginWrapper::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 142 · function

```
ManifestLoadResult __anon6a3558cd0111::StoragePluginWrapper::LoadManifestPayload(const TargetUid & targetUid)
```

AST · строки 142–150

```
144 Возвращает CallPythonPureVirtual<ManifestLoadResult>(this, "LoadManifestPayload", // Args targetUid)
```

<a id="sym-351072"></a>

## __anon6a3558cd0111::StoragePluginWrapper::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 156 · function

```
ManifestPayload __anon6a3558cd0111::StoragePluginWrapper::SerializeManifest(const Manifest & manifest)
```

AST · строки 156–164

```
158 Возвращает CallPythonPureVirtual<ManifestPayload>(this, "SerializeManifest", // Args manifest)
```

<a id="sym-351073"></a>

## __anon6a3558cd0111::StoragePluginWrapper::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 170 · function

```
Manifest __anon6a3558cd0111::StoragePluginWrapper::DeserializeManifestPayload(const ManifestPayload & payload)
```

AST · строки 170–175

```
172 Возвращает CallPythonPureVirtual<Manifest>(this, "DeserializeManifestPayload", payload)
```

<a id="sym-351074"></a>

## __anon6a3558cd0111::StoragePluginWrapper::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 181 · function

```
std::string __anon6a3558cd0111::StoragePluginWrapper::GetNameForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & defns,const std::string & assetType)
```

AST · строки 181–193

```
185 Возвращает CallPythonPureVirtual<std::string>(this, "GetNameForUAsset", // Args targetUid, defns, assetType)
```

<a id="sym-351075"></a>

## __anon6a3558cd0111::StoragePluginWrapper::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 199 · function

```
std::string __anon6a3558cd0111::StoragePluginWrapper::GetPackageSubPathForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & defns,const std::string & assetType)
```

AST · строки 199–211

```
203 Возвращает CallPythonPureVirtual<std::string>(this, "GetPackageSubPathForUAsset", // Args targetUid, defns, assetType)
```

<a id="sym-351076"></a>

## __anon6a3558cd0111::StoragePluginWrapper::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 217 · function

```
std::string __anon6a3558cd0111::StoragePluginWrapper::GetPathForManifest(const TargetUid & targetUid)
```

AST · строки 217–225

```
219 Возвращает CallPythonPureVirtual<std::string>(this, "GetPathForManifest", // Args targetUid)
```

<a id="sym-351077"></a>

## __anon6a3558cd0111::StoragePluginWrapper::GetOverride

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 231 · function

```
py::override __anon6a3558cd0111::StoragePluginWrapper::GetOverride(const char * functionName) const
```

Возвращает результат this->get_override с аргументами functionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает this->get_override(functionName)
```

<a id="sym-351078"></a>

## __anon6a3558cd0111::StoragePluginWrapper::Construct

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 237 · function

```
StoragePluginWrapper * __anon6a3558cd0111::StoragePluginWrapper::Construct(uintptr_t wrapper)
```

AST · строки 237–240

```
239 Возвращает reinterpret_cast<StoragePluginWrapper*>(wrapper)
```

<a id="sym-351079"></a>

## __anon6a3558cd0111::StoragePluginWrapper::Register

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 243 · function

```
void __anon6a3558cd0111::StoragePluginWrapper::Register(py::object cls,const std::string & pluginName)
```

AST · строки 243–267

```
251 Объявляет — py::object module = py::import("UsdPregen");
252 Объявляет — py::object storagePluginClass = module.attr("StoragePlugin");
254 Если (cls.ptr() == storagePluginClass.ptr())
256   Вызывает TF_CODING_ERROR( "Cannot register StoragePlugin base class directly. " "Register a Python subclass instead." )
260   Завершает вызов без значения
263 Если (Registry::FactoryFn fn = FactoryHelper::MakeFactory(cls))
265   Вызывает Registry::GetInstance().RegisterFactory(pluginName, fn)
```

<a id="sym-351080"></a>

## __anon6a3558cd0111::StoragePluginWrapper::Create

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 270 · function

```
py::object __anon6a3558cd0111::StoragePluginWrapper::Create(const StorageOptions & options)
```

AST · строки 270–276

```
272 Объявляет — StoragePluginRefPtr storage = Registry::GetInstance().Create(options);
274 Возвращает internal::py:: CreatePythonPluginObject<StoragePluginWrapper>(storage)
```

<a id="sym-351081"></a>

## __anon6a3558cd0111::_ResolvePackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 280 · function

```
std::string __anon6a3558cd0111::_ResolvePackageSubPathTemplate(const std::string & templateStr,const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType,py::dict substitutions)
```

AST · строки 280–305

```
287 Объявляет — std::unordered_map<std::string, std::string> map;
289 Объявляет — py::list keys = substitutions.keys();
290 Цикл — for (Py_ssize_t i = 0; i < py::len(keys); ++i)
292   Объявляет — std::string key = py::extract<std::string>(keys[i]);
294   Объявляет — std::string value = py::extract<std::string>( substitutions[keys[i]]);
296   Записывает в map[key] значение value
299 Возвращает StoragePlugin::ResolvePackageSubPathTemplate( templateStr, targetUid, definitions, assetType, map)
```

<a id="sym-351082"></a>

## wrapStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapStoragePlugin.cpp, строка 310 · function

```
void wrapStoragePlugin()
```

AST · строки 310–389

```
312 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
314 Операция — using This = StoragePlugin;
315 Операция — using Wrapper = StoragePluginWrapper;
317 Вызывает py::register_ptr_to_python<StoragePluginRefPtr>()
319 Вызывает py::class_<Wrapper, py::noncopyable> ("StoragePlugin", py::no_init) .def("__init__", py::make_constructor(&Wrapper::Construct)) .def("Initialize", &StoragePlugin::Initialize, &StoragePluginWrapper::default_Initialize) .def("Shutdown", &StoragePlugin::Shutdown, &StoragePluginWrapper::default_Shutdown) .def("LoadManifestPayload", py::pure_virtual(&This::LoadManifestPayload), (py::arg("targetUid"))) .def("StoreManifestPayload", py::pure_virtual(&StoragePlugin::StoreManifestPayload), (py::arg("targetUid"), py::arg("payload"))) .def("PersistManifestPayload", &StoragePlugin::PersistManifestPayload, &StoragePluginWrapper::default_PersistManifestPayload, (py::arg("targetUid"))) .def("SerializeManifest", py::pure_virtual(&StoragePlugin::SerializeManifest), (py::arg("manifest"))) .def("DeserializeManifestPayload", py::pure_virtual(&This::DeserializeManifestPayload), (py::arg("payload"))) .def("GetNameForUAsset", py::pure_virtual(&This::GetNameForUAsset), (py::arg("targetUid"), py::arg("definitions"), py::arg("assetType"))) .def("GetPackageSubPathForUAsset", py::pure_virtual(&This::GetPackageSubPathForUAsset), (py::arg("targetUid"), py::arg("definitions"), py::arg("assetType"))) .def("GetPathForManifest", py::pure_virtual(&This::GetPathForManifest), (py::arg("targetUid"))) .def("GetOptions", &This::GetOptions, py::return_internal_reference<>()) .def("DefaultPackageSubPathTemplate", &This::DefaultPackageSubPathTemplate, py::return_value_policy<py::copy_const_reference>()) .staticmethod("DefaultPackageSubPathTemplate") .def("ResolvePackageSubPathTemplate", &_ResolvePackageSubPathTemplate) .staticmethod("ResolvePackageSubPathTemplate") .def("Register", &Wrapper::Register, (py::arg("cls"), py::arg("pluginName"))) .staticmethod("Register") .def("Create", &Wrapper::Create, (py::arg("options"))) .staticmethod("Create")
```

<a id="sym-351083"></a>

## __anon260ccbf00111::_wrapTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 24 · function

```
void __anon260ccbf00111::_wrapTargetUid()
```

AST с фрагментами · строки 24–57

```
26 Операция — typedef TargetUid This;
28 Вызывает py::class_<This> ("TargetUid") .def(py::init<>()) .def(py::init<const std::string&>( (py::arg("definitionUid")))) .def(py::init<const std::string&, const std::string&>( (py::arg("definitionUid"), py::arg("permutationUid")))) .def("GetDefinitionUid", &This::GetDefinitionUid) .def("GetPermutationUid", &This::GetPermutationUid) .def("HasPermutationUid", &This::HasPermutationUid) .def("IsValid", &This::IsValid) .def("__bool__", &This::operator bool) .def("__repr__", +[](const This& targetUid) -> std::string { return pxr::TfStringPrintf( "UsdPregen.TargetUid('%s')" , pxr::TfStringify(targetUid).c_str()); }) .def("__str__", +[](const This& targetUid) -> std::string { return pxr::TfStringify(targetUid); }) .def("__hash__", +[](const This & targetUid) -> std::size_t { return std::hash<std::string>{}(pxr::TfStringify(targetUid)); }) .def(py::self == py::self) .def(py::self != py::self) .def(py::self < py::self)
```

<a id="sym-351084"></a>

## __anon260ccbf00111::_wrapTargetUid::__anon260ccbf00202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 41 · function

```
std::string __anon260ccbf00111::_wrapTargetUid::__anon260ccbf00202(const This& targetUid)
```

Лямбда AST · строки 41–46

```
41 Захват лямбды — []
42 Возвращает pxr::TfStringPrintf( "UsdPregen.TargetUid('%s')" , pxr::TfStringify(targetUid).c_str())
```

<a id="sym-351085"></a>

## __anon260ccbf00111::_wrapTargetUid::__anon260ccbf00302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 47 · function

```
std::string __anon260ccbf00111::_wrapTargetUid::__anon260ccbf00302(const This& targetUid)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает pxr::TfStringify(targetUid)
```

<a id="sym-351086"></a>

## __anon260ccbf00111::_wrapTargetUid::__anon260ccbf00402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 50 · function

```
std::size_t __anon260ccbf00111::_wrapTargetUid::__anon260ccbf00402(const This & targetUid)
```

Лямбда AST · строки 50–52

```
50 Захват лямбды — []
51 Возвращает std::hash<std::string>{}(pxr::TfStringify(targetUid))
```

<a id="sym-351087"></a>

## __anon260ccbf00111::_wrapTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 59 · function

```
void __anon260ccbf00111::_wrapTargetDefinitionEntry()
```

AST · строки 59–79

```
61 Операция — typedef TargetDefinitionEntry This;
63 Вызывает py::class_<This> ("TargetDefinitionEntry", py::no_init) .def("GetDefinition", &This::GetDefinition, py::return_internal_reference<>()) .def("GetScenePath", +[](const This& target) -> pxr::SdfPath { return target.GetScenePath(); }) .def("GetPermutationOps", +[](const This& target) { py::list result; for (const PermutationOpRefPtr& op : target.GetPermutationOps()) { result.append(op); } return result; })
```

<a id="sym-351088"></a>

## __anon260ccbf00111::_wrapTargetDefinitionEntry::__anon260ccbf00502

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 67 · function

```
pxr::SdfPath __anon260ccbf00111::_wrapTargetDefinitionEntry::__anon260ccbf00502(const This& target)
```

Лямбда AST · строки 67–69

```
67 Захват лямбды — []
68 Возвращает target.GetScenePath()
```

<a id="sym-351089"></a>

## __anon260ccbf00111::_wrapTargetDefinitionEntry::__anon260ccbf00602

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 70 · function

```
__anon260ccbf00111::_wrapTargetDefinitionEntry::__anon260ccbf00602(const This& target)
```

Лямбда AST · строки 70–77

```
70 Захват лямбды — []
71 Объявляет — py::list result;
72 Перебор — for (const PermutationOpRefPtr& op : target.GetPermutationOps())
74   Вызывает result.append(op)
76 Возвращает result
```

<a id="sym-351090"></a>

## __anon260ccbf00111::_wrapTargetData

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 81 · function

```
void __anon260ccbf00111::_wrapTargetData()
```

AST с фрагментами · строки 81–134

```
83 Операция — typedef TargetData This;
85 Вызывает py::class_<This, TargetDataRefPtr> ("TargetData") .def(py::init<>()) .def("GetUniqueId", &This::GetUniqueId) .def("NumDefinitionEntries", &This::NumDefinitionEntries) .def("GetDefinitionEntry", &This::GetDefinitionEntry, py::return_internal_reference<>()) .def("GetDefinitionEntries", +[](const This& targetData) { py::list result; for (const TargetDefinitionEntry& entry : targetData.GetDefinitionEntries()) { result.append(entry); } return result; }) .def("GetDependencies", +[](const This& targetData) { py::list result; for (const TargetUid& uid : targetData.GetDependencies()) { result.append(uid); } return result; }) .def("GetEncapsulatedDefinitionPaths", +[](const This& targetData) { py::object pySet(py::handle<>(PySet_New(nullptr))); for (const pxr::SdfPath& path : targetData.GetEncapsulatedDefinitionPaths()) { PySet_Add(pySet.ptr(), py::object(path).ptr()); } return pySet; }) .def("GetUnencapsulatedDefinitionPaths", +[](const This& targetData) { py::object pySet(py::handle<>(PySet_New(nullptr))); for (const pxr::SdfPath& path : targetData.GetUnencapsulatedDefinitionPaths()) { PySet_Add(pySet.ptr(), py::object(path).ptr()); } return pySet; }) .def("GetPermutationOverlay", &This::GetPermutationOverlay) .def("IsValid", &This::IsValid) .def("__bool__", &This::operator bool) .def("__repr__", +[](const This& data) -> std::string { if (data.IsValid()) { return pxr::TfStringPrintf("UsdPregen.TargetData()"); } return "invalid target"; })
```

<a id="sym-351091"></a>

## __anon260ccbf00111::_wrapTargetData::__anon260ccbf00702

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 92 · function

```
__anon260ccbf00111::_wrapTargetData::__anon260ccbf00702(const This& targetData)
```

Лямбда AST · строки 92–99

```
92 Захват лямбды — []
93 Объявляет — py::list result;
94 Перебор — for (const TargetDefinitionEntry& entry : targetData.GetDefinitionEntries())
96   Вызывает result.append(entry)
98 Возвращает result
```

<a id="sym-351092"></a>

## __anon260ccbf00111::_wrapTargetData::__anon260ccbf00802

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 100 · function

```
__anon260ccbf00111::_wrapTargetData::__anon260ccbf00802(const This& targetData)
```

Лямбда AST · строки 100–107

```
100 Захват лямбды — []
101 Объявляет — py::list result;
102 Перебор — for (const TargetUid& uid : targetData.GetDependencies())
104   Вызывает result.append(uid)
106 Возвращает result
```

<a id="sym-351093"></a>

## __anon260ccbf00111::_wrapTargetData::__anon260ccbf00902

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 108 · function

```
__anon260ccbf00111::_wrapTargetData::__anon260ccbf00902(const This& targetData)
```

Лямбда AST · строки 108–115

```
108 Захват лямбды — []
109 Объявляет — py::object pySet(py::handle<>(PySet_New(nullptr)));
110 Перебор — for (const pxr::SdfPath& path : targetData.GetEncapsulatedDefinitionPaths())
112   Вызывает PySet_Add(pySet.ptr(), py::object(path).ptr())
114 Возвращает pySet
```

<a id="sym-351094"></a>

## __anon260ccbf00111::_wrapTargetData::__anon260ccbf00a02

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 116 · function

```
__anon260ccbf00111::_wrapTargetData::__anon260ccbf00a02(const This& targetData)
```

Лямбда AST · строки 116–123

```
116 Захват лямбды — []
117 Объявляет — py::object pySet(py::handle<>(PySet_New(nullptr)));
118 Перебор — for (const pxr::SdfPath& path : targetData.GetUnencapsulatedDefinitionPaths())
120   Вызывает PySet_Add(pySet.ptr(), py::object(path).ptr())
122 Возвращает pySet
```

<a id="sym-351095"></a>

## __anon260ccbf00111::_wrapTargetData::__anon260ccbf00b02

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 127 · function

```
std::string __anon260ccbf00111::_wrapTargetData::__anon260ccbf00b02(const This& data)
```

Лямбда AST · строки 127–132

```
127 Захват лямбды — []
128 Если (data.IsValid())
129   Возвращает pxr::TfStringPrintf("UsdPregen.TargetData()")
131 Возвращает "invalid target"
```

<a id="sym-351096"></a>

## wrapTarget

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapTarget.cpp, строка 138 · function

```
void wrapTarget()
```

AST · строки 138–143

```
140 Вызывает _wrapTargetUid()
141 Вызывает _wrapTargetDefinitionEntry()
142 Вызывает _wrapTargetData()
```

<a id="sym-351097"></a>

## internal::py::PostRuntimeError

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.cpp, строка 23 · function

```
void internal::py::PostRuntimeError(const std::string & msg)
```

AST · строки 23–26

```
25 Вызывает TF_RUNTIME_ERROR("%s", msg.c_str())
```

<a id="sym-351098"></a>

## internal::py::PostWarning

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.cpp, строка 29 · function

```
void internal::py::PostWarning(const std::string & msg)
```

AST · строки 29–32

```
31 Вызывает TF_WARN("%s", msg.c_str())
```

<a id="sym-351099"></a>

## internal::py::GetPythonTraceback

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.cpp, строка 35 · function

```
std::string internal::py::GetPythonTraceback()
```

AST · строки 35–101

```
37 Объявляет — PyObject *type = nullptr, *value = nullptr, *traceback = nullptr;
38 Вызывает PyErr_Fetch(&type, &value, &traceback)
40 Если (!type)
42   Возвращает "No active Python exception."
46 Вызывает PyErr_NormalizeException(&type, &value, &traceback)
47 Если (traceback && value)
49   Вызывает PyException_SetTraceback(value, traceback)
52 Объявляет — std::string result;
55 Объявляет — PyObject* tracebackModule = PyImport_ImportModule("traceback");
56 Если (tracebackModule)
58   Объявляет — PyObject* formattedList = PyObject_CallMethod( tracebackModule, "format_exception", "O", value);
63   Если (formattedList)
65     Объявляет — PyObject* emptyStr = PyUnicode_FromString("");
66     Объявляет — PyObject* joined = emptyStr ? PyUnicode_Join(emptyStr, formattedList) : nullptr;
68     Если (joined)
70       Если (const char* utf8 = PyUnicode_AsUTF8(joined))
72         Записывает в result значение utf8
74       Вызывает Py_DECREF(joined)
76     Вызывает Py_XDECREF(emptyStr)
77     Вызывает Py_DECREF(formattedList)
79   Вызывает Py_DECREF(tracebackModule)
83 Если (result.empty() && value)
85   Объявляет — PyObject* strObj = PyObject_Str(value);
86   Если (strObj)
88     Если (const char* utf8 = PyUnicode_AsUTF8(strObj))
90       Записывает в result значение utf8
92     Вызывает Py_DECREF(strObj)
96 Вызывает Py_XDECREF(type)
97 Вызывает Py_XDECREF(value)
98 Вызывает Py_XDECREF(traceback)
100 Возвращает result
```

<a id="sym-351100"></a>

## internal::py::PostRuntimeError

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 31 · prototype

```
void internal::py::PostRuntimeError(const std::string & msg)
```

[Разбор связанной реализации](symbols-0352.md#sym-351097)

<a id="sym-351101"></a>

## internal::py::PostWarning

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 34 · prototype

```
void internal::py::PostWarning(const std::string & msg)
```

[Разбор связанной реализации](symbols-0352.md#sym-351098)

<a id="sym-351102"></a>

## internal::py::GetPythonTraceback

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 37 · prototype

```
std::string internal::py::GetPythonTraceback()
```

[Разбор связанной реализации](symbols-0352.md#sym-351099)

<a id="sym-351103"></a>

## internal::py::_SetErrorMessage

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 49 · function

```
void internal::py::_SetErrorMessage(T &,const std::string &)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-351104"></a>

## internal::py::_SetErrorMessage

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 55 · function

```
void internal::py::_SetErrorMessage(ManifestLoadResult & result,const std::string & msg)
```

AST · строки 55–64

```
59 Если (result.status == ManifestLoadStatus::Error && result.message.empty())
62   Записывает в result.message значение msg
```

<a id="sym-351105"></a>

## internal::py::_SetErrorMessage

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 68 · function

```
void internal::py::_SetErrorMessage(ManifestSaveResult & result,const std::string & msg)
```

AST · строки 68–77

```
72 Если (result.status == ManifestSaveStatus::Error && result.message.empty())
75   Записывает в result.message значение msg
```

<a id="sym-351106"></a>

## internal::py::VirtualDispatchHelper::DefaultResultHandler

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 103 · function

```
ReturnType internal::py::VirtualDispatchHelper::DefaultResultHandler(const PXR_BOOST_PYTHON_NAMESPACE::object & result)
```

AST · строки 103–108

```
106 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
107 Возвращает py::extract<ReturnType>(result)()
```

<a id="sym-351107"></a>

## internal::py::VirtualDispatchHelper::CallPythonOverrideWithResultHandler

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 119 · function

```
auto internal::py::VirtualDispatchHelper::CallPythonOverrideWithResultHandler(WrapperType * wrapper,const char * functionName,DefaultFn defaultFn,ResultFn && resultFn,Args &&...args)
```

AST с фрагментами · строки 119–190

```
126 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
128 Операция — using ReturnType = decltype((wrapper->*defaultFn)(args...));
130 Объявляет — pxr::TfPyLock lock;
132 Объявляет — py::object result;
134 Объявляет — auto CallDefault = [&]() -> ReturnType { return (wrapper->*defaultFn)(args...); };
143 Защищённый блок — try
145   Если (py::override func = wrapper->GetOverride(functionName))
147     Записывает в result значение py::object(func(args...))
149   Иначе
151     Возвращает CallDefault()
154   Обработчик исключения — catch (const py::error_already_set&)
156     Объявляет — const std::string msg = _BuildExceptionMsg( *wrapper, functionName, args...);
161     Вызывает PostRuntimeError(msg)
166     Объявляет — ReturnType errorResult;
167     Вызывает _SetErrorMessage(errorResult, msg)
169     Возвращает errorResult
176 Защищённый блок — try
178   Возвращает resultFn(result)
180   Обработчик исключения — catch (const py::error_already_set&)
182     Вызывает _EmitResultConversionError<ReturnType>( *wrapper, functionName, result.ptr() ? Py_TYPE(result.ptr())->tp_name : "unknown_type", args...)
188     Возвращает ReturnType{}
```

<a id="sym-351108"></a>

## internal::py::VirtualDispatchHelper::CallPythonOverrideWithResultHandler::__anon63b6d4c80102

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 135 · function

```
ReturnType internal::py::VirtualDispatchHelper::CallPythonOverrideWithResultHandler::__anon63b6d4c80102()
```

Лямбда AST с фрагментами · строки 135–137

```
134 Захват лямбды — [&]
136 Возвращает (wrapper->*defaultFn)(args...)
```

<a id="sym-351109"></a>

## internal::py::VirtualDispatchHelper::CallPythonOverride

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 199 · function

```
auto internal::py::VirtualDispatchHelper::CallPythonOverride(WrapperType * wrapper,const char * functionName,DefaultFn defaultFn,Args &&...args)
```

AST с фрагментами · строки 199–213

```
205 Операция — using ReturnType = decltype((wrapper->*defaultFn)(args...));
207 Возвращает CallPythonOverrideWithResultHandler( wrapper, functionName, defaultFn, DefaultResultHandler<ReturnType>, args...)
```

<a id="sym-351110"></a>

## internal::py::VirtualDispatchHelper::CallPythonPureVirtualWithResultHandler

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 224 · function

```
ReturnType internal::py::VirtualDispatchHelper::CallPythonPureVirtualWithResultHandler(WrapperType * wrapper,const char * functionName,ResultFn && resultFn,Args &&...args)
```

AST · строки 224–288

```
230 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
232 Объявляет — pxr::TfPyLock lock;
234 Объявляет — py::object result;
240 Защищённый блок — try
242   Если (py::override func = wrapper->GetOverride(functionName))
244     Записывает в result значение py::object(func(args...))
246   Иначе
248     Вызывает PyErr_SetString(PyExc_TypeError, "Failed to find function")
249     Выбрасывает исключение — throw py::error_already_set();
252   Обработчик исключения — catch (const py::error_already_set&)
254     Объявляет — const std::string msg = _BuildExceptionMsg( *wrapper, functionName, args...);
259     Вызывает PostRuntimeError(msg)
264     Объявляет — ReturnType errorResult;
265     Вызывает _SetErrorMessage(errorResult, msg)
267     Возвращает errorResult
274 Защищённый блок — try
276   Возвращает resultFn(result)
278   Обработчик исключения — catch (const py::error_already_set&)
280     Вызывает _EmitResultConversionError<ReturnType>( *wrapper, functionName, result.ptr() ? Py_TYPE(result.ptr())->tp_name : "unknown_type", args...)
286     Возвращает ReturnType{}
```

<a id="sym-351111"></a>

## internal::py::VirtualDispatchHelper::CallPythonPureVirtual

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 297 · function

```
ReturnType internal::py::VirtualDispatchHelper::CallPythonPureVirtual(WrapperType * wrapper,const char * functionName,Args &&...args)
```

AST · строки 297–307

```
302 Возвращает CallPythonPureVirtualWithResultHandler<ReturnType>( wrapper, functionName, DefaultResultHandler<ReturnType>, args...)
```

<a id="sym-351112"></a>

## internal::py::VirtualDispatchHelper::GetPythonClassName

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 312 · function

```
std::string internal::py::VirtualDispatchHelper::GetPythonClassName(const WrapperType & wrapper)
```

AST · строки 312–327

```
314 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
316 Объявляет — std::string clsName = typeid(WrapperType).name();
318 Если (PyObject* pyPtr = py::detail::wrapper_base_::get_owner(wrapper))
320   Объявляет — py::handle<> handle(py::borrowed(pyPtr));
321   Объявляет — py::object obj(handle);
322   Записывает в clsName значение py::extract<std::string>( obj.attr("__class__").attr("__name__"))()
326 Возвращает clsName
```

<a id="sym-351113"></a>

## internal::py::VirtualDispatchHelper::_GetPrimPtr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 336 · function

```
const pxr::UsdPrim * internal::py::VirtualDispatchHelper::_GetPrimPtr(const T &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 336–339

```
338 Возвращает nullptr
```

<a id="sym-351114"></a>

## internal::py::VirtualDispatchHelper::_GetPrimPtr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 342 · function

```
const pxr::UsdPrim * internal::py::VirtualDispatchHelper::_GetPrimPtr(const pxr::UsdPrim & prim)
```

Применяет унарный оператор & к prim и возвращает результат.

AST · строки 342–345

```
344 Возвращает &prim
```

<a id="sym-351115"></a>

## internal::py::VirtualDispatchHelper::_GetStagePtr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 349 · function

```
pxr::UsdStageRefPtr internal::py::VirtualDispatchHelper::_GetStagePtr(const T &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 349–352

```
351 Возвращает nullptr
```

<a id="sym-351116"></a>

## internal::py::VirtualDispatchHelper::_GetStagePtr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 355 · function

```
pxr::UsdStageRefPtr internal::py::VirtualDispatchHelper::_GetStagePtr(const pxr::UsdStageRefPtr & stage)
```

AST · строки 355–358

```
357 Возвращает stage
```

<a id="sym-351117"></a>

## internal::py::VirtualDispatchHelper::_GetTargetUidPtr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 362 · function

```
const TargetUid * internal::py::VirtualDispatchHelper::_GetTargetUidPtr(const T &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 362–365

```
364 Возвращает nullptr
```

<a id="sym-351118"></a>

## internal::py::VirtualDispatchHelper::_GetTargetUidPtr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 368 · function

```
const TargetUid * internal::py::VirtualDispatchHelper::_GetTargetUidPtr(const TargetUid & targetUid)
```

Применяет унарный оператор & к targetUid и возвращает результат.

AST · строки 368–371

```
370 Возвращает &targetUid
```

<a id="sym-351119"></a>

## internal::py::VirtualDispatchHelper::_FindPrimInArgs

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 374 · function

```
const pxr::UsdPrim * internal::py::VirtualDispatchHelper::_FindPrimInArgs()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 374–377

```
376 Возвращает nullptr
```

<a id="sym-351120"></a>

## internal::py::VirtualDispatchHelper::_FindPrimInArgs

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 381 · function

```
const pxr::UsdPrim * internal::py::VirtualDispatchHelper::_FindPrimInArgs(const First & first,const Rest &...rest)
```

AST · строки 381–388

```
383 Если (const pxr::UsdPrim* prim = _GetPrimPtr(first))
385   Возвращает prim
387 Возвращает _FindPrimInArgs(rest...)
```

<a id="sym-351121"></a>

## internal::py::VirtualDispatchHelper::_FindStageInArgs

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 391 · function

```
pxr::UsdStageRefPtr internal::py::VirtualDispatchHelper::_FindStageInArgs()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 391–394

```
393 Возвращает nullptr
```

<a id="sym-351122"></a>

## internal::py::VirtualDispatchHelper::_FindStageInArgs

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 398 · function

```
pxr::UsdStageRefPtr internal::py::VirtualDispatchHelper::_FindStageInArgs(const First & first,const Rest &...rest)
```

AST · строки 398–405

```
400 Если (pxr::UsdStageRefPtr stage = _GetStagePtr(first))
402   Возвращает stage
404 Возвращает _FindStageInArgs(rest...)
```

<a id="sym-351123"></a>

## internal::py::VirtualDispatchHelper::_FindTargetUidInArgs

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 408 · function

```
const TargetUid * internal::py::VirtualDispatchHelper::_FindTargetUidInArgs()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 408–411

```
410 Возвращает nullptr
```

<a id="sym-351124"></a>

## internal::py::VirtualDispatchHelper::_FindTargetUidInArgs

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 415 · function

```
const TargetUid * internal::py::VirtualDispatchHelper::_FindTargetUidInArgs(const First & first,const Rest &...rest)
```

AST · строки 415–422

```
417 Если (const TargetUid* targetUid = _GetTargetUidPtr(first))
419   Возвращает targetUid
421 Возвращает _FindTargetUidInArgs(rest...)
```

<a id="sym-351125"></a>

## internal::py::VirtualDispatchHelper::_GetArgContext

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 435 · function

```
std::string internal::py::VirtualDispatchHelper::_GetArgContext(const Args &...args)
```

AST · строки 435–480

```
438 Если (const pxr::UsdPrim* prim = _FindPrimInArgs(args...))
440   Если (prim->GetStage())
442     Объявляет — const pxr::SdfPath& primPath = prim->GetPrimPath();
444     Объявляет — const pxr::SdfLayerRefPtr rootLayer = prim->GetStage()->GetRootLayer();
447     Объявляет — const pxr::ArResolvedPath resolvedPath = rootLayer->GetResolvedPath();
450     Возвращает pxr::TfStringPrintf( " while processing prim <%s> in stage @%s@", primPath.GetText(), resolvedPath.GetPathString().c_str())
458 Если (pxr::UsdStageRefPtr stage = _FindStageInArgs(args...))
460   Объявляет — const pxr::SdfLayerRefPtr rootLayer = stage->GetRootLayer();
463   Объявляет — const pxr::ArResolvedPath resolvedPath = rootLayer->GetResolvedPath();
466   Возвращает pxr::TfStringPrintf( " while processing stage @%s@", resolvedPath.GetPathString().c_str())
472 Если (const TargetUid* targetUid = _FindTargetUidInArgs(args...))
474   Возвращает pxr::TfStringPrintf( " while processing target uid (%s)", targetUid->GetString().c_str())
479 Возвращает {}
```

<a id="sym-351126"></a>

## internal::py::VirtualDispatchHelper::_BuildExceptionMsg

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 489 · function

```
std::string internal::py::VirtualDispatchHelper::_BuildExceptionMsg(const WrapperType & wrapper,const char * functionName,const Args &...args)
```

AST · строки 489–507

```
494 Объявляет — const std::string argContext = _GetArgContext(args...);
496 Объявляет — const std::string traceback = GetPythonTraceback();
498 Объявляет — const std::string msg = pxr::TfStringPrintf( "Exception occurred from Python function %s.%s%s ...\n%s", GetPythonClassName(wrapper).c_str(), functionName, argContext.c_str(), traceback.c_str());
506 Возвращает msg
```

<a id="sym-351127"></a>

## internal::py::VirtualDispatchHelper::_EmitResultConversionError

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 514 · function

```
void internal::py::VirtualDispatchHelper::_EmitResultConversionError(const WrapperType & wrapper,const char * functionName,const char * actualType,const Args &...args)
```

AST · строки 514–539

```
520 Объявляет — const std::string argContext = _GetArgContext(args...);
522 Объявляет — const std::string returnTypeName = pxr::ArchGetDemangled(typeid(ReturnType).name());
525 Объявляет — const std::string traceback = GetPythonTraceback();
527 Объявляет — const std::string msg = pxr::TfStringPrintf( "Exception occurred from Python function %s.%s%s - " "expected return type <class '%s'> got <class '%s'> ...\n%s", GetPythonClassName(wrapper).c_str(), functionName, argContext.c_str(), returnTypeName.c_str(), actualType, traceback.c_str());
538 Вызывает PostRuntimeError(msg)
```

<a id="sym-351128"></a>

## internal::py::WrapperFactory::operator ()

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 552 · function

```
BaseType * internal::py::WrapperFactory::operator ()(CtorArgs...args) const
```

AST · строки 552–572

```
554 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
556 Если (!_cls)
558   Возвращает nullptr
561 Объявляет — auto wrapper = new WrapperType(std::forward<CtorArgs>(args)...);
563 Объявляет — pxr::TfPyLock pyLock;
565 Объявляет — py::object instance(_cls(reinterpret_cast<uintptr_t>(wrapper)));
567 Вызывает py::incref(instance.ptr())
569 Вызывает py::detail::initialize_wrapper(instance.ptr(), wrapper)
571 Возвращает wrapper
```

<a id="sym-351129"></a>

## internal::py::WrapperFactory::MakeFactory

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 575 · function

```
FactoryFnType internal::py::WrapperFactory::MakeFactory(PXR_BOOST_PYTHON_NAMESPACE::object cls)
```

Возвращает результат WrapperFactory с аргументами cls. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает WrapperFactory(cls)
```

<a id="sym-351130"></a>

## internal::py::WrapperFactory::WrapperFactory

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 583 · function

```
internal::py::WrapperFactory::WrapperFactory(PXR_BOOST_PYTHON_NAMESPACE::object cls)
```

AST · строки 583–586

```
584 Инициализирует — : _cls(cls)
585 Пустое тело функции.
```

<a id="sym-351131"></a>

## internal::py::CreatePythonPluginObject

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapperHelpers.h, строка 595 · function

```
PXR_BOOST_PYTHON_NAMESPACE::object internal::py::CreatePythonPluginObject(const RefPtrType & plugin)
```

AST · строки 595–657

```
597 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
599 Если (!plugin)
601   Возвращает py::object()
609 Объявляет — auto* wrapper = dynamic_cast<WrapperType*>(plugin.get());
617 Если (!wrapper)
619   Возвращает py::object(py::ptr(plugin.get()))
627 Объявляет — PyObject* owner = py::detail::wrapper_base_::get_owner(*wrapper);
636 Если (!owner)
638   Объявляет — const std::string msg = pxr::TfStringPrintf( "Python wrapper instance '%s' has no associated " "Python owner object. Falling back to direct C++ exposure.", pxr::ArchGetDemangled(typeid(*wrapper).name()).c_str());
643   Вызывает PostWarning(msg)
645   Возвращает py::object(py::ptr(plugin.get()))
648 Объявляет — py::object obj(py::handle<>(py::borrowed(owner)));
654 Записывает в obj.attr("_plugin_base_instance") значение plugin
656 Возвращает obj
```

<a id="sym-351132"></a>

## FUSDPregenPyModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenPy/Public/USDPregenPyModule.h, строка 11 · prototype

```
void FUSDPregenPyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350959)

<a id="sym-351133"></a>

## FUSDPregenPyModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenPy/Public/USDPregenPyModule.h, строка 12 · prototype

```
void FUSDPregenPyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350960)

<a id="sym-351134"></a>

## FUsdPregenProductEntry::FUsdPregenProductEntry

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenManifestAsset.cpp, строка 18 · function

```
FUsdPregenProductEntry::FUsdPregenProductEntry(const UE::UsdPregen::FProduct & InProduct)
```

AST · строки 18–25

```
19 Инициализирует — : UPackagePath(InProduct.UPackagePath) , UClass(InProduct.UClass) , UNodeId(InProduct.UNodeId) , UsdPrimType(InProduct.UsdPrimType) , UsdPrimPath(InProduct.UsdPrimPath)
24 Пустое тело функции.
```

<a id="sym-351135"></a>

## FUsdPregenProductEntry::ToWrapper

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenManifestAsset.cpp, строка 27 · function

```
UE::UsdPregen::FProduct FUsdPregenProductEntry::ToWrapper() const
```

AST · строки 27–36

```
29 Объявляет — UE::UsdPregen::FProduct Result;
30 Записывает в Result.UPackagePath значение UPackagePath
31 Записывает в Result.UClass значение UClass
32 Записывает в Result.UNodeId значение UNodeId
33 Записывает в Result.UsdPrimType значение UsdPrimType
34 Записывает в Result.UsdPrimPath значение UsdPrimPath
35 Возвращает Result
```

<a id="sym-351136"></a>

## UUsdPregenManifestAsset::IsValidManifest

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenManifestAsset.cpp, строка 38 · function

```
bool UUsdPregenManifestAsset::IsValidManifest() const
```

AST · строки 38–46

```
43 Возвращает !Uid.DefinitionUid.IsEmpty() && Products.Num() > 0 && Definitions.Num() > 0
```

<a id="sym-351137"></a>

## UUsdPregenManifestAsset::FromWrapper

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenManifestAsset.cpp, строка 48 · function

```
void UUsdPregenManifestAsset::FromWrapper(const UE::UsdPregen::FManifest & InManifest)
```

AST · строки 48–147

```
50 Записывает в Uid значение FUsdPregenTargetUidEntry{}
51 Вызывает Products.Reset()
52 Вызывает Dependencies.Reset()
53 Вызывает Definitions.Reset()
55 Если (!InManifest)
57   Завершает вызов без значения
60 Объявляет — const UE::UsdPregen::FTargetUid TargetUid = InManifest.GetTargetUid();
61 Если (TargetUid)
63   Записывает в Uid.DefinitionUid значение TargetUid.GetDefinitionUid()
64   Записывает в Uid.PermutationUid значение TargetUid.GetPermutationUid()
67 Объявляет — const TArray<UE::UsdPregen::FProduct> WrapperProducts = InManifest.GetProducts();
68 Вызывает Products.Reserve(WrapperProducts.Num())
70 Перебор — for (const UE::UsdPregen::FProduct& Product : WrapperProducts)
72   Вызывает Products.Add(FUsdPregenProductEntry{ Product })
75 Объявляет — const UE::UsdPregen::FTargetData TargetData = InManifest.GetTargetData();
76 Если (!TargetData)
78   Завершает вызов без значения
85 Объявляет — const TArray<UE::UsdPregen::FTargetDefinitionEntry> WrapperInfos = TargetData.GetDefinitionEntries();
87 Объявляет — TSet<FString> SeenDefinitions;
89 Перебор — for (const UE::UsdPregen::FTargetDefinitionEntry& Info : WrapperInfos)
91   Объявляет — const UE::UsdPregen::FExtAssetDefinition Defn = Info.GetDefinition();
92   Если (!Defn)
94     Переходит к следующей итерации — continue;
97   Объявляет — const FString DefnUid = Defn.GetUniqueId();
98   Если (SeenDefinitions.Contains(DefnUid))
100     Переходит к следующей итерации — continue;
102   Вызывает SeenDefinitions.Add(DefnUid)
104   Объявляет — const UE::UsdPregen::FExtAssetDefinitionSnapshot Snap = UE::UsdPregen::FExtAssetDefinitionSnapshot::From(Defn);
107   Объявляет — FUsdPregenDefinitionEntry WrappedDefn;
108   Записывает в WrappedDefn.UniqueId значение DefnUid
109   Записывает в WrappedDefn.Name значение Snap.Name
110   Записывает в WrappedDefn.Version значение Snap.Version
111   Записывает в WrappedDefn.IdentifierAuthored значение Snap.IdentifierAuthored
112   Записывает в WrappedDefn.IdentifierResolved значение Snap.IdentifierResolved
113   Записывает в WrappedDefn.bHasCustomUniqueId значение Snap.bHasCustomUniqueId
114   Записывает в WrappedDefn.Metadata значение Snap.Metadata
115   Записывает в WrappedDefn.ScenePath значение Info.GetScenePath().GetString()
117   Объявляет — const TArray<UE::UsdPregen::FPermutationOp> Ops = Info.GetPermutationOps();
118   Вызывает WrappedDefn.PermutationOps.Reserve(Ops.Num())
119   Перебор — for (const UE::UsdPregen::FPermutationOp& Op : Ops)
121     Объявляет — FUsdPregenSerializedOpEntry WrappedOp;
122     Записывает в WrappedOp.TypeName значение Op.TypeName
123     Вызывает WrappedOp.Args.Reserve(Op.Opargs.Num())
124     Перебор — for (const UE::UsdPregen::FPermutationOpArg& Arg : Op.Opargs)
126       Объявляет — FUsdPregenSerializedOpArgEntry WrappedArg;
127       Записывает в WrappedArg.Name значение Arg.Name
128       Записывает в WrappedArg.TypeName значение Arg.TypeName
129       Записывает в WrappedArg.Value значение Arg.Value
130       Вызывает WrappedOp.Args.Add(MoveTemp(WrappedArg))
132     Вызывает WrappedDefn.PermutationOps.Add(MoveTemp(WrappedOp))
135   Вызывает Definitions.Add(MoveTemp(WrappedDefn))
138 Объявляет — const TArray<UE::UsdPregen::FTargetUid> Deps = TargetData.GetDependencies();
139 Вызывает Dependencies.Reserve(Deps.Num())
140 Перебор — for (const UE::UsdPregen::FTargetUid& Dep : Deps)
142   Объявляет — FUsdPregenTargetUidEntry WrappedDep;
143   Записывает в WrappedDep.DefinitionUid значение Dep.GetDefinitionUid()
144   Записывает в WrappedDep.PermutationUid значение Dep.GetPermutationUid()
145   Вызывает Dependencies.Add(MoveTemp(WrappedDep))
```

<a id="sym-351138"></a>

## UUsdPregenManifestAsset::ToWrapper

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenManifestAsset.cpp, строка 149 · function

```
UE::UsdPregen::FManifest UUsdPregenManifestAsset::ToWrapper() const
```

AST · строки 149–226

```
151 Объявляет — UE::UsdPregen::FManifest Result;
153 Перебор — for (const FUsdPregenProductEntry& Product : Products)
155   Вызывает Result.AddProduct(Product.ToWrapper())
158 Если (Uid.DefinitionUid.IsEmpty())
163   Возвращает Result
166 Объявляет — const UE::UsdPregen::FTargetUid TargetUid = Uid.PermutationUid.IsEmpty() ? UE::UsdPregen::FTargetUid{ Uid.DefinitionUid } : UE::UsdPregen::FTargetUid{ Uid.DefinitionUid, Uid.PermutationUid };
172 Перебор — for (const FUsdPregenDefinitionEntry& Reflected : Definitions)
174   Объявляет — UE::UsdPregen::FExtAssetDefinitionSnapshot Snapshot;
175   Записывает в Snapshot.UniqueId значение Reflected.UniqueId
176   Записывает в Snapshot.Name значение Reflected.Name
177   Записывает в Snapshot.Version значение Reflected.Version
178   Записывает в Snapshot.IdentifierAuthored значение Reflected.IdentifierAuthored
179   Записывает в Snapshot.IdentifierResolved значение Reflected.IdentifierResolved
180   Записывает в Snapshot.bHasCustomUniqueId значение Reflected.bHasCustomUniqueId
181   Записывает в Snapshot.Metadata значение Reflected.Metadata
182   Вызывает Snapshot.RegisterIntoRegistry()
185 Объявляет — UE::UsdPregen::FTargetDataBuilder Builder{ TargetUid };
190 Перебор — for (const FUsdPregenDefinitionEntry& Reflected : Definitions)
192   Объявляет — TArray<UE::UsdPregen::FPermutationOp> Ops;
193   Вызывает Ops.Reserve(Reflected.PermutationOps.Num())
194   Перебор — for (const FUsdPregenSerializedOpEntry& WrappedOp : Reflected.PermutationOps)
196     Объявляет — UE::UsdPregen::FPermutationOp Op;
197     Записывает в Op.TypeName значение WrappedOp.TypeName
198     Вызывает Op.Opargs.Reserve(WrappedOp.Args.Num())
199     Перебор — for (const FUsdPregenSerializedOpArgEntry& WrappedArg : WrappedOp.Args)
201       Объявляет — UE::UsdPregen::FPermutationOpArg Arg;
202       Записывает в Arg.Name значение WrappedArg.Name
203       Записывает в Arg.TypeName значение WrappedArg.TypeName
204       Записывает в Arg.Value значение WrappedArg.Value
205       Вызывает Op.Opargs.Add(MoveTemp(Arg))
207     Вызывает Ops.Add(MoveTemp(Op))
210   Вызывает Builder.AddInfo(Reflected.UniqueId, UE::FSdfPath{*Reflected.ScenePath}, Ops)
215 Объявляет — TArray<UE::UsdPregen::FTargetUid> Deps;
216 Вызывает Deps.Reserve(Dependencies.Num())
217 Перебор — for (const FUsdPregenTargetUidEntry& Dep : Dependencies)
219   Вызывает Deps.Add(UE::UsdPregen::FTargetUid{ Dep.DefinitionUid, Dep.PermutationUid })
221 Вызывает Builder.SetDependencies(Deps)
223 Вызывает Result.SetTargetData(Builder.Build())
225 Возвращает Result
```

<a id="sym-351139"></a>

## FUSDPregenUObjectStorageModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStorageModule.cpp, строка 13 · function

```
void FUSDPregenUObjectStorageModule::StartupModule()
```

AST · строки 13–55

```
15 Объявляет — auto RegisterStoragePlugin = []() { const FString PluginName = TEXT("uobject_storage"); UE::UsdPregen::FStoragePluginRegistry Registry = UE::UsdPregen::FStoragePluginRegistry::GetInstance(); const bool bRegistered = Registry.RegisterFactory( PluginName, [](const FPregenStorageOptions& Options) -> TSharedRef<UE::UsdPregen::IStoragePlugin, ESPMode::ThreadSafe> { return MakeShared<UE::UsdPregen::FUsdPregenUObjectStoragePlugin, ESPMode::ThreadSafe>(Options); } ); ensureMsgf( bRegistered, TEXT("Failed to register USD Pregen storage plugin '%s'"), *PluginName ); };
40 Если (GEngine)
42   Вызывает RegisterStoragePlugin()
44 Иначе
46   Записывает в OnPostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda( [this, RegisterStoragePlugin]() { RegisterStoragePlugin(); FCoreDelegates::GetOnPostEngineInit().Remove(this->OnPostEngineInitHandle); this->OnPostEngineInitHandle.Reset(); })
```

<a id="sym-351140"></a>

## FUSDPregenUObjectStorageModule::StartupModule::__anonf35ad0db0102

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStorageModule.cpp, строка 16 · function

```
FUSDPregenUObjectStorageModule::StartupModule::__anonf35ad0db0102()
```

Лямбда AST · строки 16–34

```
15 Захват лямбды — []
17 Объявляет — const FString PluginName = TEXT("uobject_storage");
19 Объявляет — UE::UsdPregen::FStoragePluginRegistry Registry = UE::UsdPregen::FStoragePluginRegistry::GetInstance();
21 Объявляет — const bool bRegistered = Registry.RegisterFactory( PluginName, [](const FPregenStorageOptions& Options) -> TSharedRef<UE::UsdPregen::IStoragePlugin, ESPMode::ThreadSafe> { return MakeShared<UE::UsdPregen::FUsdPregenUObjectStoragePlugin, ESPMode::ThreadSafe>(Options); } );
29 Вызывает ensureMsgf( bRegistered, TEXT("Failed to register USD Pregen storage plugin '%s'"), *PluginName )
```

<a id="sym-351141"></a>

## FUSDPregenUObjectStorageModule::StartupModule::__anonf35ad0db0102::__anonf35ad0db0202

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStorageModule.cpp, строка 24 · function

```
TSharedRef<UE::UsdPregen::IStoragePlugin,ESPMode::ThreadSafe> FUSDPregenUObjectStorageModule::StartupModule::__anonf35ad0db0102::__anonf35ad0db0202(const FPregenStorageOptions& Options)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Возвращает MakeShared<UE::UsdPregen::FUsdPregenUObjectStoragePlugin, ESPMode::ThreadSafe>(Options)
```

<a id="sym-351142"></a>

## FUSDPregenUObjectStorageModule::StartupModule::__anonf35ad0db0302

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStorageModule.cpp, строка 48 · function

```
FUSDPregenUObjectStorageModule::StartupModule::__anonf35ad0db0302()
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — [this, RegisterStoragePlugin]
49 Вызывает RegisterStoragePlugin()
51 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(this->OnPostEngineInitHandle)
52 Вызывает this->OnPostEngineInitHandle.Reset()
```

<a id="sym-351143"></a>

## FUSDPregenUObjectStorageModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStorageModule.cpp, строка 57 · function

```
void FUSDPregenUObjectStorageModule::ShutdownModule()
```

AST · строки 57–64

```
59 Если (OnPostEngineInitHandle.IsValid())
61   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(OnPostEngineInitHandle)
62   Вызывает OnPostEngineInitHandle.Reset()
```

<a id="sym-351144"></a>

## UE::UsdPregen::__anon165864440111::SanitizePackageSegment

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 26 · function

```
FString UE::UsdPregen::__anon165864440111::SanitizePackageSegment(const FString & InSegment)
```

AST · строки 26–49

```
28 Объявляет — FString Result;
29 Вызывает Result.Reserve(InSegment.Len())
31 Перебор — for (TCHAR Char : InSegment)
33   Если (FChar::IsAlnum(Char) || Char == TEXT('_'))
35     Вызывает Result.AppendChar(Char)
37   Иначе
39     Вызывает Result.AppendChar(TEXT('_'))
43 Если (Result.IsEmpty())
45   Записывает в Result значение TEXT("Item")
48 Возвращает Result
```

<a id="sym-351145"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 52 · function

```
UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin()
```

AST · строки 52–55

```
53 Инициализирует — : FUsdPregenUObjectStoragePlugin(FPregenStorageOptions{})
54 Пустое тело функции.
```

<a id="sym-351146"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 57 · function

```
UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin(const FPregenStorageOptions & Options)
```

AST · строки 57–77

```
58 Инициализирует — : ContentBasePath(GetDefault<UUSDPregenSettings>()->ImportContentPath.Path)
60 Вызывает ContentBasePath.TrimStartAndEndInline()
61 Цикл с условием — while (ContentBasePath.EndsWith(TEXT("/")))
63   Вызывает ContentBasePath.LeftChopInline(1, EAllowShrinking::No)
68 Записывает в PackageSubPathTemplate значение Options.PackageSubPathTemplate
69 Если (PackageSubPathTemplate.IsEmpty())
71   Записывает в PackageSubPathTemplate значение GetDefault<UUSDPregenSettings>()->PackageSubPathTemplate
73 Если (PackageSubPathTemplate.IsEmpty())
75   Записывает в PackageSubPathTemplate значение IStoragePlugin::DefaultPackageSubPathTemplate()
```

<a id="sym-351147"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 79 · function

```
FManifestLoadResult UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestPayload(const FTargetUid & TargetUid)
```

AST · строки 79–113

```
81 Объявляет — FManifestLoadResult Result;
82 Записывает в Result.Status значение EManifestLoadStatus::Error
84 Если (!TargetUid)
86   Записывает в Result.Message значение TEXT("Invalid target uid.")
87   Возвращает Result
90 Объявляет — UUsdPregenManifestAsset* ManifestAsset = LoadManifestAsset(TargetUid);
91 Если (!ManifestAsset)
93   Записывает в Result.Status значение EManifestLoadStatus::DoesNotExist
94   Возвращает Result
97 Объявляет — FManifest Manifest = ManifestAsset->ToWrapper();
98 Если (!Manifest)
100   Записывает в Result.Message значение TEXT("Failed to convert manifest asset to wrapper manifest.")
101   Возвращает Result
104 Записывает в Result.Payload значение SerializeManifest(Manifest)
105 Если (Result.Payload.Encoding.IsEmpty() || Result.Payload.Data.IsEmpty())
107   Записывает в Result.Message значение TEXT("Failed to serialize manifest asset payload.")
108   Возвращает Result
111 Записывает в Result.Status значение EManifestLoadStatus::Loaded
112 Возвращает Result
```

<a id="sym-351148"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 115 · function

```
FManifestSaveResult UE::UsdPregen::FUsdPregenUObjectStoragePlugin::StoreManifestPayload(const FTargetUid & TargetUid,const FManifestPayload & Payload)
```

AST · строки 115–203

```
120 Объявляет — FManifestSaveResult Result;
121 Записывает в Result.Status значение EManifestSaveStatus::Error
123 Если (!TargetUid || Payload.Encoding.IsEmpty() || Payload.Data.IsEmpty())
125   Записывает в Result.Message значение TEXT("Invalid target uid and/or manifest payload.")
126   Возвращает Result
129 Если (Payload.Encoding != GetPayloadEncoding())
131   Записывает в Result.Message значение FString::Printf( TEXT("Unsupported manifest encoding (%s)"), *Payload.Encoding )
135   Возвращает Result
138 Объявляет — const FString PackageName = GetPathForManifest(TargetUid);
139 Если (PackageName.IsEmpty())
141   Записывает в Result.Message значение TEXT("Failed to resolve manifest storage path.")
142   Возвращает Result
145 Если (UUsdPregenManifestAsset* Existing = LoadManifestAsset(TargetUid))
147   Записывает в Result.Status значение EManifestSaveStatus::NotSaved
148   Записывает в Result.Message значение FString::Printf( TEXT("Found existing manifest UAsset for target '%s' at '%s' (looked up via '%s'); skipping store"), *TargetUid.GetString(), *Existing->GetPathName(), *MakeManifestObjectPath(TargetUid) )
154   Возвращает Result
157 Объявляет — FManifest Manifest = DeserializeManifestPayload(Payload);
158 Если (!Manifest)
160   Записывает в Result.Message значение TEXT("Failed to deserialize manifest payload.")
161   Возвращает Result
164 Объявляет — const FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
166 Объявляет — UPackage* Package = CreatePackage(*PackageName);
167 Если (!Package)
169   Записывает в Result.Message значение FString::Printf( TEXT("Failed to create package (%s)"), *PackageName )
173   Возвращает Result
176 Объявляет — UUsdPregenManifestAsset* ManifestAsset = NewObject<UUsdPregenManifestAsset>( Package, *AssetName, RF_Public | RF_Standalone );
182 Если (!ManifestAsset)
184   Записывает в Result.Message значение FString::Printf( TEXT("Failed to create manifest asset (%s)"), *AssetName )
188   Возвращает Result
191 Вызывает ManifestAsset->FromWrapper(Manifest)
192 Вызывает Package->MarkPackageDirty()
194 Ветка препроцессора — #if WITH_EDITOR
195   Вызывает FAssetRegistryModule::AssetCreated(ManifestAsset)
197   Записывает в Result.Status значение EManifestSaveStatus::Saved
198   Возвращает Result
199   Ветка препроцессора — #else
200     Записывает в Result.Message значение TEXT("Saving UObject-backed manifests requires editor support.")
201     Возвращает Result
```

<a id="sym-351149"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 205 · function

```
FManifestSaveResult UE::UsdPregen::FUsdPregenUObjectStoragePlugin::PersistManifestPayload(const FTargetUid & TargetUid)
```

AST · строки 205–278

```
207 Объявляет — FManifestSaveResult Result;
208 Записывает в Result.Status значение EManifestSaveStatus::NotSaved
210 Если (!TargetUid)
212   Записывает в Result.Message значение TEXT("Invalid target uid.")
213   Записывает в Result.Status значение EManifestSaveStatus::Error
214   Возвращает Result
217 Объявляет — const FString TargetUidStr = TargetUid.GetString();
219 Объявляет — const FString PackageName = GetPathForManifest(TargetUid);
220 Если (PackageName.IsEmpty())
222   Записывает в Result.Status значение EManifestSaveStatus::Error
223   Записывает в Result.Message значение FString::Printf( TEXT("GetPathForManifest returned empty for target '%s' (ContentBasePath='%s')"), *TargetUidStr, *ContentBasePath )
228   Возвращает Result
231 Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
232 Если (!Package)
234   Записывает в Result.Status значение EManifestSaveStatus::Error
235   Записывает в Result.Message значение FString::Printf( TEXT("FindPackage returned null for manifest package '%s' (target '%s'); StoreManifestPayload was expected to have created it earlier in this import"), *PackageName, *TargetUidStr )
240   Возвращает Result
242 Если (!Package->IsDirty())
244   Записывает в Result.Status значение EManifestSaveStatus::Error
245   Записывает в Result.Message значение FString::Printf( TEXT("Manifest package '%s' (target '%s') was not dirty; nothing to persist (was it saved by another path or never modified?)"), *PackageName, *TargetUidStr )
250   Возвращает Result
253 Объявляет — const FString Filename = FPackageName::LongPackageNameToFilename( PackageName, FPackageName::GetAssetPackageExtension() );
258 Объявляет — FSavePackageArgs Args;
259 Записывает в Args.TopLevelFlags значение RF_Public | RF_Standalone
260 Записывает в Args.SaveFlags значение SAVE_None
261 Записывает в Args.Error значение GError
263 Если (UPackage::SavePackage(Package, nullptr, *Filename, Args))
265   Записывает в Result.Status значение EManifestSaveStatus::Saved
267 Иначе
269   Записывает в Result.Status значение EManifestSaveStatus::Error
270   Записывает в Result.Message значение FString::Printf( TEXT("UPackage::SavePackage returned false for manifest package '%s' (target '%s', filename '%s')"), *PackageName, *TargetUidStr, *Filename )
277 Возвращает Result
```

<a id="sym-351150"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 280 · function

```
FManifestPayload UE::UsdPregen::FUsdPregenUObjectStoragePlugin::SerializeManifest(const FManifest & Manifest)
```

AST · строки 280–306

```
282 Объявляет — FManifestPayload Result;
284 Если (!Manifest)
286   Возвращает Result
289 Объявляет — UUsdPregenManifestAsset* TempAsset = NewObject<UUsdPregenManifestAsset>(GetTransientPackage());
290 Если (!TempAsset)
292   Возвращает Result
295 Вызывает TempAsset->FromWrapper(Manifest)
297 Записывает в Result.Encoding значение GetPayloadEncoding()
298 Объявляет — FObjectWriter Writer(TempAsset, Result.Data);
300 Если (Result.Data.IsEmpty())
302   Вызывает Result.Encoding.Reset()
305 Возвращает Result
```

<a id="sym-351151"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 308 · function

```
FManifest UE::UsdPregen::FUsdPregenUObjectStoragePlugin::DeserializeManifestPayload(const FManifestPayload & Payload)
```

AST · строки 308–323

```
310 Если (Payload.Encoding != GetPayloadEncoding() || Payload.Data.IsEmpty())
312   Возвращает FManifest{}
315 Объявляет — UUsdPregenManifestAsset* TempAsset = NewObject<UUsdPregenManifestAsset>(GetTransientPackage());
316 Если (!TempAsset)
318   Возвращает FManifest{}
321 Объявляет — FObjectReader Reader(TempAsset, Payload.Data);
322 Возвращает TempAsset->ToWrapper()
```

<a id="sym-351152"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 325 · function

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetNameForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType)
```

AST · строки 325–333

```
332 Возвращает {}
```

<a id="sym-351153"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 335 · function

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPackageSubPathForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType)
```

AST · строки 335–361

```
350 Если (!TargetUid || Definitions.IsEmpty())
352   Возвращает {}
355 Возвращает IStoragePlugin::ResolvePackageSubPathTemplate( PackageSubPathTemplate, TargetUid, Definitions, AssetType )
```

<a id="sym-351154"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 363 · function

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPathForManifest(const FTargetUid & TargetUid)
```

AST · строки 363–385

```
365 Если (!TargetUid || ContentBasePath.IsEmpty() || !FPackageName::IsValidLongPackageName(ContentBasePath))
369   Возвращает {}
374 Объявляет — const FExtAssetDefinition LeafDef = FAssetDefinitionRegistry::GetInstance().GetDefinition(TargetUid.GetDefinitionUid());
376 Если (!LeafDef)
378   Возвращает {}
380 Объявляет — const TArray<FExtAssetDefinition> Defs{LeafDef};
382 Объявляет — const FString SubPath = GetPackageSubPathForUAsset(TargetUid, Defs, FString{});
384 Возвращает ContentBasePath / SubPath / MakeManifestAssetName(TargetUid)
```

<a id="sym-351155"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPayloadEncoding

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 387 · function

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPayloadEncoding()
```

Возвращает результат TEXT с аргументами "application/x-ue-usdpregen-uobject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает TEXT("application/x-ue-usdpregen-uobject")
```

<a id="sym-351156"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestAssetName

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 392 · function

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestAssetName(const FTargetUid & TargetUid) const
```

AST · строки 392–404

```
394 Объявляет — FString Result = SanitizePackageSegment(TargetUid.GetDefinitionUid());
396 Если (TargetUid.HasPermutationUid())
398   Обновляет Result операцией += с TEXT("__")
399   Обновляет Result операцией += с SanitizePackageSegment(TargetUid.GetPermutationUid())
402 Обновляет Result операцией += с TEXT("_Manifest")
403 Возвращает Result
```

<a id="sym-351157"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestObjectPath

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 406 · function

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestObjectPath(const FTargetUid & TargetUid)
```

AST · строки 406–415

```
408 Объявляет — const FString PackageName = GetPathForManifest(TargetUid);
409 Если (PackageName.IsEmpty())
411   Возвращает {}
413 Объявляет — const FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
414 Возвращает PackageName + TEXT(".") + AssetName
```

<a id="sym-351158"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestAsset

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Private/USDPregenUObjectStoragePlugin.cpp, строка 417 · function

```
UUsdPregenManifestAsset * UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestAsset(const FTargetUid & TargetUid)
```

AST · строки 417–441

```
419 Если (!TargetUid)
421   Возвращает nullptr
424 Объявляет — const FString ObjectPath = MakeManifestObjectPath(TargetUid);
425 Если (ObjectPath.IsEmpty())
427   Возвращает nullptr
430 Объявляет — UUsdPregenManifestAsset* Asset = Cast<UUsdPregenManifestAsset>( StaticLoadObject( UUsdPregenManifestAsset::StaticClass(), nullptr, *ObjectPath, nullptr, LOAD_NoWarn ) );
440 Возвращает Asset
```

<a id="sym-351159"></a>

## FUsdPregenProductEntry::FUsdPregenProductEntry

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenManifestAsset.h, строка 42 · prototype

```
FUsdPregenProductEntry::FUsdPregenProductEntry()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351160"></a>

## FUsdPregenProductEntry::FUsdPregenProductEntry

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenManifestAsset.h, строка 44 · prototype

```
FUsdPregenProductEntry::FUsdPregenProductEntry(const UE::UsdPregen::FProduct & InProduct)
```

[Разбор связанной реализации](symbols-0352.md#sym-351134)

<a id="sym-351161"></a>

## FUsdPregenProductEntry::ToWrapper

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenManifestAsset.h, строка 46 · prototype

```
UE::UsdPregen::FProduct FUsdPregenProductEntry::ToWrapper() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351135)

<a id="sym-351162"></a>

## UUsdPregenManifestAsset::IsValidManifest

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenManifestAsset.h, строка 188 · prototype

```
bool UUsdPregenManifestAsset::IsValidManifest() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351136)

<a id="sym-351163"></a>

## UUsdPregenManifestAsset::FromWrapper

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenManifestAsset.h, строка 190 · prototype

```
void UUsdPregenManifestAsset::FromWrapper(const UE::UsdPregen::FManifest & InManifest)
```

[Разбор связанной реализации](symbols-0352.md#sym-351137)

<a id="sym-351164"></a>

## UUsdPregenManifestAsset::ToWrapper

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenManifestAsset.h, строка 192 · prototype

```
UE::UsdPregen::FManifest UUsdPregenManifestAsset::ToWrapper() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351138)

<a id="sym-351165"></a>

## FUSDPregenUObjectStorageModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStorageModule.h, строка 11 · prototype

```
void FUSDPregenUObjectStorageModule::StartupModule()
```

[Разбор связанной реализации](symbols-0352.md#sym-351139)

<a id="sym-351166"></a>

## FUSDPregenUObjectStorageModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStorageModule.h, строка 12 · prototype

```
void FUSDPregenUObjectStorageModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0352.md#sym-351143)

<a id="sym-351167"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 29 · prototype

```
UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin()
```

[Разбор связанной реализации](symbols-0352.md#sym-351145)

<a id="sym-351168"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 31 · prototype

```
UE::UsdPregen::FUsdPregenUObjectStoragePlugin::FUsdPregenUObjectStoragePlugin(const FPregenStorageOptions & Options)
```

[Разбор связанной реализации](symbols-0352.md#sym-351146)

<a id="sym-351169"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 33 · prototype

```
FManifestLoadResult UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestPayload(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351147)

<a id="sym-351170"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 35 · prototype

```
FManifestSaveResult UE::UsdPregen::FUsdPregenUObjectStoragePlugin::StoreManifestPayload(const FTargetUid & TargetUid,const FManifestPayload & Payload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351148)

<a id="sym-351171"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 40 · prototype

```
FManifestSaveResult UE::UsdPregen::FUsdPregenUObjectStoragePlugin::PersistManifestPayload(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351149)

<a id="sym-351172"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 42 · prototype

```
FManifestPayload UE::UsdPregen::FUsdPregenUObjectStoragePlugin::SerializeManifest(const FManifest & Manifest)
```

[Разбор связанной реализации](symbols-0352.md#sym-351150)

<a id="sym-351173"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 44 · prototype

```
FManifest UE::UsdPregen::FUsdPregenUObjectStoragePlugin::DeserializeManifestPayload(const FManifestPayload & Payload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351151)

<a id="sym-351174"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 46 · prototype

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetNameForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType)
```

[Разбор связанной реализации](symbols-0352.md#sym-351152)

<a id="sym-351175"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 52 · prototype

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPackageSubPathForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType)
```

[Разбор связанной реализации](symbols-0352.md#sym-351153)

<a id="sym-351176"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 58 · prototype

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPathForManifest(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351154)

<a id="sym-351177"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPayloadEncoding

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 61 · prototype

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::GetPayloadEncoding()
```

[Разбор связанной реализации](symbols-0352.md#sym-351155)

<a id="sym-351178"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestAssetName

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 63 · prototype

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestAssetName(const FTargetUid & TargetUid) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351156)

<a id="sym-351179"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestObjectPath

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 64 · prototype

```
FString UE::UsdPregen::FUsdPregenUObjectStoragePlugin::MakeManifestObjectPath(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351157)

<a id="sym-351180"></a>

## UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestAsset

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/Public/USDPregenUObjectStoragePlugin.h, строка 66 · prototype

```
UUsdPregenManifestAsset * UE::UsdPregen::FUsdPregenUObjectStoragePlugin::LoadManifestAsset(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351158)

<a id="sym-351181"></a>

## UE::USDPregenWrapper::Private::CreateSceneTrackerImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/USDPregenWrapper.cpp, строка 37 · function

```
UE::UsdPregen::FSceneTracker UE::USDPregenWrapper::Private::CreateSceneTrackerImpl(const UE::FUsdStage & Stage,const FPregenDiscoveryOptions & Options)
```

AST · строки 37–77

```
39 Ветка препроцессора — #if USE_USD_SDK
40   Объявляет — SceneTrackerRefPtr NativeSceneTracker = [&]() -> SceneTrackerRefPtr { FScopedUsdAllocs UsdAllocs; pxr::TfTokenVector Purposes; Purposes.reserve(Options.Purposes.Num()); for (const FString& Purpose : Options.Purposes) { Purposes.emplace_back(TCHAR_TO_UTF8(*Purpose)); } pxr::TfTokenVector ExcludeVariantSets; ExcludeVariantSets.reserve(Options.ExcludeVariantSets.Num()); for (const FString& Entry : Options.ExcludeVariantSets) { ExcludeVariantSets.emplace_back(TCHAR_TO_UTF8(*Entry)); } DiscoveryOptions DiscoveryOptions{ static_cast<DiscoveryMode>(Options.DiscoveryMode), TCHAR_TO_UTF8(*Options.DiscoveryPluginName), TCHAR_TO_UTF8(*Options.DefinitionPrefix), UE::FSdfPath{ *Options.InitialPath }, Purposes, ExcludeVariantSets, static_cast<IdentifierFallbackMode>(Options.AssetIdentifierFallback), static_cast<VersionFallbackMode>(Options.AssetVersionFallback) }; return SceneTracker::Create(Stage, DiscoveryOptions); }();
72   Объявляет — FScopedUnrealAllocs UnrealAllocs;
73   Возвращает UE::UsdPregen::FSceneTracker(NativeSceneTracker)
74   Ветка препроцессора — #else
75     Возвращает UE::UsdPregen::FSceneTracker()
```

<a id="sym-351182"></a>

## UE::USDPregenWrapper::Private::CreateSceneTrackerImpl::__anone6832b350102

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/USDPregenWrapper.cpp, строка 41 · function

```
SceneTrackerRefPtr UE::USDPregenWrapper::Private::CreateSceneTrackerImpl::__anone6832b350102()
```

Лямбда AST · строки 41–70

```
40 Захват лямбды — [&]
42 Объявляет — FScopedUsdAllocs UsdAllocs;
44 Объявляет — pxr::TfTokenVector Purposes;
45 Вызывает Purposes.reserve(Options.Purposes.Num())
46 Перебор — for (const FString& Purpose : Options.Purposes)
48   Вызывает Purposes.emplace_back(TCHAR_TO_UTF8(*Purpose))
51 Объявляет — pxr::TfTokenVector ExcludeVariantSets;
52 Вызывает ExcludeVariantSets.reserve(Options.ExcludeVariantSets.Num())
53 Перебор — for (const FString& Entry : Options.ExcludeVariantSets)
55   Вызывает ExcludeVariantSets.emplace_back(TCHAR_TO_UTF8(*Entry))
58 Объявляет — DiscoveryOptions DiscoveryOptions{ static_cast<DiscoveryMode>(Options.DiscoveryMode), TCHAR_TO_UTF8(*Options.DiscoveryPluginName), TCHAR_TO_UTF8(*Options.DefinitionPrefix), UE::FSdfPath{ *Options.InitialPath }, Purposes, ExcludeVariantSets, static_cast<IdentifierFallbackMode>(Options.AssetIdentifierFallback), static_cast<VersionFallbackMode>(Options.AssetVersionFallback) };
69 Возвращает SceneTracker::Create(Stage, DiscoveryOptions)
```

<a id="sym-351183"></a>

## USDPregenWrapper::CreateSceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/USDPregenWrapper.cpp, строка 80 · function

```
UE::UsdPregen::FSceneTracker USDPregenWrapper::CreateSceneTracker(const UE::FUsdStage & Stage)
```

AST · строки 80–85

```
83 Объявляет — const FPregenDiscoveryOptions Options;
84 Возвращает UE::USDPregenWrapper::Private::CreateSceneTrackerImpl(Stage, Options)
```

<a id="sym-351184"></a>

## USDPregenWrapper::CreateSceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/USDPregenWrapper.cpp, строка 87 · function

```
UE::UsdPregen::FSceneTracker USDPregenWrapper::CreateSceneTracker(const UE::FUsdStage & Stage,const FPregenDiscoveryOptions & Options)
```

Возвращает результат UE::USDPregenWrapper::Private::CreateSceneTrackerImpl с аргументами Stage, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–92

```
91 Возвращает UE::USDPregenWrapper::Private::CreateSceneTrackerImpl(Stage, Options)
```

<a id="sym-351185"></a>

## FUSDPregenWrapperModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/USDPregenWrapperModule.cpp, строка 9 · function

```
void FUSDPregenWrapperModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-351186"></a>

## FUSDPregenWrapperModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/USDPregenWrapperModule.cpp, строка 13 · function

```
void FUSDPregenWrapperModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-351187"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::FAssetDefinitionRegistry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/AssetDefinitionRegistry.cpp, строка 18 · function

```
UE::UsdPregen::FAssetDefinitionRegistry::FAssetDefinitionRegistry(PREGEN_NS::AssetDefinitionRegistry * InRegistry)
```

AST · строки 18–21

```
19 Инициализирует — : PregenRegistry(InRegistry)
20 Пустое тело функции.
```

<a id="sym-351188"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::operator const PREGEN_NS::AssetDefinitionRegistry*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/AssetDefinitionRegistry.cpp, строка 23 · function

```
UE::UsdPregen::FAssetDefinitionRegistry::operator const PREGEN_NS::AssetDefinitionRegistry*() const
```

Границы Ctags · строки 23–26

```
25 Возвращает PregenRegistry
```

<a id="sym-351189"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/AssetDefinitionRegistry.cpp, строка 30 · function

```
FAssetDefinitionRegistry UE::UsdPregen::FAssetDefinitionRegistry::GetInstance()
```

AST · строки 30–38

```
32 Ветка препроцессора — #if USE_USD_SDK
33   Объявляет — FScopedUsdAllocs UsdAllocs;
34   Возвращает FAssetDefinitionRegistry{ &PREGEN_NS::AssetDefinitionRegistry::GetInstance() }
35   Ветка препроцессора — #else
36     Возвращает FAssetDefinitionRegistry{}
```

<a id="sym-351190"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/AssetDefinitionRegistry.cpp, строка 40 · function

```
FExtAssetDefinition UE::UsdPregen::FAssetDefinitionRegistry::GetDefinition(const FString & UniqueId) const
```

AST · строки 40–56

```
42 Ветка препроцессора — #if USE_USD_SDK
43   Если (PregenRegistry)
45     Объявляет — FScopedUsdAllocs UsdAllocs;
47     Если (const PREGEN_NS::ExtAssetDefinition* Definition = PregenRegistry->GetDefinition(TCHAR_TO_UTF8(*UniqueId)))
50       Возвращает FExtAssetDefinition{ Definition }
55 Возвращает FExtAssetDefinition{}
```

<a id="sym-351191"></a>

## UE::UsdPregen::FExtAssetDefinition::FExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 28 · function

```
UE::UsdPregen::FExtAssetDefinition::FExtAssetDefinition(const PREGEN_NS::ExtAssetDefinition * InDefinition)
```

AST · строки 28–31

```
29 Инициализирует — : PregenDefinition(InDefinition)
30 Пустое тело функции.
```

<a id="sym-351192"></a>

## UE::UsdPregen::FExtAssetDefinition::operator const PREGEN_NS::ExtAssetDefinition*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 33 · function

```
UE::UsdPregen::FExtAssetDefinition::operator const PREGEN_NS::ExtAssetDefinition*() const
```

Границы Ctags · строки 33–36

```
35 Возвращает PregenDefinition
```

<a id="sym-351193"></a>

## UE::UsdPregen::FExtAssetDefinition::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 39 · function

```
bool UE::UsdPregen::FExtAssetDefinition::operator ==(const FExtAssetDefinition & Other) const
```

AST · строки 39–51

```
41 Ветка препроцессора — #if USE_USD_SDK
42   Если (PregenDefinition == nullptr || Other.PregenDefinition == nullptr)
44     Возвращает PregenDefinition == Other.PregenDefinition
47   Возвращает *PregenDefinition == *Other.PregenDefinition
48   Ветка препроцессора — #else
49     Возвращает false
```

<a id="sym-351194"></a>

## UE::UsdPregen::FExtAssetDefinition::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 53 · function

```
bool UE::UsdPregen::FExtAssetDefinition::operator !=(const FExtAssetDefinition & Other) const
```

AST · строки 53–56

```
55 Возвращает !(*this == Other)
```

<a id="sym-351195"></a>

## UE::UsdPregen::FExtAssetDefinition::operator <

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 58 · function

```
bool UE::UsdPregen::FExtAssetDefinition::operator <(const FExtAssetDefinition & Other) const
```

AST · строки 58–70

```
60 Ветка препроцессора — #if USE_USD_SDK
61   Если (PregenDefinition == nullptr || Other.PregenDefinition == nullptr)
63     Возвращает PregenDefinition < Other.PregenDefinition
66   Возвращает *PregenDefinition < *Other.PregenDefinition
67   Ветка препроцессора — #else
68     Возвращает false
```

<a id="sym-351196"></a>

## UE::UsdPregen::FExtAssetDefinition::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 72 · function

```
UE::UsdPregen::FExtAssetDefinition::operator bool() const
```

Границы Ctags · строки 72–79

```
74 Ветка препроцессора — #if USE_USD_SDK
75   Возвращает PregenDefinition && static_cast<bool>(*PregenDefinition)
76   Ветка препроцессора — #else
77     Возвращает false
```

<a id="sym-351197"></a>

## UE::UsdPregen::FExtAssetDefinition::GetName

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 81 · function

```
FString UE::UsdPregen::FExtAssetDefinition::GetName() const
```

AST · строки 81–91

```
83 Ветка препроцессора — #if USE_USD_SDK
84   Если (PregenDefinition)
86     Возвращает UTF8_TO_TCHAR(PregenDefinition->GetName().c_str())
90 Возвращает FString()
```

<a id="sym-351198"></a>

## UE::UsdPregen::FExtAssetDefinition::GetVersion

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 93 · function

```
FString UE::UsdPregen::FExtAssetDefinition::GetVersion() const
```

AST · строки 93–103

```
95 Ветка препроцессора — #if USE_USD_SDK
96   Если (PregenDefinition)
98     Возвращает UTF8_TO_TCHAR(PregenDefinition->GetVersion().c_str())
102 Возвращает FString()
```

<a id="sym-351199"></a>

## UE::UsdPregen::FExtAssetDefinition::GetIdentifier

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 105 · function

```
FSdfAssetPath UE::UsdPregen::FExtAssetDefinition::GetIdentifier() const
```

AST · строки 105–119

```
107 Ветка препроцессора — #if USE_USD_SDK
108   Если (PregenDefinition)
110     Объявляет — const auto& Identifier = PregenDefinition->GetIdentifier();
111     Возвращает FSdfAssetPath{ UTF8_TO_TCHAR(Identifier.GetAuthoredPath().c_str()), UTF8_TO_TCHAR(Identifier.GetResolvedPath().c_str()) }
118 Возвращает FSdfAssetPath()
```

<a id="sym-351200"></a>

## UE::UsdPregen::FExtAssetDefinition::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 121 · function

```
FString UE::UsdPregen::FExtAssetDefinition::GetUniqueId() const
```

AST · строки 121–131

```
123 Ветка препроцессора — #if USE_USD_SDK
124   Если (PregenDefinition)
126     Возвращает UTF8_TO_TCHAR(PregenDefinition->GetUniqueId().c_str())
130 Возвращает FString()
```

<a id="sym-351201"></a>

## UE::UsdPregen::FExtAssetDefinition::GetMetadata

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 133 · function

```
bool UE::UsdPregen::FExtAssetDefinition::GetMetadata(UE::FVtValue & OutMetadata) const
```

AST · строки 133–147

```
135 Ветка препроцессора — #if USE_USD_SDK
136   Если (PregenDefinition)
138     Если (const std::optional<pxr::VtDictionary>& Metadata = PregenDefinition->GetMetadata())
140       Записывает в OutMetadata значение UE::FVtValue{ pxr::VtValue{ *Metadata } }
141       Возвращает true
146 Возвращает false
```

<a id="sym-351202"></a>

## UE::UsdPregen::FExtAssetDefinition::HasMetadata

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 149 · function

```
bool UE::UsdPregen::FExtAssetDefinition::HasMetadata() const
```

AST · строки 149–159

```
151 Ветка препроцессора — #if USE_USD_SDK
152   Если (PregenDefinition)
154     Возвращает PregenDefinition->HasMetadata()
158 Возвращает false
```

<a id="sym-351203"></a>

## UE::UsdPregen::FExtAssetDefinition::HasCustomUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 161 · function

```
bool UE::UsdPregen::FExtAssetDefinition::HasCustomUniqueId() const
```

AST · строки 161–171

```
163 Ветка препроцессора — #if USE_USD_SDK
164   Если (PregenDefinition)
166     Возвращает PregenDefinition->HasCustomUniqueId()
170 Возвращает false
```

<a id="sym-351204"></a>

## UE::UsdPregen::FExtAssetDefinition::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 173 · function

```
bool UE::UsdPregen::FExtAssetDefinition::IsValid(FString * OutReason) const
```

AST · строки 173–203

```
175 Ветка препроцессора — #if USE_USD_SDK
176   Если (PregenDefinition)
178     Объявляет — FScopedUsdAllocs UsdAllocs;
180     Объявляет — std::string Reason;
181     Объявляет — const bool bValid = PregenDefinition->IsValid(OutReason ? &Reason : nullptr);
183     Если (OutReason)
185       Записывает в *OutReason значение UTF8_TO_TCHAR(Reason.c_str())
188     Возвращает bValid
191   Если (OutReason)
193     Вызывает OutReason->Reset()
195   Возвращает false
196   Ветка препроцессора — #else
197     Если (OutReason)
199       Вызывает OutReason->Reset()
201     Возвращает false
```

<a id="sym-351205"></a>

## UE::UsdPregen::FExtAssetDefinitionSnapshot::From

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 206 · function

```
FExtAssetDefinitionSnapshot UE::UsdPregen::FExtAssetDefinitionSnapshot::From(const FExtAssetDefinition & Defn)
```

AST · строки 206–238

```
208 Объявляет — FExtAssetDefinitionSnapshot Snapshot;
210 Ветка препроцессора — #if USE_USD_SDK
211   Объявляет — const PREGEN_NS::ExtAssetDefinition* PregenDefn = Defn;
212   Если (!PregenDefn)
214     Возвращает Snapshot
217   Объявляет — FScopedUsdAllocs UsdAllocs;
219   Записывает в Snapshot.UniqueId значение UTF8_TO_TCHAR(PregenDefn->GetUniqueId().c_str())
220   Записывает в Snapshot.Name значение UTF8_TO_TCHAR(PregenDefn->GetName().c_str())
221   Записывает в Snapshot.Version значение UTF8_TO_TCHAR(PregenDefn->GetVersion().c_str())
223   Объявляет — const pxr::SdfAssetPath& Identifier = PregenDefn->GetIdentifier();
224   Записывает в Snapshot.IdentifierAuthored значение UTF8_TO_TCHAR(Identifier.GetAuthoredPath().c_str())
225   Записывает в Snapshot.IdentifierResolved значение UTF8_TO_TCHAR(Identifier.GetResolvedPath().c_str())
227   Записывает в Snapshot.bHasCustomUniqueId значение PregenDefn->HasCustomUniqueId()
229   Если (const std::optional<pxr::VtDictionary>& Metadata = PregenDefn->GetMetadata())
231     Объявляет — const std::string Blob = PREGEN_NS::internal::util::MetadataToUsdaBlob(*Metadata);
233     Записывает в Snapshot.Metadata значение UTF8_TO_TCHAR(Blob.c_str())
237 Возвращает Snapshot
```

<a id="sym-351206"></a>

## UE::UsdPregen::FExtAssetDefinitionSnapshot::RegisterIntoRegistry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ExtAssetDefinition.cpp, строка 240 · function

```
bool UE::UsdPregen::FExtAssetDefinitionSnapshot::RegisterIntoRegistry() const
```

AST · строки 240–301

```
242 Ветка препроцессора — #if USE_USD_SDK
243   Если (UniqueId.IsEmpty())
245     Возвращает false
248   Объявляет — FScopedUsdAllocs UsdAllocs;
250   Объявляет — const std::string NativeUniqueId = TCHAR_TO_UTF8(*UniqueId);
251   Объявляет — const std::string NativeName = TCHAR_TO_UTF8(*Name);
252   Объявляет — const std::string NativeVersion = TCHAR_TO_UTF8(*Version);
253   Объявляет — const std::string NativeAuthored = TCHAR_TO_UTF8(*IdentifierAuthored);
254   Объявляет — const std::string NativeResolved = TCHAR_TO_UTF8(*IdentifierResolved);
255   Объявляет — const std::string NativeMetadataBlob = TCHAR_TO_UTF8(*Metadata);
257   Объявляет — const pxr::SdfAssetPath Identifier{NativeAuthored, NativeResolved};
265   Объявляет — const std::optional<pxr::VtDictionary> DecodedMetadata = PREGEN_NS::internal::util::UsdaBlobToMetadata(NativeMetadataBlob);
268   Объявляет — std::optional<PREGEN_NS::ExtAssetDefinition> Defn;
269   Если (bHasCustomUniqueId)
271     Если (DecodedMetadata)
273       Вызывает Defn.emplace(NativeName, NativeVersion, Identifier, NativeUniqueId, *DecodedMetadata)
276     Иначе
278       Вызывает Defn.emplace(NativeName, NativeVersion, Identifier, NativeUniqueId)
281   Иначе
283     Если (DecodedMetadata)
285       Вызывает Defn.emplace(NativeName, NativeVersion, Identifier, *DecodedMetadata)
287     Иначе
289       Вызывает Defn.emplace(NativeName, NativeVersion, Identifier)
295   Объявляет — PREGEN_NS::AssetDefinitionRegistry& Registry = PREGEN_NS::AssetDefinitionRegistry::GetInstance();
297   Возвращает Registry.AddDefinition(*Defn) != nullptr
298   Ветка препроцессора — #else
299     Возвращает false
```

<a id="sym-351207"></a>

## UE::UsdPregen::IStoragePlugin::~IStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/IStoragePlugin.cpp, строка 22 · prototype

```
UE::UsdPregen::IStoragePlugin::~IStoragePlugin()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351208"></a>

## UE::UsdPregen::IStoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/IStoragePlugin.cpp, строка 24 · function

```
FManifestSaveResult UE::UsdPregen::IStoragePlugin::PersistManifestPayload(const FTargetUid & TargetUid)
```

AST · строки 24–27

```
26 Возвращает {}
```

<a id="sym-351209"></a>

## UE::UsdPregen::IStoragePlugin::DefaultPackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/IStoragePlugin.cpp, строка 30 · function

```
const FString & UE::UsdPregen::IStoragePlugin::DefaultPackageSubPathTemplate()
```

Границы Ctags · строки 30–43

```
32 Ветка препроцессора — #if USE_USD_SDK
33   Объявляет — static const FString sTemplate = [&]() { FScopedUsdAllocs UsdAllocs; return FString{ UTF8_TO_TCHAR(PREGEN_NS::StoragePlugin::DefaultPackageSubPathTemplate().c_str()) }; }();
38   Возвращает sTemplate
39   Ветка препроцессора — #else
40     Объявляет — static const FString sTemplate;
41     Возвращает sTemplate
```

<a id="sym-351210"></a>

## UE::UsdPregen::IStoragePlugin::DefaultPackageSubPathTemplate::__anonfc646a440102

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/IStoragePlugin.cpp, строка 34 · function

```
UE::UsdPregen::IStoragePlugin::DefaultPackageSubPathTemplate::__anonfc646a440102()
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — [&]
35 Объявляет — FScopedUsdAllocs UsdAllocs;
36 Возвращает FString{ UTF8_TO_TCHAR(PREGEN_NS::StoragePlugin::DefaultPackageSubPathTemplate().c_str()) }
```

<a id="sym-351211"></a>

## UE::UsdPregen::IStoragePlugin::EmptyValueSentinel

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/IStoragePlugin.cpp, строка 46 · function

```
const FString & UE::UsdPregen::IStoragePlugin::EmptyValueSentinel()
```

Границы Ctags · строки 46–59

```
48 Ветка препроцессора — #if USE_USD_SDK
49   Объявляет — static const FString sSentinel = [&]() { FScopedUsdAllocs UsdAllocs; return FString{ UTF8_TO_TCHAR(PREGEN_NS::StoragePlugin::EmptyValueSentinel().c_str()) }; }();
54   Возвращает sSentinel
55   Ветка препроцессора — #else
56     Объявляет — static const FString sSentinel{ TEXT("_") };
57     Возвращает sSentinel
```

<a id="sym-351212"></a>

## UE::UsdPregen::IStoragePlugin::EmptyValueSentinel::__anonfc646a440202

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/IStoragePlugin.cpp, строка 50 · function

```
UE::UsdPregen::IStoragePlugin::EmptyValueSentinel::__anonfc646a440202()
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [&]
51 Объявляет — FScopedUsdAllocs UsdAllocs;
52 Возвращает FString{ UTF8_TO_TCHAR(PREGEN_NS::StoragePlugin::EmptyValueSentinel().c_str()) }
```

<a id="sym-351213"></a>

## UE::UsdPregen::IStoragePlugin::ResolvePackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/IStoragePlugin.cpp, строка 62 · function

```
FString UE::UsdPregen::IStoragePlugin::ResolvePackageSubPathTemplate(const FString & Template,const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType,const TMap<FString,FString> & ExtraSubstitutions)
```

AST · строки 62–108

```
70 Ветка препроцессора — #if USE_USD_SDK
71   Объявляет — FScopedUsdAllocs UsdAllocs;
78   Объявляет — std::vector<const PREGEN_NS::ExtAssetDefinition*> NativeDefinitions;
79   Вызывает NativeDefinitions.reserve(Definitions.Num())
80   Перебор — for (const FExtAssetDefinition& Definition : Definitions)
82     Если (const PREGEN_NS::ExtAssetDefinition* NativeDefinition = Definition)
84       Вызывает NativeDefinitions.push_back(NativeDefinition)
88   Объявляет — std::unordered_map<std::string, std::string> NativeExtra;
89   Вызывает NativeExtra.reserve(static_cast<std::size_t>(ExtraSubstitutions.Num()))
90   Перебор — for (const TPair<FString, FString>& Pair : ExtraSubstitutions)
92     Вызывает NativeExtra.emplace(TCHAR_TO_UTF8(*Pair.Key), TCHAR_TO_UTF8(*Pair.Value))
95   Объявляет — const std::string NativeResult = PREGEN_NS::StoragePlugin::ResolvePackageSubPathTemplate( TCHAR_TO_UTF8(*Template), TargetUid, NativeDefinitions, TCHAR_TO_UTF8(*AssetType), NativeExtra );
103   Объявляет — FScopedUnrealAllocs UnrealAllocs;
104   Возвращает FString{ UTF8_TO_TCHAR(NativeResult.c_str()) }
105   Ветка препроцессора — #else
106     Возвращает FString{}
```

<a id="sym-351214"></a>

## UE::UsdPregen::Internal::FJsonStoragePluginImpl::FJsonStoragePluginImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 28 · prototype

```
UE::UsdPregen::Internal::FJsonStoragePluginImpl::FJsonStoragePluginImpl()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351215"></a>

## UE::UsdPregen::Internal::FJsonStoragePluginImpl::FJsonStoragePluginImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 30 · function

```
UE::UsdPregen::Internal::FJsonStoragePluginImpl::FJsonStoragePluginImpl(const PtrType & InPtr)
```

AST · строки 30–33

```
31 Инициализирует — : PregenPtr(InPtr)
32 Пустое тело функции.
```

<a id="sym-351216"></a>

## UE::UsdPregen::Internal::FJsonStoragePluginImpl::FJsonStoragePluginImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 35 · function

```
UE::UsdPregen::Internal::FJsonStoragePluginImpl::FJsonStoragePluginImpl(PtrType && InPtr)
```

AST · строки 35–38

```
36 Инициализирует — : PregenPtr(MoveTemp(InPtr))
37 Пустое тело функции.
```

<a id="sym-351217"></a>

## UE::UsdPregen::Internal::FJsonStoragePluginImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 40 · function

```
PtrType & UE::UsdPregen::Internal::FJsonStoragePluginImpl::GetInner()
```

Возвращает результат PregenPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–43

```
42 Возвращает PregenPtr.Get()
```

<a id="sym-351218"></a>

## UE::UsdPregen::Internal::FJsonStoragePluginImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 45 · function

```
const PtrType & UE::UsdPregen::Internal::FJsonStoragePluginImpl::GetInner() const
```

Возвращает результат PregenPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–48

```
47 Возвращает PregenPtr.Get()
```

<a id="sym-351219"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 56 · function

```
UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase()
```

AST · строки 56–60

```
58 Объявляет — FScopedUnrealAllocs UnrealAllocs;
59 Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>()
```

<a id="sym-351220"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 63 · function

```
UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(const FPregenStorageOptions & Options)
```

AST · строки 63–81

```
65 Ветка препроцессора — #if USE_USD_SDK
66   Объявляет — PtrType NativePlugin;
68   Объявляет — FScopedUsdAllocs UsdAllocs;
69   Объявляет — PREGEN_NS::StorageOptions NativeOptions;
70   Записывает в NativeOptions.manifestDir значение TCHAR_TO_UTF8(*Options.ManifestDir)
71   Записывает в NativeOptions.packageSubPathTemplate значение TCHAR_TO_UTF8(*Options.PackageSubPathTemplate)
72   Записывает в NativePlugin значение PtrType{ new PREGEN_NS::JsonStoragePlugin{ NativeOptions } }
75   Объявляет — FScopedUnrealAllocs UnrealAllocs;
76   Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>(MoveTemp(NativePlugin))
77   Ветка препроцессора — #else
78     Объявляет — FScopedUnrealAllocs UnrealAllocs;
79     Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>()
```

<a id="sym-351221"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 84 · function

```
UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(const FJsonStoragePlugin & Other)
```

AST · строки 84–88

```
86 Объявляет — FScopedUnrealAllocs UnrealAllocs;
87 Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>(Other.Impl->GetInner())
```

<a id="sym-351222"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 91 · function

```
UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(FJsonStoragePlugin && Other)
```

AST · строки 91–95

```
93 Объявляет — FScopedUnrealAllocs UnrealAllocs;
94 Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
```

<a id="sym-351223"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 98 · function

```
FJsonStoragePluginBase<PtrType> & UE::UsdPregen::FJsonStoragePluginBase::operator =(const FJsonStoragePlugin & Other)
```

Границы Ctags · строки 98–103

```
100 Объявляет — FScopedUnrealAllocs UnrealAllocs;
101 Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>(Other.Impl->GetInner())
102 Возвращает *this
```

<a id="sym-351224"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 106 · function

```
FJsonStoragePluginBase<PtrType> & UE::UsdPregen::FJsonStoragePluginBase::operator =(FJsonStoragePlugin && Other)
```

Границы Ctags · строки 106–111

```
108 Объявляет — FScopedUnrealAllocs UnrealAllocs;
109 Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
110 Возвращает *this
```

<a id="sym-351225"></a>

## UE::UsdPregen::FJsonStoragePluginBase::~FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 114 · function

```
UE::UsdPregen::FJsonStoragePluginBase::~FJsonStoragePluginBase()
```

AST · строки 114–118

```
116 Объявляет — FScopedUnrealAllocs UnrealAllocs;
117 Вызывает Impl.Reset()
```

<a id="sym-351226"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 121 · function

```
UE::UsdPregen::FJsonStoragePluginBase::operator bool() const
```

Границы Ctags · строки 121–128

```
123 Ветка препроцессора — #if USE_USD_SDK
124   Возвращает static_cast<bool>(Impl->GetInner())
125   Ветка препроцессора — #else
126     Возвращает false
```

<a id="sym-351227"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 132 · function

```
UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(const PREGEN_NS::JsonStoragePluginRefPtr & InPtr)
```

AST · строки 132–136

```
134 Объявляет — FScopedUnrealAllocs UnrealAllocs;
135 Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>(PtrType{ InPtr })
```

<a id="sym-351228"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 139 · function

```
UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(PREGEN_NS::JsonStoragePluginRefPtr && InPtr)
```

AST · строки 139–143

```
141 Объявляет — FScopedUnrealAllocs UnrealAllocs;
142 Записывает в Impl значение MakeUnique<Internal::FJsonStoragePluginImpl<PtrType>>(PtrType{ MoveTemp(InPtr) })
```

<a id="sym-351229"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 146 · function

```
UE::UsdPregen::FJsonStoragePluginBase::operator PtrType&()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 146–149

```
148 Возвращает Impl->GetInner()
```

<a id="sym-351230"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 152 · function

```
UE::UsdPregen::FJsonStoragePluginBase::operator const PtrType&() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–155

```
154 Возвращает Impl->GetInner()
```

<a id="sym-351231"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator PREGEN_NS::JsonStoragePluginRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 158 · function

```
UE::UsdPregen::FJsonStoragePluginBase::operator PREGEN_NS::JsonStoragePluginRefPtr() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 158–161

```
160 Возвращает Impl->GetInner()
```

<a id="sym-351232"></a>

## UE::UsdPregen::FJsonStoragePluginBase::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 165 · function

```
FManifestLoadResult UE::UsdPregen::FJsonStoragePluginBase::LoadManifestPayload(const FTargetUid & TargetUid) const
```

AST · строки 165–181

```
167 Ветка препроцессора — #if USE_USD_SDK
168   Если (Impl->GetInner())
170     Объявляет — auto NativeResult = [&]() { FScopedUsdAllocs UsdAllocs; return Impl->GetInner()->LoadManifestPayload(TargetUid); }();
176     Возвращает FManifestLoadResult{ NativeResult }
180 Возвращает FManifestLoadResult{}
```

<a id="sym-351233"></a>

## UE::UsdPregen::FJsonStoragePluginBase::LoadManifestPayload::__anonde5248550102

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 171 · function

```
UE::UsdPregen::FJsonStoragePluginBase::LoadManifestPayload::__anonde5248550102()
```

Лямбда AST · строки 171–174

```
170 Захват лямбды — [&]
172 Объявляет — FScopedUsdAllocs UsdAllocs;
173 Возвращает Impl->GetInner()->LoadManifestPayload(TargetUid)
```

<a id="sym-351234"></a>

## UE::UsdPregen::FJsonStoragePluginBase::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 184 · function

```
FManifestSaveResult UE::UsdPregen::FJsonStoragePluginBase::StoreManifestPayload(const FTargetUid & TargetUid,const FManifestPayload & Payload) const
```

AST · строки 184–203

```
189 Ветка препроцессора — #if USE_USD_SDK
190   Если (Impl->GetInner())
192     Объявляет — auto NativeResult = [&]() { FScopedUsdAllocs UsdAllocs; return Impl->GetInner()->StoreManifestPayload(TargetUid, Payload); }();
198     Возвращает FManifestSaveResult{ NativeResult }
202 Возвращает FManifestSaveResult{}
```

<a id="sym-351235"></a>

## UE::UsdPregen::FJsonStoragePluginBase::StoreManifestPayload::__anonde5248550202

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 193 · function

```
UE::UsdPregen::FJsonStoragePluginBase::StoreManifestPayload::__anonde5248550202()
```

Лямбда AST · строки 193–196

```
192 Захват лямбды — [&]
194 Объявляет — FScopedUsdAllocs UsdAllocs;
195 Возвращает Impl->GetInner()->StoreManifestPayload(TargetUid, Payload)
```

<a id="sym-351236"></a>

## UE::UsdPregen::FJsonStoragePluginBase::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 206 · function

```
FManifestSaveResult UE::UsdPregen::FJsonStoragePluginBase::PersistManifestPayload(const FTargetUid & TargetUid) const
```

AST · строки 206–222

```
208 Ветка препроцессора — #if USE_USD_SDK
209   Если (Impl->GetInner())
211     Объявляет — auto NativeResult = [&]() { FScopedUsdAllocs UsdAllocs; return Impl->GetInner()->PersistManifestPayload(TargetUid); }();
217     Возвращает FManifestSaveResult{ NativeResult }
221 Возвращает FManifestSaveResult{}
```

<a id="sym-351237"></a>

## UE::UsdPregen::FJsonStoragePluginBase::PersistManifestPayload::__anonde5248550302

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 212 · function

```
UE::UsdPregen::FJsonStoragePluginBase::PersistManifestPayload::__anonde5248550302()
```

Лямбда AST · строки 212–215

```
211 Захват лямбды — [&]
213 Объявляет — FScopedUsdAllocs UsdAllocs;
214 Возвращает Impl->GetInner()->PersistManifestPayload(TargetUid)
```

<a id="sym-351238"></a>

## UE::UsdPregen::FJsonStoragePluginBase::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 225 · function

```
FManifestPayload UE::UsdPregen::FJsonStoragePluginBase::SerializeManifest(const FManifest & Manifest) const
```

AST · строки 225–241

```
227 Ветка препроцессора — #if USE_USD_SDK
228   Если (Impl->GetInner())
230     Объявляет — auto NativeResult = [&]() { FScopedUsdAllocs UsdAllocs; return Impl->GetInner()->SerializeManifest(Manifest); }();
236     Возвращает FManifestPayload{ NativeResult }
240 Возвращает FManifestPayload{}
```

<a id="sym-351239"></a>

## UE::UsdPregen::FJsonStoragePluginBase::SerializeManifest::__anonde5248550402

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 231 · function

```
UE::UsdPregen::FJsonStoragePluginBase::SerializeManifest::__anonde5248550402()
```

Лямбда AST · строки 231–234

```
230 Захват лямбды — [&]
232 Объявляет — FScopedUsdAllocs UsdAllocs;
233 Возвращает Impl->GetInner()->SerializeManifest(Manifest)
```

<a id="sym-351240"></a>

## UE::UsdPregen::FJsonStoragePluginBase::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 244 · function

```
FManifest UE::UsdPregen::FJsonStoragePluginBase::DeserializeManifestPayload(const FManifestPayload & Payload) const
```

AST · строки 244–259

```
246 Ветка препроцессора — #if USE_USD_SDK
247   Если (Impl->GetInner())
249     Объявляет — auto NativeResult = [&]() { FScopedUsdAllocs UsdAllocs; return Impl->GetInner()->DeserializeManifestPayload(Payload); }();
254     Возвращает FManifest{ NativeResult }
258 Возвращает FManifest{}
```

<a id="sym-351241"></a>

## UE::UsdPregen::FJsonStoragePluginBase::DeserializeManifestPayload::__anonde5248550502

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 250 · function

```
UE::UsdPregen::FJsonStoragePluginBase::DeserializeManifestPayload::__anonde5248550502()
```

Лямбда AST · строки 250–253

```
249 Захват лямбды — [&]
251 Объявляет — FScopedUsdAllocs UsdAllocs;
252 Возвращает Impl->GetInner()->DeserializeManifestPayload(Payload)
```

<a id="sym-351242"></a>

## UE::UsdPregen::FJsonStoragePluginBase::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 262 · function

```
FString UE::UsdPregen::FJsonStoragePluginBase::GetNameForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

AST · строки 262–298

```
268 Ветка препроцессора — #if USE_USD_SDK
269   Если (Impl->GetInner())
271     Объявляет — auto NativeResult = [&]() { FScopedUsdAllocs UsdAllocs; std::vector<const PREGEN_NS::ExtAssetDefinition*> NativeDefinitions; NativeDefinitions.reserve(Definitions.Num()); for (const FExtAssetDefinition& Definition : Definitions) { if (const PREGEN_NS::ExtAssetDefinition* NativeDefinition = Definition) { NativeDefinitions.push_back(NativeDefinition); } } return Impl->GetInner()->GetNameForUAsset( TargetUid, NativeDefinitions, TCHAR_TO_UTF8(*AssetType)); }();
292     Объявляет — FScopedUnrealAllocs UnrealAllocs;
293     Возвращает UTF8_TO_TCHAR(NativeResult.c_str())
297 Возвращает FString{}
```

<a id="sym-351243"></a>

## UE::UsdPregen::FJsonStoragePluginBase::GetNameForUAsset::__anonde5248550602

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 272 · function

```
UE::UsdPregen::FJsonStoragePluginBase::GetNameForUAsset::__anonde5248550602()
```

Лямбда AST · строки 272–290

```
271 Захват лямбды — [&]
273 Объявляет — FScopedUsdAllocs UsdAllocs;
275 Объявляет — std::vector<const PREGEN_NS::ExtAssetDefinition*> NativeDefinitions;
276 Вызывает NativeDefinitions.reserve(Definitions.Num())
278 Перебор — for (const FExtAssetDefinition& Definition : Definitions)
280   Если (const PREGEN_NS::ExtAssetDefinition* NativeDefinition = Definition)
282     Вызывает NativeDefinitions.push_back(NativeDefinition)
286 Возвращает Impl->GetInner()->GetNameForUAsset( TargetUid, NativeDefinitions, TCHAR_TO_UTF8(*AssetType))
```

<a id="sym-351244"></a>

## UE::UsdPregen::FJsonStoragePluginBase::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 301 · function

```
FString UE::UsdPregen::FJsonStoragePluginBase::GetPackageSubPathForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

AST · строки 301–337

```
307 Ветка препроцессора — #if USE_USD_SDK
308   Если (Impl->GetInner())
310     Объявляет — auto NativeResult = [&]() { FScopedUsdAllocs UsdAllocs; std::vector<const PREGEN_NS::ExtAssetDefinition*> NativeDefinitions; NativeDefinitions.reserve(Definitions.Num()); for (const FExtAssetDefinition& Definition : Definitions) { if (const PREGEN_NS::ExtAssetDefinition* NativeDefinition = Definition) { NativeDefinitions.push_back(NativeDefinition); } } return Impl->GetInner()->GetPackageSubPathForUAsset( TargetUid, NativeDefinitions, TCHAR_TO_UTF8(*AssetType)); }();
331     Объявляет — FScopedUnrealAllocs UnrealAllocs;
332     Возвращает UTF8_TO_TCHAR(NativeResult.c_str())
336 Возвращает FString{}
```

<a id="sym-351245"></a>

## UE::UsdPregen::FJsonStoragePluginBase::GetPackageSubPathForUAsset::__anonde5248550702

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/JsonStoragePlugin.cpp, строка 311 · function

```
UE::UsdPregen::FJsonStoragePluginBase::GetPackageSubPathForUAsset::__anonde5248550702()
```

Лямбда AST · строки 311–329

```
310 Захват лямбды — [&]
312 Объявляет — FScopedUsdAllocs UsdAllocs;
314 Объявляет — std::vector<const PREGEN_NS::ExtAssetDefinition*> NativeDefinitions;
315 Вызывает NativeDefinitions.reserve(Definitions.Num())
317 Перебор — for (const FExtAssetDefinition& Definition : Definitions)
319   Если (const PREGEN_NS::ExtAssetDefinition* NativeDefinition = Definition)
321     Вызывает NativeDefinitions.push_back(NativeDefinition)
325 Возвращает Impl->GetInner()->GetPackageSubPathForUAsset( TargetUid, NativeDefinitions, TCHAR_TO_UTF8(*AssetType))
```

<a id="sym-351246"></a>

## UE::UsdPregen::Internal::FManifestImpl::FManifestImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 21 · prototype

```
UE::UsdPregen::Internal::FManifestImpl::FManifestImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351247"></a>

## UE::UsdPregen::Internal::FManifestImpl::FManifestImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 24 · function

```
UE::UsdPregen::Internal::FManifestImpl::FManifestImpl(const PREGEN_NS::Manifest & InManifest)
```

AST · строки 24–27

```
25 Инициализирует — : PregenManifest(InManifest)
26 Пустое тело функции.
```

<a id="sym-351248"></a>

## UE::UsdPregen::Internal::FManifestImpl::FManifestImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 29 · function

```
UE::UsdPregen::Internal::FManifestImpl::FManifestImpl(PREGEN_NS::Manifest && InManifest)
```

AST · строки 29–32

```
30 Инициализирует — : PregenManifest(MoveTemp(InManifest))
31 Пустое тело функции.
```

<a id="sym-351249"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 39 · prototype

```
UE::UsdPregen::FProduct::FProduct()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351250"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 41 · prototype

```
UE::UsdPregen::FProduct::FProduct(const FProduct & Other)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351251"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 42 · prototype

```
UE::UsdPregen::FProduct::FProduct(FProduct && Other)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351252"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 44 · prototype

```
FProduct & UE::UsdPregen::FProduct::operator =(const FProduct & Other)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351253"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 45 · prototype

```
FProduct & UE::UsdPregen::FProduct::operator =(FProduct && Other)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351254"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 48 · function

```
UE::UsdPregen::FProduct::FProduct(const PREGEN_NS::Product & InProduct)
```

AST · строки 48–55

```
49 Инициализирует — : UPackagePath(UTF8_TO_TCHAR(InProduct.upackagePath.c_str())) , UClass(UTF8_TO_TCHAR(InProduct.uclass.c_str())) , UNodeId(UTF8_TO_TCHAR(InProduct.unodeId.c_str())) , UsdPrimType(UTF8_TO_TCHAR(InProduct.usdPrimType.c_str())) , UsdPrimPath(UTF8_TO_TCHAR(InProduct.usdPrimPath.c_str()))
54 Пустое тело функции.
```

<a id="sym-351255"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 57 · function

```
UE::UsdPregen::FProduct::FProduct(PREGEN_NS::Product && InProduct)
```

AST · строки 57–64

```
58 Инициализирует — : UPackagePath(UTF8_TO_TCHAR(InProduct.upackagePath.c_str())) , UClass(UTF8_TO_TCHAR(InProduct.uclass.c_str())) , UNodeId(UTF8_TO_TCHAR(InProduct.unodeId.c_str())) , UsdPrimType(UTF8_TO_TCHAR(InProduct.usdPrimType.c_str())) , UsdPrimPath(UTF8_TO_TCHAR(InProduct.usdPrimPath.c_str()))
63 Пустое тело функции.
```

<a id="sym-351256"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 66 · function

```
FProduct & UE::UsdPregen::FProduct::operator =(const PREGEN_NS::Product & InProduct)
```

Границы Ctags · строки 66–75

```
68 Записывает в UPackagePath значение UTF8_TO_TCHAR(InProduct.upackagePath.c_str())
69 Записывает в UClass значение UTF8_TO_TCHAR(InProduct.uclass.c_str())
70 Записывает в UNodeId значение UTF8_TO_TCHAR(InProduct.unodeId.c_str())
71 Записывает в UsdPrimType значение UTF8_TO_TCHAR(InProduct.usdPrimType.c_str())
72 Записывает в UsdPrimPath значение UTF8_TO_TCHAR(InProduct.usdPrimPath.c_str())
74 Возвращает *this
```

<a id="sym-351257"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 77 · function

```
FProduct & UE::UsdPregen::FProduct::operator =(PREGEN_NS::Product && InProduct)
```

Границы Ctags · строки 77–86

```
79 Записывает в UPackagePath значение UTF8_TO_TCHAR(InProduct.upackagePath.c_str())
80 Записывает в UClass значение UTF8_TO_TCHAR(InProduct.uclass.c_str())
81 Записывает в UNodeId значение UTF8_TO_TCHAR(InProduct.unodeId.c_str())
82 Записывает в UsdPrimType значение UTF8_TO_TCHAR(InProduct.usdPrimType.c_str())
83 Записывает в UsdPrimPath значение UTF8_TO_TCHAR(InProduct.usdPrimPath.c_str())
85 Возвращает *this
```

<a id="sym-351258"></a>

## UE::UsdPregen::FProduct::operator PREGEN_NS::Product

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 88 · function

```
UE::UsdPregen::FProduct::operator PREGEN_NS::Product() const
```

Границы Ctags · строки 88–100

```
90 Объявляет — FScopedUsdAllocs UsdAllocs;
92 Объявляет — PREGEN_NS::Product Result;
93 Записывает в Result.upackagePath значение TCHAR_TO_UTF8(*UPackagePath)
94 Записывает в Result.uclass значение TCHAR_TO_UTF8(*UClass)
95 Записывает в Result.unodeId значение TCHAR_TO_UTF8(*UNodeId)
96 Записывает в Result.usdPrimType значение TCHAR_TO_UTF8(*UsdPrimType)
97 Записывает в Result.usdPrimPath значение TCHAR_TO_UTF8(*UsdPrimPath)
99 Возвращает Result
```

<a id="sym-351259"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 103 · function

```
UE::UsdPregen::FManifest::FManifest()
```

AST · строки 103–107

```
105 Объявляет — FScopedUnrealAllocs UnrealAllocs;
106 Записывает в Impl значение MakeUnique<Internal::FManifestImpl>()
```

<a id="sym-351260"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 109 · function

```
UE::UsdPregen::FManifest::FManifest(const FManifest & Other)
```

AST · строки 109–118

```
111 Ветка препроцессора — #if USE_USD_SDK
112   Объявляет — FScopedUnrealAllocs UnrealAllocs;
113   Записывает в Impl значение MakeUnique<Internal::FManifestImpl>(Other.Impl->PregenManifest.Get())
114   Ветка препроцессора — #else
115     Объявляет — FScopedUnrealAllocs UnrealAllocs;
116     Записывает в Impl значение MakeUnique<Internal::FManifestImpl>()
```

<a id="sym-351261"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 120 · prototype

```
UE::UsdPregen::FManifest::FManifest(FManifest && Other)
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351262"></a>

## UE::UsdPregen::FManifest::~FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 122 · function

```
UE::UsdPregen::FManifest::~FManifest()
```

AST · строки 122–126

```
124 Объявляет — FScopedUnrealAllocs UnrealAllocs;
125 Вызывает Impl.Reset()
```

<a id="sym-351263"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 128 · function

```
FManifest & UE::UsdPregen::FManifest::operator =(const FManifest & Other)
```

Границы Ctags · строки 128–135

```
130 Ветка препроцессора — #if USE_USD_SDK
131   Объявляет — FScopedUnrealAllocs UnrealAllocs;
132   Записывает в Impl значение MakeUnique<Internal::FManifestImpl>(Other.Impl->PregenManifest.Get())
134 Возвращает *this
```

<a id="sym-351264"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 137 · function

```
FManifest & UE::UsdPregen::FManifest::operator =(FManifest && Other)
```

Границы Ctags · строки 137–142

```
139 Объявляет — FScopedUnrealAllocs UnrealAllocs;
140 Записывает в Impl значение MoveTemp(Other.Impl)
141 Возвращает *this
```

<a id="sym-351265"></a>

## UE::UsdPregen::FManifest::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 144 · function

```
UE::UsdPregen::FManifest::operator bool() const
```

Границы Ctags · строки 144–151

```
146 Ветка препроцессора — #if USE_USD_SDK
147   Возвращает Impl->PregenManifest.Get().IsValid()
148   Ветка препроцессора — #else
149     Возвращает false
```

<a id="sym-351266"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 154 · function

```
UE::UsdPregen::FManifest::FManifest(const PREGEN_NS::Manifest & InManifest)
```

AST · строки 154–158

```
156 Объявляет — FScopedUnrealAllocs UnrealAllocs;
157 Записывает в Impl значение MakeUnique<Internal::FManifestImpl>(InManifest)
```

<a id="sym-351267"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 160 · function

```
UE::UsdPregen::FManifest::FManifest(PREGEN_NS::Manifest && InManifest)
```

AST · строки 160–164

```
162 Объявляет — FScopedUnrealAllocs UnrealAllocs;
163 Записывает в Impl значение MakeUnique<Internal::FManifestImpl>(MoveTemp(InManifest))
```

<a id="sym-351268"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 166 · function

```
FManifest & UE::UsdPregen::FManifest::operator =(const PREGEN_NS::Manifest & InManifest)
```

Границы Ctags · строки 166–171

```
168 Объявляет — FScopedUnrealAllocs UnrealAllocs;
169 Записывает в Impl значение MakeUnique<Internal::FManifestImpl>(InManifest)
170 Возвращает *this
```

<a id="sym-351269"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 173 · function

```
FManifest & UE::UsdPregen::FManifest::operator =(PREGEN_NS::Manifest && InManifest)
```

Границы Ctags · строки 173–178

```
175 Объявляет — FScopedUnrealAllocs UnrealAllocs;
176 Записывает в Impl значение MakeUnique<Internal::FManifestImpl>(MoveTemp(InManifest))
177 Возвращает *this
```

<a id="sym-351270"></a>

## UE::UsdPregen::FManifest::operator PREGEN_NS::Manifest&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 180 · function

```
UE::UsdPregen::FManifest::operator PREGEN_NS::Manifest&()
```

Возвращает результат Impl->PregenManifest.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180–183

```
182 Возвращает Impl->PregenManifest.Get()
```

<a id="sym-351271"></a>

## UE::UsdPregen::FManifest::operator const PREGEN_NS::Manifest&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 185 · function

```
UE::UsdPregen::FManifest::operator const PREGEN_NS::Manifest&() const
```

Возвращает результат Impl->PregenManifest.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185–188

```
187 Возвращает Impl->PregenManifest.Get()
```

<a id="sym-351272"></a>

## UE::UsdPregen::FManifest::GetTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 191 · function

```
FTargetUid UE::UsdPregen::FManifest::GetTargetUid() const
```

AST · строки 191–198

```
193 Ветка препроцессора — #if USE_USD_SDK
194   Возвращает FTargetUid{ Impl->PregenManifest.Get().GetTargetUid() }
195   Ветка препроцессора — #else
196     Возвращает FTargetUid{}
```

<a id="sym-351273"></a>

## UE::UsdPregen::FManifest::AddProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 200 · function

```
void UE::UsdPregen::FManifest::AddProduct(const FProduct & Product)
```

AST · строки 200–206

```
202 Ветка препроцессора — #if USE_USD_SDK
203   Объявляет — FScopedUsdAllocs UsdAllocs;
204   Вызывает Impl->PregenManifest.Get().AddProduct(Product)
```

<a id="sym-351274"></a>

## UE::UsdPregen::FManifest::GetProducts

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 208 · function

```
TArray<FProduct> UE::UsdPregen::FManifest::GetProducts() const
```

AST · строки 208–223

```
210 Объявляет — TArray<FProduct> Result;
212 Ветка препроцессора — #if USE_USD_SDK
213   Объявляет — const std::vector<PREGEN_NS::Product>& Products = Impl->PregenManifest.Get().GetProducts();
214   Вызывает Result.Reserve(Products.size())
216   Перебор — for (const PREGEN_NS::Product& Product : Products)
218     Вызывает Result.Add(FProduct{ Product })
222 Возвращает Result
```

<a id="sym-351275"></a>

## UE::UsdPregen::FManifest::SetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 225 · function

```
void UE::UsdPregen::FManifest::SetTargetData(const FTargetData & TargetData)
```

AST · строки 225–233

```
227 Ветка препроцессора — #if USE_USD_SDK
228   Объявляет — FScopedUsdAllocs UsdAllocs;
229   Вызывает Impl->PregenManifest.Get().SetTargetData( static_cast<PREGEN_NS::TargetDataRefPtr>(TargetData) )
```

<a id="sym-351276"></a>

## UE::UsdPregen::FManifest::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 235 · function

```
FTargetData UE::UsdPregen::FManifest::GetTargetData() const
```

AST · строки 235–242

```
237 Ветка препроцессора — #if USE_USD_SDK
238   Возвращает FTargetData{ Impl->PregenManifest.Get().GetTargetData() }
239   Ветка препроцессора — #else
240     Возвращает FTargetData{}
```

<a id="sym-351277"></a>

## UE::UsdPregen::FManifest::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Manifest.cpp, строка 244 · function

```
bool UE::UsdPregen::FManifest::IsValid() const
```

AST · строки 244–251

```
246 Ветка препроцессора — #if USE_USD_SDK
247   Возвращает Impl->PregenManifest.Get().IsValid()
248   Ветка препроцессора — #else
249     Возвращает false
```

<a id="sym-351278"></a>

## UE::UsdPregen::Internal::ConvertManifestLoadStatus

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 18 · function

```
EManifestLoadStatus UE::UsdPregen::Internal::ConvertManifestLoadStatus(PREGEN_NS::ManifestLoadStatus InStatus)
```

AST · строки 18–36

```
20 Выбор ветви — switch (InStatus)
22   Ветка PREGEN_NS::ManifestLoadStatus::Loaded
24     Возвращает EManifestLoadStatus::Loaded
26   Ветка PREGEN_NS::ManifestLoadStatus::DoesNotExist
28     Возвращает EManifestLoadStatus::DoesNotExist
30   Ветка PREGEN_NS::ManifestLoadStatus::Error
31   Ветка default
33     Возвращает EManifestLoadStatus::Error
```

<a id="sym-351279"></a>

## UE::UsdPregen::Internal::ConvertManifestLoadStatus

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 38 · function

```
PREGEN_NS::ManifestLoadStatus UE::UsdPregen::Internal::ConvertManifestLoadStatus(EManifestLoadStatus InStatus)
```

AST · строки 38–56

```
40 Выбор ветви — switch (InStatus)
42   Ветка EManifestLoadStatus::Loaded
44     Возвращает PREGEN_NS::ManifestLoadStatus::Loaded
46   Ветка EManifestLoadStatus::DoesNotExist
48     Возвращает PREGEN_NS::ManifestLoadStatus::DoesNotExist
50   Ветка EManifestLoadStatus::Error
51   Ветка default
53     Возвращает PREGEN_NS::ManifestLoadStatus::Error
```

<a id="sym-351280"></a>

## UE::UsdPregen::Internal::ConvertManifestSaveStatus

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 58 · function

```
EManifestSaveStatus UE::UsdPregen::Internal::ConvertManifestSaveStatus(PREGEN_NS::ManifestSaveStatus InStatus)
```

AST · строки 58–76

```
60 Выбор ветви — switch (InStatus)
62   Ветка PREGEN_NS::ManifestSaveStatus::Saved
64     Возвращает EManifestSaveStatus::Saved
66   Ветка PREGEN_NS::ManifestSaveStatus::NotSaved
68     Возвращает EManifestSaveStatus::NotSaved
70   Ветка PREGEN_NS::ManifestSaveStatus::Error
71   Ветка default
73     Возвращает EManifestSaveStatus::Error
```

<a id="sym-351281"></a>

## UE::UsdPregen::Internal::ConvertManifestSaveStatus

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 78 · function

```
PREGEN_NS::ManifestSaveStatus UE::UsdPregen::Internal::ConvertManifestSaveStatus(EManifestSaveStatus InStatus)
```

AST · строки 78–96

```
80 Выбор ветви — switch (InStatus)
82   Ветка EManifestSaveStatus::Saved
84     Возвращает PREGEN_NS::ManifestSaveStatus::Saved
86   Ветка EManifestSaveStatus::NotSaved
88     Возвращает PREGEN_NS::ManifestSaveStatus::NotSaved
90   Ветка EManifestSaveStatus::Error
91   Ветка default
93     Возвращает PREGEN_NS::ManifestSaveStatus::Error
```

<a id="sym-351282"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 100 · prototype

```
UE::UsdPregen::FManifestPayload::FManifestPayload()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351283"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 101 · prototype

```
UE::UsdPregen::FManifestPayload::FManifestPayload(const FManifestPayload & Other)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351284"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 102 · prototype

```
UE::UsdPregen::FManifestPayload::FManifestPayload(FManifestPayload && Other)
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351285"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 103 · prototype

```
FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(const FManifestPayload & Other)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351286"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 104 · prototype

```
FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(FManifestPayload && Other)
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351287"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 107 · function

```
UE::UsdPregen::FManifestPayload::FManifestPayload(const PREGEN_NS::ManifestPayload & InManifestPayload)
```

AST · строки 107–118

```
108 Инициализирует — : Encoding(UTF8_TO_TCHAR(InManifestPayload.encoding.c_str()))
110 Объявляет — FScopedUnrealAllocs UnrealAllocs;
112 Вызывает Data.Reserve(InManifestPayload.data.size())
114 Перебор — for (std::uint8_t Byte : InManifestPayload.data)
116   Вызывает Data.Add(static_cast<uint8>(Byte))
```

<a id="sym-351288"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 120 · function

```
UE::UsdPregen::FManifestPayload::FManifestPayload(PREGEN_NS::ManifestPayload && InManifestPayload)
```

AST · строки 120–131

```
121 Инициализирует — : Encoding(UTF8_TO_TCHAR(InManifestPayload.encoding.c_str()))
123 Объявляет — FScopedUnrealAllocs UnrealAllocs;
125 Вызывает Data.Reserve(InManifestPayload.data.size())
127 Перебор — for (std::uint8_t Byte : InManifestPayload.data)
129   Вызывает Data.Add(static_cast<uint8>(Byte))
```

<a id="sym-351289"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 133 · function

```
FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(const PREGEN_NS::ManifestPayload & InManifestPayload)
```

Границы Ctags · строки 133–148

```
135 Объявляет — FScopedUnrealAllocs UnrealAllocs;
137 Записывает в Encoding значение UTF8_TO_TCHAR(InManifestPayload.encoding.c_str())
139 Вызывает Data.Reset()
140 Вызывает Data.Reserve(InManifestPayload.data.size())
142 Перебор — for (std::uint8_t Byte : InManifestPayload.data)
144   Вызывает Data.Add(static_cast<uint8>(Byte))
147 Возвращает *this
```

<a id="sym-351290"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 150 · function

```
FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(PREGEN_NS::ManifestPayload && InManifestPayload)
```

Границы Ctags · строки 150–165

```
152 Объявляет — FScopedUnrealAllocs UnrealAllocs;
154 Записывает в Encoding значение UTF8_TO_TCHAR(InManifestPayload.encoding.c_str())
156 Вызывает Data.Reset()
157 Вызывает Data.Reserve(InManifestPayload.data.size())
159 Перебор — for (std::uint8_t Byte : InManifestPayload.data)
161   Вызывает Data.Add(static_cast<uint8>(Byte))
164 Возвращает *this
```

<a id="sym-351291"></a>

## UE::UsdPregen::FManifestPayload::operator PREGEN_NS::ManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 167 · function

```
UE::UsdPregen::FManifestPayload::operator PREGEN_NS::ManifestPayload() const
```

Границы Ctags · строки 167–181

```
169 Объявляет — FScopedUsdAllocs UsdAllocs;
171 Объявляет — PREGEN_NS::ManifestPayload Result;
172 Записывает в Result.encoding значение TCHAR_TO_UTF8(*Encoding)
173 Вызывает Result.data.reserve(Data.Num())
175 Перебор — for (uint8 Byte : Data)
177   Вызывает Result.data.push_back(static_cast<std::uint8_t>(Byte))
180 Возвращает Result
```

<a id="sym-351292"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 184 · prototype

```
UE::UsdPregen::FManifestLoadResult::FManifestLoadResult()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351293"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 185 · prototype

```
UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(const FManifestLoadResult & Other)
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351294"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 186 · prototype

```
UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(FManifestLoadResult && Other)
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351295"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 187 · prototype

```
FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(const FManifestLoadResult & Other)
```

Явное объявление · строки 187–187

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351296"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 188 · prototype

```
FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(FManifestLoadResult && Other)
```

Явное объявление · строки 188–188

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351297"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 191 · function

```
UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(const PREGEN_NS::ManifestLoadResult & InManifestLoadResult)
```

AST · строки 191–196

```
192 Инициализирует — : Status(Internal::ConvertManifestLoadStatus(InManifestLoadResult.status)) , Payload(InManifestLoadResult.payload) , Message(UTF8_TO_TCHAR(InManifestLoadResult.message.c_str()))
195 Пустое тело функции.
```

<a id="sym-351298"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 198 · function

```
UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(PREGEN_NS::ManifestLoadResult && InManifestLoadResult)
```

AST · строки 198–203

```
199 Инициализирует — : Status(Internal::ConvertManifestLoadStatus(InManifestLoadResult.status)) , Payload(MoveTemp(InManifestLoadResult.payload)) , Message(UTF8_TO_TCHAR(InManifestLoadResult.message.c_str()))
202 Пустое тело функции.
```

<a id="sym-351299"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 205 · function

```
FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(const PREGEN_NS::ManifestLoadResult & InManifestLoadResult)
```

Границы Ctags · строки 205–212

```
207 Записывает в Status значение Internal::ConvertManifestLoadStatus(InManifestLoadResult.status)
208 Записывает в Payload значение FManifestPayload{ InManifestLoadResult.payload }
209 Записывает в Message значение UTF8_TO_TCHAR(InManifestLoadResult.message.c_str())
211 Возвращает *this
```

<a id="sym-351300"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 214 · function

```
FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(PREGEN_NS::ManifestLoadResult && InManifestLoadResult)
```

Границы Ctags · строки 214–221

```
216 Записывает в Status значение Internal::ConvertManifestLoadStatus(InManifestLoadResult.status)
217 Записывает в Payload значение FManifestPayload{ MoveTemp(InManifestLoadResult.payload) }
218 Записывает в Message значение UTF8_TO_TCHAR(InManifestLoadResult.message.c_str())
220 Возвращает *this
```

<a id="sym-351301"></a>

## UE::UsdPregen::FManifestLoadResult::operator PREGEN_NS::ManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 223 · function

```
UE::UsdPregen::FManifestLoadResult::operator PREGEN_NS::ManifestLoadResult() const
```

Границы Ctags · строки 223–233

```
225 Объявляет — FScopedUsdAllocs UsdAllocs;
227 Объявляет — PREGEN_NS::ManifestLoadResult Result;
228 Записывает в Result.status значение Internal::ConvertManifestLoadStatus(Status)
229 Записывает в Result.payload значение Payload
230 Записывает в Result.message значение TCHAR_TO_UTF8(*Message)
232 Возвращает Result
```

<a id="sym-351302"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 236 · prototype

```
UE::UsdPregen::FManifestSaveResult::FManifestSaveResult()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351303"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 237 · prototype

```
UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(const FManifestSaveResult & Other)
```

Явное объявление · строки 237–237

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351304"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 238 · prototype

```
UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(FManifestSaveResult && Other)
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351305"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 239 · prototype

```
FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(const FManifestSaveResult & Other)
```

Явное объявление · строки 239–239

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351306"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 240 · prototype

```
FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(FManifestSaveResult && Other)
```

Явное объявление · строки 240–240

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351307"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 243 · function

```
UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(const PREGEN_NS::ManifestSaveResult & InManifestSaveResult)
```

AST · строки 243–247

```
244 Инициализирует — : Status(Internal::ConvertManifestSaveStatus(InManifestSaveResult.status)) , Message(UTF8_TO_TCHAR(InManifestSaveResult.message.c_str()))
246 Пустое тело функции.
```

<a id="sym-351308"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 249 · function

```
UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(PREGEN_NS::ManifestSaveResult && InManifestSaveResult)
```

AST · строки 249–253

```
250 Инициализирует — : Status(Internal::ConvertManifestSaveStatus(InManifestSaveResult.status)) , Message(UTF8_TO_TCHAR(InManifestSaveResult.message.c_str()))
252 Пустое тело функции.
```

<a id="sym-351309"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 255 · function

```
FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(const PREGEN_NS::ManifestSaveResult & InManifestSaveResult)
```

Границы Ctags · строки 255–261

```
257 Записывает в Status значение Internal::ConvertManifestSaveStatus(InManifestSaveResult.status)
258 Записывает в Message значение UTF8_TO_TCHAR(InManifestSaveResult.message.c_str())
260 Возвращает *this
```

<a id="sym-351310"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 263 · function

```
FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(PREGEN_NS::ManifestSaveResult && InManifestSaveResult)
```

Границы Ctags · строки 263–269

```
265 Записывает в Status значение Internal::ConvertManifestSaveStatus(InManifestSaveResult.status)
266 Записывает в Message значение UTF8_TO_TCHAR(InManifestSaveResult.message.c_str())
268 Возвращает *this
```

<a id="sym-351311"></a>

## UE::UsdPregen::FManifestSaveResult::operator PREGEN_NS::ManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/ManifestTypes.cpp, строка 271 · function

```
UE::UsdPregen::FManifestSaveResult::operator PREGEN_NS::ManifestSaveResult() const
```

Границы Ctags · строки 271–280

```
273 Объявляет — FScopedUsdAllocs UsdAllocs;
275 Объявляет — PREGEN_NS::ManifestSaveResult Result;
276 Записывает в Result.status значение Internal::ConvertManifestSaveStatus(Status)
277 Записывает в Result.message значение TCHAR_TO_UTF8(*Message)
279 Возвращает Result
```

<a id="sym-351312"></a>

## UE::UsdPregen::Internal::FSceneDiscoveryImpl::FSceneDiscoveryImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 35 · function

```
UE::UsdPregen::Internal::FSceneDiscoveryImpl::FSceneDiscoveryImpl(const PREGEN_NS::SceneDiscovery & InSceneDiscovery)
```

AST · строки 35–38

```
36 Инициализирует — : PregenSceneDiscovery(InSceneDiscovery)
37 Пустое тело функции.
```

<a id="sym-351313"></a>

## UE::UsdPregen::Internal::FSceneDiscoveryImpl::FSceneDiscoveryImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 40 · function

```
UE::UsdPregen::Internal::FSceneDiscoveryImpl::FSceneDiscoveryImpl(PREGEN_NS::SceneDiscovery && InSceneDiscovery)
```

AST · строки 40–43

```
41 Инициализирует — : PregenSceneDiscovery(MoveTemp(InSceneDiscovery))
42 Пустое тело функции.
```

<a id="sym-351314"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 50 · function

```
UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const UE::FUsdStage & Stage)
```

AST · строки 50–62

```
52 Ветка препроцессора — #if USE_USD_SDK
53   Объявляет — PREGEN_NS::SceneDiscovery NativeSceneDiscovery = [&]() -> PREGEN_NS::SceneDiscovery { FScopedUsdAllocs UsdAllocs; return PREGEN_NS::SceneDiscovery{ Stage }; }();
59   Объявляет — FScopedUnrealAllocs UnrealAllocs;
60   Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(MoveTemp(NativeSceneDiscovery))
```

<a id="sym-351315"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery::__anondbbdcc3d0102

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 54 · function

```
PREGEN_NS::SceneDiscovery UE::UsdPregen::FSceneDiscovery::FSceneDiscovery::__anondbbdcc3d0102()
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [&]
55 Объявляет — FScopedUsdAllocs UsdAllocs;
56 Возвращает PREGEN_NS::SceneDiscovery{ Stage }
```

<a id="sym-351316"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 64 · function

```
UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const UE::FUsdStage & Stage,const FPregenDiscoveryOptions & Options)
```

AST · строки 64–102

```
66 Ветка препроцессора — #if USE_USD_SDK
67   Объявляет — PREGEN_NS::SceneDiscovery NativeSceneDiscovery = [&]() -> PREGEN_NS::SceneDiscovery { FScopedUsdAllocs UsdAllocs; pxr::TfTokenVector Purposes; Purposes.reserve(Options.Purposes.Num()); for (const FString& Purpose : Options.Purposes) { Purposes.emplace_back(TCHAR_TO_UTF8(*Purpose)); } pxr::TfTokenVector ExcludeVariantSets; ExcludeVariantSets.reserve(Options.ExcludeVariantSets.Num()); for (const FString& Entry : Options.ExcludeVariantSets) { ExcludeVariantSets.emplace_back(TCHAR_TO_UTF8(*Entry)); } PREGEN_NS::DiscoveryOptions SceneTrackerOptions{ static_cast<PREGEN_NS::DiscoveryMode>(Options.DiscoveryMode), TCHAR_TO_UTF8(*Options.DiscoveryPluginName), TCHAR_TO_UTF8(*Options.DefinitionPrefix), UE::FSdfPath{ *Options.InitialPath }, Purposes, ExcludeVariantSets, static_cast<PREGEN_NS::IdentifierFallbackMode>(Options.AssetIdentifierFallback), static_cast<PREGEN_NS::VersionFallbackMode>(Options.AssetVersionFallback) }; return PREGEN_NS::SceneDiscovery{ Stage, SceneTrackerOptions }; }();
99   Объявляет — FScopedUnrealAllocs UnrealAllocs;
100   Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(MoveTemp(NativeSceneDiscovery))
```

<a id="sym-351317"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery::__anondbbdcc3d0202

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 68 · function

```
PREGEN_NS::SceneDiscovery UE::UsdPregen::FSceneDiscovery::FSceneDiscovery::__anondbbdcc3d0202()
```

Лямбда AST · строки 68–97

```
67 Захват лямбды — [&]
69 Объявляет — FScopedUsdAllocs UsdAllocs;
71 Объявляет — pxr::TfTokenVector Purposes;
72 Вызывает Purposes.reserve(Options.Purposes.Num())
73 Перебор — for (const FString& Purpose : Options.Purposes)
75   Вызывает Purposes.emplace_back(TCHAR_TO_UTF8(*Purpose))
78 Объявляет — pxr::TfTokenVector ExcludeVariantSets;
79 Вызывает ExcludeVariantSets.reserve(Options.ExcludeVariantSets.Num())
80 Перебор — for (const FString& Entry : Options.ExcludeVariantSets)
82   Вызывает ExcludeVariantSets.emplace_back(TCHAR_TO_UTF8(*Entry))
85 Объявляет — PREGEN_NS::DiscoveryOptions SceneTrackerOptions{ static_cast<PREGEN_NS::DiscoveryMode>(Options.DiscoveryMode), TCHAR_TO_UTF8(*Options.DiscoveryPluginName), TCHAR_TO_UTF8(*Options.DefinitionPrefix), UE::FSdfPath{ *Options.InitialPath }, Purposes, ExcludeVariantSets, static_cast<PREGEN_NS::IdentifierFallbackMode>(Options.AssetIdentifierFallback), static_cast<PREGEN_NS::VersionFallbackMode>(Options.AssetVersionFallback) };
96 Возвращает PREGEN_NS::SceneDiscovery{ Stage, SceneTrackerOptions }
```

<a id="sym-351318"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 104 · function

```
UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const FSceneDiscovery & Other)
```

AST · строки 104–110

```
106 Ветка препроцессора — #if USE_USD_SDK
107   Объявляет — FScopedUnrealAllocs UnrealAllocs;
108   Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(Other.Impl->PregenSceneDiscovery.Get())
```

<a id="sym-351319"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 112 · prototype

```
UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(FSceneDiscovery && Other)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351320"></a>

## UE::UsdPregen::FSceneDiscovery::~FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 114 · function

```
UE::UsdPregen::FSceneDiscovery::~FSceneDiscovery()
```

AST · строки 114–118

```
116 Объявляет — FScopedUnrealAllocs UnrealAllocs;
117 Вызывает Impl.Reset()
```

<a id="sym-351321"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 120 · function

```
FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(const FSceneDiscovery & Other)
```

Границы Ctags · строки 120–127

```
122 Ветка препроцессора — #if USE_USD_SDK
123   Объявляет — FScopedUnrealAllocs UnrealAllocs;
124   Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(Other.Impl->PregenSceneDiscovery.Get())
126 Возвращает *this
```

<a id="sym-351322"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 129 · function

```
FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(FSceneDiscovery && Other)
```

Границы Ctags · строки 129–134

```
131 Объявляет — FScopedUnrealAllocs UnrealAllocs;
132 Записывает в Impl значение MoveTemp(Other.Impl)
133 Возвращает *this
```

<a id="sym-351323"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 137 · function

```
UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const PREGEN_NS::SceneDiscovery & InSceneDiscovery)
```

AST · строки 137–141

```
139 Объявляет — FScopedUnrealAllocs UnrealAllocs;
140 Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(InSceneDiscovery)
```

<a id="sym-351324"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 143 · function

```
UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(PREGEN_NS::SceneDiscovery && InSceneDiscovery)
```

AST · строки 143–147

```
145 Объявляет — FScopedUnrealAllocs UnrealAllocs;
146 Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(MoveTemp(InSceneDiscovery))
```

<a id="sym-351325"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 149 · function

```
FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(const PREGEN_NS::SceneDiscovery & InSceneDiscovery)
```

Границы Ctags · строки 149–154

```
151 Объявляет — FScopedUnrealAllocs UnrealAllocs;
152 Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(InSceneDiscovery)
153 Возвращает *this
```

<a id="sym-351326"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 156 · function

```
FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(PREGEN_NS::SceneDiscovery && InSceneDiscovery)
```

Границы Ctags · строки 156–161

```
158 Объявляет — FScopedUnrealAllocs UnrealAllocs;
159 Записывает в Impl значение MakeUnique<Internal::FSceneDiscoveryImpl>(MoveTemp(InSceneDiscovery))
160 Возвращает *this
```

<a id="sym-351327"></a>

## UE::UsdPregen::FSceneDiscovery::operator PREGEN_NS::SceneDiscovery&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 163 · function

```
UE::UsdPregen::FSceneDiscovery::operator PREGEN_NS::SceneDiscovery&()
```

Возвращает результат Impl->PregenSceneDiscovery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–166

```
165 Возвращает Impl->PregenSceneDiscovery.Get()
```

<a id="sym-351328"></a>

## UE::UsdPregen::FSceneDiscovery::operator const PREGEN_NS::SceneDiscovery&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 168 · function

```
UE::UsdPregen::FSceneDiscovery::operator const PREGEN_NS::SceneDiscovery&() const
```

Возвращает результат Impl->PregenSceneDiscovery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168–171

```
170 Возвращает Impl->PregenSceneDiscovery.Get()
```

<a id="sym-351329"></a>

## UE::UsdPregen::FSceneDiscovery::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 174 · function

```
FTargetData UE::UsdPregen::FSceneDiscovery::GetTargetData(const FTargetUid & TargetUid)
```

AST · строки 174–182

```
176 Ветка препроцессора — #if USE_USD_SDK
177   Объявляет — FScopedUsdAllocs UsdAllocs;
178   Возвращает FTargetData{ Impl->PregenSceneDiscovery.Get().GetTargetData(TargetUid) }
179   Ветка препроцессора — #else
180     Возвращает FTargetData{}
```

<a id="sym-351330"></a>

## UE::UsdPregen::FSceneDiscovery::TraverseAndFindTargets

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 184 · function

```
bool UE::UsdPregen::FSceneDiscovery::TraverseAndFindTargets(ResultMap & Results)
```

AST · строки 184–217

```
186 Ветка препроцессора — #if USE_USD_SDK
187   Объявляет — FScopedUsdAllocs UsdAllocs;
189   Объявляет — PREGEN_NS::SceneDiscovery::ResultMap UsdResults;
190   Объявляет — const bool bResult = Impl->PregenSceneDiscovery.Get().TraverseAndFindTargets(UsdResults);
191   Если (!bResult)
193     Возвращает false
196   Вызывает Results.Reset()
198   Перебор — for (const auto& Pair : UsdResults)
200     Объявляет — UE::FSdfPath Path{ Pair.first };
202     Объявляет — TArray<FTargetUid> Targets;
203     Вызывает Targets.Reserve(Pair.second.size())
205     Перебор — for (const PREGEN_NS::TargetUid& Target : Pair.second)
207       Вызывает Targets.Add(FTargetUid{ Target })
210     Вызывает Results.Add(Path, MoveTemp(Targets))
213   Возвращает true
214   Ветка препроцессора — #else
215     Возвращает false
```

<a id="sym-351331"></a>

## UE::UsdPregen::FSceneDiscovery::SaveDiscoveryData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneDiscovery.cpp, строка 219 · function

```
bool UE::UsdPregen::FSceneDiscovery::SaveDiscoveryData(const FString & Filename)
```

AST · строки 219–227

```
221 Ветка препроцессора — #if USE_USD_SDK
222   Объявляет — FScopedUsdAllocs UsdAllocs;
223   Возвращает Impl->PregenSceneDiscovery.Get().SaveDiscoveryData(TCHAR_TO_UTF8(*Filename))
224   Ветка препроцессора — #else
225     Возвращает false
```

<a id="sym-351332"></a>

## UE::UsdPregen::Internal::FTrackedPrimImpl::FTrackedPrimImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 30 · prototype

```
UE::UsdPregen::Internal::FTrackedPrimImpl::FTrackedPrimImpl()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351333"></a>

## UE::UsdPregen::Internal::FTrackedPrimImpl::FTrackedPrimImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 33 · function

```
UE::UsdPregen::Internal::FTrackedPrimImpl::FTrackedPrimImpl(PREGEN_NS::TrackedPrim && InTrackedPrim)
```

AST · строки 33–36

```
35 Записывает в PregenTrackedPrim значение MakeUnique<TUsdStore<PREGEN_NS::TrackedPrim>>(MoveTemp(InTrackedPrim))
```

<a id="sym-351334"></a>

## UE::UsdPregen::Internal::FSceneTrackerImpl::FSceneTrackerImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 46 · prototype

```
UE::UsdPregen::Internal::FSceneTrackerImpl::FSceneTrackerImpl()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351335"></a>

## UE::UsdPregen::Internal::FSceneTrackerImpl::FSceneTrackerImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 48 · function

```
UE::UsdPregen::Internal::FSceneTrackerImpl::FSceneTrackerImpl(const PtrType & InSceneTracker)
```

AST · строки 48–51

```
49 Инициализирует — : PregenSceneTracker(InSceneTracker)
50 Пустое тело функции.
```

<a id="sym-351336"></a>

## UE::UsdPregen::Internal::FSceneTrackerImpl::FSceneTrackerImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 53 · function

```
UE::UsdPregen::Internal::FSceneTrackerImpl::FSceneTrackerImpl(PtrType && InSceneTracker)
```

AST · строки 53–56

```
54 Инициализирует — : PregenSceneTracker(MoveTemp(InSceneTracker))
55 Пустое тело функции.
```

<a id="sym-351337"></a>

## UE::UsdPregen::Internal::FSceneTrackerImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 58 · function

```
PtrType & UE::UsdPregen::Internal::FSceneTrackerImpl::GetInner()
```

Возвращает результат PregenSceneTracker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–61

```
60 Возвращает PregenSceneTracker.Get()
```

<a id="sym-351338"></a>

## UE::UsdPregen::Internal::FSceneTrackerImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 63 · function

```
const PtrType & UE::UsdPregen::Internal::FSceneTrackerImpl::GetInner() const
```

Возвращает результат PregenSceneTracker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–66

```
65 Возвращает PregenSceneTracker.Get()
```

<a id="sym-351339"></a>

## UE::UsdPregen::FTrackedPrim::FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 73 · function

```
UE::UsdPregen::FTrackedPrim::FTrackedPrim()
```

AST · строки 73–77

```
75 Объявляет — FScopedUnrealAllocs UnrealAllocs;
76 Записывает в Impl значение MakeUnique<Internal::FTrackedPrimImpl>()
```

<a id="sym-351340"></a>

## UE::UsdPregen::FTrackedPrim::FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 79 · prototype

```
UE::UsdPregen::FTrackedPrim::FTrackedPrim(FTrackedPrim && Other)
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351341"></a>

## UE::UsdPregen::FTrackedPrim::~FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 81 · function

```
UE::UsdPregen::FTrackedPrim::~FTrackedPrim()
```

AST · строки 81–85

```
83 Объявляет — FScopedUnrealAllocs UnrealAllocs;
84 Вызывает Impl.Reset()
```

<a id="sym-351342"></a>

## UE::UsdPregen::FTrackedPrim::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 87 · function

```
FTrackedPrim & UE::UsdPregen::FTrackedPrim::operator =(FTrackedPrim && Other)
```

Границы Ctags · строки 87–92

```
89 Объявляет — FScopedUnrealAllocs UnrealAllocs;
90 Записывает в Impl значение MoveTemp(Other.Impl)
91 Возвращает *this
```

<a id="sym-351343"></a>

## UE::UsdPregen::FTrackedPrim::FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 95 · function

```
UE::UsdPregen::FTrackedPrim::FTrackedPrim(PREGEN_NS::TrackedPrim && InTrackedPrim)
```

AST · строки 95–99

```
97 Объявляет — FScopedUnrealAllocs UnrealAllocs;
98 Записывает в Impl значение MakeUnique<Internal::FTrackedPrimImpl>(MoveTemp(InTrackedPrim))
```

<a id="sym-351344"></a>

## UE::UsdPregen::FTrackedPrim::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 101 · function

```
FTrackedPrim & UE::UsdPregen::FTrackedPrim::operator =(PREGEN_NS::TrackedPrim && InTrackedPrim)
```

Границы Ctags · строки 101–106

```
103 Объявляет — FScopedUnrealAllocs UnrealAllocs;
104 Записывает в Impl значение MakeUnique<Internal::FTrackedPrimImpl>(MoveTemp(InTrackedPrim))
105 Возвращает *this
```

<a id="sym-351345"></a>

## UE::UsdPregen::FTrackedPrim::HasUnprocessedPermutations

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 109 · function

```
bool UE::UsdPregen::FTrackedPrim::HasUnprocessedPermutations() const
```

AST · строки 109–119

```
111 Ветка препроцессора — #if USE_USD_SDK
112   Если (Impl && Impl->PregenTrackedPrim)
114     Возвращает Impl->PregenTrackedPrim->Get().HasUnprocessedPermutations()
118 Возвращает false
```

<a id="sym-351346"></a>

## UE::UsdPregen::FTrackedPrim::PrepareNextPermutation

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 121 · function

```
bool UE::UsdPregen::FTrackedPrim::PrepareNextPermutation()
```

AST · строки 121–131

```
123 Ветка препроцессора — #if USE_USD_SDK
124   Если (Impl && Impl->PregenTrackedPrim)
126     Возвращает Impl->PregenTrackedPrim->Get().PrepareNextPermutation()
130 Возвращает false
```

<a id="sym-351347"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 134 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase()
```

AST · строки 134–138

```
136 Объявляет — FScopedUnrealAllocs UnrealAllocs;
137 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>()
```

<a id="sym-351348"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 141 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const FSceneTracker & Other)
```

AST · строки 141–147

```
143 Объявляет — FScopedUnrealAllocs UnrealAllocs;
144 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
```

<a id="sym-351349"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 150 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(FSceneTracker && Other)
```

AST · строки 150–156

```
152 Объявляет — FScopedUnrealAllocs UnrealAllocs;
153 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
```

<a id="sym-351350"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 159 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const FSceneTrackerWeak & Other)
```

AST · строки 159–165

```
161 Объявляет — FScopedUnrealAllocs UnrealAllocs;
162 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
```

<a id="sym-351351"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 168 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(FSceneTrackerWeak && Other)
```

AST · строки 168–174

```
170 Объявляет — FScopedUnrealAllocs UnrealAllocs;
171 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
```

<a id="sym-351352"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 177 · function

```
FSceneTrackerBase<PtrType> & UE::UsdPregen::FSceneTrackerBase::operator =(const FSceneTracker & Other)
```

Границы Ctags · строки 177–184

```
179 Объявляет — FScopedUnrealAllocs UnrealAllocs;
180 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
183 Возвращает *this
```

<a id="sym-351353"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 187 · function

```
FSceneTrackerBase<PtrType> & UE::UsdPregen::FSceneTrackerBase::operator =(FSceneTracker && Other)
```

Границы Ctags · строки 187–194

```
189 Объявляет — FScopedUnrealAllocs UnrealAllocs;
190 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
193 Возвращает *this
```

<a id="sym-351354"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 197 · function

```
FSceneTrackerBase<PtrType> & UE::UsdPregen::FSceneTrackerBase::operator =(const FSceneTrackerWeak & Other)
```

Границы Ctags · строки 197–204

```
199 Объявляет — FScopedUnrealAllocs UnrealAllocs;
200 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
203 Возвращает *this
```

<a id="sym-351355"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 207 · function

```
FSceneTrackerBase<PtrType> & UE::UsdPregen::FSceneTrackerBase::operator =(FSceneTrackerWeak && Other)
```

Границы Ctags · строки 207–214

```
209 Объявляет — FScopedUnrealAllocs UnrealAllocs;
210 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
213 Возвращает *this
```

<a id="sym-351356"></a>

## UE::UsdPregen::FSceneTrackerBase::~FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 217 · function

```
UE::UsdPregen::FSceneTrackerBase::~FSceneTrackerBase()
```

AST · строки 217–221

```
219 Объявляет — FScopedUnrealAllocs UnrealAllocs;
220 Вызывает Impl.Reset()
```

<a id="sym-351357"></a>

## UE::UsdPregen::FSceneTrackerBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 224 · function

```
UE::UsdPregen::FSceneTrackerBase::operator bool() const
```

Границы Ctags · строки 224–231

```
226 Ветка препроцессора — #if USE_USD_SDK
227   Возвращает static_cast<bool>(Internal::ToStrongPtr(Impl->GetInner()))
228   Ветка препроцессора — #else
229     Возвращает false
```

<a id="sym-351358"></a>

## UE::UsdPregen::FSceneTrackerBase::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 235 · function

```
bool UE::UsdPregen::FSceneTrackerBase::operator ==(const FSceneTrackerBase<OtherPtrType> & Other) const
```

AST · строки 235–242

```
237 Ветка препроцессора — #if USE_USD_SDK
238   Возвращает Internal::ToStrongPtr(Impl->GetInner()) == Internal::ToStrongPtr(Other.Impl->GetInner())
239   Ветка препроцессора — #else
240     Возвращает false
```

<a id="sym-351359"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 251 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const PREGEN_NS::SceneTrackerRefPtr & InSceneTracker)
```

AST · строки 251–257

```
253 Объявляет — FScopedUnrealAllocs UnrealAllocs;
254 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(InSceneTracker) )
```

<a id="sym-351360"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 260 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(PREGEN_NS::SceneTrackerRefPtr && InSceneTracker)
```

AST · строки 260–266

```
262 Объявляет — FScopedUnrealAllocs UnrealAllocs;
263 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(InSceneTracker)) )
```

<a id="sym-351361"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 269 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const PREGEN_NS::SceneTrackerWeakPtr & InSceneTracker)
```

AST · строки 269–275

```
271 Объявляет — FScopedUnrealAllocs UnrealAllocs;
272 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(InSceneTracker) )
```

<a id="sym-351362"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 278 · function

```
UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(PREGEN_NS::SceneTrackerWeakPtr && InSceneTracker)
```

AST · строки 278–284

```
280 Объявляет — FScopedUnrealAllocs UnrealAllocs;
281 Записывает в Impl значение MakeUnique<Internal::FSceneTrackerImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(InSceneTracker)) )
```

<a id="sym-351363"></a>

## UE::UsdPregen::FSceneTrackerBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 287 · function

```
UE::UsdPregen::FSceneTrackerBase::operator PtrType&()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 287–290

```
289 Возвращает Impl->GetInner()
```

<a id="sym-351364"></a>

## UE::UsdPregen::FSceneTrackerBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 293 · function

```
UE::UsdPregen::FSceneTrackerBase::operator const PtrType&() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–296

```
295 Возвращает Impl->GetInner()
```

<a id="sym-351365"></a>

## UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 299 · function

```
UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerRefPtr() const
```

Границы Ctags · строки 299–302

```
301 Возвращает Internal::ToStrongPtr(Impl->GetInner())
```

<a id="sym-351366"></a>

## UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerWeakPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 305 · function

```
UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerWeakPtr() const
```

Границы Ctags · строки 305–315

```
307 Если (std::is_same_v<PtrType, PREGEN_NS::SceneTrackerWeakPtr>)
309   Возвращает Impl->GetInner()
311 Иначе
313   Возвращает PREGEN_NS::SceneTrackerWeakPtr{ Impl->GetInner() }
```

<a id="sym-351367"></a>

## UE::UsdPregen::FSceneTrackerBase::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 319 · function

```
FPregenDiscoveryOptions UE::UsdPregen::FSceneTrackerBase::GetOptions() const
```

AST · строки 319–333

```
321 Ветка препроцессора — #if USE_USD_SDK
322   Если (PREGEN_NS::SceneTrackerRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
324     Объявляет — const PREGEN_NS::DiscoveryOptions& Options = Ptr->GetOptions();
325     Возвращает FPregenDiscoveryOptions{ static_cast<EPregenDiscoveryMode>(Options.discoveryMode), UTF8_TO_TCHAR(Options.discoveryPluginName.c_str()) }
332 Возвращает FPregenDiscoveryOptions{}
```

<a id="sym-351368"></a>

## UE::UsdPregen::FSceneTrackerBase::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 336 · function

```
FTargetData UE::UsdPregen::FSceneTrackerBase::GetTargetData(const FTargetUid & TargetId) const
```

AST · строки 336–347

```
338 Ветка препроцессора — #if USE_USD_SDK
339   Если (PREGEN_NS::SceneTrackerRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
341     Объявляет — FScopedUsdAllocs Allocs;
342     Возвращает FTargetData{ Ptr->GetTargetData(TargetId) }
346 Возвращает FTargetData{}
```

<a id="sym-351369"></a>

## UE::UsdPregen::FSceneTrackerBase::HasErrors

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 350 · function

```
bool UE::UsdPregen::FSceneTrackerBase::HasErrors() const
```

AST · строки 350–360

```
352 Ветка препроцессора — #if USE_USD_SDK
353   Если (PREGEN_NS::SceneTrackerRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
355     Возвращает Ptr->HasErrors()
359 Возвращает false
```

<a id="sym-351370"></a>

## UE::UsdPregen::FSceneTrackerBase::SaveDataLayer

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 363 · function

```
bool UE::UsdPregen::FSceneTrackerBase::SaveDataLayer(const FString & Filename) const
```

AST · строки 363–374

```
365 Ветка препроцессора — #if USE_USD_SDK
366   Если (PREGEN_NS::SceneTrackerRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
368     Объявляет — FScopedUsdAllocs Allocs;
369     Возвращает Ptr->SaveDataLayer(TCHAR_TO_UTF8(*Filename))
373 Возвращает false
```

<a id="sym-351371"></a>

## UE::UsdPregen::FSceneTrackerBase::StartTrackingPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 377 · function

```
FTrackedPrim UE::UsdPregen::FSceneTrackerBase::StartTrackingPrim(const UE::FUsdPrim & Prim)
```

AST · строки 377–388

```
379 Ветка препроцессора — #if USE_USD_SDK
380   Если (PREGEN_NS::SceneTrackerRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
382     Объявляет — FScopedUsdAllocs Allocs;
383     Возвращает FTrackedPrim{ Ptr->StartTrackingPrim(Prim) }
387 Возвращает FTrackedPrim{}
```

<a id="sym-351372"></a>

## UE::UsdPregen::FSceneTrackerBase::SetTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 391 · function

```
void UE::UsdPregen::FSceneTrackerBase::SetTargetCreatedCallback(TFunction<void (const UE::FSdfPath &,const FTargetUid &)> Callback)
```

AST · строки 391–411

```
395 Ветка препроцессора — #if USE_USD_SDK
396   Если (PREGEN_NS::SceneTrackerRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
398     Объявляет — auto SharedCallback = MakeShared<TFunction<void(const UE::FSdfPath&, const FTargetUid&)>, ESPMode::ThreadSafe>( MoveTemp(Callback) );
403     Вызывает Ptr->SetTargetCreatedCallback( [SharedCallback](const pxr::SdfPath& Path, const PREGEN_NS::TargetUid& TargetUid) { (*SharedCallback)(UE::FSdfPath{ Path }, FTargetUid{ TargetUid }); } )
```

<a id="sym-351373"></a>

## UE::UsdPregen::FSceneTrackerBase::SetTargetCreatedCallback::__anond62438510102

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 405 · function

```
UE::UsdPregen::FSceneTrackerBase::SetTargetCreatedCallback::__anond62438510102(const pxr::SdfPath& Path, const PREGEN_NS::TargetUid& TargetUid)
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — [SharedCallback]
406 Вызывает (*SharedCallback)(UE::FSdfPath{ Path }, FTargetUid{ TargetUid })
```

<a id="sym-351374"></a>

## UE::UsdPregen::FSceneTrackerBase::RemoveTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/SceneTracker.cpp, строка 414 · function

```
void UE::UsdPregen::FSceneTrackerBase::RemoveTargetCreatedCallback()
```

AST · строки 414–422

```
416 Ветка препроцессора — #if USE_USD_SDK
417   Если (PREGEN_NS::SceneTrackerRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
419     Вызывает Ptr->RemoveTargetCreatedCallback()
```

<a id="sym-351375"></a>

## UE::UsdPregen::Internal::FStoragePluginImpl::FStoragePluginImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 27 · prototype

```
UE::UsdPregen::Internal::FStoragePluginImpl::FStoragePluginImpl()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351376"></a>

## UE::UsdPregen::Internal::FStoragePluginImpl::FStoragePluginImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 29 · function

```
UE::UsdPregen::Internal::FStoragePluginImpl::FStoragePluginImpl(const PtrType & InStorage)
```

AST · строки 29–32

```
30 Инициализирует — : PregenStorage(InStorage)
31 Пустое тело функции.
```

<a id="sym-351377"></a>

## UE::UsdPregen::Internal::FStoragePluginImpl::FStoragePluginImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 34 · function

```
UE::UsdPregen::Internal::FStoragePluginImpl::FStoragePluginImpl(PtrType && InStorage)
```

AST · строки 34–37

```
35 Инициализирует — : PregenStorage(MoveTemp(InStorage))
36 Пустое тело функции.
```

<a id="sym-351378"></a>

## UE::UsdPregen::Internal::FStoragePluginImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 39 · function

```
PtrType & UE::UsdPregen::Internal::FStoragePluginImpl::GetInner()
```

Возвращает результат PregenStorage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–42

```
41 Возвращает PregenStorage.Get()
```

<a id="sym-351379"></a>

## UE::UsdPregen::Internal::FStoragePluginImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 44 · function

```
const PtrType & UE::UsdPregen::Internal::FStoragePluginImpl::GetInner() const
```

Возвращает результат PregenStorage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–47

```
46 Возвращает PregenStorage.Get()
```

<a id="sym-351380"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 55 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase()
```

AST · строки 55–59

```
57 Объявляет — FScopedUnrealAllocs UnrealAllocs;
58 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>()
```

<a id="sym-351381"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 62 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const FStoragePlugin & Other)
```

AST · строки 62–68

```
64 Объявляет — FScopedUnrealAllocs UnrealAllocs;
65 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
```

<a id="sym-351382"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 71 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(FStoragePlugin && Other)
```

AST · строки 71–77

```
73 Объявляет — FScopedUnrealAllocs UnrealAllocs;
74 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
```

<a id="sym-351383"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 80 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const FStoragePluginWeak & Other)
```

AST · строки 80–86

```
82 Объявляет — FScopedUnrealAllocs UnrealAllocs;
83 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
```

<a id="sym-351384"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 89 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(FStoragePluginWeak && Other)
```

AST · строки 89–95

```
91 Объявляет — FScopedUnrealAllocs UnrealAllocs;
92 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
```

<a id="sym-351385"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 98 · function

```
FStoragePluginBase<PtrType> & UE::UsdPregen::FStoragePluginBase::operator =(const FStoragePlugin & Other)
```

Границы Ctags · строки 98–105

```
100 Объявляет — FScopedUnrealAllocs UnrealAllocs;
101 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
104 Возвращает *this
```

<a id="sym-351386"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 108 · function

```
FStoragePluginBase<PtrType> & UE::UsdPregen::FStoragePluginBase::operator =(FStoragePlugin && Other)
```

Границы Ctags · строки 108–115

```
110 Объявляет — FScopedUnrealAllocs UnrealAllocs;
111 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
114 Возвращает *this
```

<a id="sym-351387"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 118 · function

```
FStoragePluginBase<PtrType> & UE::UsdPregen::FStoragePluginBase::operator =(const FStoragePluginWeak & Other)
```

Границы Ctags · строки 118–125

```
120 Объявляет — FScopedUnrealAllocs UnrealAllocs;
121 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
124 Возвращает *this
```

<a id="sym-351388"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 128 · function

```
FStoragePluginBase<PtrType> & UE::UsdPregen::FStoragePluginBase::operator =(FStoragePluginWeak && Other)
```

Границы Ctags · строки 128–135

```
130 Объявляет — FScopedUnrealAllocs UnrealAllocs;
131 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
134 Возвращает *this
```

<a id="sym-351389"></a>

## UE::UsdPregen::FStoragePluginBase::~FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 138 · function

```
UE::UsdPregen::FStoragePluginBase::~FStoragePluginBase()
```

AST · строки 138–142

```
140 Объявляет — FScopedUnrealAllocs UnrealAllocs;
141 Вызывает Impl.Reset()
```

<a id="sym-351390"></a>

## UE::UsdPregen::FStoragePluginBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 145 · function

```
UE::UsdPregen::FStoragePluginBase::operator bool() const
```

Границы Ctags · строки 145–152

```
147 Ветка препроцессора — #if USE_USD_SDK
148   Возвращает static_cast<bool>(Internal::ToStrongPtr(Impl->GetInner()))
149   Ветка препроцессора — #else
150     Возвращает false
```

<a id="sym-351391"></a>

## UE::UsdPregen::FStoragePluginBase::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 156 · function

```
bool UE::UsdPregen::FStoragePluginBase::operator ==(const FStoragePluginBase<OtherPtrType> & Other) const
```

AST · строки 156–163

```
158 Ветка препроцессора — #if USE_USD_SDK
159   Возвращает Internal::ToStrongPtr(Impl->GetInner()) == Internal::ToStrongPtr(Other.Impl->GetInner())
160   Ветка препроцессора — #else
161     Возвращает false
```

<a id="sym-351392"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 172 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const PREGEN_NS::StoragePluginRefPtr & InStorage)
```

AST · строки 172–178

```
174 Объявляет — FScopedUnrealAllocs UnrealAllocs;
175 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(InStorage) )
```

<a id="sym-351393"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 181 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(PREGEN_NS::StoragePluginRefPtr && InStorage)
```

AST · строки 181–187

```
183 Объявляет — FScopedUnrealAllocs UnrealAllocs;
184 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(InStorage)) )
```

<a id="sym-351394"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 190 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const PREGEN_NS::StoragePluginWeakPtr & InStorage)
```

AST · строки 190–196

```
192 Объявляет — FScopedUnrealAllocs UnrealAllocs;
193 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(InStorage) )
```

<a id="sym-351395"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 199 · function

```
UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(PREGEN_NS::StoragePluginWeakPtr && InStorage)
```

AST · строки 199–205

```
201 Объявляет — FScopedUnrealAllocs UnrealAllocs;
202 Записывает в Impl значение MakeUnique<Internal::FStoragePluginImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(InStorage)) )
```

<a id="sym-351396"></a>

## UE::UsdPregen::FStoragePluginBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 208 · function

```
UE::UsdPregen::FStoragePluginBase::operator PtrType&()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 208–211

```
210 Возвращает Impl->GetInner()
```

<a id="sym-351397"></a>

## UE::UsdPregen::FStoragePluginBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 214 · function

```
UE::UsdPregen::FStoragePluginBase::operator const PtrType&() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 214–217

```
216 Возвращает Impl->GetInner()
```

<a id="sym-351398"></a>

## UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 220 · function

```
UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginRefPtr() const
```

Границы Ctags · строки 220–223

```
222 Возвращает Internal::ToStrongPtr(Impl->GetInner())
```

<a id="sym-351399"></a>

## UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginWeakPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 226 · function

```
UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginWeakPtr() const
```

Границы Ctags · строки 226–236

```
228 Если (std::is_same_v<PtrType, PREGEN_NS::StoragePluginWeakPtr>)
230   Возвращает Impl->GetInner()
232 Иначе
234   Возвращает PREGEN_NS::StoragePluginWeakPtr{ Impl->GetInner() }
```

<a id="sym-351400"></a>

## UE::UsdPregen::FStoragePluginBase::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 240 · function

```
bool UE::UsdPregen::FStoragePluginBase::IsValid() const
```

AST · строки 240–247

```
242 Ветка препроцессора — #if USE_USD_SDK
243   Возвращает static_cast<bool>(Internal::ToStrongPtr(Impl->GetInner()))
244   Ветка препроцессора — #else
245     Возвращает false
```

<a id="sym-351401"></a>

## UE::UsdPregen::FStoragePluginBase::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 250 · function

```
bool UE::UsdPregen::FStoragePluginBase::Initialize() const
```

AST · строки 250–260

```
252 Ветка препроцессора — #if USE_USD_SDK
253   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
255     Возвращает Ptr->Initialize()
259 Возвращает false
```

<a id="sym-351402"></a>

## UE::UsdPregen::FStoragePluginBase::Shutdown

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 263 · function

```
bool UE::UsdPregen::FStoragePluginBase::Shutdown() const
```

AST · строки 263–273

```
265 Ветка препроцессора — #if USE_USD_SDK
266   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
268     Возвращает Ptr->Shutdown()
272 Возвращает false
```

<a id="sym-351403"></a>

## UE::UsdPregen::FStoragePluginBase::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 276 · function

```
FManifestLoadResult UE::UsdPregen::FStoragePluginBase::LoadManifestPayload(const FTargetUid & TargetUid) const
```

AST · строки 276–286

```
278 Ветка препроцессора — #if USE_USD_SDK
279   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
281     Возвращает FManifestLoadResult{ Ptr->LoadManifestPayload(TargetUid) }
285 Возвращает FManifestLoadResult{}
```

<a id="sym-351404"></a>

## UE::UsdPregen::FStoragePluginBase::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 289 · function

```
FManifestSaveResult UE::UsdPregen::FStoragePluginBase::StoreManifestPayload(const FTargetUid & TargetUid,const FManifestPayload & Payload) const
```

AST · строки 289–302

```
294 Ветка препроцессора — #if USE_USD_SDK
295   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
297     Возвращает FManifestSaveResult{ Ptr->StoreManifestPayload(TargetUid, Payload) }
301 Возвращает FManifestSaveResult{}
```

<a id="sym-351405"></a>

## UE::UsdPregen::FStoragePluginBase::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 305 · function

```
FManifestSaveResult UE::UsdPregen::FStoragePluginBase::PersistManifestPayload(const FTargetUid & TargetUid) const
```

AST · строки 305–315

```
307 Ветка препроцессора — #if USE_USD_SDK
308   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
310     Возвращает FManifestSaveResult{ Ptr->PersistManifestPayload(TargetUid) }
314 Возвращает FManifestSaveResult{}
```

<a id="sym-351406"></a>

## UE::UsdPregen::FStoragePluginBase::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 318 · function

```
FManifestPayload UE::UsdPregen::FStoragePluginBase::SerializeManifest(const FManifest & Manifest) const
```

AST · строки 318–328

```
320 Ветка препроцессора — #if USE_USD_SDK
321   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
323     Возвращает FManifestPayload{ Ptr->SerializeManifest(Manifest) }
327 Возвращает FManifestPayload{}
```

<a id="sym-351407"></a>

## UE::UsdPregen::FStoragePluginBase::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 331 · function

```
FManifest UE::UsdPregen::FStoragePluginBase::DeserializeManifestPayload(const FManifestPayload & Payload) const
```

AST · строки 331–341

```
333 Ветка препроцессора — #if USE_USD_SDK
334   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
336     Возвращает FManifest{ Ptr->DeserializeManifestPayload(Payload) }
340 Возвращает FManifest{}
```

<a id="sym-351408"></a>

## UE::UsdPregen::FStoragePluginBase::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 344 · function

```
FString UE::UsdPregen::FStoragePluginBase::GetNameForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

AST · строки 344–377

```
350 Ветка препроцессора — #if USE_USD_SDK
351   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
353     Объявляет — FScopedUsdAllocs UsdAllocs;
355     Объявляет — std::vector<const PREGEN_NS::ExtAssetDefinition*> NativeDefinitions;
356     Вызывает NativeDefinitions.reserve(Definitions.Num())
358     Перебор — for (const FExtAssetDefinition& Definition : Definitions)
360       Если (const PREGEN_NS::ExtAssetDefinition* NativeDefinition = Definition)
362         Вызывает NativeDefinitions.push_back(NativeDefinition)
366     Возвращает UTF8_TO_TCHAR( Ptr->GetNameForUAsset( TargetUid, NativeDefinitions, TCHAR_TO_UTF8(*AssetType) ).c_str() )
376 Возвращает FString{}
```

<a id="sym-351409"></a>

## UE::UsdPregen::FStoragePluginBase::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 380 · function

```
FString UE::UsdPregen::FStoragePluginBase::GetPackageSubPathForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

AST · строки 380–413

```
386 Ветка препроцессора — #if USE_USD_SDK
387   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
389     Объявляет — FScopedUsdAllocs UsdAllocs;
391     Объявляет — std::vector<const PREGEN_NS::ExtAssetDefinition*> NativeDefinitions;
392     Вызывает NativeDefinitions.reserve(Definitions.Num())
394     Перебор — for (const FExtAssetDefinition& Definition : Definitions)
396       Если (const PREGEN_NS::ExtAssetDefinition* NativeDefinition = Definition)
398         Вызывает NativeDefinitions.push_back(NativeDefinition)
402     Возвращает UTF8_TO_TCHAR( Ptr->GetPackageSubPathForUAsset( TargetUid, NativeDefinitions, TCHAR_TO_UTF8(*AssetType) ).c_str() )
412 Возвращает FString{}
```

<a id="sym-351410"></a>

## UE::UsdPregen::FStoragePluginBase::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePlugin.cpp, строка 416 · function

```
FString UE::UsdPregen::FStoragePluginBase::GetPathForManifest(const FTargetUid & TargetUid) const
```

AST · строки 416–427

```
418 Ветка препроцессора — #if USE_USD_SDK
419   Если (PREGEN_NS::StoragePluginRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
421     Объявляет — FScopedUsdAllocs UsdAllocs;
422     Возвращает UTF8_TO_TCHAR(Ptr->GetPathForManifest(TargetUid).c_str())
426 Возвращает FString{}
```

<a id="sym-351411"></a>

## UE::UsdPregen::FStoragePluginAdapter::FStoragePluginAdapter

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 22 · function

```
UE::UsdPregen::FStoragePluginAdapter::FStoragePluginAdapter(const TSharedRef<IStoragePlugin,ESPMode::ThreadSafe> & InStoragePlugin)
```

AST · строки 22–27

```
25 Инициализирует — : StoragePlugin(InStoragePlugin)
26 Пустое тело функции.
```

<a id="sym-351412"></a>

## UE::UsdPregen::FStoragePluginAdapter::~FStoragePluginAdapter

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 29 · prototype

```
UE::UsdPregen::FStoragePluginAdapter::~FStoragePluginAdapter()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351413"></a>

## UE::UsdPregen::FStoragePluginAdapter::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 31 · function

```
PREGEN_NS::ManifestLoadResult UE::UsdPregen::FStoragePluginAdapter::LoadManifestPayload(const PREGEN_NS::TargetUid & TargetUid)
```

Возвращает результат StoragePlugin->LoadManifestPayload с аргументами FTargetUid{ TargetUid }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–36

```
35 Возвращает StoragePlugin->LoadManifestPayload(FTargetUid{ TargetUid })
```

<a id="sym-351414"></a>

## UE::UsdPregen::FStoragePluginAdapter::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 38 · function

```
PREGEN_NS::ManifestSaveResult UE::UsdPregen::FStoragePluginAdapter::StoreManifestPayload(const PREGEN_NS::TargetUid & TargetUid,const PREGEN_NS::ManifestPayload & Payload)
```

Возвращает результат StoragePlugin->StoreManifestPayload с аргументами  FTargetUid{ TargetUid }, FManifestPayload{ Payload } . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–47

```
43 Возвращает StoragePlugin->StoreManifestPayload( FTargetUid{ TargetUid }, FManifestPayload{ Payload } )
```

<a id="sym-351415"></a>

## UE::UsdPregen::FStoragePluginAdapter::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 49 · function

```
PREGEN_NS::ManifestSaveResult UE::UsdPregen::FStoragePluginAdapter::PersistManifestPayload(const PREGEN_NS::TargetUid & TargetUid)
```

Возвращает результат StoragePlugin->PersistManifestPayload с аргументами FTargetUid{ TargetUid }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–54

```
53 Возвращает StoragePlugin->PersistManifestPayload(FTargetUid{ TargetUid })
```

<a id="sym-351416"></a>

## UE::UsdPregen::FStoragePluginAdapter::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 56 · function

```
PREGEN_NS::ManifestPayload UE::UsdPregen::FStoragePluginAdapter::SerializeManifest(const PREGEN_NS::Manifest & Manifest)
```

Возвращает результат StoragePlugin->SerializeManifest с аргументами FManifest{ Manifest }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–61

```
60 Возвращает StoragePlugin->SerializeManifest(FManifest{ Manifest })
```

<a id="sym-351417"></a>

## UE::UsdPregen::FStoragePluginAdapter::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 63 · function

```
PREGEN_NS::Manifest UE::UsdPregen::FStoragePluginAdapter::DeserializeManifestPayload(const PREGEN_NS::ManifestPayload & Payload)
```

AST · строки 63–77

```
67 Объявляет — FManifest Result;
69 Объявляет — FScopedUnrealAllocs UnrealAllocs;
70 Записывает в Result значение StoragePlugin->DeserializeManifestPayload(FManifestPayload{ Payload })
74 Объявляет — FScopedUsdAllocs UsdAllocs;
75 Возвращает static_cast<PREGEN_NS::Manifest>(Result)
```

<a id="sym-351418"></a>

## UE::UsdPregen::FStoragePluginAdapter::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 79 · function

```
std::string UE::UsdPregen::FStoragePluginAdapter::GetNameForUAsset(const PREGEN_NS::TargetUid & TargetUid,const std::vector<const PREGEN_NS::ExtAssetDefinition * > & Definitions,const std::string & AssetType)
```

AST · строки 79–108

```
85 Объявляет — FString Result;
87 Объявляет — FScopedUnrealAllocs UnrealAllocs;
89 Объявляет — TArray<FExtAssetDefinition> WrappedDefinitions;
90 Вызывает WrappedDefinitions.Reserve(static_cast<int32>(Definitions.size()))
92 Перебор — for (const PREGEN_NS::ExtAssetDefinition* Definition : Definitions)
94   Вызывает WrappedDefinitions.Add(FExtAssetDefinition{ Definition })
97 Записывает в Result значение StoragePlugin->GetNameForUAsset( FTargetUid{ TargetUid }, WrappedDefinitions, UTF8_TO_TCHAR(AssetType.c_str()) )
105 Объявляет — FScopedUsdAllocs UsdAllocs;
106 Возвращает TCHAR_TO_UTF8(*Result)
```

<a id="sym-351419"></a>

## UE::UsdPregen::FStoragePluginAdapter::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 110 · function

```
std::string UE::UsdPregen::FStoragePluginAdapter::GetPackageSubPathForUAsset(const PREGEN_NS::TargetUid & TargetUid,const std::vector<const PREGEN_NS::ExtAssetDefinition * > & Definitions,const std::string & AssetType)
```

AST · строки 110–139

```
116 Объявляет — FString Result;
118 Объявляет — FScopedUnrealAllocs UnrealAllocs;
120 Объявляет — TArray<FExtAssetDefinition> WrappedDefinitions;
121 Вызывает WrappedDefinitions.Reserve(static_cast<int32>(Definitions.size()))
123 Перебор — for (const PREGEN_NS::ExtAssetDefinition* Definition : Definitions)
125   Вызывает WrappedDefinitions.Add(FExtAssetDefinition{ Definition })
128 Записывает в Result значение StoragePlugin->GetPackageSubPathForUAsset( FTargetUid{ TargetUid }, WrappedDefinitions, UTF8_TO_TCHAR(AssetType.c_str()) )
136 Объявляет — FScopedUsdAllocs UsdAllocs;
137 Возвращает TCHAR_TO_UTF8(*Result)
```

<a id="sym-351420"></a>

## UE::UsdPregen::FStoragePluginAdapter::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 141 · function

```
std::string UE::UsdPregen::FStoragePluginAdapter::GetPathForManifest(const PREGEN_NS::TargetUid & TargetUid)
```

AST · строки 141–155

```
145 Объявляет — FString Result;
147 Объявляет — FScopedUnrealAllocs UnrealAllocs;
148 Записывает в Result значение StoragePlugin->GetPathForManifest(FTargetUid{ TargetUid })
152 Объявляет — FScopedUsdAllocs UsdAllocs;
153 Возвращает TCHAR_TO_UTF8(*Result)
```

<a id="sym-351421"></a>

## UE::UsdPregen::MakeStoragePluginAdapter

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginAdapter.cpp, строка 157 · function

```
PREGEN_NS::StoragePluginRefPtr UE::UsdPregen::MakeStoragePluginAdapter(const TSharedRef<IStoragePlugin,ESPMode::ThreadSafe> & InStoragePlugin)
```

AST · строки 157–163

```
161 Объявляет — FScopedUsdAllocs UsdAllocs;
162 Возвращает PREGEN_NS::StoragePluginRefPtr{ new FStoragePluginAdapter{ InStoragePlugin } }
```

<a id="sym-351422"></a>

## UE::UsdPregen::__anon72071eb40111::ToNativeOptions

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 21 · function

```
PREGEN_NS::StorageOptions UE::UsdPregen::__anon72071eb40111::ToNativeOptions(const FPregenStorageOptions & Options)
```

AST · строки 21–28

```
23 Объявляет — PREGEN_NS::StorageOptions NativeOptions;
24 Записывает в NativeOptions.storagePluginName значение TCHAR_TO_UTF8(*Options.StoragePluginName)
25 Записывает в NativeOptions.manifestDir значение TCHAR_TO_UTF8(*Options.ManifestDir)
26 Записывает в NativeOptions.packageSubPathTemplate значение TCHAR_TO_UTF8(*Options.PackageSubPathTemplate)
27 Возвращает NativeOptions
```

<a id="sym-351423"></a>

## UE::UsdPregen::__anon72071eb40111::ToWrappedOptions

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 30 · function

```
FPregenStorageOptions UE::UsdPregen::__anon72071eb40111::ToWrappedOptions(const PREGEN_NS::StorageOptions & NativeOptions)
```

AST · строки 30–37

```
32 Объявляет — FPregenStorageOptions Options;
33 Записывает в Options.StoragePluginName значение UTF8_TO_TCHAR(NativeOptions.storagePluginName.c_str())
34 Записывает в Options.ManifestDir значение UTF8_TO_TCHAR(NativeOptions.manifestDir.c_str())
35 Записывает в Options.PackageSubPathTemplate значение UTF8_TO_TCHAR(NativeOptions.packageSubPathTemplate.c_str())
36 Возвращает Options
```

<a id="sym-351424"></a>

## UE::UsdPregen::FStoragePluginRegistry::FStoragePluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 40 · function

```
UE::UsdPregen::FStoragePluginRegistry::FStoragePluginRegistry(PREGEN_NS::StoragePluginRegistry * InRegistry)
```

AST · строки 40–43

```
41 Инициализирует — : PregenRegistry(InRegistry)
42 Пустое тело функции.
```

<a id="sym-351425"></a>

## UE::UsdPregen::FStoragePluginRegistry::operator PREGEN_NS::StoragePluginRegistry*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 45 · function

```
UE::UsdPregen::FStoragePluginRegistry::operator PREGEN_NS::StoragePluginRegistry*()
```

Границы Ctags · строки 45–48

```
47 Возвращает PregenRegistry
```

<a id="sym-351426"></a>

## UE::UsdPregen::FStoragePluginRegistry::operator const PREGEN_NS::StoragePluginRegistry*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 50 · function

```
UE::UsdPregen::FStoragePluginRegistry::operator const PREGEN_NS::StoragePluginRegistry*() const
```

Границы Ctags · строки 50–53

```
52 Возвращает PregenRegistry
```

<a id="sym-351427"></a>

## UE::UsdPregen::FStoragePluginRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 57 · function

```
FStoragePluginRegistry UE::UsdPregen::FStoragePluginRegistry::GetInstance()
```

AST · строки 57–65

```
59 Ветка препроцессора — #if USE_USD_SDK
60   Объявляет — FScopedUsdAllocs UsdAllocs;
61   Возвращает FStoragePluginRegistry{ &PREGEN_NS::StoragePluginRegistry::GetInstance() }
62   Ветка препроцессора — #else
63     Возвращает FStoragePluginRegistry{}
```

<a id="sym-351428"></a>

## UE::UsdPregen::FStoragePluginRegistry::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 67 · function

```
bool UE::UsdPregen::FStoragePluginRegistry::RegisterFactory(const FString & Name,FCreateStoragePluginFunction Factory)
```

AST · строки 67–103

```
72 Ветка препроцессора — #if USE_USD_SDK
73   Если (!PregenRegistry)
75     Возвращает false
78   Объявляет — FScopedUsdAllocs UsdAllocs;
80   Объявляет — TSharedRef<FCreateStoragePluginFunction, ESPMode::ThreadSafe> SharedFactory = MakeShared<FCreateStoragePluginFunction, ESPMode::ThreadSafe>(MoveTemp(Factory));
83   Возвращает PregenRegistry->RegisterFactory( TCHAR_TO_UTF8(*Name), [SharedFactory](const PREGEN_NS::StorageOptions& NativeOptions) -> PREGEN_NS::StoragePlugin* { // The native registry invokes us with native-allocator // scope; flip back to Unreal allocs while we run the // user's factory and build the adapter wrapper, then // switch back to native to return the raw pointer. TSharedRef<IStoragePlugin, ESPMode::ThreadSafe> StoragePlugin = [&]() { FScopedUnrealAllocs UnrealAllocs; return (*SharedFactory)(ToWrappedOptions(NativeOptions)); }(); FScopedUsdAllocs UsdAllocs; return new FStoragePluginAdapter{ StoragePlugin }; } )
100   Ветка препроцессора — #else
101     Возвращает false
```

<a id="sym-351429"></a>

## UE::UsdPregen::FStoragePluginRegistry::RegisterFactory::__anon72071eb40202

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 86 · function

```
PREGEN_NS::StoragePlugin * UE::UsdPregen::FStoragePluginRegistry::RegisterFactory::__anon72071eb40202(const PREGEN_NS::StorageOptions& NativeOptions)
```

Лямбда AST · строки 86–98

```
85 Захват лямбды — [SharedFactory]
91 Объявляет — TSharedRef<IStoragePlugin, ESPMode::ThreadSafe> StoragePlugin = [&]() { FScopedUnrealAllocs UnrealAllocs; return (*SharedFactory)(ToWrappedOptions(NativeOptions)); }();
96 Объявляет — FScopedUsdAllocs UsdAllocs;
97 Возвращает new FStoragePluginAdapter{ StoragePlugin }
```

<a id="sym-351430"></a>

## UE::UsdPregen::FStoragePluginRegistry::RegisterFactory::__anon72071eb40202::__anon72071eb40302

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 92 · function

```
UE::UsdPregen::FStoragePluginRegistry::RegisterFactory::__anon72071eb40202::__anon72071eb40302()
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [&]
93 Объявляет — FScopedUnrealAllocs UnrealAllocs;
94 Возвращает (*SharedFactory)(ToWrappedOptions(NativeOptions))
```

<a id="sym-351431"></a>

## UE::UsdPregen::FStoragePluginRegistry::Create

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/StoragePluginRegistry.cpp, строка 105 · function

```
FStoragePlugin UE::UsdPregen::FStoragePluginRegistry::Create(const FPregenStorageOptions & Options) const
```

AST · строки 105–120

```
109 Ветка препроцессора — #if USE_USD_SDK
110   Если (!PregenRegistry)
112     Возвращает FStoragePlugin{}
115   Объявляет — FScopedUsdAllocs UsdAllocs;
116   Возвращает FStoragePlugin{ PregenRegistry->Create(ToNativeOptions(Options)) }
117   Ветка препроцессора — #else
118     Возвращает FStoragePlugin{}
```

<a id="sym-351432"></a>

## UE::UsdPregen::Internal::FTargetUidImpl::FTargetUidImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 40 · prototype

```
UE::UsdPregen::Internal::FTargetUidImpl::FTargetUidImpl()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351433"></a>

## UE::UsdPregen::Internal::FTargetUidImpl::FTargetUidImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 43 · function

```
UE::UsdPregen::Internal::FTargetUidImpl::FTargetUidImpl(const PREGEN_NS::TargetUid & InTargetUid)
```

AST · строки 43–46

```
44 Инициализирует — : PregenTargetUid(InTargetUid)
45 Пустое тело функции.
```

<a id="sym-351434"></a>

## UE::UsdPregen::Internal::FTargetUidImpl::FTargetUidImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 48 · function

```
UE::UsdPregen::Internal::FTargetUidImpl::FTargetUidImpl(PREGEN_NS::TargetUid && InTargetUid)
```

AST · строки 48–51

```
49 Инициализирует — : PregenTargetUid(MoveTemp(InTargetUid))
50 Пустое тело функции.
```

<a id="sym-351435"></a>

## UE::UsdPregen::Internal::FTargetDefinitionEntryImpl::FTargetDefinitionEntryImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 60 · prototype

```
UE::UsdPregen::Internal::FTargetDefinitionEntryImpl::FTargetDefinitionEntryImpl()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351436"></a>

## UE::UsdPregen::Internal::FTargetDefinitionEntryImpl::FTargetDefinitionEntryImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 63 · function

```
UE::UsdPregen::Internal::FTargetDefinitionEntryImpl::FTargetDefinitionEntryImpl(const PREGEN_NS::TargetDefinitionEntry & InTargetDefinitionEntry)
```

AST · строки 63–66

```
64 Инициализирует — : PregenTargetDefinitionEntry(InTargetDefinitionEntry)
65 Пустое тело функции.
```

<a id="sym-351437"></a>

## UE::UsdPregen::Internal::FTargetDefinitionEntryImpl::FTargetDefinitionEntryImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 68 · function

```
UE::UsdPregen::Internal::FTargetDefinitionEntryImpl::FTargetDefinitionEntryImpl(PREGEN_NS::TargetDefinitionEntry && InTargetDefinitionEntry)
```

AST · строки 68–71

```
69 Инициализирует — : PregenTargetDefinitionEntry(MoveTemp(InTargetDefinitionEntry))
70 Пустое тело функции.
```

<a id="sym-351438"></a>

## UE::UsdPregen::Internal::FTargetDataImpl::FTargetDataImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 81 · prototype

```
UE::UsdPregen::Internal::FTargetDataImpl::FTargetDataImpl()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351439"></a>

## UE::UsdPregen::Internal::FTargetDataImpl::FTargetDataImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 83 · function

```
UE::UsdPregen::Internal::FTargetDataImpl::FTargetDataImpl(const PtrType & InTargetData)
```

AST · строки 83–86

```
84 Инициализирует — : PregenTargetData(InTargetData)
85 Пустое тело функции.
```

<a id="sym-351440"></a>

## UE::UsdPregen::Internal::FTargetDataImpl::FTargetDataImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 88 · function

```
UE::UsdPregen::Internal::FTargetDataImpl::FTargetDataImpl(PtrType && InTargetData)
```

AST · строки 88–91

```
89 Инициализирует — : PregenTargetData(MoveTemp(InTargetData))
90 Пустое тело функции.
```

<a id="sym-351441"></a>

## UE::UsdPregen::Internal::FTargetDataImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 93 · function

```
PtrType & UE::UsdPregen::Internal::FTargetDataImpl::GetInner()
```

Возвращает результат PregenTargetData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–96

```
95 Возвращает PregenTargetData.Get()
```

<a id="sym-351442"></a>

## UE::UsdPregen::Internal::FTargetDataImpl::GetInner

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 98 · function

```
const PtrType & UE::UsdPregen::Internal::FTargetDataImpl::GetInner() const
```

Возвращает результат PregenTargetData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–101

```
100 Возвращает PregenTargetData.Get()
```

<a id="sym-351443"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 108 · function

```
UE::UsdPregen::FTargetUid::FTargetUid()
```

AST · строки 108–112

```
110 Объявляет — FScopedUnrealAllocs UnrealAllocs;
111 Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>()
```

<a id="sym-351444"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 114 · function

```
UE::UsdPregen::FTargetUid::FTargetUid(const FTargetUid & Other)
```

AST · строки 114–120

```
116 Ветка препроцессора — #if USE_USD_SDK
117   Объявляет — FScopedUnrealAllocs UnrealAllocs;
118   Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(Other.Impl->PregenTargetUid.Get())
```

<a id="sym-351445"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 122 · prototype

```
UE::UsdPregen::FTargetUid::FTargetUid(FTargetUid && Other)
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351446"></a>

## UE::UsdPregen::FTargetUid::~FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 124 · function

```
UE::UsdPregen::FTargetUid::~FTargetUid()
```

AST · строки 124–128

```
126 Объявляет — FScopedUnrealAllocs UnrealAllocs;
127 Вызывает Impl.Reset()
```

<a id="sym-351447"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 130 · function

```
FTargetUid & UE::UsdPregen::FTargetUid::operator =(const FTargetUid & Other)
```

Границы Ctags · строки 130–137

```
132 Ветка препроцессора — #if USE_USD_SDK
133   Объявляет — FScopedUnrealAllocs UnrealAllocs;
134   Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(Other.Impl->PregenTargetUid.Get())
136 Возвращает *this
```

<a id="sym-351448"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 139 · function

```
FTargetUid & UE::UsdPregen::FTargetUid::operator =(FTargetUid && Other)
```

Границы Ctags · строки 139–144

```
141 Объявляет — FScopedUnrealAllocs UnrealAllocs;
142 Записывает в Impl значение MoveTemp(Other.Impl)
143 Возвращает *this
```

<a id="sym-351449"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 146 · function

```
UE::UsdPregen::FTargetUid::FTargetUid(const FString & DefinitionUid)
```

AST · строки 146–161

```
148 Ветка препроцессора — #if USE_USD_SDK
149   Объявляет — PREGEN_NS::TargetUid NativeTargetUid;
151   Объявляет — FScopedUsdAllocs UsdAllocs;
152   Записывает в NativeTargetUid значение PREGEN_NS::TargetUid{ TCHAR_TO_UTF8(*DefinitionUid) }
155   Объявляет — FScopedUnrealAllocs UnrealAllocs;
156   Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(MoveTemp(NativeTargetUid))
157   Ветка препроцессора — #else
158     Объявляет — FScopedUnrealAllocs UnrealAllocs;
159     Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>()
```

<a id="sym-351450"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 163 · function

```
UE::UsdPregen::FTargetUid::FTargetUid(const FString & DefinitionUid,const FString & PermutationUid)
```

AST · строки 163–182

```
165 Ветка препроцессора — #if USE_USD_SDK
167   Объявляет — PREGEN_NS::TargetUid NativeTargetUid;
169   Объявляет — FScopedUsdAllocs UsdAllocs;
170   Записывает в NativeTargetUid значение PREGEN_NS::TargetUid{ TCHAR_TO_UTF8(*DefinitionUid), TCHAR_TO_UTF8(*PermutationUid) }
176   Объявляет — FScopedUnrealAllocs UnrealAllocs;
177   Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(MoveTemp(NativeTargetUid))
178   Ветка препроцессора — #else
179     Объявляет — FScopedUnrealAllocs UnrealAllocs;
180     Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>()
```

<a id="sym-351451"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 185 · function

```
UE::UsdPregen::FTargetUid::FTargetUid(const PREGEN_NS::TargetUid & InTargetUid)
```

AST · строки 185–189

```
187 Объявляет — FScopedUnrealAllocs UnrealAllocs;
188 Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(InTargetUid)
```

<a id="sym-351452"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 191 · function

```
UE::UsdPregen::FTargetUid::FTargetUid(PREGEN_NS::TargetUid && InTargetUid)
```

AST · строки 191–195

```
193 Объявляет — FScopedUnrealAllocs UnrealAllocs;
194 Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(MoveTemp(InTargetUid))
```

<a id="sym-351453"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 197 · function

```
FTargetUid & UE::UsdPregen::FTargetUid::operator =(const PREGEN_NS::TargetUid & InTargetUid)
```

Границы Ctags · строки 197–202

```
199 Объявляет — FScopedUnrealAllocs UnrealAllocs;
200 Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(InTargetUid)
201 Возвращает *this
```

<a id="sym-351454"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 204 · function

```
FTargetUid & UE::UsdPregen::FTargetUid::operator =(PREGEN_NS::TargetUid && InTargetUid)
```

Границы Ctags · строки 204–209

```
206 Объявляет — FScopedUnrealAllocs UnrealAllocs;
207 Записывает в Impl значение MakeUnique<Internal::FTargetUidImpl>(MoveTemp(InTargetUid))
208 Возвращает *this
```

<a id="sym-351455"></a>

## UE::UsdPregen::FTargetUid::operator PREGEN_NS::TargetUid&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 211 · function

```
UE::UsdPregen::FTargetUid::operator PREGEN_NS::TargetUid&()
```

Возвращает результат Impl->PregenTargetUid.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 211–214

```
213 Возвращает Impl->PregenTargetUid.Get()
```

<a id="sym-351456"></a>

## UE::UsdPregen::FTargetUid::operator const PREGEN_NS::TargetUid&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 216 · function

```
UE::UsdPregen::FTargetUid::operator const PREGEN_NS::TargetUid&() const
```

Возвращает результат Impl->PregenTargetUid.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–219

```
218 Возвращает Impl->PregenTargetUid.Get()
```

<a id="sym-351457"></a>

## UE::UsdPregen::FTargetUid::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 222 · function

```
bool UE::UsdPregen::FTargetUid::operator ==(const FTargetUid & Other) const
```

AST · строки 222–229

```
224 Ветка препроцессора — #if USE_USD_SDK
225   Возвращает Impl->PregenTargetUid.Get() == Other.Impl->PregenTargetUid.Get()
226   Ветка препроцессора — #else
227     Возвращает false
```

<a id="sym-351458"></a>

## UE::UsdPregen::FTargetUid::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 231 · function

```
bool UE::UsdPregen::FTargetUid::operator !=(const FTargetUid & Other) const
```

AST · строки 231–234

```
233 Возвращает !(*this == Other)
```

<a id="sym-351459"></a>

## UE::UsdPregen::FTargetUid::operator <

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 236 · function

```
bool UE::UsdPregen::FTargetUid::operator <(const FTargetUid & Other) const
```

AST · строки 236–243

```
238 Ветка препроцессора — #if USE_USD_SDK
239   Возвращает Impl->PregenTargetUid.Get() < Other.Impl->PregenTargetUid.Get()
240   Ветка препроцессора — #else
241     Возвращает false
```

<a id="sym-351460"></a>

## UE::UsdPregen::FTargetUid::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 245 · function

```
UE::UsdPregen::FTargetUid::operator bool() const
```

Границы Ctags · строки 245–252

```
247 Ветка препроцессора — #if USE_USD_SDK
248   Возвращает static_cast<bool>(Impl->PregenTargetUid.Get())
249   Ветка препроцессора — #else
250     Возвращает false
```

<a id="sym-351461"></a>

## UE::UsdPregen::FTargetUid::GetDefinitionUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 254 · function

```
FString UE::UsdPregen::FTargetUid::GetDefinitionUid() const
```

AST · строки 254–261

```
256 Ветка препроцессора — #if USE_USD_SDK
257   Возвращает UTF8_TO_TCHAR(Impl->PregenTargetUid.Get().GetDefinitionUid().c_str())
258   Ветка препроцессора — #else
259     Возвращает FString()
```

<a id="sym-351462"></a>

## UE::UsdPregen::FTargetUid::GetPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 263 · function

```
FString UE::UsdPregen::FTargetUid::GetPermutationUid() const
```

AST · строки 263–270

```
265 Ветка препроцессора — #if USE_USD_SDK
266   Возвращает UTF8_TO_TCHAR(Impl->PregenTargetUid.Get().GetPermutationUid().c_str())
267   Ветка препроцессора — #else
268     Возвращает FString()
```

<a id="sym-351463"></a>

## UE::UsdPregen::FTargetUid::HasPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 272 · function

```
bool UE::UsdPregen::FTargetUid::HasPermutationUid() const
```

AST · строки 272–279

```
274 Ветка препроцессора — #if USE_USD_SDK
275   Возвращает Impl->PregenTargetUid.Get().HasPermutationUid()
276   Ветка препроцессора — #else
277     Возвращает false
```

<a id="sym-351464"></a>

## UE::UsdPregen::FTargetUid::GetString

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 281 · function

```
FString UE::UsdPregen::FTargetUid::GetString() const
```

AST · строки 281–288

```
283 Ветка препроцессора — #if USE_USD_SDK
284   Возвращает UTF8_TO_TCHAR(Impl->PregenTargetUid.Get().GetString().c_str())
285   Ветка препроцессора — #else
286     Возвращает FString()
```

<a id="sym-351465"></a>

## UE::UsdPregen::FTargetUid::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 290 · function

```
bool UE::UsdPregen::FTargetUid::IsValid() const
```

AST · строки 290–297

```
292 Ветка препроцессора — #if USE_USD_SDK
293   Возвращает Impl->PregenTargetUid.Get().IsValid()
294   Ветка препроцессора — #else
295     Возвращает false
```

<a id="sym-351466"></a>

## UE::UsdPregen::GetTypeHash

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 299 · function

```
uint32 UE::UsdPregen::GetTypeHash(const FTargetUid & TargetUid)
```

AST · строки 299–309

```
301 Объявляет — uint32 Hash = GetTypeHash(TargetUid.GetDefinitionUid());
303 Если (TargetUid.HasPermutationUid())
305   Записывает в Hash значение HashCombine(Hash, GetTypeHash(TargetUid.GetPermutationUid()))
308 Возвращает Hash
```

<a id="sym-351467"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 311 · function

```
UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry()
```

AST · строки 311–315

```
313 Объявляет — FScopedUnrealAllocs UnrealAllocs;
314 Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>()
```

<a id="sym-351468"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 317 · function

```
UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(const FTargetDefinitionEntry & Other)
```

AST · строки 317–323

```
319 Ветка препроцессора — #if USE_USD_SDK
320   Объявляет — FScopedUnrealAllocs UnrealAllocs;
321   Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>(Other.Impl->PregenTargetDefinitionEntry.Get())
```

<a id="sym-351469"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 325 · prototype

```
UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(FTargetDefinitionEntry && Other)
```

Явное объявление · строки 325–325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351470"></a>

## UE::UsdPregen::FTargetDefinitionEntry::~FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 327 · function

```
UE::UsdPregen::FTargetDefinitionEntry::~FTargetDefinitionEntry()
```

AST · строки 327–331

```
329 Объявляет — FScopedUnrealAllocs UnrealAllocs;
330 Вызывает Impl.Reset()
```

<a id="sym-351471"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 333 · function

```
FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(const FTargetDefinitionEntry & Other)
```

Границы Ctags · строки 333–340

```
335 Ветка препроцессора — #if USE_USD_SDK
336   Объявляет — FScopedUnrealAllocs UnrealAllocs;
337   Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>(Other.Impl->PregenTargetDefinitionEntry.Get())
339 Возвращает *this
```

<a id="sym-351472"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 342 · function

```
FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(FTargetDefinitionEntry && Other)
```

Границы Ctags · строки 342–347

```
344 Объявляет — FScopedUnrealAllocs UnrealAllocs;
345 Записывает в Impl значение MoveTemp(Other.Impl)
346 Возвращает *this
```

<a id="sym-351473"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 349 · function

```
UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(const FString & DefinitionUid,const UE::FSdfPath & ScenePath)
```

AST · строки 349–365

```
351 Ветка препроцессора — #if USE_USD_SDK
353   Объявляет — PREGEN_NS::TargetDefinitionEntry NativeTargetDefinitionEntry;
355   Объявляет — FScopedUsdAllocs UsdAllocs;
356   Записывает в NativeTargetDefinitionEntry значение PREGEN_NS::TargetDefinitionEntry{ TCHAR_TO_UTF8(*DefinitionUid), ScenePath }
359   Объявляет — FScopedUnrealAllocs UnrealAllocs;
360   Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>(NativeTargetDefinitionEntry)
361   Ветка препроцессора — #else
362     Объявляет — FScopedUnrealAllocs UnrealAllocs;
363     Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>()
```

<a id="sym-351474"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 368 · function

```
UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(const PREGEN_NS::TargetDefinitionEntry & InTargetDefinitionEntry)
```

AST · строки 368–372

```
370 Объявляет — FScopedUnrealAllocs UnrealAllocs;
371 Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>(InTargetDefinitionEntry)
```

<a id="sym-351475"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 374 · function

```
UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(PREGEN_NS::TargetDefinitionEntry && InTargetDefinitionEntry)
```

AST · строки 374–378

```
376 Объявляет — FScopedUnrealAllocs UnrealAllocs;
377 Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>(MoveTemp(InTargetDefinitionEntry))
```

<a id="sym-351476"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 380 · function

```
FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(const PREGEN_NS::TargetDefinitionEntry & InTargetDefinitionEntry)
```

Границы Ctags · строки 380–385

```
382 Объявляет — FScopedUnrealAllocs UnrealAllocs;
383 Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>(InTargetDefinitionEntry)
384 Возвращает *this
```

<a id="sym-351477"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 387 · function

```
FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(PREGEN_NS::TargetDefinitionEntry && InTargetDefinitionEntry)
```

Границы Ctags · строки 387–392

```
389 Объявляет — FScopedUnrealAllocs UnrealAllocs;
390 Записывает в Impl значение MakeUnique<Internal::FTargetDefinitionEntryImpl>(MoveTemp(InTargetDefinitionEntry))
391 Возвращает *this
```

<a id="sym-351478"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator PREGEN_NS::TargetDefinitionEntry&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 394 · function

```
UE::UsdPregen::FTargetDefinitionEntry::operator PREGEN_NS::TargetDefinitionEntry&()
```

Возвращает результат Impl->PregenTargetDefinitionEntry.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 394–397

```
396 Возвращает Impl->PregenTargetDefinitionEntry.Get()
```

<a id="sym-351479"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator const PREGEN_NS::TargetDefinitionEntry&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 399 · function

```
UE::UsdPregen::FTargetDefinitionEntry::operator const PREGEN_NS::TargetDefinitionEntry&() const
```

Возвращает результат Impl->PregenTargetDefinitionEntry.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 399–402

```
401 Возвращает Impl->PregenTargetDefinitionEntry.Get()
```

<a id="sym-351480"></a>

## UE::UsdPregen::FTargetDefinitionEntry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 405 · function

```
FExtAssetDefinition UE::UsdPregen::FTargetDefinitionEntry::GetDefinition() const
```

AST · строки 405–415

```
407 Ветка препроцессора — #if USE_USD_SDK
408   Если (const PREGEN_NS::ExtAssetDefinition* Definition = Impl->PregenTargetDefinitionEntry.Get().GetDefinition())
410     Возвращает FExtAssetDefinition{ Definition }
414 Возвращает FExtAssetDefinition{}
```

<a id="sym-351481"></a>

## UE::UsdPregen::FTargetDefinitionEntry::GetScenePath

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 417 · function

```
UE::FSdfPath UE::UsdPregen::FTargetDefinitionEntry::GetScenePath() const
```

AST · строки 417–424

```
419 Ветка препроцессора — #if USE_USD_SDK
420   Возвращает UE::FSdfPath{ Impl->PregenTargetDefinitionEntry.Get().GetScenePath() }
421   Ветка препроцессора — #else
422     Возвращает UE::FSdfPath{}
```

<a id="sym-351482"></a>

## UE::UsdPregen::FTargetDefinitionEntry::GetPermutationOps

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 426 · function

```
TArray<FPermutationOp> UE::UsdPregen::FTargetDefinitionEntry::GetPermutationOps() const
```

AST · строки 426–458

```
428 Объявляет — TArray<FPermutationOp> Result;
430 Ветка препроцессора — #if USE_USD_SDK
431   Объявляет — FScopedUsdAllocs UsdAllocs;
433   Объявляет — const PREGEN_NS::PermutationOpVector& Ops = Impl->PregenTargetDefinitionEntry.Get().GetPermutationOps();
435   Вызывает Result.Reserve(static_cast<int32>(Ops.size()))
437   Перебор — for (const PREGEN_NS::PermutationOpRefPtr& Op : Ops)
439     Объявляет — const PREGEN_NS::internal::util::SerializedOp Serialized = PREGEN_NS::internal::util::ToSerializedOp(Op);
441     Объявляет — FPermutationOp Wrapped;
442     Записывает в Wrapped.TypeName значение UTF8_TO_TCHAR(Serialized.typeName.c_str())
443     Вызывает Wrapped.Opargs.Reserve(static_cast<int32>(Serialized.args.size()))
444     Перебор — for (const PREGEN_NS::internal::util::SerializedOpArg& Arg : Serialized.args)
446       Объявляет — FPermutationOpArg WrappedArg;
447       Записывает в WrappedArg.Name значение UTF8_TO_TCHAR(Arg.name.c_str())
448       Записывает в WrappedArg.TypeName значение UTF8_TO_TCHAR(Arg.typeName.c_str())
449       Записывает в WrappedArg.Value значение UTF8_TO_TCHAR(Arg.value.c_str())
450       Вызывает Wrapped.Opargs.Add(MoveTemp(WrappedArg))
453     Вызывает Result.Add(MoveTemp(Wrapped))
457 Возвращает Result
```

<a id="sym-351483"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 461 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase()
```

AST · строки 461–465

```
463 Объявляет — FScopedUnrealAllocs UnrealAllocs;
464 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>()
```

<a id="sym-351484"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 468 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(const FTargetData & Other)
```

AST · строки 468–474

```
470 Объявляет — FScopedUnrealAllocs UnrealAllocs;
471 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
```

<a id="sym-351485"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 477 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(FTargetData && Other)
```

AST · строки 477–483

```
479 Объявляет — FScopedUnrealAllocs UnrealAllocs;
480 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
```

<a id="sym-351486"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 486 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(const FTargetDataWeak & Other)
```

AST · строки 486–492

```
488 Объявляет — FScopedUnrealAllocs UnrealAllocs;
489 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
```

<a id="sym-351487"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 495 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(FTargetDataWeak && Other)
```

AST · строки 495–501

```
497 Объявляет — FScopedUnrealAllocs UnrealAllocs;
498 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
```

<a id="sym-351488"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 504 · function

```
FTargetDataBase<PtrType> & UE::UsdPregen::FTargetDataBase::operator =(const FTargetData & Other)
```

Границы Ctags · строки 504–511

```
506 Объявляет — FScopedUnrealAllocs UnrealAllocs;
507 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
510 Возвращает *this
```

<a id="sym-351489"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 514 · function

```
FTargetDataBase<PtrType> & UE::UsdPregen::FTargetDataBase::operator =(FTargetData && Other)
```

Границы Ctags · строки 514–521

```
516 Объявляет — FScopedUnrealAllocs UnrealAllocs;
517 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
520 Возвращает *this
```

<a id="sym-351490"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 524 · function

```
FTargetDataBase<PtrType> & UE::UsdPregen::FTargetDataBase::operator =(const FTargetDataWeak & Other)
```

Границы Ctags · строки 524–531

```
526 Объявляет — FScopedUnrealAllocs UnrealAllocs;
527 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(Other.Impl->GetInner()) )
530 Возвращает *this
```

<a id="sym-351491"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 534 · function

```
FTargetDataBase<PtrType> & UE::UsdPregen::FTargetDataBase::operator =(FTargetDataWeak && Other)
```

Границы Ctags · строки 534–541

```
536 Объявляет — FScopedUnrealAllocs UnrealAllocs;
537 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(Other.Impl->GetInner())) )
540 Возвращает *this
```

<a id="sym-351492"></a>

## UE::UsdPregen::FTargetDataBase::~FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 544 · function

```
UE::UsdPregen::FTargetDataBase::~FTargetDataBase()
```

AST · строки 544–548

```
546 Объявляет — FScopedUnrealAllocs UnrealAllocs;
547 Вызывает Impl.Reset()
```

<a id="sym-351493"></a>

## UE::UsdPregen::FTargetDataBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 551 · function

```
UE::UsdPregen::FTargetDataBase::operator bool() const
```

Границы Ctags · строки 551–558

```
553 Ветка препроцессора — #if USE_USD_SDK
554   Возвращает static_cast<bool>(Internal::ToStrongPtr(Impl->GetInner()))
555   Ветка препроцессора — #else
556     Возвращает false
```

<a id="sym-351494"></a>

## UE::UsdPregen::FTargetDataBase::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 562 · function

```
bool UE::UsdPregen::FTargetDataBase::operator ==(const FTargetDataBase<OtherPtrType> & Other) const
```

AST · строки 562–569

```
564 Ветка препроцессора — #if USE_USD_SDK
565   Возвращает Internal::ToStrongPtr(Impl->GetInner()) == Internal::ToStrongPtr(Other.Impl->GetInner())
566   Ветка препроцессора — #else
567     Возвращает false
```

<a id="sym-351495"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 578 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(const PREGEN_NS::TargetDataRefPtr & InTargetData)
```

AST · строки 578–584

```
580 Объявляет — FScopedUnrealAllocs UnrealAllocs;
581 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(InTargetData) )
```

<a id="sym-351496"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 587 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(PREGEN_NS::TargetDataRefPtr && InTargetData)
```

AST · строки 587–593

```
589 Объявляет — FScopedUnrealAllocs UnrealAllocs;
590 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(InTargetData)) )
```

<a id="sym-351497"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 596 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(const PREGEN_NS::TargetDataWeakPtr & InTargetData)
```

AST · строки 596–602

```
598 Объявляет — FScopedUnrealAllocs UnrealAllocs;
599 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(InTargetData) )
```

<a id="sym-351498"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 605 · function

```
UE::UsdPregen::FTargetDataBase::FTargetDataBase(PREGEN_NS::TargetDataWeakPtr && InTargetData)
```

AST · строки 605–611

```
607 Объявляет — FScopedUnrealAllocs UnrealAllocs;
608 Записывает в Impl значение MakeUnique<Internal::FTargetDataImpl<PtrType>>( Internal::ConvertPtr<PtrType>(MoveTemp(InTargetData)) )
```

<a id="sym-351499"></a>

## UE::UsdPregen::FTargetDataBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 614 · function

```
UE::UsdPregen::FTargetDataBase::operator PtrType&()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 614–617

```
616 Возвращает Impl->GetInner()
```

<a id="sym-351500"></a>

## UE::UsdPregen::FTargetDataBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 620 · function

```
UE::UsdPregen::FTargetDataBase::operator const PtrType&() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 620–623

```
622 Возвращает Impl->GetInner()
```

<a id="sym-351501"></a>

## UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 626 · function

```
UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataRefPtr() const
```

Границы Ctags · строки 626–629

```
628 Возвращает Internal::ToStrongPtr(Impl->GetInner())
```

<a id="sym-351502"></a>

## UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataWeakPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 632 · function

```
UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataWeakPtr() const
```

Границы Ctags · строки 632–642

```
634 Если (std::is_same_v<PtrType, PREGEN_NS::TargetDataWeakPtr>)
636   Возвращает Impl->GetInner()
638 Иначе
640   Возвращает PREGEN_NS::TargetDataWeakPtr{ Impl->GetInner() }
```

<a id="sym-351503"></a>

## UE::UsdPregen::FTargetDataBase::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 646 · function

```
bool UE::UsdPregen::FTargetDataBase::IsValid() const
```

AST · строки 646–656

```
648 Ветка препроцессора — #if USE_USD_SDK
649   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
651     Возвращает Ptr->IsValid()
655 Возвращает false
```

<a id="sym-351504"></a>

## UE::UsdPregen::FTargetDataBase::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 659 · function

```
FTargetUid UE::UsdPregen::FTargetDataBase::GetUniqueId() const
```

AST · строки 659–669

```
661 Ветка препроцессора — #if USE_USD_SDK
662   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
664     Возвращает FTargetUid{ Ptr->GetUniqueId() }
668 Возвращает FTargetUid{}
```

<a id="sym-351505"></a>

## UE::UsdPregen::FTargetDataBase::NumDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 672 · function

```
int32 UE::UsdPregen::FTargetDataBase::NumDefinitionEntries() const
```

AST · строки 672–681

```
674 Ветка препроцессора — #if USE_USD_SDK
675   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
677     Возвращает static_cast<int32>(Ptr->NumDefinitionEntries())
680 Возвращает 0
```

<a id="sym-351506"></a>

## UE::UsdPregen::FTargetDataBase::GetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 684 · function

```
FTargetDefinitionEntry UE::UsdPregen::FTargetDataBase::GetDefinitionEntry(size_t Index) const
```

AST · строки 684–693

```
686 Ветка препроцессора — #if USE_USD_SDK
687   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
689     Возвращает FTargetDefinitionEntry{ Ptr->GetDefinitionEntry(Index) }
692 Возвращает FTargetDefinitionEntry{}
```

<a id="sym-351507"></a>

## UE::UsdPregen::FTargetDataBase::GetDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 696 · function

```
TArray<FTargetDefinitionEntry> UE::UsdPregen::FTargetDataBase::GetDefinitionEntries() const
```

AST · строки 696–711

```
698 Объявляет — TArray<FTargetDefinitionEntry> Result;
700 Ветка препроцессора — #if USE_USD_SDK
701   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
703     Перебор — for (const PREGEN_NS::TargetDefinitionEntry& Entry : Ptr->GetDefinitionEntries())
705       Вызывает Result.Add(FTargetDefinitionEntry{ Entry })
710 Возвращает Result
```

<a id="sym-351508"></a>

## UE::UsdPregen::FTargetDataBase::GetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 714 · function

```
TArray<FTargetUid> UE::UsdPregen::FTargetDataBase::GetDependencies() const
```

AST · строки 714–733

```
716 Объявляет — TArray<FTargetUid> Result;
719 Ветка препроцессора — #if USE_USD_SDK
720   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
722     Объявляет — const std::vector<PREGEN_NS::TargetUid>& Dependencies = Ptr->GetDependencies();
723     Вызывает Result.Reserve(Dependencies.size())
725     Перебор — for (const PREGEN_NS::TargetUid& Dependency : Dependencies)
727       Вызывает Result.Add(FTargetUid{ Dependency })
732 Возвращает Result
```

<a id="sym-351509"></a>

## UE::UsdPregen::FTargetDataBase::GetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 736 · function

```
TArray<FString> UE::UsdPregen::FTargetDataBase::GetEncapsulatedDefinitionPaths() const
```

AST · строки 736–753

```
738 Объявляет — TArray<FString> Result;
740 Ветка препроцессора — #if USE_USD_SDK
741   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
743     Объявляет — const pxr::SdfPathSet& Paths = Ptr->GetEncapsulatedDefinitionPaths();
744     Вызывает Result.Reserve(static_cast<int32>(Paths.size()))
745     Перебор — for (const pxr::SdfPath& Path : Paths)
747       Вызывает Result.Add(UTF8_TO_TCHAR(Path.GetString().c_str()))
752 Возвращает Result
```

<a id="sym-351510"></a>

## UE::UsdPregen::FTargetDataBase::GetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 756 · function

```
TArray<FString> UE::UsdPregen::FTargetDataBase::GetUnencapsulatedDefinitionPaths() const
```

AST · строки 756–773

```
758 Объявляет — TArray<FString> Result;
760 Ветка препроцессора — #if USE_USD_SDK
761   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
763     Объявляет — const pxr::SdfPathSet& Paths = Ptr->GetUnencapsulatedDefinitionPaths();
764     Вызывает Result.Reserve(static_cast<int32>(Paths.size()))
765     Перебор — for (const pxr::SdfPath& Path : Paths)
767       Вызывает Result.Add(UTF8_TO_TCHAR(Path.GetString().c_str()))
772 Возвращает Result
```

<a id="sym-351511"></a>

## UE::UsdPregen::FTargetDataBase::GetPermutationOverlay

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 776 · function

```
UE::FSdfLayer UE::UsdPregen::FTargetDataBase::GetPermutationOverlay() const
```

AST · строки 776–786

```
778 Ветка препроцессора — #if USE_USD_SDK
779   Если (PREGEN_NS::TargetDataRefPtr Ptr = Internal::ToStrongPtr(Impl->GetInner()))
781     Возвращает UE::FSdfLayer{ Ptr->GetPermutationOverlay() }
785 Возвращает UE::FSdfLayer{}
```

<a id="sym-351512"></a>

## UE::UsdPregen::Internal::FTargetDataBuilderImpl::FTargetDataBuilderImpl

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 802 · function

```
UE::UsdPregen::Internal::FTargetDataBuilderImpl::FTargetDataBuilderImpl(PREGEN_NS::internal::TargetDataBuilder && InBuilder)
```

AST · строки 802–806

```
803 Инициализирует — : Builder(MoveTemp(InBuilder)) , bConsumed(false)
805 Пустое тело функции.
```

<a id="sym-351513"></a>

## UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 814 · function

```
UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder(const FTargetUid & Uid)
```

AST · строки 814–832

```
816 Ветка препроцессора — #if USE_USD_SDK
820   Объявляет — std::optional<PREGEN_NS::internal::TargetDataBuilder> NativeBuilder;
822   Объявляет — FScopedUsdAllocs UsdAllocs;
823   Вызывает NativeBuilder.emplace(static_cast<const PREGEN_NS::TargetUid&>(Uid))
826   Объявляет — FScopedUnrealAllocs UnrealAllocs;
827   Записывает в Impl значение MakeUnique<Internal::FTargetDataBuilderImpl>(MoveTemp(*NativeBuilder))
828   Ветка препроцессора — #else
829     Объявляет — FScopedUnrealAllocs UnrealAllocs;
830     Вызывает Impl.Reset()
```

<a id="sym-351514"></a>

## UE::UsdPregen::FTargetDataBuilder::~FTargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 834 · function

```
UE::UsdPregen::FTargetDataBuilder::~FTargetDataBuilder()
```

AST · строки 834–838

```
836 Объявляет — FScopedUnrealAllocs UnrealAllocs;
837 Вызывает Impl.Reset()
```

<a id="sym-351515"></a>

## UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 840 · prototype

```
UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder(FTargetDataBuilder && Other)
```

Явное объявление · строки 840–840

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351516"></a>

## UE::UsdPregen::FTargetDataBuilder::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 842 · prototype

```
FTargetDataBuilder & UE::UsdPregen::FTargetDataBuilder::operator =(FTargetDataBuilder && Other)
```

Явное объявление · строки 842–842

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351517"></a>

## UE::UsdPregen::FTargetDataBuilder::AddInfo

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 844 · function

```
void UE::UsdPregen::FTargetDataBuilder::AddInfo(const FString & DefinitionUid,const UE::FSdfPath & ScenePath,const TArray<FPermutationOp> & Ops)
```

AST · строки 844–887

```
848 Ветка препроцессора — #if USE_USD_SDK
849   Если (!Impl || Impl->bConsumed)
851     Завершает вызов без значения
854   Объявляет — FScopedUsdAllocs UsdAllocs;
856   Объявляет — PREGEN_NS::PermutationOpVector NativeOps;
857   Вызывает NativeOps.reserve(Ops.Num())
858   Перебор — for (const FPermutationOp& Op : Ops)
860     Объявляет — PREGEN_NS::internal::util::SerializedOp Serialized;
861     Записывает в Serialized.typeName значение TCHAR_TO_UTF8(*Op.TypeName)
862     Вызывает Serialized.args.reserve(Op.Opargs.Num())
863     Перебор — for (const FPermutationOpArg& Arg : Op.Opargs)
865       Объявляет — PREGEN_NS::internal::util::SerializedOpArg ArgOut;
866       Записывает в ArgOut.name значение TCHAR_TO_UTF8(*Arg.Name)
867       Записывает в ArgOut.typeName значение TCHAR_TO_UTF8(*Arg.TypeName)
868       Записывает в ArgOut.value значение TCHAR_TO_UTF8(*Arg.Value)
869       Вызывает Serialized.args.push_back(std::move(ArgOut))
872     Если (PREGEN_NS::PermutationOpRefPtr NativeOp = PREGEN_NS::internal::util::FromSerializedOp(Serialized))
875       Вызывает NativeOps.push_back(std::move(NativeOp))
879   Объявляет — const std::string NativeDefnUid = TCHAR_TO_UTF8(*DefinitionUid);
881   Вызывает Impl->Builder.Get().AddInfo(PREGEN_NS::TargetDefinitionEntry{ NativeDefnUid, static_cast<const pxr::SdfPath&>(ScenePath), std::move(NativeOps) })
```

<a id="sym-351518"></a>

## UE::UsdPregen::FTargetDataBuilder::SetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 889 · function

```
void UE::UsdPregen::FTargetDataBuilder::SetDependencies(const TArray<FTargetUid> & Dependencies)
```

AST · строки 889–908

```
891 Ветка препроцессора — #if USE_USD_SDK
892   Если (!Impl || Impl->bConsumed)
894     Завершает вызов без значения
897   Объявляет — FScopedUsdAllocs UsdAllocs;
899   Объявляет — std::vector<PREGEN_NS::TargetUid> NativeDeps;
900   Вызывает NativeDeps.reserve(Dependencies.Num())
901   Перебор — for (const FTargetUid& Dep : Dependencies)
903     Вызывает NativeDeps.push_back(static_cast<const PREGEN_NS::TargetUid&>(Dep))
906   Вызывает Impl->Builder.Get().SetDependencies(std::move(NativeDeps))
```

<a id="sym-351519"></a>

## UE::UsdPregen::FTargetDataBuilder::SetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 910 · function

```
void UE::UsdPregen::FTargetDataBuilder::SetEncapsulatedDefinitionPaths(const TArray<FString> & Paths)
```

AST · строки 910–935

```
912 Ветка препроцессора — #if USE_USD_SDK
913   Если (!Impl || Impl->bConsumed)
915     Завершает вызов без значения
918   Объявляет — FScopedUsdAllocs UsdAllocs;
923   Объявляет — pxr::SdfPathSet NativePaths;
924   Перебор — for (const FString& Path : Paths)
926     Объявляет — const std::string Native = TCHAR_TO_UTF8(*Path);
927     Если (pxr::SdfPath::IsValidPathString(Native))
929       Вызывает NativePaths.insert(pxr::SdfPath(Native))
933   Вызывает Impl->Builder.Get().SetEncapsulatedDefinitionPaths(std::move(NativePaths))
```

<a id="sym-351520"></a>

## UE::UsdPregen::FTargetDataBuilder::SetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 937 · function

```
void UE::UsdPregen::FTargetDataBuilder::SetUnencapsulatedDefinitionPaths(const TArray<FString> & Paths)
```

AST · строки 937–959

```
939 Ветка препроцессора — #if USE_USD_SDK
940   Если (!Impl || Impl->bConsumed)
942     Завершает вызов без значения
945   Объявляет — FScopedUsdAllocs UsdAllocs;
947   Объявляет — pxr::SdfPathSet NativePaths;
948   Перебор — for (const FString& Path : Paths)
950     Объявляет — const std::string Native = TCHAR_TO_UTF8(*Path);
951     Если (pxr::SdfPath::IsValidPathString(Native))
953       Вызывает NativePaths.insert(pxr::SdfPath(Native))
957   Вызывает Impl->Builder.Get().SetUnencapsulatedDefinitionPaths(std::move(NativePaths))
```

<a id="sym-351521"></a>

## UE::UsdPregen::FTargetDataBuilder::Build

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Private/UsdPregenWrappers/Target.cpp, строка 961 · function

```
FTargetData UE::UsdPregen::FTargetDataBuilder::Build()
```

AST · строки 961–977

```
963 Ветка препроцессора — #if USE_USD_SDK
964   Если (!Impl || Impl->bConsumed)
966     Возвращает FTargetData{}
969   Объявляет — FScopedUsdAllocs UsdAllocs;
970   Объявляет — PREGEN_NS::TargetDataRefPtr Built = Impl->Builder.Get().Build();
971   Записывает в Impl->bConsumed значение true
973   Возвращает FTargetData{ Built }
974   Ветка препроцессора — #else
975     Возвращает FTargetData{}
```

<a id="sym-351522"></a>

## UE::UsdPregen::Internal::ToStrongPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 61 · function

```
std::enable_if_t<!HasLock<T>::value,T> UE::UsdPregen::Internal::ToStrongPtr(const T & Ptr)
```

AST · строки 61–64

```
63 Возвращает Ptr
```

<a id="sym-351523"></a>

## UE::UsdPregen::Internal::ToStrongPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 67 · function

```
decltype(Ptr.lock ()) UE::UsdPregen::Internal::ToStrongPtr(const T & Ptr)
```

Возвращает результат Ptr.lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Ptr.lock()
```

<a id="sym-351524"></a>

## UE::UsdPregen::Internal::ConvertPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 73 · function

```
To UE::UsdPregen::Internal::ConvertPtr(From && Ptr)
```

AST · строки 73–76

```
75 Возвращает To{ std::forward<From>(Ptr) }
```

<a id="sym-351525"></a>

## UE::UsdPregen::Internal::ConvertPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 79 · function

```
std::shared_ptr<T> UE::UsdPregen::Internal::ConvertPtr(const std::weak_ptr<T> & Ptr)
```

Возвращает результат Ptr.lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Ptr.lock()
```

<a id="sym-351526"></a>

## FPregenDiscoveryOptions::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 155 · prototype

```
bool FPregenDiscoveryOptions::operator ==(const FPregenDiscoveryOptions & Other) const
```

Явное объявление · строки 155–155

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351527"></a>

## FPregenStorageOptions::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 192 · prototype

```
bool FPregenStorageOptions::operator ==(const FPregenStorageOptions & Other) const
```

Явное объявление · строки 192–192

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-351528"></a>

## USDPregenWrapper::CreateSceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 198 · prototype

```
UE::UsdPregen::FSceneTracker USDPregenWrapper::CreateSceneTracker(const UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0352.md#sym-351183)

<a id="sym-351529"></a>

## USDPregenWrapper::CreateSceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapper.h, строка 201 · prototype

```
UE::UsdPregen::FSceneTracker USDPregenWrapper::CreateSceneTracker(const UE::FUsdStage & Stage,const FPregenDiscoveryOptions & Options)
```

[Разбор связанной реализации](symbols-0352.md#sym-351184)

<a id="sym-351530"></a>

## FUSDPregenWrapperModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapperModule.h, строка 11 · prototype

```
void FUSDPregenWrapperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0352.md#sym-351185)

<a id="sym-351531"></a>

## FUSDPregenWrapperModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/USDPregenWrapperModule.h, строка 12 · prototype

```
void FUSDPregenWrapperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0352.md#sym-351186)

<a id="sym-351532"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::FAssetDefinitionRegistry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/AssetDefinitionRegistry.h, строка 25 · prototype

```
UE_API UE::UsdPregen::FAssetDefinitionRegistry::FAssetDefinitionRegistry(PREGEN_NS::AssetDefinitionRegistry * InRegistry)
```

[Разбор связанной реализации](symbols-0352.md#sym-351187)

<a id="sym-351533"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::operator PREGEN_NS::AssetDefinitionRegistry*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/AssetDefinitionRegistry.h, строка 27 · prototype

```
UE_API UE::UsdPregen::FAssetDefinitionRegistry::operator PREGEN_NS::AssetDefinitionRegistry*()
```

Реализация для этой записи пока не установлена.

<a id="sym-351534"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::operator const PREGEN_NS::AssetDefinitionRegistry*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/AssetDefinitionRegistry.h, строка 28 · prototype

```
UE_API UE::UsdPregen::FAssetDefinitionRegistry::operator const PREGEN_NS::AssetDefinitionRegistry*() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351188)

<a id="sym-351535"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/AssetDefinitionRegistry.h, строка 32 · prototype

```
UE_API FAssetDefinitionRegistry UE::UsdPregen::FAssetDefinitionRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0352.md#sym-351189)

<a id="sym-351536"></a>

## UE::UsdPregen::FAssetDefinitionRegistry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/AssetDefinitionRegistry.h, строка 34 · prototype

```
UE_API FExtAssetDefinition UE::UsdPregen::FAssetDefinitionRegistry::GetDefinition(const FString & UniqueId) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351190)

<a id="sym-351537"></a>

## UE::UsdPregen::FExtAssetDefinition::FExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 34 · prototype

```
UE_API UE::UsdPregen::FExtAssetDefinition::FExtAssetDefinition()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351538"></a>

## UE::UsdPregen::FExtAssetDefinition::FExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 37 · prototype

```
UE_API UE::UsdPregen::FExtAssetDefinition::FExtAssetDefinition(const PREGEN_NS::ExtAssetDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0352.md#sym-351191)

<a id="sym-351539"></a>

## UE::UsdPregen::FExtAssetDefinition::operator const PREGEN_NS::ExtAssetDefinition*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 39 · prototype

```
UE_API UE::UsdPregen::FExtAssetDefinition::operator const PREGEN_NS::ExtAssetDefinition*() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351192)

<a id="sym-351540"></a>

## UE::UsdPregen::FExtAssetDefinition::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 42 · prototype

```
UE_API bool UE::UsdPregen::FExtAssetDefinition::operator ==(const FExtAssetDefinition & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351193)

<a id="sym-351541"></a>

## UE::UsdPregen::FExtAssetDefinition::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 43 · prototype

```
UE_API bool UE::UsdPregen::FExtAssetDefinition::operator !=(const FExtAssetDefinition & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351194)

<a id="sym-351542"></a>

## UE::UsdPregen::FExtAssetDefinition::operator <

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 44 · prototype

```
UE_API bool UE::UsdPregen::FExtAssetDefinition::operator <(const FExtAssetDefinition & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351195)

<a id="sym-351543"></a>

## UE::UsdPregen::FExtAssetDefinition::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 46 · prototype

```
UE_API UE::UsdPregen::FExtAssetDefinition::operator bool() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351196)

<a id="sym-351544"></a>

## UE::UsdPregen::FExtAssetDefinition::GetName

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 48 · prototype

```
UE_API FString UE::UsdPregen::FExtAssetDefinition::GetName() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351197)

<a id="sym-351545"></a>

## UE::UsdPregen::FExtAssetDefinition::GetVersion

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 49 · prototype

```
UE_API FString UE::UsdPregen::FExtAssetDefinition::GetVersion() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351198)

<a id="sym-351546"></a>

## UE::UsdPregen::FExtAssetDefinition::GetIdentifier

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 50 · prototype

```
UE_API FSdfAssetPath UE::UsdPregen::FExtAssetDefinition::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351199)

<a id="sym-351547"></a>

## UE::UsdPregen::FExtAssetDefinition::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 52 · prototype

```
UE_API FString UE::UsdPregen::FExtAssetDefinition::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351200)

<a id="sym-351548"></a>

## UE::UsdPregen::FExtAssetDefinition::GetMetadata

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 54 · prototype

```
UE_API bool UE::UsdPregen::FExtAssetDefinition::GetMetadata(UE::FVtValue & OutMetadata) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351201)

<a id="sym-351549"></a>

## UE::UsdPregen::FExtAssetDefinition::HasMetadata

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 56 · prototype

```
UE_API bool UE::UsdPregen::FExtAssetDefinition::HasMetadata() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351202)

<a id="sym-351550"></a>

## UE::UsdPregen::FExtAssetDefinition::HasCustomUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 57 · prototype

```
UE_API bool UE::UsdPregen::FExtAssetDefinition::HasCustomUniqueId() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351203)

<a id="sym-351551"></a>

## UE::UsdPregen::FExtAssetDefinition::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 59 · prototype

```
UE_API bool UE::UsdPregen::FExtAssetDefinition::IsValid(FString * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351204)

<a id="sym-351552"></a>

## UE::UsdPregen::FExtAssetDefinitionSnapshot::From

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 91 · prototype

```
FExtAssetDefinitionSnapshot UE::UsdPregen::FExtAssetDefinitionSnapshot::From(const FExtAssetDefinition & Defn)
```

[Разбор связанной реализации](symbols-0352.md#sym-351205)

<a id="sym-351553"></a>

## UE::UsdPregen::FExtAssetDefinitionSnapshot::RegisterIntoRegistry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ExtAssetDefinition.h, строка 104 · prototype

```
bool UE::UsdPregen::FExtAssetDefinitionSnapshot::RegisterIntoRegistry() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351206)

Комментарий исходника

```
Reconstructs the underlying ExtAssetDefinition and registers it
into the global AssetDefinitionRegistry. Idempotent: returns
true on success or when an identical definition already exists,
false on conflict with a same-UID definition that has different
fields.

On reconstruction, the stored UniqueId is always passed through
the customUniqueId form so it round-trips exactly. As a result
HasCustomUniqueId() will always report true post-load even when
the source had a default-derived UID; the bHasCustomUniqueId
field is informational only.
```

<a id="sym-351554"></a>

## UE::UsdPregen::IStoragePlugin::~IStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 22 · prototype

```
UE_API UE::UsdPregen::IStoragePlugin::~IStoragePlugin()
```

[Разбор связанной реализации](symbols-0352.md#sym-351207)

<a id="sym-351555"></a>

## UE::UsdPregen::IStoragePlugin::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 24 · prototype

```
UE_API FManifestLoadResult UE::UsdPregen::IStoragePlugin::LoadManifestPayload(const FTargetUid & TargetUid)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-351556"></a>

## UE::UsdPregen::IStoragePlugin::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 26 · prototype

```
UE_API FManifestSaveResult UE::UsdPregen::IStoragePlugin::StoreManifestPayload(const FTargetUid & TargetUid,const FManifestPayload & Payload)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-351557"></a>

## UE::UsdPregen::IStoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 31 · prototype

```
UE_API FManifestSaveResult UE::UsdPregen::IStoragePlugin::PersistManifestPayload(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351208)

<a id="sym-351558"></a>

## UE::UsdPregen::IStoragePlugin::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 33 · prototype

```
UE_API FManifestPayload UE::UsdPregen::IStoragePlugin::SerializeManifest(const FManifest & Manifest)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-351559"></a>

## UE::UsdPregen::IStoragePlugin::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 35 · prototype

```
UE_API FManifest UE::UsdPregen::IStoragePlugin::DeserializeManifestPayload(const FManifestPayload & Payload)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-351560"></a>

## UE::UsdPregen::IStoragePlugin::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 37 · prototype

```
UE_API FString UE::UsdPregen::IStoragePlugin::GetNameForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-351561"></a>

## UE::UsdPregen::IStoragePlugin::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 43 · prototype

```
UE_API FString UE::UsdPregen::IStoragePlugin::GetPackageSubPathForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-351562"></a>

## UE::UsdPregen::IStoragePlugin::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 49 · prototype

```
UE_API FString UE::UsdPregen::IStoragePlugin::GetPathForManifest(const FTargetUid & TargetUid)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-351563"></a>

## UE::UsdPregen::IStoragePlugin::DefaultPackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 54 · prototype

```
UE_API const FString & UE::UsdPregen::IStoragePlugin::DefaultPackageSubPathTemplate()
```

[Разбор связанной реализации](symbols-0352.md#sym-351209)

Комментарий исходника

```
Default template used by ResolvePackageSubPathTemplate when no
explicit template is provided. Matches the layout the built-in
plugins used before the template became configurable.
```

<a id="sym-351564"></a>

## UE::UsdPregen::IStoragePlugin::EmptyValueSentinel

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 60 · prototype

```
UE_API const FString & UE::UsdPregen::IStoragePlugin::EmptyValueSentinel()
```

[Разбор связанной реализации](symbols-0352.md#sym-351211)

Комментарий исходника

```
Sentinel substituted for placeholder values that resolve to
empty (or to an entirely non-alphanumeric string). E.g.
"versions/${DEFINITION_VERSION}/" with no version becomes
"versions/_/" rather than orphan "versions/".
```

<a id="sym-351565"></a>

## UE::UsdPregen::IStoragePlugin::ResolvePackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/IStoragePlugin.h, строка 94 · prototype

```
UE_API FString UE::UsdPregen::IStoragePlugin::ResolvePackageSubPathTemplate(const FString & Template,const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType,const TMap<FString,FString> & ExtraSubstitutions={} )
```

[Разбор связанной реализации](symbols-0352.md#sym-351213)

Комментарий исходника

```
Resolve `${PLACEHOLDER}` substitutions in `Template` and
return the final package sub-path. Designed to be reused by
all storage plugin implementations.

Recognized placeholders (all wrapped in `${...}`):
${DEFINITION_NAME}    - Definitions.Last().GetName()
${DEFINITION_VERSION} - Definitions.Last().GetVersion()
${DEFINITION_UID}     - Definitions.Last().GetUniqueId()
${PERMUTATION_ID}     - TargetUid.GetPermutationUid()
${ASSET_TYPE}         - the AssetType parameter
${METADATA:KEY}       - looks up KEY in the leaf definition's
metadata dictionary (populated from
USD assetInfo, less the built-in
keys). Nested dicts are descended
via colon-separated paths, e.g.
${METADATA:nested:subcategory}.
Non-scalar leaf values (dicts/
arrays) and missing keys both
collapse to the empty-value sentinel.

`ExtraSubstitutions` is consulted first and overrides the
built-in placeholders. Unknown placeholders resolve to the
empty-value sentinel ("_").

Each substituted value is sanitized: alnum + `_` pass through;
every other char becomes `_`; empty results become the
sentinel ("_"). Consecutive `/` are collapsed and a single
trailing `/` is trimmed.

Example: Template "assets/${DEFINITION_NAME}/${PERMUTATION_ID}"
with name "chemistry_bottle02" and permutation "2559017893"
resolves to "assets/chemistry_bottle02/2559017893".
```

<a id="sym-351566"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 49 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351219)

<a id="sym-351567"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 51 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(const FPregenStorageOptions & Options)
```

[Разбор связанной реализации](symbols-0352.md#sym-351220)

<a id="sym-351568"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 53 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(const FJsonStoragePlugin & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351221)

<a id="sym-351569"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 54 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(FJsonStoragePlugin && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351222)

<a id="sym-351570"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 56 · prototype

```
UE_API FJsonStoragePluginBase & UE::UsdPregen::FJsonStoragePluginBase::operator =(const FJsonStoragePlugin & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351571"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 57 · prototype

```
UE_API FJsonStoragePluginBase & UE::UsdPregen::FJsonStoragePluginBase::operator =(FJsonStoragePlugin && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351572"></a>

## UE::UsdPregen::FJsonStoragePluginBase::~FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 59 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::~FJsonStoragePluginBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351225)

<a id="sym-351573"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 61 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::operator bool() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351226)

<a id="sym-351574"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 64 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(const PREGEN_NS::JsonStoragePluginRefPtr & InPtr)
```

[Разбор связанной реализации](symbols-0352.md#sym-351227)

<a id="sym-351575"></a>

## UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 65 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::FJsonStoragePluginBase(PREGEN_NS::JsonStoragePluginRefPtr && InPtr)
```

[Разбор связанной реализации](symbols-0352.md#sym-351228)

<a id="sym-351576"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 67 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::operator PtrType&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351229)

<a id="sym-351577"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 68 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::operator const PtrType&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351230)

<a id="sym-351578"></a>

## UE::UsdPregen::FJsonStoragePluginBase::operator PREGEN_NS::JsonStoragePluginRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 70 · prototype

```
UE_API UE::UsdPregen::FJsonStoragePluginBase::operator PREGEN_NS::JsonStoragePluginRefPtr() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351231)

<a id="sym-351579"></a>

## UE::UsdPregen::FJsonStoragePluginBase::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 74 · prototype

```
UE_API FManifestLoadResult UE::UsdPregen::FJsonStoragePluginBase::LoadManifestPayload(const FTargetUid & TargetUid) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351232)

<a id="sym-351580"></a>

## UE::UsdPregen::FJsonStoragePluginBase::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 76 · prototype

```
UE_API FManifestSaveResult UE::UsdPregen::FJsonStoragePluginBase::StoreManifestPayload(const FTargetUid & TargetUid,const FManifestPayload & Payload) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351234)

<a id="sym-351581"></a>

## UE::UsdPregen::FJsonStoragePluginBase::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 81 · prototype

```
UE_API FManifestSaveResult UE::UsdPregen::FJsonStoragePluginBase::PersistManifestPayload(const FTargetUid & TargetUid) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351236)

<a id="sym-351582"></a>

## UE::UsdPregen::FJsonStoragePluginBase::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 83 · prototype

```
UE_API FManifestPayload UE::UsdPregen::FJsonStoragePluginBase::SerializeManifest(const FManifest & Manifest) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351238)

<a id="sym-351583"></a>

## UE::UsdPregen::FJsonStoragePluginBase::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 85 · prototype

```
UE_API FManifest UE::UsdPregen::FJsonStoragePluginBase::DeserializeManifestPayload(const FManifestPayload & Payload) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351240)

<a id="sym-351584"></a>

## UE::UsdPregen::FJsonStoragePluginBase::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 87 · prototype

```
UE_API FString UE::UsdPregen::FJsonStoragePluginBase::GetNameForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351242)

<a id="sym-351585"></a>

## UE::UsdPregen::FJsonStoragePluginBase::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/JsonStoragePlugin.h, строка 93 · prototype

```
UE_API FString UE::UsdPregen::FJsonStoragePluginBase::GetPackageSubPathForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351244)

<a id="sym-351586"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 37 · prototype

```
UE_API UE::UsdPregen::FProduct::FProduct()
```

[Разбор связанной реализации](symbols-0352.md#sym-351249)

<a id="sym-351587"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 39 · prototype

```
UE_API UE::UsdPregen::FProduct::FProduct(const FProduct & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351250)

<a id="sym-351588"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 40 · prototype

```
UE_API UE::UsdPregen::FProduct::FProduct(FProduct && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351251)

<a id="sym-351589"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 42 · prototype

```
UE_API FProduct & UE::UsdPregen::FProduct::operator =(const FProduct & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351252)

<a id="sym-351590"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 43 · prototype

```
UE_API FProduct & UE::UsdPregen::FProduct::operator =(FProduct && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351253)

<a id="sym-351591"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 46 · prototype

```
UE_API UE::UsdPregen::FProduct::FProduct(const PREGEN_NS::Product & InProduct)
```

[Разбор связанной реализации](symbols-0352.md#sym-351254)

<a id="sym-351592"></a>

## UE::UsdPregen::FProduct::FProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 47 · prototype

```
UE_API UE::UsdPregen::FProduct::FProduct(PREGEN_NS::Product && InProduct)
```

[Разбор связанной реализации](symbols-0352.md#sym-351255)

<a id="sym-351593"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 49 · prototype

```
UE_API FProduct & UE::UsdPregen::FProduct::operator =(const PREGEN_NS::Product & InProduct)
```

[Разбор связанной реализации](symbols-0352.md#sym-351256)

<a id="sym-351594"></a>

## UE::UsdPregen::FProduct::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 50 · prototype

```
UE_API FProduct & UE::UsdPregen::FProduct::operator =(PREGEN_NS::Product && InProduct)
```

[Разбор связанной реализации](symbols-0352.md#sym-351257)

<a id="sym-351595"></a>

## UE::UsdPregen::FProduct::operator PREGEN_NS::Product

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 52 · prototype

```
UE_API UE::UsdPregen::FProduct::operator PREGEN_NS::Product() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351258)

<a id="sym-351596"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 59 · prototype

```
UE_API UE::UsdPregen::FManifest::FManifest()
```

[Разбор связанной реализации](symbols-0352.md#sym-351259)

<a id="sym-351597"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 61 · prototype

```
UE_API UE::UsdPregen::FManifest::FManifest(const FManifest & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351260)

<a id="sym-351598"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 62 · prototype

```
UE_API UE::UsdPregen::FManifest::FManifest(FManifest && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351261)

<a id="sym-351599"></a>

## UE::UsdPregen::FManifest::~FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 63 · prototype

```
UE_API UE::UsdPregen::FManifest::~FManifest()
```

[Разбор связанной реализации](symbols-0352.md#sym-351262)

<a id="sym-351600"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 65 · prototype

```
UE_API FManifest & UE::UsdPregen::FManifest::operator =(const FManifest & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351263)

<a id="sym-351601"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 66 · prototype

```
UE_API FManifest & UE::UsdPregen::FManifest::operator =(FManifest && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351264)

<a id="sym-351602"></a>

## UE::UsdPregen::FManifest::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 68 · prototype

```
UE_API UE::UsdPregen::FManifest::operator bool() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351265)

<a id="sym-351603"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 71 · prototype

```
UE_API UE::UsdPregen::FManifest::FManifest(const PREGEN_NS::Manifest & InManifest)
```

[Разбор связанной реализации](symbols-0352.md#sym-351266)

<a id="sym-351604"></a>

## UE::UsdPregen::FManifest::FManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 72 · prototype

```
UE_API UE::UsdPregen::FManifest::FManifest(PREGEN_NS::Manifest && InManifest)
```

[Разбор связанной реализации](symbols-0352.md#sym-351267)

<a id="sym-351605"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 74 · prototype

```
UE_API FManifest & UE::UsdPregen::FManifest::operator =(const PREGEN_NS::Manifest & InManifest)
```

[Разбор связанной реализации](symbols-0352.md#sym-351268)

<a id="sym-351606"></a>

## UE::UsdPregen::FManifest::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 75 · prototype

```
UE_API FManifest & UE::UsdPregen::FManifest::operator =(PREGEN_NS::Manifest && InManifest)
```

[Разбор связанной реализации](symbols-0352.md#sym-351269)

<a id="sym-351607"></a>

## UE::UsdPregen::FManifest::operator PREGEN_NS::Manifest&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 77 · prototype

```
UE_API UE::UsdPregen::FManifest::operator PREGEN_NS::Manifest&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351270)

<a id="sym-351608"></a>

## UE::UsdPregen::FManifest::operator const PREGEN_NS::Manifest&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 78 · prototype

```
UE_API UE::UsdPregen::FManifest::operator const PREGEN_NS::Manifest&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351271)

<a id="sym-351609"></a>

## UE::UsdPregen::FManifest::GetTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 82 · prototype

```
UE_API FTargetUid UE::UsdPregen::FManifest::GetTargetUid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351272)

<a id="sym-351610"></a>

## UE::UsdPregen::FManifest::AddProduct

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 83 · prototype

```
UE_API void UE::UsdPregen::FManifest::AddProduct(const FProduct & Product)
```

[Разбор связанной реализации](symbols-0352.md#sym-351273)

<a id="sym-351611"></a>

## UE::UsdPregen::FManifest::GetProducts

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 84 · prototype

```
UE_API TArray<FProduct> UE::UsdPregen::FManifest::GetProducts() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351274)

<a id="sym-351612"></a>

## UE::UsdPregen::FManifest::SetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 90 · prototype

```
UE_API void UE::UsdPregen::FManifest::SetTargetData(const FTargetData & TargetData)
```

[Разбор связанной реализации](symbols-0352.md#sym-351275)

Комментарий исходника

```
Attaches the originating target data to this manifest.

Storage backends serialize the attached target data alongside
the products. Pass an empty / invalid FTargetData to clear.
```

<a id="sym-351613"></a>

## UE::UsdPregen::FManifest::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 95 · prototype

```
UE_API FTargetData UE::UsdPregen::FManifest::GetTargetData() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351276)

Комментарий исходника

```
Returns the originating target data attached to this manifest.

The returned wrapper evaluates to false when no data is attached.
```

<a id="sym-351614"></a>

## UE::UsdPregen::FManifest::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Manifest.h, строка 97 · prototype

```
UE_API bool UE::UsdPregen::FManifest::IsValid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351277)

<a id="sym-351615"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 45 · prototype

```
UE_API UE::UsdPregen::FManifestPayload::FManifestPayload()
```

[Разбор связанной реализации](symbols-0352.md#sym-351282)

<a id="sym-351616"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 47 · prototype

```
UE_API UE::UsdPregen::FManifestPayload::FManifestPayload(const FManifestPayload & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351283)

<a id="sym-351617"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 48 · prototype

```
UE_API UE::UsdPregen::FManifestPayload::FManifestPayload(FManifestPayload && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351284)

<a id="sym-351618"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 50 · prototype

```
UE_API FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(const FManifestPayload & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351285)

<a id="sym-351619"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 51 · prototype

```
UE_API FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(FManifestPayload && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351286)

<a id="sym-351620"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 54 · prototype

```
UE_API UE::UsdPregen::FManifestPayload::FManifestPayload(const PREGEN_NS::ManifestPayload & InManifestPayload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351287)

<a id="sym-351621"></a>

## UE::UsdPregen::FManifestPayload::FManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 55 · prototype

```
UE_API UE::UsdPregen::FManifestPayload::FManifestPayload(PREGEN_NS::ManifestPayload && InManifestPayload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351288)

<a id="sym-351622"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 57 · prototype

```
UE_API FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(const PREGEN_NS::ManifestPayload & InManifestPayload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351289)

<a id="sym-351623"></a>

## UE::UsdPregen::FManifestPayload::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 58 · prototype

```
UE_API FManifestPayload & UE::UsdPregen::FManifestPayload::operator =(PREGEN_NS::ManifestPayload && InManifestPayload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351290)

<a id="sym-351624"></a>

## UE::UsdPregen::FManifestPayload::operator PREGEN_NS::ManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 60 · prototype

```
UE_API UE::UsdPregen::FManifestPayload::operator PREGEN_NS::ManifestPayload() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351291)

<a id="sym-351625"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 72 · prototype

```
UE_API UE::UsdPregen::FManifestLoadResult::FManifestLoadResult()
```

[Разбор связанной реализации](symbols-0352.md#sym-351292)

<a id="sym-351626"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 74 · prototype

```
UE_API UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(const FManifestLoadResult & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351293)

<a id="sym-351627"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 75 · prototype

```
UE_API UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(FManifestLoadResult && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351294)

<a id="sym-351628"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 77 · prototype

```
UE_API FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(const FManifestLoadResult & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351295)

<a id="sym-351629"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 78 · prototype

```
UE_API FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(FManifestLoadResult && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351296)

<a id="sym-351630"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 81 · prototype

```
UE_API UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(const PREGEN_NS::ManifestLoadResult & InManifestLoadResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351297)

<a id="sym-351631"></a>

## UE::UsdPregen::FManifestLoadResult::FManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 82 · prototype

```
UE_API UE::UsdPregen::FManifestLoadResult::FManifestLoadResult(PREGEN_NS::ManifestLoadResult && InManifestLoadResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351298)

<a id="sym-351632"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 84 · prototype

```
UE_API FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(const PREGEN_NS::ManifestLoadResult & InManifestLoadResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351299)

<a id="sym-351633"></a>

## UE::UsdPregen::FManifestLoadResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 85 · prototype

```
UE_API FManifestLoadResult & UE::UsdPregen::FManifestLoadResult::operator =(PREGEN_NS::ManifestLoadResult && InManifestLoadResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351300)

<a id="sym-351634"></a>

## UE::UsdPregen::FManifestLoadResult::operator PREGEN_NS::ManifestLoadResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 87 · prototype

```
UE_API UE::UsdPregen::FManifestLoadResult::operator PREGEN_NS::ManifestLoadResult() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351301)

<a id="sym-351635"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 98 · prototype

```
UE_API UE::UsdPregen::FManifestSaveResult::FManifestSaveResult()
```

[Разбор связанной реализации](symbols-0352.md#sym-351302)

<a id="sym-351636"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 100 · prototype

```
UE_API UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(const FManifestSaveResult & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351303)

<a id="sym-351637"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 101 · prototype

```
UE_API UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(FManifestSaveResult && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351304)

<a id="sym-351638"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 103 · prototype

```
UE_API FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(const FManifestSaveResult & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351305)

<a id="sym-351639"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 104 · prototype

```
UE_API FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(FManifestSaveResult && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351306)

<a id="sym-351640"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 107 · prototype

```
UE_API UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(const PREGEN_NS::ManifestSaveResult & InManifestSaveResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351307)

<a id="sym-351641"></a>

## UE::UsdPregen::FManifestSaveResult::FManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 108 · prototype

```
UE_API UE::UsdPregen::FManifestSaveResult::FManifestSaveResult(PREGEN_NS::ManifestSaveResult && InManifestSaveResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351308)

<a id="sym-351642"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 110 · prototype

```
UE_API FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(const PREGEN_NS::ManifestSaveResult & InManifestSaveResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351309)

<a id="sym-351643"></a>

## UE::UsdPregen::FManifestSaveResult::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 111 · prototype

```
UE_API FManifestSaveResult & UE::UsdPregen::FManifestSaveResult::operator =(PREGEN_NS::ManifestSaveResult && InManifestSaveResult)
```

[Разбор связанной реализации](symbols-0352.md#sym-351310)

<a id="sym-351644"></a>

## UE::UsdPregen::FManifestSaveResult::operator PREGEN_NS::ManifestSaveResult

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/ManifestTypes.h, строка 113 · prototype

```
UE_API UE::UsdPregen::FManifestSaveResult::operator PREGEN_NS::ManifestSaveResult() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351311)

<a id="sym-351645"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 39 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0352.md#sym-351314)

<a id="sym-351646"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 40 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const UE::FUsdStage & Stage,const FPregenDiscoveryOptions & Options)
```

[Разбор связанной реализации](symbols-0352.md#sym-351316)

<a id="sym-351647"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 42 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const FSceneDiscovery & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351318)

<a id="sym-351648"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 43 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(FSceneDiscovery && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351319)

<a id="sym-351649"></a>

## UE::UsdPregen::FSceneDiscovery::~FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 44 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::~FSceneDiscovery()
```

[Разбор связанной реализации](symbols-0352.md#sym-351320)

<a id="sym-351650"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 46 · prototype

```
UE_API FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(const FSceneDiscovery & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351321)

<a id="sym-351651"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 47 · prototype

```
UE_API FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(FSceneDiscovery && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351322)

<a id="sym-351652"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 50 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(const PREGEN_NS::SceneDiscovery & InSceneDiscovery)
```

[Разбор связанной реализации](symbols-0352.md#sym-351323)

<a id="sym-351653"></a>

## UE::UsdPregen::FSceneDiscovery::FSceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 51 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::FSceneDiscovery(PREGEN_NS::SceneDiscovery && InSceneDiscovery)
```

[Разбор связанной реализации](symbols-0352.md#sym-351324)

<a id="sym-351654"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 53 · prototype

```
UE_API FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(const PREGEN_NS::SceneDiscovery & InSceneDiscovery)
```

[Разбор связанной реализации](symbols-0352.md#sym-351325)

<a id="sym-351655"></a>

## UE::UsdPregen::FSceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 54 · prototype

```
UE_API FSceneDiscovery & UE::UsdPregen::FSceneDiscovery::operator =(PREGEN_NS::SceneDiscovery && InSceneDiscovery)
```

[Разбор связанной реализации](symbols-0352.md#sym-351326)

<a id="sym-351656"></a>

## UE::UsdPregen::FSceneDiscovery::operator PREGEN_NS::SceneDiscovery&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 56 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::operator PREGEN_NS::SceneDiscovery&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351327)

<a id="sym-351657"></a>

## UE::UsdPregen::FSceneDiscovery::operator const PREGEN_NS::SceneDiscovery&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 57 · prototype

```
UE_API UE::UsdPregen::FSceneDiscovery::operator const PREGEN_NS::SceneDiscovery&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351328)

<a id="sym-351658"></a>

## UE::UsdPregen::FSceneDiscovery::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 61 · prototype

```
UE_API FTargetData UE::UsdPregen::FSceneDiscovery::GetTargetData(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351329)

<a id="sym-351659"></a>

## UE::UsdPregen::FSceneDiscovery::TraverseAndFindTargets

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 63 · prototype

```
UE_API bool UE::UsdPregen::FSceneDiscovery::TraverseAndFindTargets(ResultMap & Results)
```

[Разбор связанной реализации](symbols-0352.md#sym-351330)

<a id="sym-351660"></a>

## UE::UsdPregen::FSceneDiscovery::SaveDiscoveryData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneDiscovery.h, строка 65 · prototype

```
UE_API bool UE::UsdPregen::FSceneDiscovery::SaveDiscoveryData(const FString & Filename)
```

[Разбор связанной реализации](symbols-0352.md#sym-351331)

<a id="sym-351661"></a>

## UE::UsdPregen::FTrackedPrim::FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 42 · prototype

```
UE_API UE::UsdPregen::FTrackedPrim::FTrackedPrim()
```

[Разбор связанной реализации](symbols-0352.md#sym-351339)

<a id="sym-351662"></a>

## UE::UsdPregen::FTrackedPrim::FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 43 · prototype

```
UE_API UE::UsdPregen::FTrackedPrim::FTrackedPrim(FTrackedPrim && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351340)

<a id="sym-351663"></a>

## UE::UsdPregen::FTrackedPrim::~FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 44 · prototype

```
UE_API UE::UsdPregen::FTrackedPrim::~FTrackedPrim()
```

[Разбор связанной реализации](symbols-0352.md#sym-351341)

<a id="sym-351664"></a>

## UE::UsdPregen::FTrackedPrim::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 46 · prototype

```
UE_API FTrackedPrim & UE::UsdPregen::FTrackedPrim::operator =(FTrackedPrim && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351342)

<a id="sym-351665"></a>

## UE::UsdPregen::FTrackedPrim::FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 48 · prototype

```
UE::UsdPregen::FTrackedPrim::FTrackedPrim(const FTrackedPrim &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-351666"></a>

## UE::UsdPregen::FTrackedPrim::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 49 · prototype

```
FTrackedPrim & UE::UsdPregen::FTrackedPrim::operator =(const FTrackedPrim &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-351667"></a>

## UE::UsdPregen::FTrackedPrim::FTrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 52 · prototype

```
UE_API UE::UsdPregen::FTrackedPrim::FTrackedPrim(PREGEN_NS::TrackedPrim && InTrackedPrim)
```

[Разбор связанной реализации](symbols-0352.md#sym-351343)

<a id="sym-351668"></a>

## UE::UsdPregen::FTrackedPrim::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 54 · prototype

```
UE_API FTrackedPrim & UE::UsdPregen::FTrackedPrim::operator =(PREGEN_NS::TrackedPrim && InTrackedPrim)
```

[Разбор связанной реализации](symbols-0352.md#sym-351344)

<a id="sym-351669"></a>

## UE::UsdPregen::FTrackedPrim::HasUnprocessedPermutations

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 58 · prototype

```
UE_API bool UE::UsdPregen::FTrackedPrim::HasUnprocessedPermutations() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351345)

<a id="sym-351670"></a>

## UE::UsdPregen::FTrackedPrim::PrepareNextPermutation

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 59 · prototype

```
UE_API bool UE::UsdPregen::FTrackedPrim::PrepareNextPermutation()
```

[Разбор связанной реализации](symbols-0352.md#sym-351346)

<a id="sym-351671"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 69 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351347)

<a id="sym-351672"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 71 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const FSceneTracker & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351348)

<a id="sym-351673"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 72 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(FSceneTracker && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351349)

<a id="sym-351674"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 73 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const FSceneTrackerWeak & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351350)

<a id="sym-351675"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 74 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(FSceneTrackerWeak && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351351)

<a id="sym-351676"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 76 · prototype

```
UE_API FSceneTrackerBase & UE::UsdPregen::FSceneTrackerBase::operator =(const FSceneTracker & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351677"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 77 · prototype

```
UE_API FSceneTrackerBase & UE::UsdPregen::FSceneTrackerBase::operator =(FSceneTracker && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351678"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 78 · prototype

```
UE_API FSceneTrackerBase & UE::UsdPregen::FSceneTrackerBase::operator =(const FSceneTrackerWeak & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351679"></a>

## UE::UsdPregen::FSceneTrackerBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 79 · prototype

```
UE_API FSceneTrackerBase & UE::UsdPregen::FSceneTrackerBase::operator =(FSceneTrackerWeak && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351680"></a>

## UE::UsdPregen::FSceneTrackerBase::~FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 81 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::~FSceneTrackerBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351356)

<a id="sym-351681"></a>

## UE::UsdPregen::FSceneTrackerBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 83 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::operator bool() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351357)

<a id="sym-351682"></a>

## UE::UsdPregen::FSceneTrackerBase::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 86 · prototype

```
UE_API bool UE::UsdPregen::FSceneTrackerBase::operator ==(const FSceneTrackerBase<OtherPtrType> & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351358)

<a id="sym-351683"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 89 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const PREGEN_NS::SceneTrackerRefPtr & InSceneTracker)
```

[Разбор связанной реализации](symbols-0352.md#sym-351359)

<a id="sym-351684"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 90 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(PREGEN_NS::SceneTrackerRefPtr && InSceneTracker)
```

[Разбор связанной реализации](symbols-0352.md#sym-351360)

<a id="sym-351685"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 91 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(const PREGEN_NS::SceneTrackerWeakPtr & InSceneTracker)
```

[Разбор связанной реализации](symbols-0352.md#sym-351361)

<a id="sym-351686"></a>

## UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 92 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::FSceneTrackerBase(PREGEN_NS::SceneTrackerWeakPtr && InSceneTracker)
```

[Разбор связанной реализации](symbols-0352.md#sym-351362)

<a id="sym-351687"></a>

## UE::UsdPregen::FSceneTrackerBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 94 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::operator PtrType&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351363)

<a id="sym-351688"></a>

## UE::UsdPregen::FSceneTrackerBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 95 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::operator const PtrType&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351364)

<a id="sym-351689"></a>

## UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 97 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerRefPtr() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351365)

<a id="sym-351690"></a>

## UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerWeakPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 98 · prototype

```
UE_API UE::UsdPregen::FSceneTrackerBase::operator PREGEN_NS::SceneTrackerWeakPtr() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351366)

<a id="sym-351691"></a>

## UE::UsdPregen::FSceneTrackerBase::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 102 · prototype

```
UE_API FPregenDiscoveryOptions UE::UsdPregen::FSceneTrackerBase::GetOptions() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351367)

<a id="sym-351692"></a>

## UE::UsdPregen::FSceneTrackerBase::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 104 · prototype

```
UE_API FTargetData UE::UsdPregen::FSceneTrackerBase::GetTargetData(const FTargetUid & TargetId) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351368)

<a id="sym-351693"></a>

## UE::UsdPregen::FSceneTrackerBase::HasErrors

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 106 · prototype

```
UE_API bool UE::UsdPregen::FSceneTrackerBase::HasErrors() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351369)

<a id="sym-351694"></a>

## UE::UsdPregen::FSceneTrackerBase::SaveDataLayer

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 108 · prototype

```
UE_API bool UE::UsdPregen::FSceneTrackerBase::SaveDataLayer(const FString & Filename) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351370)

<a id="sym-351695"></a>

## UE::UsdPregen::FSceneTrackerBase::StartTrackingPrim

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 110 · prototype

```
UE_API FTrackedPrim UE::UsdPregen::FSceneTrackerBase::StartTrackingPrim(const UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0352.md#sym-351371)

<a id="sym-351696"></a>

## UE::UsdPregen::FSceneTrackerBase::SetTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 112 · prototype

```
UE_API void UE::UsdPregen::FSceneTrackerBase::SetTargetCreatedCallback(TFunction<void (const UE::FSdfPath &,const FTargetUid &)> Callback)
```

[Разбор связанной реализации](symbols-0352.md#sym-351372)

<a id="sym-351697"></a>

## UE::UsdPregen::FSceneTrackerBase::RemoveTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/SceneTracker.h, строка 116 · prototype

```
UE_API void UE::UsdPregen::FSceneTrackerBase::RemoveTargetCreatedCallback()
```

[Разбор связанной реализации](symbols-0352.md#sym-351374)

<a id="sym-351698"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 52 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351380)

<a id="sym-351699"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 54 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const FStoragePlugin & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351381)

<a id="sym-351700"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 55 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(FStoragePlugin && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351382)

<a id="sym-351701"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 56 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const FStoragePluginWeak & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351383)

<a id="sym-351702"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 57 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(FStoragePluginWeak && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351384)

<a id="sym-351703"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 59 · prototype

```
UE_API FStoragePluginBase & UE::UsdPregen::FStoragePluginBase::operator =(const FStoragePlugin & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351704"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 60 · prototype

```
UE_API FStoragePluginBase & UE::UsdPregen::FStoragePluginBase::operator =(FStoragePlugin && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351705"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 61 · prototype

```
UE_API FStoragePluginBase & UE::UsdPregen::FStoragePluginBase::operator =(const FStoragePluginWeak & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351706"></a>

## UE::UsdPregen::FStoragePluginBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 62 · prototype

```
UE_API FStoragePluginBase & UE::UsdPregen::FStoragePluginBase::operator =(FStoragePluginWeak && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351707"></a>

## UE::UsdPregen::FStoragePluginBase::~FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 64 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::~FStoragePluginBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351389)

<a id="sym-351708"></a>

## UE::UsdPregen::FStoragePluginBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 66 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::operator bool() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351390)

<a id="sym-351709"></a>

## UE::UsdPregen::FStoragePluginBase::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 69 · prototype

```
UE_API bool UE::UsdPregen::FStoragePluginBase::operator ==(const FStoragePluginBase<OtherPtrType> & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351391)

<a id="sym-351710"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 72 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const PREGEN_NS::StoragePluginRefPtr & InStorage)
```

[Разбор связанной реализации](symbols-0352.md#sym-351392)

<a id="sym-351711"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 73 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(PREGEN_NS::StoragePluginRefPtr && InStorage)
```

[Разбор связанной реализации](symbols-0352.md#sym-351393)

<a id="sym-351712"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 74 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(const PREGEN_NS::StoragePluginWeakPtr & InStorage)
```

[Разбор связанной реализации](symbols-0352.md#sym-351394)

<a id="sym-351713"></a>

## UE::UsdPregen::FStoragePluginBase::FStoragePluginBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 75 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::FStoragePluginBase(PREGEN_NS::StoragePluginWeakPtr && InStorage)
```

[Разбор связанной реализации](symbols-0352.md#sym-351395)

<a id="sym-351714"></a>

## UE::UsdPregen::FStoragePluginBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 77 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::operator PtrType&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351396)

<a id="sym-351715"></a>

## UE::UsdPregen::FStoragePluginBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 78 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::operator const PtrType&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351397)

<a id="sym-351716"></a>

## UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 80 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginRefPtr() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351398)

<a id="sym-351717"></a>

## UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginWeakPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 81 · prototype

```
UE_API UE::UsdPregen::FStoragePluginBase::operator PREGEN_NS::StoragePluginWeakPtr() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351399)

<a id="sym-351718"></a>

## UE::UsdPregen::FStoragePluginBase::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 85 · prototype

```
UE_API bool UE::UsdPregen::FStoragePluginBase::IsValid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351400)

<a id="sym-351719"></a>

## UE::UsdPregen::FStoragePluginBase::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 87 · prototype

```
UE_API bool UE::UsdPregen::FStoragePluginBase::Initialize() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351401)

<a id="sym-351720"></a>

## UE::UsdPregen::FStoragePluginBase::Shutdown

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 89 · prototype

```
UE_API bool UE::UsdPregen::FStoragePluginBase::Shutdown() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351402)

<a id="sym-351721"></a>

## UE::UsdPregen::FStoragePluginBase::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 91 · prototype

```
UE_API FManifestLoadResult UE::UsdPregen::FStoragePluginBase::LoadManifestPayload(const FTargetUid & TargetUid) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351403)

<a id="sym-351722"></a>

## UE::UsdPregen::FStoragePluginBase::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 93 · prototype

```
UE_API FManifestSaveResult UE::UsdPregen::FStoragePluginBase::StoreManifestPayload(const FTargetUid & TargetUid,const FManifestPayload & Payload) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351404)

<a id="sym-351723"></a>

## UE::UsdPregen::FStoragePluginBase::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 98 · prototype

```
UE_API FManifestSaveResult UE::UsdPregen::FStoragePluginBase::PersistManifestPayload(const FTargetUid & TargetUid) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351405)

<a id="sym-351724"></a>

## UE::UsdPregen::FStoragePluginBase::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 100 · prototype

```
UE_API FManifestPayload UE::UsdPregen::FStoragePluginBase::SerializeManifest(const FManifest & Manifest) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351406)

<a id="sym-351725"></a>

## UE::UsdPregen::FStoragePluginBase::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 102 · prototype

```
UE_API FManifest UE::UsdPregen::FStoragePluginBase::DeserializeManifestPayload(const FManifestPayload & Payload) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351407)

<a id="sym-351726"></a>

## UE::UsdPregen::FStoragePluginBase::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 104 · prototype

```
UE_API FString UE::UsdPregen::FStoragePluginBase::GetNameForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351408)

<a id="sym-351727"></a>

## UE::UsdPregen::FStoragePluginBase::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 110 · prototype

```
UE_API FString UE::UsdPregen::FStoragePluginBase::GetPackageSubPathForUAsset(const FTargetUid & TargetUid,const TArray<FExtAssetDefinition> & Definitions,const FString & AssetType) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351409)

<a id="sym-351728"></a>

## UE::UsdPregen::FStoragePluginBase::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePlugin.h, строка 116 · prototype

```
UE_API FString UE::UsdPregen::FStoragePluginBase::GetPathForManifest(const FTargetUid & TargetUid) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351410)

<a id="sym-351729"></a>

## UE::UsdPregen::FStoragePluginAdapter::FStoragePluginAdapter

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 35 · prototype

```
UE_API UE::UsdPregen::FStoragePluginAdapter::FStoragePluginAdapter(const TSharedRef<IStoragePlugin,ESPMode::ThreadSafe> & InStoragePlugin)
```

[Разбор связанной реализации](symbols-0352.md#sym-351411)

<a id="sym-351730"></a>

## UE::UsdPregen::FStoragePluginAdapter::~FStoragePluginAdapter

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 39 · prototype

```
UE_API UE::UsdPregen::FStoragePluginAdapter::~FStoragePluginAdapter()
```

[Разбор связанной реализации](symbols-0352.md#sym-351412)

<a id="sym-351731"></a>

## UE::UsdPregen::FStoragePluginAdapter::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 41 · prototype

```
UE_API PREGEN_NS::ManifestLoadResult UE::UsdPregen::FStoragePluginAdapter::LoadManifestPayload(const PREGEN_NS::TargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351413)

<a id="sym-351732"></a>

## UE::UsdPregen::FStoragePluginAdapter::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 45 · prototype

```
UE_API PREGEN_NS::ManifestSaveResult UE::UsdPregen::FStoragePluginAdapter::StoreManifestPayload(const PREGEN_NS::TargetUid & TargetUid,const PREGEN_NS::ManifestPayload & Payload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351414)

<a id="sym-351733"></a>

## UE::UsdPregen::FStoragePluginAdapter::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 50 · prototype

```
UE_API PREGEN_NS::ManifestSaveResult UE::UsdPregen::FStoragePluginAdapter::PersistManifestPayload(const PREGEN_NS::TargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351415)

<a id="sym-351734"></a>

## UE::UsdPregen::FStoragePluginAdapter::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 54 · prototype

```
UE_API PREGEN_NS::ManifestPayload UE::UsdPregen::FStoragePluginAdapter::SerializeManifest(const PREGEN_NS::Manifest & Manifest)
```

[Разбор связанной реализации](symbols-0352.md#sym-351416)

<a id="sym-351735"></a>

## UE::UsdPregen::FStoragePluginAdapter::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 58 · prototype

```
UE_API PREGEN_NS::Manifest UE::UsdPregen::FStoragePluginAdapter::DeserializeManifestPayload(const PREGEN_NS::ManifestPayload & Payload)
```

[Разбор связанной реализации](symbols-0352.md#sym-351417)

<a id="sym-351736"></a>

## UE::UsdPregen::FStoragePluginAdapter::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 62 · prototype

```
UE_API std::string UE::UsdPregen::FStoragePluginAdapter::GetNameForUAsset(const PREGEN_NS::TargetUid & TargetUid,const std::vector<const PREGEN_NS::ExtAssetDefinition * > & ExtAssetDefinitions,const std::string & AssetType)
```

[Разбор связанной реализации](symbols-0352.md#sym-351418)

<a id="sym-351737"></a>

## UE::UsdPregen::FStoragePluginAdapter::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 68 · prototype

```
UE_API std::string UE::UsdPregen::FStoragePluginAdapter::GetPackageSubPathForUAsset(const PREGEN_NS::TargetUid & TargetUid,const std::vector<const PREGEN_NS::ExtAssetDefinition * > & ExtAssetDefinitions,const std::string & AssetType)
```

[Разбор связанной реализации](symbols-0352.md#sym-351419)

<a id="sym-351738"></a>

## UE::UsdPregen::FStoragePluginAdapter::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 74 · prototype

```
UE_API std::string UE::UsdPregen::FStoragePluginAdapter::GetPathForManifest(const PREGEN_NS::TargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351420)

<a id="sym-351739"></a>

## UE::UsdPregen::MakeStoragePluginAdapter

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginAdapter.h, строка 82 · prototype

```
UE_API PREGEN_NS::StoragePluginRefPtr UE::UsdPregen::MakeStoragePluginAdapter(const TSharedRef<IStoragePlugin,ESPMode::ThreadSafe> & InStoragePlugin)
```

[Разбор связанной реализации](symbols-0352.md#sym-351421)

<a id="sym-351740"></a>

## UE::UsdPregen::FStoragePluginRegistry::FStoragePluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginRegistry.h, строка 27 · prototype

```
UE_API UE::UsdPregen::FStoragePluginRegistry::FStoragePluginRegistry()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-351741"></a>

## UE::UsdPregen::FStoragePluginRegistry::FStoragePluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginRegistry.h, строка 30 · prototype

```
UE_API UE::UsdPregen::FStoragePluginRegistry::FStoragePluginRegistry(PREGEN_NS::StoragePluginRegistry * InRegistry)
```

[Разбор связанной реализации](symbols-0352.md#sym-351424)

<a id="sym-351742"></a>

## UE::UsdPregen::FStoragePluginRegistry::operator PREGEN_NS::StoragePluginRegistry*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginRegistry.h, строка 32 · prototype

```
UE_API UE::UsdPregen::FStoragePluginRegistry::operator PREGEN_NS::StoragePluginRegistry*()
```

[Разбор связанной реализации](symbols-0352.md#sym-351425)

<a id="sym-351743"></a>

## UE::UsdPregen::FStoragePluginRegistry::operator const PREGEN_NS::StoragePluginRegistry*

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginRegistry.h, строка 33 · prototype

```
UE_API UE::UsdPregen::FStoragePluginRegistry::operator const PREGEN_NS::StoragePluginRegistry*() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351426)

<a id="sym-351744"></a>

## UE::UsdPregen::FStoragePluginRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginRegistry.h, строка 37 · prototype

```
UE_API FStoragePluginRegistry UE::UsdPregen::FStoragePluginRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0352.md#sym-351427)

<a id="sym-351745"></a>

## UE::UsdPregen::FStoragePluginRegistry::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginRegistry.h, строка 39 · prototype

```
UE_API bool UE::UsdPregen::FStoragePluginRegistry::RegisterFactory(const FString & Name,FCreateStoragePluginFunction Factory)
```

[Разбор связанной реализации](symbols-0352.md#sym-351428)

<a id="sym-351746"></a>

## UE::UsdPregen::FStoragePluginRegistry::Create

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/StoragePluginRegistry.h, строка 44 · prototype

```
UE_API FStoragePlugin UE::UsdPregen::FStoragePluginRegistry::Create(const FPregenStorageOptions & Options) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351431)

<a id="sym-351747"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 55 · prototype

```
UE_API UE::UsdPregen::FTargetUid::FTargetUid()
```

[Разбор связанной реализации](symbols-0352.md#sym-351443)

<a id="sym-351748"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 57 · prototype

```
UE_API UE::UsdPregen::FTargetUid::FTargetUid(const FTargetUid & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351444)

<a id="sym-351749"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 58 · prototype

```
UE_API UE::UsdPregen::FTargetUid::FTargetUid(FTargetUid && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351445)

<a id="sym-351750"></a>

## UE::UsdPregen::FTargetUid::~FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 59 · prototype

```
UE_API UE::UsdPregen::FTargetUid::~FTargetUid()
```

[Разбор связанной реализации](symbols-0352.md#sym-351446)

<a id="sym-351751"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 61 · prototype

```
UE_API FTargetUid & UE::UsdPregen::FTargetUid::operator =(const FTargetUid & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351447)

<a id="sym-351752"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 62 · prototype

```
UE_API FTargetUid & UE::UsdPregen::FTargetUid::operator =(FTargetUid && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351448)

<a id="sym-351753"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 64 · prototype

```
UE_API UE::UsdPregen::FTargetUid::FTargetUid(const FString & DefinitionUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351449)

<a id="sym-351754"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 65 · prototype

```
UE_API UE::UsdPregen::FTargetUid::FTargetUid(const FString & DefinitionUid,const FString & PermutationUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351450)

<a id="sym-351755"></a>

## UE::UsdPregen::FTargetUid::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 67 · prototype

```
UE_API bool UE::UsdPregen::FTargetUid::operator ==(const FTargetUid & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351457)

<a id="sym-351756"></a>

## UE::UsdPregen::FTargetUid::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 68 · prototype

```
UE_API bool UE::UsdPregen::FTargetUid::operator !=(const FTargetUid & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351458)

<a id="sym-351757"></a>

## UE::UsdPregen::FTargetUid::operator <

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 69 · prototype

```
UE_API bool UE::UsdPregen::FTargetUid::operator <(const FTargetUid & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351459)

<a id="sym-351758"></a>

## UE::UsdPregen::FTargetUid::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 71 · prototype

```
UE_API UE::UsdPregen::FTargetUid::operator bool() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351460)

<a id="sym-351759"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 74 · prototype

```
UE_API UE::UsdPregen::FTargetUid::FTargetUid(const PREGEN_NS::TargetUid & InTargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351451)

<a id="sym-351760"></a>

## UE::UsdPregen::FTargetUid::FTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 75 · prototype

```
UE_API UE::UsdPregen::FTargetUid::FTargetUid(PREGEN_NS::TargetUid && InTargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351452)

<a id="sym-351761"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 77 · prototype

```
UE_API FTargetUid & UE::UsdPregen::FTargetUid::operator =(const PREGEN_NS::TargetUid & InTargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351453)

<a id="sym-351762"></a>

## UE::UsdPregen::FTargetUid::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 78 · prototype

```
UE_API FTargetUid & UE::UsdPregen::FTargetUid::operator =(PREGEN_NS::TargetUid && InTargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351454)

<a id="sym-351763"></a>

## UE::UsdPregen::FTargetUid::operator PREGEN_NS::TargetUid&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 80 · prototype

```
UE_API UE::UsdPregen::FTargetUid::operator PREGEN_NS::TargetUid&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351455)

<a id="sym-351764"></a>

## UE::UsdPregen::FTargetUid::operator const PREGEN_NS::TargetUid&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 81 · prototype

```
UE_API UE::UsdPregen::FTargetUid::operator const PREGEN_NS::TargetUid&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351456)

<a id="sym-351765"></a>

## UE::UsdPregen::FTargetUid::GetDefinitionUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 85 · prototype

```
UE_API FString UE::UsdPregen::FTargetUid::GetDefinitionUid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351461)

<a id="sym-351766"></a>

## UE::UsdPregen::FTargetUid::GetPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 86 · prototype

```
UE_API FString UE::UsdPregen::FTargetUid::GetPermutationUid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351462)

<a id="sym-351767"></a>

## UE::UsdPregen::FTargetUid::HasPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 87 · prototype

```
UE_API bool UE::UsdPregen::FTargetUid::HasPermutationUid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351463)

<a id="sym-351768"></a>

## UE::UsdPregen::FTargetUid::GetString

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 88 · prototype

```
UE_API FString UE::UsdPregen::FTargetUid::GetString() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351464)

<a id="sym-351769"></a>

## UE::UsdPregen::FTargetUid::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 89 · prototype

```
UE_API bool UE::UsdPregen::FTargetUid::IsValid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351465)

<a id="sym-351770"></a>

## UE::UsdPregen::GetTypeHash

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 95 · prototype

```
UE_API uint32 UE::UsdPregen::GetTypeHash(const FTargetUid & TargetUid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351466)

<a id="sym-351771"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 133 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry()
```

[Разбор связанной реализации](symbols-0352.md#sym-351467)

<a id="sym-351772"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 135 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(const FTargetDefinitionEntry & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351468)

<a id="sym-351773"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 136 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(FTargetDefinitionEntry && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351469)

<a id="sym-351774"></a>

## UE::UsdPregen::FTargetDefinitionEntry::~FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 137 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::~FTargetDefinitionEntry()
```

[Разбор связанной реализации](symbols-0352.md#sym-351470)

<a id="sym-351775"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 139 · prototype

```
UE_API FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(const FTargetDefinitionEntry & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351471)

<a id="sym-351776"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 140 · prototype

```
UE_API FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(FTargetDefinitionEntry && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351472)

<a id="sym-351777"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 142 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(const FString & DefinitionUid,const UE::FSdfPath & ScenePath)
```

[Разбор связанной реализации](symbols-0352.md#sym-351473)

<a id="sym-351778"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 145 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(const PREGEN_NS::TargetDefinitionEntry & InTargetDefinitionEntry)
```

[Разбор связанной реализации](symbols-0352.md#sym-351474)

<a id="sym-351779"></a>

## UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 146 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::FTargetDefinitionEntry(PREGEN_NS::TargetDefinitionEntry && InTargetDefinitionEntry)
```

[Разбор связанной реализации](symbols-0352.md#sym-351475)

<a id="sym-351780"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 148 · prototype

```
UE_API FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(const PREGEN_NS::TargetDefinitionEntry & InTargetDefinitionEntry)
```

[Разбор связанной реализации](symbols-0352.md#sym-351476)

<a id="sym-351781"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 149 · prototype

```
UE_API FTargetDefinitionEntry & UE::UsdPregen::FTargetDefinitionEntry::operator =(PREGEN_NS::TargetDefinitionEntry && InTargetDefinitionEntry)
```

[Разбор связанной реализации](symbols-0352.md#sym-351477)

<a id="sym-351782"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator PREGEN_NS::TargetDefinitionEntry&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 151 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::operator PREGEN_NS::TargetDefinitionEntry&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351478)

<a id="sym-351783"></a>

## UE::UsdPregen::FTargetDefinitionEntry::operator const PREGEN_NS::TargetDefinitionEntry&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 152 · prototype

```
UE_API UE::UsdPregen::FTargetDefinitionEntry::operator const PREGEN_NS::TargetDefinitionEntry&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351479)

<a id="sym-351784"></a>

## UE::UsdPregen::FTargetDefinitionEntry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 156 · prototype

```
UE_API FExtAssetDefinition UE::UsdPregen::FTargetDefinitionEntry::GetDefinition() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351480)

<a id="sym-351785"></a>

## UE::UsdPregen::FTargetDefinitionEntry::GetScenePath

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 157 · prototype

```
UE_API UE::FSdfPath UE::UsdPregen::FTargetDefinitionEntry::GetScenePath() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351481)

<a id="sym-351786"></a>

## UE::UsdPregen::FTargetDefinitionEntry::GetPermutationOps

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 162 · prototype

```
UE_API TArray<FPermutationOp> UE::UsdPregen::FTargetDefinitionEntry::GetPermutationOps() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351482)

Комментарий исходника

```
Returns the lightweight permutation ops attached to this info.

May be empty when no permutation ops are associated with this scope.
```

<a id="sym-351787"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 172 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351483)

<a id="sym-351788"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 174 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(const FTargetData & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351484)

<a id="sym-351789"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 175 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(FTargetData && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351485)

<a id="sym-351790"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 176 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(const FTargetDataWeak & Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351486)

<a id="sym-351791"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 177 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(FTargetDataWeak && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351487)

<a id="sym-351792"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 179 · prototype

```
UE_API FTargetDataBase & UE::UsdPregen::FTargetDataBase::operator =(const FTargetData & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351793"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 180 · prototype

```
UE_API FTargetDataBase & UE::UsdPregen::FTargetDataBase::operator =(FTargetData && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351794"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 181 · prototype

```
UE_API FTargetDataBase & UE::UsdPregen::FTargetDataBase::operator =(const FTargetDataWeak & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351795"></a>

## UE::UsdPregen::FTargetDataBase::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 182 · prototype

```
UE_API FTargetDataBase & UE::UsdPregen::FTargetDataBase::operator =(FTargetDataWeak && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-351796"></a>

## UE::UsdPregen::FTargetDataBase::~FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 184 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::~FTargetDataBase()
```

[Разбор связанной реализации](symbols-0352.md#sym-351492)

<a id="sym-351797"></a>

## UE::UsdPregen::FTargetDataBase::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 186 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::operator bool() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351493)

<a id="sym-351798"></a>

## UE::UsdPregen::FTargetDataBase::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 189 · prototype

```
UE_API bool UE::UsdPregen::FTargetDataBase::operator ==(const FTargetDataBase<OtherPtrType> & Other) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351494)

<a id="sym-351799"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 192 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(const PREGEN_NS::TargetDataRefPtr & InTargetData)
```

[Разбор связанной реализации](symbols-0352.md#sym-351495)

<a id="sym-351800"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 193 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(PREGEN_NS::TargetDataRefPtr && InTargetData)
```

[Разбор связанной реализации](symbols-0352.md#sym-351496)

<a id="sym-351801"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 194 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(const PREGEN_NS::TargetDataWeakPtr & InTargetData)
```

[Разбор связанной реализации](symbols-0352.md#sym-351497)

<a id="sym-351802"></a>

## UE::UsdPregen::FTargetDataBase::FTargetDataBase

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 195 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::FTargetDataBase(PREGEN_NS::TargetDataWeakPtr && InTargetData)
```

[Разбор связанной реализации](symbols-0352.md#sym-351498)

<a id="sym-351803"></a>

## UE::UsdPregen::FTargetDataBase::operator PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 197 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::operator PtrType&()
```

[Разбор связанной реализации](symbols-0352.md#sym-351499)

<a id="sym-351804"></a>

## UE::UsdPregen::FTargetDataBase::operator const PtrType&

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 198 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::operator const PtrType&() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351500)

<a id="sym-351805"></a>

## UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataRefPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 200 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataRefPtr() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351501)

<a id="sym-351806"></a>

## UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataWeakPtr

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 201 · prototype

```
UE_API UE::UsdPregen::FTargetDataBase::operator PREGEN_NS::TargetDataWeakPtr() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351502)

<a id="sym-351807"></a>

## UE::UsdPregen::FTargetDataBase::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 205 · prototype

```
UE_API bool UE::UsdPregen::FTargetDataBase::IsValid() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351503)

<a id="sym-351808"></a>

## UE::UsdPregen::FTargetDataBase::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 207 · prototype

```
UE_API FTargetUid UE::UsdPregen::FTargetDataBase::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351504)

<a id="sym-351809"></a>

## UE::UsdPregen::FTargetDataBase::NumDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 208 · prototype

```
UE_API int32 UE::UsdPregen::FTargetDataBase::NumDefinitionEntries() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351505)

<a id="sym-351810"></a>

## UE::UsdPregen::FTargetDataBase::GetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 209 · prototype

```
UE_API FTargetDefinitionEntry UE::UsdPregen::FTargetDataBase::GetDefinitionEntry(size_t Index) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351506)

<a id="sym-351811"></a>

## UE::UsdPregen::FTargetDataBase::GetDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 210 · prototype

```
UE_API TArray<FTargetDefinitionEntry> UE::UsdPregen::FTargetDataBase::GetDefinitionEntries() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351507)

<a id="sym-351812"></a>

## UE::UsdPregen::FTargetDataBase::GetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 211 · prototype

```
UE_API TArray<FTargetUid> UE::UsdPregen::FTargetDataBase::GetDependencies() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351508)

<a id="sym-351813"></a>

## UE::UsdPregen::FTargetDataBase::GetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 214 · prototype

```
UE_API TArray<FString> UE::UsdPregen::FTargetDataBase::GetEncapsulatedDefinitionPaths() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351509)

Комментарий исходника

```
Returns the encapsulated definition paths as scene-path strings.
```

<a id="sym-351814"></a>

## UE::UsdPregen::FTargetDataBase::GetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 217 · prototype

```
UE_API TArray<FString> UE::UsdPregen::FTargetDataBase::GetUnencapsulatedDefinitionPaths() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351510)

Комментарий исходника

```
Returns the unencapsulated definition paths as scene-path strings.
```

<a id="sym-351815"></a>

## UE::UsdPregen::FTargetDataBase::GetPermutationOverlay

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 219 · prototype

```
UE_API UE::FSdfLayer UE::UsdPregen::FTargetDataBase::GetPermutationOverlay() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351511)

<a id="sym-351816"></a>

## UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 242 · prototype

```
UE_API UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder(const FTargetUid & Uid)
```

[Разбор связанной реализации](symbols-0352.md#sym-351513)

<a id="sym-351817"></a>

## UE::UsdPregen::FTargetDataBuilder::~FTargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 243 · prototype

```
UE_API UE::UsdPregen::FTargetDataBuilder::~FTargetDataBuilder()
```

[Разбор связанной реализации](symbols-0352.md#sym-351514)

<a id="sym-351818"></a>

## UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 245 · prototype

```
UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder(const FTargetDataBuilder &)
```

Явное объявление · строки 245–245

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-351819"></a>

## UE::UsdPregen::FTargetDataBuilder::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 246 · prototype

```
FTargetDataBuilder & UE::UsdPregen::FTargetDataBuilder::operator =(const FTargetDataBuilder &)
```

Явное объявление · строки 246–246

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-351820"></a>

## UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 248 · prototype

```
UE_API UE::UsdPregen::FTargetDataBuilder::FTargetDataBuilder(FTargetDataBuilder && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351515)

<a id="sym-351821"></a>

## UE::UsdPregen::FTargetDataBuilder::operator =

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 249 · prototype

```
UE_API FTargetDataBuilder & UE::UsdPregen::FTargetDataBuilder::operator =(FTargetDataBuilder && Other)
```

[Разбор связанной реализации](symbols-0352.md#sym-351516)

<a id="sym-351822"></a>

## UE::UsdPregen::FTargetDataBuilder::AddInfo

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 252 · prototype

```
UE_API void UE::UsdPregen::FTargetDataBuilder::AddInfo(const FString & DefinitionUid,const UE::FSdfPath & ScenePath,const TArray<FPermutationOp> & Ops)
```

[Разбор связанной реализации](symbols-0352.md#sym-351517)

Комментарий исходника

```
Adds a TargetDefinitionEntry entry with its associated permutation ops.
```

<a id="sym-351823"></a>

## UE::UsdPregen::FTargetDataBuilder::SetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 256 · prototype

```
UE_API void UE::UsdPregen::FTargetDataBuilder::SetDependencies(const TArray<FTargetUid> & Dependencies)
```

[Разбор связанной реализации](symbols-0352.md#sym-351518)

<a id="sym-351824"></a>

## UE::UsdPregen::FTargetDataBuilder::SetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 260 · prototype

```
UE_API void UE::UsdPregen::FTargetDataBuilder::SetEncapsulatedDefinitionPaths(const TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-0352.md#sym-351519)

Комментарий исходника

```
Replaces the encapsulated definition path set. Invalid path
strings are skipped with a warning.
```

<a id="sym-351825"></a>

## UE::UsdPregen::FTargetDataBuilder::SetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 264 · prototype

```
UE_API void UE::UsdPregen::FTargetDataBuilder::SetUnencapsulatedDefinitionPaths(const TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-0352.md#sym-351520)

Комментарий исходника

```
Replaces the unencapsulated definition path set. Invalid path
strings are skipped with a warning.
```

<a id="sym-351826"></a>

## UE::UsdPregen::FTargetDataBuilder::Build

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/Public/UsdPregenWrappers/Target.h, строка 270 · prototype

```
UE_API FTargetData UE::UsdPregen::FTargetDataBuilder::Build()
```

[Разбор связанной реализации](symbols-0352.md#sym-351521)

Комментарий исходника

```
Finalizes construction and returns the populated FTargetData.

The builder is consumed by this call - subsequent invocations
return an empty FTargetData.
```

<a id="sym-351827"></a>

## GetAttachedActors

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 14 · function

```
void GetAttachedActors(AActor * Actor,bool bRecurseChildren,TSet<AActor * > & OutActors)
```

AST · строки 14–27

```
16 Объявляет — TArray< AActor* > ChildrenActors;
17 Вызывает Actor->GetAttachedActors( ChildrenActors )
18 Перебор — for ( AActor* ChildActor : ChildrenActors )
20   Вызывает OutActors.Add( ChildActor )
22   Если ( bRecurseChildren )
24     Вызывает GetAttachedActors( ChildActor, bRecurseChildren, OutActors )
```

<a id="sym-351828"></a>

## GetDescendantsAtN

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 28 · function

```
TArray<AActor * > GetDescendantsAtN(AActor * Actor,int Rank,bool AddIntermediaries)
```

AST · строки 28–54

```
30 Объявляет — const int CurrentRank=Rank-1;
31 Объявляет — TArray<AActor*> Result;
32 Объявляет — TArray<AActor*> Children;
33 Вызывает Actor->GetAttachedActors(Children)
34 Если (CurrentRank>0)
36   Перебор — for (AActor* Child:Children)
38     Вызывает Result.Append(GetDescendantsAtN(Child,CurrentRank,AddIntermediaries))
41 Иначе
43   Вызывает Result.Add(Actor)
45 Если (AddIntermediaries)
47   Вызывает Result.AddUnique(Actor)
49 Возвращает Result
```

<a id="sym-351829"></a>

## UBaseActorFilter::Filter_Implementation

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 56 · function

```
TArray<AActor * > UBaseActorFilter::Filter_Implementation(const TArray<AActor * > & Source)
```

AST · строки 56–59

```
58 Возвращает Source
```

<a id="sym-351830"></a>

## UBaseActorFilter::FilterUnit_Implementation

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 61 · function

```
bool UBaseActorFilter::FilterUnit_Implementation(AActor * Source)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-351831"></a>

## UGetAllDescendants::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 66 · function

```
TArray<AActor * > UGetAllDescendants::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 66–74

```
68 Объявляет — TSet<AActor*> Result;
69 Перебор — for (AActor* Actor:Source)
71   Вызывает GetAttachedActors(Actor,true,Result)
73 Возвращает Result.Array()
```

<a id="sym-351832"></a>

## UGetParents::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 76 · function

```
TArray<AActor * > UGetParents::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 76–85

```
78 Объявляет — TSet<AActor*> Result;
79 Перебор — for (AActor* Actor:Source)
81   Вызывает Result.Add(Actor->GetAttachParentActor())
83 Вызывает Result.Remove(nullptr)
84 Возвращает Result.Array()
```

<a id="sym-351833"></a>

## UHasAttachedActor::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 87 · function

```
TArray<AActor * > UHasAttachedActor::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 87–101

```
89 Объявляет — TSet<AActor*> Result;
90 Перебор — for (AActor* Actor:Source)
92   Объявляет — TArray<AActor*> Children;
93   Вызывает Actor->GetAttachedActors(Children)
94   Если (Children.Num()>0)
96     Вызывает Result.Add(Actor)
100 Возвращает Result.Array()
```

<a id="sym-351834"></a>

## UHasComponentOfClass::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 103 · function

```
TArray<AActor * > UHasComponentOfClass::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 103–117

```
105 Объявляет — TSet<AActor*> Result;
106 Перебор — for (AActor* Actor:Source)
108   Объявляет — TArray<UActorComponent*> Components;
109   Вызывает Actor->GetComponents(ComponentClass,Components)
110   Если (Components.Num()>0)
112     Вызывает Result.Add(Actor)
116 Возвращает Result.Array()
```

<a id="sym-351835"></a>

## UHasMetadataByKey::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 119 · function

```
TArray<AActor * > UHasMetadataByKey::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 119–132

```
121 Объявляет — TSet<AActor*> Result;
122 Перебор — for (AActor* Actor:Source)
124   Объявляет — FString Value=UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey(Actor,Key);
125   Если (!Value.IsEmpty())
127     Вызывает Result.Add(Actor)
131 Возвращает Result.Array()
```

<a id="sym-351836"></a>

## UHasMetadataByKeyAndValue::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 134 · function

```
TArray<AActor * > UHasMetadataByKeyAndValue::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 134–147

```
136 Объявляет — TSet<AActor*> Result;
137 Перебор — for (AActor* Actor:Source)
139   Объявляет — FString RetValue=UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey(Actor,Key);
140   Если (RetValue==Value)
142     Вызывает Result.Add(Actor)
146 Возвращает Result.Array()
```

<a id="sym-351837"></a>

## UIsClassOf::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 149 · function

```
TArray<AActor * > UIsClassOf::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 149–161

```
151 Объявляет — TSet<AActor*> Result;
152 Перебор — for (AActor* Actor:Source)
154   Если ( Actor->GetClass()==ActorClass || (ChildClass && Actor->GetClass()->IsChildOf(ActorClass)))
156     Вызывает Result.Add(Actor)
160 Возвращает Result.Array()
```

<a id="sym-351838"></a>

## UGetNDescendants::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 163 · function

```
TArray<AActor * > UGetNDescendants::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 163–171

```
165 Объявляет — TSet<AActor*> Result;
166 Перебор — for (AActor* Actor:Source)
168   Вызывает Result.Append(GetDescendantsAtN(Actor,N+1,AddIntermediaries))
170 Возвращает Result.Array()
```

<a id="sym-351839"></a>

## UHasMetadataByKeyAndValueDropDown::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 173 · function

```
TArray<AActor * > UHasMetadataByKeyAndValueDropDown::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 173–272

```
175 Объявляет — TSet<AActor*> Result;
176 Объявляет — TMap<FString,TArray<AActor*>> ActorSortByValue;
177 Объявляет — TArray<UDatasmithAssetUserData*> UserDatas;
178 Объявляет — TSet<FName> TotalKeys;
179 Вызывает UDatasmithContentBlueprintLibrary::GetAllDatasmithUserData(AActor::StaticClass(),UserDatas)
180 Перебор — for (UDatasmithAssetUserData* UserData:UserDatas)
182   Объявляет — TArray<FName> Keys;
183   Вызывает UserData->MetaData.GenerateKeyArray(Keys)
184   Вызывает TotalKeys.Append(Keys)
186 Объявляет — FName SelectedKey=NAME_None;
187 Объявляет — TSharedRef<SVerticalBox> KeyList = SNew(SVerticalBox);
188 Объявляет — const ISlateStyle& EditorStyle=FAppStyle::Get();
189 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(FText::FromString("Select a Key")) .ClientSize(FVector2D(100.f, FMath::Max(25.f * ActorSortByValue.Num(),300.0f))) .IsTopmostWindow(true);
194 Перебор — for (FName Key : TotalKeys)
195   Операция — KeyList->AddSlot() [ SNew(SButton) .Text(FText::FromName(Key)) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(EditorStyle, "PropertyEditor.AssetComboStyle") .ForegroundColor(EditorStyle.GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnClicked_Lambda([Key, Window, &SelectedKey]()->FReply { SelectedKey=Key; Window->RequestDestroyWindow(); return FReply::Handled(); }) ]
211 Вызывает Window->SetContent( SNew(SScrollBox) +SScrollBox::Slot() [ KeyList ] )
218 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
219 Если (SelectedKey==NAME_None)
221   Возвращает TArray<AActor*>()
227 Перебор — for (AActor* Actor:Source)
229   Объявляет — FString Value=UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey(Actor,SelectedKey);
230   Если (!Value.IsEmpty())
232     Вызывает ActorSortByValue.FindOrAdd(Value).Add(Actor)
236 Записывает в Window значение SNew(SWindow) .Title(FText::FromString("Select a value")) .ClientSize(FVector2D(100.f, FMath::Max(25.f * ActorSortByValue.Num(),300.0f))) .IsTopmostWindow(true)
241 Объявляет — TSharedRef<SVerticalBox> ValueList = SNew(SVerticalBox);
242 Объявляет — TArray<FString> Values;
243 Вызывает ActorSortByValue.GenerateKeyArray(Values)
244 Объявляет — FString SelectedValue;
245 Перебор — for (const FString& Value : Values)
246   Операция — ValueList->AddSlot() [ SNew(SButton) .Text(FText::FromString(Value)) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(EditorStyle, "PropertyEditor.AssetComboStyle") .ForegroundColor(EditorStyle.GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnClicked_Lambda([Value, Window, &SelectedValue]()->FReply { SelectedValue=Value; Window->RequestDestroyWindow(); return FReply::Handled(); }) ]
262 Вызывает Window->SetContent( SNew(SScrollBox) +SScrollBox::Slot() [ ValueList ] )
269 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
270 Возвращает ActorSortByValue.FindOrAdd(SelectedValue)
```

<a id="sym-351840"></a>

## UHasMetadataByKeyAndValueDropDown::FilterImpl::__anon2903fde20102

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 204 · function

```
FReply UHasMetadataByKeyAndValueDropDown::FilterImpl::__anon2903fde20102()
```

Лямбда AST · строки 204–208

```
203 Захват лямбды — [Key, Window, &SelectedKey]
205 Записывает в SelectedKey значение Key
206 Вызывает Window->RequestDestroyWindow()
207 Возвращает FReply::Handled()
```

<a id="sym-351841"></a>

## UHasMetadataByKeyAndValueDropDown::FilterImpl::__anon2903fde20202

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 255 · function

```
FReply UHasMetadataByKeyAndValueDropDown::FilterImpl::__anon2903fde20202()
```

Лямбда AST · строки 255–259

```
254 Захват лямбды — [Value, Window, &SelectedValue]
256 Записывает в SelectedValue значение Value
257 Вызывает Window->RequestDestroyWindow()
258 Возвращает FReply::Handled()
```

<a id="sym-351842"></a>

## UEmptyStaticMeshActor::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ActorFilter/BaseActorFilter.cpp, строка 273 · function

```
TArray<AActor * > UEmptyStaticMeshActor::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 273–284

```
275 Объявляет — TArray<AActor*> Dest;
276 Перебор — for (AActor* Cur:Source)
278   Если (Cur->IsA(AStaticMeshActor::StaticClass()) && Cast<AStaticMeshActor>(Cur)->GetStaticMeshComponent()->GetStaticMesh()==nullptr)
280     Вызывает Dest.Add(Cur)
283 Возвращает Dest
```

<a id="sym-351843"></a>

## UAssignToLayer::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLayer.cpp, строка 13 · function

```
void UAssignToLayer::Execute()
```

AST · строки 13–68

```
16 Объявляет — ULayersSubsystem* LayersSubsystem = GEditor->GetEditorSubsystem<ULayersSubsystem>();
18 Если (LayersSubsystem == nullptr)
20   Вызывает UE_LOGF(LogUserToolBoxBasicCommand, Warning, "Could no retrieve LayersSubsystem")
21   Завершает вызов без значения
23 Объявляет — const ISlateStyle& EditorStyle=FAppStyle::Get();
24 Объявляет — TArray<TWeakObjectPtr<ULayer>> Layers;
25 Вызывает LayersSubsystem->AddAllLayersTo(Layers)
27 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("UTBAssignToLayer", "SelectLayer", "Select Layer")) .ClientSize(FVector2D(100.f, 30.f * (Layers.Num()+1))) .IsTopmostWindow(true);
32 Объявляет — TSharedRef<SVerticalBox> LayerList = SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SEditableTextBox) .OnTextCommitted(FOnTextCommitted::CreateLambda([Window, LayersSubsystem](const FText& NewText,ETextCommit::Type CommitType) { LayersSubsystem->AddSelectedActorsToLayer(*NewText.ToString()); Window->RequestDestroyWindow(); })) ];
44 Перебор — for (TWeakObjectPtr<ULayer> Layer : Layers)
45   Операция — LayerList->AddSlot() [ SNew(SButton) .Text(FText::FromName(GetLayerName(Layer))) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(EditorStyle, "PropertyEditor.AssetComboStyle") .ForegroundColor(EditorStyle.GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnClicked_Lambda([Layer, Window, LayersSubsystem, this]()->FReply { LayersSubsystem->AddSelectedActorsToLayer(GetLayerName(Layer)); Window->RequestDestroyWindow(); return FReply::Handled(); }) ]
63 Вызывает Window->SetContent(LayerList)
65 Вызывает GEditor->EditorAddModalWindow(Window)
67 Завершает вызов без значения
```

<a id="sym-351844"></a>

## UAssignToLayer::Execute::__anona2bc2fdf0102

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLayer.cpp, строка 37 · function

```
UAssignToLayer::Execute::__anona2bc2fdf0102(const FText& NewText,ETextCommit::Type CommitType)
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [Window, LayersSubsystem]
38 Вызывает LayersSubsystem->AddSelectedActorsToLayer(*NewText.ToString())
39 Вызывает Window->RequestDestroyWindow()
```

<a id="sym-351845"></a>

## UAssignToLayer::Execute::__anona2bc2fdf0202

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLayer.cpp, строка 54 · function

```
FReply UAssignToLayer::Execute::__anona2bc2fdf0202()
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [Layer, Window, LayersSubsystem, this]
55 Вызывает LayersSubsystem->AddSelectedActorsToLayer(GetLayerName(Layer))
57 Вызывает Window->RequestDestroyWindow()
58 Возвращает FReply::Handled()
```

<a id="sym-351846"></a>

## UAssignToLayer::GetLayerName

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLayer.cpp, строка 70 · function

```
FName UAssignToLayer::GetLayerName(TWeakObjectPtr<ULayer> Layer)
```

Возвращает результат Layer->GetLayerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–74

```
72 Возвращает Layer->GetLayerName()
```

<a id="sym-351847"></a>

## UAssignToLayer::UAssignToLayer

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLayer.cpp, строка 76 · function

```
UAssignToLayer::UAssignToLayer()
```

AST · строки 76–81

```
78 Записывает в Name значение "Assign to layer"
79 Записывает в Tooltip значение "Assign selected actor to a specific layer"
80 Записывает в Category значение "Level"
```

<a id="sym-351848"></a>

## UAssignToLevel::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLevel.cpp, строка 10 · function

```
void UAssignToLevel::Execute()
```

AST · строки 10–51

```
12 Объявляет — const ISlateStyle& EditorStyle=FAppStyle::Get();
14 Объявляет — TArray<ULevel*> Levels=GEditor->GetEditorWorldContext().World()->GetLevels();
16 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("UTBAssignToLevel", "SelectLevel", "Select Level")) .ClientSize(FVector2D(100.f, 25.f * Levels.Num())) .IsTopmostWindow(true);
21 Объявляет — TSharedRef<SVerticalBox> LevelList = SNew(SVerticalBox);
23 Перебор — for (ULevel* Level : Levels)
24   Объявляет — FString FullLevelName = Level->GetFullName();
25   Объявляет — FString LeftS, RightS;
26   Объявляет — FString SearchString(TEXT("."));
28   Вызывает FullLevelName.Split(SearchString, &LeftS, &RightS)
29   Записывает в SearchString значение TEXT(":")
30   Вызывает RightS.Split(SearchString, &LeftS, &RightS)
32   Операция — LevelList->AddSlot() [ SNew(SButton) .Text(FText::FromString(LeftS)) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(EditorStyle, "PropertyEditor.AssetComboStyle") .ForegroundColor(EditorStyle.GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnClicked_Lambda([Level,Window]()->FReply { EditorLevelUtils::MoveSelectedActorsToLevel(Level); Window->RequestDestroyWindow(); return FReply::Handled(); }) ]
48 Вызывает Window->SetContent(LevelList)
49 Вызывает GEditor->EditorAddModalWindow(Window)
50 Завершает вызов без значения
```

<a id="sym-351849"></a>

## UAssignToLevel::Execute::__anon6c683a1a0102

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLevel.cpp, строка 41 · function

```
FReply UAssignToLevel::Execute::__anon6c683a1a0102()
```

Лямбда AST · строки 41–45

```
40 Захват лямбды — [Level,Window]
42 Вызывает EditorLevelUtils::MoveSelectedActorsToLevel(Level)
43 Вызывает Window->RequestDestroyWindow()
44 Возвращает FReply::Handled()
```

<a id="sym-351850"></a>

## UAssignToLevel::UAssignToLevel

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/AssignToLevel.cpp, строка 53 · function

```
UAssignToLevel::UAssignToLevel()
```

AST · строки 53–58

```
55 Записывает в Name значение "Assign to level"
56 Записывает в Tooltip значение "Assign selected actor into a specific sublevel"
57 Записывает в Category значение "Level"
```

<a id="sym-351851"></a>

## UBaseCompositeCommand::CopyCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/BaseCompositeCommand.cpp, строка 11 · function

```
UUTBBaseCommand * UBaseCompositeCommand::CopyCommand(UObject * Owner) const
```

AST · строки 11–43

```
13 Объявляет — UUTBTabSection* Section=Cast<UUTBTabSection>(Owner);
14 Если (!IsValid(Section))
16   Вызывает UE_LOGF(LogUserToolBoxBasicCommand, Error, "The new owner %ls isn't a tab section", *Owner->GetName())
17   Возвращает nullptr
19 Объявляет — UUserToolBoxBaseTab* NewTab= Cast<UUserToolBoxBaseTab>(Section->GetOuter());
20 Если (!IsValid(NewTab))
22   Вызывает UE_LOGF(LogUserToolBoxBasicCommand, Error, "The owner %ls of the section isn't a tab ", Section->GetOuter()?(*Section->GetOuter()->GetName()):TEXT("Null"))
23   Возвращает nullptr
25 Объявляет — UBaseCompositeCommand* NewToggleCommand=DuplicateObject(this,Owner);
26 Если (NewTab==this->GetOuter()->GetOuter())
30 Иначе
32   Вызывает NewToggleCommand->Commands.Empty(Commands.Num())
33   Объявляет — UUTBTabSection* PlaceHolderSection=NewTab->GetPlaceHolderSection();
34   Перебор — for (UUTBBaseCommand* CurrentCommand:Commands)
36     Объявляет — UUTBBaseCommand* NewSubCommand=CurrentCommand->CopyCommand(PlaceHolderSection);
37     Вызывает NewToggleCommand->Commands.Add(NewSubCommand)
38     Вызывает PlaceHolderSection->Commands.Add(NewSubCommand)
41 Вызывает Section->Commands.Add(NewToggleCommand)
42 Возвращает NewToggleCommand
```

<a id="sym-351852"></a>

## UChangeViewMode::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ChangeViewMode.cpp, строка 8 · function

```
void UChangeViewMode::Execute()
```

AST · строки 8–18

```
10 Объявляет — const TArray<FLevelEditorViewportClient*>& VCs=GEditor->GetLevelViewportClients();
11 Перебор — for (FLevelEditorViewportClient* VC:VCs)
13   Вызывает VC->SetViewMode(ViewMode)
17 Возвращает Super::Execute()
```

<a id="sym-351853"></a>

## UChangeViewMode::UChangeViewMode

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ChangeViewMode.cpp, строка 20 · function

```
UChangeViewMode::UChangeViewMode()
```

AST · строки 20–26

```
22 Записывает в Name значение "Change Viewport mode"
23 Записывает в Category значение "Viewport"
24 Записывает в Tooltip значение "Change the main viewport mode ( lit, unlit ...)"
```

<a id="sym-351854"></a>

## GetAttachedChildCount

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/CleanHierarchy.cpp, строка 11 · function

```
int GetAttachedChildCount(AActor * Actor)
```

AST · строки 11–16

```
13 Объявляет — TArray< AActor* > ChildrenActors;
14 Вызывает Actor->GetAttachedActors( ChildrenActors )
15 Возвращает ChildrenActors.Num()
```

<a id="sym-351855"></a>

## GetAttachedActorsRecursive

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/CleanHierarchy.cpp, строка 17 · function

```
void GetAttachedActorsRecursive(AActor * Actor,bool bRecurseChildren,TSet<AActor * > & OutActors)
```

AST · строки 17–29

```
19 Объявляет — TArray< AActor* > ChildrenActors;
20 Вызывает Actor->GetAttachedActors( ChildrenActors )
21 Перебор — for ( AActor* ChildActor : ChildrenActors )
23   Вызывает OutActors.Add( ChildActor )
24   Если ( bRecurseChildren )
26     Вызывает GetAttachedActorsRecursive( ChildActor, bRecurseChildren, OutActors )
```

<a id="sym-351856"></a>

## UCleanHierarchy::UCleanHierarchy

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/CleanHierarchy.cpp, строка 30 · function

```
UCleanHierarchy::UCleanHierarchy()
```

AST · строки 30–35

```
32 Записывает в Name значение "Clean Hierarchy"
33 Записывает в Tooltip значение "Remove geometry-less actor from the selected node"
34 Записывает в Category значение "Scene"
```

<a id="sym-351857"></a>

## UCleanHierarchy::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/CleanHierarchy.cpp, строка 37 · function

```
void UCleanHierarchy::Execute()
```

AST · строки 37–143

```
39 Объявляет — UWorld* World = GEngine->GetWorldContexts()[0].World();
41 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
42 Объявляет — TArray<AActor*> Actors;
43 Вызывает SelectedActors->GetSelectedObjects(Actors)
44 Объявляет — TSet<AActor*> GeometryLessActors;
45 Объявляет — TSet<AActor*> ChildLessActors;
46 Объявляет — TSet<AActor*> ActorsToProcess;
47 Перебор — for (AActor* CurrentActor:Actors)
49   Вызывает GetAttachedActorsRecursive(CurrentActor,true,ActorsToProcess)
51 Перебор — for (AActor* CurrentActor:ActorsToProcess)
54   Объявляет — TArray<UActorComponent*> Components;
55   Вызывает CurrentActor->GetComponents(UMeshComponent::StaticClass(),Components,false)
56   Если (Components.IsEmpty())
58     Объявляет — bool FoundMetadata=false;
59     Перебор — for (FString Key:DSMetadataToPreserve)
61       Если (!UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey(CurrentActor,FName(Key)).IsEmpty())
63         Записывает в FoundMetadata значение true
64         Выходит из ближайшего цикла или switch — break;
67     Если (!FoundMetadata)
69       Вызывает GeometryLessActors.Add(CurrentActor)
72   Если (GetAttachedChildCount(CurrentActor)==0 && GeometryLessActors.Contains(CurrentActor))
74     Вызывает ChildLessActors.Add(CurrentActor)
78 Объявляет — TSet<AActor*> ToRemove;
81 Объявляет — TArray<AActor*> WorkingArray(ChildLessActors.Array());
82 Цикл с условием — while (!WorkingArray.IsEmpty())
84   Объявляет — TArray<AActor*> Parents;
85   Перебор — for (AActor* CurrentActor:WorkingArray)
87     Если (GetAttachedChildCount(CurrentActor)!=0)
89       Переходит к следующей итерации — continue;
91     Объявляет — AActor* Parent=CurrentActor->GetAttachParentActor();
92     Если (Parent && GeometryLessActors.Contains(Parent))
94       Вызывает Parents.Add(Parent)
96     Вызывает CurrentActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
97     Вызывает ToRemove.Add(CurrentActor)
98     Вызывает GeometryLessActors.Remove(CurrentActor)
100   Записывает в WorkingArray значение Parents
102 Перебор — for (AActor* ElementToRemove:ToRemove)
104   Вызывает ElementToRemove->Destroy()
107 Перебор — for (AActor* CurGeometryLess:GeometryLessActors)
109   Объявляет — int ChildCount=GetAttachedChildCount(CurGeometryLess);
110   Если (ChildCount!=0)
113     Объявляет — AActor* PotentialNewParent=CurGeometryLess->GetAttachParentActor();
114     Объявляет — bool FoundParent=false;
115     Цикл с условием — while (PotentialNewParent->IsValidLowLevel())
117       Если (GeometryLessActors.Contains(PotentialNewParent))
119         Записывает в PotentialNewParent значение PotentialNewParent->GetAttachParentActor()
120         Переходит к следующей итерации — continue;
122       Выходит из ближайшего цикла или switch — break;
124     Объявляет — TArray<AActor*> Children;
125     Вызывает CurGeometryLess->GetAttachedActors(Children)
126     Перебор — for (AActor* Child:Children)
128       Если (PotentialNewParent==nullptr)
130         Вызывает Child->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
132       Иначе
134         Вызывает Child->AttachToActor(PotentialNewParent,FAttachmentTransformRules::KeepWorldTransform)
139 Перебор — for (AActor* ElementToRemove:GeometryLessActors)
141   Вызывает ElementToRemove->Destroy()
```

<a id="sym-351858"></a>

## UCompositeCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/CompositeCommand.cpp, строка 14 · function

```
void UCompositeCommand::Execute()
```

AST · строки 14–27

```
17 Перебор — for (UUTBBaseCommand* Command:Commands)
21   Если (!IsValid(Command))
23     Переходит к следующей итерации — continue;
25   Вызывает Command->ExecuteCommand()
```

<a id="sym-351859"></a>

## UCompositeInlineCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/CompositeInlineCommand.cpp, строка 9 · function

```
void UCompositeInlineCommand::Execute()
```

AST · строки 9–22

```
12 Перебор — for (UUTBBaseCommand* Command:Commands)
16   Если (!IsValid(Command))
18     Переходит к следующей итерации — continue;
20   Вызывает Command->ExecuteCommand()
```

<a id="sym-351860"></a>

## UConsoleVariable::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ConsoleVariable.cpp, строка 9 · function

```
void UConsoleVariable::Execute()
```

AST · строки 9–18

```
12 Перебор — for (const FString& Command : ConsoleCommands)
14   Вызывает UE_LOGF(LogUserToolBoxBasicCommand, Log, "Executing Console Command \"%ls\" .", *Command)
15   Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(GetWorld(), Command, nullptr)
```

<a id="sym-351861"></a>

## FBaseCompositeCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.cpp, строка 15 · function

```
void FBaseCompositeCommandCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–29

```
17 Объявляет — IDetailCategoryBuilder& CompositeCommandCategory = DetailBuilder.EditCategory("Composite Commands");
19 Объявляет — TSharedRef<IPropertyHandle> CommandsProperty = DetailBuilder.GetProperty("Commands");
21 Объявляет — TSharedRef<FDetailArrayBuilder> CommandArrayBuilder = MakeShareable( new FDetailArrayBuilder(CommandsProperty ) );
22 Вызывает CommandArrayBuilder->OnGenerateArrayElementWidget( FOnGenerateArrayElementWidget::CreateSP(this, &FBaseCompositeCommandCustomization::GenerateArrayChildren) )
27 Вызывает CompositeCommandCategory.AddCustomBuilder( CommandArrayBuilder, false )
```

<a id="sym-351862"></a>

## FBaseCompositeCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.cpp, строка 31 · function

```
void FBaseCompositeCommandCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-351863"></a>

## FBaseCompositeCommandCustomization::GenerateArrayChildren

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.cpp, строка 36 · function

```
void FBaseCompositeCommandCustomization::GenerateArrayChildren(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 36–130

```
39 Объявляет — UObject* CommandAsUObject=nullptr;
40 Вызывает PropertyHandle->GetValue(CommandAsUObject)
41 Объявляет — UUTBBaseCommand* Command=Cast<UUTBBaseCommand>(CommandAsUObject);
42 Объявляет — TSharedPtr<STextBlock> TextBlock=SNew(STextBlock) .Text(TAttribute<FText>::Create([Command]() { if (IsValid(Command)) { return FText::FromString(Command->Name); } return FText::FromString("Drag command"); }));
51 Операция — ChildrenBuilder.AddCustomRow(FText::FromString("Command")) .ValueWidget [ SNew(SDropTarget) .OnAllowDrop(SDropTarget::FVerifyDrag::CreateLambda([](TSharedPtr<FDragDropOperation> op) { if (op->IsOfType<FCommandDragDropOperation>()) { TSharedPtr<FCommandDragDropOperation> CommandOp=StaticCastSharedPtr<FCommandDragDropOperation>(op); if (!CommandOp.IsValid()) { return false; } if (CommandOp->Command->GetClass()->GetDefaultObject()==CommandOp->Command) { return false; } return true; } return false; })) .OnDropped( FOnDrop::CreateLambda([PropertyHandle, TextBlock](const FGeometry&,const FDragDropEvent& Event) { TSharedPtr<FCommandDragDropOperation> Op=Event.GetOperationAs<FCommandDragDropOperation>(); if (Op.IsValid()) { PropertyHandle->SetValue(Op->Command.Get()); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); if (IsValid(Op->Command.Get())) { TextBlock->SetText(FText::FromString(Op->Command->Name)); }else { TextBlock->SetText(FText::FromString("Drag command")); } return FReply::Handled().EndDragDrop(); } return FReply::Unhandled(); })) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ TextBlock.ToSharedRef() ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ PropertyHandle->CreateDefaultPropertyButtonWidgets() ] ] ] .NameWidget [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-351864"></a>

## FBaseCompositeCommandCustomization::GenerateArrayChildren::__anon5712e3e80102

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.cpp, строка 44 · function

```
FBaseCompositeCommandCustomization::GenerateArrayChildren::__anon5712e3e80102()
```

Лямбда AST · строки 44–50

```
43 Захват лямбды — [Command]
45 Если (IsValid(Command))
47   Возвращает FText::FromString(Command->Name)
49 Возвращает FText::FromString("Drag command")
```

<a id="sym-351865"></a>

## FBaseCompositeCommandCustomization::GenerateArrayChildren::__anon5712e3e80202

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.cpp, строка 57 · function

```
FBaseCompositeCommandCustomization::GenerateArrayChildren::__anon5712e3e80202(TSharedPtr<FDragDropOperation> op)
```

Лямбда AST · строки 57–74

```
56 Захват лямбды — []
58 Если (op->IsOfType<FCommandDragDropOperation>())
60   Объявляет — TSharedPtr<FCommandDragDropOperation> CommandOp=StaticCastSharedPtr<FCommandDragDropOperation>(op);
61   Если (!CommandOp.IsValid())
63     Возвращает false
66   Если (CommandOp->Command->GetClass()->GetDefaultObject()==CommandOp->Command)
68     Возвращает false
70   Возвращает true
72 Возвращает false
```

<a id="sym-351866"></a>

## FBaseCompositeCommandCustomization::GenerateArrayChildren::__anon5712e3e80302

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.cpp, строка 77 · function

```
FBaseCompositeCommandCustomization::GenerateArrayChildren::__anon5712e3e80302(const FGeometry&,const FDragDropEvent& Event)
```

Лямбда AST · строки 77–98

```
76 Захват лямбды — [PropertyHandle, TextBlock]
78 Объявляет — TSharedPtr<FCommandDragDropOperation> Op=Event.GetOperationAs<FCommandDragDropOperation>();
82 Если (Op.IsValid())
84   Вызывает PropertyHandle->SetValue(Op->Command.Get())
85   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
87   Если (IsValid(Op->Command.Get()))
89     Вызывает TextBlock->SetText(FText::FromString(Op->Command->Name))
90   Иначе
92     Вызывает TextBlock->SetText(FText::FromString("Drag command"))
95   Возвращает FReply::Handled().EndDragDrop()
97 Возвращает FReply::Unhandled()
```

<a id="sym-351867"></a>

## FBaseCompositeCommandCustomization::MakeInstance

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.h, строка 19 · function

```
TSharedRef<IDetailCustomization> FBaseCompositeCommandCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShareable(new FBaseCompositeCommandCustomization())
```

<a id="sym-351868"></a>

## FBaseCompositeCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.h, строка 25 · prototype

```
void FBaseCompositeCommandCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0352.md#sym-351861)

<a id="sym-351869"></a>

## FBaseCompositeCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.h, строка 26 · prototype

```
void FBaseCompositeCommandCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0352.md#sym-351862)

<a id="sym-351870"></a>

## FBaseCompositeCommandCustomization::GenerateArrayChildren

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BaseCompositeCommandCustomization.h, строка 27 · prototype

```
void FBaseCompositeCommandCustomization::GenerateArrayChildren(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0352.md#sym-351863)

<a id="sym-351871"></a>

## FBindableActionPropertyCustomization::~FBindableActionPropertyCustomization

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 22 · function

```
FBindableActionPropertyCustomization::~FBindableActionPropertyCustomization()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-351872"></a>

## FBindableActionPropertyCustomization::CustomizeHeader

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 26 · function

```
void FBindableActionPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–106

```
29 Вызывает BindingContexts.Empty()
30 Записывает в StructPropertyHandle значение PropertyHandle
31 Вызывает FInputBindingManager::Get().GetKnownInputContexts(BindingContexts)
32 Объявляет — void* ValuePtr;
33 Вызывает StructPropertyHandle->GetValueData(ValuePtr)
34 Объявляет — FBindableActionInfo* PropertyValue = reinterpret_cast<FBindableActionInfo*>(ValuePtr);
35 Объявляет — TSharedPtr<IPropertyHandle> ParentPropertyHandle=StructPropertyHandle->GetParentHandle();
36 Если (PropertyValue)
38   Если (PropertyValue->Context!="")
40     Перебор — for (TSharedPtr<FBindingContext> Context:BindingContexts)
42       Если (Context->GetContextName()==FName(PropertyValue->Context))
44         Записывает в SelectedContext значение Context
45         Вызывает FInputBindingManager::Get().GetCommandInfosFromContext(SelectedContext->GetContextName(),CurrentCommandInfos)
46         Записывает в CurrentCommand значение TSharedPtr<FUICommandInfo>()
47         Перебор — for (TSharedPtr<FUICommandInfo> CommandInfo:CurrentCommandInfos)
49           Если (CommandInfo->GetCommandName()==FName(PropertyValue->CommandName))
51             Записывает в CurrentCommand значение CommandInfo
52             Выходит из ближайшего цикла или switch — break;
59 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SComboBox<TSharedPtr<FBindingContext> >) // pose list combo .OptionsSource(&BindingContexts) .OnGenerateWidget(this, &FBindableActionPropertyCustomization::OnGenerateContextComboWidget) .OnSelectionChanged(this, &FBindableActionPropertyCustomization::OnSelectContext) [ SNew(STextBlock).Text_Lambda([this]() { if (SelectedContext.IsValid()) { return FText::FromName(SelectedContext->GetContextName()); } return FText::FromString("No Context"); }) ] ] +SVerticalBox::Slot() [ SNew(SComboBox<TSharedPtr<FUICommandInfo> >) // pose list combo .OptionsSource(&CurrentCommandInfos) .OnGenerateWidget(this, &FBindableActionPropertyCustomization::OnGenerateCommandComboWidget) .OnSelectionChanged(this, &FBindableActionPropertyCustomization::OnSelectCommand) [ SNew(STextBlock).Text_Lambda([this]() { if (CurrentCommand.IsValid()) { return FText::FromName(CurrentCommand->GetCommandName()); } return FText::FromString("No Command"); }) ] ] ]
104 Вызывает UE_LOGF(LogTemp,Display,"Header: %ls",*PropertyHandle->GetProperty()->GetName())
```

<a id="sym-351873"></a>

## FBindableActionPropertyCustomization::CustomizeHeader::__anon7629baca0102

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 75 · function

```
FBindableActionPropertyCustomization::CustomizeHeader::__anon7629baca0102()
```

Лямбда AST · строки 75–81

```
74 Захват лямбды — [this]
76 Если (SelectedContext.IsValid())
78   Возвращает FText::FromName(SelectedContext->GetContextName())
80 Возвращает FText::FromString("No Context")
```

<a id="sym-351874"></a>

## FBindableActionPropertyCustomization::CustomizeHeader::__anon7629baca0202

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 92 · function

```
FBindableActionPropertyCustomization::CustomizeHeader::__anon7629baca0202()
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [this]
93 Если (CurrentCommand.IsValid())
95   Возвращает FText::FromName(CurrentCommand->GetCommandName())
97 Возвращает FText::FromString("No Command")
```

<a id="sym-351875"></a>

## FBindableActionPropertyCustomization::RefreshCommandList

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 108 · function

```
void FBindableActionPropertyCustomization::RefreshCommandList()
```

AST · строки 108–118

```
110 Если (SelectedContext.IsValid())
112   Вызывает FInputBindingManager::Get().GetCommandInfosFromContext(SelectedContext->GetContextName(),CurrentCommandInfos)
114 Иначе
116   Вызывает CurrentCommandInfos.Empty()
```

<a id="sym-351876"></a>

## FBindableActionPropertyCustomization::OnGenerateContextComboWidget

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 119 · function

```
TSharedRef<SWidget> FBindableActionPropertyCustomization::OnGenerateContextComboWidget(TSharedPtr<FBindingContext> Item) const
```

AST · строки 119–122

```
121 Возвращает SNew(STextBlock).Text(FText::FromName(Item->GetContextName()))
```

<a id="sym-351877"></a>

## FBindableActionPropertyCustomization::OnSelectContext

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 124 · function

```
void FBindableActionPropertyCustomization::OnSelectContext(TSharedPtr<FBindingContext> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 124–138

```
126 Если (Item.IsValid())
128   Записывает в SelectedContext значение Item
129   Вызывает RefreshCommandList()
130   Если (CurrentCommand.IsValid())
132     Если (!CurrentCommandInfos.Contains(CurrentCommand))
134       Вызывает CurrentCommand.Reset()
```

<a id="sym-351878"></a>

## FBindableActionPropertyCustomization::OnSelectCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 140 · function

```
void FBindableActionPropertyCustomization::OnSelectCommand(TSharedPtr<FUICommandInfo> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 140–156

```
142 Если (Item.IsValid())
144   Записывает в CurrentCommand значение Item
145   Если (StructPropertyHandle.IsValid())
147     Объявляет — FBindableActionInfo Info;
148     Записывает в Info.Context значение SelectedContext->GetContextName().ToString()
149     Записывает в Info.CommandName значение CurrentCommand->GetCommandName().ToString()
150     Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty());
151     Объявляет — FString TextValue;
152     Вызывает StructProperty->Struct->ExportText(TextValue, &Info, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
153     Вызывает StructPropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-351879"></a>

## FBindableActionPropertyCustomization::OnGenerateCommandComboWidget

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 158 · function

```
TSharedRef<SWidget> FBindableActionPropertyCustomization::OnGenerateCommandComboWidget(TSharedPtr<FUICommandInfo> Item) const
```

AST · строки 158–162

```
161 Возвращает SNew(STextBlock).Text(FText::FromName(Item->GetCommandName()))
```

<a id="sym-351880"></a>

## FBindableActionPropertyCustomization::CustomizeChildren

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.cpp, строка 164 · function

```
void FBindableActionPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 164–168

```
166 Пустое тело функции.
```

<a id="sym-351881"></a>

## FBindableActionPropertyCustomization::MakeInstance

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FBindableActionPropertyCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FBindableActionPropertyCustomization())
```

<a id="sym-351882"></a>

## FBindableActionPropertyCustomization::CustomizeHeader

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 25 · prototype

```
void FBindableActionPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0352.md#sym-351872)

<a id="sym-351883"></a>

## FBindableActionPropertyCustomization::CustomizeChildren

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 27 · prototype

```
void FBindableActionPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0352.md#sym-351880)

<a id="sym-351884"></a>

## FBindableActionPropertyCustomization::OnGenerateContextComboWidget

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 30 · prototype

```
TSharedRef<SWidget> FBindableActionPropertyCustomization::OnGenerateContextComboWidget(TSharedPtr<FBindingContext> Item) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351876)

<a id="sym-351885"></a>

## FBindableActionPropertyCustomization::OnSelectContext

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 31 · prototype

```
void FBindableActionPropertyCustomization::OnSelectContext(TSharedPtr<FBindingContext> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0352.md#sym-351877)

<a id="sym-351886"></a>

## FBindableActionPropertyCustomization::OnGenerateCommandComboWidget

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 32 · prototype

```
TSharedRef<SWidget> FBindableActionPropertyCustomization::OnGenerateCommandComboWidget(TSharedPtr<FUICommandInfo> Item) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351879)

<a id="sym-351887"></a>

## FBindableActionPropertyCustomization::OnSelectCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 33 · prototype

```
void FBindableActionPropertyCustomization::OnSelectCommand(TSharedPtr<FUICommandInfo> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0352.md#sym-351878)

<a id="sym-351888"></a>

## FBindableActionPropertyCustomization::RefreshCommandList

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Customization/BindableActionCustomization.h, строка 41 · prototype

```
void FBindableActionPropertyCustomization::RefreshCommandList()
```

[Разбор связанной реализации](symbols-0352.md#sym-351875)

<a id="sym-351889"></a>

## UEngineCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/EngineCommand.cpp, строка 7 · function

```
void UEngineCommand::Execute()
```

Передаёт управление GEngine->Exec с аргументами GWorld, *Command. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает GEngine->Exec(GWorld, *Command)
```

<a id="sym-351890"></a>

## UExecuteBindableAction::UExecuteBindableAction

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ExecuteBindableAction.cpp, строка 10 · function

```
UExecuteBindableAction::UExecuteBindableAction()
```

AST · строки 10–15

```
12 Записывает в Name значение "Exec Bindable Action"
13 Записывает в Tooltip значение "Execute a input bindable action"
14 Записывает в Category значение "Utility"
```

<a id="sym-351891"></a>

## UExecuteBindableAction::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ExecuteBindableAction.cpp, строка 17 · function

```
void UExecuteBindableAction::Execute()
```

AST · строки 17–58

```
19 Если (CommandInfo. Context.IsEmpty())
21   Объявляет — TArray<TSharedPtr<FBindingContext>> Contexts;
22   Вызывает FInputBindingManager::Get().GetKnownInputContexts(Contexts)
23   Перебор — for (TSharedPtr<FBindingContext> CurContext:Contexts)
25     Вызывает UE_LOGF(LogUserToolBoxBasicCommand,Display,"%ls",*CurContext->GetContextName().ToString())
27   Завершает вызов без значения
29 Объявляет — TSharedPtr<FUICommandInfo> Command=FInputBindingManager::Get().FindCommandInContext(FName(CommandInfo.Context),FName(CommandInfo.CommandName));
30 Если (!Command.IsValid())
32   Вызывает UE_LOGF(LogUserToolBoxBasicCommand,Warning,"%ls is not available, try these ones:",*CommandInfo.CommandName)
33   Объявляет — TArray<TSharedPtr<FUICommandInfo>> CommandInfos;
34   Вызывает FInputBindingManager::Get().GetCommandInfosFromContext(FName(CommandInfo.Context),CommandInfos)
35   Перебор — for (TSharedPtr<FUICommandInfo> CurrentCommandInfo:CommandInfos)
37     Вызывает UE_LOGF(LogUserToolBoxBasicCommand,Display,"%ls",*CurrentCommandInfo->GetCommandName().ToString())
40 Иначе
42   Объявляет — FInputChord OldInputChord;
43   Объявляет — FInputChord TmpChord(FKey(FName("Subtract")),true,false,false,false);
46   Вызывает FInputBindingManager::Get().GetUserDefinedChord(FName(CommandInfo.Context),FName(CommandInfo.CommandName),EMultipleKeyBindingIndex::Secondary,OldInputChord)
47   Вызывает Command->SetActiveChord(TmpChord,EMultipleKeyBindingIndex::Secondary)
48   Вызывает FInputBindingManager::Get().NotifyActiveChordChanged(*Command.Get(),EMultipleKeyBindingIndex::Secondary)
49   Объявляет — FModifierKeysState Modifier(true,false,false,false,false,false,false,false,false);
51   Объявляет — FKeyEvent KeyEvent(FKey(FName("Subtract")),Modifier,0,false,45,109);
52   Вызывает FSlateApplication::Get().ProcessKeyDownEvent(KeyEvent)
53   Вызывает Command->SetActiveChord(OldInputChord,EMultipleKeyBindingIndex::Secondary)
54   Вызывает FInputBindingManager::Get().NotifyActiveChordChanged(*Command.Get(),EMultipleKeyBindingIndex::Secondary)
```

<a id="sym-351892"></a>

## UExecutePythonScript::UExecutePythonScript

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ExecutePythonScript.cpp, строка 7 · function

```
UExecutePythonScript::UExecutePythonScript()
```

AST · строки 7–12

```
9 Записывает в Name значение "Exec Python"
10 Записывает в Tooltip значение "Execute a python script"
11 Записывает в Category значение "Utility"
```

<a id="sym-351893"></a>

## UExecutePythonScript::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ExecutePythonScript.cpp, строка 14 · function

```
void UExecutePythonScript::Execute()
```

AST · строки 14–34

```
16 Объявляет — FString CommandArg;
17 Если (!ScriptPath.FilePath.IsEmpty())
19   Записывает в CommandArg значение FString::Printf(TEXT("py \"%s\""),*ScriptPath.FilePath)
20   Если (!Args.IsEmpty())
22     Обновляет CommandArg операцией += с " " + FString::Printf(TEXT("\"%s\""),*Args)
25 Иначе
27   Если (!Args.IsEmpty())
29     Обновляет CommandArg операцией += с "py " + Args
33 Вызывает GEngine->Exec(NULL, *CommandArg)
```

<a id="sym-351894"></a>

## UFillStaticMeshActor::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/FillStaticMeshActor.cpp, строка 14 · function

```
void UFillStaticMeshActor::Execute()
```

AST · строки 14–70

```
16 Объявляет — UWorld* World = GEngine->GetWorldContexts()[0].World();
18 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
19 Объявляет — TArray<AActor*> Actors;
20 Вызывает SelectedActors->GetSelectedObjects(Actors)
21 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
22 Объявляет — IAssetRegistry& AssetRegistry= AssetRegistryModule.Get();
23 Объявляет — FARFilter Filter;
24 Записывает в Filter.bRecursivePaths значение true
25 Если (!RootPaths.IsEmpty())
27   Перебор — for (FString RootPath:RootPaths)
29     Вызывает Filter.PackagePaths.Add(FName(RootPath))
33 Иначе
35   Вызывает Filter.PackagePaths.Add(FName("/Game"))
38 Объявляет — TArray<FAssetData> AssetDatas;
39 Объявляет — FTopLevelAssetPath ClassPath(FName("/Script/Engine"),FName("StaticMesh"));
40 Вызывает Filter.ClassPaths.Add(ClassPath)
41 Вызывает AssetRegistry.GetAssets(Filter,AssetDatas)
42 Объявляет — TMap<FName,FAssetData> MapOfStaticMeshByAssetName;
43 Вызывает AssetRegistry.GetAssets(Filter,AssetDatas)
44 Перебор — for (FAssetData& AssetData:AssetDatas)
46   Вызывает MapOfStaticMeshByAssetName.Add(AssetData.AssetName,AssetData)
48 Перебор — for (AActor* Actor: Actors)
50   Если (Actor->IsA(AStaticMeshActor::StaticClass()))
52     Объявляет — AStaticMeshActor* StaticMeshActor=Cast<AStaticMeshActor>(Actor);
53     Объявляет — UStaticMesh* CurrentSM=StaticMeshActor->GetStaticMeshComponent()->GetStaticMesh();
54     Если (CurrentSM==nullptr || !bAffectOnlyEmptyStaticMeshActor)
56       Объявляет — FString ActorLabel=Actor->GetActorLabel();
57       Объявляет — FAssetData* FoundedAssetData=MapOfStaticMeshByAssetName.Find(FName(ActorLabel));
58       Если (FoundedAssetData!=nullptr)
60         Объявляет — UStaticMesh* StaticMesh=Cast<UStaticMesh>((*FoundedAssetData).GetAsset());
61         Если (StaticMesh!=nullptr)
63           Вызывает StaticMeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh)
```

<a id="sym-351895"></a>

## UFillStaticMeshActor::UFillStaticMeshActor

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/FillStaticMeshActor.cpp, строка 73 · function

```
UFillStaticMeshActor::UFillStaticMeshActor()
```

AST · строки 73–78

```
75 Записывает в Name значение "Fill StaticMeshActor"
76 Записывает в Tooltip значение "Fill SMA with empty Static Mesh with Mesh in the same name"
77 Записывает в Category значение "Actor"
```

<a id="sym-351896"></a>

## UFlipNormals::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/FlipNormals.cpp, строка 17 · function

```
void UFlipNormals::Execute()
```

AST · строки 17–47

```
20 Объявляет — UDynamicMesh* DynamicMesh=NewObject<UDynamicMesh>();
21 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
22 Объявляет — TArray<AActor*> Actors;
23 Вызывает SelectedActors->GetSelectedObjects(Actors)
24 Объявляет — FGeometryScriptCopyMeshFromAssetOptions OptionsFrom;
25 Записывает в OptionsFrom.bIgnoreRemoveDegenerates значение true
26 Объявляет — FGeometryScriptCopyMeshToAssetOptions OptionsTo;
28 Объявляет — FGeometryScriptMeshReadLOD Lod;
29 Объявляет — FGeometryScriptMeshWriteLOD TargetLod;
30 Объявляет — EGeometryScriptOutcomePins Result;
31 Перебор — for (AActor* Actor:Actors)
33   Объявляет — TArray<UStaticMeshComponent*> SelectedStaticMeshComponents;
34   Вызывает Actor->GetComponents(SelectedStaticMeshComponents)
35   Перебор — for (UStaticMeshComponent* SMC:SelectedStaticMeshComponents)
37     Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMesh(SMC->GetStaticMesh(),DynamicMesh,OptionsFrom,Lod,Result)
38     Если (Result==EGeometryScriptOutcomePins::Success)
40       Вызывает UGeometryScriptLibrary_MeshNormalsFunctions::FlipNormals(DynamicMesh)
41       Вызывает AddObjectToTransaction(SMC->GetStaticMesh())
42       Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(DynamicMesh,SMC->GetStaticMesh(),OptionsTo,TargetLod,Result)
```

<a id="sym-351897"></a>

## UFlipNormals::UFlipNormals

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/FlipNormals.cpp, строка 49 · function

```
UFlipNormals::UFlipNormals()
```

AST · строки 49–54

```
51 Записывает в Name значение "Flip normals"
52 Записывает в Tooltip значение "Flip normals on each mesh used by selected actor"
53 Записывает в Category значение "Mesh"
```

<a id="sym-351898"></a>

## UIsolateSelection::UIsolateSelection

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/IsolateSelection.cpp, строка 13 · function

```
UIsolateSelection::UIsolateSelection()
```

AST · строки 13–19

```
15 Записывает в Name значение "Isolate"
16 Записывает в Tooltip значение "Hide all actors except the selected ones"
17 Записывает в Category значение "Scene"
18 Записывает в bIsTransaction значение true
```

<a id="sym-351899"></a>

## UIsolateSelection::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/IsolateSelection.cpp, строка 21 · function

```
void UIsolateSelection::Execute()
```

AST · строки 21–127

```
23 Объявляет — UWorld* World = GEngine->GetWorldContexts()[0].World();
25 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
27 Объявляет — bool IsIsolated = true;
28 Объявляет — UClass* ClassToHide=bShouldOnlyAffectStaticMeshActor?AStaticMeshActor::StaticClass():AActor::StaticClass();
29 Цикл — for (TActorIterator<AActor> ActorIterator(World, ClassToHide); ActorIterator; ++ActorIterator)
31   Объявляет — AActor* Actor = CastChecked<AActor>(*ActorIterator);
33   Если (Actor == nullptr || FActorEditorUtils::IsABuilderBrush(Actor) || Actor->IsTemporarilyHiddenInEditor() )
38     Переходит к следующей итерации — continue;
41   Объявляет — TArray<UMeshComponent*> Components;
42   Вызывает Actor->GetComponents(Components)
44   Если (Components.Num() <= 0)
46     Переходит к следующей итерации — continue;
49   Объявляет — bool IsSelected = false;
50   Цикл — for (FSelectionIterator SelectedActorIterator(*SelectedActors); SelectedActorIterator; ++SelectedActorIterator)
52     Объявляет — AActor* SelectedActor = CastChecked<AActor>(*SelectedActorIterator);
53     Если (Actor == SelectedActor)
55       Записывает в IsSelected значение true
56       Выходит из ближайшего цикла или switch — break;
59   Если (IsSelected)
61     Переходит к следующей итерации — continue;
63   Записывает в IsIsolated значение false
66 Если (IsIsolated)
69   Цикл — for (TActorIterator<AActor> ActorIterator(World, ClassToHide); ActorIterator; ++ActorIterator)
71     Объявляет — AActor* Actor = CastChecked<AActor>(*ActorIterator);
72     Если (Actor == nullptr || FActorEditorUtils::IsABuilderBrush(Actor))
74       Переходит к следующей итерации — continue;
77     Объявляет — TArray<UMeshComponent*> Components;
78     Вызывает Actor->GetComponents(Components)
80     Если (Components.Num() <= 0)
82       Переходит к следующей итерации — continue;
85     Вызывает SaveToTransactionBuffer(Actor, false)
86     Вызывает Actor->SetIsTemporarilyHiddenInEditor(false)
89 Иначе
95   Цикл — for (TActorIterator<AActor> ActorIterator(World, ClassToHide); ActorIterator; ++ActorIterator)
97     Объявляет — AActor* Actor = *ActorIterator;
98     Если (!FActorEditorUtils::IsABuilderBrush(Actor))
100       Объявляет — TArray<UMeshComponent*> Components;
101       Вызывает Actor->GetComponents(Components)
105       Вызывает SaveToTransactionBuffer(Actor, false)
106       Если (Components.Num() > 0)
108         Вызывает Actor->SetIsTemporarilyHiddenInEditor(true)
112   Цикл — for (FSelectionIterator It(*SelectedActors); It; ++It)
114     Объявляет — AActor* Actor = static_cast<AActor*>(*It);
115     Вызывает checkSlow(Actor->IsA(AActor::StaticClass()))
118     Если (!FActorEditorUtils::IsABuilderBrush(Actor))
120       Вызывает Actor->Modify()
121       Вызывает Actor->SetIsTemporarilyHiddenInEditor(false)
```

<a id="sym-351900"></a>

## UMerge::UMerge

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Merge.cpp, строка 15 · function

```
UMerge::UMerge()
```

AST · строки 15–20

```
17 Записывает в Name значение "Merge"
18 Записывает в Tooltip значение "Merge selected actor together"
19 Записывает в Category значение "Mesh"
```

<a id="sym-351901"></a>

## UMerge::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/Merge.cpp, строка 22 · function

```
void UMerge::Execute()
```

AST · строки 22–83

```
25 Если (Advanced)
27   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("MergeActors"))
28   Завершает вызов без значения
31 Вызывает GEditor->BeginTransaction(FText::FromString("DeleteSelectedActors"))
33 Объявляет — TArray<AStaticMeshActor*> ActorsToMerge;
34 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
35 Цикл — for (FSelectionIterator ActorIterator(*SelectedActors); ActorIterator; ++ActorIterator)
37   Объявляет — AStaticMeshActor* StaticMeshActor = CastChecked<AStaticMeshActor>(*ActorIterator);
38   Если (StaticMeshActor == nullptr)
40     Переходит к следующей итерации — continue;
42   Вызывает ActorsToMerge.Push(StaticMeshActor)
45 Объявляет — FString NewName = "SM_MERGED_" + ActorsToMerge[0]->GetActorLabel();
47 Если (UEditorAssetLibrary::DoesAssetExist("/Game/" + NewName))
49   Обновляет NewName операцией += с "_"
50   Объявляет — int i = 0;
51   Цикл с условием — while (UEditorAssetLibrary::DoesAssetExist("/Game/" + NewName + FString::FromInt(i)))
53     Операция — i++
55   Обновляет NewName операцией += с FString::FromInt(i)
58 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
59 Если (StaticMeshEditorSubsystem == nullptr)
61   Вызывает UE_LOGF(LogUserToolBoxBasicCommand, Warning, "Could no retrieve StaticMeshEditorSubsystem")
62   Завершает вызов без значения
64 Объявляет — FMergeStaticMeshActorsOptions MergeOptions;
65 Объявляет — auto MergeStaticMeshActors = std::bind( &UStaticMeshEditorSubsystem::MergeStaticMeshActors, StaticMeshEditorSubsystem, std::placeholders::_1, std::placeholders::_2, std::placeholders::_3 );
74 Записывает в MergeOptions.BasePackageName значение "/Game/" + NewName
75 Записывает в MergeOptions.NewActorLabel значение NewName
76 Объявляет — AStaticMeshActor* NewActor;
78 Вызывает MergeStaticMeshActors(ActorsToMerge, MergeOptions, NewActor)
82 Завершает вызов без значения
```

<a id="sym-351902"></a>

## UMirrorActorCommand::UMirrorActorCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/MirrorActorCommand.cpp, строка 7 · function

```
UMirrorActorCommand::UMirrorActorCommand()
```

AST · строки 7–13

```
9 Записывает в Name значение "Mirror actor"
10 Записывает в Tooltip значение "Create a mirror actor depending of the axis selectionned"
11 Записывает в Category значение "Actor"
12 Записывает в bIsTransaction значение true
```

<a id="sym-351903"></a>

## UMirrorActorCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/MirrorActorCommand.cpp, строка 15 · function

```
void UMirrorActorCommand::Execute()
```

AST · строки 15–42

```
19 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
20 Объявляет — TArray<UObject*> ObjectsSelected;
21 Вызывает SelectedActors->GetSelectedObjects(ObjectsSelected)
22 Объявляет — FVector Mirror(XAxis?-1.0f:1.0f,YAxis?-1.0f:1.0f,ZAxis?-1.0f:1.0f);
23 Если (!(XAxis || YAxis || ZAxis))
25   Записывает в Mirror значение FVector(-1.0,-1.0,-1.0)
27 Перебор — for (UObject* Selected : ObjectsSelected)
29   Объявляет — AActor* InputActor = Cast<AActor>(Selected);
32   Объявляет — UWorld* World = InputActor->GetWorld();
33   Объявляет — FActorSpawnParameters params;
34   Записывает в params.Template значение InputActor
35   Объявляет — UClass* ItemClass = InputActor->GetClass();
36   Вызывает AddObjectToTransaction(World)
37   Объявляет — AActor* const SpawnedActor = World->SpawnActor<AActor>(ItemClass, params);
38   Вызывает SpawnedActor->SetActorRelativeScale3D(SpawnedActor->GetActorRelativeScale3D()*Mirror)
39   Вызывает SpawnedActor->SetActorLabel("Mirrored_"+InputActor->GetActorLabel())
41 Возвращает Super::Execute()
```

<a id="sym-351904"></a>

## UPushComponentMaterialIntoMesh::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/PushComponentMaterialIntoMesh.cpp, строка 8 · function

```
void UPushComponentMaterialIntoMesh::Execute()
```

AST · строки 8–46

```
10 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
11 Объявляет — TArray<UObject*> ActorsAsObject;
12 Вызывает SelectedActors->GetSelectedObjects(AActor::StaticClass(),ActorsAsObject)
13 Объявляет — TArray<UStaticMeshComponent*> SMCs;
14 Перебор — for (UObject* Object:ActorsAsObject)
16   Объявляет — AActor* Actor=Cast<AActor>(Object);
17   Если (IsValid(Actor))
19     Объявляет — TArray<UStaticMeshComponent*> Components;
20     Вызывает Actor->GetComponents(Components)
21     Перебор — for (UStaticMeshComponent* Component:Components)
23       Объявляет — UStaticMesh* StaticMesh=Cast<UStaticMesh>(Component->GetStaticMesh());
24       Если (!IsValid(StaticMesh))
26         Завершает вызов без значения
28       Объявляет — TArray<UMaterialInterface*> MatFromSMC=Component->GetMaterials();
29       Объявляет — TArray<UMaterialInterface*> MatFromSM;
30       Перебор — for ( const FStaticMaterial& Material:StaticMesh->GetStaticMaterials())
32         Вызывает MatFromSM.Add(Material.MaterialInterface)
34       Если (MatFromSM!=MatFromSMC)
36         Вызывает AddObjectToTransaction(StaticMesh)
37         Цикл — for (int Index=0;Index<MatFromSMC.Num();Index++ )
39           Вызывает StaticMesh->SetMaterial(Index,MatFromSMC[Index])
```

<a id="sym-351905"></a>

## UPushComponentMaterialIntoMesh::UPushComponentMaterialIntoMesh

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/PushComponentMaterialIntoMesh.cpp, строка 50 · function

```
UPushComponentMaterialIntoMesh::UPushComponentMaterialIntoMesh()
```

AST · строки 50–56

```
52 Записывает в Name значение "Material from component to mesh"
53 Записывает в Tooltip значение "for the current selection, push every material on a static mesh component into the static mesh"
54 Записывает в Category значение "Actor"
55 Записывает в bIsTransaction значение true
```

<a id="sym-351906"></a>

## USelectActorByFilter::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/SelectActorByFilter.cpp, строка 17 · function

```
void USelectActorByFilter::Execute()
```

AST · строки 17–145

```
19 Объявляет — UWorld* World = GEngine->GetWorldContexts()[0].World();
20 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
23 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
24 Объявляет — FDetailsViewArgs Args;
25 Записывает в Args.bAllowSearch значение false
26 Записывает в Args.bShowOptions значение false
27 Записывает в Args.bHideSelectionTip значение true
28 Записывает в Args.bShowKeyablePropertiesOption значение false
29 Записывает в Args.bShowObjectLabel значение false
30 Записывает в Args.bUpdatesFromSelection значение false
31 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
32 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
33 Объявляет — TSharedRef<SCustomDialog> OptionsWindow = SNew(SCustomDialog) .Title(FText::FromString(Name+" properties")) .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK")), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) }) .Content() [ SNew(SBox) .MinDesiredWidth(400) [ SAssignNew(VerticalBox,SVerticalBox) ] ];
51 Объявляет — int ShowedFilterCount=0;
52 Перебор — for (FActorFilterOptions& Filter:FilterStack)
54   Если (Filter.Filter==nullptr)
56     Переходит к следующей итерации — continue;
58   Если (!Filter.ShowProperties)
60     Переходит к следующей итерации — continue;
62   Объявляет — TSharedRef<IDetailsView> DetailsView=PropertyEditorModule.CreateDetailView(Args);
63   Вызывает DetailsView->SetObject(Filter.Filter)
64   Операция — VerticalBox->AddSlot() [ DetailsView ]
68   Операция — ShowedFilterCount++
70 Если (ShowedFilterCount>0)
72   Объявляет — const int32 PressedButtonIdx = OptionsWindow->ShowModal();
73   Если (PressedButtonIdx != 0)
76     Завершает вызов без значения
79 Объявляет — TArray<AActor*> CurrentSelection;
80 Если (ApplyToCurrentSelection)
82   Вызывает SelectedActors->GetSelectedObjects(CurrentSelection)
84 Иначе
86   Цикл — for (TActorIterator<AActor> ActorIterator(World, AActor::StaticClass()); ActorIterator; ++ActorIterator)
88     Вызывает CurrentSelection.Add(*ActorIterator)
91 Объявляет — TArray<AActor*> OriginalSelection=CurrentSelection;
92 Перебор — for (FActorFilterOptions& Filter:FilterStack)
94   Если (Filter.Filter==nullptr)
96     Переходит к следующей итерации — continue;
99   Объявляет — TArray<AActor*>Result=Filter.Filter->FilterImpl(Filter.Source==EActorFilterSource::OriginalSelection?OriginalSelection:CurrentSelection);
100   Если (Filter.Rule==EActorFilterRule::Add)
102     Вызывает CurrentSelection.Append(Result)
103   Иначе
103     Если (Filter.Rule==EActorFilterRule::Intersect)
105       Объявляет — TSet<AActor*> ResultSet=TSet<AActor*>(Result);
106       Объявляет — TArray<AActor*> Intersect;
107       Перебор — for(AActor* Item:CurrentSelection)
109         Если (ResultSet.Contains(Item))
111           Вызывает Intersect.AddUnique(Item)
114       Записывает в CurrentSelection значение Intersect
115     Иначе
115       Если (Filter.Rule==EActorFilterRule::Substract)
117         Объявляет — TSet<AActor*> ResultSet=TSet<AActor*>(Result);
118         Объявляет — TArray<AActor*> Substract;
119         Перебор — for(AActor* Item:CurrentSelection)
121           Если (!ResultSet.Contains(Item))
123             Вызывает Substract.AddUnique(Item)
126         Записывает в CurrentSelection значение Substract
127       Иначе
127         Если (Filter.Rule==EActorFilterRule::Replace)
129           Записывает в CurrentSelection значение Result
132 Вызывает SelectedActors->Modify()
133 Вызывает SelectedActors->BeginBatchSelectOperation()
134 Вызывает SelectedActors->DeselectAll()
135 Перебор — for (AActor* Actor:CurrentSelection)
137   Если (Actor!=nullptr)
139     Вызывает SelectedActors->Select(Actor,true)
142 Вызывает SelectedActors->EndBatchSelectOperation()
143 Вызывает GEditor->NoteSelectionChange(true)
144 Возвращает Super::Execute()
```

<a id="sym-351907"></a>

## USelectActorByFilter::USelectActorByFilter

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/SelectActorByFilter.cpp, строка 147 · function

```
USelectActorByFilter::USelectActorByFilter()
```

AST · строки 147–153

```
149 Записывает в Name значение "Select actor by filter"
150 Записывает в Tooltip значение "Select actor from a stack of filter"
151 Записывает в Category значение "Actor"
152 Записывает в bIsTransaction значение true
```

<a id="sym-351908"></a>

## USelectActorBySize::USelectActorBySize

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/SelectActorBySize.cpp, строка 13 · function

```
USelectActorBySize::USelectActorBySize()
```

AST · строки 13–19

```
15 Записывает в Name значение "Select actor by size"
16 Записывает в Tooltip значение "Select the actor depending of their bounding box size"
17 Записывает в Category значение "Actor"
18 Записывает в bIsTransaction значение true
```

<a id="sym-351909"></a>

## USelectActorBySize::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/SelectActorBySize.cpp, строка 21 · function

```
void USelectActorBySize::Execute()
```

AST · строки 21–64

```
23 Объявляет — UWorld* World = GEngine->GetWorldContexts()[0].World();
26 Объявляет — TArray<AActor*> NewSelection;
27 Объявляет — auto FilterPerBoundingBox = [&NewSelection, this](AActor* CurActor) { if (CurActor->GetClass()->HasAnyClassFlags(CLASS_NotPlaceable) ) { return; } FVector BoundingBox, Origin; CurActor->GetActorBounds(false, Origin, BoundingBox, true); BoundingBox *= 2; float Size=SizeThreshold; if (BoundingBox.X < SizeThreshold && BoundingBox.Y < SizeThreshold && BoundingBox.Z < SizeThreshold ) { NewSelection.Add(CurActor); } };
46 Цикл — for (TActorIterator<AActor> It(World, AActor::StaticClass()); It; ++It)
48   Если (*It != nullptr)
50     Вызывает FilterPerBoundingBox(*It)
53 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
54 Вызывает AddObjectToTransaction(SelectedActors)
55 Вызывает SelectedActors->BeginBatchSelectOperation()
56 Вызывает SelectedActors->DeselectAll()
57 Перебор — for (AActor* CurActor : NewSelection)
59   Вызывает SelectedActors->Select(CurActor)
61 Вызывает SelectedActors->EndBatchSelectOperation()
62 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-351910"></a>

## USelectActorBySize::Execute::__anon3097d2a90102

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/SelectActorBySize.cpp, строка 28 · function

```
USelectActorBySize::Execute::__anon3097d2a90102(AActor* CurActor)
```

Лямбда AST · строки 28–44

```
27 Захват лямбды — [&NewSelection, this]
29 Если (CurActor->GetClass()->HasAnyClassFlags(CLASS_NotPlaceable) )
31   Завершает вызов без значения
33 Объявляет — FVector BoundingBox, Origin;
34 Вызывает CurActor->GetActorBounds(false, Origin, BoundingBox, true)
35 Обновляет BoundingBox операцией *= с 2
36 Объявляет — float Size=SizeThreshold;
37 Если (BoundingBox.X < SizeThreshold && BoundingBox.Y < SizeThreshold && BoundingBox.Z < SizeThreshold )
42   Вызывает NewSelection.Add(CurActor)
```

<a id="sym-351911"></a>

## USetHighPrecisionOnMesh::USetHighPrecisionOnMesh

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/SetHighPrecisionOnMesh.cpp, строка 10 · function

```
USetHighPrecisionOnMesh::USetHighPrecisionOnMesh()
```

AST · строки 10–16

```
12 Записывает в Name значение "Set HighPrecision"
13 Записывает в Tooltip значение " Use HighPrecision on mesh used by selected actors"
14 Записывает в Category значение "Mesh"
15 Записывает в bIsTransaction значение true
```

<a id="sym-351912"></a>

## USetHighPrecisionOnMesh::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/SetHighPrecisionOnMesh.cpp, строка 18 · function

```
void USetHighPrecisionOnMesh::Execute()
```

AST · строки 18–51

```
20 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
21 Объявляет — TArray<AActor*> Actors;
22 Объявляет — TArray<UStaticMesh*> StaticMeshes;
23 Вызывает SelectedActors->GetSelectedObjects(Actors)
24 Перебор — for (AActor* Actor:Actors)
26   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
27   Вызывает Actor->GetComponents(StaticMeshComponents)
28   Перебор — for (UStaticMeshComponent* StaticMeshComponent:StaticMeshComponents)
30     Объявляет — UStaticMesh* StaticMesh=StaticMeshComponent->GetStaticMesh();
31     Если (IsValid(StaticMesh))
33       Вызывает StaticMeshes.Add(StaticMesh)
38 Перебор — for (UStaticMesh* StaticMesh:StaticMeshes)
40   Вызывает AddObjectToTransaction(StaticMesh)
41   Цикл — for (int32 LODIndex = 0; LODIndex < StaticMesh->GetNumLODs(); LODIndex++)
43     Объявляет — FMeshBuildSettings& LODBuildSettings = StaticMesh->GetSourceModel(LODIndex).BuildSettings;
44     Записывает в LODBuildSettings.bUseHighPrecisionTangentBasis значение bHighPrecisionTangent
45     Записывает в LODBuildSettings.bUseFullPrecisionUVs значение bHighPrecisionUV
46     Вызывает StaticMesh->PostEditChange()
47     Вызывает StaticMesh->MarkPackageDirty()
50 Завершает вызов без значения
```

<a id="sym-351913"></a>

## UShowLayersCommand::UShowLayersCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 13 · function

```
UShowLayersCommand::UShowLayersCommand()
```

AST · строки 13–18

```
15 Записывает в Name значение "Show layers"
16 Записывает в Tooltip значение "Show specific layers, if isolate, hide the other ones"
17 Записывает в Category значение "Scene"
```

<a id="sym-351914"></a>

## UShowLayersCommand::DisplayParameters

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 20 · function

```
bool UShowLayersCommand::DisplayParameters()
```

AST · строки 20–154

```
22 Объявляет — ULayersSubsystem* LayersSubsystem = GEditor->GetEditorSubsystem<ULayersSubsystem>();
24 Если (LayersSubsystem == nullptr)
26   Вызывает UE_LOGF(LogUserToolBoxBasicCommand, Warning, "Could no retrieve LayersSubsystem")
27   Возвращает false
29 Объявляет — const ISlateStyle& EditorStyle=FAppStyle::Get();
30 Объявляет — TArray<TWeakObjectPtr<ULayer>> AvailableLayers;
31 Вызывает LayersSubsystem->AddAllLayersTo(AvailableLayers)
33 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("UTBAssignToLayer", "SelectLayer", "Select Layer")) .ClientSize(FVector2D(100.f, 30.f * (AvailableLayers.Num()+3))) .IsTopmostWindow(true);
37 Объявляет — bool SelectionValid=false;
38 Объявляет — TSharedRef<SVerticalBox> LayerList = SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .Text(FText::FromString("Ok")) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(EditorStyle, "PropertyEditor.AssetComboStyle") .ForegroundColor(EditorStyle.GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnClicked(FOnClicked::CreateLambda([&SelectionValid,Window]() { SelectionValid=true; Window->RequestDestroyWindow(); return FReply::Handled(); })) ] +SHorizontalBox::Slot() [ SNew(SButton) .Text(FText::FromString("Cancel")) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(EditorStyle, "PropertyEditor.AssetComboStyle") .ForegroundColor(EditorStyle.GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnClicked(FOnClicked::CreateLambda([&SelectionValid,Window]() { Window->RequestDestroyWindow(); return FReply::Handled(); })) ] ] +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return this->bIsolate?ECheckBoxState::Checked:ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { this->bIsolate=NewState==ECheckBoxState::Checked; }) ] +SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Isolate")) ] ];
99 Объявляет — TSet<FName> LayersSelected;
100 Перебор — for (TWeakObjectPtr<ULayer> Layer : AvailableLayers)
101   Объявляет — TSharedPtr<SCheckBox> Checkbox;
102   Операция — LayerList->AddSlot() [ SNew(SButton) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) .ButtonStyle(EditorStyle, "PropertyEditor.AssetComboStyle") .ForegroundColor(EditorStyle.GetColor("PropertyEditor.AssetName.ColorAndOpacity")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) [ SAssignNew(Checkbox,SCheckBox) .Visibility(EVisibility::HitTestInvisible) ] +SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text( FText::FromName(Layer->GetLayerName()) ) .Justification(ETextJustify::Left) ] ] .OnClicked_Lambda([Layer,&LayersSelected, Checkbox]()->FReply { Checkbox->ToggleCheckedState(); if (Checkbox->IsChecked()) { LayersSelected.Add(Layer->GetLayerName()); } else { LayersSelected.Remove(Layer->GetLayerName()); } return FReply::Handled(); }) ]
149 Вызывает Window->SetContent(LayerList)
151 Вызывает GEditor->EditorAddModalWindow(Window)
152 Записывает в Layers значение LayersSelected.Array()
153 Возвращает true
```

<a id="sym-351915"></a>

## UShowLayersCommand::DisplayParameters::__anondda459aa0102

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 51 · function

```
UShowLayersCommand::DisplayParameters::__anondda459aa0102()
```

Лямбда AST · строки 51–55

```
50 Захват лямбды — [&SelectionValid,Window]
52 Записывает в SelectionValid значение true
53 Вызывает Window->RequestDestroyWindow()
54 Возвращает FReply::Handled()
```

<a id="sym-351916"></a>

## UShowLayersCommand::DisplayParameters::__anondda459aa0202

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 66 · function

```
UShowLayersCommand::DisplayParameters::__anondda459aa0202()
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [&SelectionValid,Window]
67 Вызывает Window->RequestDestroyWindow()
68 Возвращает FReply::Handled()
```

<a id="sym-351917"></a>

## UShowLayersCommand::DisplayParameters::__anondda459aa0302

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 82 · function

```
UShowLayersCommand::DisplayParameters::__anondda459aa0302()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Возвращает this->bIsolate?ECheckBoxState::Checked:ECheckBoxState::Unchecked
```

<a id="sym-351918"></a>

## UShowLayersCommand::DisplayParameters::__anondda459aa0402

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 86 · function

```
UShowLayersCommand::DisplayParameters::__anondda459aa0402(ECheckBoxState NewState)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Записывает в this->bIsolate значение NewState==ECheckBoxState::Checked
```

<a id="sym-351919"></a>

## UShowLayersCommand::DisplayParameters::__anondda459aa0502

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 134 · function

```
FReply UShowLayersCommand::DisplayParameters::__anondda459aa0502()
```

Лямбда AST · строки 134–145

```
133 Захват лямбды — [Layer,&LayersSelected, Checkbox]
135 Вызывает Checkbox->ToggleCheckedState()
136 Если (Checkbox->IsChecked())
138   Вызывает LayersSelected.Add(Layer->GetLayerName())
140 Иначе
142   Вызывает LayersSelected.Remove(Layer->GetLayerName())
144 Возвращает FReply::Handled()
```

<a id="sym-351920"></a>

## UShowLayersCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ShowLayersCommand.cpp, строка 156 · function

```
void UShowLayersCommand::Execute()
```

AST · строки 156–183

```
158 Объявляет — ULayersSubsystem* LayersSubsystem = GEditor->GetEditorSubsystem<ULayersSubsystem>();
159 Если (IsValid(LayersSubsystem))
161   Объявляет — TArray<FName> AllLayersName;
162   Объявляет — TArray<FName> Visible;
163   Объявляет — TArray<FName> Invisible;
164   Вызывает LayersSubsystem->AddAllLayerNamesTo(AllLayersName)
165   Перебор — for (FName LayerName:AllLayersName)
167     Если (Layers.Contains(LayerName))
169       Вызывает Visible.Add(LayerName)
171     Иначе
173       Если (bIsolate)
175         Вызывает Invisible.Add(LayerName)
179   Вызывает LayersSubsystem->SetLayersVisibility(Visible,true)
180   Вызывает LayersSubsystem->SetLayersVisibility(Invisible,false)
182 Завершает вызов без значения
```

<a id="sym-351921"></a>

## UTabSpawner::UTabSpawner

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/TabSpawner.cpp, строка 6 · function

```
UTabSpawner::UTabSpawner()
```

AST · строки 6–11

```
8 Записывает в Name значение "Tab Spawner"
9 Записывает в Tooltip значение "Allow you to spawn any tab by name"
10 Записывает в Category значение "Utility"
```

<a id="sym-351922"></a>

## UTabSpawner::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/TabSpawner.cpp, строка 13 · function

```
void UTabSpawner::Execute()
```

AST · строки 13–16

```
15 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TabName)
```

<a id="sym-351923"></a>

## UToggleCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ToggleCommand.cpp, строка 6 · function

```
void UToggleCommand::Execute()
```

AST · строки 6–23

```
8 Если (Commands.IsEmpty())
10   Завершает вызов без значения
12 Если (CurrentIndex>=Commands.Num())
14   Записывает в CurrentIndex значение 0
16 Объявляет — UUTBBaseCommand* Current=Commands[CurrentIndex];
17 Операция — CurrentIndex++
18 Если (!IsValid(Current))
20   Завершает вызов без значения
22 Вызывает Current->ExecuteCommand()
```

<a id="sym-351924"></a>

## UToggleCommandInline::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ToggleCommandInline.cpp, строка 16 · function

```
void UToggleCommandInline::Execute()
```

AST · строки 16–34

```
18 Если (Commands.IsEmpty())
20   Завершает вызов без значения
22 Если (CurrentIndex>=Commands.Num())
24   Записывает в CurrentIndex значение 0
26 Объявляет — UUTBBaseCommand* Current=Commands[CurrentIndex];
27 Операция — CurrentIndex++
28 Если (!IsValid(Current))
30   Завершает вызов без значения
32 Вызывает Current->ExecuteCommand()
```

<a id="sym-351925"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/UserToolBoxBasicCommand.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogUserToolBoxBasicCommand)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-351926"></a>

## FUserToolBox_BasicCommandModule::StartupModule

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/UserToolBoxBasicCommand.cpp, строка 18 · function

```
void FUserToolBox_BasicCommandModule::StartupModule()
```

AST · строки 18–24

```
21 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
22 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UBaseCompositeCommand::StaticClass()->GetFName(),FOnGetDetailCustomizationInstance::CreateStatic(&FBaseCompositeCommandCustomization::MakeInstance))
23 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FBindableActionInfo::StaticStruct()->GetFName(),FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBindableActionPropertyCustomization::MakeInstance))
```

<a id="sym-351927"></a>

## FUserToolBox_BasicCommandModule::ShutdownModule

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/UserToolBoxBasicCommand.cpp, строка 26 · function

```
void FUserToolBox_BasicCommandModule::ShutdownModule()
```

AST · строки 26–30

```
27 Пустое тело функции.
```

<a id="sym-351928"></a>

## UZoomAll::UZoomAll

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ZoomAll.cpp, строка 10 · function

```
UZoomAll::UZoomAll()
```

AST · строки 10–15

```
12 Записывает в Name значение "Zoom All"
13 Записывает в Tooltip значение "Zoom the camera to see the whole scene"
14 Записывает в Category значение "Viewport"
```

<a id="sym-351929"></a>

## UZoomAll::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Private/ZoomAll.cpp, строка 17 · function

```
void UZoomAll::Execute()
```

AST · строки 17–36

```
19 Объявляет — UWorld* World = GEngine->GetWorldContexts()[0].World();
21 Объявляет — TActorIterator<AActor> Actor(World, AActor::StaticClass());
22 Объявляет — FBox BoundingBox = Actor->GetComponentsBoundingBox();
24 Цикл — for (; Actor; ++Actor)
26   Если (*Actor != nullptr)
28     Обновляет BoundingBox операцией += с Actor->GetComponentsBoundingBox()
32 Объявляет — FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(GEditor->GetActiveViewport()->GetClient());
33 Вызывает EditorViewportClient->FocusViewportOnBox(BoundingBox)
```

<a id="sym-351930"></a>

## UBaseActorFilter::Filter

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 21 · prototype

```
TArray<AActor * > UBaseActorFilter::Filter(const TArray<AActor * > & Source)
```

Явное объявление · строки 21–21

```
21 Событие UBaseActorFilter::Filter допускает переопределение в Blueprint. Нативная точка реализации — Filter_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0352.md#sym-351829)

<a id="sym-351931"></a>

## UBaseActorFilter::FilterUnit

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 23 · prototype

```
bool UBaseActorFilter::FilterUnit(AActor * Source)
```

Явное объявление · строки 23–23

```
23 Событие UBaseActorFilter::FilterUnit допускает переопределение в Blueprint. Нативная точка реализации — FilterUnit_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0352.md#sym-351830)

<a id="sym-351932"></a>

## UBaseActorFilter::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 28 · function

```
TArray<AActor * > UBaseActorFilter::FilterImpl(const TArray<AActor * > & Source)
```

AST · строки 28–52

```
30 Объявляет — TArray<AActor*> GroupFilter;
31 Объявляет — TArray<AActor*> Result;
32 Вызывает GroupFilter.Reserve(Source.Num())
33 Записывает в GroupFilter значение bShouldRunGlobalFilter?Filter(Source):Source
35 Вызывает Result.Reserve(GroupFilter.Num())
36 Если (bShouldRunUnitFilter)
38   Перебор — for (AActor* ActorToFilter:GroupFilter)
40     Если (FilterUnit(ActorToFilter))
42       Вызывает Result.Add(ActorToFilter)
46 Иначе
48   Записывает в Result значение GroupFilter
50 Вызывает Result.Shrink()
51 Возвращает Result
```

<a id="sym-351933"></a>

## UGetAllDescendants::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 61 · prototype

```
TArray<AActor * > UGetAllDescendants::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351831)

<a id="sym-351934"></a>

## UGetParents::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 71 · prototype

```
TArray<AActor * > UGetParents::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351832)

<a id="sym-351935"></a>

## UHasAttachedActor::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 78 · prototype

```
TArray<AActor * > UHasAttachedActor::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351833)

<a id="sym-351936"></a>

## UHasComponentOfClass::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 88 · prototype

```
TArray<AActor * > UHasComponentOfClass::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351834)

<a id="sym-351937"></a>

## UHasMetadataByKey::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 97 · prototype

```
TArray<AActor * > UHasMetadataByKey::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351835)

<a id="sym-351938"></a>

## UHasMetadataByKeyAndValue::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 108 · prototype

```
TArray<AActor * > UHasMetadataByKeyAndValue::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351836)

<a id="sym-351939"></a>

## UIsClassOf::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 119 · prototype

```
TArray<AActor * > UIsClassOf::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351837)

<a id="sym-351940"></a>

## UGetNDescendants::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 130 · prototype

```
TArray<AActor * > UGetNDescendants::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351838)

<a id="sym-351941"></a>

## UHasMetadataByKeyAndValueDropDown::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 138 · prototype

```
TArray<AActor * > UHasMetadataByKeyAndValueDropDown::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351839)

<a id="sym-351942"></a>

## UEmptyStaticMeshActor::FilterImpl

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ActorFilter/BaseActorFilter.h, строка 146 · prototype

```
TArray<AActor * > UEmptyStaticMeshActor::FilterImpl(const TArray<AActor * > & Source)
```

[Разбор связанной реализации](symbols-0352.md#sym-351842)

<a id="sym-351943"></a>

## UAssignToLayer::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/AssignToLayer.h, строка 19 · prototype

```
void UAssignToLayer::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351843)

<a id="sym-351944"></a>

## UAssignToLayer::GetLayerName

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/AssignToLayer.h, строка 20 · prototype

```
FName UAssignToLayer::GetLayerName(TWeakObjectPtr<ULayer> Layer)
```

[Разбор связанной реализации](symbols-0352.md#sym-351846)

<a id="sym-351945"></a>

## UAssignToLayer::UAssignToLayer

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/AssignToLayer.h, строка 21 · prototype

```
UAssignToLayer::UAssignToLayer()
```

[Разбор связанной реализации](symbols-0352.md#sym-351847)

<a id="sym-351946"></a>

## UAssignToLevel::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/AssignToLevel.h, строка 18 · prototype

```
void UAssignToLevel::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351848)

<a id="sym-351947"></a>

## UAssignToLevel::UAssignToLevel

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/AssignToLevel.h, строка 19 · prototype

```
UAssignToLevel::UAssignToLevel()
```

[Разбор связанной реализации](symbols-0352.md#sym-351850)

<a id="sym-351948"></a>

## UBaseCompositeCommand::UBaseCompositeCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/BaseCompositeCommand.h, строка 21 · function

```
UBaseCompositeCommand::UBaseCompositeCommand()
```

AST · строки 21–26

```
23 Записывает в Name значение "Toggle Command"
24 Записывает в Tooltip значение "This command let you execute sequentially some already registered command, one at a time (placeholder section is a good place to register these commands)"
25 Записывает в Category значение "Builtin"
```

<a id="sym-351949"></a>

## UBaseCompositeCommand::CopyCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/BaseCompositeCommand.h, строка 28 · prototype

```
UUTBBaseCommand * UBaseCompositeCommand::CopyCommand(UObject * Owner) const
```

[Разбор связанной реализации](symbols-0352.md#sym-351851)

<a id="sym-351950"></a>

## UBaseCompositeInlineCommand::UBaseCompositeInlineCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/BaseCompositeInlineCommand.h, строка 21 · function

```
UBaseCompositeInlineCommand::UBaseCompositeInlineCommand()
```

AST · строки 21–26

```
23 Записывает в Name значение "Toggle Command"
24 Записывает в Tooltip значение "This command let you execute sequentially some already registered command, one at a time (placeholder section is a good place to register these commands)"
25 Записывает в Category значение "Builtin"
```

<a id="sym-351951"></a>

## UChangeViewMode::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ChangeViewMode.h, строка 20 · prototype

```
void UChangeViewMode::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351852)

<a id="sym-351952"></a>

## UChangeViewMode::UChangeViewMode

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ChangeViewMode.h, строка 21 · prototype

```
UChangeViewMode::UChangeViewMode()
```

[Разбор связанной реализации](symbols-0352.md#sym-351853)

<a id="sym-351953"></a>

## UCleanHierarchy::UCleanHierarchy

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/CleanHierarchy.h, строка 23 · prototype

```
UCleanHierarchy::UCleanHierarchy()
```

[Разбор связанной реализации](symbols-0352.md#sym-351856)

<a id="sym-351954"></a>

## UCleanHierarchy::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/CleanHierarchy.h, строка 24 · prototype

```
void UCleanHierarchy::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351857)

<a id="sym-351955"></a>

## UCompositeCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/CompositeCommand.h, строка 21 · prototype

```
void UCompositeCommand::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351858)

<a id="sym-351956"></a>

## UCompositeCommand::UCompositeCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/CompositeCommand.h, строка 22 · function

```
UCompositeCommand::UCompositeCommand()
```

AST · строки 22–27

```
24 Записывает в Name значение "Composite Command"
25 Записывает в Tooltip значение "This command let you execute sequentially other already set command (the placeholder section is a good place to register these commands"
26 Записывает в Category значение "Utility"
```

<a id="sym-351957"></a>

## UCompositeInlineCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/CompositeInlineCommand.h, строка 21 · prototype

```
void UCompositeInlineCommand::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351859)

<a id="sym-351958"></a>

## UCompositeInlineCommand::UCompositeInlineCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/CompositeInlineCommand.h, строка 22 · function

```
UCompositeInlineCommand::UCompositeInlineCommand()
```

AST · строки 22–27

```
24 Записывает в Name значение "Composite Inline Command"
25 Записывает в Tooltip значение "This command let you execute sequentially other already set command (the placeholder section is a good place to register these commands"
26 Записывает в Category значение "Utility"
```

<a id="sym-351959"></a>

## UConsoleVariable::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ConsoleVariable.h, строка 20 · prototype

```
void UConsoleVariable::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351860)

<a id="sym-351960"></a>

## UConsoleVariable::UConsoleVariable

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ConsoleVariable.h, строка 22 · function

```
UConsoleVariable::UConsoleVariable()
```

AST · строки 22–27

```
24 Записывает в Name значение "Console Variable Command"
25 Записывает в Tooltip значение "This console command let you execute any console variable/command"
26 Записывает в Category значение "Utility"
```

<a id="sym-351961"></a>

## UEngineCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/EngineCommand.h, строка 20 · prototype

```
void UEngineCommand::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351889)

<a id="sym-351962"></a>

## UEngineCommand::UEngineCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/EngineCommand.h, строка 21 · function

```
UEngineCommand::UEngineCommand()
```

AST · строки 21–26

```
23 Записывает в Name значение "Engine Command"
24 Записывает в Tooltip значение "This command let you execute any engine command"
25 Записывает в Category значение "Utility"
```

<a id="sym-351963"></a>

## UExecuteBindableAction::UExecuteBindableAction

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ExecuteBindableAction.h, строка 28 · prototype

```
UExecuteBindableAction::UExecuteBindableAction()
```

[Разбор связанной реализации](symbols-0352.md#sym-351890)

<a id="sym-351964"></a>

## UExecuteBindableAction::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ExecuteBindableAction.h, строка 35 · prototype

```
void UExecuteBindableAction::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351891)

<a id="sym-351965"></a>

## UExecutePythonScript::UExecutePythonScript

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ExecutePythonScript.h, строка 18 · prototype

```
UExecutePythonScript::UExecutePythonScript()
```

[Разбор связанной реализации](symbols-0352.md#sym-351892)

<a id="sym-351966"></a>

## UExecutePythonScript::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ExecutePythonScript.h, строка 27 · prototype

```
void UExecutePythonScript::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351893)

<a id="sym-351967"></a>

## UFillStaticMeshActor::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/FillStaticMeshActor.h, строка 24 · prototype

```
void UFillStaticMeshActor::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351894)

<a id="sym-351968"></a>

## UFillStaticMeshActor::UFillStaticMeshActor

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/FillStaticMeshActor.h, строка 25 · prototype

```
UFillStaticMeshActor::UFillStaticMeshActor()
```

[Разбор связанной реализации](symbols-0352.md#sym-351895)

<a id="sym-351969"></a>

## UFlipNormals::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/FlipNormals.h, строка 18 · prototype

```
void UFlipNormals::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351896)

<a id="sym-351970"></a>

## UFlipNormals::UFlipNormals

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/FlipNormals.h, строка 19 · prototype

```
UFlipNormals::UFlipNormals()
```

[Разбор связанной реализации](symbols-0352.md#sym-351897)

<a id="sym-351971"></a>

## UIsolateSelection::UIsolateSelection

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/IsolateSelection.h, строка 19 · prototype

```
UIsolateSelection::UIsolateSelection()
```

[Разбор связанной реализации](symbols-0352.md#sym-351898)

<a id="sym-351972"></a>

## UIsolateSelection::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/IsolateSelection.h, строка 20 · prototype

```
void UIsolateSelection::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351899)

<a id="sym-351973"></a>

## UMerge::UMerge

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/MergeCommand.h, строка 20 · prototype

```
UMerge::UMerge()
```

[Разбор связанной реализации](symbols-0352.md#sym-351900)

<a id="sym-351974"></a>

## UMerge::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/MergeCommand.h, строка 21 · prototype

```
void UMerge::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351901)

<a id="sym-351975"></a>

## UMirrorActorCommand::UMirrorActorCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/MirrorActorCommand.h, строка 23 · prototype

```
UMirrorActorCommand::UMirrorActorCommand()
```

[Разбор связанной реализации](symbols-0352.md#sym-351902)

<a id="sym-351976"></a>

## UMirrorActorCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/MirrorActorCommand.h, строка 24 · prototype

```
void UMirrorActorCommand::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351903)

<a id="sym-351977"></a>

## UPushComponentMaterialIntoMesh::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/PushComponentMaterialIntoMesh.h, строка 18 · prototype

```
void UPushComponentMaterialIntoMesh::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351904)

<a id="sym-351978"></a>

## UPushComponentMaterialIntoMesh::UPushComponentMaterialIntoMesh

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/PushComponentMaterialIntoMesh.h, строка 20 · prototype

```
UPushComponentMaterialIntoMesh::UPushComponentMaterialIntoMesh()
```

[Разбор связанной реализации](symbols-0352.md#sym-351905)

<a id="sym-351979"></a>

## USelectActorByFilter::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/SelectActorByFilter.h, строка 52 · prototype

```
void USelectActorByFilter::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351906)

<a id="sym-351980"></a>

## USelectActorByFilter::USelectActorByFilter

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/SelectActorByFilter.h, строка 53 · prototype

```
USelectActorByFilter::USelectActorByFilter()
```

[Разбор связанной реализации](symbols-0352.md#sym-351907)

<a id="sym-351981"></a>

## USelectActorBySize::USelectActorBySize

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/SelectActorBySize.h, строка 20 · prototype

```
USelectActorBySize::USelectActorBySize()
```

[Разбор связанной реализации](symbols-0352.md#sym-351908)

<a id="sym-351982"></a>

## USelectActorBySize::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/SelectActorBySize.h, строка 21 · prototype

```
void USelectActorBySize::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351909)

<a id="sym-351983"></a>

## USetHighPrecisionOnMesh::USetHighPrecisionOnMesh

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/SetHighPrecisionOnMesh.h, строка 22 · prototype

```
USetHighPrecisionOnMesh::USetHighPrecisionOnMesh()
```

[Разбор связанной реализации](symbols-0352.md#sym-351911)

<a id="sym-351984"></a>

## USetHighPrecisionOnMesh::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/SetHighPrecisionOnMesh.h, строка 23 · prototype

```
void USetHighPrecisionOnMesh::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351912)

<a id="sym-351985"></a>

## UShowLayersCommand::UShowLayersCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ShowLayersCommand.h, строка 22 · prototype

```
UShowLayersCommand::UShowLayersCommand()
```

[Разбор связанной реализации](symbols-0352.md#sym-351913)

<a id="sym-351986"></a>

## UShowLayersCommand::DisplayParameters

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ShowLayersCommand.h, строка 23 · prototype

```
bool UShowLayersCommand::DisplayParameters()
```

[Разбор связанной реализации](symbols-0352.md#sym-351914)

<a id="sym-351987"></a>

## UShowLayersCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ShowLayersCommand.h, строка 24 · prototype

```
void UShowLayersCommand::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351920)

<a id="sym-351988"></a>

## UTabSpawner::UTabSpawner

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/TabSpawner.h, строка 16 · prototype

```
UTabSpawner::UTabSpawner()
```

[Разбор связанной реализации](symbols-0352.md#sym-351921)

<a id="sym-351989"></a>

## UTabSpawner::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/TabSpawner.h, строка 20 · prototype

```
void UTabSpawner::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351922)

<a id="sym-351990"></a>

## UToggleCommand::UToggleCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ToggleCommand.h, строка 22 · function

```
UToggleCommand::UToggleCommand()
```

AST · строки 22–27

```
24 Записывает в Name значение "Toggle Command"
25 Записывает в Tooltip значение "This command let you execute sequentially some already registered command, one at a time (placeholder section is a good place to register these commands)"
26 Записывает в Category значение "Utility"
```

<a id="sym-351991"></a>

## UToggleCommand::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ToggleCommand.h, строка 32 · prototype

```
void UToggleCommand::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351923)

<a id="sym-351992"></a>

## UToggleCommandInline::UToggleCommandInline

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ToggleCommandInline.h, строка 25 · function

```
UToggleCommandInline::UToggleCommandInline()
```

AST · строки 25–30

```
27 Записывает в Name значение "Toggle Command Inline"
28 Записывает в Tooltip значение "This command let you execute sequentially some already registered command, one at a time (placeholder section is a good place to register these commands)"
29 Записывает в Category значение "Utility"
```

<a id="sym-351993"></a>

## UToggleCommandInline::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ToggleCommandInline.h, строка 35 · prototype

```
void UToggleCommandInline::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351924)

<a id="sym-351994"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/UserToolBoxBasicCommand.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUserToolBoxBasicCommand,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-351995"></a>

## FUserToolBox_BasicCommandModule::StartupModule

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/UserToolBoxBasicCommand.h, строка 14 · prototype

```
void FUserToolBox_BasicCommandModule::StartupModule()
```

[Разбор связанной реализации](symbols-0352.md#sym-351926)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-351996"></a>

## FUserToolBox_BasicCommandModule::ShutdownModule

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/UserToolBoxBasicCommand.h, строка 15 · prototype

```
void FUserToolBox_BasicCommandModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0352.md#sym-351927)

<a id="sym-351997"></a>

## UZoomAll::UZoomAll

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ZoomAll.h, строка 17 · prototype

```
UZoomAll::UZoomAll()
```

[Разбор связанной реализации](symbols-0352.md#sym-351928)

<a id="sym-351998"></a>

## UZoomAll::Execute

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/Public/ZoomAll.h, строка 18 · prototype

```
void UZoomAll::Execute()
```

[Разбор связанной реализации](symbols-0352.md#sym-351929)

<a id="sym-351999"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.cpp, строка 13 · function

```
FText FAssetTypeActions_UTBEditorBlueprint::GetName() const
```

Возвращает результат FText::FromString с аргументами "User ToolBox Command Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FText::FromString("User ToolBox Command Blueprint")
```

<a id="sym-352000"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetTypeColor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.cpp, строка 18 · function

```
FColor FAssetTypeActions_UTBEditorBlueprint::GetTypeColor() const
```

Возвращает результат FColor с аргументами 0, 169, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FColor(0, 169, 0)
```

