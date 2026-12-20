# Записи 286001–287000

[По модулям](README.md) · [Предыдущий том](symbols-0286.md) · [Следующий том](symbols-0288.md)

<a id="sym-286001"></a>

## onnx::SequenceProto::_internal_tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1033 · function

```
int onnx::SequenceProto::_internal_tensor_values_size() const
```

Возвращает результат tensor_values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1033–1035

```
1034 Возвращает tensor_values_.size()
```

<a id="sym-286002"></a>

## onnx::SequenceProto::tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1036 · function

```
int onnx::SequenceProto::tensor_values_size() const
```

Возвращает результат _internal_tensor_values_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1038

```
1037 Возвращает _internal_tensor_values_size()
```

<a id="sym-286003"></a>

## onnx::SequenceProto::mutable_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1039 · function

```
::onnx::TensorProto * onnx::SequenceProto::mutable_tensor_values(int index)
```

Возвращает результат tensor_values_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1042

```
1041 Возвращает tensor_values_.Mutable(index)
```

<a id="sym-286004"></a>

## onnx::SequenceProto::mutable_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1044 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> * onnx::SequenceProto::mutable_tensor_values()
```

Применяет унарный оператор & к tensor_values_ и возвращает результат.

AST · строки 1044–1047

```
1046 Возвращает &tensor_values_
```

<a id="sym-286005"></a>

## onnx::SequenceProto::_internal_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1048 · function

```
const::onnx::TensorProto & onnx::SequenceProto::_internal_tensor_values(int index) const
```

Возвращает результат tensor_values_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1048–1050

```
1049 Возвращает tensor_values_.Get(index)
```

<a id="sym-286006"></a>

## onnx::SequenceProto::tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1051 · function

```
const::onnx::TensorProto & onnx::SequenceProto::tensor_values(int index) const
```

Возвращает результат _internal_tensor_values с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1051–1054

```
1053 Возвращает _internal_tensor_values(index)
```

<a id="sym-286007"></a>

## onnx::SequenceProto::_internal_add_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1055 · function

```
::onnx::TensorProto * onnx::SequenceProto::_internal_add_tensor_values()
```

Возвращает результат tensor_values_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1057

```
1056 Возвращает tensor_values_.Add()
```

<a id="sym-286008"></a>

## onnx::SequenceProto::add_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1058 · function

```
::onnx::TensorProto * onnx::SequenceProto::add_tensor_values()
```

AST · строки 1058–1062

```
1059 Объявляет — ::onnx::TensorProto* _add = _internal_add_tensor_values();
1061 Возвращает _add
```

<a id="sym-286009"></a>

## onnx::SequenceProto::tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1064 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> & onnx::SequenceProto::tensor_values() const
```

AST · строки 1064–1067

```
1066 Возвращает tensor_values_
```

<a id="sym-286010"></a>

## onnx::SequenceProto::_internal_sparse_tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1070 · function

```
int onnx::SequenceProto::_internal_sparse_tensor_values_size() const
```

Возвращает результат sparse_tensor_values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1072

```
1071 Возвращает sparse_tensor_values_.size()
```

<a id="sym-286011"></a>

## onnx::SequenceProto::sparse_tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1073 · function

```
int onnx::SequenceProto::sparse_tensor_values_size() const
```

Возвращает результат _internal_sparse_tensor_values_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1075

```
1074 Возвращает _internal_sparse_tensor_values_size()
```

<a id="sym-286012"></a>

## onnx::SequenceProto::mutable_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1076 · function

```
::onnx::SparseTensorProto * onnx::SequenceProto::mutable_sparse_tensor_values(int index)
```

Возвращает результат sparse_tensor_values_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает sparse_tensor_values_.Mutable(index)
```

<a id="sym-286013"></a>

## onnx::SequenceProto::mutable_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1081 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SparseTensorProto> * onnx::SequenceProto::mutable_sparse_tensor_values()
```

Применяет унарный оператор & к sparse_tensor_values_ и возвращает результат.

AST · строки 1081–1084

```
1083 Возвращает &sparse_tensor_values_
```

<a id="sym-286014"></a>

## onnx::SequenceProto::_internal_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1085 · function

```
const::onnx::SparseTensorProto & onnx::SequenceProto::_internal_sparse_tensor_values(int index) const
```

Возвращает результат sparse_tensor_values_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1085–1087

```
1086 Возвращает sparse_tensor_values_.Get(index)
```

<a id="sym-286015"></a>

## onnx::SequenceProto::sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1088 · function

```
const::onnx::SparseTensorProto & onnx::SequenceProto::sparse_tensor_values(int index) const
```

Возвращает результат _internal_sparse_tensor_values с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1088–1091

```
1090 Возвращает _internal_sparse_tensor_values(index)
```

<a id="sym-286016"></a>

## onnx::SequenceProto::_internal_add_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1092 · function

```
::onnx::SparseTensorProto * onnx::SequenceProto::_internal_add_sparse_tensor_values()
```

Возвращает результат sparse_tensor_values_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1094

```
1093 Возвращает sparse_tensor_values_.Add()
```

<a id="sym-286017"></a>

## onnx::SequenceProto::add_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1095 · function

```
::onnx::SparseTensorProto * onnx::SequenceProto::add_sparse_tensor_values()
```

AST · строки 1095–1099

```
1096 Объявляет — ::onnx::SparseTensorProto* _add = _internal_add_sparse_tensor_values();
1098 Возвращает _add
```

<a id="sym-286018"></a>

## onnx::SequenceProto::sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1101 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SparseTensorProto> & onnx::SequenceProto::sparse_tensor_values() const
```

AST · строки 1101–1104

```
1103 Возвращает sparse_tensor_values_
```

<a id="sym-286019"></a>

## onnx::SequenceProto::_internal_sequence_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1107 · function

```
int onnx::SequenceProto::_internal_sequence_values_size() const
```

Возвращает результат sequence_values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1109

```
1108 Возвращает sequence_values_.size()
```

<a id="sym-286020"></a>

## onnx::SequenceProto::sequence_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1110 · function

```
int onnx::SequenceProto::sequence_values_size() const
```

Возвращает результат _internal_sequence_values_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1110–1112

```
1111 Возвращает _internal_sequence_values_size()
```

<a id="sym-286021"></a>

## onnx::SequenceProto::clear_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1113 · function

```
void onnx::SequenceProto::clear_sequence_values()
```

Передаёт управление sequence_values_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1113–1115

```
1114 Вызывает sequence_values_.Clear()
```

<a id="sym-286022"></a>

## onnx::SequenceProto::mutable_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1116 · function

```
::onnx::SequenceProto * onnx::SequenceProto::mutable_sequence_values(int index)
```

Возвращает результат sequence_values_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1116–1119

```
1118 Возвращает sequence_values_.Mutable(index)
```

<a id="sym-286023"></a>

## onnx::SequenceProto::mutable_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1121 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SequenceProto> * onnx::SequenceProto::mutable_sequence_values()
```

Применяет унарный оператор & к sequence_values_ и возвращает результат.

AST · строки 1121–1124

```
1123 Возвращает &sequence_values_
```

<a id="sym-286024"></a>

## onnx::SequenceProto::_internal_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1125 · function

```
const::onnx::SequenceProto & onnx::SequenceProto::_internal_sequence_values(int index) const
```

Возвращает результат sequence_values_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1125–1127

```
1126 Возвращает sequence_values_.Get(index)
```

<a id="sym-286025"></a>

## onnx::SequenceProto::sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1128 · function

```
const::onnx::SequenceProto & onnx::SequenceProto::sequence_values(int index) const
```

Возвращает результат _internal_sequence_values с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1128–1131

```
1130 Возвращает _internal_sequence_values(index)
```

<a id="sym-286026"></a>

## onnx::SequenceProto::_internal_add_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1132 · function

```
::onnx::SequenceProto * onnx::SequenceProto::_internal_add_sequence_values()
```

Возвращает результат sequence_values_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1134

```
1133 Возвращает sequence_values_.Add()
```

<a id="sym-286027"></a>

## onnx::SequenceProto::add_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1135 · function

```
::onnx::SequenceProto * onnx::SequenceProto::add_sequence_values()
```

AST · строки 1135–1139

```
1136 Объявляет — ::onnx::SequenceProto* _add = _internal_add_sequence_values();
1138 Возвращает _add
```

<a id="sym-286028"></a>

## onnx::SequenceProto::sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1141 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SequenceProto> & onnx::SequenceProto::sequence_values() const
```

AST · строки 1141–1144

```
1143 Возвращает sequence_values_
```

<a id="sym-286029"></a>

## onnx::SequenceProto::_internal_map_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1147 · function

```
int onnx::SequenceProto::_internal_map_values_size() const
```

Возвращает результат map_values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1147–1149

```
1148 Возвращает map_values_.size()
```

<a id="sym-286030"></a>

## onnx::SequenceProto::map_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1150 · function

```
int onnx::SequenceProto::map_values_size() const
```

Возвращает результат _internal_map_values_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1150–1152

```
1151 Возвращает _internal_map_values_size()
```

<a id="sym-286031"></a>

## onnx::SequenceProto::clear_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1153 · function

```
void onnx::SequenceProto::clear_map_values()
```

Передаёт управление map_values_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1153–1155

```
1154 Вызывает map_values_.Clear()
```

<a id="sym-286032"></a>

## onnx::SequenceProto::mutable_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1156 · function

```
::onnx::MapProto * onnx::SequenceProto::mutable_map_values(int index)
```

Возвращает результат map_values_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1159

```
1158 Возвращает map_values_.Mutable(index)
```

<a id="sym-286033"></a>

## onnx::SequenceProto::mutable_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1161 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::MapProto> * onnx::SequenceProto::mutable_map_values()
```

Применяет унарный оператор & к map_values_ и возвращает результат.

AST · строки 1161–1164

```
1163 Возвращает &map_values_
```

<a id="sym-286034"></a>

## onnx::SequenceProto::_internal_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1165 · function

```
const::onnx::MapProto & onnx::SequenceProto::_internal_map_values(int index) const
```

Возвращает результат map_values_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1165–1167

```
1166 Возвращает map_values_.Get(index)
```

<a id="sym-286035"></a>

## onnx::SequenceProto::map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1168 · function

```
const::onnx::MapProto & onnx::SequenceProto::map_values(int index) const
```

Возвращает результат _internal_map_values с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1168–1171

```
1170 Возвращает _internal_map_values(index)
```

<a id="sym-286036"></a>

## onnx::SequenceProto::_internal_add_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1172 · function

```
::onnx::MapProto * onnx::SequenceProto::_internal_add_map_values()
```

Возвращает результат map_values_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1172–1174

```
1173 Возвращает map_values_.Add()
```

<a id="sym-286037"></a>

## onnx::SequenceProto::add_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1175 · function

```
::onnx::MapProto * onnx::SequenceProto::add_map_values()
```

AST · строки 1175–1179

```
1176 Объявляет — ::onnx::MapProto* _add = _internal_add_map_values();
1178 Возвращает _add
```

<a id="sym-286038"></a>

## onnx::SequenceProto::map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1181 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::MapProto> & onnx::SequenceProto::map_values() const
```

AST · строки 1181–1184

```
1183 Возвращает map_values_
```

<a id="sym-286039"></a>

## onnx::SequenceProto::_internal_optional_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1187 · function

```
int onnx::SequenceProto::_internal_optional_values_size() const
```

Возвращает результат optional_values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1189

```
1188 Возвращает optional_values_.size()
```

<a id="sym-286040"></a>

## onnx::SequenceProto::optional_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1190 · function

```
int onnx::SequenceProto::optional_values_size() const
```

Возвращает результат _internal_optional_values_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1190–1192

```
1191 Возвращает _internal_optional_values_size()
```

<a id="sym-286041"></a>

## onnx::SequenceProto::clear_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1193 · function

```
void onnx::SequenceProto::clear_optional_values()
```

Передаёт управление optional_values_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1193–1195

```
1194 Вызывает optional_values_.Clear()
```

<a id="sym-286042"></a>

## onnx::SequenceProto::mutable_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1196 · function

```
::onnx::OptionalProto * onnx::SequenceProto::mutable_optional_values(int index)
```

Возвращает результат optional_values_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1199

```
1198 Возвращает optional_values_.Mutable(index)
```

<a id="sym-286043"></a>

## onnx::SequenceProto::mutable_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1201 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OptionalProto> * onnx::SequenceProto::mutable_optional_values()
```

Применяет унарный оператор & к optional_values_ и возвращает результат.

AST · строки 1201–1204

```
1203 Возвращает &optional_values_
```

<a id="sym-286044"></a>

## onnx::SequenceProto::_internal_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1205 · function

```
const::onnx::OptionalProto & onnx::SequenceProto::_internal_optional_values(int index) const
```

Возвращает результат optional_values_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1205–1207

```
1206 Возвращает optional_values_.Get(index)
```

<a id="sym-286045"></a>

## onnx::SequenceProto::optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1208 · function

```
const::onnx::OptionalProto & onnx::SequenceProto::optional_values(int index) const
```

Возвращает результат _internal_optional_values с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1208–1211

```
1210 Возвращает _internal_optional_values(index)
```

<a id="sym-286046"></a>

## onnx::SequenceProto::_internal_add_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1212 · function

```
::onnx::OptionalProto * onnx::SequenceProto::_internal_add_optional_values()
```

Возвращает результат optional_values_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1214

```
1213 Возвращает optional_values_.Add()
```

<a id="sym-286047"></a>

## onnx::SequenceProto::add_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1215 · function

```
::onnx::OptionalProto * onnx::SequenceProto::add_optional_values()
```

AST · строки 1215–1219

```
1216 Объявляет — ::onnx::OptionalProto* _add = _internal_add_optional_values();
1218 Возвращает _add
```

<a id="sym-286048"></a>

## onnx::SequenceProto::optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1221 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OptionalProto> & onnx::SequenceProto::optional_values() const
```

AST · строки 1221–1224

```
1223 Возвращает optional_values_
```

<a id="sym-286049"></a>

## onnx::MapProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1231 · function

```
bool onnx::MapProto::_internal_has_name() const
```

AST · строки 1231–1234

```
1232 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
1233 Возвращает value
```

<a id="sym-286050"></a>

## onnx::MapProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1235 · function

```
bool onnx::MapProto::has_name() const
```

Возвращает результат _internal_has_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1237

```
1236 Возвращает _internal_has_name()
```

<a id="sym-286051"></a>

## onnx::MapProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1238 · function

```
void onnx::MapProto::clear_name()
```

AST · строки 1238–1241

```
1239 Вызывает name_.ClearToEmpty()
1240 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-286052"></a>

## onnx::MapProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1242 · function

```
const std::string & onnx::MapProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1242–1245

```
1244 Возвращает _internal_name()
```

<a id="sym-286053"></a>

## onnx::MapProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1248 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::MapProto::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 1248–1252

```
1249 Обновляет _has_bits_[0] операцией |= с 0x00000001u
1250 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-286054"></a>

## onnx::MapProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1253 · function

```
std::string * onnx::MapProto::mutable_name()
```

AST · строки 1253–1257

```
1254 Объявляет — std::string* _s = _internal_mutable_name();
1256 Возвращает _s
```

<a id="sym-286055"></a>

## onnx::MapProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1258 · function

```
const std::string & onnx::MapProto::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1258–1260

```
1259 Возвращает name_.Get()
```

<a id="sym-286056"></a>

## onnx::MapProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1261 · function

```
void onnx::MapProto::_internal_set_name(const std::string & value)
```

AST · строки 1261–1264

```
1262 Обновляет _has_bits_[0] операцией |= с 0x00000001u
1263 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-286057"></a>

## onnx::MapProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1265 · function

```
std::string * onnx::MapProto::_internal_mutable_name()
```

AST · строки 1265–1268

```
1266 Обновляет _has_bits_[0] операцией |= с 0x00000001u
1267 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-286058"></a>

## onnx::MapProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1269 · function

```
std::string * onnx::MapProto::release_name()
```

AST · строки 1269–1282

```
1271 Если (!_internal_has_name())
1272   Возвращает nullptr
1274 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
1275 Объявляет — auto* p = name_.Release();
1276 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1277   Если (name_.IsDefault())
1278     Вызывает name_.Set("", GetArenaForAllocation())
1281 Возвращает p
```

<a id="sym-286059"></a>

## onnx::MapProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1283 · function

```
void onnx::MapProto::set_allocated_name(std::string * name)
```

AST · строки 1283–1296

```
1284 Если (name != nullptr)
1285   Обновляет _has_bits_[0] операцией |= с 0x00000001u
1286 Иначе
1287   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
1289 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
1290 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1291   Если (name_.IsDefault())
1292     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-286060"></a>

## onnx::MapProto::_internal_has_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1299 · function

```
bool onnx::MapProto::_internal_has_key_type() const
```

AST · строки 1299–1302

```
1300 Объявляет — bool value = (_has_bits_[0] & 0x00000004u) != 0;
1301 Возвращает value
```

<a id="sym-286061"></a>

## onnx::MapProto::has_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1303 · function

```
bool onnx::MapProto::has_key_type() const
```

Возвращает результат _internal_has_key_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1303–1305

```
1304 Возвращает _internal_has_key_type()
```

<a id="sym-286062"></a>

## onnx::MapProto::clear_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1306 · function

```
void onnx::MapProto::clear_key_type()
```

AST · строки 1306–1309

```
1307 Записывает в key_type_ значение 0
1308 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-286063"></a>

## onnx::MapProto::_internal_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1310 · function

```
int32_t onnx::MapProto::_internal_key_type() const
```

AST · строки 1310–1312

```
1311 Возвращает key_type_
```

<a id="sym-286064"></a>

## onnx::MapProto::key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1313 · function

```
int32_t onnx::MapProto::key_type() const
```

Возвращает результат _internal_key_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1313–1316

```
1315 Возвращает _internal_key_type()
```

<a id="sym-286065"></a>

## onnx::MapProto::_internal_set_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1317 · function

```
void onnx::MapProto::_internal_set_key_type(int32_t value)
```

AST · строки 1317–1320

```
1318 Обновляет _has_bits_[0] операцией |= с 0x00000004u
1319 Записывает в key_type_ значение value
```

<a id="sym-286066"></a>

## onnx::MapProto::set_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1321 · function

```
void onnx::MapProto::set_key_type(int32_t value)
```

Передаёт управление _internal_set_key_type с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1321–1324

```
1322 Вызывает _internal_set_key_type(value)
```

<a id="sym-286067"></a>

## onnx::MapProto::_internal_keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1327 · function

```
int onnx::MapProto::_internal_keys_size() const
```

Возвращает результат keys_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1329

```
1328 Возвращает keys_.size()
```

<a id="sym-286068"></a>

## onnx::MapProto::keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1330 · function

```
int onnx::MapProto::keys_size() const
```

Возвращает результат _internal_keys_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1330–1332

```
1331 Возвращает _internal_keys_size()
```

<a id="sym-286069"></a>

## onnx::MapProto::clear_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1333 · function

```
void onnx::MapProto::clear_keys()
```

Передаёт управление keys_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1333–1335

```
1334 Вызывает keys_.Clear()
```

<a id="sym-286070"></a>

## onnx::MapProto::_internal_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1336 · function

```
int64_t onnx::MapProto::_internal_keys(int index) const
```

Возвращает результат keys_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1336–1338

```
1337 Возвращает keys_.Get(index)
```

<a id="sym-286071"></a>

## onnx::MapProto::keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1339 · function

```
int64_t onnx::MapProto::keys(int index) const
```

Возвращает результат _internal_keys с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1339–1342

```
1341 Возвращает _internal_keys(index)
```

<a id="sym-286072"></a>

## onnx::MapProto::set_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1343 · function

```
void onnx::MapProto::set_keys(int index,int64_t value)
```

Передаёт управление keys_.Set с аргументами index, value. Сам вызов записан как отдельная инструкция.

AST · строки 1343–1346

```
1344 Вызывает keys_.Set(index, value)
```

<a id="sym-286073"></a>

## onnx::MapProto::_internal_add_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1347 · function

```
void onnx::MapProto::_internal_add_keys(int64_t value)
```

Передаёт управление keys_.Add с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1347–1349

```
1348 Вызывает keys_.Add(value)
```

<a id="sym-286074"></a>

## onnx::MapProto::add_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1350 · function

```
void onnx::MapProto::add_keys(int64_t value)
```

Передаёт управление _internal_add_keys с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1350–1353

```
1351 Вызывает _internal_add_keys(value)
```

<a id="sym-286075"></a>

## onnx::MapProto::_internal_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1355 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> & onnx::MapProto::_internal_keys() const
```

AST · строки 1355–1357

```
1356 Возвращает keys_
```

<a id="sym-286076"></a>

## onnx::MapProto::keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1359 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> & onnx::MapProto::keys() const
```

Возвращает результат _internal_keys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1359–1362

```
1361 Возвращает _internal_keys()
```

<a id="sym-286077"></a>

## onnx::MapProto::_internal_mutable_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1364 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> * onnx::MapProto::_internal_mutable_keys()
```

Применяет унарный оператор & к keys_ и возвращает результат.

AST · строки 1364–1366

```
1365 Возвращает &keys_
```

<a id="sym-286078"></a>

## onnx::MapProto::mutable_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1368 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> * onnx::MapProto::mutable_keys()
```

Возвращает результат _internal_mutable_keys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1371

```
1370 Возвращает _internal_mutable_keys()
```

<a id="sym-286079"></a>

## onnx::MapProto::_internal_string_keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1374 · function

```
int onnx::MapProto::_internal_string_keys_size() const
```

Возвращает результат string_keys_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1374–1376

```
1375 Возвращает string_keys_.size()
```

<a id="sym-286080"></a>

## onnx::MapProto::string_keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1377 · function

```
int onnx::MapProto::string_keys_size() const
```

Возвращает результат _internal_string_keys_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1377–1379

```
1378 Возвращает _internal_string_keys_size()
```

<a id="sym-286081"></a>

## onnx::MapProto::clear_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1380 · function

```
void onnx::MapProto::clear_string_keys()
```

Передаёт управление string_keys_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1380–1382

```
1381 Вызывает string_keys_.Clear()
```

<a id="sym-286082"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1383 · function

```
std::string * onnx::MapProto::add_string_keys()
```

AST · строки 1383–1387

```
1384 Объявляет — std::string* _s = _internal_add_string_keys();
1386 Возвращает _s
```

<a id="sym-286083"></a>

## onnx::MapProto::_internal_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1388 · function

```
const std::string & onnx::MapProto::_internal_string_keys(int index) const
```

Возвращает результат string_keys_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1388–1390

```
1389 Возвращает string_keys_.Get(index)
```

<a id="sym-286084"></a>

## onnx::MapProto::string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1391 · function

```
const std::string & onnx::MapProto::string_keys(int index) const
```

Возвращает результат _internal_string_keys с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1391–1394

```
1393 Возвращает _internal_string_keys(index)
```

<a id="sym-286085"></a>

## onnx::MapProto::mutable_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1395 · function

```
std::string * onnx::MapProto::mutable_string_keys(int index)
```

Возвращает результат string_keys_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1395–1398

```
1397 Возвращает string_keys_.Mutable(index)
```

<a id="sym-286086"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1399 · function

```
void onnx::MapProto::set_string_keys(int index,const std::string & value)
```

AST · строки 1399–1402

```
1400 Вызывает string_keys_.Mutable(index)->assign(value)
```

<a id="sym-286087"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1403 · function

```
void onnx::MapProto::set_string_keys(int index,std::string && value)
```

AST · строки 1403–1406

```
1404 Вызывает string_keys_.Mutable(index)->assign(std::move(value))
```

<a id="sym-286088"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1407 · function

```
void onnx::MapProto::set_string_keys(int index,const char * value)
```

AST · строки 1407–1411

```
1408 Вызывает GOOGLE_DCHECK(value != nullptr)
1409 Вызывает string_keys_.Mutable(index)->assign(value)
```

<a id="sym-286089"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1412 · function

```
void onnx::MapProto::set_string_keys(int index,const void * value,size_t size)
```

AST · строки 1412–1416

```
1413 Вызывает string_keys_.Mutable(index)->assign( reinterpret_cast<const char*>(value), size)
```

<a id="sym-286090"></a>

## onnx::MapProto::_internal_add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1417 · function

```
std::string * onnx::MapProto::_internal_add_string_keys()
```

Возвращает результат string_keys_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1417–1419

```
1418 Возвращает string_keys_.Add()
```

<a id="sym-286091"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1420 · function

```
void onnx::MapProto::add_string_keys(const std::string & value)
```

AST · строки 1420–1423

```
1421 Вызывает string_keys_.Add()->assign(value)
```

<a id="sym-286092"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1424 · function

```
void onnx::MapProto::add_string_keys(std::string && value)
```

AST · строки 1424–1427

```
1425 Вызывает string_keys_.Add(std::move(value))
```

<a id="sym-286093"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1428 · function

```
void onnx::MapProto::add_string_keys(const char * value)
```

AST · строки 1428–1432

```
1429 Вызывает GOOGLE_DCHECK(value != nullptr)
1430 Вызывает string_keys_.Add()->assign(value)
```

<a id="sym-286094"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1433 · function

```
void onnx::MapProto::add_string_keys(const void * value,size_t size)
```

AST · строки 1433–1436

```
1434 Вызывает string_keys_.Add()->assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-286095"></a>

## onnx::MapProto::string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1438 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::MapProto::string_keys() const
```

AST · строки 1438–1441

```
1440 Возвращает string_keys_
```

<a id="sym-286096"></a>

## onnx::MapProto::mutable_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1443 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::MapProto::mutable_string_keys()
```

Применяет унарный оператор & к string_keys_ и возвращает результат.

AST · строки 1443–1446

```
1445 Возвращает &string_keys_
```

<a id="sym-286097"></a>

## onnx::MapProto::_internal_has_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1449 · function

```
bool onnx::MapProto::_internal_has_values() const
```

AST · строки 1449–1453

```
1450 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
1451 Вызывает PROTOBUF_ASSUME(!value || values_ != nullptr)
1452 Возвращает value
```

<a id="sym-286098"></a>

## onnx::MapProto::has_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1454 · function

```
bool onnx::MapProto::has_values() const
```

Возвращает результат _internal_has_values без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1454–1456

```
1455 Возвращает _internal_has_values()
```

<a id="sym-286099"></a>

## onnx::MapProto::clear_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1457 · function

```
void onnx::MapProto::clear_values()
```

AST · строки 1457–1460

```
1458 Если (values_ != nullptr)
1458   Вызывает values_->Clear()
1459 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-286100"></a>

## onnx::MapProto::_internal_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1461 · function

```
const::onnx::SequenceProto & onnx::MapProto::_internal_values() const
```

Границы Ctags · строки 1461–1465

```
1462 Объявляет — const ::onnx::SequenceProto* p = values_;
1463 Возвращает p != nullptr ? *p : reinterpret_cast<const ::onnx::SequenceProto&>( ::onnx::_SequenceProto_default_instance_)
```

<a id="sym-286101"></a>

## onnx::MapProto::values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1466 · function

```
const::onnx::SequenceProto & onnx::MapProto::values() const
```

Возвращает результат _internal_values без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1466–1469

```
1468 Возвращает _internal_values()
```

<a id="sym-286102"></a>

## onnx::MapProto::unsafe_arena_set_allocated_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1470 · function

```
void onnx::MapProto::unsafe_arena_set_allocated_values(::onnx::SequenceProto * values)
```

AST · строки 1470–1482

```
1472 Если (GetArenaForAllocation() == nullptr)
1473   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(values_)
1475 Записывает в values_ значение values
1476 Если (values)
1477   Обновляет _has_bits_[0] операцией |= с 0x00000002u
1478 Иначе
1479   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-286103"></a>

## onnx::MapProto::release_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1483 · function

```
::onnx::SequenceProto * onnx::MapProto::release_values()
```

AST · строки 1483–1497

```
1484 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
1485 Объявляет — ::onnx::SequenceProto* temp = values_;
1486 Записывает в values_ значение nullptr
1487 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
1488   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
1489   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1490   Если (GetArenaForAllocation() == nullptr)
1490     Операция — delete old
1491   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
1492     Если (GetArenaForAllocation() != nullptr)
1493       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1496 Возвращает temp
```

<a id="sym-286104"></a>

## onnx::MapProto::unsafe_arena_release_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1498 · function

```
::onnx::SequenceProto * onnx::MapProto::unsafe_arena_release_values()
```

AST · строки 1498–1504

```
1500 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
1501 Объявляет — ::onnx::SequenceProto* temp = values_;
1502 Записывает в values_ значение nullptr
1503 Возвращает temp
```

<a id="sym-286105"></a>

## onnx::MapProto::_internal_mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1505 · function

```
::onnx::SequenceProto * onnx::MapProto::_internal_mutable_values()
```

AST · строки 1505–1512

```
1506 Обновляет _has_bits_[0] операцией |= с 0x00000002u
1507 Если (values_ == nullptr)
1508   Объявляет — auto* p = CreateMaybeMessage<::onnx::SequenceProto>(GetArenaForAllocation());
1509   Записывает в values_ значение p
1511 Возвращает values_
```

<a id="sym-286106"></a>

## onnx::MapProto::mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1513 · function

```
::onnx::SequenceProto * onnx::MapProto::mutable_values()
```

AST · строки 1513–1517

```
1514 Объявляет — ::onnx::SequenceProto* _msg = _internal_mutable_values();
1516 Возвращает _msg
```

<a id="sym-286107"></a>

## onnx::MapProto::set_allocated_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1518 · function

```
void onnx::MapProto::set_allocated_values(::onnx::SequenceProto * values)
```

AST · строки 1518–1536

```
1519 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
1520 Если (message_arena == nullptr)
1521   Операция — delete values_
1523 Если (values)
1524   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena(values);
1526   Если (message_arena != submessage_arena)
1527     Записывает в values значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, values, submessage_arena)
1530   Обновляет _has_bits_[0] операцией |= с 0x00000002u
1531 Иначе
1532   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
1534 Записывает в values_ значение values
```

<a id="sym-286108"></a>

## onnx::OptionalProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1543 · function

```
bool onnx::OptionalProto::_internal_has_name() const
```

AST · строки 1543–1546

```
1544 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
1545 Возвращает value
```

<a id="sym-286109"></a>

## onnx::OptionalProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1547 · function

```
bool onnx::OptionalProto::has_name() const
```

Возвращает результат _internal_has_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1547–1549

```
1548 Возвращает _internal_has_name()
```

<a id="sym-286110"></a>

## onnx::OptionalProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1550 · function

```
void onnx::OptionalProto::clear_name()
```

AST · строки 1550–1553

```
1551 Вызывает name_.ClearToEmpty()
1552 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-286111"></a>

## onnx::OptionalProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1554 · function

```
const std::string & onnx::OptionalProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1554–1557

```
1556 Возвращает _internal_name()
```

<a id="sym-286112"></a>

## onnx::OptionalProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1560 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OptionalProto::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 1560–1564

```
1561 Обновляет _has_bits_[0] операцией |= с 0x00000001u
1562 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-286113"></a>

## onnx::OptionalProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1565 · function

```
std::string * onnx::OptionalProto::mutable_name()
```

AST · строки 1565–1569

```
1566 Объявляет — std::string* _s = _internal_mutable_name();
1568 Возвращает _s
```

<a id="sym-286114"></a>

## onnx::OptionalProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1570 · function

```
const std::string & onnx::OptionalProto::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1570–1572

```
1571 Возвращает name_.Get()
```

<a id="sym-286115"></a>

## onnx::OptionalProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1573 · function

```
void onnx::OptionalProto::_internal_set_name(const std::string & value)
```

AST · строки 1573–1576

```
1574 Обновляет _has_bits_[0] операцией |= с 0x00000001u
1575 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-286116"></a>

## onnx::OptionalProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1577 · function

```
std::string * onnx::OptionalProto::_internal_mutable_name()
```

AST · строки 1577–1580

```
1578 Обновляет _has_bits_[0] операцией |= с 0x00000001u
1579 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-286117"></a>

## onnx::OptionalProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1581 · function

```
std::string * onnx::OptionalProto::release_name()
```

AST · строки 1581–1594

```
1583 Если (!_internal_has_name())
1584   Возвращает nullptr
1586 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
1587 Объявляет — auto* p = name_.Release();
1588 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1589   Если (name_.IsDefault())
1590     Вызывает name_.Set("", GetArenaForAllocation())
1593 Возвращает p
```

<a id="sym-286118"></a>

## onnx::OptionalProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1595 · function

```
void onnx::OptionalProto::set_allocated_name(std::string * name)
```

AST · строки 1595–1608

```
1596 Если (name != nullptr)
1597   Обновляет _has_bits_[0] операцией |= с 0x00000001u
1598 Иначе
1599   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
1601 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
1602 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1603   Если (name_.IsDefault())
1604     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-286119"></a>

## onnx::OptionalProto::_internal_has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1611 · function

```
bool onnx::OptionalProto::_internal_has_elem_type() const
```

AST · строки 1611–1614

```
1612 Объявляет — bool value = (_has_bits_[0] & 0x00000040u) != 0;
1613 Возвращает value
```

<a id="sym-286120"></a>

## onnx::OptionalProto::has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1615 · function

```
bool onnx::OptionalProto::has_elem_type() const
```

Возвращает результат _internal_has_elem_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1615–1617

```
1616 Возвращает _internal_has_elem_type()
```

<a id="sym-286121"></a>

## onnx::OptionalProto::clear_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1618 · function

```
void onnx::OptionalProto::clear_elem_type()
```

AST · строки 1618–1621

```
1619 Записывает в elem_type_ значение 0
1620 Обновляет _has_bits_[0] операцией &= с ~0x00000040u
```

<a id="sym-286122"></a>

## onnx::OptionalProto::_internal_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1622 · function

```
int32_t onnx::OptionalProto::_internal_elem_type() const
```

AST · строки 1622–1624

```
1623 Возвращает elem_type_
```

<a id="sym-286123"></a>

## onnx::OptionalProto::elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1625 · function

```
int32_t onnx::OptionalProto::elem_type() const
```

Возвращает результат _internal_elem_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1625–1628

```
1627 Возвращает _internal_elem_type()
```

<a id="sym-286124"></a>

## onnx::OptionalProto::_internal_set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1629 · function

```
void onnx::OptionalProto::_internal_set_elem_type(int32_t value)
```

AST · строки 1629–1632

```
1630 Обновляет _has_bits_[0] операцией |= с 0x00000040u
1631 Записывает в elem_type_ значение value
```

<a id="sym-286125"></a>

## onnx::OptionalProto::set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1633 · function

```
void onnx::OptionalProto::set_elem_type(int32_t value)
```

Передаёт управление _internal_set_elem_type с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1633–1636

```
1634 Вызывает _internal_set_elem_type(value)
```

<a id="sym-286126"></a>

## onnx::OptionalProto::_internal_has_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1639 · function

```
bool onnx::OptionalProto::_internal_has_tensor_value() const
```

AST · строки 1639–1643

```
1640 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
1641 Вызывает PROTOBUF_ASSUME(!value || tensor_value_ != nullptr)
1642 Возвращает value
```

<a id="sym-286127"></a>

## onnx::OptionalProto::has_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1644 · function

```
bool onnx::OptionalProto::has_tensor_value() const
```

Возвращает результат _internal_has_tensor_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1644–1646

```
1645 Возвращает _internal_has_tensor_value()
```

<a id="sym-286128"></a>

## onnx::OptionalProto::_internal_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1647 · function

```
const::onnx::TensorProto & onnx::OptionalProto::_internal_tensor_value() const
```

Границы Ctags · строки 1647–1651

```
1648 Объявляет — const ::onnx::TensorProto* p = tensor_value_;
1649 Возвращает p != nullptr ? *p : reinterpret_cast<const ::onnx::TensorProto&>( ::onnx::_TensorProto_default_instance_)
```

<a id="sym-286129"></a>

## onnx::OptionalProto::tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1652 · function

```
const::onnx::TensorProto & onnx::OptionalProto::tensor_value() const
```

Возвращает результат _internal_tensor_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1652–1655

```
1654 Возвращает _internal_tensor_value()
```

<a id="sym-286130"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1656 · function

```
void onnx::OptionalProto::unsafe_arena_set_allocated_tensor_value(::onnx::TensorProto * tensor_value)
```

AST · строки 1656–1668

```
1658 Если (GetArenaForAllocation() == nullptr)
1659   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(tensor_value_)
1661 Записывает в tensor_value_ значение tensor_value
1662 Если (tensor_value)
1663   Обновляет _has_bits_[0] операцией |= с 0x00000002u
1664 Иначе
1665   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-286131"></a>

## onnx::OptionalProto::release_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1669 · function

```
::onnx::TensorProto * onnx::OptionalProto::release_tensor_value()
```

AST · строки 1669–1683

```
1670 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
1671 Объявляет — ::onnx::TensorProto* temp = tensor_value_;
1672 Записывает в tensor_value_ значение nullptr
1673 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
1674   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
1675   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1676   Если (GetArenaForAllocation() == nullptr)
1676     Операция — delete old
1677   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
1678     Если (GetArenaForAllocation() != nullptr)
1679       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1682 Возвращает temp
```

<a id="sym-286132"></a>

## onnx::OptionalProto::unsafe_arena_release_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1684 · function

```
::onnx::TensorProto * onnx::OptionalProto::unsafe_arena_release_tensor_value()
```

AST · строки 1684–1690

```
1686 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
1687 Объявляет — ::onnx::TensorProto* temp = tensor_value_;
1688 Записывает в tensor_value_ значение nullptr
1689 Возвращает temp
```

<a id="sym-286133"></a>

## onnx::OptionalProto::_internal_mutable_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1691 · function

```
::onnx::TensorProto * onnx::OptionalProto::_internal_mutable_tensor_value()
```

AST · строки 1691–1698

```
1692 Обновляет _has_bits_[0] операцией |= с 0x00000002u
1693 Если (tensor_value_ == nullptr)
1694   Объявляет — auto* p = CreateMaybeMessage<::onnx::TensorProto>(GetArenaForAllocation());
1695   Записывает в tensor_value_ значение p
1697 Возвращает tensor_value_
```

<a id="sym-286134"></a>

## onnx::OptionalProto::mutable_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1699 · function

```
::onnx::TensorProto * onnx::OptionalProto::mutable_tensor_value()
```

AST · строки 1699–1703

```
1700 Объявляет — ::onnx::TensorProto* _msg = _internal_mutable_tensor_value();
1702 Возвращает _msg
```

<a id="sym-286135"></a>

## onnx::OptionalProto::set_allocated_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1704 · function

```
void onnx::OptionalProto::set_allocated_tensor_value(::onnx::TensorProto * tensor_value)
```

AST · строки 1704–1723

```
1705 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
1706 Если (message_arena == nullptr)
1707   Операция — delete reinterpret_cast< ::PROTOBUF_NAMESPACE_ID::MessageLite*>(tensor_value_)
1709 Если (tensor_value)
1710   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena( reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(tensor_value));
1713   Если (message_arena != submessage_arena)
1714     Записывает в tensor_value значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, tensor_value, submessage_arena)
1717   Обновляет _has_bits_[0] операцией |= с 0x00000002u
1718 Иначе
1719   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
1721 Записывает в tensor_value_ значение tensor_value
```

<a id="sym-286136"></a>

## onnx::OptionalProto::_internal_has_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1726 · function

```
bool onnx::OptionalProto::_internal_has_sparse_tensor_value() const
```

AST · строки 1726–1730

```
1727 Объявляет — bool value = (_has_bits_[0] & 0x00000004u) != 0;
1728 Вызывает PROTOBUF_ASSUME(!value || sparse_tensor_value_ != nullptr)
1729 Возвращает value
```

<a id="sym-286137"></a>

## onnx::OptionalProto::has_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1731 · function

```
bool onnx::OptionalProto::has_sparse_tensor_value() const
```

Возвращает результат _internal_has_sparse_tensor_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1731–1733

```
1732 Возвращает _internal_has_sparse_tensor_value()
```

<a id="sym-286138"></a>

## onnx::OptionalProto::_internal_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1734 · function

```
const::onnx::SparseTensorProto & onnx::OptionalProto::_internal_sparse_tensor_value() const
```

Границы Ctags · строки 1734–1738

```
1735 Объявляет — const ::onnx::SparseTensorProto* p = sparse_tensor_value_;
1736 Возвращает p != nullptr ? *p : reinterpret_cast<const ::onnx::SparseTensorProto&>( ::onnx::_SparseTensorProto_default_instance_)
```

<a id="sym-286139"></a>

## onnx::OptionalProto::sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1739 · function

```
const::onnx::SparseTensorProto & onnx::OptionalProto::sparse_tensor_value() const
```

Возвращает результат _internal_sparse_tensor_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1739–1742

```
1741 Возвращает _internal_sparse_tensor_value()
```

<a id="sym-286140"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1743 · function

```
void onnx::OptionalProto::unsafe_arena_set_allocated_sparse_tensor_value(::onnx::SparseTensorProto * sparse_tensor_value)
```

AST · строки 1743–1755

```
1745 Если (GetArenaForAllocation() == nullptr)
1746   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(sparse_tensor_value_)
1748 Записывает в sparse_tensor_value_ значение sparse_tensor_value
1749 Если (sparse_tensor_value)
1750   Обновляет _has_bits_[0] операцией |= с 0x00000004u
1751 Иначе
1752   Обновляет _has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-286141"></a>

## onnx::OptionalProto::release_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1756 · function

```
::onnx::SparseTensorProto * onnx::OptionalProto::release_sparse_tensor_value()
```

AST · строки 1756–1770

```
1757 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
1758 Объявляет — ::onnx::SparseTensorProto* temp = sparse_tensor_value_;
1759 Записывает в sparse_tensor_value_ значение nullptr
1760 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
1761   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
1762   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1763   Если (GetArenaForAllocation() == nullptr)
1763     Операция — delete old
1764   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
1765     Если (GetArenaForAllocation() != nullptr)
1766       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1769 Возвращает temp
```

<a id="sym-286142"></a>

## onnx::OptionalProto::unsafe_arena_release_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1771 · function

```
::onnx::SparseTensorProto * onnx::OptionalProto::unsafe_arena_release_sparse_tensor_value()
```

AST · строки 1771–1777

```
1773 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
1774 Объявляет — ::onnx::SparseTensorProto* temp = sparse_tensor_value_;
1775 Записывает в sparse_tensor_value_ значение nullptr
1776 Возвращает temp
```

<a id="sym-286143"></a>

## onnx::OptionalProto::_internal_mutable_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1778 · function

```
::onnx::SparseTensorProto * onnx::OptionalProto::_internal_mutable_sparse_tensor_value()
```

AST · строки 1778–1785

```
1779 Обновляет _has_bits_[0] операцией |= с 0x00000004u
1780 Если (sparse_tensor_value_ == nullptr)
1781   Объявляет — auto* p = CreateMaybeMessage<::onnx::SparseTensorProto>(GetArenaForAllocation());
1782   Записывает в sparse_tensor_value_ значение p
1784 Возвращает sparse_tensor_value_
```

<a id="sym-286144"></a>

## onnx::OptionalProto::mutable_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1786 · function

```
::onnx::SparseTensorProto * onnx::OptionalProto::mutable_sparse_tensor_value()
```

AST · строки 1786–1790

```
1787 Объявляет — ::onnx::SparseTensorProto* _msg = _internal_mutable_sparse_tensor_value();
1789 Возвращает _msg
```

<a id="sym-286145"></a>

## onnx::OptionalProto::set_allocated_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1791 · function

```
void onnx::OptionalProto::set_allocated_sparse_tensor_value(::onnx::SparseTensorProto * sparse_tensor_value)
```

AST · строки 1791–1810

```
1792 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
1793 Если (message_arena == nullptr)
1794   Операция — delete reinterpret_cast< ::PROTOBUF_NAMESPACE_ID::MessageLite*>(sparse_tensor_value_)
1796 Если (sparse_tensor_value)
1797   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena( reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(sparse_tensor_value));
1800   Если (message_arena != submessage_arena)
1801     Записывает в sparse_tensor_value значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, sparse_tensor_value, submessage_arena)
1804   Обновляет _has_bits_[0] операцией |= с 0x00000004u
1805 Иначе
1806   Обновляет _has_bits_[0] операцией &= с ~0x00000004u
1808 Записывает в sparse_tensor_value_ значение sparse_tensor_value
```

<a id="sym-286146"></a>

## onnx::OptionalProto::_internal_has_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1813 · function

```
bool onnx::OptionalProto::_internal_has_sequence_value() const
```

AST · строки 1813–1817

```
1814 Объявляет — bool value = (_has_bits_[0] & 0x00000008u) != 0;
1815 Вызывает PROTOBUF_ASSUME(!value || sequence_value_ != nullptr)
1816 Возвращает value
```

<a id="sym-286147"></a>

## onnx::OptionalProto::has_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1818 · function

```
bool onnx::OptionalProto::has_sequence_value() const
```

Возвращает результат _internal_has_sequence_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1818–1820

```
1819 Возвращает _internal_has_sequence_value()
```

<a id="sym-286148"></a>

## onnx::OptionalProto::clear_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1821 · function

```
void onnx::OptionalProto::clear_sequence_value()
```

AST · строки 1821–1824

```
1822 Если (sequence_value_ != nullptr)
1822   Вызывает sequence_value_->Clear()
1823 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-286149"></a>

## onnx::OptionalProto::_internal_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1825 · function

```
const::onnx::SequenceProto & onnx::OptionalProto::_internal_sequence_value() const
```

Границы Ctags · строки 1825–1829

```
1826 Объявляет — const ::onnx::SequenceProto* p = sequence_value_;
1827 Возвращает p != nullptr ? *p : reinterpret_cast<const ::onnx::SequenceProto&>( ::onnx::_SequenceProto_default_instance_)
```

<a id="sym-286150"></a>

## onnx::OptionalProto::sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1830 · function

```
const::onnx::SequenceProto & onnx::OptionalProto::sequence_value() const
```

Возвращает результат _internal_sequence_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1830–1833

```
1832 Возвращает _internal_sequence_value()
```

<a id="sym-286151"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1834 · function

```
void onnx::OptionalProto::unsafe_arena_set_allocated_sequence_value(::onnx::SequenceProto * sequence_value)
```

AST · строки 1834–1846

```
1836 Если (GetArenaForAllocation() == nullptr)
1837   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(sequence_value_)
1839 Записывает в sequence_value_ значение sequence_value
1840 Если (sequence_value)
1841   Обновляет _has_bits_[0] операцией |= с 0x00000008u
1842 Иначе
1843   Обновляет _has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-286152"></a>

## onnx::OptionalProto::release_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1847 · function

```
::onnx::SequenceProto * onnx::OptionalProto::release_sequence_value()
```

AST · строки 1847–1861

```
1848 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
1849 Объявляет — ::onnx::SequenceProto* temp = sequence_value_;
1850 Записывает в sequence_value_ значение nullptr
1851 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
1852   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
1853   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1854   Если (GetArenaForAllocation() == nullptr)
1854     Операция — delete old
1855   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
1856     Если (GetArenaForAllocation() != nullptr)
1857       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1860 Возвращает temp
```

<a id="sym-286153"></a>

## onnx::OptionalProto::unsafe_arena_release_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1862 · function

```
::onnx::SequenceProto * onnx::OptionalProto::unsafe_arena_release_sequence_value()
```

AST · строки 1862–1868

```
1864 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
1865 Объявляет — ::onnx::SequenceProto* temp = sequence_value_;
1866 Записывает в sequence_value_ значение nullptr
1867 Возвращает temp
```

<a id="sym-286154"></a>

## onnx::OptionalProto::_internal_mutable_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1869 · function

```
::onnx::SequenceProto * onnx::OptionalProto::_internal_mutable_sequence_value()
```

AST · строки 1869–1876

```
1870 Обновляет _has_bits_[0] операцией |= с 0x00000008u
1871 Если (sequence_value_ == nullptr)
1872   Объявляет — auto* p = CreateMaybeMessage<::onnx::SequenceProto>(GetArenaForAllocation());
1873   Записывает в sequence_value_ значение p
1875 Возвращает sequence_value_
```

<a id="sym-286155"></a>

## onnx::OptionalProto::mutable_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1877 · function

```
::onnx::SequenceProto * onnx::OptionalProto::mutable_sequence_value()
```

AST · строки 1877–1881

```
1878 Объявляет — ::onnx::SequenceProto* _msg = _internal_mutable_sequence_value();
1880 Возвращает _msg
```

<a id="sym-286156"></a>

## onnx::OptionalProto::set_allocated_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1882 · function

```
void onnx::OptionalProto::set_allocated_sequence_value(::onnx::SequenceProto * sequence_value)
```

AST · строки 1882–1900

```
1883 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
1884 Если (message_arena == nullptr)
1885   Операция — delete sequence_value_
1887 Если (sequence_value)
1888   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena(sequence_value);
1890   Если (message_arena != submessage_arena)
1891     Записывает в sequence_value значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, sequence_value, submessage_arena)
1894   Обновляет _has_bits_[0] операцией |= с 0x00000008u
1895 Иначе
1896   Обновляет _has_bits_[0] операцией &= с ~0x00000008u
1898 Записывает в sequence_value_ значение sequence_value
```

<a id="sym-286157"></a>

## onnx::OptionalProto::_internal_has_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1903 · function

```
bool onnx::OptionalProto::_internal_has_map_value() const
```

AST · строки 1903–1907

```
1904 Объявляет — bool value = (_has_bits_[0] & 0x00000010u) != 0;
1905 Вызывает PROTOBUF_ASSUME(!value || map_value_ != nullptr)
1906 Возвращает value
```

<a id="sym-286158"></a>

## onnx::OptionalProto::has_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1908 · function

```
bool onnx::OptionalProto::has_map_value() const
```

Возвращает результат _internal_has_map_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1908–1910

```
1909 Возвращает _internal_has_map_value()
```

<a id="sym-286159"></a>

## onnx::OptionalProto::clear_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1911 · function

```
void onnx::OptionalProto::clear_map_value()
```

AST · строки 1911–1914

```
1912 Если (map_value_ != nullptr)
1912   Вызывает map_value_->Clear()
1913 Обновляет _has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-286160"></a>

## onnx::OptionalProto::_internal_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1915 · function

```
const::onnx::MapProto & onnx::OptionalProto::_internal_map_value() const
```

Границы Ctags · строки 1915–1919

```
1916 Объявляет — const ::onnx::MapProto* p = map_value_;
1917 Возвращает p != nullptr ? *p : reinterpret_cast<const ::onnx::MapProto&>( ::onnx::_MapProto_default_instance_)
```

<a id="sym-286161"></a>

## onnx::OptionalProto::map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1920 · function

```
const::onnx::MapProto & onnx::OptionalProto::map_value() const
```

Возвращает результат _internal_map_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1920–1923

```
1922 Возвращает _internal_map_value()
```

<a id="sym-286162"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1924 · function

```
void onnx::OptionalProto::unsafe_arena_set_allocated_map_value(::onnx::MapProto * map_value)
```

AST · строки 1924–1936

```
1926 Если (GetArenaForAllocation() == nullptr)
1927   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(map_value_)
1929 Записывает в map_value_ значение map_value
1930 Если (map_value)
1931   Обновляет _has_bits_[0] операцией |= с 0x00000010u
1932 Иначе
1933   Обновляет _has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-286163"></a>

## onnx::OptionalProto::release_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1937 · function

```
::onnx::MapProto * onnx::OptionalProto::release_map_value()
```

AST · строки 1937–1951

```
1938 Обновляет _has_bits_[0] операцией &= с ~0x00000010u
1939 Объявляет — ::onnx::MapProto* temp = map_value_;
1940 Записывает в map_value_ значение nullptr
1941 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
1942   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
1943   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1944   Если (GetArenaForAllocation() == nullptr)
1944     Операция — delete old
1945   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
1946     Если (GetArenaForAllocation() != nullptr)
1947       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1950 Возвращает temp
```

<a id="sym-286164"></a>

## onnx::OptionalProto::unsafe_arena_release_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1952 · function

```
::onnx::MapProto * onnx::OptionalProto::unsafe_arena_release_map_value()
```

AST · строки 1952–1958

```
1954 Обновляет _has_bits_[0] операцией &= с ~0x00000010u
1955 Объявляет — ::onnx::MapProto* temp = map_value_;
1956 Записывает в map_value_ значение nullptr
1957 Возвращает temp
```

<a id="sym-286165"></a>

## onnx::OptionalProto::_internal_mutable_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1959 · function

```
::onnx::MapProto * onnx::OptionalProto::_internal_mutable_map_value()
```

AST · строки 1959–1966

```
1960 Обновляет _has_bits_[0] операцией |= с 0x00000010u
1961 Если (map_value_ == nullptr)
1962   Объявляет — auto* p = CreateMaybeMessage<::onnx::MapProto>(GetArenaForAllocation());
1963   Записывает в map_value_ значение p
1965 Возвращает map_value_
```

<a id="sym-286166"></a>

## onnx::OptionalProto::mutable_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1967 · function

```
::onnx::MapProto * onnx::OptionalProto::mutable_map_value()
```

AST · строки 1967–1971

```
1968 Объявляет — ::onnx::MapProto* _msg = _internal_mutable_map_value();
1970 Возвращает _msg
```

<a id="sym-286167"></a>

## onnx::OptionalProto::set_allocated_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1972 · function

```
void onnx::OptionalProto::set_allocated_map_value(::onnx::MapProto * map_value)
```

AST · строки 1972–1990

```
1973 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
1974 Если (message_arena == nullptr)
1975   Операция — delete map_value_
1977 Если (map_value)
1978   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena(map_value);
1980   Если (message_arena != submessage_arena)
1981     Записывает в map_value значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, map_value, submessage_arena)
1984   Обновляет _has_bits_[0] операцией |= с 0x00000010u
1985 Иначе
1986   Обновляет _has_bits_[0] операцией &= с ~0x00000010u
1988 Записывает в map_value_ значение map_value
```

<a id="sym-286168"></a>

## onnx::OptionalProto::_internal_has_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1993 · function

```
bool onnx::OptionalProto::_internal_has_optional_value() const
```

AST · строки 1993–1997

```
1994 Объявляет — bool value = (_has_bits_[0] & 0x00000020u) != 0;
1995 Вызывает PROTOBUF_ASSUME(!value || optional_value_ != nullptr)
1996 Возвращает value
```

<a id="sym-286169"></a>

## onnx::OptionalProto::has_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1998 · function

```
bool onnx::OptionalProto::has_optional_value() const
```

Возвращает результат _internal_has_optional_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1998–2000

```
1999 Возвращает _internal_has_optional_value()
```

<a id="sym-286170"></a>

## onnx::OptionalProto::clear_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2001 · function

```
void onnx::OptionalProto::clear_optional_value()
```

AST · строки 2001–2004

```
2002 Если (optional_value_ != nullptr)
2002   Вызывает optional_value_->Clear()
2003 Обновляет _has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-286171"></a>

## onnx::OptionalProto::_internal_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2005 · function

```
const::onnx::OptionalProto & onnx::OptionalProto::_internal_optional_value() const
```

Границы Ctags · строки 2005–2009

```
2006 Объявляет — const ::onnx::OptionalProto* p = optional_value_;
2007 Возвращает p != nullptr ? *p : reinterpret_cast<const ::onnx::OptionalProto&>( ::onnx::_OptionalProto_default_instance_)
```

<a id="sym-286172"></a>

## onnx::OptionalProto::optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2010 · function

```
const::onnx::OptionalProto & onnx::OptionalProto::optional_value() const
```

Возвращает результат _internal_optional_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2010–2013

```
2012 Возвращает _internal_optional_value()
```

<a id="sym-286173"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2014 · function

```
void onnx::OptionalProto::unsafe_arena_set_allocated_optional_value(::onnx::OptionalProto * optional_value)
```

AST · строки 2014–2026

```
2016 Если (GetArenaForAllocation() == nullptr)
2017   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(optional_value_)
2019 Записывает в optional_value_ значение optional_value
2020 Если (optional_value)
2021   Обновляет _has_bits_[0] операцией |= с 0x00000020u
2022 Иначе
2023   Обновляет _has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-286174"></a>

## onnx::OptionalProto::release_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2027 · function

```
::onnx::OptionalProto * onnx::OptionalProto::release_optional_value()
```

AST · строки 2027–2041

```
2028 Обновляет _has_bits_[0] операцией &= с ~0x00000020u
2029 Объявляет — ::onnx::OptionalProto* temp = optional_value_;
2030 Записывает в optional_value_ значение nullptr
2031 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
2032   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
2033   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
2034   Если (GetArenaForAllocation() == nullptr)
2034     Операция — delete old
2035   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
2036     Если (GetArenaForAllocation() != nullptr)
2037       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
2040 Возвращает temp
```

<a id="sym-286175"></a>

## onnx::OptionalProto::unsafe_arena_release_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2042 · function

```
::onnx::OptionalProto * onnx::OptionalProto::unsafe_arena_release_optional_value()
```

AST · строки 2042–2048

```
2044 Обновляет _has_bits_[0] операцией &= с ~0x00000020u
2045 Объявляет — ::onnx::OptionalProto* temp = optional_value_;
2046 Записывает в optional_value_ значение nullptr
2047 Возвращает temp
```

<a id="sym-286176"></a>

## onnx::OptionalProto::_internal_mutable_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2049 · function

```
::onnx::OptionalProto * onnx::OptionalProto::_internal_mutable_optional_value()
```

AST · строки 2049–2056

```
2050 Обновляет _has_bits_[0] операцией |= с 0x00000020u
2051 Если (optional_value_ == nullptr)
2052   Объявляет — auto* p = CreateMaybeMessage<::onnx::OptionalProto>(GetArenaForAllocation());
2053   Записывает в optional_value_ значение p
2055 Возвращает optional_value_
```

<a id="sym-286177"></a>

## onnx::OptionalProto::mutable_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2057 · function

```
::onnx::OptionalProto * onnx::OptionalProto::mutable_optional_value()
```

AST · строки 2057–2061

```
2058 Объявляет — ::onnx::OptionalProto* _msg = _internal_mutable_optional_value();
2060 Возвращает _msg
```

<a id="sym-286178"></a>

## onnx::OptionalProto::set_allocated_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 2062 · function

```
void onnx::OptionalProto::set_allocated_optional_value(::onnx::OptionalProto * optional_value)
```

AST · строки 2062–2080

```
2063 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
2064 Если (message_arena == nullptr)
2065   Операция — delete optional_value_
2067 Если (optional_value)
2068   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena(optional_value);
2070   Если (message_arena != submessage_arena)
2071     Записывает в optional_value значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, optional_value, submessage_arena)
2074   Обновляет _has_bits_[0] операцией |= с 0x00000020u
2075 Иначе
2076   Обновляет _has_bits_[0] операцией &= с ~0x00000020u
2078 Записывает в optional_value_ значение optional_value
```

<a id="sym-286179"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 114 · prototype

```
PROTOBUF_NAMESPACE_OPEN ONNX_API::onnx::AttributeProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286180"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 115 · prototype

```
ONNX_API::onnx::FunctionProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286181"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 116 · prototype

```
ONNX_API::onnx::GraphProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286182"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 117 · prototype

```
ONNX_API::onnx::ModelProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286183"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 118 · prototype

```
ONNX_API::onnx::NodeProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286184"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 119 · prototype

```
ONNX_API::onnx::OperatorSetIdProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286185"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 120 · prototype

```
ONNX_API::onnx::SparseTensorProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286186"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 121 · prototype

```
ONNX_API::onnx::StringStringEntryProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286187"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 122 · prototype

```
ONNX_API::onnx::TensorAnnotation * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286188"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 123 · prototype

```
ONNX_API::onnx::TensorProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286189"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 124 · prototype

```
ONNX_API::onnx::TensorProto_Segment * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286190"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 125 · prototype

```
ONNX_API::onnx::TensorShapeProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286191"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 126 · prototype

```
ONNX_API::onnx::TensorShapeProto_Dimension * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286192"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 127 · prototype

```
ONNX_API::onnx::TrainingInfoProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286193"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 128 · prototype

```
ONNX_API::onnx::TypeProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286194"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 129 · prototype

```
ONNX_API::onnx::TypeProto_Map * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286195"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 130 · prototype

```
ONNX_API::onnx::TypeProto_Opaque * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286196"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 131 · prototype

```
ONNX_API::onnx::TypeProto_Optional * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286197"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 132 · prototype

```
ONNX_API::onnx::TypeProto_Sequence * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286198"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 133 · prototype

```
ONNX_API::onnx::TypeProto_SparseTensor * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286199"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 134 · prototype

```
ONNX_API::onnx::TypeProto_Tensor * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286200"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 135 · prototype

```
ONNX_API::onnx::ValueInfoProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-286201"></a>

## onnx::AttributeProto_AttributeType_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 156 · prototype

```
ONNX_API bool onnx::AttributeProto_AttributeType_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286202"></a>

## onnx::AttributeProto_AttributeType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 161 · prototype

```
const std::string & onnx::AttributeProto_AttributeType_Name(AttributeProto_AttributeType value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286203"></a>

## onnx::AttributeProto_AttributeType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 163 · function

```
const std::string & onnx::AttributeProto_AttributeType_Name(T enum_t_value)
```

Границы Ctags · строки 163–168

```
164 Операция — static_assert(::std::is_same<T, AttributeProto_AttributeType>::value || ::std::is_integral<T>::value, "Incorrect type passed to function AttributeProto_AttributeType_Name.");
167 Возвращает AttributeProto_AttributeType_Name(static_cast<AttributeProto_AttributeType>(enum_t_value))
```

<a id="sym-286204"></a>

## onnx::AttributeProto_AttributeType_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 169 · prototype

```
bool onnx::AttributeProto_AttributeType_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,AttributeProto_AttributeType * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286205"></a>

## onnx::TensorProto_DataType_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 190 · prototype

```
ONNX_API bool onnx::TensorProto_DataType_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286206"></a>

## onnx::TensorProto_DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 195 · prototype

```
const std::string & onnx::TensorProto_DataType_Name(TensorProto_DataType value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286207"></a>

## onnx::TensorProto_DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 197 · function

```
const std::string & onnx::TensorProto_DataType_Name(T enum_t_value)
```

Границы Ctags · строки 197–202

```
198 Операция — static_assert(::std::is_same<T, TensorProto_DataType>::value || ::std::is_integral<T>::value, "Incorrect type passed to function TensorProto_DataType_Name.");
201 Возвращает TensorProto_DataType_Name(static_cast<TensorProto_DataType>(enum_t_value))
```

<a id="sym-286208"></a>

## onnx::TensorProto_DataType_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 203 · prototype

```
bool onnx::TensorProto_DataType_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,TensorProto_DataType * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286209"></a>

## onnx::TensorProto_DataLocation_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 209 · prototype

```
ONNX_API bool onnx::TensorProto_DataLocation_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286210"></a>

## onnx::TensorProto_DataLocation_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 214 · prototype

```
const std::string & onnx::TensorProto_DataLocation_Name(TensorProto_DataLocation value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286211"></a>

## onnx::TensorProto_DataLocation_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 216 · function

```
const std::string & onnx::TensorProto_DataLocation_Name(T enum_t_value)
```

Границы Ctags · строки 216–221

```
217 Операция — static_assert(::std::is_same<T, TensorProto_DataLocation>::value || ::std::is_integral<T>::value, "Incorrect type passed to function TensorProto_DataLocation_Name.");
220 Возвращает TensorProto_DataLocation_Name(static_cast<TensorProto_DataLocation>(enum_t_value))
```

<a id="sym-286212"></a>

## onnx::TensorProto_DataLocation_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 222 · prototype

```
bool onnx::TensorProto_DataLocation_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,TensorProto_DataLocation * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286213"></a>

## onnx::Version_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 235 · prototype

```
ONNX_API bool onnx::Version_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286214"></a>

## onnx::Version_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 240 · prototype

```
const std::string & onnx::Version_Name(Version value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286215"></a>

## onnx::Version_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 242 · function

```
const std::string & onnx::Version_Name(T enum_t_value)
```

Границы Ctags · строки 242–247

```
243 Операция — static_assert(::std::is_same<T, Version>::value || ::std::is_integral<T>::value, "Incorrect type passed to function Version_Name.");
246 Возвращает Version_Name(static_cast<Version>(enum_t_value))
```

<a id="sym-286216"></a>

## onnx::Version_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 248 · prototype

```
bool onnx::Version_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,Version * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286217"></a>

## onnx::OperatorStatus_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 254 · prototype

```
ONNX_API bool onnx::OperatorStatus_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286218"></a>

## onnx::OperatorStatus_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 259 · prototype

```
const std::string & onnx::OperatorStatus_Name(OperatorStatus value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286219"></a>

## onnx::OperatorStatus_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 261 · function

```
const std::string & onnx::OperatorStatus_Name(T enum_t_value)
```

Границы Ctags · строки 261–266

```
262 Операция — static_assert(::std::is_same<T, OperatorStatus>::value || ::std::is_integral<T>::value, "Incorrect type passed to function OperatorStatus_Name.");
265 Возвращает OperatorStatus_Name(static_cast<OperatorStatus>(enum_t_value))
```

<a id="sym-286220"></a>

## onnx::OperatorStatus_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 267 · prototype

```
bool onnx::OperatorStatus_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,OperatorStatus * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286221"></a>

## onnx::AttributeProto::AttributeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 274 · function

```
onnx::AttributeProto::AttributeProto()
```

AST · строки 274–274

```
274 Инициализирует — : AttributeProto(nullptr)
274 Пустое тело функции.
```

<a id="sym-286222"></a>

## onnx::AttributeProto::AttributeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 276 · prototype

```
PROTOBUF_CONSTEXPR onnx::AttributeProto::AttributeProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286223"></a>

## onnx::AttributeProto::AttributeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 278 · prototype

```
onnx::AttributeProto::AttributeProto(const AttributeProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286224"></a>

## onnx::AttributeProto::AttributeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 279 · function

```
onnx::AttributeProto::AttributeProto(AttributeProto && from)
```

AST · строки 279–282

```
280 Инициализирует — : AttributeProto()
281 Записывает в *this значение ::std::move(from)
```

<a id="sym-286225"></a>

## onnx::AttributeProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 284 · function

```
AttributeProto & onnx::AttributeProto::operator =(const AttributeProto & from)
```

Границы Ctags · строки 284–287

```
285 Вызывает CopyFrom(from)
286 Возвращает *this
```

<a id="sym-286226"></a>

## onnx::AttributeProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 288 · function

```
AttributeProto & onnx::AttributeProto::operator =(AttributeProto && from)
```

Границы Ctags с фрагментами · строки 288–300

```
289 Если (this == &from)
289   Возвращает *this
290 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
295   Вызывает InternalSwap(&from)
296 Иначе
297   Вызывает CopyFrom(from)
299 Возвращает *this
```

<a id="sym-286227"></a>

## onnx::AttributeProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 302 · function

```
const std::string & onnx::AttributeProto::unknown_fields() const
```

Границы Ctags · строки 302–304

```
303 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286228"></a>

## onnx::AttributeProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 305 · function

```
std::string * onnx::AttributeProto::mutable_unknown_fields()
```

AST · строки 305–307

```
306 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286229"></a>

## onnx::AttributeProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 309 · function

```
const AttributeProto & onnx::AttributeProto::default_instance()
```

Границы Ctags · строки 309–311

```
310 Возвращает *internal_default_instance()
```

<a id="sym-286230"></a>

## onnx::AttributeProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 312 · function

```
const AttributeProto * onnx::AttributeProto::internal_default_instance()
```

AST · строки 312–315

```
313 Возвращает reinterpret_cast<const AttributeProto*>( &_AttributeProto_default_instance_)
```

<a id="sym-286231"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 319 · function

```
void onnx::swap(AttributeProto & a,AttributeProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 319–321

```
320 Вызывает a.Swap(&b)
```

<a id="sym-286232"></a>

## onnx::AttributeProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 322 · function

```
void onnx::AttributeProto::Swap(AttributeProto * other)
```

Текст тела в диапазоне Ctags · строки 322–334

```
323 Условие в исходнике — if (other == this) return;
324 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
325 Условие в исходнике — if (GetOwningArena() != nullptr &&
326 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
327 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
328 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
329 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
330 Строка реализации — InternalSwap(other);
331 Строка реализации — } else {
332 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286233"></a>

## onnx::AttributeProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 335 · function

```
void onnx::AttributeProto::UnsafeArenaSwap(AttributeProto * other)
```

AST · строки 335–339

```
336 Если (other == this)
336   Завершает вызов без значения
337 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
338 Вызывает InternalSwap(other)
```

<a id="sym-286234"></a>

## onnx::AttributeProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 343 · function

```
AttributeProto * onnx::AttributeProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 343–345

```
344 Возвращает CreateMaybeMessage<AttributeProto>(arena)
```

<a id="sym-286235"></a>

## onnx::AttributeProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 346 · prototype

```
void onnx::AttributeProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286236"></a>

## onnx::AttributeProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 347 · prototype

```
void onnx::AttributeProto::CopyFrom(const AttributeProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 285](symbols-0287.md#sym-286225) · [строка 297](symbols-0287.md#sym-286226)

<a id="sym-286237"></a>

## onnx::AttributeProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 348 · prototype

```
void onnx::AttributeProto::MergeFrom(const AttributeProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286238"></a>

## onnx::AttributeProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 349 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::AttributeProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286239"></a>

## onnx::AttributeProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 350 · prototype

```
bool onnx::AttributeProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286240"></a>

## onnx::AttributeProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 352 · prototype

```
size_t onnx::AttributeProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286241"></a>

## onnx::AttributeProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 353 · prototype

```
const char * onnx::AttributeProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286242"></a>

## onnx::AttributeProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 354 · prototype

```
uint8_t * onnx::AttributeProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286243"></a>

## onnx::AttributeProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 356 · function

```
int onnx::AttributeProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает _cached_size_.Get()
```

<a id="sym-286244"></a>

## onnx::AttributeProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 359 · prototype

```
void onnx::AttributeProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286245"></a>

## onnx::AttributeProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 360 · prototype

```
void onnx::AttributeProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286246"></a>

## onnx::AttributeProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 361 · prototype

```
void onnx::AttributeProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286247"></a>

## onnx::AttributeProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 362 · prototype

```
void onnx::AttributeProto::InternalSwap(AttributeProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 295](symbols-0287.md#sym-286226) · [строка 338](symbols-0287.md#sym-286233)

<a id="sym-286248"></a>

## onnx::AttributeProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 366 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::AttributeProto::FullMessageName()
```

AST · строки 366–368

```
367 Возвращает "onnx.AttributeProto"
```

<a id="sym-286249"></a>

## onnx::AttributeProto::AttributeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 370 · prototype

```
onnx::AttributeProto::AttributeProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286250"></a>

## onnx::AttributeProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 374 · prototype

```
std::string onnx::AttributeProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286251"></a>

## onnx::AttributeProto::AttributeType_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 409 · function

```
bool onnx::AttributeProto::AttributeType_IsValid(int value)
```

Возвращает результат AttributeProto_AttributeType_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–411

```
410 Возвращает AttributeProto_AttributeType_IsValid(value)
```

<a id="sym-286252"></a>

## onnx::AttributeProto::AttributeType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 419 · function

```
const std::string & onnx::AttributeProto::AttributeType_Name(T enum_t_value)
```

Границы Ctags · строки 419–424

```
420 Операция — static_assert(::std::is_same<T, AttributeType>::value || ::std::is_integral<T>::value, "Incorrect type passed to function AttributeType_Name.");
423 Возвращает AttributeProto_AttributeType_Name(enum_t_value)
```

<a id="sym-286253"></a>

## onnx::AttributeProto::AttributeType_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 425 · function

```
bool onnx::AttributeProto::AttributeType_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,AttributeType * value)
```

Возвращает результат AttributeProto_AttributeType_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает AttributeProto_AttributeType_Parse(name, value)
```

<a id="sym-286254"></a>

## onnx::AttributeProto::floats_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 453 · prototype

```
int onnx::AttributeProto::floats_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288163)

Комментарий исходника

```
repeated float floats = 7;
```

<a id="sym-286255"></a>

## onnx::AttributeProto::_internal_floats_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 455 · prototype

```
int onnx::AttributeProto::_internal_floats_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288162)

<a id="sym-286256"></a>

## onnx::AttributeProto::clear_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 457 · prototype

```
void onnx::AttributeProto::clear_floats()
```

[Разбор связанной реализации](symbols-0289.md#sym-288164)

<a id="sym-286257"></a>

## onnx::AttributeProto::_internal_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 459 · prototype

```
float onnx::AttributeProto::_internal_floats(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288165)

<a id="sym-286258"></a>

## onnx::AttributeProto::_internal_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 461 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<float> & onnx::AttributeProto::_internal_floats() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288170)

<a id="sym-286259"></a>

## onnx::AttributeProto::_internal_add_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 462 · prototype

```
void onnx::AttributeProto::_internal_add_floats(float value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288168)

<a id="sym-286260"></a>

## onnx::AttributeProto::_internal_mutable_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 464 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<float> * onnx::AttributeProto::_internal_mutable_floats()
```

[Разбор связанной реализации](symbols-0289.md#sym-288172)

<a id="sym-286261"></a>

## onnx::AttributeProto::floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 466 · prototype

```
float onnx::AttributeProto::floats(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288166)

<a id="sym-286262"></a>

## onnx::AttributeProto::set_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 467 · prototype

```
void onnx::AttributeProto::set_floats(int index,float value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288167)

<a id="sym-286263"></a>

## onnx::AttributeProto::add_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 468 · prototype

```
void onnx::AttributeProto::add_floats(float value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288169)

<a id="sym-286264"></a>

## onnx::AttributeProto::floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 470 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<float> & onnx::AttributeProto::floats() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288171)

<a id="sym-286265"></a>

## onnx::AttributeProto::mutable_floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 472 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<float> * onnx::AttributeProto::mutable_floats()
```

[Разбор связанной реализации](symbols-0289.md#sym-288173)

<a id="sym-286266"></a>

## onnx::AttributeProto::ints_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 475 · prototype

```
int onnx::AttributeProto::ints_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288175)

Комментарий исходника

```
repeated int64 ints = 8;
```

<a id="sym-286267"></a>

## onnx::AttributeProto::_internal_ints_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 477 · prototype

```
int onnx::AttributeProto::_internal_ints_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288174)

<a id="sym-286268"></a>

## onnx::AttributeProto::clear_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 479 · prototype

```
void onnx::AttributeProto::clear_ints()
```

[Разбор связанной реализации](symbols-0289.md#sym-288176)

<a id="sym-286269"></a>

## onnx::AttributeProto::_internal_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 481 · prototype

```
int64_t onnx::AttributeProto::_internal_ints(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288177)

<a id="sym-286270"></a>

## onnx::AttributeProto::_internal_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 483 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> & onnx::AttributeProto::_internal_ints() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288182)

<a id="sym-286271"></a>

## onnx::AttributeProto::_internal_add_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 484 · prototype

```
void onnx::AttributeProto::_internal_add_ints(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288180)

<a id="sym-286272"></a>

## onnx::AttributeProto::_internal_mutable_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 486 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> * onnx::AttributeProto::_internal_mutable_ints()
```

[Разбор связанной реализации](symbols-0289.md#sym-288184)

<a id="sym-286273"></a>

## onnx::AttributeProto::ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 488 · prototype

```
int64_t onnx::AttributeProto::ints(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288178)

<a id="sym-286274"></a>

## onnx::AttributeProto::set_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 489 · prototype

```
void onnx::AttributeProto::set_ints(int index,int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288179)

<a id="sym-286275"></a>

## onnx::AttributeProto::add_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 490 · prototype

```
void onnx::AttributeProto::add_ints(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288181)

<a id="sym-286276"></a>

## onnx::AttributeProto::ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 492 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> & onnx::AttributeProto::ints() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288183)

<a id="sym-286277"></a>

## onnx::AttributeProto::mutable_ints

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 494 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> * onnx::AttributeProto::mutable_ints()
```

[Разбор связанной реализации](symbols-0289.md#sym-288185)

<a id="sym-286278"></a>

## onnx::AttributeProto::strings_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 497 · prototype

```
int onnx::AttributeProto::strings_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288187)

Комментарий исходника

```
repeated bytes strings = 9;
```

<a id="sym-286279"></a>

## onnx::AttributeProto::_internal_strings_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 499 · prototype

```
int onnx::AttributeProto::_internal_strings_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288186)

<a id="sym-286280"></a>

## onnx::AttributeProto::clear_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 501 · prototype

```
void onnx::AttributeProto::clear_strings()
```

[Разбор связанной реализации](symbols-0289.md#sym-288188)

<a id="sym-286281"></a>

## onnx::AttributeProto::strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 502 · prototype

```
const std::string & onnx::AttributeProto::strings(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288191)

<a id="sym-286282"></a>

## onnx::AttributeProto::mutable_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 503 · prototype

```
std::string * onnx::AttributeProto::mutable_strings(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288192)

<a id="sym-286283"></a>

## onnx::AttributeProto::set_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 504 · prototype

```
void onnx::AttributeProto::set_strings(int index,const std::string & value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288193)

<a id="sym-286284"></a>

## onnx::AttributeProto::set_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 505 · prototype

```
void onnx::AttributeProto::set_strings(int index,std::string && value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288194)

<a id="sym-286285"></a>

## onnx::AttributeProto::set_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 506 · prototype

```
void onnx::AttributeProto::set_strings(int index,const char * value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288195)

<a id="sym-286286"></a>

## onnx::AttributeProto::set_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 507 · prototype

```
void onnx::AttributeProto::set_strings(int index,const void * value,size_t size)
```

[Разбор связанной реализации](symbols-0289.md#sym-288196)

<a id="sym-286287"></a>

## onnx::AttributeProto::add_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 508 · prototype

```
std::string * onnx::AttributeProto::add_strings()
```

[Разбор связанной реализации](symbols-0289.md#sym-288189)

<a id="sym-286288"></a>

## onnx::AttributeProto::add_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 509 · prototype

```
void onnx::AttributeProto::add_strings(const std::string & value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288198)

<a id="sym-286289"></a>

## onnx::AttributeProto::add_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 510 · prototype

```
void onnx::AttributeProto::add_strings(std::string && value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288199)

<a id="sym-286290"></a>

## onnx::AttributeProto::add_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 511 · prototype

```
void onnx::AttributeProto::add_strings(const char * value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288200)

<a id="sym-286291"></a>

## onnx::AttributeProto::add_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 512 · prototype

```
void onnx::AttributeProto::add_strings(const void * value,size_t size)
```

[Разбор связанной реализации](symbols-0289.md#sym-288201)

<a id="sym-286292"></a>

## onnx::AttributeProto::strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 513 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::AttributeProto::strings() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288202)

<a id="sym-286293"></a>

## onnx::AttributeProto::mutable_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 514 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::AttributeProto::mutable_strings()
```

[Разбор связанной реализации](symbols-0289.md#sym-288203)

<a id="sym-286294"></a>

## onnx::AttributeProto::_internal_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 516 · prototype

```
const std::string & onnx::AttributeProto::_internal_strings(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288190)

<a id="sym-286295"></a>

## onnx::AttributeProto::_internal_add_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 517 · prototype

```
std::string * onnx::AttributeProto::_internal_add_strings()
```

[Разбор связанной реализации](symbols-0289.md#sym-288197)

<a id="sym-286296"></a>

## onnx::AttributeProto::tensors_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 521 · prototype

```
int onnx::AttributeProto::tensors_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288205)

Комментарий исходника

```
repeated .onnx.TensorProto tensors = 10;
```

<a id="sym-286297"></a>

## onnx::AttributeProto::_internal_tensors_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 523 · prototype

```
int onnx::AttributeProto::_internal_tensors_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288204)

<a id="sym-286298"></a>

## onnx::AttributeProto::clear_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 525 · prototype

```
void onnx::AttributeProto::clear_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288206)

<a id="sym-286299"></a>

## onnx::AttributeProto::mutable_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 526 · prototype

```
::onnx::TensorProto * onnx::AttributeProto::mutable_tensors(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288207)

<a id="sym-286300"></a>

## onnx::AttributeProto::mutable_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 528 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> * onnx::AttributeProto::mutable_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288208)

<a id="sym-286301"></a>

## onnx::AttributeProto::_internal_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 530 · prototype

```
const::onnx::TensorProto & onnx::AttributeProto::_internal_tensors(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288209)

<a id="sym-286302"></a>

## onnx::AttributeProto::_internal_add_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 531 · prototype

```
::onnx::TensorProto * onnx::AttributeProto::_internal_add_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288211)

<a id="sym-286303"></a>

## onnx::AttributeProto::tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 533 · prototype

```
const::onnx::TensorProto & onnx::AttributeProto::tensors(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288210)

<a id="sym-286304"></a>

## onnx::AttributeProto::add_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 534 · prototype

```
::onnx::TensorProto * onnx::AttributeProto::add_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288212)

<a id="sym-286305"></a>

## onnx::AttributeProto::tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 536 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> & onnx::AttributeProto::tensors() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288213)

<a id="sym-286306"></a>

## onnx::AttributeProto::graphs_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 539 · prototype

```
int onnx::AttributeProto::graphs_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288215)

Комментарий исходника

```
repeated .onnx.GraphProto graphs = 11;
```

<a id="sym-286307"></a>

## onnx::AttributeProto::_internal_graphs_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 541 · prototype

```
int onnx::AttributeProto::_internal_graphs_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288214)

<a id="sym-286308"></a>

## onnx::AttributeProto::clear_graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 543 · prototype

```
void onnx::AttributeProto::clear_graphs()
```

[Разбор связанной реализации](symbols-0289.md#sym-288216)

<a id="sym-286309"></a>

## onnx::AttributeProto::mutable_graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 544 · prototype

```
::onnx::GraphProto * onnx::AttributeProto::mutable_graphs(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288217)

<a id="sym-286310"></a>

## onnx::AttributeProto::mutable_graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 546 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::GraphProto> * onnx::AttributeProto::mutable_graphs()
```

[Разбор связанной реализации](symbols-0289.md#sym-288218)

<a id="sym-286311"></a>

## onnx::AttributeProto::_internal_graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 548 · prototype

```
const::onnx::GraphProto & onnx::AttributeProto::_internal_graphs(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288219)

<a id="sym-286312"></a>

## onnx::AttributeProto::_internal_add_graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 549 · prototype

```
::onnx::GraphProto * onnx::AttributeProto::_internal_add_graphs()
```

[Разбор связанной реализации](symbols-0289.md#sym-288221)

<a id="sym-286313"></a>

## onnx::AttributeProto::graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 551 · prototype

```
const::onnx::GraphProto & onnx::AttributeProto::graphs(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288220)

<a id="sym-286314"></a>

## onnx::AttributeProto::add_graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 552 · prototype

```
::onnx::GraphProto * onnx::AttributeProto::add_graphs()
```

[Разбор связанной реализации](symbols-0289.md#sym-288222)

<a id="sym-286315"></a>

## onnx::AttributeProto::graphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 554 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::GraphProto> & onnx::AttributeProto::graphs() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288223)

<a id="sym-286316"></a>

## onnx::AttributeProto::type_protos_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 557 · prototype

```
int onnx::AttributeProto::type_protos_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288235)

Комментарий исходника

```
repeated .onnx.TypeProto type_protos = 15;
```

<a id="sym-286317"></a>

## onnx::AttributeProto::_internal_type_protos_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 559 · prototype

```
int onnx::AttributeProto::_internal_type_protos_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288234)

<a id="sym-286318"></a>

## onnx::AttributeProto::clear_type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 561 · prototype

```
void onnx::AttributeProto::clear_type_protos()
```

[Разбор связанной реализации](symbols-0289.md#sym-288236)

<a id="sym-286319"></a>

## onnx::AttributeProto::mutable_type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 562 · prototype

```
::onnx::TypeProto * onnx::AttributeProto::mutable_type_protos(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288237)

<a id="sym-286320"></a>

## onnx::AttributeProto::mutable_type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 564 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TypeProto> * onnx::AttributeProto::mutable_type_protos()
```

[Разбор связанной реализации](symbols-0289.md#sym-288238)

<a id="sym-286321"></a>

## onnx::AttributeProto::_internal_type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 566 · prototype

```
const::onnx::TypeProto & onnx::AttributeProto::_internal_type_protos(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288239)

<a id="sym-286322"></a>

## onnx::AttributeProto::_internal_add_type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 567 · prototype

```
::onnx::TypeProto * onnx::AttributeProto::_internal_add_type_protos()
```

[Разбор связанной реализации](symbols-0289.md#sym-288241)

<a id="sym-286323"></a>

## onnx::AttributeProto::type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 569 · prototype

```
const::onnx::TypeProto & onnx::AttributeProto::type_protos(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288240)

<a id="sym-286324"></a>

## onnx::AttributeProto::add_type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 570 · prototype

```
::onnx::TypeProto * onnx::AttributeProto::add_type_protos()
```

[Разбор связанной реализации](symbols-0289.md#sym-288242)

<a id="sym-286325"></a>

## onnx::AttributeProto::type_protos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 572 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TypeProto> & onnx::AttributeProto::type_protos() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288243)

<a id="sym-286326"></a>

## onnx::AttributeProto::sparse_tensors_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 575 · prototype

```
int onnx::AttributeProto::sparse_tensors_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288225)

Комментарий исходника

```
repeated .onnx.SparseTensorProto sparse_tensors = 23;
```

<a id="sym-286327"></a>

## onnx::AttributeProto::_internal_sparse_tensors_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 577 · prototype

```
int onnx::AttributeProto::_internal_sparse_tensors_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288224)

<a id="sym-286328"></a>

## onnx::AttributeProto::clear_sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 579 · prototype

```
void onnx::AttributeProto::clear_sparse_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288226)

<a id="sym-286329"></a>

## onnx::AttributeProto::mutable_sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 580 · prototype

```
::onnx::SparseTensorProto * onnx::AttributeProto::mutable_sparse_tensors(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288227)

<a id="sym-286330"></a>

## onnx::AttributeProto::mutable_sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 582 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SparseTensorProto> * onnx::AttributeProto::mutable_sparse_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288228)

<a id="sym-286331"></a>

## onnx::AttributeProto::_internal_sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 584 · prototype

```
const::onnx::SparseTensorProto & onnx::AttributeProto::_internal_sparse_tensors(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288229)

<a id="sym-286332"></a>

## onnx::AttributeProto::_internal_add_sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 585 · prototype

```
::onnx::SparseTensorProto * onnx::AttributeProto::_internal_add_sparse_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288231)

<a id="sym-286333"></a>

## onnx::AttributeProto::sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 587 · prototype

```
const::onnx::SparseTensorProto & onnx::AttributeProto::sparse_tensors(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288230)

<a id="sym-286334"></a>

## onnx::AttributeProto::add_sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 588 · prototype

```
::onnx::SparseTensorProto * onnx::AttributeProto::add_sparse_tensors()
```

[Разбор связанной реализации](symbols-0289.md#sym-288232)

<a id="sym-286335"></a>

## onnx::AttributeProto::sparse_tensors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 590 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SparseTensorProto> & onnx::AttributeProto::sparse_tensors() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288233)

<a id="sym-286336"></a>

## onnx::AttributeProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 593 · prototype

```
bool onnx::AttributeProto::has_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288054)

Комментарий исходника

```
optional string name = 1;
```

<a id="sym-286337"></a>

## onnx::AttributeProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 595 · prototype

```
bool onnx::AttributeProto::_internal_has_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288053)

<a id="sym-286338"></a>

## onnx::AttributeProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 597 · prototype

```
void onnx::AttributeProto::clear_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288055)

<a id="sym-286339"></a>

## onnx::AttributeProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 598 · prototype

```
const std::string & onnx::AttributeProto::name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288056)

<a id="sym-286340"></a>

## onnx::AttributeProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 600 · prototype

```
void onnx::AttributeProto::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286341"></a>

## onnx::AttributeProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 601 · prototype

```
std::string * onnx::AttributeProto::mutable_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288058)

<a id="sym-286342"></a>

## onnx::AttributeProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 602 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::AttributeProto::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-286343"></a>

## onnx::AttributeProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 603 · prototype

```
void onnx::AttributeProto::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0289.md#sym-288063)

<a id="sym-286344"></a>

## onnx::AttributeProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 605 · prototype

```
const std::string & onnx::AttributeProto::_internal_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288059)

<a id="sym-286345"></a>

## onnx::AttributeProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 606 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::AttributeProto::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286346"></a>

## onnx::AttributeProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 607 · prototype

```
std::string * onnx::AttributeProto::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288061)

<a id="sym-286347"></a>

## onnx::AttributeProto::has_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 611 · prototype

```
bool onnx::AttributeProto::has_s() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288108)

Комментарий исходника

```
optional bytes s = 4;
```

<a id="sym-286348"></a>

## onnx::AttributeProto::_internal_has_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 613 · prototype

```
bool onnx::AttributeProto::_internal_has_s() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288107)

<a id="sym-286349"></a>

## onnx::AttributeProto::clear_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 615 · prototype

```
void onnx::AttributeProto::clear_s()
```

[Разбор связанной реализации](symbols-0289.md#sym-288109)

<a id="sym-286350"></a>

## onnx::AttributeProto::s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 616 · prototype

```
const std::string & onnx::AttributeProto::s() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288110)

<a id="sym-286351"></a>

## onnx::AttributeProto::set_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 618 · prototype

```
void onnx::AttributeProto::set_s(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286352"></a>

## onnx::AttributeProto::mutable_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 619 · prototype

```
std::string * onnx::AttributeProto::mutable_s()
```

[Разбор связанной реализации](symbols-0289.md#sym-288112)

<a id="sym-286353"></a>

## onnx::AttributeProto::release_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 620 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::AttributeProto::release_s()
```

Реализация для этой записи пока не установлена.

<a id="sym-286354"></a>

## onnx::AttributeProto::set_allocated_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 621 · prototype

```
void onnx::AttributeProto::set_allocated_s(std::string * s)
```

[Разбор связанной реализации](symbols-0289.md#sym-288117)

<a id="sym-286355"></a>

## onnx::AttributeProto::_internal_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 623 · prototype

```
const std::string & onnx::AttributeProto::_internal_s() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288113)

<a id="sym-286356"></a>

## onnx::AttributeProto::_internal_set_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 624 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::AttributeProto::_internal_set_s(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286357"></a>

## onnx::AttributeProto::_internal_mutable_s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 625 · prototype

```
std::string * onnx::AttributeProto::_internal_mutable_s()
```

[Разбор связанной реализации](symbols-0289.md#sym-288115)

<a id="sym-286358"></a>

## onnx::AttributeProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 629 · prototype

```
bool onnx::AttributeProto::has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288076)

Комментарий исходника

```
optional string doc_string = 13;
```

<a id="sym-286359"></a>

## onnx::AttributeProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 631 · prototype

```
bool onnx::AttributeProto::_internal_has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288075)

<a id="sym-286360"></a>

## onnx::AttributeProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 633 · prototype

```
void onnx::AttributeProto::clear_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288077)

<a id="sym-286361"></a>

## onnx::AttributeProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 634 · prototype

```
const std::string & onnx::AttributeProto::doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288078)

<a id="sym-286362"></a>

## onnx::AttributeProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 636 · prototype

```
void onnx::AttributeProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286363"></a>

## onnx::AttributeProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 637 · prototype

```
std::string * onnx::AttributeProto::mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288080)

<a id="sym-286364"></a>

## onnx::AttributeProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 638 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::AttributeProto::release_doc_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-286365"></a>

## onnx::AttributeProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 639 · prototype

```
void onnx::AttributeProto::set_allocated_doc_string(std::string * doc_string)
```

[Разбор связанной реализации](symbols-0289.md#sym-288085)

<a id="sym-286366"></a>

## onnx::AttributeProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 641 · prototype

```
const std::string & onnx::AttributeProto::_internal_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288081)

<a id="sym-286367"></a>

## onnx::AttributeProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 642 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::AttributeProto::_internal_set_doc_string(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286368"></a>

## onnx::AttributeProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 643 · prototype

```
std::string * onnx::AttributeProto::_internal_mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288083)

<a id="sym-286369"></a>

## onnx::AttributeProto::has_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 647 · prototype

```
bool onnx::AttributeProto::has_ref_attr_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288065)

Комментарий исходника

```
optional string ref_attr_name = 21;
```

<a id="sym-286370"></a>

## onnx::AttributeProto::_internal_has_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 649 · prototype

```
bool onnx::AttributeProto::_internal_has_ref_attr_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288064)

<a id="sym-286371"></a>

## onnx::AttributeProto::clear_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 651 · prototype

```
void onnx::AttributeProto::clear_ref_attr_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288066)

<a id="sym-286372"></a>

## onnx::AttributeProto::ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 652 · prototype

```
const std::string & onnx::AttributeProto::ref_attr_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288067)

<a id="sym-286373"></a>

## onnx::AttributeProto::set_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 654 · prototype

```
void onnx::AttributeProto::set_ref_attr_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286374"></a>

## onnx::AttributeProto::mutable_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 655 · prototype

```
std::string * onnx::AttributeProto::mutable_ref_attr_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288069)

<a id="sym-286375"></a>

## onnx::AttributeProto::release_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 656 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::AttributeProto::release_ref_attr_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-286376"></a>

## onnx::AttributeProto::set_allocated_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 657 · prototype

```
void onnx::AttributeProto::set_allocated_ref_attr_name(std::string * ref_attr_name)
```

[Разбор связанной реализации](symbols-0289.md#sym-288074)

<a id="sym-286377"></a>

## onnx::AttributeProto::_internal_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 659 · prototype

```
const std::string & onnx::AttributeProto::_internal_ref_attr_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288070)

<a id="sym-286378"></a>

## onnx::AttributeProto::_internal_set_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 660 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::AttributeProto::_internal_set_ref_attr_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286379"></a>

## onnx::AttributeProto::_internal_mutable_ref_attr_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 661 · prototype

```
std::string * onnx::AttributeProto::_internal_mutable_ref_attr_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288072)

<a id="sym-286380"></a>

## onnx::AttributeProto::has_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 665 · prototype

```
bool onnx::AttributeProto::has_t() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288119)

Комментарий исходника

```
optional .onnx.TensorProto t = 5;
```

<a id="sym-286381"></a>

## onnx::AttributeProto::_internal_has_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 667 · prototype

```
bool onnx::AttributeProto::_internal_has_t() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288118)

<a id="sym-286382"></a>

## onnx::AttributeProto::clear_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 669 · prototype

```
void onnx::AttributeProto::clear_t()
```

[Разбор связанной реализации](symbols-0289.md#sym-288120)

<a id="sym-286383"></a>

## onnx::AttributeProto::t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 670 · prototype

```
const::onnx::TensorProto & onnx::AttributeProto::t() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288122)

<a id="sym-286384"></a>

## onnx::AttributeProto::release_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 671 · prototype

```
PROTOBUF_NODISCARD::onnx::TensorProto * onnx::AttributeProto::release_t()
```

Реализация для этой записи пока не установлена.

<a id="sym-286385"></a>

## onnx::AttributeProto::mutable_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 672 · prototype

```
::onnx::TensorProto * onnx::AttributeProto::mutable_t()
```

[Разбор связанной реализации](symbols-0289.md#sym-288127)

<a id="sym-286386"></a>

## onnx::AttributeProto::set_allocated_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 673 · prototype

```
void onnx::AttributeProto::set_allocated_t(::onnx::TensorProto * t)
```

[Разбор связанной реализации](symbols-0289.md#sym-288128)

<a id="sym-286387"></a>

## onnx::AttributeProto::_internal_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 675 · prototype

```
const::onnx::TensorProto & onnx::AttributeProto::_internal_t() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288121)

<a id="sym-286388"></a>

## onnx::AttributeProto::_internal_mutable_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 676 · prototype

```
::onnx::TensorProto * onnx::AttributeProto::_internal_mutable_t()
```

[Разбор связанной реализации](symbols-0289.md#sym-288126)

<a id="sym-286389"></a>

## onnx::AttributeProto::unsafe_arena_set_allocated_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 678 · prototype

```
void onnx::AttributeProto::unsafe_arena_set_allocated_t(::onnx::TensorProto * t)
```

[Разбор связанной реализации](symbols-0289.md#sym-288123)

<a id="sym-286390"></a>

## onnx::AttributeProto::unsafe_arena_release_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 680 · prototype

```
::onnx::TensorProto * onnx::AttributeProto::unsafe_arena_release_t()
```

[Разбор связанной реализации](symbols-0289.md#sym-288125)

<a id="sym-286391"></a>

## onnx::AttributeProto::has_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 683 · prototype

```
bool onnx::AttributeProto::has_g() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288130)

Комментарий исходника

```
optional .onnx.GraphProto g = 6;
```

<a id="sym-286392"></a>

## onnx::AttributeProto::_internal_has_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 685 · prototype

```
bool onnx::AttributeProto::_internal_has_g() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288129)

<a id="sym-286393"></a>

## onnx::AttributeProto::clear_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 687 · prototype

```
void onnx::AttributeProto::clear_g()
```

[Разбор связанной реализации](symbols-0289.md#sym-288131)

<a id="sym-286394"></a>

## onnx::AttributeProto::g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 688 · prototype

```
const::onnx::GraphProto & onnx::AttributeProto::g() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288133)

<a id="sym-286395"></a>

## onnx::AttributeProto::release_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 689 · prototype

```
PROTOBUF_NODISCARD::onnx::GraphProto * onnx::AttributeProto::release_g()
```

Реализация для этой записи пока не установлена.

<a id="sym-286396"></a>

## onnx::AttributeProto::mutable_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 690 · prototype

```
::onnx::GraphProto * onnx::AttributeProto::mutable_g()
```

[Разбор связанной реализации](symbols-0289.md#sym-288138)

<a id="sym-286397"></a>

## onnx::AttributeProto::set_allocated_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 691 · prototype

```
void onnx::AttributeProto::set_allocated_g(::onnx::GraphProto * g)
```

[Разбор связанной реализации](symbols-0289.md#sym-288139)

<a id="sym-286398"></a>

## onnx::AttributeProto::_internal_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 693 · prototype

```
const::onnx::GraphProto & onnx::AttributeProto::_internal_g() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288132)

<a id="sym-286399"></a>

## onnx::AttributeProto::_internal_mutable_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 694 · prototype

```
::onnx::GraphProto * onnx::AttributeProto::_internal_mutable_g()
```

[Разбор связанной реализации](symbols-0289.md#sym-288137)

<a id="sym-286400"></a>

## onnx::AttributeProto::unsafe_arena_set_allocated_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 696 · prototype

```
void onnx::AttributeProto::unsafe_arena_set_allocated_g(::onnx::GraphProto * g)
```

[Разбор связанной реализации](symbols-0289.md#sym-288134)

<a id="sym-286401"></a>

## onnx::AttributeProto::unsafe_arena_release_g

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 698 · prototype

```
::onnx::GraphProto * onnx::AttributeProto::unsafe_arena_release_g()
```

[Разбор связанной реализации](symbols-0289.md#sym-288136)

<a id="sym-286402"></a>

## onnx::AttributeProto::has_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 701 · prototype

```
bool onnx::AttributeProto::has_tp() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288152)

Комментарий исходника

```
optional .onnx.TypeProto tp = 14;
```

<a id="sym-286403"></a>

## onnx::AttributeProto::_internal_has_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 703 · prototype

```
bool onnx::AttributeProto::_internal_has_tp() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288151)

<a id="sym-286404"></a>

## onnx::AttributeProto::clear_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 705 · prototype

```
void onnx::AttributeProto::clear_tp()
```

[Разбор связанной реализации](symbols-0289.md#sym-288153)

<a id="sym-286405"></a>

## onnx::AttributeProto::tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 706 · prototype

```
const::onnx::TypeProto & onnx::AttributeProto::tp() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288155)

<a id="sym-286406"></a>

## onnx::AttributeProto::release_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 707 · prototype

```
PROTOBUF_NODISCARD::onnx::TypeProto * onnx::AttributeProto::release_tp()
```

Реализация для этой записи пока не установлена.

<a id="sym-286407"></a>

## onnx::AttributeProto::mutable_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 708 · prototype

```
::onnx::TypeProto * onnx::AttributeProto::mutable_tp()
```

[Разбор связанной реализации](symbols-0289.md#sym-288160)

<a id="sym-286408"></a>

## onnx::AttributeProto::set_allocated_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 709 · prototype

```
void onnx::AttributeProto::set_allocated_tp(::onnx::TypeProto * tp)
```

[Разбор связанной реализации](symbols-0289.md#sym-288161)

<a id="sym-286409"></a>

## onnx::AttributeProto::_internal_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 711 · prototype

```
const::onnx::TypeProto & onnx::AttributeProto::_internal_tp() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288154)

<a id="sym-286410"></a>

## onnx::AttributeProto::_internal_mutable_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 712 · prototype

```
::onnx::TypeProto * onnx::AttributeProto::_internal_mutable_tp()
```

[Разбор связанной реализации](symbols-0289.md#sym-288159)

<a id="sym-286411"></a>

## onnx::AttributeProto::unsafe_arena_set_allocated_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 714 · prototype

```
void onnx::AttributeProto::unsafe_arena_set_allocated_tp(::onnx::TypeProto * tp)
```

[Разбор связанной реализации](symbols-0289.md#sym-288156)

<a id="sym-286412"></a>

## onnx::AttributeProto::unsafe_arena_release_tp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 716 · prototype

```
::onnx::TypeProto * onnx::AttributeProto::unsafe_arena_release_tp()
```

[Разбор связанной реализации](symbols-0289.md#sym-288158)

<a id="sym-286413"></a>

## onnx::AttributeProto::has_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 719 · prototype

```
bool onnx::AttributeProto::has_sparse_tensor() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288141)

Комментарий исходника

```
optional .onnx.SparseTensorProto sparse_tensor = 22;
```

<a id="sym-286414"></a>

## onnx::AttributeProto::_internal_has_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 721 · prototype

```
bool onnx::AttributeProto::_internal_has_sparse_tensor() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288140)

<a id="sym-286415"></a>

## onnx::AttributeProto::clear_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 723 · prototype

```
void onnx::AttributeProto::clear_sparse_tensor()
```

[Разбор связанной реализации](symbols-0289.md#sym-288142)

<a id="sym-286416"></a>

## onnx::AttributeProto::sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 724 · prototype

```
const::onnx::SparseTensorProto & onnx::AttributeProto::sparse_tensor() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288144)

<a id="sym-286417"></a>

## onnx::AttributeProto::release_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 725 · prototype

```
PROTOBUF_NODISCARD::onnx::SparseTensorProto * onnx::AttributeProto::release_sparse_tensor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286418"></a>

## onnx::AttributeProto::mutable_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 726 · prototype

```
::onnx::SparseTensorProto * onnx::AttributeProto::mutable_sparse_tensor()
```

[Разбор связанной реализации](symbols-0289.md#sym-288149)

<a id="sym-286419"></a>

## onnx::AttributeProto::set_allocated_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 727 · prototype

```
void onnx::AttributeProto::set_allocated_sparse_tensor(::onnx::SparseTensorProto * sparse_tensor)
```

[Разбор связанной реализации](symbols-0289.md#sym-288150)

<a id="sym-286420"></a>

## onnx::AttributeProto::_internal_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 729 · prototype

```
const::onnx::SparseTensorProto & onnx::AttributeProto::_internal_sparse_tensor() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288143)

<a id="sym-286421"></a>

## onnx::AttributeProto::_internal_mutable_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 730 · prototype

```
::onnx::SparseTensorProto * onnx::AttributeProto::_internal_mutable_sparse_tensor()
```

[Разбор связанной реализации](symbols-0289.md#sym-288148)

<a id="sym-286422"></a>

## onnx::AttributeProto::unsafe_arena_set_allocated_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 732 · prototype

```
void onnx::AttributeProto::unsafe_arena_set_allocated_sparse_tensor(::onnx::SparseTensorProto * sparse_tensor)
```

[Разбор связанной реализации](symbols-0289.md#sym-288145)

<a id="sym-286423"></a>

## onnx::AttributeProto::unsafe_arena_release_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 734 · prototype

```
::onnx::SparseTensorProto * onnx::AttributeProto::unsafe_arena_release_sparse_tensor()
```

[Разбор связанной реализации](symbols-0289.md#sym-288147)

<a id="sym-286424"></a>

## onnx::AttributeProto::has_i

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 737 · prototype

```
bool onnx::AttributeProto::has_i() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288101)

Комментарий исходника

```
optional int64 i = 3;
```

<a id="sym-286425"></a>

## onnx::AttributeProto::_internal_has_i

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 739 · prototype

```
bool onnx::AttributeProto::_internal_has_i() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288100)

<a id="sym-286426"></a>

## onnx::AttributeProto::clear_i

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 741 · prototype

```
void onnx::AttributeProto::clear_i()
```

[Разбор связанной реализации](symbols-0289.md#sym-288102)

<a id="sym-286427"></a>

## onnx::AttributeProto::i

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 742 · prototype

```
int64_t onnx::AttributeProto::i() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288104)

<a id="sym-286428"></a>

## onnx::AttributeProto::set_i

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 743 · prototype

```
void onnx::AttributeProto::set_i(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288106)

<a id="sym-286429"></a>

## onnx::AttributeProto::_internal_i

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 745 · prototype

```
int64_t onnx::AttributeProto::_internal_i() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288103)

<a id="sym-286430"></a>

## onnx::AttributeProto::_internal_set_i

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 746 · prototype

```
void onnx::AttributeProto::_internal_set_i(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288105)

<a id="sym-286431"></a>

## onnx::AttributeProto::has_f

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 750 · prototype

```
bool onnx::AttributeProto::has_f() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288094)

Комментарий исходника

```
optional float f = 2;
```

<a id="sym-286432"></a>

## onnx::AttributeProto::_internal_has_f

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 752 · prototype

```
bool onnx::AttributeProto::_internal_has_f() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288093)

<a id="sym-286433"></a>

## onnx::AttributeProto::clear_f

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 754 · prototype

```
void onnx::AttributeProto::clear_f()
```

[Разбор связанной реализации](symbols-0289.md#sym-288095)

<a id="sym-286434"></a>

## onnx::AttributeProto::f

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 755 · prototype

```
float onnx::AttributeProto::f() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288097)

<a id="sym-286435"></a>

## onnx::AttributeProto::set_f

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 756 · prototype

```
void onnx::AttributeProto::set_f(float value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288099)

<a id="sym-286436"></a>

## onnx::AttributeProto::_internal_f

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 758 · prototype

```
float onnx::AttributeProto::_internal_f() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288096)

<a id="sym-286437"></a>

## onnx::AttributeProto::_internal_set_f

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 759 · prototype

```
void onnx::AttributeProto::_internal_set_f(float value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288098)

<a id="sym-286438"></a>

## onnx::AttributeProto::has_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 763 · prototype

```
bool onnx::AttributeProto::has_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288087)

Комментарий исходника

```
optional .onnx.AttributeProto.AttributeType type = 20;
```

<a id="sym-286439"></a>

## onnx::AttributeProto::_internal_has_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 765 · prototype

```
bool onnx::AttributeProto::_internal_has_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288086)

<a id="sym-286440"></a>

## onnx::AttributeProto::clear_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 767 · prototype

```
void onnx::AttributeProto::clear_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288088)

<a id="sym-286441"></a>

## onnx::AttributeProto::type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 768 · prototype

```
::onnx::AttributeProto_AttributeType onnx::AttributeProto::type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288090)

<a id="sym-286442"></a>

## onnx::AttributeProto::set_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 769 · prototype

```
void onnx::AttributeProto::set_type(::onnx::AttributeProto_AttributeType value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288092)

<a id="sym-286443"></a>

## onnx::AttributeProto::_internal_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 771 · prototype

```
::onnx::AttributeProto_AttributeType onnx::AttributeProto::_internal_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288089)

<a id="sym-286444"></a>

## onnx::AttributeProto::_internal_set_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 772 · prototype

```
void onnx::AttributeProto::_internal_set_type(::onnx::AttributeProto_AttributeType value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288091)

<a id="sym-286445"></a>

## onnx::ValueInfoProto::ValueInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 809 · function

```
onnx::ValueInfoProto::ValueInfoProto()
```

AST · строки 809–809

```
809 Инициализирует — : ValueInfoProto(nullptr)
809 Пустое тело функции.
```

<a id="sym-286446"></a>

## onnx::ValueInfoProto::ValueInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 811 · prototype

```
PROTOBUF_CONSTEXPR onnx::ValueInfoProto::ValueInfoProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286447"></a>

## onnx::ValueInfoProto::ValueInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 813 · prototype

```
onnx::ValueInfoProto::ValueInfoProto(const ValueInfoProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286448"></a>

## onnx::ValueInfoProto::ValueInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 814 · function

```
onnx::ValueInfoProto::ValueInfoProto(ValueInfoProto && from)
```

AST · строки 814–817

```
815 Инициализирует — : ValueInfoProto()
816 Записывает в *this значение ::std::move(from)
```

<a id="sym-286449"></a>

## onnx::ValueInfoProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 819 · function

```
ValueInfoProto & onnx::ValueInfoProto::operator =(const ValueInfoProto & from)
```

Границы Ctags · строки 819–822

```
820 Вызывает CopyFrom(from)
821 Возвращает *this
```

<a id="sym-286450"></a>

## onnx::ValueInfoProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 823 · function

```
ValueInfoProto & onnx::ValueInfoProto::operator =(ValueInfoProto && from)
```

Границы Ctags с фрагментами · строки 823–835

```
824 Если (this == &from)
824   Возвращает *this
825 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
830   Вызывает InternalSwap(&from)
831 Иначе
832   Вызывает CopyFrom(from)
834 Возвращает *this
```

<a id="sym-286451"></a>

## onnx::ValueInfoProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 837 · function

```
const std::string & onnx::ValueInfoProto::unknown_fields() const
```

Границы Ctags · строки 837–839

```
838 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286452"></a>

## onnx::ValueInfoProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 840 · function

```
std::string * onnx::ValueInfoProto::mutable_unknown_fields()
```

AST · строки 840–842

```
841 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286453"></a>

## onnx::ValueInfoProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 844 · function

```
const ValueInfoProto & onnx::ValueInfoProto::default_instance()
```

Границы Ctags · строки 844–846

```
845 Возвращает *internal_default_instance()
```

<a id="sym-286454"></a>

## onnx::ValueInfoProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 847 · function

```
const ValueInfoProto * onnx::ValueInfoProto::internal_default_instance()
```

AST · строки 847–850

```
848 Возвращает reinterpret_cast<const ValueInfoProto*>( &_ValueInfoProto_default_instance_)
```

<a id="sym-286455"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 854 · function

```
void onnx::swap(ValueInfoProto & a,ValueInfoProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 854–856

```
855 Вызывает a.Swap(&b)
```

<a id="sym-286456"></a>

## onnx::ValueInfoProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 857 · function

```
void onnx::ValueInfoProto::Swap(ValueInfoProto * other)
```

Текст тела в диапазоне Ctags · строки 857–869

```
858 Условие в исходнике — if (other == this) return;
859 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
860 Условие в исходнике — if (GetOwningArena() != nullptr &&
861 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
862 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
863 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
864 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
865 Строка реализации — InternalSwap(other);
866 Строка реализации — } else {
867 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286457"></a>

## onnx::ValueInfoProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 870 · function

```
void onnx::ValueInfoProto::UnsafeArenaSwap(ValueInfoProto * other)
```

AST · строки 870–874

```
871 Если (other == this)
871   Завершает вызов без значения
872 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
873 Вызывает InternalSwap(other)
```

<a id="sym-286458"></a>

## onnx::ValueInfoProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 878 · function

```
ValueInfoProto * onnx::ValueInfoProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 878–880

```
879 Возвращает CreateMaybeMessage<ValueInfoProto>(arena)
```

<a id="sym-286459"></a>

## onnx::ValueInfoProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 881 · prototype

```
void onnx::ValueInfoProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286460"></a>

## onnx::ValueInfoProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 882 · prototype

```
void onnx::ValueInfoProto::CopyFrom(const ValueInfoProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 820](symbols-0287.md#sym-286449) · [строка 832](symbols-0287.md#sym-286450)

<a id="sym-286461"></a>

## onnx::ValueInfoProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 883 · prototype

```
void onnx::ValueInfoProto::MergeFrom(const ValueInfoProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286462"></a>

## onnx::ValueInfoProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 884 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::ValueInfoProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286463"></a>

## onnx::ValueInfoProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 885 · prototype

```
bool onnx::ValueInfoProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286464"></a>

## onnx::ValueInfoProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 887 · prototype

```
size_t onnx::ValueInfoProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286465"></a>

## onnx::ValueInfoProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 888 · prototype

```
const char * onnx::ValueInfoProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286466"></a>

## onnx::ValueInfoProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 889 · prototype

```
uint8_t * onnx::ValueInfoProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286467"></a>

## onnx::ValueInfoProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 891 · function

```
int onnx::ValueInfoProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает _cached_size_.Get()
```

<a id="sym-286468"></a>

## onnx::ValueInfoProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 894 · prototype

```
void onnx::ValueInfoProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286469"></a>

## onnx::ValueInfoProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 895 · prototype

```
void onnx::ValueInfoProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286470"></a>

## onnx::ValueInfoProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 896 · prototype

```
void onnx::ValueInfoProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286471"></a>

## onnx::ValueInfoProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 897 · prototype

```
void onnx::ValueInfoProto::InternalSwap(ValueInfoProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 830](symbols-0287.md#sym-286450) · [строка 873](symbols-0287.md#sym-286457)

<a id="sym-286472"></a>

## onnx::ValueInfoProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 901 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::ValueInfoProto::FullMessageName()
```

AST · строки 901–903

```
902 Возвращает "onnx.ValueInfoProto"
```

<a id="sym-286473"></a>

## onnx::ValueInfoProto::ValueInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 905 · prototype

```
onnx::ValueInfoProto::ValueInfoProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286474"></a>

## onnx::ValueInfoProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 909 · prototype

```
std::string onnx::ValueInfoProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286475"></a>

## onnx::ValueInfoProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 921 · prototype

```
bool onnx::ValueInfoProto::has_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288245)

Комментарий исходника

```
optional string name = 1;
```

<a id="sym-286476"></a>

## onnx::ValueInfoProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 923 · prototype

```
bool onnx::ValueInfoProto::_internal_has_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288244)

<a id="sym-286477"></a>

## onnx::ValueInfoProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 925 · prototype

```
void onnx::ValueInfoProto::clear_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288246)

<a id="sym-286478"></a>

## onnx::ValueInfoProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 926 · prototype

```
const std::string & onnx::ValueInfoProto::name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288247)

<a id="sym-286479"></a>

## onnx::ValueInfoProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 928 · prototype

```
void onnx::ValueInfoProto::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286480"></a>

## onnx::ValueInfoProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 929 · prototype

```
std::string * onnx::ValueInfoProto::mutable_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288249)

<a id="sym-286481"></a>

## onnx::ValueInfoProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 930 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::ValueInfoProto::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-286482"></a>

## onnx::ValueInfoProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 931 · prototype

```
void onnx::ValueInfoProto::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0289.md#sym-288254)

<a id="sym-286483"></a>

## onnx::ValueInfoProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 933 · prototype

```
const std::string & onnx::ValueInfoProto::_internal_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288250)

<a id="sym-286484"></a>

## onnx::ValueInfoProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 934 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::ValueInfoProto::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286485"></a>

## onnx::ValueInfoProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 935 · prototype

```
std::string * onnx::ValueInfoProto::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288252)

<a id="sym-286486"></a>

## onnx::ValueInfoProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 939 · prototype

```
bool onnx::ValueInfoProto::has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288267)

Комментарий исходника

```
optional string doc_string = 3;
```

<a id="sym-286487"></a>

## onnx::ValueInfoProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 941 · prototype

```
bool onnx::ValueInfoProto::_internal_has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288266)

<a id="sym-286488"></a>

## onnx::ValueInfoProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 943 · prototype

```
void onnx::ValueInfoProto::clear_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288268)

<a id="sym-286489"></a>

## onnx::ValueInfoProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 944 · prototype

```
const std::string & onnx::ValueInfoProto::doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288269)

<a id="sym-286490"></a>

## onnx::ValueInfoProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 946 · prototype

```
void onnx::ValueInfoProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286491"></a>

## onnx::ValueInfoProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 947 · prototype

```
std::string * onnx::ValueInfoProto::mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288271)

<a id="sym-286492"></a>

## onnx::ValueInfoProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 948 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::ValueInfoProto::release_doc_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-286493"></a>

## onnx::ValueInfoProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 949 · prototype

```
void onnx::ValueInfoProto::set_allocated_doc_string(std::string * doc_string)
```

[Разбор связанной реализации](symbols-0289.md#sym-288276)

<a id="sym-286494"></a>

## onnx::ValueInfoProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 951 · prototype

```
const std::string & onnx::ValueInfoProto::_internal_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288272)

<a id="sym-286495"></a>

## onnx::ValueInfoProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 952 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::ValueInfoProto::_internal_set_doc_string(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286496"></a>

## onnx::ValueInfoProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 953 · prototype

```
std::string * onnx::ValueInfoProto::_internal_mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288274)

<a id="sym-286497"></a>

## onnx::ValueInfoProto::has_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 957 · prototype

```
bool onnx::ValueInfoProto::has_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288256)

Комментарий исходника

```
optional .onnx.TypeProto type = 2;
```

<a id="sym-286498"></a>

## onnx::ValueInfoProto::_internal_has_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 959 · prototype

```
bool onnx::ValueInfoProto::_internal_has_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288255)

<a id="sym-286499"></a>

## onnx::ValueInfoProto::clear_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 961 · prototype

```
void onnx::ValueInfoProto::clear_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288257)

<a id="sym-286500"></a>

## onnx::ValueInfoProto::type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 962 · prototype

```
const::onnx::TypeProto & onnx::ValueInfoProto::type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288259)

<a id="sym-286501"></a>

## onnx::ValueInfoProto::release_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 963 · prototype

```
PROTOBUF_NODISCARD::onnx::TypeProto * onnx::ValueInfoProto::release_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-286502"></a>

## onnx::ValueInfoProto::mutable_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 964 · prototype

```
::onnx::TypeProto * onnx::ValueInfoProto::mutable_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288264)

<a id="sym-286503"></a>

## onnx::ValueInfoProto::set_allocated_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 965 · prototype

```
void onnx::ValueInfoProto::set_allocated_type(::onnx::TypeProto * type)
```

[Разбор связанной реализации](symbols-0289.md#sym-288265)

<a id="sym-286504"></a>

## onnx::ValueInfoProto::_internal_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 967 · prototype

```
const::onnx::TypeProto & onnx::ValueInfoProto::_internal_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288258)

<a id="sym-286505"></a>

## onnx::ValueInfoProto::_internal_mutable_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 968 · prototype

```
::onnx::TypeProto * onnx::ValueInfoProto::_internal_mutable_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288263)

<a id="sym-286506"></a>

## onnx::ValueInfoProto::unsafe_arena_set_allocated_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 970 · prototype

```
void onnx::ValueInfoProto::unsafe_arena_set_allocated_type(::onnx::TypeProto * type)
```

[Разбор связанной реализации](symbols-0289.md#sym-288260)

<a id="sym-286507"></a>

## onnx::ValueInfoProto::unsafe_arena_release_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 972 · prototype

```
::onnx::TypeProto * onnx::ValueInfoProto::unsafe_arena_release_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288262)

<a id="sym-286508"></a>

## onnx::NodeProto::NodeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 993 · function

```
onnx::NodeProto::NodeProto()
```

AST · строки 993–993

```
993 Инициализирует — : NodeProto(nullptr)
993 Пустое тело функции.
```

<a id="sym-286509"></a>

## onnx::NodeProto::NodeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 995 · prototype

```
PROTOBUF_CONSTEXPR onnx::NodeProto::NodeProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286510"></a>

## onnx::NodeProto::NodeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 997 · prototype

```
onnx::NodeProto::NodeProto(const NodeProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286511"></a>

## onnx::NodeProto::NodeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 998 · function

```
onnx::NodeProto::NodeProto(NodeProto && from)
```

AST · строки 998–1001

```
999 Инициализирует — : NodeProto()
1000 Записывает в *this значение ::std::move(from)
```

<a id="sym-286512"></a>

## onnx::NodeProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1003 · function

```
NodeProto & onnx::NodeProto::operator =(const NodeProto & from)
```

Границы Ctags · строки 1003–1006

```
1004 Вызывает CopyFrom(from)
1005 Возвращает *this
```

<a id="sym-286513"></a>

## onnx::NodeProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1007 · function

```
NodeProto & onnx::NodeProto::operator =(NodeProto && from)
```

Границы Ctags с фрагментами · строки 1007–1019

```
1008 Если (this == &from)
1008   Возвращает *this
1009 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1014   Вызывает InternalSwap(&from)
1015 Иначе
1016   Вызывает CopyFrom(from)
1018 Возвращает *this
```

<a id="sym-286514"></a>

## onnx::NodeProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1021 · function

```
const std::string & onnx::NodeProto::unknown_fields() const
```

Границы Ctags · строки 1021–1023

```
1022 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286515"></a>

## onnx::NodeProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1024 · function

```
std::string * onnx::NodeProto::mutable_unknown_fields()
```

AST · строки 1024–1026

```
1025 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286516"></a>

## onnx::NodeProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1028 · function

```
const NodeProto & onnx::NodeProto::default_instance()
```

Границы Ctags · строки 1028–1030

```
1029 Возвращает *internal_default_instance()
```

<a id="sym-286517"></a>

## onnx::NodeProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1031 · function

```
const NodeProto * onnx::NodeProto::internal_default_instance()
```

AST · строки 1031–1034

```
1032 Возвращает reinterpret_cast<const NodeProto*>( &_NodeProto_default_instance_)
```

<a id="sym-286518"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1038 · function

```
void onnx::swap(NodeProto & a,NodeProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1038–1040

```
1039 Вызывает a.Swap(&b)
```

<a id="sym-286519"></a>

## onnx::NodeProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1041 · function

```
void onnx::NodeProto::Swap(NodeProto * other)
```

Текст тела в диапазоне Ctags · строки 1041–1053

```
1042 Условие в исходнике — if (other == this) return;
1043 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1044 Условие в исходнике — if (GetOwningArena() != nullptr &&
1045 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1046 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1047 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1048 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1049 Строка реализации — InternalSwap(other);
1050 Строка реализации — } else {
1051 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286520"></a>

## onnx::NodeProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1054 · function

```
void onnx::NodeProto::UnsafeArenaSwap(NodeProto * other)
```

AST · строки 1054–1058

```
1055 Если (other == this)
1055   Завершает вызов без значения
1056 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1057 Вызывает InternalSwap(other)
```

<a id="sym-286521"></a>

## onnx::NodeProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1062 · function

```
NodeProto * onnx::NodeProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1062–1064

```
1063 Возвращает CreateMaybeMessage<NodeProto>(arena)
```

<a id="sym-286522"></a>

## onnx::NodeProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1065 · prototype

```
void onnx::NodeProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286523"></a>

## onnx::NodeProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1066 · prototype

```
void onnx::NodeProto::CopyFrom(const NodeProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1004](symbols-0287.md#sym-286512) · [строка 1016](symbols-0287.md#sym-286513)

<a id="sym-286524"></a>

## onnx::NodeProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1067 · prototype

```
void onnx::NodeProto::MergeFrom(const NodeProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286525"></a>

## onnx::NodeProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1068 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::NodeProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286526"></a>

## onnx::NodeProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1069 · prototype

```
bool onnx::NodeProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286527"></a>

## onnx::NodeProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1071 · prototype

```
size_t onnx::NodeProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286528"></a>

## onnx::NodeProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1072 · prototype

```
const char * onnx::NodeProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286529"></a>

## onnx::NodeProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1073 · prototype

```
uint8_t * onnx::NodeProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286530"></a>

## onnx::NodeProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1075 · function

```
int onnx::NodeProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1075

```
1075 Возвращает _cached_size_.Get()
```

<a id="sym-286531"></a>

## onnx::NodeProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1078 · prototype

```
void onnx::NodeProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286532"></a>

## onnx::NodeProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1079 · prototype

```
void onnx::NodeProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286533"></a>

## onnx::NodeProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1080 · prototype

```
void onnx::NodeProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286534"></a>

## onnx::NodeProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1081 · prototype

```
void onnx::NodeProto::InternalSwap(NodeProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1014](symbols-0287.md#sym-286513) · [строка 1057](symbols-0287.md#sym-286520)

<a id="sym-286535"></a>

## onnx::NodeProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1085 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::NodeProto::FullMessageName()
```

AST · строки 1085–1087

```
1086 Возвращает "onnx.NodeProto"
```

<a id="sym-286536"></a>

## onnx::NodeProto::NodeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1089 · prototype

```
onnx::NodeProto::NodeProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286537"></a>

## onnx::NodeProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1093 · prototype

```
std::string onnx::NodeProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286538"></a>

## onnx::NodeProto::input_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1109 · prototype

```
int onnx::NodeProto::input_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288278)

Комментарий исходника

```
repeated string input = 1;
```

<a id="sym-286539"></a>

## onnx::NodeProto::_internal_input_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1111 · prototype

```
int onnx::NodeProto::_internal_input_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288277)

<a id="sym-286540"></a>

## onnx::NodeProto::clear_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1113 · prototype

```
void onnx::NodeProto::clear_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288279)

<a id="sym-286541"></a>

## onnx::NodeProto::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1114 · prototype

```
const std::string & onnx::NodeProto::input(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288282)

<a id="sym-286542"></a>

## onnx::NodeProto::mutable_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1115 · prototype

```
std::string * onnx::NodeProto::mutable_input(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288283)

<a id="sym-286543"></a>

## onnx::NodeProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1116 · prototype

```
void onnx::NodeProto::set_input(int index,const std::string & value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288284)

<a id="sym-286544"></a>

## onnx::NodeProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1117 · prototype

```
void onnx::NodeProto::set_input(int index,std::string && value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288285)

<a id="sym-286545"></a>

## onnx::NodeProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1118 · prototype

```
void onnx::NodeProto::set_input(int index,const char * value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288286)

<a id="sym-286546"></a>

## onnx::NodeProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1119 · prototype

```
void onnx::NodeProto::set_input(int index,const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0289.md#sym-288287)

<a id="sym-286547"></a>

## onnx::NodeProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1120 · prototype

```
std::string * onnx::NodeProto::add_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288280)

<a id="sym-286548"></a>

## onnx::NodeProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1121 · prototype

```
void onnx::NodeProto::add_input(const std::string & value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288289)

<a id="sym-286549"></a>

## onnx::NodeProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1122 · prototype

```
void onnx::NodeProto::add_input(std::string && value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288290)

<a id="sym-286550"></a>

## onnx::NodeProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1123 · prototype

```
void onnx::NodeProto::add_input(const char * value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288291)

<a id="sym-286551"></a>

## onnx::NodeProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1124 · prototype

```
void onnx::NodeProto::add_input(const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0289.md#sym-288292)

<a id="sym-286552"></a>

## onnx::NodeProto::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1125 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::NodeProto::input() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288293)

<a id="sym-286553"></a>

## onnx::NodeProto::mutable_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1126 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::NodeProto::mutable_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288294)

<a id="sym-286554"></a>

## onnx::NodeProto::_internal_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1128 · prototype

```
const std::string & onnx::NodeProto::_internal_input(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288281)

<a id="sym-286555"></a>

## onnx::NodeProto::_internal_add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1129 · prototype

```
std::string * onnx::NodeProto::_internal_add_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288288)

<a id="sym-286556"></a>

## onnx::NodeProto::output_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1133 · prototype

```
int onnx::NodeProto::output_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288296)

Комментарий исходника

```
repeated string output = 2;
```

<a id="sym-286557"></a>

## onnx::NodeProto::_internal_output_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1135 · prototype

```
int onnx::NodeProto::_internal_output_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288295)

<a id="sym-286558"></a>

## onnx::NodeProto::clear_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1137 · prototype

```
void onnx::NodeProto::clear_output()
```

[Разбор связанной реализации](symbols-0289.md#sym-288297)

<a id="sym-286559"></a>

## onnx::NodeProto::output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1138 · prototype

```
const std::string & onnx::NodeProto::output(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288300)

<a id="sym-286560"></a>

## onnx::NodeProto::mutable_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1139 · prototype

```
std::string * onnx::NodeProto::mutable_output(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288301)

<a id="sym-286561"></a>

## onnx::NodeProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1140 · prototype

```
void onnx::NodeProto::set_output(int index,const std::string & value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288302)

<a id="sym-286562"></a>

## onnx::NodeProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1141 · prototype

```
void onnx::NodeProto::set_output(int index,std::string && value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288303)

<a id="sym-286563"></a>

## onnx::NodeProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1142 · prototype

```
void onnx::NodeProto::set_output(int index,const char * value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288304)

<a id="sym-286564"></a>

## onnx::NodeProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1143 · prototype

```
void onnx::NodeProto::set_output(int index,const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0289.md#sym-288305)

<a id="sym-286565"></a>

## onnx::NodeProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1144 · prototype

```
std::string * onnx::NodeProto::add_output()
```

[Разбор связанной реализации](symbols-0289.md#sym-288298)

<a id="sym-286566"></a>

## onnx::NodeProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1145 · prototype

```
void onnx::NodeProto::add_output(const std::string & value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288307)

<a id="sym-286567"></a>

## onnx::NodeProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1146 · prototype

```
void onnx::NodeProto::add_output(std::string && value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288308)

<a id="sym-286568"></a>

## onnx::NodeProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1147 · prototype

```
void onnx::NodeProto::add_output(const char * value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288309)

<a id="sym-286569"></a>

## onnx::NodeProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1148 · prototype

```
void onnx::NodeProto::add_output(const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0289.md#sym-288310)

<a id="sym-286570"></a>

## onnx::NodeProto::output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1149 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::NodeProto::output() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288311)

<a id="sym-286571"></a>

## onnx::NodeProto::mutable_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1150 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::NodeProto::mutable_output()
```

[Разбор связанной реализации](symbols-0289.md#sym-288312)

<a id="sym-286572"></a>

## onnx::NodeProto::_internal_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1152 · prototype

```
const std::string & onnx::NodeProto::_internal_output(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288299)

<a id="sym-286573"></a>

## onnx::NodeProto::_internal_add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1153 · prototype

```
std::string * onnx::NodeProto::_internal_add_output()
```

[Разбор связанной реализации](symbols-0289.md#sym-288306)

<a id="sym-286574"></a>

## onnx::NodeProto::attribute_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1157 · prototype

```
int onnx::NodeProto::attribute_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288347)

Комментарий исходника

```
repeated .onnx.AttributeProto attribute = 5;
```

<a id="sym-286575"></a>

## onnx::NodeProto::_internal_attribute_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1159 · prototype

```
int onnx::NodeProto::_internal_attribute_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288346)

<a id="sym-286576"></a>

## onnx::NodeProto::clear_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1161 · prototype

```
void onnx::NodeProto::clear_attribute()
```

[Разбор связанной реализации](symbols-0289.md#sym-288348)

<a id="sym-286577"></a>

## onnx::NodeProto::mutable_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1162 · prototype

```
::onnx::AttributeProto * onnx::NodeProto::mutable_attribute(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288349)

<a id="sym-286578"></a>

## onnx::NodeProto::mutable_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1164 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::AttributeProto> * onnx::NodeProto::mutable_attribute()
```

[Разбор связанной реализации](symbols-0289.md#sym-288350)

<a id="sym-286579"></a>

## onnx::NodeProto::_internal_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1166 · prototype

```
const::onnx::AttributeProto & onnx::NodeProto::_internal_attribute(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288351)

<a id="sym-286580"></a>

## onnx::NodeProto::_internal_add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1167 · prototype

```
::onnx::AttributeProto * onnx::NodeProto::_internal_add_attribute()
```

[Разбор связанной реализации](symbols-0289.md#sym-288353)

<a id="sym-286581"></a>

## onnx::NodeProto::attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1169 · prototype

```
const::onnx::AttributeProto & onnx::NodeProto::attribute(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288352)

<a id="sym-286582"></a>

## onnx::NodeProto::add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1170 · prototype

```
::onnx::AttributeProto * onnx::NodeProto::add_attribute()
```

[Разбор связанной реализации](symbols-0289.md#sym-288354)

<a id="sym-286583"></a>

## onnx::NodeProto::attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1172 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::AttributeProto> & onnx::NodeProto::attribute() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288355)

<a id="sym-286584"></a>

## onnx::NodeProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1175 · prototype

```
bool onnx::NodeProto::has_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288314)

Комментарий исходника

```
optional string name = 3;
```

<a id="sym-286585"></a>

## onnx::NodeProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1177 · prototype

```
bool onnx::NodeProto::_internal_has_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288313)

<a id="sym-286586"></a>

## onnx::NodeProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1179 · prototype

```
void onnx::NodeProto::clear_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288315)

<a id="sym-286587"></a>

## onnx::NodeProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1180 · prototype

```
const std::string & onnx::NodeProto::name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288316)

<a id="sym-286588"></a>

## onnx::NodeProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1182 · prototype

```
void onnx::NodeProto::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286589"></a>

## onnx::NodeProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1183 · prototype

```
std::string * onnx::NodeProto::mutable_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288318)

<a id="sym-286590"></a>

## onnx::NodeProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1184 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::NodeProto::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-286591"></a>

## onnx::NodeProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1185 · prototype

```
void onnx::NodeProto::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0289.md#sym-288323)

<a id="sym-286592"></a>

## onnx::NodeProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1187 · prototype

```
const std::string & onnx::NodeProto::_internal_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288319)

<a id="sym-286593"></a>

## onnx::NodeProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1188 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::NodeProto::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286594"></a>

## onnx::NodeProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1189 · prototype

```
std::string * onnx::NodeProto::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288321)

<a id="sym-286595"></a>

## onnx::NodeProto::has_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1193 · prototype

```
bool onnx::NodeProto::has_op_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288325)

Комментарий исходника

```
optional string op_type = 4;
```

<a id="sym-286596"></a>

## onnx::NodeProto::_internal_has_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1195 · prototype

```
bool onnx::NodeProto::_internal_has_op_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288324)

<a id="sym-286597"></a>

## onnx::NodeProto::clear_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1197 · prototype

```
void onnx::NodeProto::clear_op_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288326)

<a id="sym-286598"></a>

## onnx::NodeProto::op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1198 · prototype

```
const std::string & onnx::NodeProto::op_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288327)

<a id="sym-286599"></a>

## onnx::NodeProto::set_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1200 · prototype

```
void onnx::NodeProto::set_op_type(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286600"></a>

## onnx::NodeProto::mutable_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1201 · prototype

```
std::string * onnx::NodeProto::mutable_op_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288329)

<a id="sym-286601"></a>

## onnx::NodeProto::release_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1202 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::NodeProto::release_op_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-286602"></a>

## onnx::NodeProto::set_allocated_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1203 · prototype

```
void onnx::NodeProto::set_allocated_op_type(std::string * op_type)
```

[Разбор связанной реализации](symbols-0289.md#sym-288334)

<a id="sym-286603"></a>

## onnx::NodeProto::_internal_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1205 · prototype

```
const std::string & onnx::NodeProto::_internal_op_type() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288330)

<a id="sym-286604"></a>

## onnx::NodeProto::_internal_set_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1206 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::NodeProto::_internal_set_op_type(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286605"></a>

## onnx::NodeProto::_internal_mutable_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1207 · prototype

```
std::string * onnx::NodeProto::_internal_mutable_op_type()
```

[Разбор связанной реализации](symbols-0289.md#sym-288332)

<a id="sym-286606"></a>

## onnx::NodeProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1211 · prototype

```
bool onnx::NodeProto::has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288357)

Комментарий исходника

```
optional string doc_string = 6;
```

<a id="sym-286607"></a>

## onnx::NodeProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1213 · prototype

```
bool onnx::NodeProto::_internal_has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288356)

<a id="sym-286608"></a>

## onnx::NodeProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1215 · prototype

```
void onnx::NodeProto::clear_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288358)

<a id="sym-286609"></a>

## onnx::NodeProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1216 · prototype

```
const std::string & onnx::NodeProto::doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288359)

<a id="sym-286610"></a>

## onnx::NodeProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1218 · prototype

```
void onnx::NodeProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286611"></a>

## onnx::NodeProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1219 · prototype

```
std::string * onnx::NodeProto::mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288361)

<a id="sym-286612"></a>

## onnx::NodeProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1220 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::NodeProto::release_doc_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-286613"></a>

## onnx::NodeProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1221 · prototype

```
void onnx::NodeProto::set_allocated_doc_string(std::string * doc_string)
```

[Разбор связанной реализации](symbols-0289.md#sym-288366)

<a id="sym-286614"></a>

## onnx::NodeProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1223 · prototype

```
const std::string & onnx::NodeProto::_internal_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288362)

<a id="sym-286615"></a>

## onnx::NodeProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1224 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::NodeProto::_internal_set_doc_string(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286616"></a>

## onnx::NodeProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1225 · prototype

```
std::string * onnx::NodeProto::_internal_mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288364)

<a id="sym-286617"></a>

## onnx::NodeProto::has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1229 · prototype

```
bool onnx::NodeProto::has_domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288336)

Комментарий исходника

```
optional string domain = 7;
```

<a id="sym-286618"></a>

## onnx::NodeProto::_internal_has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1231 · prototype

```
bool onnx::NodeProto::_internal_has_domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288335)

<a id="sym-286619"></a>

## onnx::NodeProto::clear_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1233 · prototype

```
void onnx::NodeProto::clear_domain()
```

[Разбор связанной реализации](symbols-0289.md#sym-288337)

<a id="sym-286620"></a>

## onnx::NodeProto::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1234 · prototype

```
const std::string & onnx::NodeProto::domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288338)

<a id="sym-286621"></a>

## onnx::NodeProto::set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1236 · prototype

```
void onnx::NodeProto::set_domain(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286622"></a>

## onnx::NodeProto::mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1237 · prototype

```
std::string * onnx::NodeProto::mutable_domain()
```

[Разбор связанной реализации](symbols-0289.md#sym-288340)

<a id="sym-286623"></a>

## onnx::NodeProto::release_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1238 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::NodeProto::release_domain()
```

Реализация для этой записи пока не установлена.

<a id="sym-286624"></a>

## onnx::NodeProto::set_allocated_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1239 · prototype

```
void onnx::NodeProto::set_allocated_domain(std::string * domain)
```

[Разбор связанной реализации](symbols-0289.md#sym-288345)

<a id="sym-286625"></a>

## onnx::NodeProto::_internal_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1241 · prototype

```
const std::string & onnx::NodeProto::_internal_domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288341)

<a id="sym-286626"></a>

## onnx::NodeProto::_internal_set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1242 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::NodeProto::_internal_set_domain(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286627"></a>

## onnx::NodeProto::_internal_mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1243 · prototype

```
std::string * onnx::NodeProto::_internal_mutable_domain()
```

[Разбор связанной реализации](symbols-0289.md#sym-288343)

<a id="sym-286628"></a>

## onnx::TrainingInfoProto::TrainingInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1269 · function

```
onnx::TrainingInfoProto::TrainingInfoProto()
```

AST · строки 1269–1269

```
1269 Инициализирует — : TrainingInfoProto(nullptr)
1269 Пустое тело функции.
```

<a id="sym-286629"></a>

## onnx::TrainingInfoProto::TrainingInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1271 · prototype

```
PROTOBUF_CONSTEXPR onnx::TrainingInfoProto::TrainingInfoProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286630"></a>

## onnx::TrainingInfoProto::TrainingInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1273 · prototype

```
onnx::TrainingInfoProto::TrainingInfoProto(const TrainingInfoProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286631"></a>

## onnx::TrainingInfoProto::TrainingInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1274 · function

```
onnx::TrainingInfoProto::TrainingInfoProto(TrainingInfoProto && from)
```

AST · строки 1274–1277

```
1275 Инициализирует — : TrainingInfoProto()
1276 Записывает в *this значение ::std::move(from)
```

<a id="sym-286632"></a>

## onnx::TrainingInfoProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1279 · function

```
TrainingInfoProto & onnx::TrainingInfoProto::operator =(const TrainingInfoProto & from)
```

Границы Ctags · строки 1279–1282

```
1280 Вызывает CopyFrom(from)
1281 Возвращает *this
```

<a id="sym-286633"></a>

## onnx::TrainingInfoProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1283 · function

```
TrainingInfoProto & onnx::TrainingInfoProto::operator =(TrainingInfoProto && from)
```

Границы Ctags с фрагментами · строки 1283–1295

```
1284 Если (this == &from)
1284   Возвращает *this
1285 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1290   Вызывает InternalSwap(&from)
1291 Иначе
1292   Вызывает CopyFrom(from)
1294 Возвращает *this
```

<a id="sym-286634"></a>

## onnx::TrainingInfoProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1297 · function

```
const std::string & onnx::TrainingInfoProto::unknown_fields() const
```

Границы Ctags · строки 1297–1299

```
1298 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286635"></a>

## onnx::TrainingInfoProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1300 · function

```
std::string * onnx::TrainingInfoProto::mutable_unknown_fields()
```

AST · строки 1300–1302

```
1301 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286636"></a>

## onnx::TrainingInfoProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1304 · function

```
const TrainingInfoProto & onnx::TrainingInfoProto::default_instance()
```

Границы Ctags · строки 1304–1306

```
1305 Возвращает *internal_default_instance()
```

<a id="sym-286637"></a>

## onnx::TrainingInfoProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1307 · function

```
const TrainingInfoProto * onnx::TrainingInfoProto::internal_default_instance()
```

AST · строки 1307–1310

```
1308 Возвращает reinterpret_cast<const TrainingInfoProto*>( &_TrainingInfoProto_default_instance_)
```

<a id="sym-286638"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1314 · function

```
void onnx::swap(TrainingInfoProto & a,TrainingInfoProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1314–1316

```
1315 Вызывает a.Swap(&b)
```

<a id="sym-286639"></a>

## onnx::TrainingInfoProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1317 · function

```
void onnx::TrainingInfoProto::Swap(TrainingInfoProto * other)
```

Текст тела в диапазоне Ctags · строки 1317–1329

```
1318 Условие в исходнике — if (other == this) return;
1319 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1320 Условие в исходнике — if (GetOwningArena() != nullptr &&
1321 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1322 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1323 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1324 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1325 Строка реализации — InternalSwap(other);
1326 Строка реализации — } else {
1327 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286640"></a>

## onnx::TrainingInfoProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1330 · function

```
void onnx::TrainingInfoProto::UnsafeArenaSwap(TrainingInfoProto * other)
```

AST · строки 1330–1334

```
1331 Если (other == this)
1331   Завершает вызов без значения
1332 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1333 Вызывает InternalSwap(other)
```

<a id="sym-286641"></a>

## onnx::TrainingInfoProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1338 · function

```
TrainingInfoProto * onnx::TrainingInfoProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1338–1340

```
1339 Возвращает CreateMaybeMessage<TrainingInfoProto>(arena)
```

<a id="sym-286642"></a>

## onnx::TrainingInfoProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1341 · prototype

```
void onnx::TrainingInfoProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286643"></a>

## onnx::TrainingInfoProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1342 · prototype

```
void onnx::TrainingInfoProto::CopyFrom(const TrainingInfoProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1280](symbols-0287.md#sym-286632) · [строка 1292](symbols-0287.md#sym-286633)

<a id="sym-286644"></a>

## onnx::TrainingInfoProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1343 · prototype

```
void onnx::TrainingInfoProto::MergeFrom(const TrainingInfoProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286645"></a>

## onnx::TrainingInfoProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1344 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::TrainingInfoProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286646"></a>

## onnx::TrainingInfoProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1345 · prototype

```
bool onnx::TrainingInfoProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286647"></a>

## onnx::TrainingInfoProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1347 · prototype

```
size_t onnx::TrainingInfoProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286648"></a>

## onnx::TrainingInfoProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1348 · prototype

```
const char * onnx::TrainingInfoProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286649"></a>

## onnx::TrainingInfoProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1349 · prototype

```
uint8_t * onnx::TrainingInfoProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286650"></a>

## onnx::TrainingInfoProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1351 · function

```
int onnx::TrainingInfoProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1351–1351

```
1351 Возвращает _cached_size_.Get()
```

<a id="sym-286651"></a>

## onnx::TrainingInfoProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1354 · prototype

```
void onnx::TrainingInfoProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286652"></a>

## onnx::TrainingInfoProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1355 · prototype

```
void onnx::TrainingInfoProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286653"></a>

## onnx::TrainingInfoProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1356 · prototype

```
void onnx::TrainingInfoProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286654"></a>

## onnx::TrainingInfoProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1357 · prototype

```
void onnx::TrainingInfoProto::InternalSwap(TrainingInfoProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1290](symbols-0287.md#sym-286633) · [строка 1333](symbols-0287.md#sym-286640)

<a id="sym-286655"></a>

## onnx::TrainingInfoProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1361 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::TrainingInfoProto::FullMessageName()
```

AST · строки 1361–1363

```
1362 Возвращает "onnx.TrainingInfoProto"
```

<a id="sym-286656"></a>

## onnx::TrainingInfoProto::TrainingInfoProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1365 · prototype

```
onnx::TrainingInfoProto::TrainingInfoProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286657"></a>

## onnx::TrainingInfoProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1369 · prototype

```
std::string onnx::TrainingInfoProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286658"></a>

## onnx::TrainingInfoProto::initialization_binding_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1382 · prototype

```
int onnx::TrainingInfoProto::initialization_binding_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288390)

Комментарий исходника

```
repeated .onnx.StringStringEntryProto initialization_binding = 3;
```

<a id="sym-286659"></a>

## onnx::TrainingInfoProto::_internal_initialization_binding_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1384 · prototype

```
int onnx::TrainingInfoProto::_internal_initialization_binding_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288389)

<a id="sym-286660"></a>

## onnx::TrainingInfoProto::clear_initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1386 · prototype

```
void onnx::TrainingInfoProto::clear_initialization_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288391)

<a id="sym-286661"></a>

## onnx::TrainingInfoProto::mutable_initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1387 · prototype

```
::onnx::StringStringEntryProto * onnx::TrainingInfoProto::mutable_initialization_binding(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288392)

<a id="sym-286662"></a>

## onnx::TrainingInfoProto::mutable_initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1389 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> * onnx::TrainingInfoProto::mutable_initialization_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288393)

<a id="sym-286663"></a>

## onnx::TrainingInfoProto::_internal_initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1391 · prototype

```
const::onnx::StringStringEntryProto & onnx::TrainingInfoProto::_internal_initialization_binding(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288394)

<a id="sym-286664"></a>

## onnx::TrainingInfoProto::_internal_add_initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1392 · prototype

```
::onnx::StringStringEntryProto * onnx::TrainingInfoProto::_internal_add_initialization_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288396)

<a id="sym-286665"></a>

## onnx::TrainingInfoProto::initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1394 · prototype

```
const::onnx::StringStringEntryProto & onnx::TrainingInfoProto::initialization_binding(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288395)

<a id="sym-286666"></a>

## onnx::TrainingInfoProto::add_initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1395 · prototype

```
::onnx::StringStringEntryProto * onnx::TrainingInfoProto::add_initialization_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288397)

<a id="sym-286667"></a>

## onnx::TrainingInfoProto::initialization_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1397 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> & onnx::TrainingInfoProto::initialization_binding() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288398)

<a id="sym-286668"></a>

## onnx::TrainingInfoProto::update_binding_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1400 · prototype

```
int onnx::TrainingInfoProto::update_binding_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288400)

Комментарий исходника

```
repeated .onnx.StringStringEntryProto update_binding = 4;
```

<a id="sym-286669"></a>

## onnx::TrainingInfoProto::_internal_update_binding_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1402 · prototype

```
int onnx::TrainingInfoProto::_internal_update_binding_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288399)

<a id="sym-286670"></a>

## onnx::TrainingInfoProto::clear_update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1404 · prototype

```
void onnx::TrainingInfoProto::clear_update_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288401)

<a id="sym-286671"></a>

## onnx::TrainingInfoProto::mutable_update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1405 · prototype

```
::onnx::StringStringEntryProto * onnx::TrainingInfoProto::mutable_update_binding(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288402)

<a id="sym-286672"></a>

## onnx::TrainingInfoProto::mutable_update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1407 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> * onnx::TrainingInfoProto::mutable_update_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288403)

<a id="sym-286673"></a>

## onnx::TrainingInfoProto::_internal_update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1409 · prototype

```
const::onnx::StringStringEntryProto & onnx::TrainingInfoProto::_internal_update_binding(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288404)

<a id="sym-286674"></a>

## onnx::TrainingInfoProto::_internal_add_update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1410 · prototype

```
::onnx::StringStringEntryProto * onnx::TrainingInfoProto::_internal_add_update_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288406)

<a id="sym-286675"></a>

## onnx::TrainingInfoProto::update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1412 · prototype

```
const::onnx::StringStringEntryProto & onnx::TrainingInfoProto::update_binding(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288405)

<a id="sym-286676"></a>

## onnx::TrainingInfoProto::add_update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1413 · prototype

```
::onnx::StringStringEntryProto * onnx::TrainingInfoProto::add_update_binding()
```

[Разбор связанной реализации](symbols-0289.md#sym-288407)

<a id="sym-286677"></a>

## onnx::TrainingInfoProto::update_binding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1415 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> & onnx::TrainingInfoProto::update_binding() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288408)

<a id="sym-286678"></a>

## onnx::TrainingInfoProto::has_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1418 · prototype

```
bool onnx::TrainingInfoProto::has_initialization() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288368)

Комментарий исходника

```
optional .onnx.GraphProto initialization = 1;
```

<a id="sym-286679"></a>

## onnx::TrainingInfoProto::_internal_has_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1420 · prototype

```
bool onnx::TrainingInfoProto::_internal_has_initialization() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288367)

<a id="sym-286680"></a>

## onnx::TrainingInfoProto::clear_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1422 · prototype

```
void onnx::TrainingInfoProto::clear_initialization()
```

[Разбор связанной реализации](symbols-0289.md#sym-288369)

<a id="sym-286681"></a>

## onnx::TrainingInfoProto::initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1423 · prototype

```
const::onnx::GraphProto & onnx::TrainingInfoProto::initialization() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288371)

<a id="sym-286682"></a>

## onnx::TrainingInfoProto::release_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1424 · prototype

```
PROTOBUF_NODISCARD::onnx::GraphProto * onnx::TrainingInfoProto::release_initialization()
```

Реализация для этой записи пока не установлена.

<a id="sym-286683"></a>

## onnx::TrainingInfoProto::mutable_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1425 · prototype

```
::onnx::GraphProto * onnx::TrainingInfoProto::mutable_initialization()
```

[Разбор связанной реализации](symbols-0289.md#sym-288376)

<a id="sym-286684"></a>

## onnx::TrainingInfoProto::set_allocated_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1426 · prototype

```
void onnx::TrainingInfoProto::set_allocated_initialization(::onnx::GraphProto * initialization)
```

[Разбор связанной реализации](symbols-0289.md#sym-288377)

<a id="sym-286685"></a>

## onnx::TrainingInfoProto::_internal_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1428 · prototype

```
const::onnx::GraphProto & onnx::TrainingInfoProto::_internal_initialization() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288370)

<a id="sym-286686"></a>

## onnx::TrainingInfoProto::_internal_mutable_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1429 · prototype

```
::onnx::GraphProto * onnx::TrainingInfoProto::_internal_mutable_initialization()
```

[Разбор связанной реализации](symbols-0289.md#sym-288375)

<a id="sym-286687"></a>

## onnx::TrainingInfoProto::unsafe_arena_set_allocated_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1431 · prototype

```
void onnx::TrainingInfoProto::unsafe_arena_set_allocated_initialization(::onnx::GraphProto * initialization)
```

[Разбор связанной реализации](symbols-0289.md#sym-288372)

<a id="sym-286688"></a>

## onnx::TrainingInfoProto::unsafe_arena_release_initialization

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1433 · prototype

```
::onnx::GraphProto * onnx::TrainingInfoProto::unsafe_arena_release_initialization()
```

[Разбор связанной реализации](symbols-0289.md#sym-288374)

<a id="sym-286689"></a>

## onnx::TrainingInfoProto::has_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1436 · prototype

```
bool onnx::TrainingInfoProto::has_algorithm() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288379)

Комментарий исходника

```
optional .onnx.GraphProto algorithm = 2;
```

<a id="sym-286690"></a>

## onnx::TrainingInfoProto::_internal_has_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1438 · prototype

```
bool onnx::TrainingInfoProto::_internal_has_algorithm() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288378)

<a id="sym-286691"></a>

## onnx::TrainingInfoProto::clear_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1440 · prototype

```
void onnx::TrainingInfoProto::clear_algorithm()
```

[Разбор связанной реализации](symbols-0289.md#sym-288380)

<a id="sym-286692"></a>

## onnx::TrainingInfoProto::algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1441 · prototype

```
const::onnx::GraphProto & onnx::TrainingInfoProto::algorithm() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288382)

<a id="sym-286693"></a>

## onnx::TrainingInfoProto::release_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1442 · prototype

```
PROTOBUF_NODISCARD::onnx::GraphProto * onnx::TrainingInfoProto::release_algorithm()
```

Реализация для этой записи пока не установлена.

<a id="sym-286694"></a>

## onnx::TrainingInfoProto::mutable_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1443 · prototype

```
::onnx::GraphProto * onnx::TrainingInfoProto::mutable_algorithm()
```

[Разбор связанной реализации](symbols-0289.md#sym-288387)

<a id="sym-286695"></a>

## onnx::TrainingInfoProto::set_allocated_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1444 · prototype

```
void onnx::TrainingInfoProto::set_allocated_algorithm(::onnx::GraphProto * algorithm)
```

[Разбор связанной реализации](symbols-0289.md#sym-288388)

<a id="sym-286696"></a>

## onnx::TrainingInfoProto::_internal_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1446 · prototype

```
const::onnx::GraphProto & onnx::TrainingInfoProto::_internal_algorithm() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288381)

<a id="sym-286697"></a>

## onnx::TrainingInfoProto::_internal_mutable_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1447 · prototype

```
::onnx::GraphProto * onnx::TrainingInfoProto::_internal_mutable_algorithm()
```

[Разбор связанной реализации](symbols-0289.md#sym-288386)

<a id="sym-286698"></a>

## onnx::TrainingInfoProto::unsafe_arena_set_allocated_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1449 · prototype

```
void onnx::TrainingInfoProto::unsafe_arena_set_allocated_algorithm(::onnx::GraphProto * algorithm)
```

[Разбор связанной реализации](symbols-0289.md#sym-288383)

<a id="sym-286699"></a>

## onnx::TrainingInfoProto::unsafe_arena_release_algorithm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1451 · prototype

```
::onnx::GraphProto * onnx::TrainingInfoProto::unsafe_arena_release_algorithm()
```

[Разбор связанной реализации](symbols-0289.md#sym-288385)

<a id="sym-286700"></a>

## onnx::ModelProto::ModelProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1473 · function

```
onnx::ModelProto::ModelProto()
```

AST · строки 1473–1473

```
1473 Инициализирует — : ModelProto(nullptr)
1473 Пустое тело функции.
```

<a id="sym-286701"></a>

## onnx::ModelProto::ModelProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1475 · prototype

```
PROTOBUF_CONSTEXPR onnx::ModelProto::ModelProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286702"></a>

## onnx::ModelProto::ModelProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1477 · prototype

```
onnx::ModelProto::ModelProto(const ModelProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286703"></a>

## onnx::ModelProto::ModelProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1478 · function

```
onnx::ModelProto::ModelProto(ModelProto && from)
```

AST · строки 1478–1481

```
1479 Инициализирует — : ModelProto()
1480 Записывает в *this значение ::std::move(from)
```

<a id="sym-286704"></a>

## onnx::ModelProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1483 · function

```
ModelProto & onnx::ModelProto::operator =(const ModelProto & from)
```

Границы Ctags · строки 1483–1486

```
1484 Вызывает CopyFrom(from)
1485 Возвращает *this
```

<a id="sym-286705"></a>

## onnx::ModelProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1487 · function

```
ModelProto & onnx::ModelProto::operator =(ModelProto && from)
```

Границы Ctags с фрагментами · строки 1487–1499

```
1488 Если (this == &from)
1488   Возвращает *this
1489 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1494   Вызывает InternalSwap(&from)
1495 Иначе
1496   Вызывает CopyFrom(from)
1498 Возвращает *this
```

<a id="sym-286706"></a>

## onnx::ModelProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1501 · function

```
const std::string & onnx::ModelProto::unknown_fields() const
```

Границы Ctags · строки 1501–1503

```
1502 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286707"></a>

## onnx::ModelProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1504 · function

```
std::string * onnx::ModelProto::mutable_unknown_fields()
```

AST · строки 1504–1506

```
1505 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286708"></a>

## onnx::ModelProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1508 · function

```
const ModelProto & onnx::ModelProto::default_instance()
```

Границы Ctags · строки 1508–1510

```
1509 Возвращает *internal_default_instance()
```

<a id="sym-286709"></a>

## onnx::ModelProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1511 · function

```
const ModelProto * onnx::ModelProto::internal_default_instance()
```

AST · строки 1511–1514

```
1512 Возвращает reinterpret_cast<const ModelProto*>( &_ModelProto_default_instance_)
```

<a id="sym-286710"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1518 · function

```
void onnx::swap(ModelProto & a,ModelProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1520

```
1519 Вызывает a.Swap(&b)
```

<a id="sym-286711"></a>

## onnx::ModelProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1521 · function

```
void onnx::ModelProto::Swap(ModelProto * other)
```

Текст тела в диапазоне Ctags · строки 1521–1533

```
1522 Условие в исходнике — if (other == this) return;
1523 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1524 Условие в исходнике — if (GetOwningArena() != nullptr &&
1525 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1526 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1527 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1528 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1529 Строка реализации — InternalSwap(other);
1530 Строка реализации — } else {
1531 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286712"></a>

## onnx::ModelProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1534 · function

```
void onnx::ModelProto::UnsafeArenaSwap(ModelProto * other)
```

AST · строки 1534–1538

```
1535 Если (other == this)
1535   Завершает вызов без значения
1536 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1537 Вызывает InternalSwap(other)
```

<a id="sym-286713"></a>

## onnx::ModelProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1542 · function

```
ModelProto * onnx::ModelProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1542–1544

```
1543 Возвращает CreateMaybeMessage<ModelProto>(arena)
```

<a id="sym-286714"></a>

## onnx::ModelProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1545 · prototype

```
void onnx::ModelProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286715"></a>

## onnx::ModelProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1546 · prototype

```
void onnx::ModelProto::CopyFrom(const ModelProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1484](symbols-0287.md#sym-286704) · [строка 1496](symbols-0287.md#sym-286705)

<a id="sym-286716"></a>

## onnx::ModelProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1547 · prototype

```
void onnx::ModelProto::MergeFrom(const ModelProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286717"></a>

## onnx::ModelProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1548 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::ModelProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286718"></a>

## onnx::ModelProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1549 · prototype

```
bool onnx::ModelProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286719"></a>

## onnx::ModelProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1551 · prototype

```
size_t onnx::ModelProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286720"></a>

## onnx::ModelProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1552 · prototype

```
const char * onnx::ModelProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286721"></a>

## onnx::ModelProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1553 · prototype

```
uint8_t * onnx::ModelProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286722"></a>

## onnx::ModelProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1555 · function

```
int onnx::ModelProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1555–1555

```
1555 Возвращает _cached_size_.Get()
```

<a id="sym-286723"></a>

## onnx::ModelProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1558 · prototype

```
void onnx::ModelProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286724"></a>

## onnx::ModelProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1559 · prototype

```
void onnx::ModelProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286725"></a>

## onnx::ModelProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1560 · prototype

```
void onnx::ModelProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286726"></a>

## onnx::ModelProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1561 · prototype

```
void onnx::ModelProto::InternalSwap(ModelProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1494](symbols-0287.md#sym-286705) · [строка 1537](symbols-0287.md#sym-286712)

<a id="sym-286727"></a>

## onnx::ModelProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1565 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::ModelProto::FullMessageName()
```

AST · строки 1565–1567

```
1566 Возвращает "onnx.ModelProto"
```

<a id="sym-286728"></a>

## onnx::ModelProto::ModelProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1569 · prototype

```
onnx::ModelProto::ModelProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286729"></a>

## onnx::ModelProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1573 · prototype

```
std::string onnx::ModelProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286730"></a>

## onnx::ModelProto::opset_import_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1593 · prototype

```
int onnx::ModelProto::opset_import_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288417)

Комментарий исходника

```
repeated .onnx.OperatorSetIdProto opset_import = 8;
```

<a id="sym-286731"></a>

## onnx::ModelProto::_internal_opset_import_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1595 · prototype

```
int onnx::ModelProto::_internal_opset_import_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288416)

<a id="sym-286732"></a>

## onnx::ModelProto::clear_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1597 · prototype

```
void onnx::ModelProto::clear_opset_import()
```

[Разбор связанной реализации](symbols-0289.md#sym-288418)

<a id="sym-286733"></a>

## onnx::ModelProto::mutable_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1598 · prototype

```
::onnx::OperatorSetIdProto * onnx::ModelProto::mutable_opset_import(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288419)

<a id="sym-286734"></a>

## onnx::ModelProto::mutable_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1600 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorSetIdProto> * onnx::ModelProto::mutable_opset_import()
```

[Разбор связанной реализации](symbols-0289.md#sym-288420)

<a id="sym-286735"></a>

## onnx::ModelProto::_internal_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1602 · prototype

```
const::onnx::OperatorSetIdProto & onnx::ModelProto::_internal_opset_import(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288421)

<a id="sym-286736"></a>

## onnx::ModelProto::_internal_add_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1603 · prototype

```
::onnx::OperatorSetIdProto * onnx::ModelProto::_internal_add_opset_import()
```

[Разбор связанной реализации](symbols-0289.md#sym-288423)

<a id="sym-286737"></a>

## onnx::ModelProto::opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1605 · prototype

```
const::onnx::OperatorSetIdProto & onnx::ModelProto::opset_import(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288422)

<a id="sym-286738"></a>

## onnx::ModelProto::add_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1606 · prototype

```
::onnx::OperatorSetIdProto * onnx::ModelProto::add_opset_import()
```

[Разбор связанной реализации](symbols-0289.md#sym-288424)

<a id="sym-286739"></a>

## onnx::ModelProto::opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1608 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorSetIdProto> & onnx::ModelProto::opset_import() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288425)

<a id="sym-286740"></a>

## onnx::ModelProto::metadata_props_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1611 · prototype

```
int onnx::ModelProto::metadata_props_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288489)

Комментарий исходника

```
repeated .onnx.StringStringEntryProto metadata_props = 14;
```

<a id="sym-286741"></a>

## onnx::ModelProto::_internal_metadata_props_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1613 · prototype

```
int onnx::ModelProto::_internal_metadata_props_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288488)

<a id="sym-286742"></a>

## onnx::ModelProto::clear_metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1615 · prototype

```
void onnx::ModelProto::clear_metadata_props()
```

[Разбор связанной реализации](symbols-0289.md#sym-288490)

<a id="sym-286743"></a>

## onnx::ModelProto::mutable_metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1616 · prototype

```
::onnx::StringStringEntryProto * onnx::ModelProto::mutable_metadata_props(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288491)

<a id="sym-286744"></a>

## onnx::ModelProto::mutable_metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1618 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> * onnx::ModelProto::mutable_metadata_props()
```

[Разбор связанной реализации](symbols-0289.md#sym-288492)

<a id="sym-286745"></a>

## onnx::ModelProto::_internal_metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1620 · prototype

```
const::onnx::StringStringEntryProto & onnx::ModelProto::_internal_metadata_props(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288493)

<a id="sym-286746"></a>

## onnx::ModelProto::_internal_add_metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1621 · prototype

```
::onnx::StringStringEntryProto * onnx::ModelProto::_internal_add_metadata_props()
```

[Разбор связанной реализации](symbols-0289.md#sym-288495)

<a id="sym-286747"></a>

## onnx::ModelProto::metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1623 · prototype

```
const::onnx::StringStringEntryProto & onnx::ModelProto::metadata_props(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288494)

<a id="sym-286748"></a>

## onnx::ModelProto::add_metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1624 · prototype

```
::onnx::StringStringEntryProto * onnx::ModelProto::add_metadata_props()
```

[Разбор связанной реализации](symbols-0289.md#sym-288496)

<a id="sym-286749"></a>

## onnx::ModelProto::metadata_props

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1626 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> & onnx::ModelProto::metadata_props() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288497)

<a id="sym-286750"></a>

## onnx::ModelProto::training_info_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1629 · prototype

```
int onnx::ModelProto::training_info_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288499)

Комментарий исходника

```
repeated .onnx.TrainingInfoProto training_info = 20;
```

<a id="sym-286751"></a>

## onnx::ModelProto::_internal_training_info_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1631 · prototype

```
int onnx::ModelProto::_internal_training_info_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288498)

<a id="sym-286752"></a>

## onnx::ModelProto::clear_training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1633 · prototype

```
void onnx::ModelProto::clear_training_info()
```

[Разбор связанной реализации](symbols-0289.md#sym-288500)

<a id="sym-286753"></a>

## onnx::ModelProto::mutable_training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1634 · prototype

```
::onnx::TrainingInfoProto * onnx::ModelProto::mutable_training_info(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288501)

<a id="sym-286754"></a>

## onnx::ModelProto::mutable_training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1636 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TrainingInfoProto> * onnx::ModelProto::mutable_training_info()
```

[Разбор связанной реализации](symbols-0289.md#sym-288502)

<a id="sym-286755"></a>

## onnx::ModelProto::_internal_training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1638 · prototype

```
const::onnx::TrainingInfoProto & onnx::ModelProto::_internal_training_info(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288503)

<a id="sym-286756"></a>

## onnx::ModelProto::_internal_add_training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1639 · prototype

```
::onnx::TrainingInfoProto * onnx::ModelProto::_internal_add_training_info()
```

[Разбор связанной реализации](symbols-0289.md#sym-288505)

<a id="sym-286757"></a>

## onnx::ModelProto::training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1641 · prototype

```
const::onnx::TrainingInfoProto & onnx::ModelProto::training_info(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288504)

<a id="sym-286758"></a>

## onnx::ModelProto::add_training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1642 · prototype

```
::onnx::TrainingInfoProto * onnx::ModelProto::add_training_info()
```

[Разбор связанной реализации](symbols-0289.md#sym-288506)

<a id="sym-286759"></a>

## onnx::ModelProto::training_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1644 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TrainingInfoProto> & onnx::ModelProto::training_info() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288507)

<a id="sym-286760"></a>

## onnx::ModelProto::functions_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1647 · prototype

```
int onnx::ModelProto::functions_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288509)

Комментарий исходника

```
repeated .onnx.FunctionProto functions = 25;
```

<a id="sym-286761"></a>

## onnx::ModelProto::_internal_functions_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1649 · prototype

```
int onnx::ModelProto::_internal_functions_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288508)

<a id="sym-286762"></a>

## onnx::ModelProto::clear_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1651 · prototype

```
void onnx::ModelProto::clear_functions()
```

[Разбор связанной реализации](symbols-0289.md#sym-288510)

<a id="sym-286763"></a>

## onnx::ModelProto::mutable_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1652 · prototype

```
::onnx::FunctionProto * onnx::ModelProto::mutable_functions(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288511)

<a id="sym-286764"></a>

## onnx::ModelProto::mutable_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1654 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::FunctionProto> * onnx::ModelProto::mutable_functions()
```

[Разбор связанной реализации](symbols-0289.md#sym-288512)

<a id="sym-286765"></a>

## onnx::ModelProto::_internal_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1656 · prototype

```
const::onnx::FunctionProto & onnx::ModelProto::_internal_functions(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288513)

<a id="sym-286766"></a>

## onnx::ModelProto::_internal_add_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1657 · prototype

```
::onnx::FunctionProto * onnx::ModelProto::_internal_add_functions()
```

[Разбор связанной реализации](symbols-0289.md#sym-288515)

<a id="sym-286767"></a>

## onnx::ModelProto::functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1659 · prototype

```
const::onnx::FunctionProto & onnx::ModelProto::functions(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288514)

<a id="sym-286768"></a>

## onnx::ModelProto::add_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1660 · prototype

```
::onnx::FunctionProto * onnx::ModelProto::add_functions()
```

[Разбор связанной реализации](symbols-0289.md#sym-288516)

<a id="sym-286769"></a>

## onnx::ModelProto::functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1662 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::FunctionProto> & onnx::ModelProto::functions() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288517)

<a id="sym-286770"></a>

## onnx::ModelProto::has_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1665 · prototype

```
bool onnx::ModelProto::has_producer_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288427)

Комментарий исходника

```
optional string producer_name = 2;
```

<a id="sym-286771"></a>

## onnx::ModelProto::_internal_has_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1667 · prototype

```
bool onnx::ModelProto::_internal_has_producer_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288426)

<a id="sym-286772"></a>

## onnx::ModelProto::clear_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1669 · prototype

```
void onnx::ModelProto::clear_producer_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288428)

<a id="sym-286773"></a>

## onnx::ModelProto::producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1670 · prototype

```
const std::string & onnx::ModelProto::producer_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288429)

<a id="sym-286774"></a>

## onnx::ModelProto::set_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1672 · prototype

```
void onnx::ModelProto::set_producer_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286775"></a>

## onnx::ModelProto::mutable_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1673 · prototype

```
std::string * onnx::ModelProto::mutable_producer_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288431)

<a id="sym-286776"></a>

## onnx::ModelProto::release_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1674 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::ModelProto::release_producer_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-286777"></a>

## onnx::ModelProto::set_allocated_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1675 · prototype

```
void onnx::ModelProto::set_allocated_producer_name(std::string * producer_name)
```

[Разбор связанной реализации](symbols-0289.md#sym-288436)

<a id="sym-286778"></a>

## onnx::ModelProto::_internal_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1677 · prototype

```
const std::string & onnx::ModelProto::_internal_producer_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288432)

<a id="sym-286779"></a>

## onnx::ModelProto::_internal_set_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1678 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::ModelProto::_internal_set_producer_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286780"></a>

## onnx::ModelProto::_internal_mutable_producer_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1679 · prototype

```
std::string * onnx::ModelProto::_internal_mutable_producer_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288434)

<a id="sym-286781"></a>

## onnx::ModelProto::has_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1683 · prototype

```
bool onnx::ModelProto::has_producer_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288438)

Комментарий исходника

```
optional string producer_version = 3;
```

<a id="sym-286782"></a>

## onnx::ModelProto::_internal_has_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1685 · prototype

```
bool onnx::ModelProto::_internal_has_producer_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288437)

<a id="sym-286783"></a>

## onnx::ModelProto::clear_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1687 · prototype

```
void onnx::ModelProto::clear_producer_version()
```

[Разбор связанной реализации](symbols-0289.md#sym-288439)

<a id="sym-286784"></a>

## onnx::ModelProto::producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1688 · prototype

```
const std::string & onnx::ModelProto::producer_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288440)

<a id="sym-286785"></a>

## onnx::ModelProto::set_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1690 · prototype

```
void onnx::ModelProto::set_producer_version(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286786"></a>

## onnx::ModelProto::mutable_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1691 · prototype

```
std::string * onnx::ModelProto::mutable_producer_version()
```

[Разбор связанной реализации](symbols-0289.md#sym-288442)

<a id="sym-286787"></a>

## onnx::ModelProto::release_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1692 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::ModelProto::release_producer_version()
```

Реализация для этой записи пока не установлена.

<a id="sym-286788"></a>

## onnx::ModelProto::set_allocated_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1693 · prototype

```
void onnx::ModelProto::set_allocated_producer_version(std::string * producer_version)
```

[Разбор связанной реализации](symbols-0289.md#sym-288447)

<a id="sym-286789"></a>

## onnx::ModelProto::_internal_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1695 · prototype

```
const std::string & onnx::ModelProto::_internal_producer_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288443)

<a id="sym-286790"></a>

## onnx::ModelProto::_internal_set_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1696 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::ModelProto::_internal_set_producer_version(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286791"></a>

## onnx::ModelProto::_internal_mutable_producer_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1697 · prototype

```
std::string * onnx::ModelProto::_internal_mutable_producer_version()
```

[Разбор связанной реализации](symbols-0289.md#sym-288445)

<a id="sym-286792"></a>

## onnx::ModelProto::has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1701 · prototype

```
bool onnx::ModelProto::has_domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288449)

Комментарий исходника

```
optional string domain = 4;
```

<a id="sym-286793"></a>

## onnx::ModelProto::_internal_has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1703 · prototype

```
bool onnx::ModelProto::_internal_has_domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288448)

<a id="sym-286794"></a>

## onnx::ModelProto::clear_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1705 · prototype

```
void onnx::ModelProto::clear_domain()
```

[Разбор связанной реализации](symbols-0289.md#sym-288450)

<a id="sym-286795"></a>

## onnx::ModelProto::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1706 · prototype

```
const std::string & onnx::ModelProto::domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288451)

<a id="sym-286796"></a>

## onnx::ModelProto::set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1708 · prototype

```
void onnx::ModelProto::set_domain(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286797"></a>

## onnx::ModelProto::mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1709 · prototype

```
std::string * onnx::ModelProto::mutable_domain()
```

[Разбор связанной реализации](symbols-0289.md#sym-288453)

<a id="sym-286798"></a>

## onnx::ModelProto::release_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1710 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::ModelProto::release_domain()
```

Реализация для этой записи пока не установлена.

<a id="sym-286799"></a>

## onnx::ModelProto::set_allocated_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1711 · prototype

```
void onnx::ModelProto::set_allocated_domain(std::string * domain)
```

[Разбор связанной реализации](symbols-0289.md#sym-288458)

<a id="sym-286800"></a>

## onnx::ModelProto::_internal_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1713 · prototype

```
const std::string & onnx::ModelProto::_internal_domain() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288454)

<a id="sym-286801"></a>

## onnx::ModelProto::_internal_set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1714 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::ModelProto::_internal_set_domain(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286802"></a>

## onnx::ModelProto::_internal_mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1715 · prototype

```
std::string * onnx::ModelProto::_internal_mutable_domain()
```

[Разбор связанной реализации](symbols-0289.md#sym-288456)

<a id="sym-286803"></a>

## onnx::ModelProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1719 · prototype

```
bool onnx::ModelProto::has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288467)

Комментарий исходника

```
optional string doc_string = 6;
```

<a id="sym-286804"></a>

## onnx::ModelProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1721 · prototype

```
bool onnx::ModelProto::_internal_has_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288466)

<a id="sym-286805"></a>

## onnx::ModelProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1723 · prototype

```
void onnx::ModelProto::clear_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288468)

<a id="sym-286806"></a>

## onnx::ModelProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1724 · prototype

```
const std::string & onnx::ModelProto::doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288469)

<a id="sym-286807"></a>

## onnx::ModelProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1726 · prototype

```
void onnx::ModelProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286808"></a>

## onnx::ModelProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1727 · prototype

```
std::string * onnx::ModelProto::mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288471)

<a id="sym-286809"></a>

## onnx::ModelProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1728 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::ModelProto::release_doc_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-286810"></a>

## onnx::ModelProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1729 · prototype

```
void onnx::ModelProto::set_allocated_doc_string(std::string * doc_string)
```

[Разбор связанной реализации](symbols-0289.md#sym-288476)

<a id="sym-286811"></a>

## onnx::ModelProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1731 · prototype

```
const std::string & onnx::ModelProto::_internal_doc_string() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288472)

<a id="sym-286812"></a>

## onnx::ModelProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1732 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::ModelProto::_internal_set_doc_string(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286813"></a>

## onnx::ModelProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1733 · prototype

```
std::string * onnx::ModelProto::_internal_mutable_doc_string()
```

[Разбор связанной реализации](symbols-0289.md#sym-288474)

<a id="sym-286814"></a>

## onnx::ModelProto::has_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1737 · prototype

```
bool onnx::ModelProto::has_graph() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288478)

Комментарий исходника

```
optional .onnx.GraphProto graph = 7;
```

<a id="sym-286815"></a>

## onnx::ModelProto::_internal_has_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1739 · prototype

```
bool onnx::ModelProto::_internal_has_graph() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288477)

<a id="sym-286816"></a>

## onnx::ModelProto::clear_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1741 · prototype

```
void onnx::ModelProto::clear_graph()
```

[Разбор связанной реализации](symbols-0289.md#sym-288479)

<a id="sym-286817"></a>

## onnx::ModelProto::graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1742 · prototype

```
const::onnx::GraphProto & onnx::ModelProto::graph() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288481)

<a id="sym-286818"></a>

## onnx::ModelProto::release_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1743 · prototype

```
PROTOBUF_NODISCARD::onnx::GraphProto * onnx::ModelProto::release_graph()
```

Реализация для этой записи пока не установлена.

<a id="sym-286819"></a>

## onnx::ModelProto::mutable_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1744 · prototype

```
::onnx::GraphProto * onnx::ModelProto::mutable_graph()
```

[Разбор связанной реализации](symbols-0289.md#sym-288486)

<a id="sym-286820"></a>

## onnx::ModelProto::set_allocated_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1745 · prototype

```
void onnx::ModelProto::set_allocated_graph(::onnx::GraphProto * graph)
```

[Разбор связанной реализации](symbols-0289.md#sym-288487)

<a id="sym-286821"></a>

## onnx::ModelProto::_internal_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1747 · prototype

```
const::onnx::GraphProto & onnx::ModelProto::_internal_graph() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288480)

<a id="sym-286822"></a>

## onnx::ModelProto::_internal_mutable_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1748 · prototype

```
::onnx::GraphProto * onnx::ModelProto::_internal_mutable_graph()
```

[Разбор связанной реализации](symbols-0289.md#sym-288485)

<a id="sym-286823"></a>

## onnx::ModelProto::unsafe_arena_set_allocated_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1750 · prototype

```
void onnx::ModelProto::unsafe_arena_set_allocated_graph(::onnx::GraphProto * graph)
```

[Разбор связанной реализации](symbols-0289.md#sym-288482)

<a id="sym-286824"></a>

## onnx::ModelProto::unsafe_arena_release_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1752 · prototype

```
::onnx::GraphProto * onnx::ModelProto::unsafe_arena_release_graph()
```

[Разбор связанной реализации](symbols-0289.md#sym-288484)

<a id="sym-286825"></a>

## onnx::ModelProto::has_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1755 · prototype

```
bool onnx::ModelProto::has_ir_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288410)

Комментарий исходника

```
optional int64 ir_version = 1;
```

<a id="sym-286826"></a>

## onnx::ModelProto::_internal_has_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1757 · prototype

```
bool onnx::ModelProto::_internal_has_ir_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288409)

<a id="sym-286827"></a>

## onnx::ModelProto::clear_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1759 · prototype

```
void onnx::ModelProto::clear_ir_version()
```

[Разбор связанной реализации](symbols-0289.md#sym-288411)

<a id="sym-286828"></a>

## onnx::ModelProto::ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1760 · prototype

```
int64_t onnx::ModelProto::ir_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288413)

<a id="sym-286829"></a>

## onnx::ModelProto::set_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1761 · prototype

```
void onnx::ModelProto::set_ir_version(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288415)

<a id="sym-286830"></a>

## onnx::ModelProto::_internal_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1763 · prototype

```
int64_t onnx::ModelProto::_internal_ir_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288412)

<a id="sym-286831"></a>

## onnx::ModelProto::_internal_set_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1764 · prototype

```
void onnx::ModelProto::_internal_set_ir_version(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288414)

<a id="sym-286832"></a>

## onnx::ModelProto::has_model_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1768 · prototype

```
bool onnx::ModelProto::has_model_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288460)

Комментарий исходника

```
optional int64 model_version = 5;
```

<a id="sym-286833"></a>

## onnx::ModelProto::_internal_has_model_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1770 · prototype

```
bool onnx::ModelProto::_internal_has_model_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288459)

<a id="sym-286834"></a>

## onnx::ModelProto::clear_model_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1772 · prototype

```
void onnx::ModelProto::clear_model_version()
```

[Разбор связанной реализации](symbols-0289.md#sym-288461)

<a id="sym-286835"></a>

## onnx::ModelProto::model_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1773 · prototype

```
int64_t onnx::ModelProto::model_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288463)

<a id="sym-286836"></a>

## onnx::ModelProto::set_model_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1774 · prototype

```
void onnx::ModelProto::set_model_version(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288465)

<a id="sym-286837"></a>

## onnx::ModelProto::_internal_model_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1776 · prototype

```
int64_t onnx::ModelProto::_internal_model_version() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288462)

<a id="sym-286838"></a>

## onnx::ModelProto::_internal_set_model_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1777 · prototype

```
void onnx::ModelProto::_internal_set_model_version(int64_t value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288464)

<a id="sym-286839"></a>

## onnx::StringStringEntryProto::StringStringEntryProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1807 · function

```
onnx::StringStringEntryProto::StringStringEntryProto()
```

AST · строки 1807–1807

```
1807 Инициализирует — : StringStringEntryProto(nullptr)
1807 Пустое тело функции.
```

<a id="sym-286840"></a>

## onnx::StringStringEntryProto::StringStringEntryProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1809 · prototype

```
PROTOBUF_CONSTEXPR onnx::StringStringEntryProto::StringStringEntryProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286841"></a>

## onnx::StringStringEntryProto::StringStringEntryProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1811 · prototype

```
onnx::StringStringEntryProto::StringStringEntryProto(const StringStringEntryProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286842"></a>

## onnx::StringStringEntryProto::StringStringEntryProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1812 · function

```
onnx::StringStringEntryProto::StringStringEntryProto(StringStringEntryProto && from)
```

AST · строки 1812–1815

```
1813 Инициализирует — : StringStringEntryProto()
1814 Записывает в *this значение ::std::move(from)
```

<a id="sym-286843"></a>

## onnx::StringStringEntryProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1817 · function

```
StringStringEntryProto & onnx::StringStringEntryProto::operator =(const StringStringEntryProto & from)
```

Границы Ctags · строки 1817–1820

```
1818 Вызывает CopyFrom(from)
1819 Возвращает *this
```

<a id="sym-286844"></a>

## onnx::StringStringEntryProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1821 · function

```
StringStringEntryProto & onnx::StringStringEntryProto::operator =(StringStringEntryProto && from)
```

Границы Ctags с фрагментами · строки 1821–1833

```
1822 Если (this == &from)
1822   Возвращает *this
1823 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1828   Вызывает InternalSwap(&from)
1829 Иначе
1830   Вызывает CopyFrom(from)
1832 Возвращает *this
```

<a id="sym-286845"></a>

## onnx::StringStringEntryProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1835 · function

```
const std::string & onnx::StringStringEntryProto::unknown_fields() const
```

Границы Ctags · строки 1835–1837

```
1836 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286846"></a>

## onnx::StringStringEntryProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1838 · function

```
std::string * onnx::StringStringEntryProto::mutable_unknown_fields()
```

AST · строки 1838–1840

```
1839 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286847"></a>

## onnx::StringStringEntryProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1842 · function

```
const StringStringEntryProto & onnx::StringStringEntryProto::default_instance()
```

Границы Ctags · строки 1842–1844

```
1843 Возвращает *internal_default_instance()
```

<a id="sym-286848"></a>

## onnx::StringStringEntryProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1845 · function

```
const StringStringEntryProto * onnx::StringStringEntryProto::internal_default_instance()
```

AST · строки 1845–1848

```
1846 Возвращает reinterpret_cast<const StringStringEntryProto*>( &_StringStringEntryProto_default_instance_)
```

<a id="sym-286849"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1852 · function

```
void onnx::swap(StringStringEntryProto & a,StringStringEntryProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1852–1854

```
1853 Вызывает a.Swap(&b)
```

<a id="sym-286850"></a>

## onnx::StringStringEntryProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1855 · function

```
void onnx::StringStringEntryProto::Swap(StringStringEntryProto * other)
```

Текст тела в диапазоне Ctags · строки 1855–1867

```
1856 Условие в исходнике — if (other == this) return;
1857 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1858 Условие в исходнике — if (GetOwningArena() != nullptr &&
1859 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1860 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1861 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1862 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1863 Строка реализации — InternalSwap(other);
1864 Строка реализации — } else {
1865 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286851"></a>

## onnx::StringStringEntryProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1868 · function

```
void onnx::StringStringEntryProto::UnsafeArenaSwap(StringStringEntryProto * other)
```

AST · строки 1868–1872

```
1869 Если (other == this)
1869   Завершает вызов без значения
1870 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1871 Вызывает InternalSwap(other)
```

<a id="sym-286852"></a>

## onnx::StringStringEntryProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1876 · function

```
StringStringEntryProto * onnx::StringStringEntryProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1876–1878

```
1877 Возвращает CreateMaybeMessage<StringStringEntryProto>(arena)
```

<a id="sym-286853"></a>

## onnx::StringStringEntryProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1879 · prototype

```
void onnx::StringStringEntryProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286854"></a>

## onnx::StringStringEntryProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1880 · prototype

```
void onnx::StringStringEntryProto::CopyFrom(const StringStringEntryProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1818](symbols-0287.md#sym-286843) · [строка 1830](symbols-0287.md#sym-286844)

<a id="sym-286855"></a>

## onnx::StringStringEntryProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1881 · prototype

```
void onnx::StringStringEntryProto::MergeFrom(const StringStringEntryProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286856"></a>

## onnx::StringStringEntryProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1882 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::StringStringEntryProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286857"></a>

## onnx::StringStringEntryProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1883 · prototype

```
bool onnx::StringStringEntryProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286858"></a>

## onnx::StringStringEntryProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1885 · prototype

```
size_t onnx::StringStringEntryProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286859"></a>

## onnx::StringStringEntryProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1886 · prototype

```
const char * onnx::StringStringEntryProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286860"></a>

## onnx::StringStringEntryProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1887 · prototype

```
uint8_t * onnx::StringStringEntryProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286861"></a>

## onnx::StringStringEntryProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1889 · function

```
int onnx::StringStringEntryProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1889–1889

```
1889 Возвращает _cached_size_.Get()
```

<a id="sym-286862"></a>

## onnx::StringStringEntryProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1892 · prototype

```
void onnx::StringStringEntryProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286863"></a>

## onnx::StringStringEntryProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1893 · prototype

```
void onnx::StringStringEntryProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286864"></a>

## onnx::StringStringEntryProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1894 · prototype

```
void onnx::StringStringEntryProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286865"></a>

## onnx::StringStringEntryProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1895 · prototype

```
void onnx::StringStringEntryProto::InternalSwap(StringStringEntryProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1828](symbols-0287.md#sym-286844) · [строка 1871](symbols-0287.md#sym-286851)

<a id="sym-286866"></a>

## onnx::StringStringEntryProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1899 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::StringStringEntryProto::FullMessageName()
```

AST · строки 1899–1901

```
1900 Возвращает "onnx.StringStringEntryProto"
```

<a id="sym-286867"></a>

## onnx::StringStringEntryProto::StringStringEntryProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1903 · prototype

```
onnx::StringStringEntryProto::StringStringEntryProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286868"></a>

## onnx::StringStringEntryProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1907 · prototype

```
std::string onnx::StringStringEntryProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286869"></a>

## onnx::StringStringEntryProto::has_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1918 · prototype

```
bool onnx::StringStringEntryProto::has_key() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288519)

Комментарий исходника

```
optional string key = 1;
```

<a id="sym-286870"></a>

## onnx::StringStringEntryProto::_internal_has_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1920 · prototype

```
bool onnx::StringStringEntryProto::_internal_has_key() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288518)

<a id="sym-286871"></a>

## onnx::StringStringEntryProto::clear_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1922 · prototype

```
void onnx::StringStringEntryProto::clear_key()
```

[Разбор связанной реализации](symbols-0289.md#sym-288520)

<a id="sym-286872"></a>

## onnx::StringStringEntryProto::key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1923 · prototype

```
const std::string & onnx::StringStringEntryProto::key() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288521)

<a id="sym-286873"></a>

## onnx::StringStringEntryProto::set_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1925 · prototype

```
void onnx::StringStringEntryProto::set_key(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286874"></a>

## onnx::StringStringEntryProto::mutable_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1926 · prototype

```
std::string * onnx::StringStringEntryProto::mutable_key()
```

[Разбор связанной реализации](symbols-0289.md#sym-288523)

<a id="sym-286875"></a>

## onnx::StringStringEntryProto::release_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1927 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::StringStringEntryProto::release_key()
```

Реализация для этой записи пока не установлена.

<a id="sym-286876"></a>

## onnx::StringStringEntryProto::set_allocated_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1928 · prototype

```
void onnx::StringStringEntryProto::set_allocated_key(std::string * key)
```

[Разбор связанной реализации](symbols-0289.md#sym-288528)

<a id="sym-286877"></a>

## onnx::StringStringEntryProto::_internal_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1930 · prototype

```
const std::string & onnx::StringStringEntryProto::_internal_key() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288524)

<a id="sym-286878"></a>

## onnx::StringStringEntryProto::_internal_set_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1931 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::StringStringEntryProto::_internal_set_key(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286879"></a>

## onnx::StringStringEntryProto::_internal_mutable_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1932 · prototype

```
std::string * onnx::StringStringEntryProto::_internal_mutable_key()
```

[Разбор связанной реализации](symbols-0289.md#sym-288526)

<a id="sym-286880"></a>

## onnx::StringStringEntryProto::has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1936 · prototype

```
bool onnx::StringStringEntryProto::has_value() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288530)

Комментарий исходника

```
optional string value = 2;
```

<a id="sym-286881"></a>

## onnx::StringStringEntryProto::_internal_has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1938 · prototype

```
bool onnx::StringStringEntryProto::_internal_has_value() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288529)

<a id="sym-286882"></a>

## onnx::StringStringEntryProto::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1940 · prototype

```
void onnx::StringStringEntryProto::clear_value()
```

[Разбор связанной реализации](symbols-0289.md#sym-288531)

<a id="sym-286883"></a>

## onnx::StringStringEntryProto::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1941 · prototype

```
const std::string & onnx::StringStringEntryProto::value() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288532)

<a id="sym-286884"></a>

## onnx::StringStringEntryProto::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1943 · prototype

```
void onnx::StringStringEntryProto::set_value(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286885"></a>

## onnx::StringStringEntryProto::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1944 · prototype

```
std::string * onnx::StringStringEntryProto::mutable_value()
```

[Разбор связанной реализации](symbols-0289.md#sym-288534)

<a id="sym-286886"></a>

## onnx::StringStringEntryProto::release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1945 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::StringStringEntryProto::release_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-286887"></a>

## onnx::StringStringEntryProto::set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1946 · prototype

```
void onnx::StringStringEntryProto::set_allocated_value(std::string * value)
```

[Разбор связанной реализации](symbols-0289.md#sym-288539)

<a id="sym-286888"></a>

## onnx::StringStringEntryProto::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1948 · prototype

```
const std::string & onnx::StringStringEntryProto::_internal_value() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288535)

<a id="sym-286889"></a>

## onnx::StringStringEntryProto::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1949 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::StringStringEntryProto::_internal_set_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286890"></a>

## onnx::StringStringEntryProto::_internal_mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1950 · prototype

```
std::string * onnx::StringStringEntryProto::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-0289.md#sym-288537)

<a id="sym-286891"></a>

## onnx::TensorAnnotation::TensorAnnotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1971 · function

```
onnx::TensorAnnotation::TensorAnnotation()
```

AST · строки 1971–1971

```
1971 Инициализирует — : TensorAnnotation(nullptr)
1971 Пустое тело функции.
```

<a id="sym-286892"></a>

## onnx::TensorAnnotation::TensorAnnotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1973 · prototype

```
PROTOBUF_CONSTEXPR onnx::TensorAnnotation::TensorAnnotation(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286893"></a>

## onnx::TensorAnnotation::TensorAnnotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1975 · prototype

```
onnx::TensorAnnotation::TensorAnnotation(const TensorAnnotation & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286894"></a>

## onnx::TensorAnnotation::TensorAnnotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1976 · function

```
onnx::TensorAnnotation::TensorAnnotation(TensorAnnotation && from)
```

AST · строки 1976–1979

```
1977 Инициализирует — : TensorAnnotation()
1978 Записывает в *this значение ::std::move(from)
```

<a id="sym-286895"></a>

## onnx::TensorAnnotation::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1981 · function

```
TensorAnnotation & onnx::TensorAnnotation::operator =(const TensorAnnotation & from)
```

Границы Ctags · строки 1981–1984

```
1982 Вызывает CopyFrom(from)
1983 Возвращает *this
```

<a id="sym-286896"></a>

## onnx::TensorAnnotation::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1985 · function

```
TensorAnnotation & onnx::TensorAnnotation::operator =(TensorAnnotation && from)
```

Границы Ctags с фрагментами · строки 1985–1997

```
1986 Если (this == &from)
1986   Возвращает *this
1987 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1992   Вызывает InternalSwap(&from)
1993 Иначе
1994   Вызывает CopyFrom(from)
1996 Возвращает *this
```

<a id="sym-286897"></a>

## onnx::TensorAnnotation::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 1999 · function

```
const std::string & onnx::TensorAnnotation::unknown_fields() const
```

Границы Ctags · строки 1999–2001

```
2000 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286898"></a>

## onnx::TensorAnnotation::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2002 · function

```
std::string * onnx::TensorAnnotation::mutable_unknown_fields()
```

AST · строки 2002–2004

```
2003 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286899"></a>

## onnx::TensorAnnotation::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2006 · function

```
const TensorAnnotation & onnx::TensorAnnotation::default_instance()
```

Границы Ctags · строки 2006–2008

```
2007 Возвращает *internal_default_instance()
```

<a id="sym-286900"></a>

## onnx::TensorAnnotation::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2009 · function

```
const TensorAnnotation * onnx::TensorAnnotation::internal_default_instance()
```

AST · строки 2009–2012

```
2010 Возвращает reinterpret_cast<const TensorAnnotation*>( &_TensorAnnotation_default_instance_)
```

<a id="sym-286901"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2016 · function

```
void onnx::swap(TensorAnnotation & a,TensorAnnotation & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 2016–2018

```
2017 Вызывает a.Swap(&b)
```

<a id="sym-286902"></a>

## onnx::TensorAnnotation::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2019 · function

```
void onnx::TensorAnnotation::Swap(TensorAnnotation * other)
```

Текст тела в диапазоне Ctags · строки 2019–2031

```
2020 Условие в исходнике — if (other == this) return;
2021 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
2022 Условие в исходнике — if (GetOwningArena() != nullptr &&
2023 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
2024 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
2025 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
2026 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
2027 Строка реализации — InternalSwap(other);
2028 Строка реализации — } else {
2029 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286903"></a>

## onnx::TensorAnnotation::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2032 · function

```
void onnx::TensorAnnotation::UnsafeArenaSwap(TensorAnnotation * other)
```

AST · строки 2032–2036

```
2033 Если (other == this)
2033   Завершает вызов без значения
2034 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
2035 Вызывает InternalSwap(other)
```

<a id="sym-286904"></a>

## onnx::TensorAnnotation::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2040 · function

```
TensorAnnotation * onnx::TensorAnnotation::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 2040–2042

```
2041 Возвращает CreateMaybeMessage<TensorAnnotation>(arena)
```

<a id="sym-286905"></a>

## onnx::TensorAnnotation::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2043 · prototype

```
void onnx::TensorAnnotation::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286906"></a>

## onnx::TensorAnnotation::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2044 · prototype

```
void onnx::TensorAnnotation::CopyFrom(const TensorAnnotation & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1982](symbols-0287.md#sym-286895) · [строка 1994](symbols-0287.md#sym-286896)

<a id="sym-286907"></a>

## onnx::TensorAnnotation::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2045 · prototype

```
void onnx::TensorAnnotation::MergeFrom(const TensorAnnotation & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286908"></a>

## onnx::TensorAnnotation::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2046 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::TensorAnnotation::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286909"></a>

## onnx::TensorAnnotation::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2047 · prototype

```
bool onnx::TensorAnnotation::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286910"></a>

## onnx::TensorAnnotation::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2049 · prototype

```
size_t onnx::TensorAnnotation::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286911"></a>

## onnx::TensorAnnotation::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2050 · prototype

```
const char * onnx::TensorAnnotation::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286912"></a>

## onnx::TensorAnnotation::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2051 · prototype

```
uint8_t * onnx::TensorAnnotation::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286913"></a>

## onnx::TensorAnnotation::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2053 · function

```
int onnx::TensorAnnotation::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2053–2053

```
2053 Возвращает _cached_size_.Get()
```

<a id="sym-286914"></a>

## onnx::TensorAnnotation::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2056 · prototype

```
void onnx::TensorAnnotation::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286915"></a>

## onnx::TensorAnnotation::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2057 · prototype

```
void onnx::TensorAnnotation::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286916"></a>

## onnx::TensorAnnotation::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2058 · prototype

```
void onnx::TensorAnnotation::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286917"></a>

## onnx::TensorAnnotation::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2059 · prototype

```
void onnx::TensorAnnotation::InternalSwap(TensorAnnotation * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1992](symbols-0287.md#sym-286896) · [строка 2035](symbols-0287.md#sym-286903)

<a id="sym-286918"></a>

## onnx::TensorAnnotation::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2063 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::TensorAnnotation::FullMessageName()
```

AST · строки 2063–2065

```
2064 Возвращает "onnx.TensorAnnotation"
```

<a id="sym-286919"></a>

## onnx::TensorAnnotation::TensorAnnotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2067 · prototype

```
onnx::TensorAnnotation::TensorAnnotation(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286920"></a>

## onnx::TensorAnnotation::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2071 · prototype

```
std::string onnx::TensorAnnotation::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286921"></a>

## onnx::TensorAnnotation::quant_parameter_tensor_names_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2082 · prototype

```
int onnx::TensorAnnotation::quant_parameter_tensor_names_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288552)

Комментарий исходника

```
repeated .onnx.StringStringEntryProto quant_parameter_tensor_names = 2;
```

<a id="sym-286922"></a>

## onnx::TensorAnnotation::_internal_quant_parameter_tensor_names_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2084 · prototype

```
int onnx::TensorAnnotation::_internal_quant_parameter_tensor_names_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288551)

<a id="sym-286923"></a>

## onnx::TensorAnnotation::clear_quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2086 · prototype

```
void onnx::TensorAnnotation::clear_quant_parameter_tensor_names()
```

[Разбор связанной реализации](symbols-0289.md#sym-288553)

<a id="sym-286924"></a>

## onnx::TensorAnnotation::mutable_quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2087 · prototype

```
::onnx::StringStringEntryProto * onnx::TensorAnnotation::mutable_quant_parameter_tensor_names(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288554)

<a id="sym-286925"></a>

## onnx::TensorAnnotation::mutable_quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2089 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> * onnx::TensorAnnotation::mutable_quant_parameter_tensor_names()
```

[Разбор связанной реализации](symbols-0289.md#sym-288555)

<a id="sym-286926"></a>

## onnx::TensorAnnotation::_internal_quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2091 · prototype

```
const::onnx::StringStringEntryProto & onnx::TensorAnnotation::_internal_quant_parameter_tensor_names(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288556)

<a id="sym-286927"></a>

## onnx::TensorAnnotation::_internal_add_quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2092 · prototype

```
::onnx::StringStringEntryProto * onnx::TensorAnnotation::_internal_add_quant_parameter_tensor_names()
```

[Разбор связанной реализации](symbols-0289.md#sym-288558)

<a id="sym-286928"></a>

## onnx::TensorAnnotation::quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2094 · prototype

```
const::onnx::StringStringEntryProto & onnx::TensorAnnotation::quant_parameter_tensor_names(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288557)

<a id="sym-286929"></a>

## onnx::TensorAnnotation::add_quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2095 · prototype

```
::onnx::StringStringEntryProto * onnx::TensorAnnotation::add_quant_parameter_tensor_names()
```

[Разбор связанной реализации](symbols-0289.md#sym-288559)

<a id="sym-286930"></a>

## onnx::TensorAnnotation::quant_parameter_tensor_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2097 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::StringStringEntryProto> & onnx::TensorAnnotation::quant_parameter_tensor_names() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288560)

<a id="sym-286931"></a>

## onnx::TensorAnnotation::has_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2100 · prototype

```
bool onnx::TensorAnnotation::has_tensor_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288541)

Комментарий исходника

```
optional string tensor_name = 1;
```

<a id="sym-286932"></a>

## onnx::TensorAnnotation::_internal_has_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2102 · prototype

```
bool onnx::TensorAnnotation::_internal_has_tensor_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288540)

<a id="sym-286933"></a>

## onnx::TensorAnnotation::clear_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2104 · prototype

```
void onnx::TensorAnnotation::clear_tensor_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288542)

<a id="sym-286934"></a>

## onnx::TensorAnnotation::tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2105 · prototype

```
const std::string & onnx::TensorAnnotation::tensor_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288543)

<a id="sym-286935"></a>

## onnx::TensorAnnotation::set_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2107 · prototype

```
void onnx::TensorAnnotation::set_tensor_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-286936"></a>

## onnx::TensorAnnotation::mutable_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2108 · prototype

```
std::string * onnx::TensorAnnotation::mutable_tensor_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288545)

<a id="sym-286937"></a>

## onnx::TensorAnnotation::release_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2109 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::TensorAnnotation::release_tensor_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-286938"></a>

## onnx::TensorAnnotation::set_allocated_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2110 · prototype

```
void onnx::TensorAnnotation::set_allocated_tensor_name(std::string * tensor_name)
```

[Разбор связанной реализации](symbols-0289.md#sym-288550)

<a id="sym-286939"></a>

## onnx::TensorAnnotation::_internal_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2112 · prototype

```
const std::string & onnx::TensorAnnotation::_internal_tensor_name() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288546)

<a id="sym-286940"></a>

## onnx::TensorAnnotation::_internal_set_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2113 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::TensorAnnotation::_internal_set_tensor_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-286941"></a>

## onnx::TensorAnnotation::_internal_mutable_tensor_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2114 · prototype

```
std::string * onnx::TensorAnnotation::_internal_mutable_tensor_name()
```

[Разбор связанной реализации](symbols-0289.md#sym-288548)

<a id="sym-286942"></a>

## onnx::GraphProto::GraphProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2135 · function

```
onnx::GraphProto::GraphProto()
```

AST · строки 2135–2135

```
2135 Инициализирует — : GraphProto(nullptr)
2135 Пустое тело функции.
```

<a id="sym-286943"></a>

## onnx::GraphProto::GraphProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2137 · prototype

```
PROTOBUF_CONSTEXPR onnx::GraphProto::GraphProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-286944"></a>

## onnx::GraphProto::GraphProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2139 · prototype

```
onnx::GraphProto::GraphProto(const GraphProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286945"></a>

## onnx::GraphProto::GraphProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2140 · function

```
onnx::GraphProto::GraphProto(GraphProto && from)
```

AST · строки 2140–2143

```
2141 Инициализирует — : GraphProto()
2142 Записывает в *this значение ::std::move(from)
```

<a id="sym-286946"></a>

## onnx::GraphProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2145 · function

```
GraphProto & onnx::GraphProto::operator =(const GraphProto & from)
```

Границы Ctags · строки 2145–2148

```
2146 Вызывает CopyFrom(from)
2147 Возвращает *this
```

<a id="sym-286947"></a>

## onnx::GraphProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2149 · function

```
GraphProto & onnx::GraphProto::operator =(GraphProto && from)
```

Границы Ctags с фрагментами · строки 2149–2161

```
2150 Если (this == &from)
2150   Возвращает *this
2151 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
2156   Вызывает InternalSwap(&from)
2157 Иначе
2158   Вызывает CopyFrom(from)
2160 Возвращает *this
```

<a id="sym-286948"></a>

## onnx::GraphProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2163 · function

```
const std::string & onnx::GraphProto::unknown_fields() const
```

Границы Ctags · строки 2163–2165

```
2164 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-286949"></a>

## onnx::GraphProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2166 · function

```
std::string * onnx::GraphProto::mutable_unknown_fields()
```

AST · строки 2166–2168

```
2167 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-286950"></a>

## onnx::GraphProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2170 · function

```
const GraphProto & onnx::GraphProto::default_instance()
```

Границы Ctags · строки 2170–2172

```
2171 Возвращает *internal_default_instance()
```

<a id="sym-286951"></a>

## onnx::GraphProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2173 · function

```
const GraphProto * onnx::GraphProto::internal_default_instance()
```

AST · строки 2173–2176

```
2174 Возвращает reinterpret_cast<const GraphProto*>( &_GraphProto_default_instance_)
```

<a id="sym-286952"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2180 · function

```
void onnx::swap(GraphProto & a,GraphProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 2180–2182

```
2181 Вызывает a.Swap(&b)
```

<a id="sym-286953"></a>

## onnx::GraphProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2183 · function

```
void onnx::GraphProto::Swap(GraphProto * other)
```

Текст тела в диапазоне Ctags · строки 2183–2195

```
2184 Условие в исходнике — if (other == this) return;
2185 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
2186 Условие в исходнике — if (GetOwningArena() != nullptr &&
2187 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
2188 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
2189 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
2190 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
2191 Строка реализации — InternalSwap(other);
2192 Строка реализации — } else {
2193 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-286954"></a>

## onnx::GraphProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2196 · function

```
void onnx::GraphProto::UnsafeArenaSwap(GraphProto * other)
```

AST · строки 2196–2200

```
2197 Если (other == this)
2197   Завершает вызов без значения
2198 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
2199 Вызывает InternalSwap(other)
```

<a id="sym-286955"></a>

## onnx::GraphProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2204 · function

```
GraphProto * onnx::GraphProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 2204–2206

```
2205 Возвращает CreateMaybeMessage<GraphProto>(arena)
```

<a id="sym-286956"></a>

## onnx::GraphProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2207 · prototype

```
void onnx::GraphProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286957"></a>

## onnx::GraphProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2208 · prototype

```
void onnx::GraphProto::CopyFrom(const GraphProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2146](symbols-0287.md#sym-286946) · [строка 2158](symbols-0287.md#sym-286947)

<a id="sym-286958"></a>

## onnx::GraphProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2209 · prototype

```
void onnx::GraphProto::MergeFrom(const GraphProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-286959"></a>

## onnx::GraphProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2210 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::GraphProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-286960"></a>

## onnx::GraphProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2211 · prototype

```
bool onnx::GraphProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286961"></a>

## onnx::GraphProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2213 · prototype

```
size_t onnx::GraphProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286962"></a>

## onnx::GraphProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2214 · prototype

```
const char * onnx::GraphProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-286963"></a>

## onnx::GraphProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2215 · prototype

```
uint8_t * onnx::GraphProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286964"></a>

## onnx::GraphProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2217 · function

```
int onnx::GraphProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2217–2217

```
2217 Возвращает _cached_size_.Get()
```

<a id="sym-286965"></a>

## onnx::GraphProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2220 · prototype

```
void onnx::GraphProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286966"></a>

## onnx::GraphProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2221 · prototype

```
void onnx::GraphProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-286967"></a>

## onnx::GraphProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2222 · prototype

```
void onnx::GraphProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-286968"></a>

## onnx::GraphProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2223 · prototype

```
void onnx::GraphProto::InternalSwap(GraphProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2156](symbols-0287.md#sym-286947) · [строка 2199](symbols-0287.md#sym-286954)

<a id="sym-286969"></a>

## onnx::GraphProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2227 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::GraphProto::FullMessageName()
```

AST · строки 2227–2229

```
2228 Возвращает "onnx.GraphProto"
```

<a id="sym-286970"></a>

## onnx::GraphProto::GraphProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2231 · prototype

```
onnx::GraphProto::GraphProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-286971"></a>

## onnx::GraphProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2235 · prototype

```
std::string onnx::GraphProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-286972"></a>

## onnx::GraphProto::node_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2253 · prototype

```
int onnx::GraphProto::node_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288562)

Комментарий исходника

```
repeated .onnx.NodeProto node = 1;
```

<a id="sym-286973"></a>

## onnx::GraphProto::_internal_node_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2255 · prototype

```
int onnx::GraphProto::_internal_node_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288561)

<a id="sym-286974"></a>

## onnx::GraphProto::clear_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2257 · prototype

```
void onnx::GraphProto::clear_node()
```

[Разбор связанной реализации](symbols-0289.md#sym-288563)

<a id="sym-286975"></a>

## onnx::GraphProto::mutable_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2258 · prototype

```
::onnx::NodeProto * onnx::GraphProto::mutable_node(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288564)

<a id="sym-286976"></a>

## onnx::GraphProto::mutable_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2260 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::NodeProto> * onnx::GraphProto::mutable_node()
```

[Разбор связанной реализации](symbols-0289.md#sym-288565)

<a id="sym-286977"></a>

## onnx::GraphProto::_internal_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2262 · prototype

```
const::onnx::NodeProto & onnx::GraphProto::_internal_node(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288566)

<a id="sym-286978"></a>

## onnx::GraphProto::_internal_add_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2263 · prototype

```
::onnx::NodeProto * onnx::GraphProto::_internal_add_node()
```

[Разбор связанной реализации](symbols-0289.md#sym-288568)

<a id="sym-286979"></a>

## onnx::GraphProto::node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2265 · prototype

```
const::onnx::NodeProto & onnx::GraphProto::node(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288567)

<a id="sym-286980"></a>

## onnx::GraphProto::add_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2266 · prototype

```
::onnx::NodeProto * onnx::GraphProto::add_node()
```

[Разбор связанной реализации](symbols-0289.md#sym-288569)

<a id="sym-286981"></a>

## onnx::GraphProto::node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2268 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::NodeProto> & onnx::GraphProto::node() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288570)

<a id="sym-286982"></a>

## onnx::GraphProto::initializer_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2271 · prototype

```
int onnx::GraphProto::initializer_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288583)

Комментарий исходника

```
repeated .onnx.TensorProto initializer = 5;
```

<a id="sym-286983"></a>

## onnx::GraphProto::_internal_initializer_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2273 · prototype

```
int onnx::GraphProto::_internal_initializer_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288582)

<a id="sym-286984"></a>

## onnx::GraphProto::clear_initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2275 · prototype

```
void onnx::GraphProto::clear_initializer()
```

[Разбор связанной реализации](symbols-0289.md#sym-288584)

<a id="sym-286985"></a>

## onnx::GraphProto::mutable_initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2276 · prototype

```
::onnx::TensorProto * onnx::GraphProto::mutable_initializer(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288585)

<a id="sym-286986"></a>

## onnx::GraphProto::mutable_initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2278 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> * onnx::GraphProto::mutable_initializer()
```

[Разбор связанной реализации](symbols-0289.md#sym-288586)

<a id="sym-286987"></a>

## onnx::GraphProto::_internal_initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2280 · prototype

```
const::onnx::TensorProto & onnx::GraphProto::_internal_initializer(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288587)

<a id="sym-286988"></a>

## onnx::GraphProto::_internal_add_initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2281 · prototype

```
::onnx::TensorProto * onnx::GraphProto::_internal_add_initializer()
```

[Разбор связанной реализации](symbols-0289.md#sym-288589)

<a id="sym-286989"></a>

## onnx::GraphProto::initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2283 · prototype

```
const::onnx::TensorProto & onnx::GraphProto::initializer(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288588)

<a id="sym-286990"></a>

## onnx::GraphProto::add_initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2284 · prototype

```
::onnx::TensorProto * onnx::GraphProto::add_initializer()
```

[Разбор связанной реализации](symbols-0289.md#sym-288590)

<a id="sym-286991"></a>

## onnx::GraphProto::initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2286 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> & onnx::GraphProto::initializer() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288591)

<a id="sym-286992"></a>

## onnx::GraphProto::input_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2289 · prototype

```
int onnx::GraphProto::input_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288614)

Комментарий исходника

```
repeated .onnx.ValueInfoProto input = 11;
```

<a id="sym-286993"></a>

## onnx::GraphProto::_internal_input_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2291 · prototype

```
int onnx::GraphProto::_internal_input_size() const
```

[Разбор связанной реализации](symbols-0289.md#sym-288613)

<a id="sym-286994"></a>

## onnx::GraphProto::clear_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2293 · prototype

```
void onnx::GraphProto::clear_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288615)

<a id="sym-286995"></a>

## onnx::GraphProto::mutable_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2294 · prototype

```
::onnx::ValueInfoProto * onnx::GraphProto::mutable_input(int index)
```

[Разбор связанной реализации](symbols-0289.md#sym-288616)

<a id="sym-286996"></a>

## onnx::GraphProto::mutable_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2296 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::ValueInfoProto> * onnx::GraphProto::mutable_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288617)

<a id="sym-286997"></a>

## onnx::GraphProto::_internal_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2298 · prototype

```
const::onnx::ValueInfoProto & onnx::GraphProto::_internal_input(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288618)

<a id="sym-286998"></a>

## onnx::GraphProto::_internal_add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2299 · prototype

```
::onnx::ValueInfoProto * onnx::GraphProto::_internal_add_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288620)

<a id="sym-286999"></a>

## onnx::GraphProto::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2301 · prototype

```
const::onnx::ValueInfoProto & onnx::GraphProto::input(int index) const
```

[Разбор связанной реализации](symbols-0289.md#sym-288619)

<a id="sym-287000"></a>

## onnx::GraphProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 2302 · prototype

```
::onnx::ValueInfoProto * onnx::GraphProto::add_input()
```

[Разбор связанной реализации](symbols-0289.md#sym-288621)

